use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

use jellymc_core::models::{
    BaseItem, ItemKind, LibraryFilters, MediaSegmentKind, MediaSource, MediaStreamKind, Person, Recommendation,
    RemoteSession, UserItemData,
};
use jellymc_core::playback::TrickplayFrame;
use jellymc_core::preferences::{PlaybackPreferences, Preferences, SubtitleMode, SubtitleSize};

fn fixture(name: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    fs::read(path).unwrap()
}

#[test]
fn decodes_recorded_12_2_responses() {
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

    let page: jellymc_core::models::ItemsPage<BaseItem> =
        serde_json::from_slice(&fixture("items-movies-series.json")).unwrap();
    assert_eq!(page.total_record_count, Some(page.items.len() as i64));
    assert!(
        page.items
            .iter()
            .any(|item| { item.item_type.as_ref().is_some_and(|kind| kind.0 == ItemKind::SERIES) })
    );
    assert!(page.items.iter().all(|item| !item.id.is_empty()));

    let views: jellymc_core::models::ItemsPage<BaseItem> = serde_json::from_slice(&fixture("user-views.json")).unwrap();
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
fn unknown_server_values_still_decode() {
    let json = r#"{"Id":"x","Type":"SomethingNew","MediaStreams":[{"Type":"Hologram","Index":0}]}"#;
    let item: BaseItem = serde_json::from_str(json).unwrap();
    assert_eq!(item.item_type, Some(ItemKind::new("SomethingNew")));
    assert_eq!(item.media_streams.as_ref().unwrap()[0].kind, MediaStreamKind::Unknown);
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

    let sessions: Vec<RemoteSession> = serde_json::from_str(
        r#"[{"Id":"s1","DeviceName":"Living Room TV","Client":"Jellyfin Android TV","DeviceId":"tv","SupportsRemoteControl":true,"PlayableMediaTypes":["Video","Audio"]}]"#,
    )
    .unwrap();
    assert_eq!(sessions[0].title(), "Living Room TV · Jellyfin Android TV");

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

#[test]
fn server_key_spellings_are_exact() {
    let source = MediaSource {
        id: "m".into(),
        e_tag: Some("tag".into()),
        ..Default::default()
    };
    let source_json = serde_json::to_string(&source).unwrap();
    assert!(source_json.contains("\"ETag\":\"tag\""));
    let person = Person {
        id: "p".into(),
        person_type: Some("Actor".into()),
        ..Default::default()
    };
    assert!(serde_json::to_string(&person).unwrap().contains("\"Type\":\"Actor\""));
}

#[test]
fn preferences_survive_storage_upgrade_and_roaming() {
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

    let phone = Preferences {
        local_playback: PlaybackPreferences {
            max_bitrate: 6_000_000,
            ..Default::default()
        },
        subtitle_mode: SubtitleMode::Always,
        preferred_subtitle_language: Some("eng".into()),
        autoplay_next: false,
        ..Default::default()
    };
    let sent = serde_json::to_vec(&phone.shared()).unwrap();
    let mut desktop = Preferences {
        local_playback: PlaybackPreferences {
            max_bitrate: 120_000_000,
            ..Default::default()
        },
        ..Default::default()
    };
    desktop.set_shared(serde_json::from_slice(&sent).unwrap());
    assert_eq!(desktop.subtitle_mode, SubtitleMode::Always);
    assert_eq!(desktop.preferred_subtitle_language.as_deref(), Some("eng"));
    assert!(!desktop.autoplay_next);
    assert_eq!(desktop.local_playback.max_bitrate, 120_000_000);
}
