#[cfg(not(target_arch = "wasm32"))]
use std::fs;
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::difficulty::{DifficultyStage, default_difficulty_stages};
use crate::error::{CoreError, CoreResult};
use crate::time::{DayPeriod, PhaseWeights, TimeOfDayPhase, smoothstep};

/// Centralized 12-hour Day/Night period boundaries shared by all scenes and answer validation.
///
/// Default configuration:
/// - Night: `[00:00, 12:00)` (12 o'clock Night = midnight `00:00`)
/// - Day: `[12:00, 00:00)` (12 o'clock Day = noon `12:00`)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayPeriodConfig {
    /// Hour (0..23) when the 12-hour Night period starts (inclusive).
    pub night_start_hour: u8,
    /// Hour (0..23) when the 12-hour Day period starts (inclusive).
    pub day_start_hour: u8,
}

impl Default for DayPeriodConfig {
    fn default() -> Self {
        Self {
            night_start_hour: 0,
            day_start_hour: 12,
        }
    }
}

impl DayPeriodConfig {
    pub fn validate(&self) -> CoreResult<()> {
        if self.night_start_hour >= 24 || self.day_start_hour >= 24 {
            return Err(CoreError::InvalidConfig(format!(
                "day/night boundary hours must be in 0..24 (got night={}, day={})",
                self.night_start_hour, self.day_start_hour
            )));
        }
        let span = (self.day_start_hour + 24 - self.night_start_hour) % 24;
        if span != 12 {
            return Err(CoreError::InvalidConfig(format!(
                "Day and Night periods must each span exactly 12 hours (got night_start={}, day_start={}, span={})",
                self.night_start_hour, self.day_start_hour, span
            )));
        }
        Ok(())
    }

    /// Returns which 12-hour [`DayPeriod`] contains the given 24-hour `hour`.
    pub fn period_for_hour(&self, hour: u8) -> DayPeriod {
        let h = hour % 24;
        let offset_from_night = (h + 24 - (self.night_start_hour % 24)) % 24;
        if offset_from_night < 12 {
            DayPeriod::Night
        } else {
            DayPeriod::Day
        }
    }

    /// Converts a 12-hour clock reading (`1..=12`) plus [`DayPeriod`] into a 24-hour value (`0..=23`).
    ///
    /// Because Day and Night each span 12 consecutive hours modulo 24, every `(hour_12, period)`
    /// pair maps bijectively to a unique 24-hour value.
    pub fn to_24_hour(&self, hour_12: u8, period: DayPeriod) -> CoreResult<u8> {
        if !(1..=12).contains(&hour_12) {
            return Err(CoreError::InvalidHour12 { hour: hour_12 });
        }
        let low_candidate = hour_12 % 12; // 12 -> 0, 1..11 -> 1..11
        let high_candidate = low_candidate + 12; // 12..23
        if self.period_for_hour(low_candidate) == period {
            Ok(low_candidate)
        } else {
            Ok(high_candidate)
        }
    }
}

/// Boundaries for the four animated diurnal lighting phases (Morning, Day, Evening, Night).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DiurnalConfig {
    pub morning_start_hour: f64,
    pub day_start_hour: f64,
    pub evening_start_hour: f64,
    pub night_start_hour: f64,
    /// Duration (in game hours) of the smooth cross-fade centered on each phase boundary.
    pub transition_hours: f64,
}

impl Default for DiurnalConfig {
    fn default() -> Self {
        Self {
            morning_start_hour: 5.0,
            day_start_hour: 10.0,
            evening_start_hour: 17.0,
            night_start_hour: 21.0,
            transition_hours: 1.5,
        }
    }
}

impl DiurnalConfig {
    pub fn validate(&self) -> CoreResult<()> {
        let valid_order = self.morning_start_hour >= 0.0
            && self.morning_start_hour < self.day_start_hour
            && self.day_start_hour < self.evening_start_hour
            && self.evening_start_hour < self.night_start_hour
            && self.night_start_hour < 24.0;

        if !valid_order {
            return Err(CoreError::InvalidConfig(
                "diurnal phase hours must satisfy 0 <= morning < day < evening < night < 24"
                    .to_string(),
            ));
        }
        if self.transition_hours < 0.0 || self.transition_hours > 4.0 {
            return Err(CoreError::InvalidConfig(
                "diurnal transition_hours must be in [0.0, 4.0]".to_string(),
            ));
        }
        Ok(())
    }

    pub fn phase_for_hour(&self, hour_f: f64) -> TimeOfDayPhase {
        let h = hour_f.rem_euclid(24.0);
        if h >= self.morning_start_hour && h < self.day_start_hour {
            TimeOfDayPhase::Morning
        } else if h >= self.day_start_hour && h < self.evening_start_hour {
            TimeOfDayPhase::Day
        } else if h >= self.evening_start_hour && h < self.night_start_hour {
            TimeOfDayPhase::Evening
        } else {
            TimeOfDayPhase::Night
        }
    }

    /// Computes C1-continuous phase weights summing to `1.0` for smooth palette blending.
    pub fn phase_weights(&self, hour_f: f64) -> PhaseWeights {
        let h = hour_f.rem_euclid(24.0);
        let intervals = [
            (
                TimeOfDayPhase::Morning,
                self.morning_start_hour,
                self.day_start_hour,
            ),
            (
                TimeOfDayPhase::Day,
                self.day_start_hour,
                self.evening_start_hour,
            ),
            (
                TimeOfDayPhase::Evening,
                self.evening_start_hour,
                self.night_start_hour,
            ),
            (
                TimeOfDayPhase::Night,
                self.night_start_hour,
                self.morning_start_hour + 24.0,
            ),
        ];

        let min_phase_len = intervals
            .iter()
            .map(|(_, s, e)| e - s)
            .fold(f64::INFINITY, f64::min);
        let half_w = (self.transition_hours * 0.5).min(min_phase_len * 0.49);

        let mut weights = [0.0_f32; 4];

        for (idx, &(_, start, end)) in intervals.iter().enumerate() {
            let h_adj = if idx == 3 && h < self.morning_start_hour {
                h + 24.0
            } else {
                h
            };

            if h_adj >= start && h_adj < end {
                let d_prev = h_adj - start;
                let d_next = end - h_adj;
                let prev_idx = (idx + 3) % 4;
                let next_idx = (idx + 1) % 4;

                if half_w > 1e-6 && d_prev < half_w {
                    let w_curr = smoothstep(-half_w as f32, half_w as f32, d_prev as f32);
                    weights[idx] = w_curr;
                    weights[prev_idx] = 1.0 - w_curr;
                } else if half_w > 1e-6 && d_next < half_w {
                    let w_curr = smoothstep(-half_w as f32, half_w as f32, d_next as f32);
                    weights[idx] = w_curr;
                    weights[next_idx] = 1.0 - w_curr;
                } else {
                    weights[idx] = 1.0;
                }
                break;
            }
        }

        PhaseWeights {
            morning: weights[0],
            day: weights[1],
            evening: weights[2],
            night: weights[3],
        }
    }
}

/// Minimum configurable clock scale percentage during answer mode.
pub const MIN_ANSWER_CLOCK_SCALE_PERCENT: u16 = 50;
/// Maximum configurable clock scale percentage during answer mode.
pub const MAX_ANSWER_CLOCK_SCALE_PERCENT: u16 = 120;
/// Default clock scale percentage during answer mode (`100%` = same size as spinning phase).
pub const DEFAULT_ANSWER_CLOCK_SCALE_PERCENT: u16 = 100;

pub(crate) const fn default_answer_clock_scale_percent() -> u16 {
    DEFAULT_ANSWER_CLOCK_SCALE_PERCENT
}

pub const MIN_ANSWER_PANEL_WIDTH_PERCENT: u16 = 20;
pub const MAX_ANSWER_PANEL_WIDTH_PERCENT: u16 = 50;
pub const DEFAULT_ANSWER_PANEL_WIDTH_PERCENT: u16 = 40;
pub const ANSWER_PANEL_WIDTH_STEP_PERCENT: u16 = 5;

pub(crate) const fn default_answer_panel_width_percent() -> u16 {
    DEFAULT_ANSWER_PANEL_WIDTH_PERCENT
}

/// Snap external values to the nearest supported panel width.
pub fn snap_answer_panel_width_percent(percent: u16) -> u16 {
    let step = ANSWER_PANEL_WIDTH_STEP_PERCENT;
    let bounded = percent.clamp(
        MIN_ANSWER_PANEL_WIDTH_PERCENT,
        MAX_ANSWER_PANEL_WIDTH_PERCENT,
    );
    (bounded + step / 2) / step * step
}

/// Window, viewport split, and clock sizing parameters.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LayoutConfig {
    /// Minimum allowed window aspect ratio (`4.0 / 3.0`).
    pub min_aspect_ratio: f32,
    /// Optimal target window aspect ratio (`16.0 / 9.0`).
    pub optimal_aspect_ratio: f32,
    pub min_window_width: f32,
    pub min_window_height: f32,
    /// Width of the open answer panel, in five-point steps.
    #[serde(default = "default_answer_panel_width_percent")]
    pub answer_panel_width_percent: u16,
    /// Maximum clock diameter relative to the smallest side of the final scene viewport.
    pub clock_diameter_margin_ratio: f32,
    /// Configurable clock scale percentage in answer mode (`50..=120`, where `100` matches full-screen spin size).
    #[serde(default = "default_answer_clock_scale_percent")]
    pub answer_clock_scale_percent: u16,
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            min_aspect_ratio: 4.0 / 3.0,
            optimal_aspect_ratio: 16.0 / 9.0,
            min_window_width: 800.0,
            min_window_height: 600.0,
            answer_panel_width_percent: DEFAULT_ANSWER_PANEL_WIDTH_PERCENT,
            clock_diameter_margin_ratio: 0.82,
            answer_clock_scale_percent: DEFAULT_ANSWER_CLOCK_SCALE_PERCENT,
        }
    }
}

impl LayoutConfig {
    pub fn answer_panel_width_ratio(&self) -> f32 {
        f32::from(snap_answer_panel_width_percent(
            self.answer_panel_width_percent,
        )) / 100.0
    }

    /// Returns the clamped answer-mode clock scale multiplier (`0.50..=1.20`).
    pub fn answer_clock_scale_ratio(&self) -> f32 {
        self.answer_clock_scale_percent.clamp(
            MIN_ANSWER_CLOCK_SCALE_PERCENT,
            MAX_ANSWER_CLOCK_SCALE_PERCENT,
        ) as f32
            / 100.0
    }

    pub fn validate(&self) -> CoreResult<()> {
        if self.min_aspect_ratio < 1.0 || self.optimal_aspect_ratio < self.min_aspect_ratio {
            return Err(CoreError::InvalidConfig(
                "layout aspect ratios must satisfy 1.0 <= min_aspect_ratio <= optimal_aspect_ratio"
                    .to_string(),
            ));
        }
        if self.answer_panel_width_percent
            != snap_answer_panel_width_percent(self.answer_panel_width_percent)
        {
            return Err(CoreError::InvalidConfig(format!(
                "answer_panel_width_percent must be in [{MIN_ANSWER_PANEL_WIDTH_PERCENT}, {MAX_ANSWER_PANEL_WIDTH_PERCENT}] in steps of {ANSWER_PANEL_WIDTH_STEP_PERCENT} (got {})",
                self.answer_panel_width_percent
            )));
        }
        if !(0.4..=0.98).contains(&self.clock_diameter_margin_ratio) {
            return Err(CoreError::InvalidConfig(
                "clock_diameter_margin_ratio must be in [0.4, 0.98]".to_string(),
            ));
        }
        if !(MIN_ANSWER_CLOCK_SCALE_PERCENT..=MAX_ANSWER_CLOCK_SCALE_PERCENT)
            .contains(&self.answer_clock_scale_percent)
        {
            return Err(CoreError::InvalidConfig(format!(
                "answer_clock_scale_percent must be in [{MIN_ANSWER_CLOCK_SCALE_PERCENT}, {MAX_ANSWER_CLOCK_SCALE_PERCENT}] (got {})",
                self.answer_clock_scale_percent
            )));
        }
        Ok(())
    }
}

pub const MIN_SPIN_SECONDS: u16 = 4;
pub const DEFAULT_SPIN_SECONDS: u16 = 6;
pub const MAX_SPIN_SECONDS: u16 = 10;

pub fn clamp_spin_seconds(seconds: u16) -> u16 {
    seconds.clamp(MIN_SPIN_SECONDS, MAX_SPIN_SECONDS)
}

/// Timing parameters for the 9-step game loop animations and pauses.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GameLoopConfig {
    pub curtain_close_seconds: f32,
    pub curtain_open_seconds: f32,
    pub spin_duration_seconds: f32,
    pub spin_extra_full_days: u32,
    pub post_stop_pause_seconds: f32,
    pub panel_slide_in_seconds: f32,
    pub panel_slide_out_seconds: f32,
    pub celebration_seconds: f32,
}

impl Default for GameLoopConfig {
    fn default() -> Self {
        Self {
            curtain_close_seconds: 0.65,
            curtain_open_seconds: 0.70,
            spin_duration_seconds: f32::from(DEFAULT_SPIN_SECONDS),
            spin_extra_full_days: 1,
            post_stop_pause_seconds: 2.0,
            panel_slide_in_seconds: 0.55,
            panel_slide_out_seconds: 0.45,
            celebration_seconds: 2.6,
        }
    }
}

impl GameLoopConfig {
    /// Normalize fractional durations from older configuration files for the settings UI.
    pub fn spin_seconds(&self) -> u16 {
        clamp_spin_seconds(self.spin_duration_seconds.round() as u16)
    }

    pub fn validate(&self) -> CoreResult<()> {
        let durations = [
            ("curtain_close_seconds", self.curtain_close_seconds),
            ("curtain_open_seconds", self.curtain_open_seconds),
            ("spin_duration_seconds", self.spin_duration_seconds),
            ("post_stop_pause_seconds", self.post_stop_pause_seconds),
            ("panel_slide_in_seconds", self.panel_slide_in_seconds),
            ("panel_slide_out_seconds", self.panel_slide_out_seconds),
            ("celebration_seconds", self.celebration_seconds),
        ];
        for (name, val) in durations {
            if !val.is_finite() || val <= 0.0 {
                return Err(CoreError::InvalidConfig(format!(
                    "{name} must be finite and > 0 (got {val})"
                )));
            }
        }
        Ok(())
    }
}

/// Thresholds controlling how adaptive difficulty advances and regresses.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AdaptiveThresholds {
    /// Number of consecutive correct answers required for immediate promotion.
    pub promote_streak: u32,
    /// Number of consecutive wrong answers triggering immediate regression.
    pub demote_streak: u32,
    /// Rolling recent-attempt window size for accuracy-based transitions.
    pub rolling_window_size: usize,
    /// Accuracy in `[0.0, 1.0]` across a full window that promotes to the next stage.
    pub promote_window_accuracy: f32,
    /// Accuracy in `[0.0, 1.0]` across a full window that regresses to the previous stage.
    pub demote_window_accuracy: f32,
}

impl Default for AdaptiveThresholds {
    fn default() -> Self {
        Self {
            promote_streak: 3,
            demote_streak: 2,
            rolling_window_size: 6,
            promote_window_accuracy: 0.80,
            demote_window_accuracy: 0.40,
        }
    }
}

impl AdaptiveThresholds {
    pub fn validate(&self) -> CoreResult<()> {
        if self.promote_streak == 0 || self.demote_streak == 0 {
            return Err(CoreError::InvalidConfig(
                "promote_streak and demote_streak must be >= 1".to_string(),
            ));
        }
        if self.rolling_window_size == 0 {
            return Err(CoreError::InvalidConfig(
                "rolling_window_size must be >= 1".to_string(),
            ));
        }
        if !(0.0..=1.0).contains(&self.promote_window_accuracy)
            || !(0.0..=1.0).contains(&self.demote_window_accuracy)
            || self.demote_window_accuracy >= self.promote_window_accuracy
        {
            return Err(CoreError::InvalidConfig(
                "window accuracy thresholds must satisfy 0.0 <= demote < promote <= 1.0"
                    .to_string(),
            ));
        }
        Ok(())
    }
}

/// Complete adaptive difficulty configuration: thresholds plus ordered progression stages.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdaptiveConfig {
    pub thresholds: AdaptiveThresholds,
    pub stages: Vec<DifficultyStage>,
}

impl Default for AdaptiveConfig {
    fn default() -> Self {
        Self {
            thresholds: AdaptiveThresholds::default(),
            stages: default_difficulty_stages(),
        }
    }
}

impl AdaptiveConfig {
    pub fn validate(&self) -> CoreResult<()> {
        self.thresholds.validate()?;
        if self.stages.is_empty() {
            return Err(CoreError::InvalidConfig(
                "adaptive difficulty must define at least one stage".to_string(),
            ));
        }
        for (idx, stage) in self.stages.iter().enumerate() {
            stage.validate().map_err(|e| {
                CoreError::InvalidConfig(format!("stage {idx} ('{}'): {e}", stage.id))
            })?;
        }
        Ok(())
    }

    pub fn stage(&self, index: usize) -> &DifficultyStage {
        let clamped = index.min(self.stages.len() - 1);
        &self.stages[clamped]
    }
}

/// Default audio mixer levels used by the procedural synthesizer.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AudioConfig {
    pub master_volume: f32,
    pub music_volume: f32,
    pub sfx_volume: f32,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            master_volume: 0.85,
            music_volume: 0.55,
            sfx_volume: 0.90,
        }
    }
}

impl AudioConfig {
    pub fn validate(&self) -> CoreResult<()> {
        for (name, val) in [
            ("master_volume", self.master_volume),
            ("music_volume", self.music_volume),
            ("sfx_volume", self.sfx_volume),
        ] {
            if !(0.0..=1.0).contains(&val) {
                return Err(CoreError::InvalidConfig(format!(
                    "{name} must be in [0.0, 1.0] (got {val})"
                )));
            }
        }
        Ok(())
    }
}

/// Initial UI language and fallback for missing translations in SkyClock.
pub const DEFAULT_LANGUAGE: &str = "en";

pub(crate) fn default_language() -> String {
    DEFAULT_LANGUAGE.to_owned()
}

fn default_true() -> bool {
    true
}

/// Root centralized game configuration loadable from TOML.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameConfig {
    #[serde(default = "default_language")]
    pub default_language: String,
    pub default_scene: String,
    /// Optional, tap-to-reveal hints for unlabelled hands.
    #[serde(default)]
    pub hints_enabled: bool,
    /// Whether to show `−` and `+` stepper buttons on the answer panel rollers.
    #[serde(default = "default_true")]
    pub roller_steppers_enabled: bool,
    /// Whether to show the live FPS counter overlay in the top-right corner.
    #[serde(default)]
    pub fps_counter_enabled: bool,
    pub day_periods: DayPeriodConfig,
    pub diurnal: DiurnalConfig,
    pub layout: LayoutConfig,
    pub game_loop: GameLoopConfig,
    pub audio: AudioConfig,
    pub adaptive: AdaptiveConfig,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            default_language: default_language(),
            default_scene: "desert".to_string(),
            hints_enabled: false,
            roller_steppers_enabled: true,
            fps_counter_enabled: false,
            day_periods: DayPeriodConfig::default(),
            diurnal: DiurnalConfig::default(),
            layout: LayoutConfig::default(),
            game_loop: GameLoopConfig::default(),
            audio: AudioConfig::default(),
            adaptive: AdaptiveConfig::default(),
        }
    }
}

impl GameConfig {
    /// Validates all nested configuration sections and invariants.
    pub fn validate(&self) -> CoreResult<()> {
        if self.default_language.trim().is_empty() {
            return Err(CoreError::InvalidConfig(
                "default_language must not be empty".to_string(),
            ));
        }
        if self.default_scene.trim().is_empty() {
            return Err(CoreError::InvalidConfig(
                "default_scene must not be empty".to_string(),
            ));
        }
        self.day_periods.validate()?;
        self.diurnal.validate()?;
        self.layout.validate()?;
        self.game_loop.validate()?;
        self.audio.validate()?;
        self.adaptive.validate()?;
        Ok(())
    }

    /// Parses and validates a [`GameConfig`] from a TOML string.
    pub fn from_toml_str(contents: &str) -> CoreResult<Self> {
        // Migrate the old TOML key at the file boundary. A new explicit percentage wins.
        let mut table: toml::Table = toml::from_str(contents)?;
        if let Some(layout) = table.get_mut("layout").and_then(toml::Value::as_table_mut)
            && !layout.contains_key("answer_panel_width_percent")
            && let Some(ratio) = layout.remove("answer_panel_width_ratio")
        {
            let ratio: f64 = ratio.try_into()?;
            if !ratio.is_finite() {
                return Err(CoreError::InvalidConfig(
                    "answer_panel_width_ratio must be finite".into(),
                ));
            }
            let percent = snap_answer_panel_width_percent((ratio * 100.0).round() as u16);
            layout.insert(
                "answer_panel_width_percent".into(),
                toml::Value::Integer(percent.into()),
            );
        }
        let cfg: Self = table.try_into()?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Serializes this [`GameConfig`] to pretty TOML.
    pub fn to_toml_string(&self) -> CoreResult<String> {
        self.validate()?;
        Ok(toml::to_string_pretty(self)?)
    }

    /// Loads and validates a [`GameConfig`] from a TOML file path.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_from_file(path: impl AsRef<Path>) -> CoreResult<Self> {
        let path = path.as_ref();
        let contents = fs::read_to_string(path).map_err(|source| CoreError::IoRead {
            path: path.to_path_buf(),
            source,
        })?;
        Self::from_toml_str(&contents)
    }

    /// Saves this [`GameConfig`] to a TOML file path (creating parent directories if needed).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save_to_file(&self, path: impl AsRef<Path>) -> CoreResult<()> {
        let path = path.as_ref();
        let serialized = self.to_toml_string()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|source| CoreError::IoWrite {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        fs::write(path, serialized).map_err(|source| CoreError::IoWrite {
            path: path.to_path_buf(),
            source,
        })?;
        Ok(())
    }
}
