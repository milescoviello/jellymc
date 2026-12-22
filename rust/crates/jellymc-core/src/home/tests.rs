use chrono::Utc;

use super::*;
use crate::client::DeviceIdentity;
use crate::downloads::{DownloadQuality, DownloadState};
use crate::json;
use crate::library::library_item_types;
use crate::models::{ItemKind, UserItemData};
use crate::test_server::{Request, TestServer, json as reply};

#[test]
fn downloads_make_home_with_no_server() {
    let temp = tempfile::tempdir().unwrap();
    let record = |id: &str, position: f64, done: bool| {
        let item = BaseItem {
            id: id.into(),
            item_type: Some(ItemKind::new(ItemKind::MOVIE)),
            user_data: Some(UserItemData {
                playback_position_ticks: Some(json::from_seconds(position)),
                ..Default::default()
            }),
            ..Default::default()
        };
        let mut record = DownloadRecord::new(item, "ms".into(), DownloadQuality::Original, Utc::now());
        record.state = if done {
            DownloadState::Done
        } else {
            DownloadState::Downloading
        };
        record
    };
    let outbox = Outbox::load(temp.path().join("outbox.json"));
    let rows = HomeModel::offline_rows(
        &[
            record("a", 100.0, true),
            record("b", 0.0, true),
            record("c", 0.0, false),
        ],
        &outbox,
    );
    let titles: Vec<&str> = rows.iter().map(|row| row.title.as_str()).collect();
    assert_eq!(titles, ["Continue Watching", "Downloaded"]);
    assert_eq!(rows[0].items[0].id, "a");
    assert_eq!(rows[1].items[0].id, "b");
    assert_eq!(rows[1].items.len(), 1);
    assert!(HomeModel::offline_rows(&[], &outbox).is_empty());
}

#[test]
fn playlists_are_a_library_of_their_own() {
    let view = |kind: &str| BaseItem {
        id: kind.into(),
        collection_type: Some(kind.into()),
        ..Default::default()
    };
    assert!(is_shown(&view("playlists")));
    assert!(!shows_latest(&view("playlists")));
    assert_eq!(
        library_item_types(&view("playlists")),
        [ItemKind::new(ItemKind::PLAYLIST)]
    );
    assert!(is_shown(&view("homevideos")));
    assert!(shows_latest(&view("homevideos")));
    assert_eq!(
        library_item_types(&view("homevideos")),
        [ItemKind::new(ItemKind::VIDEO)]
    );
    assert!(!is_shown(&view("music")));
}

fn home_server(request: &Request) -> crate::test_server::Reply {
    match request.path.as_str() {
        "/Users/Me" => reply(200, r#"{"Id":"u","Configuration":{"LatestItemsExcludes":["shows"]}}"#),
        "/UserViews" => reply(
            200,
            r#"{"Items":[{"Id":"films","Name":"Films","CollectionType":"movies"},{"Id":"shows","Name":"Shows","CollectionType":"tvshows"},{"Id":"music","Name":"Music","CollectionType":"music"},{"Id":"clips","Name":"Clips","CollectionType":"homevideos"}]}"#,
        ),
        "/UserItems/Resume" => reply(200, r#"{"Items":[{"Id":"r1","Type":"Movie"}]}"#),
        "/Shows/NextUp" => reply(200, r#"{"Items":[{"Id":"n1","Type":"Episode","SeriesId":"s1"}]}"#),
        "/Items" => reply(200, r#"{"Items":[{"Id":"w1","Type":"Movie"}]}"#),
        "/Items/Latest" if request.query.contains("parentId=films") => reply(200, r#"[{"Id":"f1"}]"#),
        "/Items/Latest" => reply(200, r#"[{"Id":"c1"}]"#),
        "/Users/Configuration" => reply(204, ""),
        _ => reply(404, ""),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn home_is_continue_watching_the_watchlist_then_each_library() {
    let server = TestServer::start(home_server).await;
    let temp = tempfile::tempdir().unwrap();
    let client = JellyfinClient::new(server.address.clone(), DeviceIdentity::new("Test", "device-1", "0.1.0"))
        .signed_in("t", "u");
    let home = HomeModel::new(temp.path(), Arc::new(Diagnostics::new()));
    home.load(&client, false).await;
    let snapshot = home.snapshot();
    let ids: Vec<&str> = snapshot.rows.iter().map(|row| row.id.as_str()).collect();
    assert_eq!(ids, ["continue", "watchlist", "added-films", "added-clips"]);
    assert_eq!(snapshot.rows[3].style, CardStyle::Landscape);
    assert_eq!(snapshot.libraries.len(), 3);
    assert!(!snapshot.is_loading);
    let requests = server.requests().len();
    home.load(&client, false).await;
    assert_eq!(server.requests().len(), requests);

    let reopened = HomeModel::new(temp.path(), Arc::new(Diagnostics::new()));
    let offline = JellyfinClient::new(
        crate::test_server::closed_address().await,
        DeviceIdentity::new("Test", "device-1", "0.1.0"),
    )
    .signed_in("t", "u");
    reopened.load(&offline, false).await;
    let cached = reopened.snapshot();
    assert_eq!(cached.rows.len(), 4);
    assert!(cached.error.is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn hiding_a_library_from_home_writes_the_users_setting() {
    let server = TestServer::start(home_server).await;
    let temp = tempfile::tempdir().unwrap();
    let client = JellyfinClient::new(server.address.clone(), DeviceIdentity::new("Test", "device-1", "0.1.0"))
        .signed_in("t", "u");
    let home = HomeModel::new(temp.path(), Arc::new(Diagnostics::new()));
    home.load_home_settings(&client).await;
    assert!(home.snapshot().hidden_from_home.contains("shows"));
    let films = BaseItem {
        id: "films".into(),
        ..Default::default()
    };
    home.set_on_home(&films, false, &client).await;
    let posted = &server.find("POST", "/Users/Configuration")[0];
    assert_eq!(
        posted.json()["LatestItemsExcludes"],
        serde_json::json!(["films", "shows"])
    );
    assert!(home.snapshot().hidden_from_home.contains("films"));
}

#[test]
fn a_changed_item_shows_in_every_row() {
    let temp = tempfile::tempdir().unwrap();
    let home = HomeModel::new(temp.path(), Arc::new(Diagnostics::new()));
    home.state.lock().unwrap().snapshot.rows = vec![HomeRow::new(
        "r",
        RowKind::RecentlyAdded,
        "Recently Added",
        CardStyle::Poster,
        vec![BaseItem {
            id: "a".into(),
            ..Default::default()
        }],
    )];
    let watched = BaseItem {
        id: "a".into(),
        user_data: Some(UserItemData {
            played: Some(true),
            ..Default::default()
        }),
        ..Default::default()
    };
    home.replace(&watched);
    assert!(home.snapshot().rows[0].items[0].is_played());
    home.reset();
    assert!(home.snapshot().rows.is_empty());
}
