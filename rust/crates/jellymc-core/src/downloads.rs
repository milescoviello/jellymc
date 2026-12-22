use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Weak};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Value, json};
use tokio::runtime::Handle;
use url::Url;

use crate::artwork;
use crate::client::JellyfinClient;
use crate::diagnostics::Diagnostics;
use crate::json as ticks;
use crate::models::{BaseItem, ItemKind, MediaSource, MediaStream, MediaStreamKind};
use crate::observe::Observers;
use crate::paths::write_atomic;
use crate::playback::{ExternalSubtitle, PlayMethod, PlaybackPlan};
use crate::profiles::PlayerKind;

mod planner;
mod record;

pub use planner::*;
pub use record::*;

pub trait DownloadEvents: Send + Sync {
    fn progressed(&self, id: &str, fraction: f64, bytes: Option<i64>);
    fn finished(&self, id: &str, result: Result<PathBuf, String>);
}

pub trait Downloader: Send + Sync {
    fn attach(&self, events: Weak<dyn DownloadEvents>);
    fn start(&self, id: &str, url: &Url);
    fn cancel(&self, id: &str);
    fn running_ids(&self) -> Vec<String>;
}

#[derive(Default)]
struct State {
    records: BTreeMap<String, DownloadRecord>,
    client: Option<JellyfinClient>,
    active: Option<String>,
}

pub struct DownloadStore {
    root: PathBuf,
    downloader: Arc<dyn Downloader>,
    diagnostics: Arc<Diagnostics>,
    runtime: Handle,
    state: Mutex<State>,
    observers: Observers,
    this: Weak<DownloadStore>,
}

impl DownloadStore {
    pub fn new(
        root: PathBuf,
        downloader: Arc<dyn Downloader>,
        diagnostics: Arc<Diagnostics>,
        runtime: Handle,
    ) -> Arc<Self> {
        let _ = fs::create_dir_all(&root);
        let records: Vec<DownloadRecord> = fs::read(root.join("index.json"))
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default();
        let store = Arc::new_cyclic(|this: &Weak<DownloadStore>| Self {
            root,
            downloader,
            diagnostics,
            runtime,
            state: Mutex::new(State {
                records: records
                    .into_iter()
                    .map(|record| (record.id().to_string(), record))
                    .collect(),
                ..Default::default()
            }),
            observers: Observers::default(),
            this: this.clone(),
        });
        let events: Weak<dyn DownloadEvents> = store.this.clone();
        store.downloader.attach(events);
        store.reconcile();
        store
    }

    fn reconcile(&self) {
        let running = self.downloader.running_ids();
        {
            let mut state = self.state.lock().unwrap();
            for record in state.records.values_mut() {
                if record.state == DownloadState::Downloading && !running.contains(&record.item.id) {
                    record.state = DownloadState::Queued;
                }
            }
            state.active = running.into_iter().find(|id| state.records.contains_key(id));
            self.save(&state);
        }
        self.start_next();
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn observers(&self) -> &Observers {
        &self.observers
    }

    pub fn all(&self) -> Vec<DownloadRecord> {
        let mut all: Vec<DownloadRecord> = self.state.lock().unwrap().records.values().cloned().collect();
        all.sort_by_key(|record| std::cmp::Reverse(record.added_at));
        all
    }

    pub fn record(&self, item_id: &str) -> Option<DownloadRecord> {
        self.state.lock().unwrap().records.get(item_id).cloned()
    }

    pub fn connect(&self, client: Option<JellyfinClient>) {
        self.state.lock().unwrap().client = client;
        self.start_next();
    }

    pub fn download(&self, item: BaseItem, quality: DownloadQuality) {
        {
            let mut state = self.state.lock().unwrap();
            if state.records.get(&item.id).is_some_and(DownloadRecord::is_done) {
                return;
            }
            let Some(source) = item.media_sources.as_ref().and_then(|sources| sources.first()) else {
                return;
            };
            let record = DownloadRecord::new(item.clone(), source.id.clone(), quality, Utc::now());
            state.records.insert(item.id.clone(), record);
            self.save(&state);
        }
        self.observers.notify();
        self.start_next();
    }

    pub async fn download_for(&self, item: BaseItem, player: PlayerKind) {
        let mut item = item;
        if item.media_sources.is_none() {
            let Some(client) = self.state.lock().unwrap().client.clone() else {
                return;
            };
            let Ok(full) = client.item(&item.id).await else {
                return;
            };
            item = full;
        }
        let quality = DownloadPlanner::quality(&item, player, 20_000_000);
        self.download(item, quality);
    }

    pub async fn download_all(&self, episodes: Vec<BaseItem>, player: PlayerKind) {
        for episode in episodes {
            if self.record(&episode.id).is_none() {
                self.download_for(episode, player).await;
            }
        }
    }

    pub fn remove(&self, item_id: &str) {
        let cancel = {
            let mut state = self.state.lock().unwrap();
            let cancel = state.active.as_deref() == Some(item_id);
            if cancel {
                state.active = None;
            }
            state.records.remove(item_id);
            self.save(&state);
            cancel
        };
        if cancel {
            self.downloader.cancel(item_id);
        }
        let _ = fs::remove_dir_all(self.root.join(item_id));
        self.observers.notify();
        self.start_next();
    }

    pub fn retry(&self, item_id: &str) {
        {
            let mut state = self.state.lock().unwrap();
            let Some(record) = state.records.get_mut(item_id) else {
                return;
            };
            if !matches!(record.state, DownloadState::Failed(_)) {
                return;
            }
            record.state = DownloadState::Queued;
            record.progress = 0.0;
            self.save(&state);
        }
        self.observers.notify();
        self.start_next();
    }

    pub fn art_path(&self, record: &DownloadRecord) -> Option<PathBuf> {
        record.art.as_ref().map(|art| self.root.join(art))
    }

    pub fn total_bytes(&self) -> i64 {
        self.state
            .lock()
            .unwrap()
            .records
            .values()
            .filter_map(|record| record.bytes)
            .sum()
    }

    pub fn local_plan(&self, item_id: &str, start: f64) -> Option<PlaybackPlan> {
        let record = self.record(item_id).filter(DownloadRecord::is_done)?;
        let path = self.root.join(record.file.as_ref()?);
        if !path.exists() {
            return None;
        }
        let mut source = record
            .item
            .media_sources
            .as_ref()
            .and_then(|sources| sources.iter().find(|source| source.id == record.media_source_id))
            .cloned()
            .unwrap_or_else(|| MediaSource {
                id: record.media_source_id.clone(),
                ..Default::default()
            });
        let kept = |stream: &MediaStream| {
            record
                .subtitles
                .iter()
                .any(|subtitle| subtitle.stream_index == stream.index)
        };
        if matches!(record.quality, DownloadQuality::Converted { .. }) {
            let audios = source.audio_streams();
            let audio = audios
                .iter()
                .find(|stream| Some(stream.index) == source.default_audio_stream_index)
                .or(audios.first())
                .cloned();
            let mut streams: Vec<MediaStream> = source
                .streams()
                .into_iter()
                .filter(|stream| stream.kind == MediaStreamKind::Video)
                .collect();
            streams.extend(audio);
            streams.extend(source.subtitle_streams().into_iter().filter(|stream| kept(stream)));
            source.media_streams = Some(streams);
        }
        if let Some(streams) = source.media_streams.as_mut() {
            for stream in streams.iter_mut() {
                if stream.kind == MediaStreamKind::Subtitle && kept(stream) {
                    stream.delivery_method = Some("External".into());
                }
            }
        }
        let external_subtitles = record
            .subtitles
            .iter()
            .filter_map(|subtitle| {
                Some(ExternalSubtitle {
                    stream_index: subtitle.stream_index,
                    url: Url::from_file_path(self.root.join(&subtitle.file)).ok()?,
                    title: subtitle.title.clone(),
                    language: subtitle.language.clone(),
                    codec: Some("webvtt".into()),
                })
            })
            .collect();
        Some(PlaybackPlan {
            item_id: item_id.to_string(),
            play_session_id: None,
            method: PlayMethod::DirectPlay,
            url: Url::from_file_path(&path).ok()?,
            start_seconds: start,
            audio_index: source.audio_streams().first().map(|stream| stream.index),
            subtitle_index: None,
            external_subtitles,
            transcode_reasons: Vec::new(),
            http_headers: Default::default(),
            source,
        })
    }

    fn start_next(&self) {
        let (id, url, title) = {
            let mut state = self.state.lock().unwrap();
            if state.active.is_some() {
                return;
            }
            let Some(client) = state.client.clone() else {
                return;
            };
            let Some(next) = state
                .records
                .values()
                .filter(|record| record.state == DownloadState::Queued)
                .min_by_key(|record| record.added_at)
                .cloned()
            else {
                return;
            };
            let Some(url) = DownloadPlanner::url(&next, &client) else {
                return;
            };
            state.active = Some(next.item.id.clone());
            if let Some(record) = state.records.get_mut(&next.item.id) {
                record.state = DownloadState::Downloading;
            }
            self.save(&state);
            (
                next.item.id.clone(),
                url,
                format!("{}: {}", next.item.title(), next.quality.title()),
            )
        };
        self.observers.notify();
        self.downloader.start(&id, &url);
        self.diagnostics.record("downloads", &title);
    }

    fn on_progress(&self, id: &str, fraction: f64, bytes: Option<i64>) {
        let changed = {
            let mut state = self.state.lock().unwrap();
            let Some(record) = state.records.get_mut(id) else {
                return;
            };
            let mut progress = fraction;
            if progress <= 0.0
                && let (Some(bytes), Some(expected)) = (bytes, DownloadPlanner::expected_bytes(record))
            {
                progress = (bytes as f64 / expected as f64).min(0.99);
            }
            let grown = bytes.unwrap_or(0) - record.bytes.unwrap_or(0) >= 5_000_000;
            if progress - record.progress >= 0.01 || progress >= 1.0 || (progress <= 0.0 && grown) {
                record.progress = progress;
                if bytes.is_some() {
                    record.bytes = bytes;
                }
                true
            } else {
                false
            }
        };
        if changed {
            self.observers.notify();
        }
    }

    fn on_finished(&self, id: &str, result: Result<PathBuf, String>) {
        let record = {
            let mut state = self.state.lock().unwrap();
            if state.active.as_deref() == Some(id) {
                state.active = None;
            }
            state.records.get(id).cloned()
        };
        let Some(mut record) = record else {
            return;
        };
        let placed = result.and_then(|staged| self.place(&record, &staged));
        match placed {
            Err(message) => {
                record.state = DownloadState::Failed(message);
                self.store(record);
                self.start_next();
            }
            Ok((file, destination)) => {
                let retagged = ["mp4", "m4v", "mov"].contains(
                    &destination
                        .extension()
                        .and_then(|extension| extension.to_str())
                        .unwrap_or_default()
                        .to_lowercase()
                        .as_str(),
                ) && crate::mp4::retag_hevc(&destination).is_ok_and(|count| count > 0);
                if retagged {
                    self.diagnostics.record(
                        "downloads",
                        &format!("{}: HEVC retagged hvc1 for AVPlayer", record.item.title()),
                    );
                }
                record.file = Some(file);
                record.bytes = fs::metadata(&destination).ok().map(|metadata| metadata.len() as i64);
                record.progress = 1.0;
                self.store(record);
                let this = self.this.clone();
                let id = id.to_string();
                self.runtime.spawn(async move {
                    if let Some(store) = this.upgrade() {
                        store.fetch_extras(&id).await;
                    }
                });
            }
        }
    }

    fn place(&self, record: &DownloadRecord, staged: &Path) -> Result<(String, PathBuf), String> {
        let id = &record.item.id;
        let folder = self.root.join(id);
        fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
        let name = match record.quality {
            DownloadQuality::Original => format!("media.{}", file_extension(record)),
            DownloadQuality::Converted { .. } => "media.mp4".to_string(),
        };
        let destination = folder.join(&name);
        let _ = fs::remove_file(&destination);
        fs::rename(staged, &destination).map_err(|error| error.to_string())?;
        Ok((format!("{id}/{name}"), destination))
    }

    async fn fetch_extras(&self, id: &str) {
        let Some(mut record) = self.record(id) else {
            return;
        };
        let client = self.state.lock().unwrap().client.clone();
        if let Some(client) = client {
            for (stream, url) in DownloadPlanner::subtitle_urls(&record, &client) {
                let Some(data) = client.fetch(&url).await else {
                    continue;
                };
                let file = format!("{id}/subtitle-{}.vtt", stream.index);
                if fs::write(self.root.join(&file), data).is_ok() {
                    record.subtitles.push(DownloadSubtitle {
                        stream_index: stream.index,
                        file,
                        language: stream.language.clone(),
                        title: stream.label(),
                    });
                }
            }
            if let Some(url) = artwork::landscape(&record.item, &client, 480)
                && let Some(data) = client.fetch(&url).await
            {
                let file = format!("{id}/art.jpg");
                if fs::write(self.root.join(&file), data).is_ok() {
                    record.art = Some(file);
                }
            }
        }
        record.state = DownloadState::Done;
        let message = format!("{}: done, {} subtitles", record.item.title(), record.subtitles.len());
        self.store(record);
        self.diagnostics.record("downloads", &message);
        self.start_next();
    }

    fn store(&self, record: DownloadRecord) {
        {
            let mut state = self.state.lock().unwrap();
            state.records.insert(record.item.id.clone(), record);
            self.save(&state);
        }
        self.observers.notify();
    }

    fn save(&self, state: &State) {
        let records: Vec<&DownloadRecord> = state.records.values().collect();
        if let Ok(data) = serde_json::to_vec(&records) {
            let _ = write_atomic(&self.root.join("index.json"), &data);
        }
    }
}

impl DownloadEvents for DownloadStore {
    fn progressed(&self, id: &str, fraction: f64, bytes: Option<i64>) {
        self.on_progress(id, fraction, bytes);
    }

    fn finished(&self, id: &str, result: Result<PathBuf, String>) {
        self.on_finished(id, result);
    }
}

fn file_extension(record: &DownloadRecord) -> String {
    let source = record
        .item
        .media_sources
        .as_ref()
        .and_then(|sources| sources.iter().find(|source| source.id == record.media_source_id));
    if let Some(extension) = source
        .and_then(|source| source.path.as_ref())
        .and_then(|path| path.split('.').next_back())
        .filter(|extension| extension.chars().count() <= 5)
    {
        return extension.to_string();
    }
    source
        .and_then(|source| source.container.as_ref())
        .and_then(|container| container.split(',').next())
        .map(str::to_string)
        .unwrap_or_else(|| "mkv".into())
}

pub mod http;

#[cfg(test)]
mod tests;
