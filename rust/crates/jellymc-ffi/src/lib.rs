uniffi::setup_scaffolding!();

mod app;
mod bridges;
mod helpers;
mod models;
mod session;
#[cfg(test)]
mod tests;

use std::sync::OnceLock;

use jellymc_core::client::{ErrorKind, JellyfinError};
use serde::Serialize;
use serde::de::DeserializeOwned;

pub use app::*;
pub use bridges::*;
pub use helpers::*;
pub use models::*;
pub use session::*;

#[derive(Debug, Clone, PartialEq, uniffi::Error)]
pub enum CoreError {
    Server { status: u16, message: String },
    Failed { message: String },
}

impl std::fmt::Display for CoreError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Server { message, .. } | Self::Failed { message } => formatter.write_str(message),
        }
    }
}

impl std::error::Error for CoreError {}

impl From<JellyfinError> for CoreError {
    fn from(error: JellyfinError) -> Self {
        match error.kind {
            ErrorKind::Http(status) => Self::Server {
                status,
                message: error.message,
            },
            _ => Self::Failed { message: error.message },
        }
    }
}

pub(crate) fn runtime() -> &'static tokio::runtime::Runtime {
    static RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("jellymc-core")
            .enable_all()
            .build()
            .expect("the async runtime starts")
    })
}

pub(crate) fn to_json<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "null".into())
}

pub(crate) fn from_json<T: DeserializeOwned>(text: &str) -> Result<T, CoreError> {
    serde_json::from_str(text).map_err(|error| CoreError::Failed {
        message: format!("Unexpected data from the app: {error}"),
    })
}

#[uniffi::export]
pub fn core_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
