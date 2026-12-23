use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use chrono::{TimeZone, Utc};
use jellymc_core::lock::Attempt;
use jellymc_core::observe::Observers;
use jellymc_core::session::{ChapterMark, PlayerEvent, SessionSnapshot};
use jellymc_core::sleep_timer::SleepChoice;

use crate::bridges::{ChangeListener, subscription};
use crate::helpers::{
    UnwatchedMark, default_segment_action, initial_tracks, presentation_card_lines, presentation_unwatched, web_vtt_url,
};
use crate::models::{LockAttempt, epoch, sleep_choice, sleep_choice_name};
use crate::session::{EngineEvent, details_key};

#[derive(Default)]
struct Counter(AtomicUsize);

impl ChangeListener for Counter {
    fn changed(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[derive(Default)]
struct Owner {
    observers: Observers,
}

#[test]
fn a_subscription_hears_changes_until_it_is_dropped() {
    let owner = Arc::new(Owner::default());
    let counter = Arc::new(Counter::default());
    let held = subscription(owner.clone(), |owner| &owner.observers, counter.clone());
    owner.observers.notify();
    drop(held);
    owner.observers.notify();
    assert_eq!(counter.0.load(Ordering::SeqCst), 1);
}

#[test]
fn a_cancelled_subscription_hears_nothing_more() {
    let owner = Arc::new(Owner::default());
    let counter = Arc::new(Counter::default());
    let held = subscription(owner.clone(), |owner| &owner.observers, counter.clone());
    held.cancel();
    owner.observers.notify();
    held.cancel();
    assert_eq!(counter.0.load(Ordering::SeqCst), 0);
}

#[test]
fn a_lock_wait_is_in_seconds_since_1970() {
    let until = Utc.with_ymd_and_hms(2026, 10, 18, 19, 12, 34).unwrap();
    match LockAttempt::from(Attempt::Wait { until }) {
        LockAttempt::Wait { until: seconds } => assert_eq!(seconds, 1_792_350_754.0),
        _ => panic!("expected a wait"),
    }
    assert!(matches!(
        LockAttempt::from(Attempt::Wrong { tries_left: 3 }),
        LockAttempt::Wrong { tries_left: 3 }
    ));
    assert_eq!(epoch(until), 1_792_350_754.0);
}

#[test]
fn sleep_choices_keep_the_swift_names() {
    for choice in SleepChoice::ALL {
        assert_eq!(sleep_choice(sleep_choice_name(choice)), choice);
    }
    assert_eq!(sleep_choice_name(SleepChoice::FortyFive), "fortyFive");
    assert_eq!(sleep_choice("nonsense"), SleepChoice::Off);
}

#[test]
fn engine_events_become_player_events() {
    let position = PlayerEvent::from(EngineEvent::Position {
        seconds: 12.5,
        duration: Some(60.0),
    });
    assert_eq!(
        position,
        PlayerEvent::Position {
            seconds: 12.5,
            duration: Some(60.0)
        }
    );
    assert_eq!(
        PlayerEvent::from(EngineEvent::Paused { paused: true }),
        PlayerEvent::Paused(true)
    );
    assert_eq!(
        PlayerEvent::from(EngineEvent::Failed {
            message: "no file".into()
        }),
        PlayerEvent::Failed("no file".into())
    );
}

#[test]
fn cards_are_worded_from_the_item_json() {
    let film = r#"{"Id":"f1","Name":"The Long Field","Type":"Movie","ProductionYear":2019}"#;
    let lines = presentation_card_lines(film.into(), "poster".into(), false);
    assert_eq!(lines, vec!["The Long Field".to_string(), "2019".to_string()]);
    assert!(matches!(presentation_unwatched(film.into()), UnwatchedMark::Mark));
    assert!(matches!(presentation_unwatched("not json".into()), UnwatchedMark::None));
}

#[test]
fn a_subtitle_sidecar_is_asked_for_as_web_vtt() {
    let subtitle = r#"{"StreamIndex":3,"Url":"http://172.16.0.10:8096/Videos/a/b/Subtitles/3/0/Stream.srt?ApiKey=k","Title":"English"}"#;
    assert_eq!(
        web_vtt_url(subtitle.into()).as_deref(),
        Some("http://172.16.0.10:8096/Videos/a/b/Subtitles/3/0/Stream.vtt?ApiKey=k")
    );
    assert_eq!(web_vtt_url("{}".into()), None);
}

#[test]
fn segments_default_as_in_the_core() {
    assert_eq!(default_segment_action("Intro".into()), "ask");
    assert_eq!(default_segment_action("Commercial".into()), "skip");
}

#[test]
fn initial_tracks_read_the_source_and_preferences() {
    let source = r#"{"Id":"s1","MediaStreams":[
        {"Type":"Audio","Index":1,"Language":"eng","IsDefault":true},
        {"Type":"Subtitle","Index":2,"Language":"eng"}
    ]}"#;
    let tracks = initial_tracks("{}".into(), source.into(), None);
    assert_eq!(tracks.audio, Some(1));
    let broken = initial_tracks("{}".into(), "[]".into(), None);
    assert_eq!((broken.audio, broken.subtitle), (None, None));
}

fn snapshot() -> SessionSnapshot {
    SessionSnapshot {
        plan: None,
        position: 0.0,
        duration: 420.0,
        is_paused: false,
        is_buffering: false,
        error: None,
        segments: Vec::new(),
        skippable: None,
        next: None,
        countdown: None,
        has_ended: false,
        max_bitrate: 120_000_000,
    }
}

#[test]
fn the_details_key_ignores_progress_and_follows_the_details() {
    let base = snapshot();
    let chapters = vec![ChapterMark {
        start: 0.0,
        name: "Opening".into(),
    }];
    let key = details_key(&base, &chapters);
    let moved = SessionSnapshot {
        position: 93.5,
        is_paused: true,
        countdown: Some(4),
        ..snapshot()
    };
    assert_eq!(details_key(&moved, &chapters), key);
    let failed = SessionSnapshot {
        error: Some("no stream".into()),
        ..snapshot()
    };
    assert_ne!(details_key(&failed, &chapters), key);
    let capped = SessionSnapshot {
        max_bitrate: 10_000_000,
        ..snapshot()
    };
    assert_ne!(details_key(&capped, &chapters), key);
    assert_ne!(details_key(&base, &[]), key);
}
