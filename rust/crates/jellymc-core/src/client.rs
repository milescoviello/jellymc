use std::collections::BTreeMap;
use std::fmt;
use std::sync::OnceLock;
use std::time::Duration;

use chrono::{DateTime, Utc};
use futures_util::future::try_join_all;
use reqwest::{Method, RequestBuilder};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use url::Url;

use crate::json;
use crate::models::{
    AuthenticationResult, BaseItem, ItemKind, ItemsPage, LibraryFilters, MediaSegment, PlaybackInfoResponse,
    PublicSystemInfo, Recommendation, RemoteSession, User, UserItemData,
};
use crate::playback::PlaybackReport;
use crate::query::{ItemQuery, Sort, encode_component};

pub const LIST_FIELDS: &str = "PrimaryImageAspectRatio,Overview,ChildCount,RecursiveItemCount";
pub const DETAIL_FIELDS: &str = "Overview,Genres,People,Studios,Taglines,MediaSources,MediaStreams,Chapters,Trickplay,RemoteTrailers,PrimaryImageAspectRatio,ChildCount,RecursiveItemCount,ProductionLocations,ImageBlurHashes";
pub const IMAGE_TYPES: &str = "Primary,Backdrop,Thumb,Logo";

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceIdentity {
    pub client: String,
    pub device_name: String,
    pub device_id: String,
    pub version: String,
}

impl DeviceIdentity {
    pub fn new(device_name: impl Into<String>, device_id: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            client: "jellymc".into(),
            device_name: device_name.into(),
            device_id: device_id.into(),
            version: version.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    Http(u16),
    NotJellyfin,
    Decoding,
    BadUrl,
    Transport,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JellyfinError {
    pub kind: ErrorKind,
    pub message: String,
}

impl JellyfinError {
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn is_unauthorized(&self) -> bool {
        self.kind == ErrorKind::Http(401)
    }

    fn not_signed_in() -> Self {
        Self::new(ErrorKind::Http(401), "Not signed in.")
    }

    fn bad_url() -> Self {
        Self::new(ErrorKind::BadUrl, "Not a usable server address.")
    }
}

impl fmt::Display for JellyfinError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for JellyfinError {}

pub type Result<T> = std::result::Result<T, JellyfinError>;

pub type Query = BTreeMap<String, String>;

fn shared_http() -> reqwest::Client {
    static HTTP: OnceLock<reqwest::Client> = OnceLock::new();
    HTTP.get_or_init(reqwest::Client::new).clone()
}

#[derive(Clone)]
pub struct JellyfinClient {
    pub base_url: String,
    pub device: DeviceIdentity,
    pub token: Option<String>,
    pub user_id: Option<String>,
    http: reqwest::Client,
}

impl fmt::Debug for JellyfinClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("JellyfinClient")
            .field("base_url", &self.base_url)
            .field("user_id", &self.user_id)
            .finish_non_exhaustive()
    }
}

impl JellyfinClient {
    pub fn new(base_url: impl Into<String>, device: DeviceIdentity) -> Self {
        Self {
            base_url: base_url.into(),
            device,
            token: None,
            user_id: None,
            http: shared_http(),
        }
    }

    pub fn signed_in(&self, token: impl Into<String>, user_id: impl Into<String>) -> Self {
        Self {
            token: Some(token.into()),
            user_id: Some(user_id.into()),
            ..self.clone()
        }
    }

    pub fn host(&self) -> Option<String> {
        Url::parse(&self.base_url)
            .ok()?
            .host_str()
            .map(|host| host.trim_matches(['[', ']']).to_string())
    }

    pub fn authorization(&self) -> String {
        let value = |text: &str| text.replace('"', "'");
        let mut parts = vec![
            format!("Client=\"{}\"", value(&self.device.client)),
            format!("Device=\"{}\"", value(&self.device.device_name)),
            format!("DeviceId=\"{}\"", value(&self.device.device_id)),
            format!("Version=\"{}\"", value(&self.device.version)),
        ];
        if let Some(token) = &self.token {
            parts.push(format!("Token=\"{token}\""));
        }
        format!("MediaBrowser {}", parts.join(", "))
    }

    pub fn candidates(text: &str) -> Vec<String> {
        let trimmed = text.trim().trim_end_matches('/');
        if trimmed.is_empty() {
            return Vec::new();
        }
        if trimmed.contains("://") {
            return match Url::parse(trimmed) {
                Ok(url) if url.host_str().is_some_and(|host| !host.is_empty()) => vec![trimmed.to_string()],
                _ => Vec::new(),
            };
        }
        let Some(typed) = TypedAddress::parse(trimmed) else {
            return Vec::new();
        };
        let host = typed.host.trim_matches(['[', ']']);
        let is_address = host.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ':')
            || !host.contains('.')
            || host.ends_with(".local");
        if typed.port.is_some() {
            return vec![typed.url("http", None), typed.url("https", None)];
        }
        let plain = typed.url("http", Some(8096));
        let secure = typed.url("https", None);
        if is_address {
            vec![plain, secure]
        } else {
            vec![secure, plain]
        }
    }

    pub async fn public_info(&self) -> Result<PublicSystemInfo> {
        let info: PublicSystemInfo = self
            .get_with_timeout("System/Info/Public", Query::new(), Duration::from_secs(8))
            .await?;
        if info.version.is_none() || info.id.is_none() {
            return Err(JellyfinError::new(
                ErrorKind::NotJellyfin,
                "That address answered, but not as a Jellyfin server.",
            ));
        }
        Ok(info)
    }

    pub async fn authenticate(&self, username: &str, password: &str) -> Result<AuthenticationResult> {
        #[derive(Serialize)]
        #[serde(rename_all = "PascalCase")]
        struct Body<'a> {
            username: &'a str,
            pw: &'a str,
        }
        self.send_body(
            Method::POST,
            "Users/AuthenticateByName",
            Query::new(),
            &Body { username, pw: password },
        )
        .await
    }

    pub async fn current_user(&self) -> Result<User> {
        self.get("Users/Me", Query::new()).await
    }

    pub async fn update_configuration(&self, changes: Map<String, Value>) -> Result<()> {
        let user_id = self.user_id.clone().ok_or_else(JellyfinError::not_signed_in)?;
        let me = self
            .perform(self.request(Method::GET, "Users/Me", &Query::new(), DEFAULT_TIMEOUT)?)
            .await?;
        let mut configuration = match serde_json::from_slice::<Value>(&me) {
            Ok(Value::Object(mut object)) => match object.remove("Configuration") {
                Some(Value::Object(configuration)) => configuration,
                _ => return Err(no_settings()),
            },
            _ => return Err(no_settings()),
        };
        configuration.extend(changes);
        let query = Query::from([("userId".into(), user_id)]);
        let request = self.request(Method::POST, "Users/Configuration", &query, DEFAULT_TIMEOUT)?;
        self.perform(json_body(request, &Value::Object(configuration))?).await?;
        Ok(())
    }

    pub async fn roaming_settings(&self) -> Result<Option<String>> {
        let Some(query) = self.display_preferences_query() else {
            return Ok(None);
        };
        let data = self
            .perform(self.request(Method::GET, "DisplayPreferences/jellymc", &query, DEFAULT_TIMEOUT)?)
            .await?;
        let object: Value = serde_json::from_slice(&data)
            .map_err(|error| JellyfinError::new(ErrorKind::Decoding, error.to_string()))?;
        Ok(object
            .get("CustomPrefs")
            .and_then(|prefs| prefs.get("jellymc"))
            .and_then(Value::as_str)
            .map(str::to_string))
    }

    pub async fn save_roaming_settings(&self, settings: &str) -> Result<()> {
        let Some(query) = self.display_preferences_query() else {
            return Ok(());
        };
        let current = self
            .perform(self.request(Method::GET, "DisplayPreferences/jellymc", &query, DEFAULT_TIMEOUT)?)
            .await?;
        let mut object = match serde_json::from_slice::<Value>(&current) {
            Ok(Value::Object(object)) => object,
            _ => Map::new(),
        };
        let mut prefs = match object.remove("CustomPrefs") {
            Some(Value::Object(prefs)) => prefs,
            _ => Map::new(),
        };
        prefs.insert("jellymc".into(), Value::String(settings.into()));
        object.insert("CustomPrefs".into(), Value::Object(prefs));
        object.insert("Client".into(), Value::String("jellymc".into()));
        let request = self.request(Method::POST, "DisplayPreferences/jellymc", &query, DEFAULT_TIMEOUT)?;
        self.perform(json_body(request, &Value::Object(object))?).await?;
        Ok(())
    }

    fn display_preferences_query(&self) -> Option<Query> {
        let user_id = self.user_id.clone()?;
        Some(Query::from([
            ("userId".into(), user_id),
            ("client".into(), "jellymc".into()),
        ]))
    }

    pub async fn logout(&self) {
        let _ = self
            .send_no_content(Method::POST, "Sessions/Logout", Query::new())
            .await;
    }

    pub async fn register_capabilities(&self, playable_media_types: &[String], commands: &[String]) {
        #[derive(Serialize)]
        #[serde(rename_all = "PascalCase")]
        struct Body<'a> {
            playable_media_types: &'a [String],
            supported_commands: &'a [String],
            supports_media_control: bool,
            supports_persistent_identifier: bool,
        }
        let body = Body {
            playable_media_types,
            supported_commands: commands,
            supports_media_control: true,
            supports_persistent_identifier: true,
        };
        let _ = self
            .send_no_content_body(Method::POST, "Sessions/Capabilities/Full", Query::new(), &body)
            .await;
    }

    pub async fn user_views(&self) -> Result<Vec<BaseItem>> {
        let page: ItemsPage<BaseItem> = self.get("UserViews", self.user_query(Query::new())).await?;
        Ok(page.items)
    }

    pub async fn resume(&self, parent_id: Option<&str>, limit: i64, media_types: &str) -> Result<Vec<BaseItem>> {
        let mut query = self.user_query(pairs(&[
            ("limit", &limit.to_string()),
            ("mediaTypes", media_types),
            ("fields", LIST_FIELDS),
            ("enableImageTypes", IMAGE_TYPES),
            ("imageTypeLimit", "1"),
        ]));
        if let Some(parent_id) = parent_id {
            query.insert("parentId".into(), parent_id.into());
        }
        let page: ItemsPage<BaseItem> = self.get("UserItems/Resume", query).await?;
        Ok(page.items)
    }

    pub async fn next_up(&self, series_id: Option<&str>, parent_id: Option<&str>, limit: i64) -> Result<Vec<BaseItem>> {
        let mut query = self.user_query(pairs(&[
            ("limit", &limit.to_string()),
            ("fields", LIST_FIELDS),
            ("enableImageTypes", IMAGE_TYPES),
            ("imageTypeLimit", "1"),
            ("enableResumable", "false"),
            ("enableRewatching", "false"),
        ]));
        if let Some(series_id) = series_id {
            query.insert("seriesId".into(), series_id.into());
        }
        if let Some(parent_id) = parent_id {
            query.insert("parentId".into(), parent_id.into());
        }
        let page: ItemsPage<BaseItem> = self.get("Shows/NextUp", query).await?;
        Ok(page.items)
    }

    pub async fn latest(&self, parent_id: &str, limit: i64) -> Result<Vec<BaseItem>> {
        let query = self.user_query(pairs(&[
            ("parentId", parent_id),
            ("limit", &limit.to_string()),
            ("fields", LIST_FIELDS),
            ("enableImageTypes", IMAGE_TYPES),
            ("imageTypeLimit", "1"),
        ]));
        self.get("Items/Latest", query).await
    }

    pub async fn items(&self, query: &ItemQuery) -> Result<ItemsPage<BaseItem>> {
        self.get("Items", self.user_query(query.parameters())).await
    }

    pub async fn item(&self, id: &str) -> Result<BaseItem> {
        let query = self.user_query(pairs(&[("fields", DETAIL_FIELDS)]));
        self.get(&format!("Items/{id}"), query).await
    }

    pub async fn seasons(&self, series_id: &str) -> Result<Vec<BaseItem>> {
        let query = self.user_query(pairs(&[("fields", LIST_FIELDS), ("enableImageTypes", IMAGE_TYPES)]));
        let page: ItemsPage<BaseItem> = self.get(&format!("Shows/{series_id}/Seasons"), query).await?;
        Ok(page.items)
    }

    pub async fn episodes(&self, series_id: &str, season_id: Option<&str>) -> Result<Vec<BaseItem>> {
        let fields = format!("{LIST_FIELDS},MediaSources");
        let mut query = self.user_query(pairs(&[("fields", &fields), ("enableImageTypes", IMAGE_TYPES)]));
        if let Some(season_id) = season_id {
            query.insert("seasonId".into(), season_id.into());
        }
        let page: ItemsPage<BaseItem> = self.get(&format!("Shows/{series_id}/Episodes"), query).await?;
        Ok(page.items)
    }

    pub async fn recommendations(
        &self,
        parent_id: &str,
        categories: i64,
        items_each: i64,
    ) -> Result<Vec<Recommendation>> {
        let query = self.user_query(pairs(&[
            ("parentId", parent_id),
            ("categoryLimit", &categories.to_string()),
            ("itemLimit", &items_each.to_string()),
            ("fields", LIST_FIELDS),
        ]));
        self.get("Movies/Recommendations", query).await
    }

    pub async fn filters(&self, parent_id: &str, include_item_types: &[ItemKind]) -> Result<LibraryFilters> {
        let mut query = self.user_query(pairs(&[("parentId", parent_id)]));
        if !include_item_types.is_empty() {
            query.insert("includeItemTypes".into(), kinds(include_item_types));
        }
        self.get("Items/Filters", query).await
    }

    pub async fn genres(&self, parent_id: &str, include_item_types: &[ItemKind]) -> Result<Vec<BaseItem>> {
        let mut query = self.user_query(pairs(&[
            ("parentId", parent_id),
            ("sortBy", "SortName"),
            ("sortOrder", "Ascending"),
            ("enableImages", "false"),
        ]));
        if !include_item_types.is_empty() {
            query.insert("includeItemTypes".into(), kinds(include_item_types));
        }
        let page: ItemsPage<BaseItem> = self.get("Genres", query).await?;
        Ok(page.items)
    }

    pub async fn extras(&self, id: &str) -> Vec<BaseItem> {
        let features_path = format!("Items/{id}/SpecialFeatures");
        let trailers_path = format!("Items/{id}/LocalTrailers");
        let features = self.get::<Vec<BaseItem>>(&features_path, self.user_query(Query::new()));
        let trailers = self.get::<Vec<BaseItem>>(&trailers_path, self.user_query(Query::new()));
        let (features, trailers) = futures_util::future::join(features, trailers).await;
        let mut all = trailers.unwrap_or_default();
        all.extend(features.unwrap_or_default());
        all
    }

    pub async fn remote_sessions(&self) -> Result<Vec<RemoteSession>> {
        let Some(user_id) = self.user_id.clone() else {
            return Ok(Vec::new());
        };
        let query = pairs(&[("controllableByUserId", &user_id), ("activeWithinSeconds", "600")]);
        let sessions: Vec<RemoteSession> = self.get("Sessions", query).await?;
        Ok(sessions
            .into_iter()
            .filter(|session| {
                session.device_id.as_deref() != Some(self.device.device_id.as_str())
                    && session.supports_remote_control == Some(true)
                    && session
                        .playable_media_types
                        .as_ref()
                        .is_some_and(|types| types.iter().any(|kind| kind == "Video"))
            })
            .collect())
    }

    pub async fn playing_sessions(&self) -> Result<Vec<RemoteSession>> {
        let Some(user_id) = self.user_id.clone() else {
            return Ok(Vec::new());
        };
        let query = pairs(&[("controllableByUserId", &user_id), ("activeWithinSeconds", "960")]);
        let sessions: Vec<RemoteSession> = self
            .get_with_timeout("Sessions", query, Duration::from_secs(10))
            .await?;
        let mut playing: Vec<RemoteSession> = sessions
            .into_iter()
            .filter(|session| {
                session.device_id.as_deref() != Some(self.device.device_id.as_str())
                    && session.user_id.as_deref() == Some(user_id.as_str())
                    && session.now_playing_item.is_some()
                    && session.supports_remote_control == Some(true)
            })
            .collect();
        playing.sort_by_key(|session| std::cmp::Reverse(session.last_playback_check_in));
        Ok(playing)
    }

    pub async fn send_playstate(&self, command: &str, session_id: &str, seek_to: Option<f64>) -> Result<()> {
        let mut query = Query::new();
        if let Some(seconds) = seek_to {
            query.insert("seekPositionTicks".into(), json::from_seconds(seconds).to_string());
        }
        self.send_no_content(Method::POST, &format!("Sessions/{session_id}/Playing/{command}"), query)
            .await
    }

    pub async fn play(&self, item_id: &str, session_id: &str, start: Option<f64>, tracks: RemoteTracks) -> Result<()> {
        let mut query = pairs(&[("playCommand", "PlayNow"), ("itemIds", item_id)]);
        if let Some(start) = start.filter(|start| *start > 0.0) {
            query.insert("startPositionTicks".into(), json::from_seconds(start).to_string());
        }
        if let Some(id) = tracks.media_source_id {
            query.insert("mediaSourceId".into(), id);
        }
        if let Some(index) = tracks.audio_index {
            query.insert("audioStreamIndex".into(), index.to_string());
        }
        if let Some(index) = tracks.subtitle_index {
            query.insert("subtitleStreamIndex".into(), index.to_string());
        }
        self.send_no_content(Method::POST, &format!("Sessions/{session_id}/Playing"), query)
            .await
    }

    pub async fn playlists(&self) -> Result<Vec<BaseItem>> {
        let query = ItemQuery {
            recursive: true,
            include_item_types: vec![ItemKind::new(ItemKind::PLAYLIST)],
            sort: Sort::Name,
            limit: 200,
            ..Default::default()
        };
        Ok(self.items(&query).await?.items)
    }

    pub async fn playlist_items(&self, id: &str) -> Result<Vec<BaseItem>> {
        let query = self.user_query(pairs(&[
            ("fields", LIST_FIELDS),
            ("enableImageTypes", IMAGE_TYPES),
            ("imageTypeLimit", "1"),
        ]));
        let page: ItemsPage<BaseItem> = self.get(&format!("Playlists/{id}/Items"), query).await?;
        Ok(page.items)
    }

    pub async fn add_to_playlist(&self, playlist_id: &str, ids: &[String]) -> Result<()> {
        let query = self.user_query(pairs(&[("ids", &ids.join(","))]));
        self.send_no_content(Method::POST, &format!("Playlists/{playlist_id}/Items"), query)
            .await
    }

    pub async fn create_playlist(&self, name: &str, ids: &[String]) -> Result<String> {
        #[derive(Serialize)]
        #[serde(rename_all = "PascalCase")]
        struct Body<'a> {
            name: &'a str,
            ids: &'a [String],
            #[serde(skip_serializing_if = "Option::is_none")]
            user_id: Option<&'a str>,
            media_type: &'a str,
        }
        #[derive(Deserialize)]
        #[serde(rename_all = "PascalCase")]
        struct Created {
            id: String,
        }
        let body = Body {
            name,
            ids,
            user_id: self.user_id.as_deref(),
            media_type: "Video",
        };
        let created: Created = self.send_body(Method::POST, "Playlists", Query::new(), &body).await?;
        Ok(created.id)
    }

    pub async fn similar(&self, id: &str, limit: i64) -> Result<Vec<BaseItem>> {
        let query = self.user_query(pairs(&[("limit", &limit.to_string()), ("fields", LIST_FIELDS)]));
        let page: ItemsPage<BaseItem> = self.get(&format!("Items/{id}/Similar"), query).await?;
        Ok(page.items)
    }

    pub async fn search(&self, term: &str, limit_each: i64) -> Result<Vec<BaseItem>> {
        let kinds = [
            ItemKind::MOVIE,
            ItemKind::SERIES,
            ItemKind::EPISODE,
            ItemKind::BOX_SET,
            ItemKind::PERSON,
            ItemKind::VIDEO,
        ];
        let searches = kinds.iter().map(|kind| {
            let query = ItemQuery {
                search_term: Some(term.to_string()),
                recursive: true,
                limit: limit_each,
                include_item_types: vec![ItemKind::new(*kind)],
                ..Default::default()
            };
            async move { self.items(&query).await.map(|page| page.items) }
        });
        Ok(try_join_all(searches).await?.into_iter().flatten().collect())
    }

    pub async fn set_played(&self, played: bool, item_id: &str) -> Result<UserItemData> {
        let method = if played { Method::POST } else { Method::DELETE };
        self.send(
            method,
            &format!("UserPlayedItems/{item_id}"),
            self.user_query(Query::new()),
        )
        .await
    }

    pub async fn set_favorite(&self, favorite: bool, item_id: &str) -> Result<UserItemData> {
        let method = if favorite { Method::POST } else { Method::DELETE };
        self.send(
            method,
            &format!("UserFavoriteItems/{item_id}"),
            self.user_query(Query::new()),
        )
        .await
    }

    pub async fn set_position(
        &self,
        seconds: f64,
        played: Option<bool>,
        last_played: DateTime<Utc>,
        item_id: &str,
    ) -> Result<()> {
        #[derive(Serialize)]
        #[serde(rename_all = "PascalCase")]
        struct Body {
            playback_position_ticks: i64,
            #[serde(skip_serializing_if = "Option::is_none")]
            played: Option<bool>,
            last_played_date: String,
        }
        let body = Body {
            playback_position_ticks: json::from_seconds(seconds),
            played,
            last_played_date: json::format_date(&last_played),
        };
        let path = format!("UserItems/{item_id}/UserData");
        self.send_no_content_body(Method::POST, &path, self.user_query(Query::new()), &body)
            .await
    }

    pub async fn playback_info<B: Serialize>(&self, item_id: &str, request: &B) -> Result<PlaybackInfoResponse> {
        let path = format!("Items/{item_id}/PlaybackInfo");
        self.send_body(Method::POST, &path, self.user_query(Query::new()), request)
            .await
    }

    pub async fn report_start(&self, report: &PlaybackReport) {
        let _ = self
            .send_no_content_body(Method::POST, "Sessions/Playing", Query::new(), report)
            .await;
    }

    pub async fn report_progress(&self, report: &PlaybackReport) {
        let _ = self
            .send_no_content_body(Method::POST, "Sessions/Playing/Progress", Query::new(), report)
            .await;
    }

    pub async fn report_stopped(&self, report: &PlaybackReport) {
        let _ = self
            .send_no_content_body(Method::POST, "Sessions/Playing/Stopped", Query::new(), report)
            .await;
    }

    pub async fn ping(&self, play_session_id: &str) {
        let query = pairs(&[("playSessionId", play_session_id)]);
        let _ = self.send_no_content(Method::POST, "Sessions/Playing/Ping", query).await;
    }

    pub async fn media_segments(&self, item_id: &str) -> Result<Vec<MediaSegment>> {
        let page: ItemsPage<MediaSegment> = self.get(&format!("MediaSegments/{item_id}"), Query::new()).await?;
        Ok(page.items)
    }

    pub async fn send_log(&self, text: &str) -> Result<()> {
        let request = self
            .request(Method::POST, "ClientLog/Document", &Query::new(), DEFAULT_TIMEOUT)?
            .header("Content-Type", "text/plain")
            .body(text.to_string());
        self.perform(request).await?;
        Ok(())
    }

    pub fn socket_url(&self) -> Option<String> {
        let (scheme, rest) = self.base_url.split_once("://")?;
        let scheme = if scheme == "https" { "wss" } else { "ws" };
        let end = rest.find(['?', '#']).unwrap_or(rest.len());
        let address = rest[..end].strip_suffix('/').unwrap_or(&rest[..end]);
        let url = format!(
            "{scheme}://{address}/socket?deviceId={}",
            encode_component(&self.device.device_id)
        );
        Url::parse(&url).ok().map(|_| url)
    }

    pub fn authorized_url(&self, path: &str) -> Option<Url> {
        let trimmed = path.strip_prefix('/').unwrap_or(path);
        let joined = format!("{}/{trimmed}", self.base_url);
        let (address, query) = match joined.split_once('?') {
            Some((address, query)) => (address.to_string(), query.to_string()),
            None => (joined, String::new()),
        };
        let mut items: Vec<(String, Option<String>)> = query
            .split('&')
            .filter(|pair| !pair.is_empty())
            .map(|pair| match pair.split_once('=') {
                Some((name, value)) => (name.to_string(), Some(value.to_string())),
                None => (pair.to_string(), None),
            })
            .collect();
        let is_key = |name: &str| {
            let lower = name.to_ascii_lowercase();
            lower == "apikey" || lower == "api_key"
        };
        if let Some(token) = &self.token
            && !items.iter().any(|(name, _)| is_key(name))
        {
            items.push(("ApiKey".into(), Some(encode_component(token))));
        }
        for (name, _) in items.iter_mut() {
            if name.eq_ignore_ascii_case("api_key") {
                *name = "ApiKey".into();
            }
        }
        let query = items
            .iter()
            .map(|(name, value)| match value {
                Some(value) => format!("{name}={value}"),
                None => name.clone(),
            })
            .collect::<Vec<_>>()
            .join("&");
        let url = if query.is_empty() {
            address
        } else {
            format!("{address}?{query}")
        };
        Url::parse(&url).ok()
    }

    pub fn direct_stream_url(
        &self,
        item_id: &str,
        media_source_id: &str,
        play_session_id: Option<&str>,
        tag: Option<&str>,
    ) -> Option<Url> {
        let mut query = format!("static=true&mediaSourceId={media_source_id}");
        if let Some(id) = play_session_id {
            query.push_str(&format!("&playSessionId={id}"));
        }
        if let Some(tag) = tag {
            query.push_str(&format!("&Tag={tag}"));
        }
        self.authorized_url(&format!("Videos/{item_id}/stream?{query}"))
    }

    pub fn image_url(&self, image: ImageRequest<'_>) -> Option<Url> {
        let mut path = format!("Items/{}/Images/{}", image.item_id, image.image_type);
        if let Some(index) = image.index {
            path.push_str(&format!("/{index}"));
        }
        let mut query = format!("maxWidth={}&quality=90", image.max_width);
        if let Some(tag) = image.tag {
            query.push_str(&format!("&tag={}", encode_component(tag)));
        }
        Url::parse(&format!("{}/{path}?{query}", self.base_url)).ok()
    }

    pub fn user_image_url(&self, user_id: &str, tag: Option<&str>, max_width: i64) -> Option<Url> {
        let mut query = format!("maxWidth={max_width}");
        if let Some(tag) = tag {
            query.push_str(&format!("&tag={}", encode_component(tag)));
        }
        Url::parse(&format!("{}/Users/{user_id}/Images/Primary?{query}", self.base_url)).ok()
    }

    pub fn trickplay_tile_url(&self, item_id: &str, width: i64, index: i64, media_source_id: &str) -> Option<Url> {
        self.authorized_url(&format!(
            "Videos/{item_id}/Trickplay/{width}/{index}.jpg?mediaSourceId={media_source_id}"
        ))
    }

    pub async fn fetch(&self, url: &Url) -> Option<Vec<u8>> {
        let response = self.http.get(url.clone()).timeout(DEFAULT_TIMEOUT).send().await.ok()?;
        if response.status().as_u16() != 200 {
            return None;
        }
        response.bytes().await.ok().map(|data| data.to_vec())
    }

    pub fn user_query(&self, mut extra: Query) -> Query {
        if let Some(user_id) = &self.user_id {
            extra.insert("userId".into(), user_id.clone());
        }
        extra
    }

    fn request(&self, method: Method, path: &str, query: &Query, timeout: Duration) -> Result<RequestBuilder> {
        let mut address = format!("{}/{path}", self.base_url);
        if !query.is_empty() {
            let encoded = query
                .iter()
                .map(|(name, value)| format!("{}={}", encode_component(name), encode_component(value)))
                .collect::<Vec<_>>()
                .join("&");
            address = format!("{address}?{encoded}");
        }
        let url = Url::parse(&address).map_err(|_| JellyfinError::bad_url())?;
        if url.host_str().is_none_or(str::is_empty) {
            return Err(JellyfinError::bad_url());
        }
        Ok(self
            .http
            .request(method, url)
            .timeout(timeout)
            .header("Authorization", self.authorization())
            .header("Accept", "application/json"))
    }

    async fn perform(&self, request: RequestBuilder) -> Result<Vec<u8>> {
        let response = request.send().await.map_err(transport)?;
        let status = response.status().as_u16();
        let data = response.bytes().await.map_err(transport)?;
        if !(200..300).contains(&status) {
            let message = match status {
                401 => "The server did not accept the sign-in.".to_string(),
                403 => "This account is not allowed to do that.".to_string(),
                404 => "Not found on the server.".to_string(),
                _ => {
                    let body = String::from_utf8_lossy(&data[..data.len().min(300)]);
                    format!("The server answered {status}. {body}")
                }
            };
            return Err(JellyfinError::new(ErrorKind::Http(status), message));
        }
        Ok(data.to_vec())
    }

    pub async fn get<T: DeserializeOwned>(&self, path: &str, query: Query) -> Result<T> {
        self.get_with_timeout(path, query, DEFAULT_TIMEOUT).await
    }

    pub async fn get_with_timeout<T: DeserializeOwned>(
        &self,
        path: &str,
        query: Query,
        timeout: Duration,
    ) -> Result<T> {
        let data = self.perform(self.request(Method::GET, path, &query, timeout)?).await?;
        decode(&data, path)
    }

    pub async fn send<T: DeserializeOwned>(&self, method: Method, path: &str, query: Query) -> Result<T> {
        let data = self
            .perform(self.request(method, path, &query, DEFAULT_TIMEOUT)?)
            .await?;
        decode(&data, path)
    }

    pub async fn send_body<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        method: Method,
        path: &str,
        query: Query,
        body: &B,
    ) -> Result<T> {
        let request = json_body(self.request(method, path, &query, DEFAULT_TIMEOUT)?, body)?;
        decode(&self.perform(request).await?, path)
    }

    pub async fn send_no_content(&self, method: Method, path: &str, query: Query) -> Result<()> {
        self.perform(self.request(method, path, &query, DEFAULT_TIMEOUT)?)
            .await?;
        Ok(())
    }

    pub async fn send_no_content_body<B: Serialize + ?Sized>(
        &self,
        method: Method,
        path: &str,
        query: Query,
        body: &B,
    ) -> Result<()> {
        let request = json_body(self.request(method, path, &query, DEFAULT_TIMEOUT)?, body)?;
        self.perform(request).await?;
        Ok(())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RemoteTracks {
    pub media_source_id: Option<String>,
    pub audio_index: Option<i64>,
    pub subtitle_index: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageRequest<'a> {
    pub item_id: &'a str,
    pub image_type: &'a str,
    pub tag: Option<&'a str>,
    pub max_width: i64,
    pub index: Option<i64>,
}

impl<'a> ImageRequest<'a> {
    pub fn new(item_id: &'a str, image_type: &'a str, tag: Option<&'a str>, max_width: i64) -> Self {
        Self {
            item_id,
            image_type,
            tag,
            max_width,
            index: None,
        }
    }

    pub fn at(self, index: i64) -> Self {
        Self {
            index: Some(index),
            ..self
        }
    }
}

struct TypedAddress<'a> {
    user: Option<&'a str>,
    host: &'a str,
    port: Option<&'a str>,
    rest: &'a str,
}

impl<'a> TypedAddress<'a> {
    fn parse(text: &'a str) -> Option<Self> {
        Url::parse(&format!("http://{text}")).ok()?;
        let end = text.find(['/', '?', '#']).unwrap_or(text.len());
        let (authority, rest) = text.split_at(end);
        let (user, host_port) = match authority.rsplit_once('@') {
            Some((user, host_port)) => (Some(user), host_port),
            None => (None, authority),
        };
        let (host, port) = if host_port.starts_with('[') {
            let close = host_port.find(']')?;
            let port = host_port[close + 1..].strip_prefix(':');
            (&host_port[..=close], port)
        } else {
            match host_port.rsplit_once(':') {
                Some((host, port)) => (host, Some(port)),
                None => (host_port, None),
            }
        };
        let port = port.filter(|port| !port.is_empty());
        if host.is_empty() || port.is_some_and(|port| !port.bytes().all(|byte| byte.is_ascii_digit())) {
            return None;
        }
        Some(Self { user, host, port, rest })
    }

    fn url(&self, scheme: &str, default_port: Option<u16>) -> String {
        let user = self.user.map(|user| format!("{user}@")).unwrap_or_default();
        let port = match (self.port, default_port) {
            (Some(port), _) => format!(":{port}"),
            (None, Some(port)) => format!(":{port}"),
            (None, None) => String::new(),
        };
        format!("{scheme}://{user}{}{port}{}", self.host, self.rest)
    }
}

fn pairs(items: &[(&str, &str)]) -> Query {
    items
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

fn kinds(kinds: &[ItemKind]) -> String {
    kinds.iter().map(|kind| kind.0.as_str()).collect::<Vec<_>>().join(",")
}

fn json_body<B: Serialize + ?Sized>(request: RequestBuilder, body: &B) -> Result<RequestBuilder> {
    let data = serde_json::to_vec(body).map_err(|error| JellyfinError::new(ErrorKind::Decoding, error.to_string()))?;
    Ok(request.header("Content-Type", "application/json").body(data))
}

fn decode<T: DeserializeOwned>(data: &[u8], path: &str) -> Result<T> {
    serde_json::from_slice(data)
        .map_err(|error| JellyfinError::new(ErrorKind::Decoding, format!("Unexpected reply from {path}: {error}")))
}

fn no_settings() -> JellyfinError {
    JellyfinError::new(ErrorKind::Decoding, "The server sent no settings to change.")
}

fn transport(error: reqwest::Error) -> JellyfinError {
    let message = if error.is_timeout() {
        "The request timed out.".to_string()
    } else if error.is_connect() {
        "Could not connect to the server.".to_string()
    } else {
        error.without_url().to_string()
    };
    JellyfinError::new(ErrorKind::Transport, message)
}

#[cfg(test)]
mod tests;
