use super::*;
use crate::models::LibraryFilters;
use crate::query::Filter;
use crate::test_server::{TestServer, empty, json};

fn client() -> JellyfinClient {
    JellyfinClient::new(
        "http://jelly.lan:8096",
        DeviceIdentity::new("Test", "device-1", "0.1.0"),
    )
    .signed_in("secret-token", "user-1")
}

fn test_client(address: &str) -> JellyfinClient {
    JellyfinClient::new(address, DeviceIdentity::new("Test", "device-1", "0.1.0")).signed_in("secret-token", "user-1")
}

#[test]
fn guesses_what_a_typed_address_means() {
    assert_eq!(
        JellyfinClient::candidates("172.16.0.20"),
        ["http://172.16.0.20:8096", "https://172.16.0.20"]
    );
    assert_eq!(
        JellyfinClient::candidates("jelly.example.com"),
        ["https://jelly.example.com", "http://jelly.example.com:8096"]
    );
    assert_eq!(
        JellyfinClient::candidates("nas:8920"),
        ["http://nas:8920", "https://nas:8920"]
    );
    assert_eq!(
        JellyfinClient::candidates("https://jelly.example.com/jellyfin/"),
        ["https://jelly.example.com/jellyfin"]
    );
    assert!(JellyfinClient::candidates("  ").is_empty());
}

#[test]
fn typed_addresses_keep_paths_and_refuse_nonsense() {
    assert_eq!(
        JellyfinClient::candidates(" media.local/jellyfin "),
        ["http://media.local:8096/jellyfin", "https://media.local/jellyfin"]
    );
    assert!(JellyfinClient::candidates("nas:port").is_empty());
    assert!(JellyfinClient::candidates("file:///tmp").is_empty());
}

#[test]
fn authorizes_with_the_modern_header_only() {
    let header = client().authorization();
    assert!(header.starts_with("MediaBrowser "));
    assert!(header.contains(r#"Client="jellymc""#));
    assert!(header.contains(r#"DeviceId="device-1""#));
    assert!(header.contains(r#"Token="secret-token""#));
}

#[test]
fn quotes_in_a_device_name_cannot_end_the_header_early() {
    let device = DeviceIdentity::new(r#"The "Den" TV"#, "device-1", "0.1.0");
    let header = JellyfinClient::new("http://jelly.lan:8096", device).authorization();
    assert!(header.contains(r#"Device="The 'Den' TV""#));
    assert!(!header.contains("Token="));
}

#[test]
fn player_urls_carry_api_key_never_the_legacy_spelling() {
    let client = client();
    let fresh = client
        .authorized_url("/videos/x/master.m3u8?DeviceId=d&MediaSourceId=m")
        .unwrap();
    assert!(fresh.as_str().contains("ApiKey=secret-token"));
    let legacy = client.authorized_url("videos/x/master.m3u8?api_key=old").unwrap();
    assert!(!legacy.as_str().contains("api_key"));
    assert!(legacy.as_str().contains("ApiKey=old"));
    assert!(!legacy.as_str().contains("secret-token"));
}

#[test]
fn image_and_stream_urls_match_the_server_routes() {
    let client = client();
    assert_eq!(
        client
            .image_url(ImageRequest::new("i", "Backdrop", Some("t"), 1280).at(0))
            .unwrap()
            .as_str(),
        "http://jelly.lan:8096/Items/i/Images/Backdrop/0?maxWidth=1280&quality=90&tag=t"
    );
    assert_eq!(
        client.user_image_url("u", None, 96).unwrap().as_str(),
        "http://jelly.lan:8096/Users/u/Images/Primary?maxWidth=96"
    );
    assert_eq!(
        client
            .direct_stream_url("i", "m", Some("p"), Some("e"))
            .unwrap()
            .as_str(),
        "http://jelly.lan:8096/Videos/i/stream?static=true&mediaSourceId=m&playSessionId=p&Tag=e&ApiKey=secret-token"
    );
    assert_eq!(
        client.trickplay_tile_url("i", 320, 2, "m").unwrap().as_str(),
        "http://jelly.lan:8096/Videos/i/Trickplay/320/2.jpg?mediaSourceId=m&ApiKey=secret-token"
    );
}

#[test]
fn library_query() {
    let query = ItemQuery {
        parent_id: Some("lib".into()),
        include_item_types: vec![ItemKind::new(ItemKind::MOVIE)],
        recursive: true,
        sort: Sort::DateAdded,
        descending: true,
        filters: vec![Filter::Unplayed],
        ..Default::default()
    };
    let parameters = query.parameters();
    assert_eq!(parameters["sortBy"], "DateCreated,SortName");
    assert_eq!(parameters["sortOrder"], "Descending");
    assert_eq!(parameters["filters"], "IsUnplayed");
    assert_eq!(parameters["includeItemTypes"], "Movie");
    assert_eq!(parameters["recursive"], "true");
}

#[test]
fn decades_and_queries() {
    let filters = LibraryFilters {
        genres: Some(vec!["Animation".into()]),
        official_ratings: Some(vec!["PG".into()]),
        years: Some(vec![2006, 2008, 2010, 2012, 1999]),
    };
    assert_eq!(filters.decades(), [2010, 2000, 1990]);
    let query = ItemQuery {
        years: (2000..2010).collect(),
        official_ratings: vec!["PG".into(), "G".into()],
        is_4k: Some(false),
        is_hd: Some(true),
        ..Default::default()
    };
    let parameters = query.parameters();
    assert_eq!(parameters["years"], "2000,2001,2002,2003,2004,2005,2006,2007,2008,2009");
    assert_eq!(parameters["officialRatings"], "PG|G");
    assert_eq!(parameters["is4K"], "false");
    assert_eq!(parameters["isHd"], "true");
}

#[test]
fn a_search_term_replaces_the_sort() {
    let query = ItemQuery {
        search_term: Some("comet".into()),
        released_by: crate::json::parse_date("2026-12-22T10:30:00.500Z"),
        ..Default::default()
    };
    let parameters = query.parameters();
    assert_eq!(parameters["searchTerm"], "comet");
    assert!(!parameters.contains_key("sortBy"));
    assert_eq!(parameters["maxPremiereDate"], "2026-12-22T10:30:00Z");
    assert_eq!(Sort::Name.title(), "Title");
    assert!(!Sort::Name.default_descending());
    assert!(Sort::Random.default_descending());
}

#[test]
fn socket_follows_the_address() {
    assert_eq!(
        client().socket_url().as_deref(),
        Some("ws://jelly.lan:8096/socket?deviceId=device-1")
    );
    let secure = JellyfinClient::new("https://media.example.com/jellyfin/", client().device);
    assert_eq!(
        secure.socket_url().as_deref(),
        Some("wss://media.example.com/jellyfin/socket?deviceId=device-1")
    );
}

#[tokio::test]
async fn requests_carry_the_header_and_a_sorted_encoded_query() {
    let server =
        TestServer::start(|_| json(200, r#"{"Items":[{"Id":"a","Name":"Comet"}],"TotalRecordCount":1}"#)).await;
    let client = test_client(&server.address);
    let query = ItemQuery {
        search_term: Some("c++ & co".into()),
        genres: vec!["Sci-Fi".into(), "Drama".into()],
        ..Default::default()
    };
    let page = client.items(&query).await.unwrap();
    assert_eq!(page.items[0].title(), "Comet");
    let request = &server.requests()[0];
    assert_eq!(request.path, "/Items");
    assert!(
        request
            .header("authorization")
            .unwrap()
            .contains(r#"Token="secret-token""#)
    );
    assert_eq!(request.header("accept"), Some("application/json"));
    let names: Vec<&str> = request
        .query
        .split('&')
        .map(|pair| pair.split('=').next().unwrap())
        .collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted);
    assert!(request.query.contains("searchTerm=c%2B%2B%20%26%20co"));
    assert!(request.query.contains("genres=Sci-Fi%7CDrama"));
    assert!(request.query.contains("userId=user-1"));
}

#[tokio::test]
async fn errors_say_what_the_server_answered() {
    let server = TestServer::start(|request| match request.path.as_str() {
        "/Users/Me" => json(401, ""),
        "/Items/gone" => json(404, ""),
        "/System/Info/Public" => json(200, r#"{"ServerName":"Not Jellyfin"}"#),
        _ => json(500, "broken"),
    })
    .await;
    let client = test_client(&server.address);
    let refused = client.current_user().await.unwrap_err();
    assert!(refused.is_unauthorized());
    assert_eq!(refused.message, "The server did not accept the sign-in.");
    assert_eq!(
        client.item("gone").await.unwrap_err().message,
        "Not found on the server."
    );
    let other = client.user_views().await.unwrap_err();
    assert_eq!(other.kind, ErrorKind::Http(500));
    assert_eq!(other.message, "The server answered 500. broken");
    assert_eq!(client.public_info().await.unwrap_err().kind, ErrorKind::NotJellyfin);
    let unreachable = test_client(&crate::test_server::closed_address().await);
    assert_eq!(unreachable.user_views().await.unwrap_err().kind, ErrorKind::Transport);
}

#[tokio::test]
async fn sign_in_sends_the_name_and_password_as_jellyfin_spells_them() {
    let server = TestServer::start(|_| {
        json(
            200,
            r#"{"User":{"Id":"user-1","Name":"viewer"},"AccessToken":"new-token","ServerId":"server-1"}"#,
        )
    })
    .await;
    let anonymous = JellyfinClient::new(server.address.clone(), DeviceIdentity::new("Test", "device-1", "0.1.0"));
    let result = anonymous.authenticate("viewer", "pass\"word").await.unwrap();
    assert_eq!(result.access_token, "new-token");
    let request = &server.find("POST", "/Users/AuthenticateByName")[0];
    assert_eq!(
        request.json(),
        serde_json::json!({"Username": "viewer", "Pw": "pass\"word"})
    );
    assert_eq!(request.header("content-type"), Some("application/json"));
}

#[tokio::test]
async fn configuration_changes_keep_the_rest() {
    let server = TestServer::start(|request| match request.method.as_str() {
        "GET" => json(
            200,
            r#"{"Id":"user-1","Configuration":{"AudioLanguagePreference":"jpn","EnableNextEpisodeAutoPlay":true}}"#,
        ),
        _ => empty(),
    })
    .await;
    let client = test_client(&server.address);
    let mut changes = Map::new();
    changes.insert("EnableNextEpisodeAutoPlay".into(), Value::Bool(false));
    client.update_configuration(changes).await.unwrap();
    let posted = &server.find("POST", "/Users/Configuration")[0];
    assert_eq!(posted.query, "userId=user-1");
    assert_eq!(
        posted.json(),
        serde_json::json!({"AudioLanguagePreference": "jpn", "EnableNextEpisodeAutoPlay": false})
    );
}

#[tokio::test]
async fn roaming_settings_keep_the_other_custom_prefs() {
    let server = TestServer::start(|request| match request.method.as_str() {
        "GET" => json(
            200,
            r#"{"Id":"jellymc","SortBy":"SortName","CustomPrefs":{"other":"kept","jellymc":"{\"AutoplayNext\":false}"}}"#,
        ),
        _ => empty(),
    })
    .await;
    let client = test_client(&server.address);
    assert_eq!(
        client.roaming_settings().await.unwrap().as_deref(),
        Some(r#"{"AutoplayNext":false}"#)
    );
    client.save_roaming_settings(r#"{"AutoplayNext":true}"#).await.unwrap();
    let posted = &server.find("POST", "/DisplayPreferences/jellymc")[0];
    assert_eq!(posted.query, "client=jellymc&userId=user-1");
    let body = posted.json();
    assert_eq!(body["CustomPrefs"]["other"], "kept");
    assert_eq!(body["CustomPrefs"]["jellymc"], r#"{"AutoplayNext":true}"#);
    assert_eq!(body["Client"], "jellymc");
    assert_eq!(body["SortBy"], "SortName");
}

#[tokio::test]
async fn search_asks_for_each_kind_on_its_own_and_keeps_their_order() {
    let server = TestServer::start(|request| {
        let kind = request
            .query
            .split('&')
            .find_map(|pair| pair.strip_prefix("includeItemTypes="))
            .unwrap()
            .to_string();
        json(200, &format!(r#"{{"Items":[{{"Id":"{kind}","Name":"{kind}"}}]}}"#))
    })
    .await;
    let found = test_client(&server.address).search("comet", 24).await.unwrap();
    let ids: Vec<&str> = found.iter().map(|item| item.id.as_str()).collect();
    assert_eq!(ids, ["Movie", "Series", "Episode", "BoxSet", "Person", "Video"]);
    assert_eq!(server.requests().len(), 6);
    assert!(
        server
            .requests()
            .iter()
            .all(|request| request.query.contains("limit=24"))
    );
}

#[tokio::test]
async fn offline_progress_is_written_as_the_server_spells_it() {
    let server = TestServer::start(|_| empty()).await;
    let client = test_client(&server.address);
    let date = crate::json::parse_date("2026-12-22T10:30:00.250Z").unwrap();
    client.set_position(90.0, None, date, "i").await.unwrap();
    let request = &server.find("POST", "/UserItems/i/UserData")[0];
    assert_eq!(
        request.json(),
        serde_json::json!({"PlaybackPositionTicks": 900_000_000, "LastPlayedDate": "2026-12-22T10:30:00.250Z"})
    );
}

#[tokio::test]
async fn new_playlists_are_video_and_return_their_id() {
    let server = TestServer::start(|_| json(200, r#"{"Id":"playlist-1"}"#)).await;
    let id = test_client(&server.address)
        .create_playlist("Weekend", &["a".to_string(), "b".to_string()])
        .await
        .unwrap();
    assert_eq!(id, "playlist-1");
    assert_eq!(
        server.requests()[0].json(),
        serde_json::json!({"Name": "Weekend", "Ids": ["a", "b"], "UserId": "user-1", "MediaType": "Video"})
    );
}
