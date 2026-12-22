use chrono::DateTime;

use super::*;
use crate::client::DeviceIdentity;
use crate::json;
use crate::models::UserItemData;
use crate::test_server::{Request, TestServer, json as reply};

fn kind(id: &str, kind: &str) -> BaseItem {
    BaseItem {
        id: id.into(),
        item_type: Some(ItemKind::new(kind)),
        ..Default::default()
    }
}

fn watched(mut item: BaseItem, played: bool, position: f64, last: Option<i64>) -> BaseItem {
    item.user_data = Some(UserItemData {
        played: Some(played),
        playback_position_ticks: Some(json::from_seconds(position)),
        last_played_date: last.and_then(|seconds| DateTime::from_timestamp(seconds, 0)),
        ..Default::default()
    });
    item
}

#[test]
fn a_season_plays_where_it_was_left_or_the_first_unwatched() {
    let snapshot = ItemSnapshot {
        item: Some(kind("s", ItemKind::SEASON)),
        episodes: vec![
            watched(kind("e1", ItemKind::EPISODE), true, 0.0, Some(10)),
            watched(kind("e2", ItemKind::EPISODE), false, 30.0, Some(20)),
            watched(kind("e3", ItemKind::EPISODE), false, 40.0, Some(20)),
            kind("e4", ItemKind::EPISODE),
        ],
        ..Default::default()
    };
    assert_eq!(snapshot.playable().unwrap().id, "e2");
    let fresh = ItemSnapshot {
        episodes: vec![
            watched(kind("e1", ItemKind::EPISODE), true, 0.0, None),
            kind("e2", ItemKind::EPISODE),
        ],
        ..snapshot
    };
    assert_eq!(fresh.playable().unwrap().id, "e2");
    assert!(fresh.can_shuffle());
}

#[test]
fn a_collection_plays_its_first_unwatched_film_then_the_rest() {
    let snapshot = ItemSnapshot {
        item: Some(kind("c", ItemKind::BOX_SET)),
        children: vec![
            watched(kind("f1", ItemKind::MOVIE), true, 0.0, None),
            kind("f2", ItemKind::MOVIE),
            kind("x", ItemKind::SERIES),
            kind("f3", ItemKind::MOVIE),
        ],
        ..Default::default()
    };
    assert_eq!(snapshot.playable().unwrap().id, "f2");
    let rest: Vec<String> = snapshot
        .queue_after_playable()
        .into_iter()
        .map(|item| item.id)
        .collect();
    assert_eq!(rest, ["f3"]);
    assert!(snapshot.can_shuffle());
    let film = ItemSnapshot {
        item: Some(kind("f", ItemKind::MOVIE)),
        ..Default::default()
    };
    assert_eq!(film.playable().unwrap().id, "f");
    assert!(!film.can_shuffle());
    assert!(film.queue_after_playable().is_empty());
}

fn series_server(request: &Request) -> crate::test_server::Reply {
    match request.path.as_str() {
        "/Items/show" => reply(200, r#"{"Id":"show","Type":"Series","Name":"Orbit"}"#),
        "/Items/show/Similar" => reply(200, r#"{"Items":[{"Id":"show"},{"Id":"other"}]}"#),
        "/Shows/show/Seasons" => reply(200, r#"{"Items":[{"Id":"s1","Type":"Season"}]}"#),
        "/Shows/NextUp" => reply(200, r#"{"Items":[]}"#),
        "/Shows/show/Episodes" => reply(200, r#"{"Items":[{"Id":"e1","Type":"Episode"}]}"#),
        "/UserPlayedItems/show" => reply(200, r#"{"Played":true}"#),
        _ => reply(404, ""),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_series_page_has_its_seasons_next_episode_and_alikes() {
    let server = TestServer::start(series_server).await;
    let client = JellyfinClient::new(server.address.clone(), DeviceIdentity::new("Test", "device-1", "0.1.0"))
        .signed_in("t", "u");
    let temp = tempfile::tempdir().unwrap();
    let outbox = Arc::new(Outbox::load(temp.path().join("outbox.json")));
    let model = ItemModel::new("show", None, temp.path(), outbox);
    model.load(&client).await;
    let snapshot = model.snapshot();
    assert_eq!(snapshot.item.as_ref().unwrap().title(), "Orbit");
    assert_eq!(snapshot.seasons.len(), 1);
    assert_eq!(snapshot.next_episode.as_ref().unwrap().id, "e1");
    assert_eq!(snapshot.playable().unwrap().id, "e1");
    let similar: Vec<String> = snapshot.similar.iter().map(|item| item.id.clone()).collect();
    assert_eq!(similar, ["other"]);
    model.toggle_played().await;
    let snapshot = model.snapshot();
    assert!(snapshot.item.unwrap().is_played());
    assert!(snapshot.seasons[0].is_played());
    let reopened = ItemModel::new(
        "show",
        None,
        temp.path(),
        Arc::new(Outbox::load(temp.path().join("o.json"))),
    );
    let offline = JellyfinClient::new(
        crate::test_server::closed_address().await,
        DeviceIdentity::new("Test", "device-1", "0.1.0"),
    );
    reopened.load(&offline).await;
    assert_eq!(reopened.snapshot().item.unwrap().title(), "Orbit");
    assert!(reopened.snapshot().error.is_some());
}
