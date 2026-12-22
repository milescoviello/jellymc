use super::*;
use crate::secrets::FileSecrets;

struct Fixture {
    secrets: Arc<FileSecrets>,
    clock: Arc<Mutex<DateTime<Utc>>>,
    file: PathBuf,
    _temp: tempfile::TempDir,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        Self {
            secrets: Arc::new(FileSecrets::new(temp.path().to_path_buf())),
            clock: Arc::new(Mutex::new(DateTime::from_timestamp(1_000_000, 0).unwrap())),
            file: temp.path().join("app-lock.json"),
            _temp: temp,
        }
    }

    fn lock(&self) -> AppLock {
        let lock = AppLock::new(self.secrets.clone(), self.file.clone());
        let clock = self.clock.clone();
        lock.set_clock(move || *clock.lock().unwrap());
        lock
    }

    fn pin(&self) -> Option<String> {
        secrets::load_pin(self.secrets.as_ref())
    }

    fn now(&self) -> DateTime<Utc> {
        *self.clock.lock().unwrap()
    }

    fn advance(&self, seconds: i64) {
        *self.clock.lock().unwrap() += TimeDelta::seconds(seconds);
    }
}

#[test]
fn locks_on_open_only_with_a_pin() {
    let fixture = Fixture::new();
    assert!(!fixture.lock().snapshot().is_locked);
    fixture.lock().set_pin("2580");
    assert_eq!(fixture.pin().as_deref(), Some("2580"));
    let opened = fixture.lock();
    assert!(opened.snapshot().is_enabled && opened.snapshot().is_locked);
    assert_eq!(opened.attempt("2580"), Attempt::Unlocked);
    assert!(!opened.snapshot().is_locked);
}

#[test]
fn only_four_digits_make_a_pin() {
    let fixture = Fixture::new();
    let lock = fixture.lock();
    for bad in ["123", "12345", "12a4", "١٢٣٤"] {
        lock.set_pin(bad);
    }
    assert!(fixture.pin().is_none() && !lock.snapshot().is_enabled);
}

#[test]
fn wrong_pins_wait_longer_each_time_and_quitting_does_not_reset() {
    let fixture = Fixture::new();
    fixture.lock().set_pin("2580");
    let lock = fixture.lock();
    for left in (1..FREE_TRIES).rev() {
        assert_eq!(lock.attempt("0000"), Attempt::Wrong { tries_left: left });
    }
    let thirty = fixture.now() + TimeDelta::seconds(30);
    assert_eq!(lock.attempt("0000"), Attempt::Wait { until: thirty });
    assert_eq!(lock.attempt("2580"), Attempt::Wait { until: thirty });
    assert_eq!(fixture.lock().wait_until(), Some(thirty));
    fixture.advance(31);
    assert_eq!(
        lock.attempt("1111"),
        Attempt::Wait {
            until: fixture.now() + TimeDelta::seconds(60)
        }
    );
    fixture.advance(61);
    assert_eq!(lock.attempt("2580"), Attempt::Unlocked);
    assert_eq!(lock.snapshot().settings.failures, 0);
}

#[test]
fn coming_back_locks_after_the_delay() {
    let fixture = Fixture::new();
    let lock = fixture.lock();
    lock.set_pin("2580");
    lock.set_delay(LockDelay::OneMinute);
    lock.became_inactive(false);
    assert!(lock.snapshot().is_covered && !lock.snapshot().is_locked);
    lock.entered_background(false);
    fixture.advance(30);
    lock.became_active(false);
    assert!(!lock.snapshot().is_shown());
    lock.entered_background(false);
    fixture.advance(60);
    lock.became_active(false);
    assert!(lock.snapshot().is_locked && !lock.snapshot().is_covered);
    lock.attempt("2580");
    lock.set_delay(LockDelay::Immediately);
    lock.became_inactive(false);
    lock.became_active(false);
    assert!(!lock.snapshot().is_shown());
}

#[test]
fn turning_it_off_forgets_the_pin() {
    let fixture = Fixture::new();
    let lock = fixture.lock();
    lock.set_pin("2580");
    assert_eq!(lock.check("2580"), Attempt::Unlocked);
    lock.turn_off();
    assert!(fixture.pin().is_none() && !fixture.lock().snapshot().is_locked);
}

#[test]
fn nothing_locks_while_a_video_plays() {
    let fixture = Fixture::new();
    let lock = fixture.lock();
    lock.set_pin("2580");
    lock.set_delay(LockDelay::Immediately);
    lock.became_inactive(true);
    lock.entered_background(true);
    assert!(!lock.snapshot().is_shown());
    lock.became_active(true);
    assert!(!lock.snapshot().is_shown());
    lock.entered_background(true);
    lock.became_active(false);
    assert!(lock.snapshot().is_locked);
}

#[test]
fn a_desktop_window_losing_focus_is_away_but_not_hidden() {
    let fixture = Fixture::new();
    let lock = fixture.lock();
    lock.set_pin("2580");
    lock.went_away();
    assert!(!lock.snapshot().is_shown());
    fixture.advance(61);
    lock.became_active(false);
    assert!(lock.snapshot().is_locked);
}

#[test]
fn the_lock_button_locks_only_with_a_pin() {
    let fixture = Fixture::new();
    let lock = fixture.lock();
    lock.lock_now();
    assert!(!lock.snapshot().is_locked);
    lock.set_pin("2580");
    lock.lock_now();
    assert!(lock.snapshot().is_locked);
}

#[test]
fn reads_and_writes_the_settings_as_swift_did() {
    let fixture = Fixture::new();
    fs::write(&fixture.file, r#"{"delay":300,"failures":6,"blockedUntil":-977307200}"#).unwrap();
    let lock = fixture.lock();
    let settings = lock.snapshot().settings;
    assert_eq!(settings.delay, LockDelay::FiveMinutes);
    assert_eq!(settings.failures, 6);
    assert_eq!(settings.blocked_until, DateTime::from_timestamp(1_000_000, 0));
    lock.set_delay(LockDelay::FifteenMinutes);
    let written: serde_json::Value = serde_json::from_slice(&fs::read(&fixture.file).unwrap()).unwrap();
    assert_eq!(written["delay"], 900);
    assert_eq!(written["blockedUntil"], -977_307_200.0);
    fs::write(&fixture.file, r#"{"delay":42,"failures":1}"#).unwrap();
    assert_eq!(fixture.lock().snapshot().settings, LockSettings::default());
}
