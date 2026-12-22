use chrono::Utc;
use jellymc_core::client::{DETAIL_FIELDS, DeviceIdentity, JellyfinClient, Query};
use jellymc_core::home;
use jellymc_core::json;
use jellymc_core::models::{BaseItem, ItemKind};
use jellymc_core::playback::{PlanRequest, PlayMethod, PlaybackInfoRequest, PlaybackPlan, PlaybackReport};
use jellymc_core::preferences::PlaybackPreferences;
use jellymc_core::profiles::{self, PlayerKind};
use jellymc_core::query::ItemQuery;
use jellymc_core::realtime::{Realtime, ServerMessage};
use reqwest::Method;
use tokio::sync::Mutex;

static SIGN_IN: Mutex<()> = Mutex::const_new(());

fn server() -> String {
    std::env::var("JELLYMC_TEST_SERVER").expect("JELLYMC_TEST_SERVER names the tools/testserver address")
}

async fn sign_in() -> JellyfinClient {
    let anonymous = JellyfinClient::new(server(), DeviceIdentity::new("tests", "jellymc-tests", "0"));
    anonymous.public_info().await.unwrap();
    let result = anonymous.authenticate("jellymc", "jellymc").await.unwrap();
    anonymous.signed_in(result.access_token, result.user.id)
}

async fn movie(name: &str, client: &JellyfinClient) -> BaseItem {
    let query = ItemQuery {
        recursive: true,
        include_item_types: vec![ItemKind::new(ItemKind::MOVIE)],
        search_term: Some(name.into()),
        fields: DETAIL_FIELDS.into(),
        ..Default::default()
    };
    let page = client.items(&query).await.unwrap();
    page.items
        .into_iter()
        .find(|item| item.name.as_deref() == Some(name))
        .unwrap_or_else(|| panic!("{name} is not on the test server"))
}

async fn plan(item: &BaseItem, player: PlayerKind, client: &JellyfinClient, subtitle: Option<i64>) -> PlaybackPlan {
    let mut request = PlaybackInfoRequest::new(profiles::profile(player, &PlaybackPreferences::default()));
    request.user_id = client.user_id.clone();
    request.max_streaming_bitrate = Some(120_000_000);
    request.start_time_ticks = Some(0);
    request.subtitle_stream_index = subtitle;
    request.media_source_id = Some(
        item.media_sources
            .as_ref()
            .and_then(|sources| sources.first())
            .map(|source| source.id.clone())
            .unwrap_or_else(|| item.id.clone()),
    );
    let response = client.playback_info(&item.id, &request).await.unwrap();
    PlaybackPlan::make(&item.id, &response, &PlanRequest::default(), client).unwrap()
}

#[tokio::test]
#[ignore = "needs tools/testserver and JELLYMC_TEST_SERVER"]
async fn mpv_plays_every_film_as_it_is() {
    let _serial = SIGN_IN.lock().await;
    let client = sign_in().await;
    for name in ["Big Buck Bunny", "Sintel", "Elephants Dream", "Tears of Steel"] {
        let item = movie(name, &client).await;
        let plan = plan(&item, PlayerKind::Mpv, &client, Some(-1)).await;
        assert_eq!(
            plan.method,
            PlayMethod::DirectPlay,
            "{name}: {:?}",
            plan.transcode_reasons
        );
    }
}

#[tokio::test]
#[ignore = "needs tools/testserver and JELLYMC_TEST_SERVER"]
async fn av_player_direct_plays_mp4_and_remuxes_mkv() {
    let _serial = SIGN_IN.lock().await;
    let client = sign_in().await;
    let bunny = plan(
        &movie("Big Buck Bunny", &client).await,
        PlayerKind::AvPlayer,
        &client,
        Some(-1),
    )
    .await;
    assert_eq!(bunny.method, PlayMethod::DirectPlay);

    let elephants = plan(
        &movie("Elephants Dream", &client).await,
        PlayerKind::AvPlayer,
        &client,
        Some(-1),
    )
    .await;
    assert_ne!(elephants.method, PlayMethod::DirectPlay);
    assert!(elephants.video_is_copied(), "{:?}", elephants.transcode_reasons);
    assert_eq!(elephants.method_title(), "Remux");
    assert!(elephants.url.as_str().contains(".m3u8"));
    assert!(elephants.url.as_str().contains("ApiKey="));
}

#[tokio::test]
#[ignore = "needs tools/testserver and JELLYMC_TEST_SERVER"]
async fn av_player_burns_in_styled_ass() {
    let _serial = SIGN_IN.lock().await;
    let client = sign_in().await;
    let sintel = movie("Sintel", &client).await;
    let ass = sintel.media_sources.as_ref().unwrap()[0]
        .subtitle_streams()
        .into_iter()
        .find(|stream| stream.codec.as_deref() == Some("ass"))
        .unwrap();
    let plan = plan(&sintel, PlayerKind::AvPlayer, &client, Some(ass.index)).await;
    assert_eq!(plan.method, PlayMethod::Transcode);
    assert!(!plan.video_is_copied());
    let url = plan.url.as_str();
    assert!(url.contains(&format!("SubtitleStreamIndex={}", ass.index)), "{url}");
    assert!(url.contains("SubtitleMethod=Encode"), "{url}");
}

#[tokio::test]
#[ignore = "needs tools/testserver and JELLYMC_TEST_SERVER"]
async fn the_server_takes_our_reports() {
    let _serial = SIGN_IN.lock().await;
    let client = sign_in().await;
    let item = movie("Big Buck Bunny", &client).await;
    let plan = plan(&item, PlayerKind::Mpv, &client, Some(-1)).await;
    let report = PlaybackReport::new(&plan, 30.0, false);
    for path in [
        "Sessions/Playing",
        "Sessions/Playing/Progress",
        "Sessions/Playing/Stopped",
    ] {
        client
            .send_no_content_body(Method::POST, path, Query::new(), &report)
            .await
            .unwrap();
    }
    let after = client.item(&item.id).await.unwrap();
    assert_eq!(after.user_data.unwrap().playback_position_ticks, Some(300_000_000));
    let before = item.user_data.unwrap_or_default();
    client
        .set_position(
            before.playback_position_ticks.map(json::seconds).unwrap_or(0.0),
            Some(before.played.unwrap_or(false)),
            before.last_played_date.unwrap_or_else(Utc::now),
            &item.id,
        )
        .await
        .unwrap();
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs tools/testserver and JELLYMC_TEST_SERVER"]
async fn the_socket_hears_the_server() {
    let _serial = SIGN_IN.lock().await;
    let client = sign_in().await;
    let diagnostics = std::sync::Arc::new(jellymc_core::diagnostics::Diagnostics::new());
    let realtime = Realtime::new(tokio::runtime::Handle::current(), diagnostics.clone());
    let heard = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let log = heard.clone();
    realtime.on_message(move |message| log.lock().unwrap().push(message));
    realtime.connect(client);
    for _ in 0..100 {
        if realtime.is_connected() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    assert!(realtime.is_connected(), "{}", diagnostics.text());
    assert!(
        heard
            .lock()
            .unwrap()
            .iter()
            .any(|message| matches!(message, ServerMessage::ForceKeepAlive { .. }))
    );
    realtime.disconnect();
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs tools/testserver and JELLYMC_TEST_SERVER"]
async fn home_rows_and_segments() {
    let _serial = SIGN_IN.lock().await;
    let client = sign_in().await;
    let views = client.user_views().await.unwrap();
    let kinds: Vec<&str> = views
        .iter()
        .filter_map(|view| view.collection_type.as_deref())
        .collect();
    assert!(kinds.contains(&"movies") && kinds.contains(&"tvshows"), "{kinds:?}");
    assert!(
        views
            .iter()
            .filter(|view| home::is_shown(view))
            .all(|view| view.collection_type.as_deref() != Some("music"))
    );
    for view in &views {
        client.latest(&view.id, 20).await.unwrap();
    }
    client.next_up(None, None, 24).await.unwrap();
    client.resume(None, 24, "Video").await.unwrap();
    let sintel = movie("Sintel", &client).await;
    assert!(client.media_segments(&sintel.id).await.unwrap().is_empty());

    let cache = tempfile::tempdir().unwrap();
    let model = home::HomeModel::new(
        cache.path(),
        std::sync::Arc::new(jellymc_core::diagnostics::Diagnostics::new()),
    );
    model.load(&client, true).await;
    let snapshot = model.snapshot();
    assert!(snapshot.error.is_none(), "{:?}", snapshot.error);
    assert!(snapshot.rows.iter().any(|row| row.id.starts_with("added-")));
}
