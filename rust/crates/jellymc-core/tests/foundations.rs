use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

use jellymc_core::json;
use jellymc_core::models::{
    AuthenticationResult, BaseItem, Chapter, ItemKind, ItemsPage, LibraryFilters, MediaSegment, MediaSegmentKind,
    MediaSource, MediaStream, MediaStreamKind, Person, PlaybackInfoResponse, Recommendation, RemoteSession,
    TrickplayInfo, User, UserItemData,
};
use jellymc_core::playback::{PlayMethod, PlaybackPlan, PlaybackReport, TrickplayFrame};
use jellymc_core::preferences::{PlaybackPreferences, Preferences, SegmentAction, Shared, SubtitleMode, SubtitleSize};
use url::Url;

fn fixture(name: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    fs::read(path).unwrap()
}

fn stream(kind: MediaStreamKind, index: i64, language: Option<&str>, forced: bool) -> MediaStream {
    MediaStream {
        kind,
        index,
        language: language.map(str::to_string),
        is_forced: Some(forced),
        ..Default::default()
    }
}

fn source() -> MediaSource {
    MediaSource {
        id: "m".into(),
        media_streams: Some(vec![
            stream(MediaStreamKind::Video, 0, None, false),
            stream(MediaStreamKind::Audio, 1, Some("jpn"), false),
            stream(MediaStreamKind::Audio, 2, Some("eng"), false),
            stream(MediaStreamKind::Subtitle, 3, Some("eng"), true),
            stream(MediaStreamKind::Subtitle, 4, Some("eng"), false),
        ]),
        ..Default::default()
    }
}

fn dubbed_film() -> (MediaSource, BaseItem) {
    let mut source = MediaSource {
        id: "m".into(),
        default_audio_stream_index: Some(1),
        default_subtitle_stream_index: Some(3),
        ..Default::default()
    };
    source.media_streams = Some(vec![
        stream(MediaStreamKind::Video, 0, Some("und"), false),
        MediaStream {
            is_default: Some(true),
            ..stream(MediaStreamKind::Audio, 1, Some("rus"), false)
        },
        stream(MediaStreamKind::Audio, 2, Some("eng"), false),
        MediaStream {
            is_default: Some(true),
            ..stream(MediaStreamKind::Subtitle, 3, Some("rus"), false)
        },
        stream(MediaStreamKind::Subtitle, 4, Some("eng"), false),
    ]);
    let item = BaseItem {
        id: "film".into(),
        production_locations: Some(vec!["United States of America".into()]),
        ..Default::default()
    };
    (source, item)
}

fn playback_plan() -> PlaybackPlan {
    PlaybackPlan {
        item_id: "i".into(),
        source: MediaSource {
            id: "m".into(),
            ..Default::default()
        },
        play_session_id: Some("p".into()),
        method: PlayMethod::DirectPlay,
        url: Url::parse("http://example.com").unwrap(),
        start_seconds: 0.0,
        audio_index: Some(1),
        subtitle_index: None,
        external_subtitles: Vec::new(),
        transcode_reasons: Vec::new(),
        http_headers: Default::default(),
    }
}

#[test]
fn decodes_a_film_with_everything_a_detail_page_asks_for() {
    let item: BaseItem = serde_json::from_slice(&fixture("item-sintel.json")).unwrap();
    assert_eq!(item.title(), "Sintel");
    assert_eq!(item.item_type, Some(ItemKind::new(ItemKind::MOVIE)));
    let source = item.media_sources.as_ref().unwrap().first().unwrap();
    assert_eq!(source.container.as_deref(), Some("mkv"));
    assert_eq!(source.video_stream().unwrap().codec.as_deref(), Some("hevc"));
    assert_eq!(
        source
            .audio_streams()
            .iter()
            .map(|stream| stream.codec.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("opus"), Some("aac")]
    );
    assert_eq!(source.subtitle_streams().first().unwrap().codec.as_deref(), Some("ass"));
    assert_eq!(
        item.chapters
            .as_ref()
            .unwrap()
            .iter()
            .map(|chapter| chapter.name.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("Opening"), Some("The middle"), Some("Credits")]
    );
    assert_eq!(item.chapters.as_ref().unwrap()[1].start_position_ticks, 300_000_000);
    let trickplay = TrickplayFrame::info_for(&item, &source.id, 320).unwrap();
    assert_eq!(trickplay.width, 320);
    assert_eq!(trickplay.tile_width, 10);
}

#[test]
fn decodes_a_page_of_items() {
    let page: ItemsPage<BaseItem> = serde_json::from_slice(&fixture("items-movies-series.json")).unwrap();
    assert_eq!(page.total_record_count, Some(page.items.len() as i64));
    assert!(
        page.items
            .iter()
            .any(|item| { item.item_type.as_ref().is_some_and(|kind| kind.0 == ItemKind::SERIES) })
    );
    assert!(page.items.iter().all(|item| !item.id.is_empty()));
}

#[test]
fn decodes_libraries_and_server_info() {
    let views: ItemsPage<BaseItem> = serde_json::from_slice(&fixture("user-views.json")).unwrap();
    let collections: HashSet<String> = views
        .items
        .iter()
        .filter_map(|item| item.collection_type.clone())
        .collect();
    assert_eq!(
        collections,
        HashSet::from(["movies".into(), "tvshows".into(), "music".into()])
    );
    let info: jellymc_core::models::PublicSystemInfo =
        serde_json::from_slice(&fixture("system-info-public.json")).unwrap();
    assert!(
        info.version
            .as_deref()
            .is_some_and(|version| version.starts_with("12."))
    );
    assert_eq!(info.startup_wizard_completed, Some(true));
}

#[test]
fn an_unknown_kind_still_decodes() {
    let json = r#"{"Id":"x","Type":"SomethingNew","MediaStreams":[{"Type":"Hologram","Index":0}]}"#;
    let item: BaseItem = serde_json::from_str(json).unwrap();
    assert_eq!(item.item_type, Some(ItemKind::new("SomethingNew")));
    assert_eq!(item.media_streams.as_ref().unwrap()[0].kind, MediaStreamKind::Unknown);
}

#[test]
fn reads_the_servers_seven_digit_fractions() {
    let date = json::parse_date("2026-10-18T19:12:34.1234567Z").unwrap();
    assert_eq!(date.timestamp_subsec_millis(), 123);
    assert!(json::parse_date("0001-01-01T00:00:00.0000000Z").is_some());
    assert!(json::parse_date("2026-10-18T19:12:34Z").is_some());
    assert!(json::parse_date("2026-10-18T19:12:34.5").is_some());
}

#[test]
fn writes_pascal_case_keys() {
    let report = PlaybackReport::new(&playback_plan(), 12.5, true);
    let json = serde_json::to_string(&report).unwrap();
    assert!(json.contains("\"PositionTicks\":125000000"));
    assert!(json.contains("\"PlayMethod\":\"DirectPlay\""));
    assert!(json.contains("\"IsPaused\":true"));
    assert!(!json.contains("positionTicks"));
}

#[test]
fn ticks() {
    assert_eq!(json::seconds(10_000_000), 1.0);
    assert_eq!(json::from_seconds(1.5), 15_000_000);
    assert_eq!(json::clock(3725.0), "1:02:05");
    assert_eq!(json::clock(65.0), "1:05");
    assert_eq!(json::runtime(6300.0), "1 hr 45 min");
    assert_eq!(json::runtime(7200.0), "2 hr");
    assert_eq!(json::runtime(2520.0), "42 min");
}

#[test]
fn smart_subtitles_follow_the_audio() {
    let mut preferences = Preferences {
        preferred_subtitle_language: Some("eng".into()),
        preferred_audio_language: Some("jpn".into()),
        ..Default::default()
    };
    assert_eq!(preferences.initial_tracks(&source(), None), (Some(1), Some(4)));
    preferences.preferred_audio_language = Some("eng".into());
    assert_eq!(preferences.initial_tracks(&source(), None), (Some(2), Some(3)));
}

#[test]
fn automatic_audio_is_the_original_language_not_a_flagged_dub() {
    let (source, item) = dubbed_film();
    assert_eq!(
        Preferences::default().initial_tracks(&source, Some(&item)),
        (Some(2), None)
    );
    assert_eq!(Preferences::default().initial_tracks(&source, None), (Some(1), Some(3)));
    let russian = Preferences {
        preferred_audio_language: Some("rus".into()),
        ..Default::default()
    };
    assert_eq!(russian.initial_tracks(&source, Some(&item)).0, Some(1));
}

#[test]
fn a_file_whose_default_is_the_original_keeps_its_subtitles() {
    let (source, mut item) = dubbed_film();
    item.production_locations = Some(vec!["Russia".into()]);
    assert_eq!(
        Preferences::default().initial_tracks(&source, Some(&item)),
        (Some(1), Some(3))
    );
}

#[test]
fn never_means_none() {
    let preferences = Preferences {
        subtitle_mode: SubtitleMode::Never,
        ..Default::default()
    };
    assert_eq!(preferences.initial_tracks(&source(), None).1, None);
}

#[test]
fn finds_the_tile_and_the_cell() {
    let info = TrickplayInfo {
        width: 320,
        height: 180,
        tile_width: 10,
        tile_height: 10,
        thumbnail_count: 250,
        interval: 10_000,
        bandwidth: None,
    };
    assert_eq!(
        TrickplayFrame::new(&info, 0.0),
        Some(TrickplayFrame {
            tile_index: 0,
            x: 0,
            y: 0,
            width: 320,
            height: 180,
        })
    );
    let later = TrickplayFrame::new(&info, 1230.0).unwrap();
    assert_eq!((later.tile_index, later.x, later.y), (1, 960, 360));
    assert_eq!(TrickplayFrame::new(&info, 99_999.0).unwrap().tile_index, 2);
}

#[test]
fn survives_a_restart() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("preferences.json");
    assert_eq!(Preferences::load(&file), Preferences::default());
    let preferences = Preferences {
        autoplay_next: false,
        preferred_audio_language: Some("jpn".into()),
        ..Default::default()
    };
    preferences.save(&file).unwrap();
    assert_eq!(Preferences::load(&file), preferences);
}

#[test]
fn reads_what_an_older_app_saved() {
    let old = r#"{"autoplayNext":false,"subtitleMode":"sometimes","localPlayback":{"maxBitrate":20000000,"maxWidth":0,"keepASSStyling":true,"forceTranscode":false},"segmentActions":[]}"#;
    let mut read: Preferences = serde_json::from_str(old).unwrap();
    assert!(!read.autoplay_next);
    assert_eq!(read.local_playback.max_bitrate, 20_000_000);
    assert_eq!(read.remote_playback, Preferences::default().remote_playback);
    assert_eq!(read.subtitle_mode, SubtitleMode::Smart);
    assert_eq!(read.subtitle_size, SubtitleSize::Normal);
    read.subtitle_size = SubtitleSize::Large;
    let encoded = serde_json::to_vec(&read).unwrap();
    let again: Preferences = serde_json::from_slice(&encoded).unwrap();
    assert_eq!(again, read);
}

#[test]
fn only_the_shared_part_travels() {
    let swift = r#"{"SegmentActions":["Intro","skip","Outro","ask"],"AutoplayNext":false,"PreferredAudioLanguage":"jpn","PreferredSubtitleLanguage":"eng","SubtitleMode":"always","SubtitleSize":"large"}"#;
    let shared: Shared = serde_json::from_str(swift).unwrap();
    assert_eq!(
        shared.segment_actions.get(&MediaSegmentKind::Intro),
        Some(&SegmentAction::Skip)
    );
    assert_eq!(
        shared.segment_actions.get(&MediaSegmentKind::Outro),
        Some(&SegmentAction::Ask)
    );
    let mut desktop = Preferences {
        local_playback: PlaybackPreferences {
            max_bitrate: 120_000_000,
            ..Default::default()
        },
        ..Default::default()
    };
    desktop.set_shared(shared);
    assert_eq!(desktop.subtitle_mode, SubtitleMode::Always);
    assert_eq!(desktop.preferred_audio_language.as_deref(), Some("jpn"));
    assert_eq!(desktop.preferred_subtitle_language.as_deref(), Some("eng"));
    assert!(!desktop.autoplay_next);
    assert_eq!(desktop.subtitle_size, SubtitleSize::Large);
    assert_eq!(desktop.local_playback.max_bitrate, 120_000_000);
    let encoded = serde_json::to_string(&desktop.shared()).unwrap();
    assert!(encoded.contains("\"SegmentActions\":[\"Intro\",\"skip\",\"Outro\",\"ask\"]"));
    assert!(encoded.contains("\"AutoplayNext\":false"));
    assert!(!encoded.contains("segmentActions"));
}

#[test]
fn names_the_device_and_app() {
    let sessions: Vec<RemoteSession> = serde_json::from_str(
        r#"[{"Id":"s1","DeviceName":"Living Room TV","Client":"Jellyfin Android TV","DeviceId":"tv","SupportsRemoteControl":true,"PlayableMediaTypes":["Video","Audio"]}]"#,
    )
    .unwrap();
    assert_eq!(sessions[0].title(), "Living Room TV · Jellyfin Android TV");
}

#[test]
fn required_model_fields_are_enforced() {
    assert!(serde_json::from_str::<BaseItem>(r#"{"Name":"No id"}"#).is_err());
    assert!(serde_json::from_str::<MediaSource>(r#"{"Name":"No id"}"#).is_err());
    assert!(serde_json::from_str::<MediaStream>(r#"{"Index":0}"#).is_err());
    assert!(serde_json::from_str::<MediaStream>(r#"{"Type":"Audio"}"#).is_err());
    assert!(serde_json::from_str::<User>(r#"{"Name":"No id"}"#).is_err());
    assert!(serde_json::from_str::<AuthenticationResult>(r#"{"User":{"Id":"u"}}"#).is_err());
    assert!(serde_json::from_str::<Person>(r#"{"Name":"No id"}"#).is_err());
    assert!(serde_json::from_str::<Chapter>(r#"{"Name":"No start"}"#).is_err());
    assert!(serde_json::from_str::<TrickplayInfo>(r#"{"Width":320}"#).is_err());
    assert!(serde_json::from_str::<RemoteSession>(r#"{"DeviceName":"No id"}"#).is_err());
    assert!(serde_json::from_str::<MediaSegment>(r#"{"StartTicks":0,"EndTicks":1}"#).is_err());
    assert!(serde_json::from_str::<MediaSegment>(r#"{"Type":"Intro","EndTicks":1}"#).is_err());
    assert!(serde_json::from_str::<MediaSegment>(r#"{"Type":"Intro","StartTicks":0}"#).is_err());
    let page: ItemsPage<BaseItem> = serde_json::from_str("{}").unwrap();
    assert!(page.items.is_empty());
    let response: PlaybackInfoResponse = serde_json::from_str("{}").unwrap();
    assert!(response.media_sources.is_empty());
}

#[test]
fn segment_actions_use_swift_flat_array_form() {
    let swift = r#"{"segmentActions":["Intro","skip","Outro","ask"]}"#;
    let preferences: Preferences = serde_json::from_str(swift).unwrap();
    assert_eq!(
        preferences.segment_actions.get(&MediaSegmentKind::Intro),
        Some(&SegmentAction::Skip)
    );
    assert_eq!(
        preferences.segment_actions.get(&MediaSegmentKind::Outro),
        Some(&SegmentAction::Ask)
    );
    let encoded = serde_json::to_string(&preferences).unwrap();
    assert!(encoded.contains("\"segmentActions\":[\"Intro\",\"skip\",\"Outro\",\"ask\"]"));
}

#[test]
fn playback_report_omits_nil_optionals() {
    let mut plan = playback_plan();
    plan.play_session_id = None;
    plan.audio_index = None;
    let report = PlaybackReport::new(&plan, 12.5, true);
    let json = serde_json::to_string(&report).unwrap();
    assert!(!json.contains("null"));
    assert!(!json.contains("PlaySessionId"));
    assert!(!json.contains("AudioStreamIndex"));
    assert!(!json.contains("SubtitleStreamIndex"));
    assert!(!json.contains("PlaybackRate"));
}

#[test]
fn server_key_spellings_are_exact() {
    let source = MediaSource {
        id: "m".into(),
        e_tag: Some("tag".into()),
        ..Default::default()
    };
    assert!(serde_json::to_string(&source).unwrap().contains("\"ETag\":\"tag\""));
    let person = Person {
        id: "p".into(),
        person_type: Some("Actor".into()),
        ..Default::default()
    };
    assert!(serde_json::to_string(&person).unwrap().contains("\"Type\":\"Actor\""));
}

#[test]
fn pure_model_helpers_match_the_swift_behavior() {
    let data = UserItemData {
        playback_position_ticks: Some(100),
        unplayed_item_count: Some(4),
        ..Default::default()
    };
    let marked = data.marked(true);
    assert_eq!(marked.played, Some(true));
    assert_eq!(marked.playback_position_ticks, Some(0));
    assert_eq!(marked.unplayed_item_count, Some(0));
    assert_eq!(marked.played_percentage, Some(100.0));
    let filters = LibraryFilters {
        years: Some(vec![2006, 2008, 2010, 2012, 1999]),
        ..Default::default()
    };
    assert_eq!(filters.decades(), vec![2010, 2000, 1990]);
    let recommendation = Recommendation {
        recommendation_type: Some("HasLikedActor".into()),
        baseline_item_name: Some("Sintel".into()),
        ..Default::default()
    };
    assert_eq!(recommendation.title().as_deref(), Some("Top Movies Starring Sintel"));
    let episode = BaseItem {
        id: "e".into(),
        item_type: Some(ItemKind::new(ItemKind::EPISODE)),
        series_name: Some("Harbour Lights".into()),
        parent_index_number: Some(2),
        index_number: Some(3),
        index_number_end: Some(4),
        run_time_ticks: Some(10_000_000),
        user_data: Some(UserItemData {
            playback_position_ticks: Some(5_000_000),
            ..Default::default()
        }),
        ..Default::default()
    };
    assert_eq!(episode.episode_label().as_deref(), Some("S2:E3-4"));
    assert_eq!(episode.subtitle().as_deref(), Some("Harbour Lights · S2:E3-4"));
    assert_eq!(episode.progress(), Some(0.5));
    assert_eq!(MediaSegmentKind::Commercial.skip_label(), "Skip Ad");
}
