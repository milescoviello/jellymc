use std::collections::HashSet;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use futures_util::future::join_all;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::client::JellyfinClient;
use crate::diagnostics::Diagnostics;
use crate::downloads::DownloadRecord;
use crate::library::{CardStyle, HomeRow, Hubs, RowKind};
use crate::models::BaseItem;
use crate::observe::Observers;
use crate::outbox::Outbox;
use crate::response_cache::ResponseCache;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct HomeSnapshot {
    pub rows: Vec<HomeRow>,
    pub libraries: Vec<BaseItem>,
    pub is_loading: bool,
    pub error: Option<String>,
    pub hidden_from_home: HashSet<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Cached {
    rows: Vec<HomeRow>,
    libraries: Vec<BaseItem>,
}

#[derive(Default)]
struct State {
    snapshot: HomeSnapshot,
    loaded: bool,
    latest_load: u64,
}

pub struct HomeModel {
    cache: ResponseCache,
    diagnostics: Arc<Diagnostics>,
    state: Mutex<State>,
    observers: Observers,
}

pub fn is_shown(view: &BaseItem) -> bool {
    matches!(
        view.collection_type.as_deref(),
        Some("movies" | "tvshows" | "boxsets" | "playlists" | "homevideos")
    )
}

pub fn shows_latest(view: &BaseItem) -> bool {
    matches!(
        view.collection_type.as_deref(),
        Some("movies" | "tvshows" | "homevideos")
    )
}

fn cache_key(client: &JellyfinClient) -> String {
    format!("home-v2-{}", client.user_id.as_deref().unwrap_or_default())
}

impl HomeModel {
    pub fn new(cache_root: &Path, diagnostics: Arc<Diagnostics>) -> Self {
        Self {
            cache: ResponseCache::new(cache_root),
            diagnostics,
            state: Mutex::default(),
            observers: Observers::default(),
        }
    }

    pub fn snapshot(&self) -> HomeSnapshot {
        self.state.lock().unwrap().snapshot.clone()
    }

    pub fn observers(&self) -> &Observers {
        &self.observers
    }

    fn update(&self, change: impl FnOnce(&mut State)) {
        change(&mut self.state.lock().unwrap());
        self.observers.notify();
    }

    pub async fn load(&self, client: &JellyfinClient, force: bool) {
        let load = {
            let mut state = self.state.lock().unwrap();
            if !state.loaded
                && let Some(cached) = self.cache.load::<Cached>(&cache_key(client))
            {
                state.snapshot.rows = cached.rows;
                state.snapshot.libraries = cached.libraries;
            }
            if !(force || !state.loaded || state.snapshot.rows.is_empty()) {
                drop(state);
                self.observers.notify();
                return;
            }
            state.loaded = true;
            state.latest_load += 1;
            state.snapshot.is_loading = true;
            state.latest_load
        };
        self.observers.notify();
        let started = Instant::now();
        let outcome = self.fetch(client, load).await;
        let finished = self.update_if_latest(load, |snapshot| {
            snapshot.is_loading = false;
            match &outcome {
                Ok(Some(rows)) => {
                    if snapshot.rows != *rows {
                        snapshot.rows = rows.clone();
                    }
                    snapshot.error = None;
                }
                Ok(None) => {}
                Err(message) => snapshot.error = Some(message.clone()),
            }
        });
        if finished && let Ok(Some(rows)) = outcome {
            let libraries = self.snapshot().libraries;
            let count = rows.len();
            let _ = self.cache.store(&Cached { rows, libraries }, &cache_key(client));
            self.diagnostics
                .record("home", &format!("{count} rows in {} ms", started.elapsed().as_millis()));
        }
    }

    fn update_if_latest(&self, load: u64, change: impl FnOnce(&mut HomeSnapshot)) -> bool {
        let latest = {
            let mut state = self.state.lock().unwrap();
            let latest = state.latest_load == load;
            if latest {
                change(&mut state.snapshot);
            }
            latest
        };
        if latest {
            self.observers.notify();
        }
        latest
    }

    async fn fetch(&self, client: &JellyfinClient, load: u64) -> Result<Option<Vec<HomeRow>>, String> {
        let (user, views) = tokio::join!(client.current_user(), client.user_views());
        let views: Vec<BaseItem> = views
            .map_err(|error| error.message)?
            .into_iter()
            .filter(is_shown)
            .collect();
        let current = self.update_if_latest(load, |snapshot| {
            if snapshot.libraries != views {
                snapshot.libraries = views.clone();
            }
        });
        if !current {
            return Ok(None);
        }
        let excluded: HashSet<String> = user
            .ok()
            .and_then(|user| user.configuration)
            .and_then(|configuration| configuration.latest_items_excludes)
            .unwrap_or_default()
            .into_iter()
            .collect();
        let latest = join_all(
            views
                .iter()
                .filter(|view| shows_latest(view) && !excluded.contains(&view.id))
                .map(|view| Hubs::home_for(view, client)),
        );
        let (resume, next_up, watchlist, per_library) = tokio::join!(
            client.resume(None, 24, "Video"),
            client.next_up(None, None, 24),
            Hubs::watchlist(client),
            latest,
        );
        let mut rows = Vec::new();
        let continuing = Hubs::continue_watching(resume.unwrap_or_default(), next_up.unwrap_or_default());
        if !continuing.is_empty() {
            rows.push(HomeRow::new(
                "continue",
                RowKind::ContinueWatching,
                "Continue Watching",
                CardStyle::Landscape,
                continuing,
            ));
        }
        rows.extend(watchlist);
        rows.extend(per_library.into_iter().flatten());
        Ok(Some(rows))
    }

    pub fn reset(&self) {
        self.update(|state| {
            state.snapshot.rows.clear();
            state.snapshot.libraries.clear();
            state.loaded = false;
        });
    }

    pub fn offline_rows(downloads: &[DownloadRecord], outbox: &Outbox) -> Vec<HomeRow> {
        let saved: Vec<BaseItem> = downloads
            .iter()
            .filter(|record| record.is_done())
            .map(|record| outbox.applying(&record.item))
            .collect();
        let (started, rest): (Vec<BaseItem>, Vec<BaseItem>) = saved
            .into_iter()
            .partition(|item| item.resume_seconds() > 0.0 && !item.is_played());
        let mut rows = Vec::new();
        if !started.is_empty() {
            rows.push(HomeRow::new(
                "offline-continue",
                RowKind::ContinueWatching,
                "Continue Watching",
                CardStyle::Landscape,
                started,
            ));
        }
        if !rest.is_empty() {
            rows.push(HomeRow::new(
                "offline-downloads",
                RowKind::RecentlyAdded,
                "Downloaded",
                CardStyle::Poster,
                rest,
            ));
        }
        rows
    }

    pub async fn load_home_settings(&self, client: &JellyfinClient) {
        let Ok(user) = client.current_user().await else {
            return;
        };
        let hidden = user
            .configuration
            .and_then(|configuration| configuration.latest_items_excludes)
            .unwrap_or_default()
            .into_iter()
            .collect();
        self.update(|state| state.snapshot.hidden_from_home = hidden);
    }

    pub async fn set_on_home(&self, library: &BaseItem, shown: bool, client: &JellyfinClient) {
        let mut hidden = self.snapshot().hidden_from_home;
        let before = hidden.clone();
        if shown {
            hidden.remove(&library.id);
        } else {
            hidden.insert(library.id.clone());
        }
        if hidden == before {
            return;
        }
        let mut sorted: Vec<String> = hidden.iter().cloned().collect();
        sorted.sort();
        let mut changes = Map::new();
        changes.insert(
            "LatestItemsExcludes".into(),
            Value::Array(sorted.into_iter().map(Value::String).collect()),
        );
        match client.update_configuration(changes).await {
            Ok(()) => {
                self.update(|state| state.snapshot.hidden_from_home = hidden);
                Box::pin(self.load(client, true)).await;
            }
            Err(error) => self
                .diagnostics
                .record("home", &format!("could not change Home: {error}")),
        }
    }

    pub fn replace(&self, item: &BaseItem) {
        self.update(|state| {
            for row in &mut state.snapshot.rows {
                for existing in &mut row.items {
                    if existing.id == item.id {
                        *existing = item.clone();
                    }
                }
            }
        });
    }
}

#[cfg(test)]
mod tests;
