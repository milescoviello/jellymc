use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::client::JellyfinClient;
use crate::library::{Queues, is_kind, is_video, kinds};
use crate::models::{BaseItem, ItemKind};
use crate::observe::Observers;
use crate::outbox::Outbox;
use crate::query::{ItemQuery, Sort};
use crate::response_cache::ResponseCache;

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct ItemSnapshot {
    pub item: Option<BaseItem>,
    pub seasons: Vec<BaseItem>,
    pub episodes: Vec<BaseItem>,
    pub next_episode: Option<BaseItem>,
    pub children: Vec<BaseItem>,
    pub similar: Vec<BaseItem>,
    pub extras: Vec<BaseItem>,
    pub error: Option<String>,
}

impl ItemSnapshot {
    fn kind_is(&self, kind: &str) -> bool {
        self.item.as_ref().is_some_and(|item| is_kind(item, kind))
    }

    fn videos(&self) -> Vec<BaseItem> {
        self.children.iter().filter(|child| is_video(child)).cloned().collect()
    }

    pub fn playable(&self) -> Option<BaseItem> {
        let item = self.item.as_ref()?;
        if self.kind_is(ItemKind::SERIES) {
            return self.next_episode.clone();
        }
        if self.kind_is(ItemKind::SEASON) {
            let last_played = |episode: &BaseItem| episode.user_data.as_ref().and_then(|data| data.last_played_date);
            let started = self
                .episodes
                .iter()
                .filter(|episode| episode.resume_seconds() > 0.0)
                .fold(None::<&BaseItem>, |best, episode| match best {
                    Some(best) if last_played(best) >= last_played(episode) => Some(best),
                    _ => Some(episode),
                });
            return started
                .or_else(|| self.episodes.iter().find(|episode| !episode.is_played()))
                .or(self.episodes.first())
                .cloned();
        }
        if self.kind_is(ItemKind::BOX_SET) {
            let films = self.videos();
            return films.iter().find(|film| !film.is_played()).or(films.first()).cloned();
        }
        if self.kind_is(ItemKind::PLAYLIST) {
            return self.videos().into_iter().next();
        }
        is_video(item).then(|| item.clone())
    }

    pub fn can_shuffle(&self) -> bool {
        if self.kind_is(ItemKind::SERIES) || self.kind_is(ItemKind::SEASON) {
            return true;
        }
        if self.kind_is(ItemKind::BOX_SET) || self.kind_is(ItemKind::PLAYLIST) {
            return self.videos().len() > 1;
        }
        false
    }

    pub fn queue_after_playable(&self) -> Vec<BaseItem> {
        if !(self.kind_is(ItemKind::BOX_SET) || self.kind_is(ItemKind::PLAYLIST)) {
            return Vec::new();
        }
        let Some(playable) = self.playable() else {
            return Vec::new();
        };
        Queues::after(&playable, &self.videos())
    }
}

pub struct ItemModel {
    pub id: String,
    cache: ResponseCache,
    outbox: Arc<Outbox>,
    state: Mutex<(ItemSnapshot, Option<JellyfinClient>)>,
    observers: Observers,
}

impl ItemModel {
    pub fn new(id: impl Into<String>, placeholder: Option<BaseItem>, cache_root: &Path, outbox: Arc<Outbox>) -> Self {
        Self {
            id: id.into(),
            cache: ResponseCache::new(cache_root),
            outbox,
            state: Mutex::new((
                ItemSnapshot {
                    item: placeholder,
                    ..Default::default()
                },
                None,
            )),
            observers: Observers::default(),
        }
    }

    pub fn snapshot(&self) -> ItemSnapshot {
        self.state.lock().unwrap().0.clone()
    }

    pub fn observers(&self) -> &Observers {
        &self.observers
    }

    fn update(&self, change: impl FnOnce(&mut ItemSnapshot)) {
        change(&mut self.state.lock().unwrap().0);
        self.observers.notify();
    }

    fn client(&self) -> Option<JellyfinClient> {
        self.state.lock().unwrap().1.clone()
    }

    pub async fn load(&self, client: &JellyfinClient) {
        let key = format!("item-{}", self.id);
        {
            let mut state = self.state.lock().unwrap();
            state.1 = Some(client.clone());
            let has_sources = state.0.item.as_ref().is_some_and(|item| item.media_sources.is_some());
            if !has_sources && let Some(cached) = self.cache.load::<BaseItem>(&key) {
                state.0.item = Some(self.outbox.applying(&cached));
            }
        }
        self.observers.notify();
        let item = match client.item(&self.id).await {
            Ok(item) => item,
            Err(error) => {
                self.update(|snapshot| snapshot.error = Some(error.message));
                return;
            }
        };
        let _ = self.cache.store(&item, &key);
        self.update(|snapshot| {
            snapshot.item = Some(self.outbox.applying(&item));
            snapshot.error = None;
        });
        let wants_similar = is_kind(&item, ItemKind::MOVIE) || is_kind(&item, ItemKind::SERIES);
        let has_extras = item.local_trailer_count.unwrap_or(0) + item.special_feature_count.unwrap_or(0) > 0;
        let related = async {
            if wants_similar {
                client.similar(&self.id, 16).await.ok()
            } else {
                None
            }
        };
        let extra = async {
            if has_extras {
                Some(client.extras(&self.id).await)
            } else {
                None
            }
        };
        let (related, extra, ()) = tokio::join!(related, extra, self.load_children(&item, client));
        self.update(|snapshot| {
            snapshot.similar = related
                .unwrap_or_default()
                .into_iter()
                .filter(|similar| similar.id != self.id)
                .collect();
            snapshot.extras = extra.unwrap_or_default();
        });
    }

    async fn load_children(&self, item: &BaseItem, client: &JellyfinClient) {
        let kind = item.item_type.as_ref().map(|kind| kind.0.clone()).unwrap_or_default();
        match kind.as_str() {
            ItemKind::SERIES => {
                let (seasons, next) = tokio::join!(client.seasons(&self.id), client.next_up(Some(&self.id), None, 1));
                let seasons = seasons.unwrap_or_default();
                let mut next_episode = next
                    .ok()
                    .and_then(|found| found.into_iter().next())
                    .map(|episode| self.outbox.applying(&episode));
                if next_episode.is_none()
                    && let Some(first) = seasons.first()
                {
                    next_episode = client
                        .episodes(&self.id, Some(&first.id))
                        .await
                        .ok()
                        .and_then(|episodes| episodes.into_iter().next());
                }
                self.update(|snapshot| {
                    snapshot.seasons = seasons;
                    snapshot.next_episode = next_episode;
                });
            }
            ItemKind::SEASON => {
                if let Some(series_id) = &item.series_id {
                    let episodes: Vec<BaseItem> = client
                        .episodes(series_id, Some(&self.id))
                        .await
                        .unwrap_or_default()
                        .iter()
                        .map(|episode| self.outbox.applying(episode))
                        .collect();
                    self.update(|snapshot| snapshot.episodes = episodes);
                }
            }
            ItemKind::PERSON => {
                let query = ItemQuery {
                    recursive: true,
                    sort: Sort::Premiere,
                    descending: true,
                    limit: 300,
                    person_ids: vec![self.id.clone()],
                    include_item_types: kinds(&[ItemKind::MOVIE, ItemKind::SERIES]),
                    ..Default::default()
                };
                self.set_children(client.items(&query).await.map(|page| page.items).unwrap_or_default());
            }
            ItemKind::PLAYLIST => {
                self.set_children(client.playlist_items(&self.id).await.unwrap_or_default());
            }
            ItemKind::BOX_SET | ItemKind::FOLDER | ItemKind::COLLECTION_FOLDER => {
                let query = ItemQuery {
                    parent_id: Some(self.id.clone()),
                    sort: Sort::Premiere,
                    limit: 500,
                    ..Default::default()
                };
                self.set_children(client.items(&query).await.map(|page| page.items).unwrap_or_default());
            }
            _ => {}
        }
    }

    fn set_children(&self, children: Vec<BaseItem>) {
        self.update(|snapshot| snapshot.children = children);
    }

    pub async fn shuffled(&self) -> Vec<BaseItem> {
        let snapshot = self.snapshot();
        let (Some(client), Some(item)) = (self.client(), snapshot.item.clone()) else {
            return Vec::new();
        };
        if is_kind(&item, ItemKind::SERIES) {
            return Queues::shuffle(client.episodes(&item.id, None).await.unwrap_or_default());
        }
        if is_kind(&item, ItemKind::SEASON) {
            return Queues::shuffle(snapshot.episodes);
        }
        if is_kind(&item, ItemKind::BOX_SET) || is_kind(&item, ItemKind::PLAYLIST) {
            return Queues::shuffle(snapshot.videos());
        }
        Vec::new()
    }

    pub async fn toggle_played(&self) {
        let (Some(client), Some(item)) = (self.client(), self.snapshot().item) else {
            return;
        };
        let played = !item.is_played();
        let Ok(data) = client.set_played(played, &item.id).await else {
            return;
        };
        let mark = |entry: &mut BaseItem| {
            entry.user_data = Some(entry.user_data.clone().unwrap_or_default().marked(played));
        };
        self.update(|snapshot| {
            if let Some(item) = snapshot.item.as_mut() {
                item.user_data = Some(data);
            }
            snapshot.episodes.iter_mut().for_each(mark);
            snapshot.seasons.iter_mut().for_each(mark);
        });
    }

    pub async fn toggle_favorite(&self) {
        let (Some(client), Some(item)) = (self.client(), self.snapshot().item) else {
            return;
        };
        if let Ok(data) = client.set_favorite(!item.is_favorite(), &item.id).await {
            self.update(|snapshot| {
                if let Some(item) = snapshot.item.as_mut() {
                    item.user_data = Some(data);
                }
            });
        }
    }

    pub async fn set_episode_played(&self, episode: &BaseItem, played: bool) {
        let Some(client) = self.client() else {
            return;
        };
        let Ok(data) = client.set_played(played, &episode.id).await else {
            return;
        };
        self.update(|snapshot| {
            for item in &mut snapshot.episodes {
                if item.id == episode.id {
                    item.user_data = Some(data.clone());
                }
            }
        });
    }
}

#[cfg(test)]
mod tests;
