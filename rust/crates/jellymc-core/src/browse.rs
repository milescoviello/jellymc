use std::path::Path;
use std::sync::{Arc, Mutex, Weak};
use std::time::Instant;

use tokio::runtime::Handle;

use crate::client::JellyfinClient;
use crate::diagnostics::Diagnostics;
use crate::library::{Browse, CardStyle, HomeRow, Hubs, kinds, library_item_types};
use crate::models::{BaseItem, ItemKind, ItemsPage, LibraryFilters};
use crate::observe::Observers;
use crate::query::{Filter, ItemQuery, Sort};
use crate::response_cache::ResponseCache;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Resolution {
    Uhd,
    Hd,
    Sd,
}

impl Resolution {
    pub const ALL: [Resolution; 3] = [Self::Uhd, Self::Hd, Self::Sd];

    pub fn raw(self) -> &'static str {
        match self {
            Self::Uhd => "4K",
            Self::Hd => "HD",
            Self::Sd => "SD",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct Narrowing {
    pub filter: Option<Filter>,
    pub genre: Option<String>,
    pub decade: Option<i64>,
    pub content_rating: Option<String>,
    pub resolution: Option<Resolution>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct LibrarySnapshot {
    pub items: Vec<BaseItem>,
    pub total: Option<i64>,
    pub is_loading: bool,
    pub error: Option<String>,
    pub sort: Sort,
    pub descending: bool,
    pub narrowing: Narrowing,
    pub choices: LibraryFilters,
}

impl LibrarySnapshot {
    pub fn has_more(&self) -> bool {
        self.total.is_none_or(|total| (self.items.len() as i64) < total)
    }

    pub fn is_alphabetical(&self) -> bool {
        self.sort == Sort::Name && !self.descending
    }
}

struct LibraryState {
    snapshot: LibrarySnapshot,
    client: Option<JellyfinClient>,
    generation: u64,
}

pub struct LibraryModel {
    pub browse: Browse,
    cache: ResponseCache,
    runtime: Handle,
    state: Mutex<LibraryState>,
    observers: Observers,
    this: Weak<LibraryModel>,
}

impl LibraryModel {
    pub fn new(browse: Browse, cache_root: &Path, runtime: Handle) -> Arc<Self> {
        let snapshot = LibrarySnapshot {
            items: Vec::new(),
            total: None,
            is_loading: false,
            error: None,
            sort: browse.sort,
            descending: browse.is_descending(),
            narrowing: Narrowing {
                filter: browse.filter,
                genre: browse.genre.clone(),
                ..Default::default()
            },
            choices: LibraryFilters::default(),
        };
        Arc::new_cyclic(|this| Self {
            browse,
            cache: ResponseCache::new(cache_root),
            runtime,
            state: Mutex::new(LibraryState {
                snapshot,
                client: None,
                generation: 0,
            }),
            observers: Observers::default(),
            this: this.clone(),
        })
    }

    pub fn for_library(library: &BaseItem, cache_root: &Path, runtime: Handle) -> Arc<Self> {
        let browse = Browse::new(library.title(), Some(library.id.clone()), library_item_types(library));
        Self::new(browse, cache_root, runtime)
    }

    pub fn collections(cache_root: &Path, runtime: Handle) -> Arc<Self> {
        Self::new(
            Browse::new("Collections", None, kinds(&[ItemKind::BOX_SET])),
            cache_root,
            runtime,
        )
    }

    pub fn title(&self) -> &str {
        &self.browse.title
    }

    pub fn style(&self) -> CardStyle {
        let types = &self.browse.item_types;
        if *types == kinds(&[ItemKind::EPISODE]) || *types == kinds(&[ItemKind::VIDEO]) {
            CardStyle::Landscape
        } else {
            CardStyle::Poster
        }
    }

    pub fn snapshot(&self) -> LibrarySnapshot {
        self.state.lock().unwrap().snapshot.clone()
    }

    pub fn observers(&self) -> &Observers {
        &self.observers
    }

    pub fn active_filters(&self) -> usize {
        let narrowing = self.snapshot().narrowing;
        [
            narrowing.filter.is_some(),
            narrowing.genre.is_some() && narrowing.genre != self.browse.genre,
            narrowing.decade.is_some(),
            narrowing.content_rating.is_some(),
            narrowing.resolution.is_some(),
        ]
        .into_iter()
        .filter(|active| *active)
        .count()
    }

    pub fn set_sort(&self, sort: Sort) {
        self.change(|snapshot| {
            if snapshot.sort == sort {
                return false;
            }
            snapshot.sort = sort;
            snapshot.descending = sort.default_descending();
            true
        });
    }

    pub fn set_descending(&self, descending: bool) {
        self.change(|snapshot| std::mem::replace(&mut snapshot.descending, descending) != descending);
    }

    pub fn set_narrowing(&self, narrowing: Narrowing) {
        self.change(|snapshot| std::mem::replace(&mut snapshot.narrowing, narrowing.clone()) != narrowing);
    }

    pub fn clear_filters(&self) {
        self.set_narrowing(Narrowing {
            genre: self.browse.genre.clone(),
            ..Default::default()
        });
    }

    fn change(&self, change: impl FnOnce(&mut LibrarySnapshot) -> bool) {
        let changed = change(&mut self.state.lock().unwrap().snapshot);
        if changed {
            self.restart();
        }
    }

    fn restart(&self) {
        {
            let mut state = self.state.lock().unwrap();
            state.snapshot.items.clear();
            state.snapshot.total = None;
        }
        self.observers.notify();
        let this = self.this.clone();
        self.runtime.spawn(async move {
            if let Some(model) = this.upgrade() {
                model.fetch(0, true).await;
            }
        });
    }

    pub async fn load(&self, client: &JellyfinClient) {
        {
            let mut state = self.state.lock().unwrap();
            state.client = Some(client.clone());
            if !state.snapshot.items.is_empty() {
                return;
            }
            if let Some(cached) = self.cache.load::<ItemsPage<BaseItem>>(&self.cache_key(&state.snapshot)) {
                state.snapshot.items = cached.items;
                state.snapshot.total = cached.total_record_count;
            }
        }
        self.observers.notify();
        let filters = async {
            let id = self.browse.library_id.as_deref()?;
            client.filters(id, &self.browse.item_types).await.ok()
        };
        let (found, ()) = tokio::join!(filters, self.fetch(0, true));
        if let Some(found) = found {
            self.state.lock().unwrap().snapshot.choices = found;
            self.observers.notify();
        }
    }

    pub async fn load_more(&self) {
        let snapshot = self.snapshot();
        if snapshot.is_loading || !snapshot.has_more() {
            return;
        }
        self.fetch(snapshot.items.len() as i64, false).await;
    }

    pub async fn load_through(&self, index: usize) {
        loop {
            let snapshot = self.snapshot();
            if snapshot.items.len() > index || !snapshot.has_more() {
                return;
            }
            let before = snapshot.items.len();
            self.load_more().await;
            if self.snapshot().items.len() == before {
                return;
            }
        }
    }

    pub async fn index_of(&self, letter: &str) -> Option<i64> {
        let (client, snapshot) = {
            let state = self.state.lock().unwrap();
            (state.client.clone()?, state.snapshot.clone())
        };
        if !snapshot.is_alphabetical() {
            return None;
        }
        if letter == "#" {
            return Some(0);
        }
        let mut query = self.base_query(&snapshot);
        query.limit = 0;
        query.name_less_than = Some(letter.to_string());
        client.items(&query).await.ok()?.total_record_count
    }

    pub async fn shuffled(&self, limit: i64) -> Vec<BaseItem> {
        let (client, snapshot) = {
            let state = self.state.lock().unwrap();
            let Some(client) = state.client.clone() else {
                return Vec::new();
            };
            (client, state.snapshot.clone())
        };
        let mut query = self.base_query(&snapshot);
        query.sort = Sort::Random;
        query.limit = limit;
        let types = &self.browse.item_types;
        if *types == kinds(&[ItemKind::SERIES]) {
            query.include_item_types = kinds(&[ItemKind::EPISODE]);
        }
        if *types == kinds(&[ItemKind::BOX_SET]) || *types == kinds(&[ItemKind::PLAYLIST]) {
            return Vec::new();
        }
        client
            .items(&query)
            .await
            .map(|page| page.items.into_iter().filter(crate::library::is_video).collect())
            .unwrap_or_default()
    }

    fn cache_key(&self, snapshot: &LibrarySnapshot) -> String {
        let types: Vec<&str> = self.browse.item_types.iter().map(|kind| kind.0.as_str()).collect();
        let narrowing = &snapshot.narrowing;
        let narrowed = [
            narrowing.genre.clone().unwrap_or_default(),
            narrowing.decade.map(|decade| decade.to_string()).unwrap_or_default(),
            narrowing.content_rating.clone().unwrap_or_default(),
            narrowing
                .resolution
                .map(|resolution| resolution.raw().to_string())
                .unwrap_or_default(),
        ]
        .join(",");
        format!(
            "browse-{}-{}-{narrowed}-{}-{}-{}",
            self.browse.library_id.as_deref().unwrap_or("all"),
            types.join(","),
            snapshot.sort.raw(),
            snapshot.descending,
            narrowing.filter.map(Filter::raw).unwrap_or("all")
        )
    }

    fn base_query(&self, snapshot: &LibrarySnapshot) -> ItemQuery {
        let narrowing = &snapshot.narrowing;
        let mut query = ItemQuery {
            parent_id: self.browse.library_id.clone(),
            include_item_types: self.browse.item_types.clone(),
            recursive: !self.browse.item_types.is_empty(),
            genres: narrowing.genre.clone().into_iter().collect(),
            years: narrowing
                .decade
                .map(|decade| (decade..decade + 10).collect())
                .unwrap_or_default(),
            official_ratings: narrowing.content_rating.clone().into_iter().collect(),
            sort: snapshot.sort,
            descending: snapshot.descending,
            filters: narrowing.filter.into_iter().collect(),
            ..Default::default()
        };
        match narrowing.resolution {
            Some(Resolution::Uhd) => query.is_4k = Some(true),
            Some(Resolution::Hd) => {
                query.is_4k = Some(false);
                query.is_hd = Some(true);
            }
            Some(Resolution::Sd) => query.is_hd = Some(false),
            None => {}
        }
        query
    }

    async fn fetch(&self, start: i64, replacing: bool) {
        let (client, mine, mut query, key) = {
            let mut state = self.state.lock().unwrap();
            let Some(client) = state.client.clone() else {
                return;
            };
            state.generation += 1;
            state.snapshot.is_loading = true;
            let query = self.base_query(&state.snapshot);
            let key = self.cache_key(&state.snapshot);
            (client, state.generation, query, key)
        };
        self.observers.notify();
        query.start_index = start;
        query.limit = 120;
        let result = client.items(&query).await;
        {
            let mut state = self.state.lock().unwrap();
            if state.generation != mine {
                return;
            }
            state.snapshot.is_loading = false;
            match &result {
                Ok(page) => {
                    if replacing {
                        state.snapshot.items = page.items.clone();
                    } else {
                        state.snapshot.items.extend(page.items.iter().cloned());
                    }
                    state.snapshot.total = page.total_record_count;
                    state.snapshot.error = None;
                }
                Err(error) => state.snapshot.error = Some(error.message.clone()),
            }
        }
        self.observers.notify();
        if start == 0
            && let Ok(page) = result
        {
            let _ = self.cache.store(&page, &key);
        }
    }
}

pub struct GenresModel {
    pub library: BaseItem,
    genres: Mutex<Vec<BaseItem>>,
    observers: Observers,
}

impl GenresModel {
    pub fn new(library: BaseItem) -> Self {
        Self {
            library,
            genres: Mutex::default(),
            observers: Observers::default(),
        }
    }

    pub fn genres(&self) -> Vec<BaseItem> {
        self.genres.lock().unwrap().clone()
    }

    pub fn observers(&self) -> &Observers {
        &self.observers
    }

    pub async fn load(&self, client: &JellyfinClient) {
        if !self.genres().is_empty() {
            return;
        }
        let found = client
            .genres(&self.library.id, &library_item_types(&self.library))
            .await
            .unwrap_or_default();
        *self.genres.lock().unwrap() = found;
        self.observers.notify();
    }

    pub fn browse(&self, genre: &BaseItem) -> Browse {
        Browse::new(
            genre.title(),
            Some(self.library.id.clone()),
            library_item_types(&self.library),
        )
        .in_genre(genre.title())
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct RecommendedSnapshot {
    pub rows: Vec<HomeRow>,
    pub is_loading: bool,
}

pub struct RecommendedModel {
    pub library: BaseItem,
    cache: ResponseCache,
    diagnostics: Arc<Diagnostics>,
    state: Mutex<(RecommendedSnapshot, bool)>,
    observers: Observers,
}

impl RecommendedModel {
    pub fn new(library: BaseItem, cache_root: &Path, diagnostics: Arc<Diagnostics>) -> Self {
        Self {
            library,
            cache: ResponseCache::new(cache_root),
            diagnostics,
            state: Mutex::default(),
            observers: Observers::default(),
        }
    }

    pub fn snapshot(&self) -> RecommendedSnapshot {
        self.state.lock().unwrap().0.clone()
    }

    pub fn observers(&self) -> &Observers {
        &self.observers
    }

    pub async fn load(&self, client: &JellyfinClient, force: bool) {
        let key = format!("recommended-v1-{}", self.library.id);
        {
            let mut state = self.state.lock().unwrap();
            if state.0.rows.is_empty()
                && let Some(cached) = self.cache.load::<Vec<HomeRow>>(&key)
            {
                state.0.rows = cached;
            }
            if !force && state.1 {
                return;
            }
            state.1 = true;
            state.0.is_loading = true;
        }
        self.observers.notify();
        let started = Instant::now();
        let fresh = Hubs::recommended(&self.library, client).await;
        self.diagnostics.record(
            "home",
            &format!(
                "{} recommended: {} rows in {} ms",
                self.library.title(),
                fresh.len(),
                started.elapsed().as_millis()
            ),
        );
        {
            let mut state = self.state.lock().unwrap();
            state.0.is_loading = false;
            if !fresh.is_empty() && state.0.rows != fresh {
                state.0.rows = fresh.clone();
            }
        }
        self.observers.notify();
        if !fresh.is_empty() {
            let _ = self.cache.store(&fresh, &key);
        }
    }
}

#[cfg(test)]
mod tests;
