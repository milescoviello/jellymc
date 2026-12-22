use super::*;

#[derive(Debug, Clone, PartialEq)]
pub enum DownloadState {
    Queued,
    Downloading,
    Done,
    Failed(String),
}

impl Serialize for DownloadState {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let value = match self {
            Self::Queued => json!({"Queued": {}}),
            Self::Downloading => json!({"Downloading": {}}),
            Self::Done => json!({"Done": {}}),
            Self::Failed(message) => json!({"Failed": {"_0": message}}),
        };
        value.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for DownloadState {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        let (name, payload) = single_case(&value).ok_or_else(|| serde::de::Error::custom("not a download state"))?;
        Ok(match name.as_str() {
            "Queued" => Self::Queued,
            "Downloading" => Self::Downloading,
            "Done" => Self::Done,
            "Failed" => Self::Failed(
                payload
                    .get("_0")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
            ),
            other => return Err(serde::de::Error::custom(format!("not a download state: {other}"))),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadQuality {
    Original,
    Converted { bitrate: i64 },
}

impl DownloadQuality {
    pub fn title(self) -> String {
        match self {
            Self::Original => "Original".into(),
            Self::Converted { bitrate } => format!("Converted, {} Mbps", bitrate / 1_000_000),
        }
    }
}

impl Serialize for DownloadQuality {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let value = match self {
            Self::Original => json!({"Original": {}}),
            Self::Converted { bitrate } => json!({"Converted": {"Bitrate": bitrate}}),
        };
        value.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for DownloadQuality {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        let (name, payload) = single_case(&value).ok_or_else(|| serde::de::Error::custom("not a download quality"))?;
        match name.as_str() {
            "Original" => Ok(Self::Original),
            "Converted" => payload
                .get("Bitrate")
                .and_then(Value::as_i64)
                .map(|bitrate| Self::Converted { bitrate })
                .ok_or_else(|| serde::de::Error::custom("a conversion without a bitrate")),
            other => Err(serde::de::Error::custom(format!("not a download quality: {other}"))),
        }
    }
}

fn single_case(value: &Value) -> Option<(String, Value)> {
    let object = value.as_object().filter(|object| object.len() == 1)?;
    let (name, payload) = object.iter().next()?;
    Some((name.clone(), payload.clone()))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DownloadSubtitle {
    pub stream_index: i64,
    pub file: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DownloadRecord {
    pub item: BaseItem,
    pub media_source_id: String,
    pub quality: DownloadQuality,
    pub state: DownloadState,
    pub progress: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    pub subtitles: Vec<DownloadSubtitle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub art: Option<String>,
    #[serde(with = "ticks::date")]
    pub added_at: DateTime<Utc>,
}

impl DownloadRecord {
    pub fn new(item: BaseItem, media_source_id: String, quality: DownloadQuality, added_at: DateTime<Utc>) -> Self {
        Self {
            item,
            media_source_id,
            quality,
            state: DownloadState::Queued,
            progress: 0.0,
            bytes: None,
            file: None,
            subtitles: Vec::new(),
            art: None,
            added_at,
        }
    }

    pub fn id(&self) -> &str {
        &self.item.id
    }

    pub fn is_done(&self) -> bool {
        self.state == DownloadState::Done
    }

    pub fn title(&self) -> String {
        if self.item.item_type.as_ref().map(|kind| kind.0.as_str()) != Some(ItemKind::EPISODE) {
            return self.item.title();
        }
        let episode = [self.item.episode_label(), Some(self.item.title())]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");
        [self.item.series_name.clone(), Some(episode)]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" · ")
    }

    pub fn status(&self) -> String {
        let size = self.bytes.map(ticks::byte_count);
        match &self.state {
            DownloadState::Queued => "Waiting".into(),
            DownloadState::Downloading => [
                Some("Downloading".to_string()),
                Some(format!("{}%", (self.progress * 100.0) as i64)),
                size,
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" · "),
            DownloadState::Done => [Some(self.quality.title()), size]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" · "),
            DownloadState::Failed(message) => format!("Failed: {message}"),
        }
    }
}
