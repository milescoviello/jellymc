use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::runtime::Handle;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;

use crate::client::JellyfinClient;
use crate::diagnostics::Diagnostics;
use crate::json;

#[derive(Debug, Clone, PartialEq)]
pub enum ServerMessage {
    ForceKeepAlive { seconds: i64 },
    UserDataChanged(Vec<UserDataChange>),
    LibraryChanged,
    Play(RemotePlay),
    Playstate(RemotePlaystate),
    Command(RemoteCommand),
    Other(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct UserDataChange {
    pub item_id: String,
    pub playback_position_ticks: Option<i64>,
    pub played: Option<bool>,
    pub is_favorite: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct RemotePlay {
    pub item_ids: Option<Vec<String>>,
    pub start_position_ticks: Option<i64>,
    pub play_command: Option<String>,
    pub media_source_id: Option<String>,
    pub audio_stream_index: Option<i64>,
    pub subtitle_stream_index: Option<i64>,
    pub start_index: Option<i64>,
}

impl RemotePlay {
    pub fn item_id(&self) -> Option<String> {
        let ids = self.item_ids.as_ref().filter(|ids| !ids.is_empty())?;
        let index = self.start_index.unwrap_or(0).clamp(0, ids.len() as i64 - 1) as usize;
        Some(ids[index].clone())
    }

    pub fn start(&self) -> Option<f64> {
        self.start_position_ticks.map(json::seconds)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct RemotePlaystate {
    pub command: String,
    pub seek_position_ticks: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct RemoteCommand {
    pub name: String,
    pub arguments: Option<HashMap<String, String>>,
}

impl RemoteCommand {
    pub fn argument(&self, key: &str) -> Option<String> {
        self.arguments
            .as_ref()?
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(key))
            .map(|(_, value)| value.clone())
    }
}

impl ServerMessage {
    pub fn decode(text: &str) -> Option<Self> {
        let envelope: Value = serde_json::from_str(text).ok()?;
        let kind = envelope.get("MessageType")?.as_str()?.to_string();
        let data = envelope.get("Data").cloned().unwrap_or(Value::Null);
        fn payload<T: DeserializeOwned>(data: &Value) -> Option<T> {
            serde_json::from_value(data.clone()).ok()
        }
        Some(match kind.as_str() {
            "ForceKeepAlive" => Self::ForceKeepAlive {
                seconds: payload(&data)?,
            },
            "UserDataChanged" => Self::UserDataChanged(
                data.get("UserDataList")
                    .and_then(payload::<Vec<UserDataChange>>)
                    .unwrap_or_default(),
            ),
            "LibraryChanged" => Self::LibraryChanged,
            "Play" => Self::Play(payload(&data)?),
            "Playstate" => Self::Playstate(payload(&data)?),
            "GeneralCommand" => Self::Command(payload(&data)?),
            _ => Self::Other(kind),
        })
    }
}

type MessageHook = Arc<dyn Fn(ServerMessage) + Send + Sync>;

struct State {
    client: Option<JellyfinClient>,
    generation: u64,
    is_connected: bool,
    delay: f64,
    outgoing: Option<mpsc::UnboundedSender<String>>,
    socket: Option<JoinHandle<()>>,
    keep_alive: Option<JoinHandle<()>>,
    reopen: Option<JoinHandle<()>>,
}

pub struct Realtime {
    runtime: Handle,
    diagnostics: Arc<Diagnostics>,
    state: Mutex<State>,
    on_message: Mutex<Option<MessageHook>>,
    this: Weak<Realtime>,
}

const FIRST_DELAY: f64 = 5.0;

impl Realtime {
    pub fn new(runtime: Handle, diagnostics: Arc<Diagnostics>) -> Arc<Self> {
        Arc::new_cyclic(|this| Self {
            runtime,
            diagnostics,
            state: Mutex::new(State {
                client: None,
                generation: 0,
                is_connected: false,
                delay: FIRST_DELAY,
                outgoing: None,
                socket: None,
                keep_alive: None,
                reopen: None,
            }),
            on_message: Mutex::default(),
            this: this.clone(),
        })
    }

    pub fn on_message(&self, hook: impl Fn(ServerMessage) + Send + Sync + 'static) {
        *self.on_message.lock().unwrap() = Some(Arc::new(hook));
    }

    pub fn is_connected(&self) -> bool {
        self.state.lock().unwrap().is_connected
    }

    pub fn connect(&self, client: JellyfinClient) {
        let mut state = self.state.lock().unwrap();
        Self::close(&mut state);
        state.client = Some(client);
        state.delay = FIRST_DELAY;
        self.open(&mut state);
    }

    pub fn disconnect(&self) {
        let mut state = self.state.lock().unwrap();
        state.client = None;
        Self::close(&mut state);
    }

    fn open(&self, state: &mut State) {
        let Some(client) = state.client.clone() else {
            return;
        };
        let Some(url) = client.socket_url() else {
            return;
        };
        state.generation += 1;
        let generation = state.generation;
        let (sender, receiver) = mpsc::unbounded_channel();
        state.outgoing = Some(sender);
        let this = self.this.clone();
        let authorization = client.authorization();
        state.socket = Some(
            self.runtime
                .spawn(async move { run(this, generation, url, authorization, receiver).await }),
        );
    }

    fn close(state: &mut State) {
        state.generation += 1;
        state.is_connected = false;
        state.outgoing = None;
        for task in [state.keep_alive.take(), state.reopen.take(), state.socket.take()]
            .into_iter()
            .flatten()
        {
            task.abort();
        }
    }

    fn received(&self, generation: u64, text: &str) {
        let opened = {
            let mut state = self.state.lock().unwrap();
            if generation != state.generation {
                return;
            }
            let opened = !state.is_connected;
            if opened {
                state.is_connected = true;
                state.delay = FIRST_DELAY;
            }
            opened
        };
        if opened {
            self.diagnostics.record("realtime", "socket open");
        }
        let Some(message) = ServerMessage::decode(text) else {
            return;
        };
        if let ServerMessage::ForceKeepAlive { seconds } = message {
            self.start_keep_alive(generation, (seconds as f64 / 2.0).max(5.0));
        }
        let hook = self.on_message.lock().unwrap().clone();
        if let Some(hook) = hook {
            hook(message);
        }
    }

    fn dropped(&self, generation: u64, reason: &str) {
        let wait = {
            let mut state = self.state.lock().unwrap();
            if generation != state.generation {
                return;
            }
            state.outgoing = None;
            state.socket = None;
            state.is_connected = false;
            if let Some(task) = state.keep_alive.take() {
                task.abort();
            }
            let wait = state.delay;
            state.delay = (state.delay * 2.0).min(120.0);
            let this = self.this.clone();
            state.reopen = Some(self.runtime.spawn(async move {
                tokio::time::sleep(Duration::from_secs_f64(wait)).await;
                if let Some(realtime) = this.upgrade() {
                    let mut state = realtime.state.lock().unwrap();
                    if state.generation == generation && state.client.is_some() {
                        realtime.open(&mut state);
                    }
                }
            }));
            wait
        };
        self.diagnostics.record(
            "realtime",
            &format!("socket closed ({reason}); again in {} s", wait as i64),
        );
    }

    fn start_keep_alive(&self, generation: u64, every: f64) {
        let mut state = self.state.lock().unwrap();
        if generation != state.generation {
            return;
        }
        let Some(outgoing) = state.outgoing.clone() else {
            return;
        };
        if let Some(task) = state.keep_alive.take() {
            task.abort();
        }
        state.keep_alive = Some(self.runtime.spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs_f64(every)).await;
                if outgoing.send(r#"{"MessageType":"KeepAlive"}"#.to_string()).is_err() {
                    return;
                }
            }
        }));
    }
}

async fn run(
    this: Weak<Realtime>,
    generation: u64,
    url: String,
    authorization: String,
    mut outgoing: mpsc::UnboundedReceiver<String>,
) {
    let reason = match connect(&url, &authorization).await {
        Err(reason) => reason,
        Ok(socket) => {
            let (mut writer, mut reader) = socket.split();
            loop {
                tokio::select! {
                    text = outgoing.recv() => match text {
                        Some(text) => {
                            if let Err(error) = writer.send(Message::text(text)).await {
                                break error.to_string();
                            }
                        }
                        None => {
                            let _ = writer.send(Message::Close(None)).await;
                            return;
                        }
                    },
                    message = reader.next() => match message {
                        Some(Ok(Message::Text(text))) => deliver(&this, generation, text.as_str()),
                        Some(Ok(Message::Binary(data))) => deliver(&this, generation, &String::from_utf8_lossy(&data)),
                        Some(Ok(Message::Close(_))) | None => break "the server closed it".to_string(),
                        Some(Ok(_)) => {}
                        Some(Err(error)) => break error.to_string(),
                    },
                }
            }
        }
    };
    if let Some(realtime) = this.upgrade() {
        realtime.dropped(generation, &reason);
    }
}

fn deliver(this: &Weak<Realtime>, generation: u64, text: &str) {
    if let Some(realtime) = this.upgrade() {
        realtime.received(generation, text);
    }
}

type Socket = tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

async fn connect(url: &str, authorization: &str) -> Result<Socket, String> {
    let mut request = url.into_client_request().map_err(|error| error.to_string())?;
    let header = HeaderValue::from_str(authorization).map_err(|error| error.to_string())?;
    request.headers_mut().insert("Authorization", header);
    tokio_tungstenite::connect_async(request)
        .await
        .map(|(socket, _)| socket)
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests;
