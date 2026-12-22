use std::sync::atomic::{AtomicBool, Ordering};

use url::Url;

use super::*;
use crate::client::DeviceIdentity;
use crate::models::MediaSource;
use crate::test_server::{Request, TestServer, closed_address, empty, eventually, json};

#[derive(Default)]
struct FakeEngine {
    calls: Mutex<Vec<String>>,
    refuses_tracks: bool,
}

impl FakeEngine {
    fn refusing() -> Self {
        Self {
            refuses_tracks: true,
            ..Default::default()
        }
    }

    fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }

    fn seeks(&self) -> Vec<f64> {
        self.calls()
            .iter()
            .filter_map(|call| call.strip_prefix("seek ").and_then(|value| value.parse().ok()))
            .collect()
    }

    fn note(&self, call: String) {
        self.calls.lock().unwrap().push(call);
    }
}

impl PlayerEngine for FakeEngine {
    fn kind(&self) -> PlayerKind {
        PlayerKind::Mpv
    }

    fn load(&self, plan: &PlaybackPlan) {
        self.note(format!("load {}", plan.start_seconds));
    }

    fn play(&self) {
        self.note("play".into());
    }

    fn pause(&self) {
        self.note("pause".into());
    }

    fn seek(&self, seconds: f64) {
        self.note(format!("seek {seconds}"));
    }

    fn set_rate(&self, rate: f64) {
        self.note(format!("rate {rate}"));
    }

    fn select_audio(&self, stream_index: i64, _plan: &PlaybackPlan) -> bool {
        self.note(format!("audio {stream_index}"));
        !self.refuses_tracks
    }

    fn select_subtitle(&self, stream_index: Option<i64>, _plan: &PlaybackPlan) -> bool {
        self.note(format!("subtitle {stream_index:?}"));
        !self.refuses_tracks
    }

    fn stop(&self) {
        self.note("stop".into());
    }
}

struct Fixture {
    context: PlaybackContext,
    _temp: tempfile::TempDir,
}

fn fixture(address: &str) -> Fixture {
    let temp = tempfile::tempdir().unwrap();
    let context = PlaybackContext {
        client: JellyfinClient::new(address, DeviceIdentity::new("Test", "device-1", "0.1.0")).signed_in("t", "u"),
        outbox: Arc::new(Outbox::load(temp.path().join("outbox.json"))),
        diagnostics: Arc::new(Diagnostics::new()),
        runtime: Handle::current(),
        now_playing: Arc::new(NowPlaying::default()),
    };
    Fixture { context, _temp: temp }
}

async fn nowhere() -> Fixture {
    fixture(&closed_address().await)
}

fn item(id: &str, kind: &str) -> BaseItem {
    BaseItem {
        id: id.into(),
        item_type: Some(ItemKind::new(kind)),
        ..Default::default()
    }
}

fn local_plan(item_id: &str) -> PlaybackPlan {
    PlaybackPlan {
        item_id: item_id.into(),
        source: MediaSource {
            id: "ms".into(),
            ..Default::default()
        },
        play_session_id: None,
        method: PlayMethod::DirectPlay,
        url: Url::parse(&format!("file:///nonexistent/{item_id}.mkv")).unwrap(),
        start_seconds: 0.0,
        audio_index: None,
        subtitle_index: None,
        external_subtitles: Vec::new(),
        transcode_reasons: Vec::new(),
        http_headers: Default::default(),
    }
}

fn local(at: Option<f64>, item_id: &str) -> StartOptions {
    StartOptions {
        at,
        local: Some(local_plan(item_id)),
        ..Default::default()
    }
}

fn position(seconds: f64, duration: f64) -> PlayerEvent {
    PlayerEvent::Position {
        seconds,
        duration: Some(duration),
    }
}

fn handed_on(session: &Arc<PlaybackSession>) -> Arc<Mutex<Vec<(String, Vec<String>)>>> {
    let handed = Arc::new(Mutex::new(Vec::new()));
    let log = handed.clone();
    session.on_play_next(move |item, continuation| {
        let rest = continuation.queue.iter().map(|queued| queued.id.clone()).collect();
        log.lock().unwrap().push((item.id, rest));
    });
    handed
}

#[tokio::test(flavor = "multi_thread")]
async fn episodes_that_play_on_their_own_are_never_paused() {
    let fixture = nowhere().await;
    let engine = Arc::new(FakeEngine::default());
    let session = PlaybackSession::new(
        item("e", ItemKind::EPISODE),
        fixture.context.clone(),
        engine.clone(),
        SessionOptions::default(),
    );
    session.start(local(Some(0.0), "e")).await;
    for second in 1..=5 {
        session.handle(position(f64::from(second), 330.0));
    }
    assert!(!engine.calls().contains(&"pause".to_string()));
    session.stop();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_queue_is_what_comes_next_and_shrinks() {
    let fixture = nowhere().await;
    let options = SessionOptions {
        continuing: Continuation {
            queue: vec![item("b", ItemKind::MOVIE), item("c", ItemKind::MOVIE)],
        },
        ..Default::default()
    };
    let session = PlaybackSession::new(
        item("a", ItemKind::MOVIE),
        fixture.context.clone(),
        Arc::new(FakeEngine::default()),
        options,
    );
    session.start(local(Some(0.0), "a")).await;
    eventually(|| session.snapshot().next.is_some()).await;
    let next = session.snapshot().next.unwrap();
    assert_eq!(next.id, "b");
    let handed = handed_on(&session);
    session.play_next(next);
    assert_eq!(*handed.lock().unwrap(), [("b".to_string(), vec!["c".to_string()])]);
}

#[tokio::test(flavor = "multi_thread")]
async fn next_and_previous_like_a_player() {
    let fixture = nowhere().await;
    let film = BaseItem {
        id: "f".into(),
        run_time_ticks: Some(json::from_seconds(600.0)),
        trickplay: Some(Default::default()),
        chapters: Some(
            [0.0, 100.0, 300.0]
                .iter()
                .map(|start| crate::models::Chapter {
                    start_position_ticks: json::from_seconds(*start),
                    name: Some(format!("At {start}")),
                    image_tag: None,
                })
                .collect(),
        ),
        ..Default::default()
    };
    let engine = Arc::new(FakeEngine::default());
    let session = PlaybackSession::new(film, fixture.context.clone(), engine.clone(), SessionOptions::default());
    session.start(local(Some(0.0), "f")).await;
    eventually(|| !session.chapters().is_empty()).await;
    let starts: Vec<f64> = session.chapters().iter().map(|chapter| chapter.start).collect();
    assert_eq!(starts, [0.0, 100.0, 300.0]);
    session.handle(position(150.0, 600.0));
    assert_eq!(session.current_chapter(), Some(1));
    session.skip_chapter(true);
    assert_eq!(engine.seeks().last(), Some(&300.0));
    session.handle(position(150.0, 600.0));
    session.skip_chapter(false);
    assert_eq!(engine.seeks().last(), Some(&100.0));
    session.handle(position(101.0, 600.0));
    session.skip_chapter(false);
    assert_eq!(engine.seeks().last(), Some(&0.0));
}

fn playback_server(request: &Request) -> crate::test_server::Reply {
    match (request.method.as_str(), request.path.as_str()) {
        ("POST", "/Items/film/PlaybackInfo") => json(
            200,
            r#"{"MediaSources":[{"Id":"ms","Container":"mkv","SupportsDirectPlay":true,"MediaStreams":[{"Type":"Video","Index":0,"Codec":"hevc","Width":1920,"Height":1080},{"Type":"Audio","Index":1,"Codec":"aac","Language":"jpn"},{"Type":"Audio","Index":2,"Codec":"ac3","Language":"eng"}]}],"PlaySessionId":"ps"}"#,
        ),
        ("GET", "/Items/film") => json(200, r#"{"Id":"film","Name":"Comet","ProductionYear":2024}"#),
        ("GET", "/MediaSegments/film") => json(
            200,
            r#"{"Items":[{"Type":"Commercial","StartTicks":3000000000,"EndTicks":3300000000},{"Type":"Intro","StartTicks":100000000,"EndTicks":900000000}]}"#,
        ),
        _ => empty(),
    }
}

fn film() -> BaseItem {
    BaseItem {
        id: "film".into(),
        name: Some("Comet".into()),
        item_type: Some(ItemKind::new(ItemKind::MOVIE)),
        production_year: Some(2024),
        run_time_ticks: Some(json::from_seconds(600.0)),
        ..Default::default()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn starting_asks_the_server_and_tells_it_where_playback_ends() {
    let server = TestServer::start(playback_server).await;
    let fixture = fixture(&server.address);
    let engine = Arc::new(FakeEngine::default());
    let session = PlaybackSession::new(
        film(),
        fixture.context.clone(),
        engine.clone(),
        SessionOptions::default(),
    );
    session.start(StartOptions::default()).await;
    let snapshot = session.snapshot();
    let plan = snapshot.plan.unwrap();
    assert_eq!(plan.method, PlayMethod::DirectPlay);
    assert_eq!(plan.audio_index, Some(1));
    assert_eq!(engine.calls()[0], "load 0");
    assert!(Arc::ptr_eq(&fixture.context.now_playing.current().unwrap(), &session));
    let asked = server.find("POST", "/Items/film/PlaybackInfo")[0].json();
    assert_eq!(asked["MediaSourceId"], "film");
    assert_eq!(asked["SubtitleStreamIndex"], -1);
    assert_eq!(asked["DeviceProfile"]["Name"], "jellymc mpv");
    assert_eq!(asked["UserId"], "u");
    assert!(fixture.context.diagnostics.text().contains(
        "Comet 2024 [film]: Direct Play, mkv, video hevc 1920x1080, audio #1 aac jpn, no subtitle, from 0:00, via mpv"
    ));
    eventually(|| !server.find("POST", "/Sessions/Playing").is_empty()).await;
    session.handle(position(42.0, 600.0));
    session.stop();
    session.stop();
    assert!(fixture.context.now_playing.current().is_none());
    eventually(|| server.find("POST", "/Sessions/Playing/Stopped").len() == 1).await;
    let stopped = server.find("POST", "/Sessions/Playing/Stopped")[0].json();
    assert_eq!(stopped["PositionTicks"], 420_000_000);
    assert_eq!(stopped["PlaySessionId"], "ps");
    assert_eq!(engine.calls().iter().filter(|call| *call == "stop").count(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_track_the_engine_cannot_switch_asks_the_server_again() {
    let server = TestServer::start(playback_server).await;
    let fixture = fixture(&server.address);
    let engine = Arc::new(FakeEngine::refusing());
    let session = PlaybackSession::new(
        film(),
        fixture.context.clone(),
        engine.clone(),
        SessionOptions::default(),
    );
    session.start(StartOptions::default()).await;
    session.handle(position(90.0, 600.0));
    session.select_audio(2);
    eventually(|| server.find("POST", "/Items/film/PlaybackInfo").len() == 2).await;
    let asked = server.find("POST", "/Items/film/PlaybackInfo")[1].json();
    assert_eq!(asked["AudioStreamIndex"], 2);
    assert_eq!(asked["MediaSourceId"], "ms");
    assert_eq!(asked["StartTimeTicks"], 900_000_000);
    eventually(|| session.snapshot().plan.unwrap().audio_index == Some(2)).await;
    assert!(!server.find("POST", "/Sessions/Playing/Stopped").is_empty());
    assert!(engine.calls().contains(&"load 90".to_string()));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_track_the_engine_switches_is_only_reported() {
    let server = TestServer::start(playback_server).await;
    let fixture = fixture(&server.address);
    let session = PlaybackSession::new(
        film(),
        fixture.context.clone(),
        Arc::new(FakeEngine::default()),
        SessionOptions::default(),
    );
    session.start(StartOptions::default()).await;
    session.select_subtitle(Some(3));
    assert_eq!(session.snapshot().plan.unwrap().subtitle_index, Some(3));
    eventually(|| !server.find("POST", "/Sessions/Playing/Progress").is_empty()).await;
    assert_eq!(server.find("POST", "/Items/film/PlaybackInfo").len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn segments_ask_or_skip_as_set() {
    let server = TestServer::start(playback_server).await;
    let fixture = fixture(&server.address);
    let engine = Arc::new(FakeEngine::default());
    let session = PlaybackSession::new(
        film(),
        fixture.context.clone(),
        engine.clone(),
        SessionOptions::default(),
    );
    session.start(StartOptions::default()).await;
    eventually(|| session.snapshot().segments.len() == 2).await;
    assert_eq!(session.snapshot().segments[0].kind, MediaSegmentKind::Intro);
    session.handle(position(20.0, 600.0));
    assert_eq!(
        session.snapshot().skippable.map(|segment| segment.kind),
        Some(MediaSegmentKind::Intro)
    );
    session.skip_segment();
    assert_eq!(engine.seeks().last(), Some(&90.0));
    assert!(session.snapshot().skippable.is_none());
    session.handle(position(20.0, 600.0));
    session.dismiss_skip();
    session.handle(position(21.0, 600.0));
    assert!(session.snapshot().skippable.is_none());
    session.handle(position(305.0, 600.0));
    assert_eq!(engine.seeks().last(), Some(&330.0));
    session.handle(position(306.0, 600.0));
    assert_eq!(engine.seeks().iter().filter(|seek| **seek == 330.0).count(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_end_moves_on_unless_the_sleep_timer_stops_it() {
    let fixture = nowhere().await;
    let options = || SessionOptions {
        continuing: Continuation {
            queue: vec![item("b", ItemKind::EPISODE)],
        },
        ..Default::default()
    };
    let session = PlaybackSession::new(
        item("a", ItemKind::EPISODE),
        fixture.context.clone(),
        Arc::new(FakeEngine::default()),
        options(),
    );
    session.start(local(Some(0.0), "a")).await;
    eventually(|| session.snapshot().next.is_some()).await;
    let handed = handed_on(&session);
    session.handle(PlayerEvent::Ended);
    assert_eq!(handed.lock().unwrap().len(), 1);

    let stopped = PlaybackSession::new(
        item("a", ItemKind::EPISODE),
        fixture.context.clone(),
        Arc::new(FakeEngine::default()),
        options(),
    );
    stopped.start(local(Some(0.0), "a")).await;
    eventually(|| stopped.snapshot().next.is_some()).await;
    let handed = handed_on(&stopped);
    let finished = Arc::new(AtomicBool::new(false));
    let flag = finished.clone();
    stopped.on_finished(move || flag.store(true, Ordering::SeqCst));
    stopped.stops_at_end(|| true);
    stopped.handle(PlayerEvent::Ended);
    assert!(handed.lock().unwrap().is_empty());
    assert!(finished.load(Ordering::SeqCst));
    assert!(stopped.snapshot().has_ended);
}

#[tokio::test(start_paused = true)]
async fn the_countdown_plays_the_next_episode_thirty_seconds_before_the_end() {
    let fixture = nowhere().await;
    let options = SessionOptions {
        continuing: Continuation {
            queue: vec![item("b", ItemKind::EPISODE)],
        },
        ..Default::default()
    };
    let session = PlaybackSession::new(
        item("a", ItemKind::EPISODE),
        fixture.context.clone(),
        Arc::new(FakeEngine::default()),
        options,
    );
    session.start(local(Some(0.0), "a")).await;
    eventually(|| session.snapshot().next.is_some()).await;
    let handed = handed_on(&session);
    session.handle(position(500.0, 600.0));
    assert_eq!(session.countdown_start(), Some(570.0));
    assert_eq!(session.snapshot().countdown, None);
    session.handle(position(571.0, 600.0));
    assert_eq!(session.snapshot().countdown, Some(10));
    tokio::time::sleep(Duration::from_millis(3500)).await;
    assert_eq!(session.snapshot().countdown, Some(7));
    tokio::time::sleep(Duration::from_secs(8)).await;
    assert_eq!(handed.lock().unwrap().len(), 1);
    assert_eq!(session.snapshot().countdown, None);
}

#[tokio::test(start_paused = true)]
async fn a_cancelled_countdown_stays_cancelled() {
    let fixture = nowhere().await;
    let options = SessionOptions {
        continuing: Continuation {
            queue: vec![item("b", ItemKind::EPISODE)],
        },
        ..Default::default()
    };
    let session = PlaybackSession::new(
        item("a", ItemKind::EPISODE),
        fixture.context.clone(),
        Arc::new(FakeEngine::default()),
        options,
    );
    session.start(local(Some(0.0), "a")).await;
    eventually(|| session.snapshot().next.is_some()).await;
    let handed = handed_on(&session);
    let finished = Arc::new(AtomicBool::new(false));
    let flag = finished.clone();
    session.on_finished(move || flag.store(true, Ordering::SeqCst));
    session.handle(position(575.0, 600.0));
    session.cancel_countdown();
    session.handle(position(580.0, 600.0));
    tokio::time::sleep(Duration::from_secs(15)).await;
    assert!(handed.lock().unwrap().is_empty());
    session.handle(PlayerEvent::Ended);
    assert!(handed.lock().unwrap().is_empty());
    assert!(finished.load(Ordering::SeqCst));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_downloaded_file_keeps_its_place_in_the_outbox() {
    let fixture = nowhere().await;
    fixture.context.outbox.add("f", 77.0, 1000.0);
    let engine = Arc::new(FakeEngine::default());
    let session = PlaybackSession::new(
        item("f", ItemKind::MOVIE),
        fixture.context.clone(),
        engine.clone(),
        SessionOptions::default(),
    );
    session.start(local(None, "f")).await;
    assert_eq!(engine.calls()[0], "load 77");
    session.handle(position(120.0, 1000.0));
    session.handle(PlayerEvent::Paused(true));
    assert_eq!(fixture.context.outbox.position("f"), Some(120.0));
    session.handle(position(130.0, 1000.0));
    session.stop();
    assert_eq!(fixture.context.outbox.position("f"), Some(130.0));
    assert!(
        fixture
            .context
            .diagnostics
            .text()
            .contains("Untitled: downloaded file via mpv")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn engine_failures_are_shown_and_logged() {
    let fixture = nowhere().await;
    let session = PlaybackSession::new(
        film(),
        fixture.context.clone(),
        Arc::new(FakeEngine::default()),
        SessionOptions::default(),
    );
    session.start(StartOptions::default()).await;
    assert!(session.snapshot().error.is_some());
    assert!(session.snapshot().plan.is_none());
    session.handle(PlayerEvent::Failed("no decoder".into()));
    assert_eq!(session.snapshot().error.as_deref(), Some("no decoder"));
    assert!(
        fixture
            .context
            .diagnostics
            .text()
            .contains("Comet 2024: engine: no decoder")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn seeking_stays_inside_the_film() {
    let fixture = nowhere().await;
    let engine = Arc::new(FakeEngine::default());
    let session = PlaybackSession::new(
        film(),
        fixture.context.clone(),
        engine.clone(),
        SessionOptions::default(),
    );
    session.start(local(Some(0.0), "film")).await;
    session.seek(-5.0);
    session.seek(5000.0);
    session.skip(-30.0);
    assert_eq!(engine.seeks(), [0.0, 599.0, 569.0]);
    session.handle(PlayerEvent::Paused(true));
    session.toggle_pause();
    assert_eq!(engine.calls().last().map(String::as_str), Some("play"));
}

#[test]
fn episodes_read_as_show_and_number() {
    let episode = BaseItem {
        name: Some("Pilot".into()),
        series_name: Some("Orbit".into()),
        index_number: Some(1),
        parent_index_number: Some(1),
        ..item("e", ItemKind::EPISODE)
    };
    let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
    let context = PlaybackContext {
        client: JellyfinClient::new(
            "http://jelly.lan:8096",
            DeviceIdentity::new("Test", "device-1", "0.1.0"),
        ),
        outbox: Arc::new(Outbox::load(std::env::temp_dir().join("jellymc-unused-outbox.json"))),
        diagnostics: Arc::new(Diagnostics::new()),
        runtime: runtime.handle().clone(),
        now_playing: Arc::new(NowPlaying::default()),
    };
    let session = PlaybackSession::new(
        episode,
        context,
        Arc::new(FakeEngine::default()),
        SessionOptions::default(),
    );
    assert_eq!(session.title(), "Orbit");
    assert_eq!(session.log_name(), "Orbit S1:E1 · Pilot");
}

#[tokio::test(flavor = "multi_thread")]
async fn previews_come_from_the_playing_sources_tiles() {
    let fixture = nowhere().await;
    let info = TrickplayInfo {
        width: 320,
        height: 180,
        tile_width: 10,
        tile_height: 10,
        thumbnail_count: 250,
        interval: 10_000,
        bandwidth: None,
    };
    let film = BaseItem {
        id: "film".into(),
        trickplay: Some(
            [("ms".to_string(), [("320".to_string(), info)].into_iter().collect())]
                .into_iter()
                .collect(),
        ),
        ..Default::default()
    };
    let session = PlaybackSession::new(
        film,
        fixture.context.clone(),
        Arc::new(FakeEngine::default()),
        SessionOptions::default(),
    );
    assert!(session.preview(10.0).is_none());
    session.start(local(Some(0.0), "film")).await;
    eventually(|| session.preview(0.0).is_some()).await;
    let preview = session.preview(1230.0).unwrap();
    assert_eq!(
        preview.frame,
        TrickplayFrame {
            tile_index: 1,
            x: 960,
            y: 360,
            width: 320,
            height: 180,
        }
    );
    assert!(
        preview
            .tile
            .as_str()
            .contains("/Videos/film/Trickplay/320/1.jpg?mediaSourceId=ms")
    );
    assert!(preview.tile.as_str().contains("ApiKey=t"));
}
