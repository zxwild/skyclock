//! Pure, rendering-agnostic game core for the children's analog clock learning game.
//!
//! `clock-core` has zero dependencies on Bevy, GPU rendering, windowing, or audio playback.
//! All game time math, clock hand kinematics, 12h/24h answer validation, centralized TOML
//! configurations, adaptive difficulty progression, persistent child profiles, Fluent
//! localization, and scene extensibility traits live here.

pub mod answer;
pub mod clock_math;
pub mod config;
pub mod difficulty;
pub mod error;
pub mod i18n;
pub mod layout;
pub mod profile;
pub mod scene;
pub mod storage;
pub mod time;

pub use answer::{AnswerEvaluation, PlayerAnswer, TimeFormat, evaluate_answer};
pub use clock_math::{HandAngles, HourSector, SpinSample, SpinTrajectory, tick_angle_cw_rad};
pub use config::{
    ANSWER_PANEL_WIDTH_STEP_PERCENT, AdaptiveConfig, AdaptiveThresholds, AudioConfig,
    DEFAULT_ANSWER_CLOCK_SCALE_PERCENT, DEFAULT_ANSWER_PANEL_WIDTH_PERCENT, DEFAULT_LANGUAGE,
    DEFAULT_SPIN_SECONDS, DayPeriodConfig, DiurnalConfig, GameConfig, GameLoopConfig, LayoutConfig,
    MAX_ANSWER_CLOCK_SCALE_PERCENT, MAX_ANSWER_PANEL_WIDTH_PERCENT, MAX_SPIN_SECONDS,
    MIN_ANSWER_CLOCK_SCALE_PERCENT, MIN_ANSWER_PANEL_WIDTH_PERCENT, MIN_SPIN_SECONDS,
    clamp_spin_seconds, snap_answer_panel_width_percent,
};
pub use difficulty::{
    DifficultyProgress, DifficultyStage, DifficultyTransition, HourLabels, MinuteLabels, TickMarks,
    VisualHints, default_difficulty_stages,
};
pub use error::{CoreError, CoreResult};
pub use i18n::{AvailableLocale, LocalizationManager};
pub use layout::{FrameLayout, ViewportRect};
pub use profile::{
    DEFAULT_AVATARS, Profile, ProfileManager, ProfileStats, ProfileUpdate, RenderResolution,
    SAVE_SCHEMA_VERSION, SaveData, SavedWindowSize, StageStats,
};
pub use scene::{AudioCue, GameLoopPhase, SceneDescriptor, SceneId, SceneMetadata, SceneRegistry};
#[cfg(target_arch = "wasm32")]
pub use storage::LocalStorageProfileStorage;
pub use storage::{BoxedProfileStorage, InMemoryStorage, ProfileStorage};
#[cfg(not(target_arch = "wasm32"))]
pub use storage::{JsonFileStorage, StoragePaths};
pub use time::{
    CelestialBodyState, ContinuousGameTime, DayPeriod, DiurnalState, GameTime, PhaseWeights,
    SECONDS_PER_DAY, SECONDS_PER_HALF_DAY, SECONDS_PER_HOUR, SECONDS_PER_MINUTE, Time12Hour,
    TimeOfDayPhase,
};
