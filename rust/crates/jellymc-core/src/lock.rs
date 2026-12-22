use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::observe::Observers;
use crate::paths::write_atomic;
use crate::secrets::{self, SecretStore};

pub const PIN_LENGTH: usize = 4;
pub const FREE_TRIES: i64 = 5;
const SWIFT_REFERENCE_DATE: i64 = 978_307_200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LockDelay {
    Immediately,
    #[default]
    OneMinute,
    FiveMinutes,
    FifteenMinutes,
}

impl LockDelay {
    pub const ALL: [LockDelay; 4] = [
        Self::Immediately,
        Self::OneMinute,
        Self::FiveMinutes,
        Self::FifteenMinutes,
    ];

    pub fn seconds(self) -> i64 {
        match self {
            Self::Immediately => 0,
            Self::OneMinute => 60,
            Self::FiveMinutes => 300,
            Self::FifteenMinutes => 900,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Immediately => "Immediately",
            Self::OneMinute => "After 1 Minute",
            Self::FiveMinutes => "After 5 Minutes",
            Self::FifteenMinutes => "After 15 Minutes",
        }
    }

    fn from_seconds(seconds: i64) -> Option<Self> {
        Self::ALL.into_iter().find(|delay| delay.seconds() == seconds)
    }
}

impl Serialize for LockDelay {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i64(self.seconds())
    }
}

impl<'de> Deserialize<'de> for LockDelay {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let seconds = i64::deserialize(deserializer)?;
        Self::from_seconds(seconds).ok_or_else(|| serde::de::Error::custom(format!("not a lock delay: {seconds}")))
    }
}

mod swift_date {
    use super::*;

    pub fn serialize<S: Serializer>(value: &Option<DateTime<Utc>>, serializer: S) -> Result<S::Ok, S::Error> {
        match value {
            Some(date) => {
                let seconds = (date.timestamp_millis() - SWIFT_REFERENCE_DATE * 1000) as f64 / 1000.0;
                serializer.serialize_some(&seconds)
            }
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<DateTime<Utc>>, D::Error> {
        let seconds = Option::<f64>::deserialize(deserializer)?;
        Ok(seconds.and_then(|seconds| {
            DateTime::from_timestamp_millis(((seconds + SWIFT_REFERENCE_DATE as f64) * 1000.0).round() as i64)
        }))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LockSettings {
    pub delay: LockDelay,
    pub failures: i64,
    #[serde(default, with = "swift_date", skip_serializing_if = "Option::is_none")]
    pub blocked_until: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attempt {
    Unlocked,
    Wrong { tries_left: i64 },
    Wait { until: DateTime<Utc> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct LockSnapshot {
    pub is_enabled: bool,
    pub is_locked: bool,
    pub is_covered: bool,
    pub settings: LockSettings,
}

impl LockSnapshot {
    pub fn is_shown(&self) -> bool {
        self.is_locked || self.is_covered
    }
}

struct State {
    snapshot: LockSnapshot,
    left_at: Option<DateTime<Utc>>,
}

type Clock = Arc<dyn Fn() -> DateTime<Utc> + Send + Sync>;

pub struct AppLock {
    secrets: Arc<dyn SecretStore>,
    file: PathBuf,
    state: Mutex<State>,
    clock: Mutex<Clock>,
    observers: Observers,
}

pub fn is_valid(pin: &str) -> bool {
    pin.chars().count() == PIN_LENGTH && pin.chars().all(|character| character.is_ascii_digit())
}

fn matches(entered: &str, stored: &str) -> bool {
    let (a, b) = (entered.as_bytes(), stored.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |difference, (x, y)| difference | (x ^ y)) == 0
}

impl AppLock {
    pub fn new(secrets: Arc<dyn SecretStore>, file: PathBuf) -> Self {
        let enabled = secrets::load_pin(secrets.as_ref()).is_some();
        let settings = fs::read(&file)
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default();
        Self {
            secrets,
            file,
            state: Mutex::new(State {
                snapshot: LockSnapshot {
                    is_enabled: enabled,
                    is_locked: enabled,
                    is_covered: false,
                    settings,
                },
                left_at: None,
            }),
            clock: Mutex::new(Arc::new(Utc::now)),
            observers: Observers::default(),
        }
    }

    pub fn set_clock(&self, clock: impl Fn() -> DateTime<Utc> + Send + Sync + 'static) {
        *self.clock.lock().unwrap() = Arc::new(clock);
    }

    fn now(&self) -> DateTime<Utc> {
        let clock = self.clock.lock().unwrap().clone();
        clock()
    }

    pub fn observers(&self) -> &Observers {
        &self.observers
    }

    pub fn snapshot(&self) -> LockSnapshot {
        self.state.lock().unwrap().snapshot.clone()
    }

    fn update(&self, change: impl FnOnce(&mut State)) {
        let saved = {
            let mut state = self.state.lock().unwrap();
            let before = state.snapshot.settings.clone();
            change(&mut state);
            (state.snapshot.settings != before).then(|| state.snapshot.settings.clone())
        };
        if let Some(settings) = saved
            && let Ok(data) = serde_json::to_vec(&settings)
        {
            let _ = write_atomic(&self.file, &data);
        }
        self.observers.notify();
    }

    fn save_pin(&self, pin: Option<&str>) {
        let _ = secrets::save_pin(self.secrets.as_ref(), pin);
    }

    pub fn set_pin(&self, pin: &str) {
        if !is_valid(pin) {
            return;
        }
        self.save_pin(Some(pin));
        self.update(|state| {
            state.snapshot.is_enabled = true;
            state.snapshot.is_locked = false;
            state.snapshot.settings.failures = 0;
            state.snapshot.settings.blocked_until = None;
        });
    }

    pub fn turn_off(&self) {
        self.save_pin(None);
        self.update(|state| {
            state.snapshot.is_enabled = false;
            state.snapshot.is_locked = false;
            state.snapshot.is_covered = false;
            state.snapshot.settings.failures = 0;
            state.snapshot.settings.blocked_until = None;
        });
    }

    pub fn lock_now(&self) {
        self.update(|state| {
            if state.snapshot.is_enabled {
                state.snapshot.is_locked = true;
            }
        });
    }

    pub fn set_delay(&self, delay: LockDelay) {
        self.update(|state| state.snapshot.settings.delay = delay);
    }

    pub fn attempt(&self, pin: &str) -> Attempt {
        let attempt = self.check(pin);
        if attempt == Attempt::Unlocked {
            self.update(|state| state.snapshot.is_locked = false);
        }
        attempt
    }

    pub fn check(&self, pin: &str) -> Attempt {
        if let Some(until) = self.wait_until() {
            return Attempt::Wait { until };
        }
        let stored = secrets::load_pin(self.secrets.as_ref());
        if stored.is_some_and(|stored| matches(pin, &stored)) {
            self.update(|state| {
                state.snapshot.settings.failures = 0;
                state.snapshot.settings.blocked_until = None;
            });
            return Attempt::Unlocked;
        }
        let now = self.now();
        let mut attempt = Attempt::Unlocked;
        self.update(|state| {
            let settings = &mut state.snapshot.settings;
            settings.failures += 1;
            let over = settings.failures - FREE_TRIES;
            if over < 0 {
                attempt = Attempt::Wrong {
                    tries_left: FREE_TRIES - settings.failures,
                };
                return;
            }
            let seconds = (30.0 * 2f64.powi(over as i32)).min(900.0);
            let until = now + TimeDelta::milliseconds((seconds * 1000.0) as i64);
            settings.blocked_until = Some(until);
            attempt = Attempt::Wait { until };
        });
        attempt
    }

    pub fn wait_until(&self) -> Option<DateTime<Utc>> {
        let now = self.now();
        self.state
            .lock()
            .unwrap()
            .snapshot
            .settings
            .blocked_until
            .filter(|until| *until > now)
    }

    pub fn became_inactive(&self, playing: bool) {
        self.update(|state| {
            if state.snapshot.is_enabled && !playing {
                state.snapshot.is_covered = true;
            }
        });
    }

    pub fn entered_background(&self, playing: bool) {
        let now = self.now();
        self.update(|state| {
            if !state.snapshot.is_enabled {
                return;
            }
            if !playing {
                state.snapshot.is_covered = true;
            }
            state.left_at.get_or_insert(now);
        });
    }

    pub fn went_away(&self) {
        let now = self.now();
        self.update(|state| {
            if state.snapshot.is_enabled {
                state.left_at.get_or_insert(now);
            }
        });
    }

    pub fn became_active(&self, playing: bool) {
        let now = self.now();
        self.update(|state| {
            let left_at = state.left_at.take();
            if state.snapshot.is_enabled
                && !playing
                && let Some(left_at) = left_at
                && (now - left_at).num_milliseconds() >= state.snapshot.settings.delay.seconds() * 1000
            {
                state.snapshot.is_locked = true;
            }
            state.snapshot.is_covered = false;
        });
    }
}

#[cfg(test)]
mod tests;
