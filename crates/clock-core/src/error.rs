use std::path::PathBuf;
use thiserror::Error;
use uuid::Uuid;

/// Unified error type for `clock-core` operations.
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("invalid time value: {hour:02}:{minute:02}:{second:02}")]
    InvalidTime { hour: u8, minute: u8, second: u8 },

    #[error("invalid 12-hour value: {hour} (expected 1..=12)")]
    InvalidHour12 { hour: u8 },

    #[error("invalid configuration: {0}")]
    InvalidConfig(String),

    #[error("failed to read file '{path}': {source}")]
    IoRead {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("failed to write file '{path}': {source}")]
    IoWrite {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("failed to parse TOML configuration: {0}")]
    TomlParse(#[from] toml::de::Error),

    #[error("failed to serialize TOML configuration: {0}")]
    TomlSerialize(#[from] toml::ser::Error),

    #[error("failed to parse JSON save data: {0}")]
    JsonParse(#[from] serde_json::Error),

    #[error("invalid profile name: {0}")]
    InvalidProfileName(String),

    #[error("profile not found: {0}")]
    ProfileNotFound(Uuid),

    #[error("no active profile selected")]
    NoActiveProfile,

    #[error("failed to resolve standard OS data directory")]
    DataDirUnavailable,

    #[error("storage backend error: {0}")]
    Storage(String),

    #[error("invalid language identifier '{0}'")]
    InvalidLanguageId(String),

    #[error("failed to parse localization resource '{locale}': {details}")]
    LocalizationParse { locale: String, details: String },

    #[error("locale not found: {0}")]
    LocaleNotFound(String),

    #[error("duplicate scene registration: {0}")]
    DuplicateScene(String),
}

pub type CoreResult<T> = Result<T, CoreError>;
