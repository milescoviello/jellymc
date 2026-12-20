use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct Paths {
    pub root: PathBuf,
    pub cache: PathBuf,
}

impl Paths {
    pub fn new(root: PathBuf, cache: PathBuf) -> Self {
        Self { root, cache }
    }

    pub fn from_env() -> io::Result<Self> {
        let home = home_directory_from(std::env::var_os("HOME"))?;
        let data = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".local/share"));
        let cache = std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".cache"));
        let paths = Self::new(data.join("jellymc"), cache.join("jellymc"));
        paths.bootstrap()?;
        Ok(paths)
    }

    pub fn bootstrap(&self) -> io::Result<()> {
        fs::create_dir_all(&self.root)?;
        fs::create_dir_all(&self.cache)
    }

    pub fn cache_file(&self, name: &str) -> PathBuf {
        self.cache.join(name)
    }

    pub fn responses(&self) -> PathBuf {
        self.cache.join("responses")
    }

    pub fn preferences_file(&self) -> PathBuf {
        self.root.join("preferences.json")
    }
}

fn home_directory_from(home: Option<std::ffi::OsString>) -> io::Result<PathBuf> {
    home.map(PathBuf::from)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "HOME is not set"))
}

pub(crate) fn write_atomic(path: &Path, data: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temporary = path.with_extension(format!("tmp-{}", Uuid::new_v4()));
    fs::write(&temporary, data)?;
    if let Err(error) = fs::rename(&temporary, path) {
        let _ = fs::remove_file(&temporary);
        return Err(error);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roots_and_atomic_writes_are_preserved() {
        let temp = tempfile::tempdir().unwrap();
        let paths = Paths::new(temp.path().join("data"), temp.path().join("cache"));
        paths.bootstrap().unwrap();
        assert!(paths.root.is_dir());
        assert!(paths.cache.is_dir());
        assert_eq!(paths.preferences_file(), paths.root.join("preferences.json"));
        write_atomic(&paths.root.join("device-id"), b"device-1").unwrap();
        assert_eq!(fs::read(paths.root.join("device-id")).unwrap(), b"device-1");
    }

    #[test]
    fn missing_home_is_an_error() {
        assert!(home_directory_from(None).is_err());
        assert_eq!(
            home_directory_from(Some(std::ffi::OsString::from("/tmp/home"))).unwrap(),
            PathBuf::from("/tmp/home")
        );
    }
}
