use chrono::DateTime;

use super::*;
use crate::client::DeviceIdentity;
use crate::models::UserItemData;
use crate::test_server::{TestServer, json as reply};

fn episode(id: &str, series: &str, played: Option<i64>, position: i64) -> BaseItem {
    BaseItem {
        id: id.into(),
        item_type: Some(ItemKind::new(ItemKind::EPISODE)),
        series_id: Some(series.into()),
        user_data: Some(UserItemData {
            playback_position_ticks: Some(position),
            last_played_date: played.and_then(|seconds| DateTime::from_timestamp(seconds, 0)),
            ..Default::default()
        }),
        ..Default::default()
    }
}

#[test]
fn continue_watching_is_one_row_newest_first_one_episode_per_show() {
    let old = episode("a2", "a", Some(100), 50);
    let new = episode("b5", "b", Some(200), 50);
    let film = BaseItem {
        id: "film".into(),
        item_type: Some(ItemKind::new(ItemKind::MOVIE)),
        user_data: Some(UserItemData {
            playback_position_ticks: Some(10),
            last_played_date: DateTime::from_timestamp(150, 0),
            ..Default::default()
        }),
        ..Default::default()
    };
    let older = episode("b4", "b", Some(50), 50);
    let row = Hubs::continue_watching(
        vec![old, new, film, older],
        vec![
            episode("b6", "b", None, 0),
            episode("c1", "c", None, 0),
            episode("c2", "c", None, 0),
        ],
    );
    let ids: Vec<&str> = row.iter().map(|item| item.id.as_str()).collect();
    assert_eq!(ids, ["b5", "film", "a2", "c1"]);
}

#[test]
fn shuffle_and_play_all_follow_plex() {
    let mut films: Vec<BaseItem> = (1..=4)
        .map(|index| BaseItem {
            id: format!("f{index}"),
            item_type: Some(ItemKind::new(ItemKind::MOVIE)),
            ..Default::default()
        })
        .collect();
    films[0].user_data = Some(UserItemData {
        played: Some(true),
        ..Default::default()
    });
    let after: Vec<String> = Queues::after(&films[1], &films)
        .into_iter()
        .map(|item| item.id)
        .collect();
    assert_eq!(after, ["f3", "f4"]);
    let elsewhere = BaseItem {
        id: "elsewhere".into(),
        ..Default::default()
    };
    assert!(Queues::after(&elsewhere, &films).is_empty());
    let mut shuffled: Vec<String> = Queues::shuffle(films.clone()).into_iter().map(|item| item.id).collect();
    shuffled.sort();
    assert_eq!(shuffled, ["f1", "f2", "f3", "f4"]);
}

#[test]
fn see_all_keeps_the_rows_order() {
    let browse = Browse::new("Recently Added", Some("lib".into()), kinds(&[ItemKind::MOVIE])).sorted(Sort::DateAdded);
    assert!(browse.is_descending());
    assert!(!Browse::new("All", Some("lib".into()), kinds(&[ItemKind::MOVIE])).is_descending());
}

#[test]
fn rows_are_cached_as_the_swift_app_wrote_them() {
    let swift = r#"{"Id":"added-lib","Kind":"recentlyAdded","Title":"Recently Added in Films","Style":"poster","Items":[{"Id":"a","Name":"Comet"}],"LibraryId":"lib","SeeAll":{"Title":"Recently Added","LibraryId":"lib","ItemTypes":["Movie"],"Sort":"DateCreated"}}"#;
    let row: HomeRow = serde_json::from_str(swift).unwrap();
    assert_eq!(row.kind, RowKind::RecentlyAdded);
    let see_all = row.see_all.clone().unwrap();
    assert_eq!(see_all.sort, Sort::DateAdded);
    assert!(see_all.is_descending());
    let written = serde_json::to_value(&row).unwrap();
    assert_eq!(written["Kind"], "recentlyAdded");
    assert_eq!(written["Style"], "poster");
    assert_eq!(written["SeeAll"]["Sort"], "DateCreated");
    assert!(written["SeeAll"].get("Filter").is_none());
}

#[test]
fn shuffling_keeps_everything() {
    let mut numbers = shuffled((0..50).collect::<Vec<i32>>());
    numbers.sort();
    assert_eq!(numbers, (0..50).collect::<Vec<i32>>());
    assert!(shuffled(Vec::<i32>::new()).is_empty());
}

fn films_server(request: &crate::test_server::Request) -> crate::test_server::Reply {
    let has = |part: &str| request.query.contains(part);
    match request.path.as_str() {
        "/UserItems/Resume" => reply(200, r#"{"Items":[{"Id":"r1"}]}"#),
        "/Items/Latest" => reply(200, r#"[{"Id":"n1"}]"#),
        "/Movies/Recommendations" => reply(
            200,
            r#"[{"Items":[{"Id":"p1"}],"RecommendationType":"SimilarToRecentlyPlayed","BaselineItemName":"Comet","CategoryId":"7"},{"Items":[{"Id":"p2"}],"RecommendationType":"Unknown","BaselineItemName":"Comet"}]"#,
        ),
        "/Genres" => reply(200, r#"{"Items":[{"Id":"g","Name":"Drama","ChildCount":2}]}"#),
        "/Items" if has("sortBy=PremiereDate") => reply(200, r#"{"Items":[{"Id":"rel1"}]}"#),
        "/Items" if has("sortBy=CommunityRating") => reply(200, r#"{"Items":[{"Id":"t1"}]}"#),
        "/Items" if has("sortOrder=Ascending") => reply(200, r#"{"Items":[]}"#),
        "/Items" => reply(200, r#"{"Items":[{"Id":"v1"}]}"#),
        _ => reply(404, ""),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_film_library_recommends_like_plex() {
    let server = TestServer::start(films_server).await;
    let client = JellyfinClient::new(server.address.clone(), DeviceIdentity::new("Test", "device-1", "0.1.0"))
        .signed_in("t", "u");
    let library = BaseItem {
        id: "lib".into(),
        collection_type: Some("movies".into()),
        ..Default::default()
    };
    let rows = Hubs::recommended(&library, &client).await;
    let titles: Vec<&str> = rows.iter().map(|row| row.title.as_str()).collect();
    assert_eq!(
        titles,
        [
            "Continue Watching",
            "Recently Released",
            "Recently Added",
            "Because You Watched Comet",
            "Top Rated",
            "Recently Viewed"
        ]
    );
    assert_eq!(rows[0].id, "continue-lib");
    assert_eq!(rows[0].style, CardStyle::Landscape);
    assert_eq!(rows[3].id, "pick-7-lib");
    let released = server
        .find("GET", "/Items")
        .into_iter()
        .find(|request| request.query.contains("sortBy=PremiereDate"))
        .unwrap();
    assert!(released.query.contains("maxPremiereDate="));
}
