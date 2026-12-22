use super::*;
use crate::client::DeviceIdentity;
use crate::test_server::{Request, TestServer, eventually, json};

fn model(browse: Browse) -> (Arc<LibraryModel>, tempfile::TempDir) {
    let temp = tempfile::tempdir().unwrap();
    (LibraryModel::new(browse, temp.path(), Handle::current()), temp)
}

#[tokio::test]
async fn see_all_keeps_the_rows_order() {
    let browse = Browse::new("Recently Added", Some("lib".into()), kinds(&[ItemKind::MOVIE])).sorted(Sort::DateAdded);
    let (model, _temp) = model(browse);
    let snapshot = model.snapshot();
    assert_eq!(snapshot.sort, Sort::DateAdded);
    assert!(snapshot.descending);
    assert!(!snapshot.is_alphabetical());
    let (all, _temp) = super::tests::model(Browse::new("All", Some("lib".into()), kinds(&[ItemKind::MOVIE])));
    assert!(all.snapshot().is_alphabetical());
}

#[tokio::test]
async fn filters_count_and_clear() {
    let (model, _temp) = model(Browse::new("Action", Some("l".into()), kinds(&[ItemKind::MOVIE])).in_genre("Action"));
    assert_eq!(model.active_filters(), 0);
    model.set_narrowing(Narrowing {
        decade: Some(1990),
        filter: Some(Filter::Unplayed),
        genre: Some("Drama".into()),
        ..Default::default()
    });
    assert_eq!(model.active_filters(), 3);
    model.clear_filters();
    assert_eq!(model.active_filters(), 0);
    assert_eq!(model.snapshot().narrowing.genre.as_deref(), Some("Action"));
}

fn library_server(request: &Request) -> crate::test_server::Reply {
    let start = request
        .query
        .split('&')
        .find_map(|pair| pair.strip_prefix("startIndex="))
        .unwrap_or("0")
        .to_string();
    match request.path.as_str() {
        "/Items/Filters" => json(200, r#"{"Genres":["Drama"],"Years":[1999,2004]}"#),
        "/Items" if request.query.contains("limit=0") => json(200, r#"{"Items":[],"TotalRecordCount":42}"#),
        "/Items" if request.query.contains("sortBy=Random") => json(
            200,
            r#"{"Items":[{"Id":"e1","Type":"Episode"},{"Id":"s1","Type":"Series"}]}"#,
        ),
        "/Items" => json(
            200,
            &format!(r#"{{"Items":[{{"Id":"page-{start}"}}],"TotalRecordCount":2}}"#),
        ),
        _ => json(404, ""),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn pages_come_one_after_another_and_narrowing_starts_again() {
    let server = TestServer::start(library_server).await;
    let client = JellyfinClient::new(server.address.clone(), DeviceIdentity::new("Test", "device-1", "0.1.0"))
        .signed_in("t", "u");
    let (model, _temp) = model(Browse::new("Shows", Some("lib".into()), kinds(&[ItemKind::SERIES])));
    model.load(&client).await;
    let snapshot = model.snapshot();
    assert_eq!(snapshot.items[0].id, "page-0");
    assert_eq!(snapshot.choices.decades(), [2000, 1990]);
    assert!(snapshot.has_more());
    model.load_through(1).await;
    let ids: Vec<String> = model.snapshot().items.into_iter().map(|item| item.id).collect();
    assert_eq!(ids, ["page-0", "page-1"]);
    assert!(!model.snapshot().has_more());
    assert_eq!(model.index_of("M").await, Some(42));
    assert_eq!(model.index_of("#").await, Some(0));
    let shuffled: Vec<String> = model.shuffled(100).await.into_iter().map(|item| item.id).collect();
    assert_eq!(shuffled, ["e1"]);
    let asked = server
        .find("GET", "/Items")
        .into_iter()
        .find(|request| request.query.contains("sortBy=Random"))
        .unwrap();
    assert!(asked.query.contains("includeItemTypes=Episode"));
    model.set_sort(Sort::DateAdded);
    assert!(model.index_of("M").await.is_none());
    eventually(|| model.snapshot().items.len() == 1 && !model.snapshot().is_loading).await;
    let latest = server.find("GET", "/Items").pop().unwrap();
    assert!(latest.query.contains("sortBy=DateCreated%2CSortName"));
    assert!(latest.query.contains("sortOrder=Descending"));
    model.set_narrowing(Narrowing {
        resolution: Some(Resolution::Hd),
        ..Default::default()
    });
    eventually(|| {
        server
            .find("GET", "/Items")
            .last()
            .is_some_and(|request| request.query.contains("isHd=true") && request.query.contains("is4K=false"))
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn the_first_page_opens_from_the_cache() {
    let server = TestServer::start(library_server).await;
    let client = JellyfinClient::new(server.address.clone(), DeviceIdentity::new("Test", "device-1", "0.1.0"))
        .signed_in("t", "u");
    let temp = tempfile::tempdir().unwrap();
    let browse = Browse::new("Films", Some("lib".into()), kinds(&[ItemKind::MOVIE]));
    LibraryModel::new(browse.clone(), temp.path(), Handle::current())
        .load(&client)
        .await;
    let offline = JellyfinClient::new(
        crate::test_server::closed_address().await,
        DeviceIdentity::new("Test", "device-1", "0.1.0"),
    );
    let reopened = LibraryModel::new(browse, temp.path(), Handle::current());
    reopened.load(&offline).await;
    let snapshot = reopened.snapshot();
    assert_eq!(snapshot.items[0].id, "page-0");
    assert!(snapshot.error.is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn genres_browse_their_library() {
    let server = TestServer::start(|_| json(200, r#"{"Items":[{"Id":"g","Name":"Drama"}]}"#)).await;
    let client = JellyfinClient::new(server.address.clone(), DeviceIdentity::new("Test", "device-1", "0.1.0"))
        .signed_in("t", "u");
    let library = BaseItem {
        id: "lib".into(),
        collection_type: Some("movies".into()),
        ..Default::default()
    };
    let genres = GenresModel::new(library);
    genres.load(&client).await;
    genres.load(&client).await;
    assert_eq!(server.requests().len(), 1);
    let browse = genres.browse(&genres.genres()[0]);
    assert_eq!(browse.genre.as_deref(), Some("Drama"));
    assert_eq!(browse.sort, Sort::Name);
    assert_eq!(browse.item_types, kinds(&[ItemKind::MOVIE]));
}
