use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use tokio::runtime::Handle;
use tokio::task::JoinHandle;

use crate::client::JellyfinClient;
use crate::library::{CardStyle, is_kind};
use crate::models::{BaseItem, ItemKind};
use crate::observe::Observers;
use crate::paths::write_atomic;

pub const RECENT_LIMIT: usize = 10;

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct SearchGroup {
    pub title: String,
    pub style: CardStyle,
    pub items: Vec<BaseItem>,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct SearchSnapshot {
    pub query: String,
    pub results: Vec<BaseItem>,
    pub is_searching: bool,
    pub recent: Vec<String>,
}

impl SearchSnapshot {
    pub fn groups(&self) -> Vec<SearchGroup> {
        [
            (ItemKind::MOVIE, "Movies", CardStyle::Poster),
            (ItemKind::SERIES, "Shows", CardStyle::Poster),
            (ItemKind::EPISODE, "Episodes", CardStyle::Landscape),
            (ItemKind::VIDEO, "Videos", CardStyle::Landscape),
            (ItemKind::BOX_SET, "Collections", CardStyle::Poster),
            (ItemKind::PERSON, "People", CardStyle::Poster),
        ]
        .into_iter()
        .filter_map(|(kind, title, style)| {
            let items: Vec<BaseItem> = self
                .results
                .iter()
                .filter(|item| is_kind(item, kind))
                .cloned()
                .collect();
            (!items.is_empty()).then(|| SearchGroup {
                title: title.into(),
                style,
                items,
            })
        })
        .collect()
    }
}

struct State {
    snapshot: SearchSnapshot,
    client: Option<JellyfinClient>,
    task: Option<JoinHandle<()>>,
}

pub struct SearchModel {
    recent_file: PathBuf,
    runtime: Handle,
    state: Mutex<State>,
    observers: Observers,
    this: Weak<SearchModel>,
}

impl SearchModel {
    pub fn new(recent_file: PathBuf, runtime: Handle) -> Arc<Self> {
        let recent = fs::read(&recent_file)
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default();
        Arc::new_cyclic(|this| Self {
            recent_file,
            runtime,
            state: Mutex::new(State {
                snapshot: SearchSnapshot {
                    recent,
                    ..Default::default()
                },
                client: None,
                task: None,
            }),
            observers: Observers::default(),
            this: this.clone(),
        })
    }

    pub fn snapshot(&self) -> SearchSnapshot {
        self.state.lock().unwrap().snapshot.clone()
    }

    pub fn observers(&self) -> &Observers {
        &self.observers
    }

    pub fn set_client(&self, client: Option<JellyfinClient>) {
        self.state.lock().unwrap().client = client;
    }

    pub fn set_query(&self, query: &str) {
        {
            let mut state = self.state.lock().unwrap();
            if state.snapshot.query == query {
                return;
            }
            state.snapshot.query = query.to_string();
            if let Some(task) = state.task.take() {
                task.abort();
            }
            let term = query.trim_matches([' ', '\t']).to_string();
            match state.client.clone() {
                Some(client) if term.chars().count() >= 2 => {
                    let this = self.this.clone();
                    state.task = Some(self.runtime.spawn(async move {
                        tokio::time::sleep(Duration::from_millis(300)).await;
                        let Some(model) = this.upgrade() else {
                            return;
                        };
                        model.update(|snapshot| snapshot.is_searching = true);
                        let found = client.search(&term, 24).await.unwrap_or_default();
                        model.update(|snapshot| {
                            snapshot.results = found;
                            snapshot.is_searching = false;
                        });
                    }));
                }
                _ => state.snapshot.results.clear(),
            }
        }
        self.observers.notify();
    }

    fn update(&self, change: impl FnOnce(&mut SearchSnapshot)) {
        change(&mut self.state.lock().unwrap().snapshot);
        self.observers.notify();
    }

    pub fn remember(&self, searched: Option<&str>) {
        let recent = {
            let mut state = self.state.lock().unwrap();
            let term = searched.unwrap_or(&state.snapshot.query).trim().to_string();
            if term.chars().count() < 2 {
                return;
            }
            let recent = &mut state.snapshot.recent;
            recent.retain(|existing| existing.to_lowercase() != term.to_lowercase());
            recent.insert(0, term);
            recent.truncate(RECENT_LIMIT);
            recent.clone()
        };
        self.save(&recent);
        self.observers.notify();
    }

    pub fn clear_recent(&self) {
        self.state.lock().unwrap().snapshot.recent.clear();
        self.save(&[]);
        self.observers.notify();
    }

    fn save(&self, recent: &[String]) {
        if let Ok(data) = serde_json::to_vec(recent) {
            let _ = write_atomic(&self.recent_file, &data);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::DeviceIdentity;
    use crate::test_server::{TestServer, eventually, json};

    #[tokio::test]
    async fn keeps_the_last_ten_newest_first_without_repeats() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("recent-searches.json");
        let search = SearchModel::new(file.clone(), Handle::current());
        for term in ["sintel", "bunny", "Sintel ", "x"] {
            search.set_query(term);
            search.remember(None);
        }
        assert_eq!(search.snapshot().recent, ["Sintel", "bunny"]);
        for index in 0..12 {
            search.set_query(&format!("term {index}"));
            search.remember(None);
        }
        assert_eq!(search.snapshot().recent.len(), 10);
        assert_eq!(search.snapshot().recent[0], "term 11");
        assert_eq!(
            SearchModel::new(file.clone(), Handle::current()).snapshot().recent,
            search.snapshot().recent
        );
        search.clear_recent();
        assert!(SearchModel::new(file, Handle::current()).snapshot().recent.is_empty());
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn typing_searches_once_it_settles_and_groups_by_kind() {
        let server = TestServer::start(|request| {
            let kind = request
                .query
                .split('&')
                .find_map(|pair| pair.strip_prefix("includeItemTypes="))
                .unwrap_or_default()
                .to_string();
            json(200, &format!(r#"{{"Items":[{{"Id":"{kind}-1","Type":"{kind}"}}]}}"#))
        })
        .await;
        let temp = tempfile::tempdir().unwrap();
        let search = SearchModel::new(temp.path().join("recent.json"), Handle::current());
        search.set_client(Some(
            JellyfinClient::new(server.address.clone(), DeviceIdentity::new("Test", "device-1", "0.1.0"))
                .signed_in("t", "u"),
        ));
        search.set_query("c");
        search.set_query("co");
        search.set_query("com");
        eventually(|| search.snapshot().results.len() == 6).await;
        assert_eq!(server.requests().len(), 6);
        let titles: Vec<String> = search
            .snapshot()
            .groups()
            .into_iter()
            .map(|group| group.title)
            .collect();
        assert_eq!(
            titles,
            ["Movies", "Shows", "Episodes", "Videos", "Collections", "People"]
        );
        search.set_query("c");
        assert!(search.snapshot().results.is_empty());
    }
}
