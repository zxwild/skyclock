use std::sync::Mutex;

#[cfg(not(target_arch = "wasm32"))]
use std::fs;
#[cfg(not(target_arch = "wasm32"))]
use std::path::{Path, PathBuf};

#[cfg(not(target_arch = "wasm32"))]
use directories::ProjectDirs;
#[cfg(not(target_arch = "wasm32"))]
use uuid::Uuid;

use crate::error::{CoreError, CoreResult};
use crate::profile::SaveData;

/// Abstract persistence backend for child profiles and game progress.
pub trait ProfileStorage {
    /// Loads persisted [`SaveData`], returning `Ok(None)` if no save data exists yet.
    fn load(&self) -> CoreResult<Option<SaveData>>;

    /// Persists [`SaveData`] durably.
    fn save(&self, data: &SaveData) -> CoreResult<()>;
}

/// Heap-allocated, thread-safe dynamically dispatched [`ProfileStorage`].
pub type BoxedProfileStorage = Box<dyn ProfileStorage + Send + Sync>;

impl<T: ProfileStorage + ?Sized> ProfileStorage for Box<T> {
    fn load(&self) -> CoreResult<Option<SaveData>> {
        (**self).load()
    }

    fn save(&self, data: &SaveData) -> CoreResult<()> {
        (**self).save(data)
    }
}

/// In-memory [`ProfileStorage`] useful for tests and restricted browser environments.
#[derive(Debug, Default)]
pub struct InMemoryStorage {
    data: Mutex<Option<SaveData>>,
}

impl InMemoryStorage {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ProfileStorage for InMemoryStorage {
    fn load(&self) -> CoreResult<Option<SaveData>> {
        let guard = self
            .data
            .lock()
            .map_err(|_| CoreError::Storage("in-memory storage mutex poisoned".into()))?;
        Ok(guard.clone())
    }

    fn save(&self, data: &SaveData) -> CoreResult<()> {
        let mut guard = self
            .data
            .lock()
            .map_err(|_| CoreError::Storage("in-memory storage mutex poisoned".into()))?;
        *guard = Some(data.clone());
        Ok(())
    }
}

/// Standard OS directory layout for persistent profiles, saves, and user configuration overrides.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoragePaths {
    data_dir: PathBuf,
    config_dir: PathBuf,
}

#[cfg(not(target_arch = "wasm32"))]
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

/// Atomic JSON file-backed implementation of [`ProfileStorage`].
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone)]
pub struct JsonFileStorage {
    paths: StoragePaths,
}

#[cfg(not(target_arch = "wasm32"))]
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

#[cfg(not(target_arch = "wasm32"))]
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

/// Browser `window.localStorage`-backed implementation of [`ProfileStorage`].
#[cfg(target_arch = "wasm32")]
#[derive(Debug, Clone)]
pub struct LocalStorageProfileStorage {
    storage_key: String,
    language_key: String,
}

#[cfg(target_arch = "wasm32")]
impl Default for LocalStorageProfileStorage {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(target_arch = "wasm32")]
impl LocalStorageProfileStorage {
    pub const DEFAULT_STORAGE_KEY: &'static str = "skyclock.profiles.v1";
    pub const DEFAULT_LANGUAGE_KEY: &'static str = "skyclock.language";

    pub fn new() -> Self {
        Self {
            storage_key: Self::DEFAULT_STORAGE_KEY.to_string(),
            language_key: Self::DEFAULT_LANGUAGE_KEY.to_string(),
        }
    }

    fn browser_storage() -> CoreResult<web_sys::Storage> {
        let window = web_sys::window()
            .ok_or_else(|| CoreError::Storage("browser window unavailable".into()))?;
        window
            .local_storage()
            .map_err(|err| CoreError::Storage(format!("localStorage access denied: {err:?}")))?
            .ok_or_else(|| CoreError::Storage("localStorage unavailable".into()))
    }
}

#[cfg(target_arch = "wasm32")]
impl ProfileStorage for LocalStorageProfileStorage {
    fn load(&self) -> CoreResult<Option<SaveData>> {
        let storage = Self::browser_storage()?;
        let raw = storage
            .get_item(&self.storage_key)
            .map_err(|err| CoreError::Storage(format!("localStorage get_item failed: {err:?}")))?;
        let Some(raw) = raw else {
            return Ok(None);
        };
        let data: SaveData = serde_json::from_str(&raw)?;
        Ok(Some(data))
    }

    fn save(&self, data: &SaveData) -> CoreResult<()> {
        let storage = Self::browser_storage()?;
        let serialized = serde_json::to_string(data)?;
        storage
            .set_item(&self.storage_key, &serialized)
            .map_err(|err| CoreError::Storage(format!("localStorage set_item failed: {err:?}")))?;

        let effective_lang = data
            .active_profile_id
            .and_then(|id| data.profiles.iter().find(|p| p.id == id))
            .and_then(|p| p.preferred_language.as_deref())
            .unwrap_or(&data.global_language);
        let _ = storage.set_item(&self.language_key, effective_lang);
        Ok(())
    }
}
