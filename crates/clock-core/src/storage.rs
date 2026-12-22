use std::fs;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;
use uuid::Uuid;

use crate::error::{CoreError, CoreResult};
use crate::profile::SaveData;

/// Standard OS directory layout for persistent profiles, saves, and user configuration overrides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoragePaths {
    data_dir: PathBuf,
    config_dir: PathBuf,
}

impl StoragePaths {
    /// Resolves standard platform-specific directories:
    /// - Linux: `~/.local/share/clockgame` & `~/.config/clockgame`
    /// - macOS: `~/Library/Application Support/org.clockgame.ClockGame`
    /// - Windows: `%APPDATA%\clockgame\ClockGame\data` & `\config`
    pub fn from_system_defaults() -> CoreResult<Self> {
        let proj = ProjectDirs::from("org", "clockgame", "ClockGame")
            .ok_or(CoreError::DataDirUnavailable)?;
        Ok(Self {
            data_dir: proj.data_local_dir().to_path_buf(),
            config_dir: proj.config_dir().to_path_buf(),
        })
    }

    /// Creates a custom directory layout rooted at `root` (useful for tests and portable mode).
    pub fn from_root(root: impl AsRef<Path>) -> Self {
        let root = root.as_ref();
        Self {
            data_dir: root.join("data"),
            config_dir: root.join("config"),
        }
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn config_dir(&self) -> &Path {
        &self.config_dir
    }

    pub fn profiles_file(&self) -> PathBuf {
        self.data_dir.join("profiles.json")
    }

    pub fn config_override_file(&self) -> PathBuf {
        self.config_dir.join("game_config.toml")
    }

    pub fn ensure_dirs(&self) -> CoreResult<()> {
        fs::create_dir_all(&self.data_dir).map_err(|source| CoreError::IoWrite {
            path: self.data_dir.clone(),
            source,
        })?;
        fs::create_dir_all(&self.config_dir).map_err(|source| CoreError::IoWrite {
            path: self.config_dir.clone(),
            source,
        })?;
        Ok(())
    }
}

/// Abstract persistence backend for child profiles and game progress.
pub trait ProfileStorage {
    /// Loads persisted [`SaveData`], returning `Ok(None)` if no save file exists yet.
    fn load(&self) -> CoreResult<Option<SaveData>>;

    /// Persists [`SaveData`] durably.
    fn save(&self, data: &SaveData) -> CoreResult<()>;
}

/// Atomic JSON file-backed implementation of [`ProfileStorage`].
#[derive(Debug, Clone)]
pub struct JsonFileStorage {
    paths: StoragePaths,
}

impl JsonFileStorage {
    pub fn new(paths: StoragePaths) -> Self {
        Self { paths }
    }

    pub fn system_default() -> CoreResult<Self> {
        Ok(Self::new(StoragePaths::from_system_defaults()?))
    }

    pub fn paths(&self) -> &StoragePaths {
        &self.paths
    }
}

impl ProfileStorage for JsonFileStorage {
    fn load(&self) -> CoreResult<Option<SaveData>> {
        let path = self.paths.profiles_file();
        if !path.exists() {
            return Ok(None);
        }
        let raw = fs::read_to_string(&path).map_err(|source| CoreError::IoRead {
            path: path.clone(),
            source,
        })?;
        let data: SaveData = serde_json::from_str(&raw)?;
        Ok(Some(data))
    }

    fn save(&self, data: &SaveData) -> CoreResult<()> {
        self.paths.ensure_dirs()?;
        let target = self.paths.profiles_file();
        let tmp_name = format!("profiles.{}.tmp", Uuid::new_v4());
        let tmp_path = self.paths.data_dir().join(tmp_name);

        let serialized = serde_json::to_string_pretty(data)?;
        fs::write(&tmp_path, serialized).map_err(|source| CoreError::IoWrite {
            path: tmp_path.clone(),
            source,
        })?;

        // Atomic replace on POSIX; on Windows remove target first if rename encounters existing file.
        if let Err(rename_err) = fs::rename(&tmp_path, &target) {
            if target.exists() {
                let _ = fs::remove_file(&target);
                fs::rename(&tmp_path, &target).map_err(|source| CoreError::IoWrite {
                    path: target.clone(),
                    source,
                })?;
            } else {
                let _ = fs::remove_file(&tmp_path);
                return Err(CoreError::IoWrite {
                    path: target,
                    source: rename_err,
                });
            }
        }
        Ok(())
    }
}
