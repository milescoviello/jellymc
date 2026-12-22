use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};
use tokio::runtime::Handle;
use tokio::task::JoinHandle;

use crate::observe::Observers;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SleepChoice {
    #[default]
    Off,
    Fifteen,
    Thirty,
    FortyFive,
    Sixty,
    Ninety,
    EndOfItem,
}

impl SleepChoice {
    pub const ALL: [SleepChoice; 7] = [
        Self::Off,
        Self::Fifteen,
        Self::Thirty,
        Self::FortyFive,
        Self::Sixty,
        Self::Ninety,
        Self::EndOfItem,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Fifteen => "15 Minutes",
            Self::Thirty => "30 Minutes",
            Self::FortyFive => "45 Minutes",
            Self::Sixty => "1 Hour",
            Self::Ninety => "1 Hour 30 Minutes",
            Self::EndOfItem => "End of Episode or Film",
        }
    }

    pub fn seconds(self) -> Option<f64> {
        match self {
            Self::Fifteen => Some(15.0 * 60.0),
            Self::Thirty => Some(30.0 * 60.0),
            Self::FortyFive => Some(45.0 * 60.0),
            Self::Sixty => Some(60.0 * 60.0),
            Self::Ninety => Some(90.0 * 60.0),
            Self::Off | Self::EndOfItem => None,
        }
    }
}

type FireHook = Arc<dyn Fn() + Send + Sync>;

#[derive(Default)]
struct State {
    choice: SleepChoice,
    deadline: Option<DateTime<Utc>>,
    task: Option<JoinHandle<()>>,
}

pub struct SleepTimer {
    runtime: Handle,
    state: Mutex<State>,
    on_fire: Mutex<Option<FireHook>>,
    observers: Observers,
    this: Weak<SleepTimer>,
}

impl SleepTimer {
    pub fn new(runtime: Handle) -> Arc<Self> {
        Arc::new_cyclic(|this| Self {
            runtime,
            state: Mutex::default(),
            on_fire: Mutex::default(),
            observers: Observers::default(),
            this: this.clone(),
        })
    }

    pub fn choice(&self) -> SleepChoice {
        self.state.lock().unwrap().choice
    }

    pub fn deadline(&self) -> Option<DateTime<Utc>> {
        self.state.lock().unwrap().deadline
    }

    pub fn observers(&self) -> &Observers {
        &self.observers
    }

    pub fn on_fire(&self, hook: impl Fn() + Send + Sync + 'static) {
        *self.on_fire.lock().unwrap() = Some(Arc::new(hook));
    }

    pub fn set(&self, choice: SleepChoice, now: DateTime<Utc>) {
        let mut state = self.state.lock().unwrap();
        if let Some(task) = state.task.take() {
            task.abort();
        }
        state.choice = choice;
        state.deadline = choice
            .seconds()
            .map(|seconds| now + TimeDelta::milliseconds((seconds * 1000.0) as i64));
        if let Some(seconds) = choice.seconds() {
            let this = self.this.clone();
            state.task = Some(self.runtime.spawn(async move {
                tokio::time::sleep(Duration::from_secs_f64(seconds)).await;
                if let Some(timer) = this.upgrade() {
                    timer.fire();
                }
            }));
        }
        drop(state);
        self.observers.notify();
    }

    pub fn item_ended(&self) -> bool {
        if self.choice() != SleepChoice::EndOfItem {
            return false;
        }
        self.fire();
        true
    }

    fn fire(&self) {
        {
            let mut state = self.state.lock().unwrap();
            state.choice = SleepChoice::Off;
            state.deadline = None;
            state.task = None;
        }
        self.observers.notify();
        let hook = self.on_fire.lock().unwrap().clone();
        if let Some(hook) = hook {
            hook();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[tokio::test(start_paused = true)]
    async fn times_out_and_stops_at_the_end() {
        let timer = SleepTimer::new(Handle::current());
        let fired = Arc::new(AtomicUsize::new(0));
        let count = fired.clone();
        timer.on_fire(move || {
            count.fetch_add(1, Ordering::SeqCst);
        });
        let now = DateTime::from_timestamp(1000, 0).unwrap();
        timer.set(SleepChoice::Thirty, now);
        assert_eq!(timer.deadline(), Some(now + TimeDelta::seconds(1800)));
        assert!(!timer.item_ended());
        timer.set(SleepChoice::EndOfItem, Utc::now());
        assert_eq!(timer.deadline(), None);
        assert!(timer.item_ended());
        assert_eq!(fired.load(Ordering::SeqCst), 1);
        assert_eq!(timer.choice(), SleepChoice::Off);
        assert!(!timer.item_ended());
        timer.set(SleepChoice::Fifteen, Utc::now());
        timer.set(SleepChoice::Off, Utc::now());
        assert_eq!(timer.deadline(), None);
        tokio::time::sleep(Duration::from_secs(20 * 60)).await;
        assert_eq!(fired.load(Ordering::SeqCst), 1);
    }

    #[tokio::test(start_paused = true)]
    async fn a_timed_choice_fires_once_when_it_runs_out() {
        let timer = SleepTimer::new(Handle::current());
        let fired = Arc::new(AtomicUsize::new(0));
        let count = fired.clone();
        timer.on_fire(move || {
            count.fetch_add(1, Ordering::SeqCst);
        });
        timer.set(SleepChoice::Fifteen, Utc::now());
        tokio::time::sleep(Duration::from_secs(14 * 60)).await;
        assert_eq!(fired.load(Ordering::SeqCst), 0);
        tokio::time::sleep(Duration::from_secs(2 * 60)).await;
        assert_eq!(fired.load(Ordering::SeqCst), 1);
        assert_eq!(timer.choice(), SleepChoice::Off);
    }
}
