use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::client::JellyfinClient;
use crate::diagnostics::Diagnostics;
use crate::json;
use crate::models::BaseItem;
use crate::paths::write_atomic;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct OutboxEntry {
    pub item_id: String,
    pub position: f64,
    pub played: bool,
    #[serde(with = "json::date")]
    pub date: DateTime<Utc>,
}

pub struct Outbox {
    file: PathBuf,
    entries: Mutex<Vec<OutboxEntry>>,
    flushing: AtomicBool,
}

impl Outbox {
    pub fn load(file: PathBuf) -> Self {
        let entries = fs::read(&file)
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default();
        Self {
            file,
            entries: Mutex::new(entries),
            flushing: AtomicBool::new(false),
        }
    }

    pub fn entries(&self) -> Vec<OutboxEntry> {
        self.entries.lock().unwrap().clone()
    }

    pub fn add(&self, item_id: &str, position: f64, duration: f64) {
        let played = duration > 0.0 && position / duration > 0.9;
        let mut entries = self.entries.lock().unwrap();
        entries.retain(|entry| entry.item_id != item_id);
        entries.push(OutboxEntry {
            item_id: item_id.to_string(),
            position: if played { 0.0 } else { position },
            played,
            date: Utc::now(),
        });
        self.save(&entries);
    }

    pub fn applying(&self, item: &BaseItem) -> BaseItem {
        let entries = self.entries.lock().unwrap();
        let Some(entry) = entries.iter().find(|entry| entry.item_id == item.id) else {
            return item.clone();
        };
        let mut item = item.clone();
        let mut data = item.user_data.take().unwrap_or_default();
        data.playback_position_ticks = Some(json::from_seconds(entry.position));
        if entry.played {
            data.played = Some(true);
        }
        item.user_data = Some(data);
        item
    }

    pub fn position(&self, item_id: &str) -> Option<f64> {
        self.entries
            .lock()
            .unwrap()
            .iter()
            .find(|entry| entry.item_id == item_id)
            .map(|entry| entry.position)
    }

    pub async fn flush(&self, client: &JellyfinClient, diagnostics: &Diagnostics) {
        let pending = self.entries();
        if pending.is_empty() || self.flushing.swap(true, Ordering::AcqRel) {
            return;
        }
        let mut sent = 0;
        for entry in pending {
            let written = client
                .set_position(entry.position, Some(entry.played), entry.date, &entry.item_id)
                .await;
            if written.is_err() {
                continue;
            }
            if entry.played {
                let _ = client.set_played(true, &entry.item_id).await;
            }
            self.entries
                .lock()
                .unwrap()
                .retain(|kept| !(kept.item_id == entry.item_id && kept.date == entry.date));
            sent += 1;
        }
        if sent > 0 {
            self.save(&self.entries.lock().unwrap());
            diagnostics.record(
                "outbox",
                &format!("sent {sent} saved position{}", if sent == 1 { "" } else { "s" }),
            );
        }
        self.flushing.store(false, Ordering::Release);
    }

    fn save(&self, entries: &[OutboxEntry]) {
        if let Ok(data) = serde_json::to_vec(entries) {
            let _ = write_atomic(&self.file, &data);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::DeviceIdentity;
    use crate::models::UserItemData;
    use crate::test_server::{TestServer, empty};

    fn outbox(temp: &tempfile::TempDir) -> Outbox {
        Outbox::load(temp.path().join("outbox.json"))
    }

    #[test]
    fn the_latest_place_wins_and_overrides_the_servers() {
        let temp = tempfile::tempdir().unwrap();
        let outbox = outbox(&temp);
        let film = BaseItem {
            id: "film".into(),
            run_time_ticks: Some(json::from_seconds(1000.0)),
            user_data: Some(UserItemData {
                playback_position_ticks: Some(json::from_seconds(100.0)),
                is_favorite: Some(true),
                ..Default::default()
            }),
            ..Default::default()
        };
        outbox.add("film", 200.0, 1000.0);
        outbox.add("film", 300.0, 1000.0);
        assert_eq!(outbox.entries().len(), 1);
        assert_eq!(outbox.position("film"), Some(300.0));
        let shown = outbox.applying(&film);
        assert_eq!(shown.resume_seconds(), 300.0);
        assert!(shown.is_favorite());
        assert!(!shown.is_played());
        let other = BaseItem {
            id: "other".into(),
            ..Default::default()
        };
        assert_eq!(outbox.applying(&other), other);
    }

    #[test]
    fn nearly_the_end_counts_as_watched() {
        let temp = tempfile::tempdir().unwrap();
        let outbox = outbox(&temp);
        outbox.add("film", 950.0, 1000.0);
        let shown = outbox.applying(&BaseItem {
            id: "film".into(),
            ..Default::default()
        });
        assert!(shown.is_played());
        assert_eq!(shown.resume_seconds(), 0.0);
    }

    #[test]
    fn keeps_what_it_has_across_launches() {
        let temp = tempfile::tempdir().unwrap();
        outbox(&temp).add("film", 42.0, 1000.0);
        assert_eq!(outbox(&temp).position("film"), Some(42.0));
    }

    #[test]
    fn reads_the_outbox_swift_wrote() {
        let temp = tempfile::tempdir().unwrap();
        fs::write(
            temp.path().join("outbox.json"),
            r#"[{"ItemId":"film","Position":42.5,"Played":false,"Date":"2026-12-20T18:00:00.123Z"}]"#,
        )
        .unwrap();
        let entries = outbox(&temp).entries();
        assert_eq!(entries[0].position, 42.5);
        assert_eq!(json::format_date(&entries[0].date), "2026-12-20T18:00:00.123Z");
        let written = serde_json::to_string(&entries).unwrap();
        assert!(written.contains(r#""Date":"2026-12-20T18:00:00.123Z""#));
    }

    #[tokio::test]
    async fn sending_empties_it_and_marks_what_was_finished() {
        let server = TestServer::start(|_| empty()).await;
        let temp = tempfile::tempdir().unwrap();
        let outbox = outbox(&temp);
        outbox.add("film", 950.0, 1000.0);
        outbox.add("episode", 30.0, 1000.0);
        let client = JellyfinClient::new(server.address.clone(), DeviceIdentity::new("Test", "device-1", "0.1.0"))
            .signed_in("secret-token", "user-1");
        let diagnostics = Diagnostics::new();
        outbox.flush(&client, &diagnostics).await;
        assert!(outbox.entries().is_empty());
        assert!(
            super::Outbox::load(temp.path().join("outbox.json"))
                .entries()
                .is_empty()
        );
        assert_eq!(server.find("POST", "/UserItems/film/UserData").len(), 1);
        assert_eq!(server.find("POST", "/UserPlayedItems/film").len(), 1);
        assert!(server.find("POST", "/UserPlayedItems/episode").is_empty());
        assert!(diagnostics.text().contains("sent 2 saved positions"));
    }

    #[tokio::test]
    async fn what_fails_stays_for_next_time() {
        let temp = tempfile::tempdir().unwrap();
        let outbox = outbox(&temp);
        outbox.add("film", 30.0, 1000.0);
        let client = JellyfinClient::new(
            crate::test_server::closed_address().await,
            DeviceIdentity::new("Test", "device-1", "0.1.0"),
        )
        .signed_in("secret-token", "user-1");
        outbox.flush(&client, &Diagnostics::new()).await;
        assert_eq!(outbox.entries().len(), 1);
    }
}
