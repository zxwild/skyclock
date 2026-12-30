use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::config::{
    AdaptiveConfig, DEFAULT_ANSWER_CLOCK_SCALE_PERCENT, DEFAULT_ANSWER_PANEL_WIDTH_PERCENT,
    MAX_ANSWER_CLOCK_SCALE_PERCENT, MIN_ANSWER_CLOCK_SCALE_PERCENT, clamp_spin_seconds,
    default_answer_clock_scale_percent, default_answer_panel_width_percent, default_language,
    snap_answer_panel_width_percent,
};
use crate::difficulty::{DifficultyProgress, DifficultyTransition};
use crate::error::{CoreError, CoreResult};
use crate::storage::ProfileStorage;

pub const SAVE_SCHEMA_VERSION: u32 = 1;
pub const MAX_PROFILE_NAME_CHARS: usize = 40;

/// Built-in avatar identifiers for child profiles.
pub const DEFAULT_AVATARS: &[&str] = &["fox", "owl", "lion", "rabbit", "cat", "panda"];

/// Per-difficulty-stage statistics for a child profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct StageStats {
    pub correct: u64,
    pub wrong: u64,
}

impl StageStats {
    pub fn total(self) -> u64 {
        self.correct + self.wrong
    }

    pub fn accuracy(self) -> f32 {
        let t = self.total();
        if t == 0 {
            0.0
        } else {
            self.correct as f32 / t as f32
        }
    }
}

/// Cumulative progress and accuracy statistics for a child profile.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ProfileStats {
    pub total_correct: u64,
    pub total_wrong: u64,
    pub current_streak: u32,
    pub best_streak: u32,
    pub highest_stage_reached: usize,
    pub per_stage: BTreeMap<usize, StageStats>,
}

impl ProfileStats {
    pub fn total_attempts(&self) -> u64 {
        self.total_correct + self.total_wrong
    }

    pub fn accuracy(&self) -> f32 {
        let total = self.total_attempts();
        if total == 0 {
            0.0
        } else {
            self.total_correct as f32 / total as f32
        }
    }

    pub fn record(&mut self, stage_index: usize, is_correct: bool) {
        let entry = self.per_stage.entry(stage_index).or_default();
        if is_correct {
            self.total_correct = self.total_correct.saturating_add(1);
            entry.correct = entry.correct.saturating_add(1);
            self.current_streak = self.current_streak.saturating_add(1);
            if self.current_streak > self.best_streak {
                self.best_streak = self.current_streak;
            }
        } else {
            self.total_wrong = self.total_wrong.saturating_add(1);
            entry.wrong = entry.wrong.saturating_add(1);
            self.current_streak = 0;
        }
    }
}

/// Individual child profile storing name, avatar, personal adaptive difficulty, and stats.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub id: Uuid,
    pub name: String,
    pub avatar_id: String,
    pub preferred_language: Option<String>,
    pub preferred_scene: Option<String>,
    pub difficulty: DifficultyProgress,
    /// Pause both adaptive and manual stage changes without interrupting statistics.
    #[serde(default)]
    pub stage_locked: bool,
    pub stats: ProfileStats,
    pub created_at: DateTime<Utc>,
    pub last_played_at: DateTime<Utc>,
}

impl Profile {
    pub fn new(name: &str, avatar_id: &str) -> CoreResult<Self> {
        let clean_name = validate_profile_name(name)?;
        let avatar = if avatar_id.trim().is_empty() {
            DEFAULT_AVATARS[0].to_string()
        } else {
            avatar_id.trim().to_string()
        };
        let now = Utc::now();
        Ok(Self {
            id: Uuid::new_v4(),
            name: clean_name,
            avatar_id: avatar,
            preferred_language: None,
            preferred_scene: None,
            difficulty: DifficultyProgress::default(),
            stage_locked: false,
            stats: ProfileStats::default(),
            created_at: now,
            last_played_at: now,
        })
    }
}

/// Saved logical desktop window dimensions persisted across launches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedWindowSize {
    pub width: u32,
    pub height: u32,
}

/// Linear render scale relative to the device's capped web resolution.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RenderResolution {
    High,
    Medium,
    Low,
    Minimum,
    #[default]
    #[serde(other)]
    Maximum,
}

impl RenderResolution {
    pub const fn percent(self) -> u8 {
        match self {
            Self::Maximum => 100,
            Self::High => 90,
            Self::Medium => 80,
            Self::Low => 70,
            Self::Minimum => 60,
        }
    }
}

/// Versioned root persistence payload written to disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveData {
    pub schema_version: u32,
    pub active_profile_id: Option<Uuid>,
    #[serde(default = "default_language")]
    pub global_language: String,
    /// None follows the installation default until explicitly set in Settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hints_enabled: Option<bool>,
    /// None follows the installation default (`true`) until explicitly toggled in Settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roller_steppers_enabled: Option<bool>,
    /// None follows the installation default (`false`) until explicitly toggled in Graphics settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fps_counter_enabled: Option<bool>,
    /// Saved answer-mode clock scale percentage (`50..=120`, default `100`).
    #[serde(default = "default_answer_clock_scale_percent")]
    pub answer_clock_scale_percent: u16,
    /// Follow the installation default until a duration is chosen in Settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spin_duration_seconds: Option<u16>,
    /// Global answer panel width shared by all profiles.
    #[serde(default = "default_answer_panel_width_percent")]
    pub answer_panel_width_percent: u16,
    /// Device preference shared by all children on this browser.
    #[serde(default)]
    pub render_resolution: RenderResolution,
    /// Last saved logical window dimensions (width x height), restored automatically on next launch.
    #[serde(default)]
    pub window_size: Option<SavedWindowSize>,
    pub profiles: Vec<Profile>,
}

impl SaveData {
    pub fn new(default_language: impl Into<String>) -> Self {
        Self {
            schema_version: SAVE_SCHEMA_VERSION,
            active_profile_id: None,
            global_language: default_language.into(),
            spin_duration_seconds: None,
            hints_enabled: None,
            roller_steppers_enabled: None,
            fps_counter_enabled: None,
            answer_clock_scale_percent: DEFAULT_ANSWER_CLOCK_SCALE_PERCENT,
            answer_panel_width_percent: DEFAULT_ANSWER_PANEL_WIDTH_PERCENT,
            render_resolution: RenderResolution::default(),
            window_size: None,
            profiles: Vec::new(),
        }
    }
}

/// Editable fields when updating an existing profile.
#[derive(Debug, Clone, Default)]
pub struct ProfileUpdate {
    pub name: Option<String>,
    pub avatar_id: Option<String>,
    pub preferred_language: Option<Option<String>>,
    pub preferred_scene: Option<Option<String>>,
}

/// High-level profile manager with automatic persistence and last-active profile restoration.
#[derive(Debug)]
pub struct ProfileManager<S: ProfileStorage> {
    storage: S,
    data: SaveData,
}

impl<S: ProfileStorage + Send + Sync + 'static> ProfileManager<S> {
    /// Converts this manager into one backed by a dynamically dispatched [`ProfileStorage`].
    pub fn into_boxed(self) -> ProfileManager<crate::storage::BoxedProfileStorage> {
        ProfileManager {
            storage: Box::new(self.storage),
            data: self.data,
        }
    }
}

impl<S: ProfileStorage> ProfileManager<S> {
    /// Loads existing profiles from `storage` and restores the last active profile,
    /// or initializes fresh empty save data if none exists.
    pub fn load_or_init(storage: S, default_language: &str) -> CoreResult<Self> {
        let mut data = match storage.load()? {
            Some(loaded) => loaded,
            None => SaveData::new(default_language),
        };

        // Ensure `active_profile_id` always points to an existing profile when at least one exists.
        let active_valid = data
            .active_profile_id
            .is_some_and(|id| data.profiles.iter().any(|p| p.id == id));

        if !active_valid {
            data.active_profile_id = data
                .profiles
                .iter()
                .max_by_key(|p| p.last_played_at)
                .map(|p| p.id);
        }

        Ok(Self { storage, data })
    }

    pub fn storage(&self) -> &S {
        &self.storage
    }

    pub fn profiles(&self) -> &[Profile] {
        &self.data.profiles
    }

    pub fn active_profile_id(&self) -> Option<Uuid> {
        self.data.active_profile_id
    }

    pub fn active_profile(&self) -> Option<&Profile> {
        let id = self.data.active_profile_id?;
        self.data.profiles.iter().find(|p| p.id == id)
    }

    pub fn global_language(&self) -> &str {
        &self.data.global_language
    }

    /// Effective language code: active profile preference if set, otherwise global language.
    pub fn effective_language(&self) -> &str {
        self.active_profile()
            .and_then(|p| p.preferred_language.as_deref())
            .unwrap_or(&self.data.global_language)
    }

    /// Creates a new child profile, selects it as active, and auto-saves.
    pub fn create_profile(&mut self, name: &str, avatar_id: &str) -> CoreResult<&Profile> {
        let profile = Profile::new(name, avatar_id)?;
        let id = profile.id;
        self.data.profiles.push(profile);
        self.data.active_profile_id = Some(id);
        self.save()?;
        self.find_profile(id)
    }

    /// Selects an existing profile as active, updates `last_played_at`, and auto-saves.
    pub fn select_profile(&mut self, id: Uuid) -> CoreResult<&Profile> {
        let pos = self
            .data
            .profiles
            .iter()
            .position(|p| p.id == id)
            .ok_or(CoreError::ProfileNotFound(id))?;
        self.data.profiles[pos].last_played_at = Utc::now();
        self.data.active_profile_id = Some(id);
        self.save()?;
        Ok(&self.data.profiles[pos])
    }

    /// Edits an existing profile's metadata and auto-saves.
    pub fn edit_profile(&mut self, id: Uuid, update: ProfileUpdate) -> CoreResult<&Profile> {
        let pos = self
            .data
            .profiles
            .iter()
            .position(|p| p.id == id)
            .ok_or(CoreError::ProfileNotFound(id))?;

        if let Some(new_name) = update.name {
            self.data.profiles[pos].name = validate_profile_name(&new_name)?;
        }
        if let Some(new_avatar) = update.avatar_id {
            let trimmed = new_avatar.trim();
            if !trimmed.is_empty() {
                self.data.profiles[pos].avatar_id = trimmed.to_string();
            }
        }
        if let Some(lang_opt) = update.preferred_language {
            self.data.profiles[pos].preferred_language = lang_opt;
        }
        if let Some(scene_opt) = update.preferred_scene {
            self.data.profiles[pos].preferred_scene = scene_opt;
        }

        self.save()?;
        Ok(&self.data.profiles[pos])
    }

    /// Deletes a profile, selects the next most recently played profile if needed, and auto-saves.
    pub fn delete_profile(&mut self, id: Uuid) -> CoreResult<()> {
        let pos = self
            .data
            .profiles
            .iter()
            .position(|p| p.id == id)
            .ok_or(CoreError::ProfileNotFound(id))?;
        self.data.profiles.remove(pos);

        if self.data.active_profile_id == Some(id) {
            self.data.active_profile_id = self
                .data
                .profiles
                .iter()
                .max_by_key(|p| p.last_played_at)
                .map(|p| p.id);
        }
        self.save()
    }

    pub fn set_stage_locked(&mut self, id: Uuid, locked: bool) -> CoreResult<()> {
        let profile = self
            .data
            .profiles
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or(CoreError::ProfileNotFound(id))?;
        if profile.stage_locked != locked {
            profile.stage_locked = locked;
            self.save()?;
        }
        Ok(())
    }

    /// Manually adjusts a profile's difficulty stage by `delta` (`-1` or `+1`), clamped to
    /// `0..total_stages`, resetting per-stage counters and auto-saving when the stage changes.
    /// Returns `(resulting_stage, changed)`.
    pub fn adjust_profile_stage(
        &mut self,
        id: Uuid,
        delta: i32,
        total_stages: usize,
    ) -> CoreResult<(usize, bool)> {
        let pos = self
            .data
            .profiles
            .iter()
            .position(|p| p.id == id)
            .ok_or(CoreError::ProfileNotFound(id))?;
        if self.data.profiles[pos].stage_locked {
            return Ok((self.data.profiles[pos].difficulty.current_stage, false));
        }
        let max_idx = total_stages.saturating_sub(1);
        let current = self.data.profiles[pos].difficulty.current_stage as i64;
        let target = (current + i64::from(delta)).clamp(0, max_idx as i64) as usize;
        let changed = self.data.profiles[pos]
            .difficulty
            .set_stage(target, max_idx);
        if changed {
            let stage = self.data.profiles[pos].difficulty.current_stage;
            if stage > self.data.profiles[pos].stats.highest_stage_reached {
                self.data.profiles[pos].stats.highest_stage_reached = stage;
            }
            self.save()?;
        }
        Ok((self.data.profiles[pos].difficulty.current_stage, changed))
    }

    /// Updates the global fallback language and auto-saves.
    pub fn set_global_language(&mut self, language: impl Into<String>) -> CoreResult<()> {
        self.data.global_language = language.into();
        self.save()
    }

    /// Returns the saved answer-mode clock scale percentage clamped to `50..=120`.
    pub fn answer_clock_scale_percent(&self) -> u16 {
        self.data.answer_clock_scale_percent.clamp(
            MIN_ANSWER_CLOCK_SCALE_PERCENT,
            MAX_ANSWER_CLOCK_SCALE_PERCENT,
        )
    }

    /// Updates the saved answer-mode clock scale percentage (`50..=120`) and auto-saves.
    pub fn set_answer_clock_scale_percent(&mut self, percent: u16) -> CoreResult<u16> {
        let clamped = percent.clamp(
            MIN_ANSWER_CLOCK_SCALE_PERCENT,
            MAX_ANSWER_CLOCK_SCALE_PERCENT,
        );
        self.data.answer_clock_scale_percent = clamped;
        self.save()?;
        Ok(clamped)
    }

    pub fn hints_enabled(&self) -> Option<bool> {
        self.data.hints_enabled
    }

    pub fn set_hints_enabled(&mut self, enabled: bool) -> CoreResult<()> {
        self.data.hints_enabled = Some(enabled);
        self.save()
    }

    pub fn roller_steppers_enabled(&self) -> Option<bool> {
        self.data.roller_steppers_enabled
    }

    pub fn set_roller_steppers_enabled(&mut self, enabled: bool) -> CoreResult<()> {
        self.data.roller_steppers_enabled = Some(enabled);
        self.save()
    }

    pub fn render_resolution(&self) -> RenderResolution {
        self.data.render_resolution
    }

    pub fn set_render_resolution(&mut self, value: RenderResolution) -> CoreResult<()> {
        self.data.render_resolution = value;
        self.save()
    }

    pub fn fps_counter_enabled(&self) -> Option<bool> {
        self.data.fps_counter_enabled
    }

    pub fn set_fps_counter_enabled(&mut self, enabled: bool) -> CoreResult<()> {
        self.data.fps_counter_enabled = Some(enabled);
        self.save()
    }

    pub fn spin_duration_seconds(&self) -> Option<u16> {
        self.data.spin_duration_seconds.map(clamp_spin_seconds)
    }

    pub fn set_spin_duration_seconds(&mut self, seconds: u16) -> CoreResult<()> {
        self.data.spin_duration_seconds = Some(clamp_spin_seconds(seconds));
        self.save()
    }

    pub fn answer_panel_width_percent(&self) -> u16 {
        snap_answer_panel_width_percent(self.data.answer_panel_width_percent)
    }

    pub fn set_answer_panel_width_percent(&mut self, percent: u16) -> CoreResult<u16> {
        let snapped = snap_answer_panel_width_percent(percent);
        self.data.answer_panel_width_percent = snapped;
        self.save()?;
        Ok(snapped)
    }

    /// Returns the last saved logical window size if valid (`>= 400x300`), or `None`.
    pub fn saved_window_size(&self) -> Option<SavedWindowSize> {
        self.data.window_size.map(|sz| SavedWindowSize {
            width: sz.width.clamp(400, 8192),
            height: sz.height.clamp(300, 8192),
        })
    }

    /// Updates the persisted logical window size and auto-saves if changed.
    pub fn set_saved_window_size(
        &mut self,
        width: u32,
        height: u32,
    ) -> CoreResult<SavedWindowSize> {
        let clamped = SavedWindowSize {
            width: width.clamp(400, 8192),
            height: height.clamp(300, 8192),
        };
        if self.data.window_size != Some(clamped) {
            self.data.window_size = Some(clamped);
            self.save()?;
        }
        Ok(clamped)
    }

    /// Records an answer attempt on the active profile, advances/regresses its adaptive difficulty,
    /// updates statistics, and auto-saves immediately.
    pub fn record_attempt(
        &mut self,
        is_correct: bool,
        adaptive_config: &AdaptiveConfig,
    ) -> CoreResult<DifficultyTransition> {
        let active_id = self
            .data
            .active_profile_id
            .ok_or(CoreError::NoActiveProfile)?;
        let pos = self
            .data
            .profiles
            .iter()
            .position(|p| p.id == active_id)
            .ok_or(CoreError::ProfileNotFound(active_id))?;

        let profile = &mut self.data.profiles[pos];
        profile.difficulty.clamp_to_config(adaptive_config);
        let stage_before = profile.difficulty.current_stage;

        profile.stats.record(stage_before, is_correct);
        let transition = if profile.stage_locked {
            DifficultyTransition::Unchanged {
                stage: stage_before,
            }
        } else {
            profile
                .difficulty
                .record_outcome(is_correct, adaptive_config)
        };

        if profile.difficulty.current_stage > profile.stats.highest_stage_reached {
            profile.stats.highest_stage_reached = profile.difficulty.current_stage;
        }
        profile.last_played_at = Utc::now();

        self.save()?;
        Ok(transition)
    }

    /// Explicitly persists current state to storage.
    pub fn save(&self) -> CoreResult<()> {
        self.storage.save(&self.data)
    }

    fn find_profile(&self, id: Uuid) -> CoreResult<&Profile> {
        self.data
            .profiles
            .iter()
            .find(|p| p.id == id)
            .ok_or(CoreError::ProfileNotFound(id))
    }
}

fn validate_profile_name(name: &str) -> CoreResult<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(CoreError::InvalidProfileName(
            "profile name cannot be empty".to_string(),
        ));
    }
    if trimmed.chars().count() > MAX_PROFILE_NAME_CHARS {
        return Err(CoreError::InvalidProfileName(format!(
            "profile name exceeds {MAX_PROFILE_NAME_CHARS} characters"
        )));
    }
    Ok(trimmed.to_string())
}
