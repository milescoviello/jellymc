use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use chrono::{DateTime, Utc};
use tokio::runtime::Handle;
use tokio::task::JoinHandle;

use crate::client::JellyfinClient;
use crate::diagnostics::Diagnostics;
use crate::json;
use crate::models::{BaseItem, RemoteSession};
use crate::observe::Observers;

type Clock = Arc<dyn Fn() -> DateTime<Utc> + Send + Sync>;

#[derive(Default)]
struct State {
    session: Option<RemoteSession>,
    starting: Option<(RemoteSession, BaseItem)>,
    pending_pause: Option<(bool, DateTime<Utc>)>,
    pending_position: Option<(f64, DateTime<Utc>)>,
    client: Option<JellyfinClient>,
    followed: Option<String>,
    started_at: Option<DateTime<Utc>>,
    is_on_screen: bool,
    reading: Option<JoinHandle<()>>,
}

pub struct RemoteControl {
    runtime: Handle,
    diagnostics: Arc<Diagnostics>,
    state: Mutex<State>,
    clock: Mutex<Clock>,
    observers: Observers,
    this: Weak<RemoteControl>,
}

fn seconds_between(later: DateTime<Utc>, earlier: DateTime<Utc>) -> f64 {
    (later - earlier).num_milliseconds() as f64 / 1000.0
}

impl RemoteControl {
    pub fn new(runtime: Handle, diagnostics: Arc<Diagnostics>) -> Arc<Self> {
        Arc::new_cyclic(|this| Self {
            runtime,
            diagnostics,
            state: Mutex::default(),
            clock: Mutex::new(Arc::new(Utc::now)),
            observers: Observers::default(),
            this: this.clone(),
        })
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

    pub fn session(&self) -> Option<RemoteSession> {
        self.state.lock().unwrap().session.clone()
    }

    pub fn starting(&self) -> Option<(RemoteSession, BaseItem)> {
        self.state.lock().unwrap().starting.clone()
    }

    pub fn item(&self) -> Option<BaseItem> {
        let state = self.state.lock().unwrap();
        state
            .session
            .as_ref()
            .and_then(|session| session.now_playing_item.clone())
            .or_else(|| state.starting.as_ref().map(|(_, item)| item.clone()))
    }

    pub fn device_name(&self) -> String {
        let state = self.state.lock().unwrap();
        state
            .session
            .as_ref()
            .or(state.starting.as_ref().map(|(session, _)| session))
            .and_then(|session| session.device_name.clone())
            .unwrap_or_else(|| "the other device".into())
    }

    pub fn is_shown(&self) -> bool {
        let state = self.state.lock().unwrap();
        state.session.is_some() || state.starting.is_some()
    }

    pub fn duration(&self) -> f64 {
        self.item().and_then(|item| item.runtime()).unwrap_or(0.0)
    }

    pub fn is_paused(&self) -> bool {
        let now = self.now();
        let state = self.state.lock().unwrap();
        Self::paused(&state, now)
    }

    fn paused(state: &State, now: DateTime<Utc>) -> bool {
        if let Some((paused, at)) = state.pending_pause
            && seconds_between(now, at) < 6.0
        {
            return paused;
        }
        state
            .session
            .as_ref()
            .and_then(|session| session.play_state.as_ref())
            .and_then(|play_state| play_state.is_paused)
            .unwrap_or(false)
    }

    pub fn position(&self) -> f64 {
        self.position_at(self.now())
    }

    pub fn position_at(&self, date: DateTime<Utc>) -> f64 {
        let duration = self.duration();
        let clamp = |seconds: f64| {
            if duration > 0.0 {
                seconds.clamp(0.0, duration)
            } else {
                seconds.max(0.0)
            }
        };
        let now = self.now();
        let state = self.state.lock().unwrap();
        let paused = Self::paused(&state, now);
        if let Some((seconds, at)) = state.pending_position
            && seconds_between(date, at) < 6.0
        {
            let elapsed = if paused { 0.0 } else { seconds_between(date, at) };
            return clamp(seconds + elapsed);
        }
        let Some(session) = &state.session else {
            return 0.0;
        };
        let reported = json::seconds(
            session
                .play_state
                .as_ref()
                .and_then(|play_state| play_state.position_ticks)
                .unwrap_or(0),
        );
        match session.last_playback_check_in {
            Some(check_in) if !paused => clamp(reported + seconds_between(date, check_in).clamp(0.0, 15.0)),
            _ => clamp(reported),
        }
    }

    pub fn set_on_screen(&self, on_screen: bool) {
        let was = std::mem::replace(&mut self.state.lock().unwrap().is_on_screen, on_screen);
        if on_screen && !was {
            self.refresh_soon(0.0);
        }
    }

    pub fn start(&self, client: JellyfinClient) {
        let mut state = self.state.lock().unwrap();
        state.client = Some(client);
        if state.reading.is_some() {
            return;
        }
        let this = self.this.clone();
        state.reading = Some(self.runtime.spawn(async move {
            loop {
                let Some(remote) = this.upgrade() else {
                    return;
                };
                remote.read().await;
                let wait = {
                    let state = remote.state.lock().unwrap();
                    if state.is_on_screen || state.starting.is_some() {
                        1.5
                    } else {
                        5.0
                    }
                };
                drop(remote);
                tokio::time::sleep(Duration::from_secs_f64(wait)).await;
            }
        }));
    }

    pub fn stop(&self) {
        {
            let mut state = self.state.lock().unwrap();
            if let Some(task) = state.reading.take() {
                task.abort();
            }
            state.session = None;
            state.starting = None;
        }
        self.observers.notify();
    }

    pub fn follow(&self, remote: RemoteSession, item: BaseItem) {
        let now = self.now();
        {
            let mut state = self.state.lock().unwrap();
            state.followed = Some(remote.id.clone());
            state.starting = Some((remote, item));
            state.started_at = Some(now);
        }
        self.observers.notify();
        self.refresh_soon(1.0);
    }

    pub fn toggle_pause(&self) {
        let Some(session) = self.session() else {
            return;
        };
        let paused = !self.is_paused();
        let position = self.position();
        let now = self.now();
        {
            let mut state = self.state.lock().unwrap();
            state.pending_position = Some((position, now));
            state.pending_pause = Some((paused, now));
        }
        self.observers.notify();
        self.send(if paused { "Pause" } else { "Unpause" }, session, None);
    }

    pub fn seek(&self, seconds: f64) {
        let Some(session) = self.session() else {
            return;
        };
        let duration = self.duration();
        let target = if duration > 0.0 {
            seconds.min(duration - 1.0)
        } else {
            seconds
        }
        .max(0.0);
        let now = self.now();
        self.state.lock().unwrap().pending_position = Some((target, now));
        self.observers.notify();
        self.send("Seek", session, Some(target));
    }

    pub fn skip(&self, seconds: f64) {
        self.seek(self.position() + seconds);
    }

    pub fn next(&self) {
        if let Some(session) = self.session() {
            self.send("NextTrack", session, None);
        }
    }

    pub fn stop_playback(&self) {
        let Some(session) = self.session() else {
            return;
        };
        self.send("Stop", session, None);
        self.state.lock().unwrap().session = None;
        self.observers.notify();
    }

    fn send(&self, command: &str, session: RemoteSession, seek_to: Option<f64>) {
        let Some(client) = self.state.lock().unwrap().client.clone() else {
            return;
        };
        let command = command.to_string();
        let this = self.this.clone();
        let diagnostics = self.diagnostics.clone();
        self.runtime.spawn(async move {
            if let Err(error) = client.send_playstate(&command, &session.id, seek_to).await {
                let name = session.device_name.clone().unwrap_or_else(|| session.id.clone());
                diagnostics.record("remote", &format!("{command} on {name} failed: {error}"));
            }
            if let Some(remote) = this.upgrade() {
                remote.refresh_soon(0.8);
            }
        });
    }

    fn refresh_soon(&self, after: f64) {
        let this = self.this.clone();
        self.runtime.spawn(async move {
            tokio::time::sleep(Duration::from_secs_f64(after)).await;
            if let Some(remote) = this.upgrade() {
                remote.read().await;
            }
        });
    }

    async fn read(&self) {
        let Some(client) = self.state.lock().unwrap().client.clone() else {
            return;
        };
        if let Ok(sessions) = client.playing_sessions().await {
            self.apply(sessions);
        }
    }

    pub fn apply(&self, sessions: Vec<RemoteSession>) {
        let now = self.now();
        {
            let mut state = self.state.lock().unwrap();
            let chosen = sessions
                .iter()
                .find(|session| Some(&session.id) == state.followed.as_ref())
                .or(sessions.first())
                .cloned();
            let chosen_id = chosen.as_ref().map(|session| session.id.clone());
            if let Some((starting, _)) = &state.starting
                && chosen_id.as_ref() == Some(&starting.id)
            {
                state.starting = None;
            }
            if let Some((starting, _)) = &state.starting {
                let waited = seconds_between(now, state.started_at.unwrap_or(now));
                if waited > 20.0 && chosen_id.as_ref() != Some(&starting.id) {
                    state.starting = None;
                }
            }
            let reported_pause = chosen
                .as_ref()
                .and_then(|session| session.play_state.as_ref())
                .and_then(|play_state| play_state.is_paused);
            if let Some((paused, _)) = state.pending_pause
                && reported_pause == Some(paused)
            {
                state.pending_pause = None;
            }
            let check_in = chosen.as_ref().and_then(|session| session.last_playback_check_in);
            let previous = state
                .session
                .as_ref()
                .and_then(|session| session.last_playback_check_in);
            if state.pending_position.is_some() && check_in != previous {
                state.pending_position = None;
            }
            state.session = chosen;
            if state.session.is_none() && state.starting.is_none() {
                state.followed = None;
            }
        }
        self.observers.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{ItemKind, RemotePlayState};
    use chrono::TimeDelta;

    fn playing(id: &str, at: f64, paused: bool, check_in: DateTime<Utc>) -> RemoteSession {
        RemoteSession {
            id: id.into(),
            device_name: Some("Laptop".into()),
            now_playing_item: Some(BaseItem {
                id: "film".into(),
                item_type: Some(ItemKind::new(ItemKind::MOVIE)),
                run_time_ticks: Some(json::from_seconds(3600.0)),
                ..Default::default()
            }),
            play_state: Some(RemotePlayState {
                position_ticks: Some(json::from_seconds(at)),
                is_paused: Some(paused),
                can_seek: Some(true),
            }),
            last_playback_check_in: Some(check_in),
            ..Default::default()
        }
    }

    fn remote(clock: Arc<Mutex<DateTime<Utc>>>) -> Arc<RemoteControl> {
        let remote = RemoteControl::new(Handle::current(), Arc::new(Diagnostics::new()));
        remote.set_clock(move || *clock.lock().unwrap());
        remote
    }

    fn start() -> DateTime<Utc> {
        DateTime::from_timestamp(1_000_000, 0).unwrap()
    }

    #[tokio::test]
    async fn counts_on_from_the_last_report_while_playing() {
        let clock = Arc::new(Mutex::new(start()));
        let remote = remote(clock.clone());
        let now = start();
        remote.apply(vec![playing("s1", 100.0, false, now - TimeDelta::seconds(4))]);
        assert_eq!(remote.position(), 104.0);
        remote.apply(vec![playing("s1", 100.0, true, now - TimeDelta::seconds(4))]);
        assert_eq!(remote.position(), 100.0);
        remote.apply(vec![playing("s1", 100.0, false, now - TimeDelta::seconds(600))]);
        assert_eq!(remote.position(), 115.0);
    }

    #[tokio::test]
    async fn what_is_asked_shows_until_a_report_agrees() {
        let clock = Arc::new(Mutex::new(start()));
        let remote = remote(clock.clone());
        remote.apply(vec![playing("s1", 100.0, false, start())]);
        remote.toggle_pause();
        assert!(remote.is_paused());
        *clock.lock().unwrap() = start() + TimeDelta::seconds(2);
        assert_eq!(remote.position(), 100.0);
        let now = *clock.lock().unwrap();
        remote.apply(vec![playing("s1", 100.0, false, now - TimeDelta::seconds(2))]);
        assert!(remote.is_paused());
        remote.apply(vec![playing("s1", 100.0, true, now)]);
        assert!(remote.is_paused());
        remote.seek(500.0);
        assert_eq!(remote.position(), 500.0);
    }

    #[tokio::test]
    async fn follows_the_device_play_on_sent_to() {
        let clock = Arc::new(Mutex::new(start()));
        let remote = remote(clock);
        let tv = RemoteSession {
            id: "tv".into(),
            device_name: Some("TV".into()),
            ..Default::default()
        };
        remote.follow(
            tv,
            BaseItem {
                id: "film".into(),
                ..Default::default()
            },
        );
        assert!(remote.is_shown() && remote.session().is_none() && remote.device_name() == "TV");
        remote.apply(vec![
            playing("laptop", 5.0, false, start() - TimeDelta::seconds(1)),
            playing("tv", 0.0, false, start()),
        ]);
        assert_eq!(remote.session().unwrap().id, "tv");
        remote.apply(Vec::new());
        assert!(!remote.is_shown());
    }

    #[tokio::test]
    async fn a_device_that_never_starts_is_given_up_after_twenty_seconds() {
        let clock = Arc::new(Mutex::new(start()));
        let remote = remote(clock.clone());
        let tv = RemoteSession {
            id: "tv".into(),
            ..Default::default()
        };
        remote.follow(tv, BaseItem::default());
        *clock.lock().unwrap() = start() + TimeDelta::seconds(10);
        remote.apply(Vec::new());
        assert!(remote.is_shown());
        *clock.lock().unwrap() = start() + TimeDelta::seconds(21);
        remote.apply(Vec::new());
        assert!(!remote.is_shown());
        assert_eq!(remote.device_name(), "the other device");
    }
}
