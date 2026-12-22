use std::sync::Mutex as StdMutex;

use super::http::HttpDownloader;
use super::*;
use crate::client::DeviceIdentity;
use crate::test_server::{TestServer, eventually, json};

fn client() -> JellyfinClient {
    JellyfinClient::new(
        "http://jelly.lan:8096",
        DeviceIdentity::new("Test", "device-1", "0.1.0"),
    )
    .signed_in("secret-token", "user-1")
}

fn stream(kind: MediaStreamKind, index: i64, codec: &str) -> MediaStream {
    MediaStream {
        kind,
        index,
        codec: Some(codec.into()),
        ..Default::default()
    }
}

fn item(container: &str, video: &str, audio: &str, subtitles: &[(&str, bool)]) -> BaseItem {
    let mut streams = vec![
        stream(MediaStreamKind::Video, 0, video),
        stream(MediaStreamKind::Audio, 1, audio),
    ];
    for (offset, (codec, text)) in subtitles.iter().enumerate() {
        streams.push(MediaStream {
            is_text_subtitle_stream: Some(*text),
            ..stream(MediaStreamKind::Subtitle, 2 + offset as i64, codec)
        });
    }
    BaseItem {
        id: "film".into(),
        media_sources: Some(vec![MediaSource {
            id: "ms".into(),
            container: Some(container.into()),
            bitrate: Some(8_000_000),
            media_streams: Some(streams),
            ..Default::default()
        }]),
        ..Default::default()
    }
}

#[test]
fn keeps_what_the_player_can_open_and_converts_the_rest() {
    assert_eq!(
        DownloadPlanner::quality(
            &item("mov,mp4,m4a", "h264", "aac", &[]),
            PlayerKind::AvPlayer,
            20_000_000
        ),
        DownloadQuality::Original
    );
    assert_eq!(
        DownloadPlanner::quality(&item("mkv", "hevc", "opus", &[]), PlayerKind::AvPlayer, 20_000_000),
        DownloadQuality::Converted { bitrate: 8_000_000 }
    );
    assert_eq!(
        DownloadPlanner::quality(&item("mkv", "hevc", "truehd", &[]), PlayerKind::Mpv, 20_000_000),
        DownloadQuality::Original
    );
}

#[test]
fn asks_for_the_right_files() {
    let film = item("mkv", "hevc", "opus", &[("subrip", true), ("pgssub", false)]);
    let record = DownloadRecord::new(
        film,
        "ms".into(),
        DownloadQuality::Converted { bitrate: 6_000_000 },
        Utc::now(),
    );
    let url = DownloadPlanner::url(&record, &client()).unwrap().to_string();
    assert!(url.contains("/Videos/film/stream.mp4?"));
    assert!(url.contains("videoCodec=hevc"));
    assert!(url.contains("videoBitRate=6000000"));
    assert!(url.contains("ApiKey=secret-token"));
    let original = DownloadRecord {
        quality: DownloadQuality::Original,
        ..record.clone()
    };
    assert!(
        DownloadPlanner::url(&original, &client())
            .unwrap()
            .as_str()
            .contains("/Items/film/Download?ApiKey=")
    );
    let subtitles = DownloadPlanner::subtitle_urls(&record, &client());
    let indexes: Vec<i64> = subtitles.iter().map(|(stream, _)| stream.index).collect();
    assert_eq!(indexes, [2]);
    assert!(subtitles[0].1.as_str().contains("/Subtitles/2/0/Stream.vtt"));
}

#[test]
fn estimates_a_conversions_size() {
    let mut film = item("mkv", "hevc", "opus", &[]);
    film.run_time_ticks = Some(ticks::from_seconds(3600.0));
    let mut record = DownloadRecord::new(
        film,
        "ms".into(),
        DownloadQuality::Converted { bitrate: 8_000_000 },
        Utc::now(),
    );
    record.state = DownloadState::Downloading;
    assert_eq!(DownloadPlanner::expected_bytes(&record), Some(3_600_000_000));
    record.quality = DownloadQuality::Original;
    assert_eq!(DownloadPlanner::expected_bytes(&record), None);
}

#[test]
fn says_what_it_is() {
    let episode = BaseItem {
        id: "e1".into(),
        item_type: Some(ItemKind::new(ItemKind::EPISODE)),
        name: Some("Pilot".into()),
        series_name: Some("Pioneer One".into()),
        parent_index_number: Some(1),
        index_number: Some(2),
        ..Default::default()
    };
    let mut record = DownloadRecord::new(
        episode,
        "ms".into(),
        DownloadQuality::Converted { bitrate: 8_000_000 },
        Utc::now(),
    );
    record.state = DownloadState::Downloading;
    record.progress = 0.42;
    assert!(record.title().starts_with("Pioneer One · "));
    assert!(record.title().ends_with("Pilot"));
    assert_eq!(record.status(), "Downloading · 42%");
    record.state = DownloadState::Done;
    assert_eq!(record.status(), "Converted, 8 Mbps");
    record.state = DownloadState::Failed("No space".into());
    assert_eq!(record.status(), "Failed: No space");
}

#[test]
fn reads_the_index_swift_wrote() {
    let swift = r#"[{"Item":{"Id":"film","Name":"Comet"},"MediaSourceId":"ms","Quality":{"Converted":{"Bitrate":8000000}},"State":{"Failed":{"_0":"No space"}},"Progress":0.5,"Subtitles":[{"StreamIndex":2,"File":"film/subtitle-2.vtt","Title":"English"}],"AddedAt":"2026-12-20T18:00:00.000Z"},{"Item":{"Id":"other"},"MediaSourceId":"ms2","Quality":{"Original":{}},"State":{"Done":{}},"Progress":1,"Bytes":1024,"File":"other/media.mkv","Subtitles":[],"AddedAt":"2026-12-21T18:00:00.000Z"}]"#;
    let records: Vec<DownloadRecord> = serde_json::from_str(swift).unwrap();
    assert_eq!(records[0].quality, DownloadQuality::Converted { bitrate: 8_000_000 });
    assert_eq!(records[0].state, DownloadState::Failed("No space".into()));
    assert_eq!(records[0].subtitles[0].language, None);
    assert_eq!(records[1].state, DownloadState::Done);
    assert_eq!(records[1].file.as_deref(), Some("other/media.mkv"));
    let written = serde_json::to_value(&records).unwrap();
    assert_eq!(written[0]["State"], serde_json::json!({"Failed": {"_0": "No space"}}));
    assert_eq!(written[1]["Quality"], serde_json::json!({"Original": {}}));
    assert_eq!(written[0]["AddedAt"], "2026-12-20T18:00:00.000Z");
    assert!(written[0].get("Bytes").is_none());
}

#[derive(Default)]
struct FakeDownloader {
    events: StdMutex<Option<Weak<dyn DownloadEvents>>>,
    started: StdMutex<Vec<(String, String)>>,
    cancelled: StdMutex<Vec<String>>,
    running: StdMutex<Vec<String>>,
}

impl FakeDownloader {
    fn events(&self) -> Arc<dyn DownloadEvents> {
        self.events.lock().unwrap().clone().unwrap().upgrade().unwrap()
    }

    fn started(&self) -> Vec<String> {
        self.started.lock().unwrap().iter().map(|(id, _)| id.clone()).collect()
    }
}

impl Downloader for FakeDownloader {
    fn attach(&self, events: Weak<dyn DownloadEvents>) {
        *self.events.lock().unwrap() = Some(events);
    }

    fn start(&self, id: &str, url: &Url) {
        self.started.lock().unwrap().push((id.into(), url.to_string()));
    }

    fn cancel(&self, id: &str) {
        self.cancelled.lock().unwrap().push(id.into());
    }

    fn running_ids(&self) -> Vec<String> {
        self.running.lock().unwrap().clone()
    }
}

fn store(root: &Path, downloader: Arc<FakeDownloader>) -> Arc<DownloadStore> {
    DownloadStore::new(
        root.to_path_buf(),
        downloader,
        Arc::new(Diagnostics::new()),
        Handle::current(),
    )
}

fn episode(id: &str) -> BaseItem {
    BaseItem {
        id: id.into(),
        name: Some(format!("Episode {id}")),
        item_type: Some(ItemKind::new(ItemKind::EPISODE)),
        media_sources: Some(vec![MediaSource {
            id: format!("{id}-ms"),
            container: Some("mkv".into()),
            ..Default::default()
        }]),
        ..Default::default()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn one_at_a_time_oldest_first_once_connected() {
    let temp = tempfile::tempdir().unwrap();
    let downloader = Arc::new(FakeDownloader::default());
    let store = store(temp.path(), downloader.clone());
    store.download(episode("a"), DownloadQuality::Original);
    store.download(episode("b"), DownloadQuality::Original);
    assert!(downloader.started().is_empty());
    store.connect(Some(client()));
    assert_eq!(downloader.started(), ["a"]);
    assert_eq!(store.record("a").unwrap().state, DownloadState::Downloading);
    downloader
        .events()
        .finished("a", Err("The server answered 500 to the download.".into()));
    assert_eq!(
        store.record("a").unwrap().status(),
        "Failed: The server answered 500 to the download."
    );
    assert_eq!(downloader.started(), ["a", "b"]);
    store.remove("b");
    assert_eq!(*downloader.cancelled.lock().unwrap(), ["b"]);
    store.retry("a");
    assert_eq!(downloader.started(), ["a", "b", "a"]);
    assert_eq!(store.all().len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_lost_download_starts_again_and_a_running_one_carries_on() {
    let temp = tempfile::tempdir().unwrap();
    let mut lost = DownloadRecord::new(episode("lost"), "lost-ms".into(), DownloadQuality::Original, Utc::now());
    lost.state = DownloadState::Downloading;
    let mut running = DownloadRecord::new(
        episode("running"),
        "running-ms".into(),
        DownloadQuality::Original,
        Utc::now(),
    );
    running.state = DownloadState::Downloading;
    fs::write(
        temp.path().join("index.json"),
        serde_json::to_vec(&vec![lost, running]).unwrap(),
    )
    .unwrap();
    let downloader = Arc::new(FakeDownloader::default());
    downloader.running.lock().unwrap().push("running".into());
    let store = store(temp.path(), downloader.clone());
    assert_eq!(store.record("lost").unwrap().state, DownloadState::Queued);
    assert_eq!(store.record("running").unwrap().state, DownloadState::Downloading);
    store.connect(Some(client()));
    assert!(downloader.started().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn progress_moves_a_percent_at_a_time_or_by_the_bytes() {
    let temp = tempfile::tempdir().unwrap();
    let downloader = Arc::new(FakeDownloader::default());
    let store = store(temp.path(), downloader.clone());
    let mut film = episode("a");
    film.run_time_ticks = Some(ticks::from_seconds(100.0));
    store.download(film, DownloadQuality::Converted { bitrate: 8_000_000 });
    store.connect(Some(client()));
    let events = downloader.events();
    events.progressed("a", 0.0, Some(50_000_000));
    assert_eq!(store.record("a").unwrap().progress, 0.5);
    events.progressed("a", 0.0, Some(50_100_000));
    assert_eq!(store.record("a").unwrap().bytes, Some(50_000_000));
    events.progressed("a", 0.0, Some(200_000_000));
    assert_eq!(store.record("a").unwrap().progress, 0.99);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_finished_file_gets_its_subtitles_and_picture_then_plays_offline() {
    let server = TestServer::start(|request| match request.path.as_str() {
        "/Videos/film/ms/Subtitles/2/0/Stream.vtt" => json(200, "WEBVTT\n\n00:00:01.000 --> 00:00:02.000\nHello"),
        "/Items/film/Images/Primary" => json(200, "jpeg"),
        _ => json(404, ""),
    })
    .await;
    let temp = tempfile::tempdir().unwrap();
    let downloader = Arc::new(FakeDownloader::default());
    let store = store(temp.path(), downloader.clone());
    let mut film = item("mkv", "hevc", "opus", &[("subrip", true), ("pgssub", false)]);
    film.image_tags = Some([("Primary".to_string(), "tag".to_string())].into_iter().collect());
    film.media_sources.as_mut().unwrap()[0].path = Some("/media/Comet (2024).mkv".into());
    store.download(film, DownloadQuality::Original);
    let client = JellyfinClient::new(server.address.clone(), DeviceIdentity::new("Test", "device-1", "0.1.0"))
        .signed_in("secret-token", "user-1");
    store.connect(Some(client));
    let staged = temp.path().join("staged");
    fs::write(&staged, b"matroska").unwrap();
    downloader.events().finished("film", Ok(staged));
    eventually(|| store.record("film").is_some_and(|record| record.is_done())).await;
    let record = store.record("film").unwrap();
    assert_eq!(record.file.as_deref(), Some("film/media.mkv"));
    assert_eq!(record.bytes, Some(8));
    assert_eq!(record.subtitles.len(), 1);
    assert_eq!(record.art.as_deref(), Some("film/art.jpg"));
    assert_eq!(record.status(), "Original · 8 bytes");
    let plan = store.local_plan("film", 42.0).unwrap();
    assert_eq!(
        plan.url,
        Url::from_file_path(temp.path().join("film/media.mkv")).unwrap()
    );
    assert_eq!(plan.start_seconds, 42.0);
    assert_eq!(plan.audio_index, Some(1));
    assert_eq!(plan.external_subtitles[0].stream_index, 2);
    let subtitle = plan
        .subtitle_streams()
        .into_iter()
        .find(|stream| stream.index == 2)
        .unwrap();
    assert_eq!(subtitle.delivery_method.as_deref(), Some("External"));
    let reloaded = DownloadStore::new(
        temp.path().to_path_buf(),
        Arc::new(FakeDownloader::default()),
        Arc::new(Diagnostics::new()),
        Handle::current(),
    );
    assert!(reloaded.record("film").unwrap().is_done());
    store.remove("film");
    assert!(!temp.path().join("film").exists());
    assert!(store.local_plan("film", 0.0).is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_http_downloader_stages_the_file_and_reports_failures() {
    let server = TestServer::start(|request| match request.path.as_str() {
        "/Items/film/Download" => json(200, "the whole film"),
        _ => json(403, ""),
    })
    .await;
    let temp = tempfile::tempdir().unwrap();
    let downloader = Arc::new(HttpDownloader::new(temp.path().to_path_buf(), Handle::current()));
    let store = DownloadStore::new(
        temp.path().to_path_buf(),
        downloader,
        Arc::new(Diagnostics::new()),
        Handle::current(),
    );
    let client = JellyfinClient::new(server.address.clone(), DeviceIdentity::new("Test", "device-1", "0.1.0"))
        .signed_in("secret-token", "user-1");
    store.download(item("mkv", "hevc", "opus", &[]), DownloadQuality::Original);
    let mut refused = episode("refused");
    refused.media_sources.as_mut().unwrap()[0].container = Some("mp4".into());
    store.download(refused, DownloadQuality::Converted { bitrate: 4_000_000 });
    store.connect(Some(client));
    eventually(|| store.record("film").is_some_and(|record| record.is_done())).await;
    assert_eq!(fs::read(temp.path().join("film/media.mkv")).unwrap(), b"the whole film");
    eventually(|| {
        store
            .record("refused")
            .is_some_and(|record| matches!(record.state, DownloadState::Failed(_)))
    })
    .await;
    assert_eq!(
        store.record("refused").unwrap().status(),
        "Failed: The server answered 403 to the download."
    );
    let leftovers: Vec<_> = fs::read_dir(temp.path())
        .unwrap()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_name().to_string_lossy().starts_with(".staging"))
        .collect();
    assert!(leftovers.is_empty());
}
