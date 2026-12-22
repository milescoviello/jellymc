use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::client::JellyfinClient;
use crate::models::{BaseItem, ItemKind, ItemsPage};
use crate::query::{Filter, ItemQuery, Sort};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum CardStyle {
    #[default]
    Poster,
    Landscape,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Browse {
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub library_id: Option<String>,
    pub item_types: Vec<ItemKind>,
    #[serde(default)]
    pub sort: Sort,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub descending: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<Filter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub genre: Option<String>,
}

impl Browse {
    pub fn new(title: impl Into<String>, library_id: Option<String>, item_types: Vec<ItemKind>) -> Self {
        Self {
            title: title.into(),
            library_id,
            item_types,
            sort: Sort::Name,
            descending: None,
            filter: None,
            genre: None,
        }
    }

    pub fn sorted(self, sort: Sort) -> Self {
        Self { sort, ..self }
    }

    pub fn filtered(self, filter: Filter) -> Self {
        Self {
            filter: Some(filter),
            ..self
        }
    }

    pub fn in_genre(self, genre: impl Into<String>) -> Self {
        Self {
            genre: Some(genre.into()),
            ..self
        }
    }

    pub fn is_descending(&self) -> bool {
        self.descending.unwrap_or_else(|| self.sort.default_descending())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RowKind {
    ContinueWatching,
    RecentlyAdded,
    RecentlyReleased,
    TopRated,
    RecentlyViewed,
    StartWatching,
    Rediscover,
    NewEpisodes,
    Genre,
    Recommended,
    Watchlist,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct HomeRow {
    pub id: String,
    pub kind: RowKind,
    pub title: String,
    pub style: CardStyle,
    pub items: Vec<BaseItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub library_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub see_all: Option<Browse>,
}

impl HomeRow {
    pub fn new(
        id: impl Into<String>,
        kind: RowKind,
        title: impl Into<String>,
        style: CardStyle,
        items: Vec<BaseItem>,
    ) -> Self {
        Self {
            id: id.into(),
            kind,
            title: title.into(),
            style,
            items,
            library_id: None,
            see_all: None,
        }
    }
}

pub fn library_item_types(library: &BaseItem) -> Vec<ItemKind> {
    let kind = match library.collection_type.as_deref() {
        Some("movies") => ItemKind::MOVIE,
        Some("tvshows") => ItemKind::SERIES,
        Some("boxsets") => ItemKind::BOX_SET,
        Some("playlists") => ItemKind::PLAYLIST,
        Some("homevideos") => ItemKind::VIDEO,
        _ => return Vec::new(),
    };
    vec![ItemKind::new(kind)]
}

pub fn is_kind(item: &BaseItem, kind: &str) -> bool {
    item.item_type.as_ref().is_some_and(|found| found.0 == kind)
}

pub fn is_video(item: &BaseItem) -> bool {
    item.item_type.as_ref().is_some_and(ItemKind::is_video)
}

pub fn shuffled<T>(mut list: Vec<T>) -> Vec<T> {
    let mut state = (uuid::Uuid::new_v4().as_u128() as u64) | 1;
    for index in (1..list.len()).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        list.swap(index, (state % (index as u64 + 1)) as usize);
    }
    list
}

pub struct Queues;

impl Queues {
    pub fn after(item: &BaseItem, list: &[BaseItem]) -> Vec<BaseItem> {
        match list.iter().position(|candidate| candidate.id == item.id) {
            Some(index) => list[index + 1..].to_vec(),
            None => Vec::new(),
        }
    }

    pub fn shuffle(list: Vec<BaseItem>) -> Vec<BaseItem> {
        shuffled(list)
    }
}

pub struct Hubs;

impl Hubs {
    pub fn continue_watching(resume: Vec<BaseItem>, next_up: Vec<BaseItem>) -> Vec<BaseItem> {
        let mut sorted = resume;
        sorted.sort_by_key(|item| std::cmp::Reverse(item.user_data.as_ref().and_then(|data| data.last_played_date)));
        let mut seen = std::collections::HashSet::new();
        let mut row: Vec<BaseItem> = sorted
            .into_iter()
            .filter(|item| match &item.series_id {
                Some(show) => seen.insert(show.clone()),
                None => true,
            })
            .collect();
        row.extend(
            next_up
                .into_iter()
                .filter(|item| seen.insert(item.series_id.clone().unwrap_or_else(|| item.id.clone()))),
        );
        row
    }

    pub async fn watchlist(client: &JellyfinClient) -> Option<HomeRow> {
        let query = ItemQuery {
            recursive: true,
            include_item_types: kinds(&[ItemKind::MOVIE, ItemKind::SERIES]),
            filters: vec![Filter::Favorite],
            sort: Sort::DateAdded,
            descending: true,
            limit: 30,
            ..Default::default()
        };
        let items: Vec<BaseItem> = client
            .items(&query)
            .await
            .ok()?
            .items
            .into_iter()
            .filter(|item| !item.is_played())
            .collect();
        if items.is_empty() {
            return None;
        }
        let mut row = HomeRow::new("watchlist", RowKind::Watchlist, "Watchlist", CardStyle::Poster, items);
        row.see_all = Some(
            Browse::new("Watchlist", None, kinds(&[ItemKind::MOVIE, ItemKind::SERIES]))
                .sorted(Sort::DateAdded)
                .filtered(Filter::Favorite),
        );
        Some(row)
    }

    pub async fn home_for(library: &BaseItem, client: &JellyfinClient) -> Vec<HomeRow> {
        let Ok(items) = client.latest(&library.id, 20).await else {
            return Vec::new();
        };
        if items.is_empty() {
            return Vec::new();
        }
        let types = library_item_types(library);
        let style = if types == kinds(&[ItemKind::VIDEO]) {
            CardStyle::Landscape
        } else {
            CardStyle::Poster
        };
        let mut row = HomeRow::new(
            format!("added-{}", library.id),
            RowKind::RecentlyAdded,
            format!("Recently Added in {}", library.title()),
            style,
            items,
        );
        row.library_id = Some(library.id.clone());
        row.see_all = Some(Browse::new("Recently Added", Some(library.id.clone()), types).sorted(Sort::DateAdded));
        vec![row]
    }

    pub async fn recommended(library: &BaseItem, client: &JellyfinClient) -> Vec<HomeRow> {
        if library.collection_type.as_deref() == Some("tvshows") {
            Self::shows(library, client).await
        } else {
            Self::films(library, client).await
        }
    }

    async fn films(library: &BaseItem, client: &JellyfinClient) -> Vec<HomeRow> {
        let id = &library.id;
        let movies = || kinds(&[ItemKind::MOVIE]);
        let (resume, released, added, picks, top, viewed, rediscover, genres) = tokio::join!(
            client.resume(Some(id), 24, "Video"),
            Self::released(library, client, "Recently Released"),
            client.latest(id, 20),
            client.recommendations(id, 3, 12),
            Self::query(library, client, Sort::Rating, true, None, 20),
            Self::query(library, client, Sort::LastPlayed, true, Some(Filter::Played), 20),
            Self::query(library, client, Sort::LastPlayed, false, Some(Filter::Played), 20),
            Self::genre_rows(library, client, "Movies"),
        );
        let mut rows = vec![row(
            "continue",
            RowKind::ContinueWatching,
            "Continue Watching",
            CardStyle::Landscape,
            resume.unwrap_or_default(),
            library,
            None,
        )];
        rows.extend(released);
        rows.push(row(
            "added",
            RowKind::RecentlyAdded,
            "Recently Added",
            CardStyle::Poster,
            added.unwrap_or_default(),
            library,
            Some(Browse::new("Recently Added", Some(id.clone()), movies()).sorted(Sort::DateAdded)),
        ));
        for pick in picks.unwrap_or_default().into_iter().take(3) {
            let Some(title) = pick.title() else {
                continue;
            };
            let key = format!("pick-{}", pick.category_id.clone().unwrap_or_else(|| title.clone()));
            rows.push(row(
                &key,
                RowKind::Recommended,
                &title,
                CardStyle::Poster,
                pick.items.unwrap_or_default(),
                library,
                None,
            ));
        }
        rows.push(row(
            "top",
            RowKind::TopRated,
            "Top Rated",
            CardStyle::Poster,
            items(top),
            library,
            Some(Browse::new("Top Rated", Some(id.clone()), movies()).sorted(Sort::Rating)),
        ));
        rows.extend(genres);
        rows.push(row(
            "viewed",
            RowKind::RecentlyViewed,
            "Recently Viewed",
            CardStyle::Poster,
            items(viewed),
            library,
            Some(
                Browse::new("Recently Viewed", Some(id.clone()), movies())
                    .sorted(Sort::LastPlayed)
                    .filtered(Filter::Played),
            ),
        ));
        rows.push(row(
            "rediscover",
            RowKind::Rediscover,
            "Rediscover",
            CardStyle::Poster,
            items(rediscover),
            library,
            None,
        ));
        rows.retain(|row| !row.items.is_empty());
        rows
    }

    async fn shows(library: &BaseItem, client: &JellyfinClient) -> Vec<HomeRow> {
        let id = &library.id;
        let series = || kinds(&[ItemKind::SERIES]);
        let (resume, next_up, added, aired, fresh, touched, top, genres) = tokio::join!(
            client.resume(Some(id), 24, "Video"),
            client.next_up(None, Some(id), 24),
            client.latest(id, 20),
            Self::new_episodes(library, client),
            Self::query(library, client, Sort::DateAdded, true, None, 60),
            Self::query(library, client, Sort::LastPlayed, false, None, 100),
            Self::query(library, client, Sort::Rating, true, None, 20),
            Self::genre_rows(library, client, "Shows"),
        );
        let continuing = Self::continue_watching(resume.unwrap_or_default(), next_up.unwrap_or_default());
        let mut rows = vec![row(
            "continue",
            RowKind::ContinueWatching,
            "Continue Watching",
            CardStyle::Landscape,
            continuing.clone(),
            library,
            None,
        )];
        rows.push(row(
            "added",
            RowKind::RecentlyAdded,
            "Recently Added",
            CardStyle::Poster,
            added.unwrap_or_default(),
            library,
            Some(Browse::new("Recently Added", Some(id.clone()), series()).sorted(Sort::DateAdded)),
        ));
        rows.push(row(
            "aired",
            RowKind::NewEpisodes,
            "New Episodes",
            CardStyle::Landscape,
            aired.unwrap_or_default(),
            library,
            None,
        ));
        let unstarted: Vec<BaseItem> = items(fresh)
            .into_iter()
            .filter(|item| {
                item.user_data
                    .as_ref()
                    .and_then(|data| data.played_percentage)
                    .unwrap_or(0.0)
                    == 0.0
                    && !item.is_played()
            })
            .take(20)
            .collect();
        rows.push(row(
            "start",
            RowKind::StartWatching,
            "Start Watching",
            CardStyle::Poster,
            unstarted,
            library,
            None,
        ));
        if let Some(show) = continuing.first() {
            let show_id = show
                .series_id
                .clone()
                .or_else(|| is_kind(show, ItemKind::SERIES).then(|| show.id.clone()));
            if let Some(show_id) = show_id
                && let Ok(alike) = client.similar(&show_id, 16).await
            {
                let alike: Vec<BaseItem> = alike.into_iter().filter(|item| item.id != show_id).collect();
                if !alike.is_empty() {
                    let name = show.series_name.clone().unwrap_or_else(|| show.title());
                    rows.push(row(
                        "because",
                        RowKind::Recommended,
                        &format!("Because You Watched {name}"),
                        CardStyle::Poster,
                        alike,
                        library,
                        None,
                    ));
                }
            }
        }
        rows.push(row(
            "top",
            RowKind::TopRated,
            "Top Rated",
            CardStyle::Poster,
            items(top),
            library,
            Some(Browse::new("Top Rated", Some(id.clone()), series()).sorted(Sort::Rating)),
        ));
        rows.extend(genres);
        let lapsed: Vec<BaseItem> = items(touched)
            .into_iter()
            .filter(|item| {
                let done = item
                    .user_data
                    .as_ref()
                    .and_then(|data| data.played_percentage)
                    .unwrap_or(0.0);
                done > 0.0 && done < 100.0 && !item.is_played()
            })
            .take(20)
            .collect();
        rows.push(row(
            "rediscover",
            RowKind::Rediscover,
            "Rediscover",
            CardStyle::Poster,
            lapsed,
            library,
            None,
        ));
        rows.retain(|row| !row.items.is_empty());
        rows
    }

    async fn released(library: &BaseItem, client: &JellyfinClient, title: &str) -> Option<HomeRow> {
        let query = ItemQuery {
            parent_id: Some(library.id.clone()),
            include_item_types: kinds(&[ItemKind::MOVIE]),
            recursive: true,
            sort: Sort::Premiere,
            descending: true,
            released_by: Some(Utc::now()),
            limit: 20,
            ..Default::default()
        };
        let items = client.items(&query).await.ok()?.items;
        if items.is_empty() {
            return None;
        }
        let mut row = HomeRow::new(
            format!("released-{}", library.id),
            RowKind::RecentlyReleased,
            title,
            CardStyle::Poster,
            items,
        );
        row.library_id = Some(library.id.clone());
        row.see_all = Some(
            Browse::new("Recently Released", Some(library.id.clone()), kinds(&[ItemKind::MOVIE]))
                .sorted(Sort::Premiere),
        );
        Some(row)
    }

    async fn new_episodes(library: &BaseItem, client: &JellyfinClient) -> Option<Vec<BaseItem>> {
        let query = ItemQuery {
            parent_id: Some(library.id.clone()),
            include_item_types: kinds(&[ItemKind::EPISODE]),
            recursive: true,
            sort: Sort::Premiere,
            descending: true,
            released_by: Some(Utc::now()),
            limit: 20,
            ..Default::default()
        };
        client.items(&query).await.ok().map(|page| page.items)
    }

    async fn genre_rows(library: &BaseItem, client: &JellyfinClient, noun: &str) -> Vec<HomeRow> {
        let types = library_item_types(library);
        let Ok(genres) = client.genres(&library.id, &types).await else {
            return Vec::new();
        };
        let full: Vec<BaseItem> = genres
            .into_iter()
            .filter(|genre| genre.child_count.unwrap_or(0) >= 3)
            .collect();
        let mut rows = Vec::new();
        for genre in shuffled(full).into_iter().take(2) {
            let name = genre.title();
            let query = ItemQuery {
                parent_id: Some(library.id.clone()),
                include_item_types: types.clone(),
                recursive: true,
                genres: vec![name.clone()],
                sort: Sort::Rating,
                descending: true,
                limit: 20,
                ..Default::default()
            };
            let Ok(page) = client.items(&query).await else {
                continue;
            };
            if page.items.len() < 3 {
                continue;
            }
            rows.push(row(
                &format!("genre-{name}"),
                RowKind::Genre,
                &format!("Top {noun} in {name}"),
                CardStyle::Poster,
                page.items,
                library,
                Some(
                    Browse::new(name.clone(), Some(library.id.clone()), types.clone())
                        .sorted(Sort::Rating)
                        .in_genre(name),
                ),
            ));
        }
        rows
    }

    async fn query(
        library: &BaseItem,
        client: &JellyfinClient,
        sort: Sort,
        descending: bool,
        filter: Option<Filter>,
        limit: i64,
    ) -> Option<ItemsPage<BaseItem>> {
        let query = ItemQuery {
            parent_id: Some(library.id.clone()),
            include_item_types: library_item_types(library),
            recursive: true,
            sort,
            descending,
            filters: filter.into_iter().collect(),
            limit,
            ..Default::default()
        };
        client.items(&query).await.ok()
    }
}

fn items(page: Option<ItemsPage<BaseItem>>) -> Vec<BaseItem> {
    page.map(|page| page.items).unwrap_or_default()
}

pub(crate) fn kinds(names: &[&str]) -> Vec<ItemKind> {
    names.iter().map(|name| ItemKind::new(*name)).collect()
}

fn row(
    id: &str,
    kind: RowKind,
    title: &str,
    style: CardStyle,
    items: Vec<BaseItem>,
    library: &BaseItem,
    see_all: Option<Browse>,
) -> HomeRow {
    HomeRow {
        id: format!("{id}-{}", library.id),
        kind,
        title: title.to_string(),
        style,
        items,
        library_id: Some(library.id.clone()),
        see_all,
    }
}

#[cfg(test)]
mod tests;
