use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::paths::write_atomic;

pub struct ResponseCache {
    directory: PathBuf,
}

impl ResponseCache {
    pub fn new(cache_root: &Path) -> Self {
        Self {
            directory: cache_root.join("responses"),
        }
    }

    pub fn load<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        let data = fs::read(self.file(key)).ok()?;
        serde_json::from_slice(&data).ok()
    }

    pub fn store<T: Serialize>(&self, value: &T, key: &str) -> io::Result<()> {
        let data = serde_json::to_vec(value).map_err(io::Error::other)?;
        fs::create_dir_all(&self.directory)?;
        write_atomic(&self.file(key), &data)
    }

    pub fn clear(&self) -> io::Result<()> {
        match fs::remove_dir_all(&self.directory) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            result => result,
        }
    }

    fn file(&self, key: &str) -> PathBuf {
        let safe: String = key
            .chars()
            .map(|character| {
                if character.is_alphanumeric() || character == '-' {
                    character
                } else {
                    '_'
                }
            })
            .collect();
        self.directory.join(format!("{safe}.json"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::PublicSystemInfo;

    #[test]
    fn stores_loads_and_clears_responses() {
        let temp = tempfile::tempdir().unwrap();
        let cache = ResponseCache::new(temp.path());
        let info = PublicSystemInfo {
            version: Some("12.2".into()),
            ..Default::default()
        };
        cache.store(&info, "server/info").unwrap();
        assert!(temp.path().join("responses/server_info.json").exists());
        let loaded: PublicSystemInfo = cache.load("server/info").unwrap();
        assert_eq!(loaded, info);
        cache.clear().unwrap();
        assert!(cache.load::<PublicSystemInfo>("server/info").is_none());
    }
}
