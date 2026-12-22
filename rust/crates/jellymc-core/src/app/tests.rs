use std::sync::atomic::{AtomicBool, Ordering};

use super::*;
use crate::secrets::FileSecrets;
use crate::test_server::{Request, TestServer, closed_address, empty, eventually, json};

struct Fixture {
    app: Arc<AppState>,
    secrets: Arc<FileSecrets>,
    _temp: tempfile::TempDir,
}

fn fixture() -> Fixture {
    let temp = tempfile::tempdir().unwrap();
    let paths = Paths::new(temp.path().join("data"), temp.path().join("cache"));
    paths.bootstrap().unwrap();
    let secrets = Arc::new(FileSecrets::new(paths.root.clone()));
    let downloader = Arc::new(crate::downloads::http::HttpDownloader::new(
        paths.root.join("downloads"),
        Handle::current(),
    ));
    let services = AppServices {
        paths,
        device: DeviceIdentity::new("Test", "device-1", "0.1.0"),
        secrets: secrets.clone(),
        diagnostics: Arc::new(Diagnostics::new()),
        downloader,
    };
    Fixture {
        app: AppState::new(services, Handle::current()),
        secrets,
        _temp: temp,
    }
}

fn stored(addresses: Vec<String>) -> StoredSession {
    StoredSession {
        addresses,
        server_id: "server-1".into(),
        server_name: Some("Old Name".into()),
        server_version: None,
        user_id: "user-1".into(),
        user_name: None,
        user_image_tag: None,
        is_administrator: None,
        token: "secret-token".into(),
    }
}

fn server(request: &Request, roaming: Option<&str>, token_accepted: bool) -> crate::test_server::Reply {
    match (request.method.as_str(), request.path.as_str()) {
        ("GET", "/System/Info/Public") => json(
            200,
            r#"{"ServerName":"Test Server","Version":"12.2.0","Id":"server-1"}"#,
        ),
        ("GET", "/Users/Me") if token_accepted => json(
            200,
            r#"{"Id":"user-1","Name":"viewer","PrimaryImageTag":"face","Policy":{"IsAdministrator":true}}"#,
        ),
        ("GET", "/Users/Me") => json(401, ""),
        ("POST", "/Users/AuthenticateByName") => json(
            200,
            r#"{"User":{"Id":"user-1","Name":"viewer","Policy":{"IsAdministrator":false}},"AccessToken":"new-token","ServerId":"server-1"}"#,
        ),
        ("GET", "/Items") => json(200, r#"{"Items":[{"Id":"p1","Name":"Weekend","Type":"Playlist"}]}"#),
        ("GET", "/DisplayPreferences/jellymc") => match roaming {
            Some(settings) => json(
                200,
                &serde_json::json!({"CustomPrefs": {"jellymc": settings}}).to_string(),
            ),
            None => json(200, r#"{"CustomPrefs":{}}"#),
        },
        _ => empty(),
    }
}

#[test]
fn local_addresses_are_home() {
    assert!(is_local("172.20.1.1"));
    assert!(is_local("169.254.3.4"));
    assert!(is_local("nas"));
    assert!(is_local("media.lan"));
    assert!(!is_local("172.32.1.1"));
    assert!(!is_local("203.0.113.7"));
    assert!(!is_local("jelly.example.com"));
    assert!(is_private_range(192, 168));
    assert!(is_private_range(10, 0));
    assert!(!is_private_range(100, 120));
    assert!(!is_private_range(192, 169));
}

#[test]
fn the_desktop_takes_volume_and_screen_commands() {
    let commands = remote_commands();
    assert_eq!(
        commands[..5],
        [
            "Play",
            "PlayState",
            "SetAudioStreamIndex",
            "SetSubtitleStreamIndex",
            "DisplayMessage"
        ]
    );
    assert!(commands.contains(&"ToggleFullscreen".to_string()));
}

#[tokio::test(flavor = "multi_thread")]
async fn nothing_kept_means_signed_out() {
    let fixture = fixture();
    assert_eq!(fixture.app.snapshot().phase, Phase::Starting);
    fixture.app.restore().await;
    assert_eq!(fixture.app.snapshot().phase, Phase::SignedOut);
}

#[tokio::test(flavor = "multi_thread")]
async fn restoring_moves_the_address_that_answers_first() {
    let live = TestServer::start(|request| server(request, None, true)).await;
    let dead = closed_address().await;
    let fixture = fixture();
    secrets::save_session(
        fixture.secrets.as_ref(),
        &stored(vec![dead.clone(), live.address.clone()]),
    )
    .unwrap();
    fixture.app.restore().await;
    let snapshot = fixture.app.snapshot();
    assert_eq!(snapshot.phase, Phase::SignedIn);
    assert!(!snapshot.is_offline);
    let session = snapshot.session.unwrap();
    assert_eq!(session.addresses, [live.address.clone(), dead]);
    assert_eq!(session.server_name.as_deref(), Some("Test Server"));
    assert_eq!(session.server_version.as_deref(), Some("12.2.0"));
    assert_eq!(session.user_image_tag.as_deref(), Some("face"));
    assert!(snapshot.preferences == Preferences::default());
    assert_eq!(fixture.app.client().unwrap().base_url, live.address);
    assert_eq!(
        secrets::load_session(fixture.secrets.as_ref()).unwrap().addresses[0],
        live.address
    );
    let capabilities = &live.find("POST", "/Sessions/Capabilities/Full")[0];
    assert!(
        capabilities
            .header("authorization")
            .unwrap()
            .contains(r#"Token="secret-token""#)
    );
    assert_eq!(capabilities.json()["PlayableMediaTypes"], serde_json::json!(["Video"]));
    let app = fixture.app.clone();
    eventually(|| app.snapshot().playlists.len() == 1).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_different_server_at_a_known_address_is_skipped() {
    let impostor = TestServer::start(|_| json(200, r#"{"Version":"12.2.0","Id":"server-2"}"#)).await;
    let fixture = fixture();
    secrets::save_session(fixture.secrets.as_ref(), &stored(vec![impostor.address.clone()])).unwrap();
    fixture.app.restore().await;
    assert!(fixture.app.snapshot().is_offline);
    assert!(impostor.find("GET", "/Users/Me").is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_refused_token_signs_out_and_forgets_the_session() {
    let live = TestServer::start(|request| server(request, None, false)).await;
    let fixture = fixture();
    secrets::save_session(fixture.secrets.as_ref(), &stored(vec![live.address.clone()])).unwrap();
    fixture.app.restore().await;
    let snapshot = fixture.app.snapshot();
    assert_eq!(snapshot.phase, Phase::SignedOut);
    assert!(snapshot.session.is_none());
    assert!(fixture.app.client().is_none());
    assert!(secrets::load_session(fixture.secrets.as_ref()).is_none());
    assert!(fixture.app.diagnostics().text().contains("token refused; signing out"));
}

#[tokio::test(flavor = "multi_thread")]
async fn no_answer_keeps_the_session_offline_and_waits_longer_each_time() {
    let fixture = fixture();
    secrets::save_session(fixture.secrets.as_ref(), &stored(vec![closed_address().await])).unwrap();
    fixture.app.restore().await;
    let snapshot = fixture.app.snapshot();
    assert_eq!(snapshot.phase, Phase::SignedIn);
    assert!(snapshot.is_offline);
    assert!(
        fixture
            .app
            .diagnostics()
            .text()
            .contains("offline, trying again in 15 s")
    );
    fixture.app.reconnect().await;
    assert!(
        fixture
            .app
            .diagnostics()
            .text()
            .contains("offline, trying again in 30 s")
    );
    assert_eq!(fixture.app.inner.lock().unwrap().retry_delay, 60.0);
}

#[tokio::test(flavor = "multi_thread")]
async fn signing_in_tries_each_candidate_and_keeps_the_session() {
    let live = TestServer::start(|request| server(request, None, true)).await;
    let fixture = fixture();
    let typed = live.address.trim_start_matches("http://").to_string();
    fixture.app.sign_in(&typed, "viewer", "secret").await.unwrap();
    let snapshot = fixture.app.snapshot();
    assert_eq!(snapshot.phase, Phase::SignedIn);
    let session = snapshot.session.unwrap();
    assert_eq!(session.addresses, std::slice::from_ref(&live.address));
    assert_eq!(session.token, "new-token");
    assert_eq!(session.is_administrator, Some(false));
    assert_eq!(secrets::load_session(fixture.secrets.as_ref()), Some(session));
    let app = fixture.app.clone();
    eventually(|| !live.find("POST", "/DisplayPreferences/jellymc").is_empty()).await;
    let pushed = &live.find("POST", "/DisplayPreferences/jellymc")[0];
    let shared: Shared = serde_json::from_str(pushed.json()["CustomPrefs"]["jellymc"].as_str().unwrap()).unwrap();
    assert_eq!(shared, app.snapshot().preferences.shared());
}

#[tokio::test(flavor = "multi_thread")]
async fn signing_in_says_what_was_wrong() {
    let fixture = fixture();
    let empty = fixture.app.sign_in("  ", "viewer", "secret").await.unwrap_err();
    assert_eq!(empty.kind, ErrorKind::BadUrl);
    let dead = closed_address().await;
    let nothing = fixture.app.sign_in(&dead, "viewer", "secret").await.unwrap_err();
    assert_eq!(nothing.kind, ErrorKind::Transport);
    assert_eq!(fixture.app.snapshot().phase, Phase::Starting);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_servers_settings_win_at_connect() {
    let roaming = r#"{"AutoplayNext":false,"SubtitleMode":"always","PreferredSubtitleLanguage":"eng","SegmentActions":["Intro","skip"]}"#;
    let live = TestServer::start(move |request| server(request, Some(roaming), true)).await;
    let fixture = fixture();
    secrets::save_session(fixture.secrets.as_ref(), &stored(vec![live.address.clone()])).unwrap();
    fixture.app.restore().await;
    let app = fixture.app.clone();
    eventually(|| app.snapshot().settings_generation == 1).await;
    let preferences = fixture.app.snapshot().preferences;
    assert!(!preferences.autoplay_next);
    assert_eq!(preferences.preferred_subtitle_language.as_deref(), Some("eng"));
    assert!(live.find("POST", "/DisplayPreferences/jellymc").is_empty());
    let saved = Preferences::load(&fixture.secrets.root.join("preferences.json"));
    assert!(!saved.autoplay_next);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_change_here_reaches_the_server_once_after_a_second() {
    let live = TestServer::start(|request| server(request, Some(r#"{"AutoplayNext":true}"#), true)).await;
    let fixture = fixture();
    secrets::save_session(fixture.secrets.as_ref(), &stored(vec![live.address.clone()])).unwrap();
    fixture.app.restore().await;
    let app = fixture.app.clone();
    eventually(|| app.snapshot().playlists.len() == 1 && !live.find("GET", "/DisplayPreferences/jellymc").is_empty())
        .await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    let mut preferences = fixture.app.snapshot().preferences;
    preferences.autoplay_next = false;
    fixture.app.set_preferences(preferences.clone());
    preferences.preferred_audio_language = Some("jpn".into());
    fixture.app.set_preferences(preferences);
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert!(live.find("POST", "/DisplayPreferences/jellymc").is_empty());
    eventually(|| !live.find("POST", "/DisplayPreferences/jellymc").is_empty()).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    let posts = live.find("POST", "/DisplayPreferences/jellymc");
    assert_eq!(posts.len(), 1);
    let sent = posts[0].json()["CustomPrefs"]["jellymc"].as_str().unwrap().to_string();
    assert!(sent.contains(r#""PreferredAudioLanguage":"jpn""#));
}

#[tokio::test(flavor = "multi_thread")]
async fn addresses_are_added_for_the_same_server_and_one_always_stays() {
    let live = TestServer::start(|request| server(request, None, true)).await;
    let other = TestServer::start(|_| json(200, r#"{"Version":"12.2.0","Id":"server-2"}"#)).await;
    let fixture = fixture();
    secrets::save_session(
        fixture.secrets.as_ref(),
        &stored(vec!["http://172.16.0.20:8096".into()]),
    )
    .unwrap();
    fixture.app.restore().await;
    let refused = fixture.app.add_address(&other.address).await.unwrap_err();
    assert_eq!(refused.message, "That address is a different Jellyfin server.");
    fixture.app.add_address(&live.address).await.unwrap();
    let addresses = fixture.app.snapshot().session.unwrap().addresses;
    assert_eq!(addresses, ["http://172.16.0.20:8096".to_string(), live.address.clone()]);
    fixture.app.remove_address("http://172.16.0.20:8096");
    assert_eq!(
        fixture.app.snapshot().session.unwrap().addresses,
        std::slice::from_ref(&live.address)
    );
    fixture.app.remove_address(&live.address);
    assert_eq!(
        fixture.app.snapshot().session.unwrap().addresses,
        std::slice::from_ref(&live.address)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn signing_out_tells_the_server_and_clears_the_cache() {
    let live = TestServer::start(|request| server(request, None, true)).await;
    let fixture = fixture();
    secrets::save_session(fixture.secrets.as_ref(), &stored(vec![live.address.clone()])).unwrap();
    fixture.app.restore().await;
    let cache = ResponseCache::new(&fixture.app.services.paths.cache);
    cache.store(&serde_json::json!({"rows": []}), "home-v2-user-1").unwrap();
    let heard = Arc::new(AtomicBool::new(false));
    let flag = heard.clone();
    fixture.app.subscribe(move || flag.store(true, Ordering::SeqCst));
    fixture.app.sign_out(true).await;
    assert!(heard.load(Ordering::SeqCst));
    assert_eq!(live.find("POST", "/Sessions/Logout").len(), 1);
    assert!(cache.load::<serde_json::Value>("home-v2-user-1").is_none());
    assert_eq!(fixture.app.snapshot().phase, Phase::SignedOut);
}

#[tokio::test(flavor = "multi_thread")]
async fn what_was_watched_offline_goes_up_at_connect() {
    let live = TestServer::start(|request| server(request, None, true)).await;
    let fixture = fixture();
    secrets::save_session(fixture.secrets.as_ref(), &stored(vec![live.address.clone()])).unwrap();
    fixture.app.outbox().add("film", 120.0, 1000.0);
    fixture.app.restore().await;
    assert_eq!(live.find("POST", "/UserItems/film/UserData").len(), 1);
    assert!(fixture.app.outbox().entries().is_empty());
    let context = fixture.app.playback_context().unwrap();
    assert_eq!(context.client.base_url, live.address);
    assert!(fixture.app.now_playing().current().is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn home_and_away_pick_their_own_quality() {
    let fixture = fixture();
    secrets::save_session(fixture.secrets.as_ref(), &stored(vec![closed_address().await])).unwrap();
    fixture.app.restore().await;
    let preferences = fixture.app.snapshot().preferences;
    assert_eq!(
        fixture.app.playback_preferences(NetworkKind::Wifi),
        preferences.local_playback
    );
    assert_eq!(
        fixture.app.playback_preferences(NetworkKind::Cellular),
        preferences.remote_playback
    );
}

fn messages_server(request: &Request) -> crate::test_server::Reply {
    match (request.method.as_str(), request.path.as_str()) {
        ("GET", "/Items/x") => json(200, r#"{"Id":"x","Name":"Comet"}"#),
        _ => server(request, None, true),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn another_device_can_ask_this_one_to_play() {
    let live = TestServer::start(messages_server).await;
    let fixture = fixture();
    secrets::save_session(fixture.secrets.as_ref(), &stored(vec![live.address.clone()])).unwrap();
    fixture.app.restore().await;
    let asked = Arc::new(Mutex::new(Vec::new()));
    let log = asked.clone();
    fixture
        .app
        .on_remote_play(move |item, request| log.lock().unwrap().push((item.id, request.start())));
    let play = |command: &str| {
        ServerMessage::Play(RemotePlay {
            item_ids: Some(vec!["x".into()]),
            play_command: Some(command.into()),
            start_position_ticks: Some(600_000_000),
            ..Default::default()
        })
    };
    fixture.app.handle(play("PlayShuffle"));
    fixture.app.handle(play("PlayNow"));
    eventually(|| !asked.lock().unwrap().is_empty()).await;
    assert_eq!(*asked.lock().unwrap(), [("x".to_string(), Some(60.0))]);
    assert!(fixture.app.diagnostics().text().contains("asked to play Comet"));
}

#[tokio::test(flavor = "multi_thread")]
async fn messages_and_platform_commands_reach_the_app() {
    let fixture = fixture();
    let shown = Arc::new(Mutex::new(Vec::new()));
    let log = shown.clone();
    fixture
        .app
        .on_remote_message(move |header, text| log.lock().unwrap().push(format!("{header}: {text}")));
    let commands = Arc::new(Mutex::new(Vec::new()));
    let log = commands.clone();
    fixture
        .app
        .on_remote_command(move |command| log.lock().unwrap().push(command.name));
    let command = |name: &str, arguments: &[(&str, &str)]| {
        ServerMessage::Command(RemoteCommand {
            name: name.into(),
            arguments: Some(
                arguments
                    .iter()
                    .map(|(key, value)| (key.to_string(), value.to_string()))
                    .collect(),
            ),
        })
    };
    fixture.app.handle(command(
        "DisplayMessage",
        &[("Header", "Hi"), ("Text", "From the phone")],
    ));
    fixture.app.handle(command("ToggleFullscreen", &[]));
    fixture.app.handle(command("SetAudioStreamIndex", &[("Index", "2")]));
    assert_eq!(*shown.lock().unwrap(), ["Hi: From the phone"]);
    assert_eq!(*commands.lock().unwrap(), ["ToggleFullscreen"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn changes_on_the_server_have_the_pages_reload() {
    let live = TestServer::start(messages_server).await;
    let fixture = fixture();
    secrets::save_session(fixture.secrets.as_ref(), &stored(vec![live.address.clone()])).unwrap();
    fixture.app.restore().await;
    let before = fixture.app.snapshot().data_generation;
    fixture.app.handle(ServerMessage::LibraryChanged);
    fixture.app.handle(ServerMessage::LibraryChanged);
    let app = fixture.app.clone();
    eventually(|| app.snapshot().data_generation == before + 1).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(fixture.app.snapshot().data_generation, before + 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_accounts_password_turns_a_forgotten_pin_off() {
    let live = TestServer::start(messages_server).await;
    let fixture = fixture();
    secrets::save_session(fixture.secrets.as_ref(), &stored(vec![live.address.clone()])).unwrap();
    fixture.app.restore().await;
    fixture.app.lock().set_pin("2580");
    fixture.app.unlock_with_password("secret").await.unwrap();
    assert!(!fixture.app.lock().snapshot().is_enabled);
    assert_eq!(fixture.app.snapshot().session.unwrap().token, "new-token");
    assert!(
        fixture
            .app
            .client()
            .unwrap()
            .authorization()
            .contains(r#"Token="new-token""#)
    );
    let sent = &live.find("POST", "/Users/AuthenticateByName")[0];
    assert_eq!(sent.json()["Username"], "viewer");
}
