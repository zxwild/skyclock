use std::collections::VecDeque;

use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};

use crate::answer::TimeFormat;
use crate::config::AdaptiveConfig;
use crate::error::{CoreError, CoreResult};
use crate::time::GameTime;

/// Which hour numbers are printed on the analog clock dial.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HourLabels {
    /// All 12 hour numbers (`1..=12`).
    All,
    /// Cardinal hours only (`12, 3, 6, 9`).
    Cardinals,
    /// Only `12` at the top as an orientation anchor.
    TopOnly,
    /// No hour numbers on the dial.
    None,
}

impl HourLabels {
    /// Returns the list of hour values (`1..=12`) that should be drawn on the dial.
    pub fn visible_hours(self) -> &'static [u8] {
        match self {
            Self::All => &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
            Self::Cardinals => &[3, 6, 9, 12],
            Self::TopOnly => &[12],
            Self::None => &[],
        }
    }
}

/// Which minute labels are printed around the dial rim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MinuteLabels {
    /// All 5-minute labels (`00, 05, 10, ..., 55`).
    EveryFive,
    /// Quarter-hour minute labels (`00, 15, 30, 45`).
    Quarters,
    /// No minute labels.
    None,
}

impl MinuteLabels {
    pub fn visible_minutes(self) -> &'static [u8] {
        match self {
            Self::EveryFive => &[0, 5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55],
            Self::Quarters => &[0, 15, 30, 45],
            Self::None => &[],
        }
    }
}

/// Number of tick marks drawn on the clock face.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TickMarks {
    /// 60 ticks (12 major hour marks + 48 minor minute/second marks).
    Sixty,
    /// 12 major marks only (minute/second precision restricted to multiples of 5).
    Twelve,
}

impl TickMarks {
    pub fn count(self) -> u8 {
        match self {
            Self::Sixty => 60,
            Self::Twelve => 12,
        }
    }
}

/// Independent visual teaching aids shown on the clock face.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct VisualHints {
    /// Highlights the active hour wedge (e.g. sector 11..12 at `11:55`) so boundary times are clear.
    pub highlight_hour_sector: bool,
    /// Matches hand colors with corresponding digital roller accents.
    pub color_coded_hands: bool,
    /// Displays a subtle elapsed-minute arc from 12 o'clock to the minute hand.
    pub show_minute_arc: bool,
}

impl VisualHints {
    pub const ALL: Self = Self {
        highlight_hour_sector: true,
        color_coded_hands: true,
        show_minute_arc: true,
    };

    pub const NONE: Self = Self {
        highlight_hour_sector: false,
        color_coded_hands: false,
        show_minute_arc: false,
    };
}

/// Complete specification of a single difficulty stage in the adaptive progression matrix.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DifficultyStage {
    /// Stable identifier (e.g. `"stage_00_whole_hours"`).
    pub id: String,
    pub hour_labels: HourLabels,
    pub minute_labels: MinuteLabels,
    pub tick_marks: TickMarks,
    pub visual_hints: VisualHints,
    pub show_second_hand: bool,
    /// Target minute granularity (`60` = `:00` only, `30` = `:00/:30`, `15`, `10`, `5`, `1`).
    pub minute_precision: u8,
    /// Target second granularity (`60` = `:00` only when seconds are hidden, else `30`, `15`, `5`, `1`).
    pub second_precision: u8,
    /// Step size of the hour roller (usually `1`).
    pub hour_roller_step: u8,
    /// Step size of the minute roller (must divide `minute_precision` and `60`).
    pub minute_roller_step: u8,
    /// Step size of the second roller (must divide `second_precision` and `60`).
    pub second_roller_step: u8,
    /// 12-hour (Day/Night) or 24-hour answer format.
    pub time_format: TimeFormat,
}

impl DifficultyStage {
    /// Verifies that every task generated at this stage has a unique, visually readable answer
    /// that can always be dialed with the stage's digital rollers.
    pub fn validate(&self) -> CoreResult<()> {
        if self.id.trim().is_empty() {
            return Err(CoreError::InvalidConfig(
                "stage id must not be empty".to_string(),
            ));
        }

        // Hour roller step validation.
        let hour_cycle = match self.time_format {
            TimeFormat::TwelveHour => 12_u8,
            TimeFormat::TwentyFourHour => 24_u8,
        };
        if self.hour_roller_step == 0 || !hour_cycle.is_multiple_of(self.hour_roller_step) {
            return Err(CoreError::InvalidConfig(format!(
                "hour_roller_step ({}) must divide {hour_cycle}",
                self.hour_roller_step
            )));
        }

        // Minute precision and roller step validation.
        if self.minute_precision == 0 || !60_u8.is_multiple_of(self.minute_precision) {
            return Err(CoreError::InvalidConfig(format!(
                "minute_precision ({}) must divide 60",
                self.minute_precision
            )));
        }
        if self.minute_roller_step == 0
            || !60_u8.is_multiple_of(self.minute_roller_step)
            || !self
                .minute_precision
                .is_multiple_of(self.minute_roller_step)
        {
            return Err(CoreError::InvalidConfig(format!(
                "minute_roller_step ({}) must divide minute_precision ({}) and 60",
                self.minute_roller_step, self.minute_precision
            )));
        }

        // Second precision and roller step validation.
        if self.show_second_hand {
            if self.second_precision == 0 || !60_u8.is_multiple_of(self.second_precision) {
                return Err(CoreError::InvalidConfig(format!(
                    "second_precision ({}) must divide 60",
                    self.second_precision
                )));
            }
            if self.second_roller_step == 0
                || !60_u8.is_multiple_of(self.second_roller_step)
                || !self
                    .second_precision
                    .is_multiple_of(self.second_roller_step)
            {
                return Err(CoreError::InvalidConfig(format!(
                    "second_roller_step ({}) must divide second_precision ({}) and 60",
                    self.second_roller_step, self.second_precision
                )));
            }
        } else if self.second_precision != 60 {
            return Err(CoreError::InvalidConfig(format!(
                "second_precision must be 60 when show_second_hand is false (got {})",
                self.second_precision
            )));
        }

        // Visual readability rule: with 12 ticks, minute & second precision must be multiples of 5.
        if self.tick_marks == TickMarks::Twelve {
            if !self.minute_precision.is_multiple_of(5) {
                return Err(CoreError::InvalidConfig(format!(
                    "12-tick dial requires minute_precision to be a multiple of 5 (got {})",
                    self.minute_precision
                )));
            }
            if self.show_second_hand && !self.second_precision.is_multiple_of(5) {
                return Err(CoreError::InvalidConfig(format!(
                    "12-tick dial requires second_precision to be a multiple of 5 (got {})",
                    self.second_precision
                )));
            }
        }

        Ok(())
    }

    /// Missing values for the hour, minute and second hands, in that order.
    /// The dial always has 12 hours. Minutes and seconds share the outer scale.
    pub fn missing_dial_labels(&self, time: GameTime) -> [Option<u8>; 3] {
        let hour = match self.time_format {
            TimeFormat::TwelveHour => time.hour_12(),
            TimeFormat::TwentyFourHour => time.hour(),
        };
        let hours = self.hour_labels.visible_hours();
        let rim = self.minute_labels.visible_minutes();
        [
            (!hours.contains(&time.hour_12())).then_some(hour),
            (!rim.contains(&time.minute())).then_some(time.minute()),
            (self.show_second_hand && !rim.contains(&time.second())).then_some(time.second()),
        ]
    }

    /// Valid selectable values for the hour roller at this stage.
    pub fn valid_hour_roller_values(&self) -> Vec<u8> {
        let step = self.hour_roller_step.max(1);
        match self.time_format {
            TimeFormat::TwelveHour => (0..12)
                .step_by(usize::from(step))
                .map(|i| if i == 0 { 12 } else { i })
                .collect(),
            TimeFormat::TwentyFourHour => (0..24).step_by(usize::from(step)).collect(),
        }
    }

    /// Valid selectable values for the minute roller at this stage.
    pub fn valid_minute_roller_values(&self) -> Vec<u8> {
        let step = self.minute_roller_step.max(1);
        (0..60).step_by(usize::from(step)).collect()
    }

    /// Valid selectable values for the second roller at this stage (empty if seconds disabled).
    pub fn valid_second_roller_values(&self) -> Vec<u8> {
        if !self.show_second_hand {
            return Vec::new();
        }
        let step = self.second_roller_step.max(1);
        (0..60).step_by(usize::from(step)).collect()
    }

    /// Checks whether a given [`GameTime`] is a valid, enterable task for this stage.
    pub fn is_valid_task_time(&self, time: GameTime) -> bool {
        let hour_ok = match self.time_format {
            TimeFormat::TwelveHour => (time.hour() % 12).is_multiple_of(self.hour_roller_step),
            TimeFormat::TwentyFourHour => time.hour().is_multiple_of(self.hour_roller_step),
        };
        let minute_ok = if self.minute_precision == 60 {
            time.minute() == 0
        } else {
            time.minute().is_multiple_of(self.minute_precision)
        };
        let second_ok = if !self.show_second_hand || self.second_precision == 60 {
            time.second() == 0
        } else {
            time.second().is_multiple_of(self.second_precision)
        };
        hour_ok && minute_ok && second_ok
    }

    /// Generates a random valid task [`GameTime`] for this stage, avoiding `previous` when possible.
    pub fn generate_task_time<R: Rng + ?Sized>(
        &self,
        rng: &mut R,
        previous: Option<GameTime>,
    ) -> GameTime {
        let hour_count = 24 / u32::from(self.hour_roller_step.max(1));
        let minute_count = if self.minute_precision >= 60 {
            1
        } else {
            60 / u32::from(self.minute_precision)
        };
        let second_count = if !self.show_second_hand || self.second_precision >= 60 {
            1
        } else {
            60 / u32::from(self.second_precision)
        };

        let mut candidate = GameTime::new(0, 0, 0).expect("midnight is valid");
        for _ in 0..16 {
            let hour = (rng.random_range(0..hour_count) * u32::from(self.hour_roller_step)) as u8;
            let minute = if minute_count == 1 {
                0
            } else {
                (rng.random_range(0..minute_count) * u32::from(self.minute_precision)) as u8
            };
            let second = if second_count == 1 {
                0
            } else {
                (rng.random_range(0..second_count) * u32::from(self.second_precision)) as u8
            };
            candidate = GameTime::new(hour, minute, second).expect("generated time is valid");
            if Some(candidate) != previous {
                return candidate;
            }
        }
        candidate
    }
}

/// Builds the default 20-stage smooth adaptive progression matrix, changing one parameter per stage
/// wherever possible from fully labeled whole hours up to a blank 12-tick 3-hand dial.
pub fn default_difficulty_stages() -> Vec<DifficultyStage> {
    let base = DifficultyStage {
        id: "stage_00_whole_hours".to_string(),
        hour_labels: HourLabels::All,
        minute_labels: MinuteLabels::EveryFive,
        tick_marks: TickMarks::Sixty,
        visual_hints: VisualHints::ALL,
        show_second_hand: false,
        minute_precision: 60,
        second_precision: 60,
        hour_roller_step: 1,
        minute_roller_step: 30,
        second_roller_step: 60,
        time_format: TimeFormat::TwelveHour,
    };

    let mut stages = Vec::with_capacity(20);
    let mut current = base;
    stages.push(current.clone());

    let mut push_step = |id: &str, mutate: fn(&mut DifficultyStage)| {
        mutate(&mut current);
        current.id = id.to_string();
        stages.push(current.clone());
    };

    // 1. Half hours (:00, :30)
    push_step("stage_01_half_hours", |s| {
        s.minute_precision = 30;
    });
    // 2. Quarter hours (:00, :15, :30, :45)
    push_step("stage_02_quarter_hours", |s| {
        s.minute_precision = 15;
        s.minute_roller_step = 15;
    });
    // 3. Remove minute arc hint
    push_step("stage_03_no_minute_arc", |s| {
        s.visual_hints.show_minute_arc = false;
    });
    // 4. 10-minute intervals
    push_step("stage_04_ten_minutes", |s| {
        s.minute_precision = 10;
        s.minute_roller_step = 10;
    });
    // 5. 5-minute intervals
    push_step("stage_05_five_minutes", |s| {
        s.minute_precision = 5;
        s.minute_roller_step = 5;
    });
    // 6. Quarter minute labels only (00, 15, 30, 45)
    push_step("stage_06_quarter_minute_labels", |s| {
        s.minute_labels = MinuteLabels::Quarters;
    });
    // 7. No minute labels
    push_step("stage_07_no_minute_labels", |s| {
        s.minute_labels = MinuteLabels::None;
    });
    // 8. Remove color-coded hands hint (keep hour sector highlight for 11:55 boundary cases)
    push_step("stage_08_no_color_hints", |s| {
        s.visual_hints.color_coded_hands = false;
    });
    // 9. Reduce hour labels to cardinals (12, 3, 6, 9) while still in 12h format
    push_step("stage_09_cardinal_hours_12h", |s| {
        s.hour_labels = HourLabels::Cardinals;
    });
    // 10. Introduce 24-hour answer format
    push_step("stage_10_format_24h", |s| {
        s.time_format = TimeFormat::TwentyFourHour;
    });
    // 11. Exact 1-minute precision on 60 ticks
    push_step("stage_11_one_minute_precision", |s| {
        s.minute_precision = 1;
        s.minute_roller_step = 1;
    });
    // 12. Remove hour-sector highlight hint
    push_step("stage_12_no_sector_hint", |s| {
        s.visual_hints.highlight_hour_sector = false;
    });
    // 13. Top-only hour label (12)
    push_step("stage_13_top_hour_only", |s| {
        s.hour_labels = HourLabels::TopOnly;
    });
    // 14. Completely unlabeled dial (60 ticks)
    push_step("stage_14_no_hour_labels", |s| {
        s.hour_labels = HourLabels::None;
    });
    // 15. Introduce second hand (:00, :30)
    push_step("stage_15_seconds_half", |s| {
        s.show_second_hand = true;
        s.second_precision = 30;
        s.second_roller_step = 30;
    });
    // 16. Quarter seconds (:00, :15, :30, :45)
    push_step("stage_16_seconds_quarter", |s| {
        s.second_precision = 15;
        s.second_roller_step = 15;
    });
    // 17. 5-second intervals
    push_step("stage_17_seconds_five", |s| {
        s.second_precision = 5;
        s.second_roller_step = 5;
    });
    // 18. Exact 1-second intervals on 60 ticks without numbers
    push_step("stage_18_seconds_exact", |s| {
        s.second_precision = 1;
        s.second_roller_step = 1;
    });
    // 19. Master stage: blank dial, 12 ticks only, hour + minute + second hands (5-unit precision)
    push_step("stage_19_master_12_ticks_three_hands", |s| {
        s.tick_marks = TickMarks::Twelve;
        s.minute_precision = 5;
        s.minute_roller_step = 5;
        s.second_precision = 5;
        s.second_roller_step = 5;
    });

    stages
}

/// Persistent adaptive difficulty state stored inside each child's profile.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DifficultyProgress {
    pub current_stage: usize,
    pub consecutive_correct: u32,
    pub consecutive_wrong: u32,
    pub attempts_at_current_stage: u32,
    pub recent_results: VecDeque<bool>,
}

/// Outcome of feeding an answer result into the adaptive difficulty algorithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DifficultyTransition {
    Promoted { from: usize, to: usize },
    Demoted { from: usize, to: usize },
    Unchanged { stage: usize },
}

impl DifficultyProgress {
    pub fn clamp_to_config(&mut self, config: &AdaptiveConfig) {
        let max_idx = config.stages.len().saturating_sub(1);
        if self.current_stage > max_idx {
            self.current_stage = max_idx;
            self.reset_stage_counters();
        }
        while self.recent_results.len() > config.thresholds.rolling_window_size {
            self.recent_results.pop_front();
        }
    }

    pub fn current_stage_spec<'a>(&self, config: &'a AdaptiveConfig) -> &'a DifficultyStage {
        config.stage(self.current_stage)
    }

    /// Sets the stage directly (clamped to `0..=max_stage_idx`) and resets per-stage streak counters.
    /// Returns `true` if `current_stage` actually changed.
    pub fn set_stage(&mut self, stage: usize, max_stage_idx: usize) -> bool {
        let clamped = stage.min(max_stage_idx);
        if self.current_stage == clamped {
            return false;
        }
        self.current_stage = clamped;
        self.reset_stage_counters();
        true
    }

    /// Records a child's answer outcome and returns any stage transition triggered by `config`.
    pub fn record_outcome(
        &mut self,
        is_correct: bool,
        config: &AdaptiveConfig,
    ) -> DifficultyTransition {
        self.clamp_to_config(config);
        let max_stage = config.stages.len().saturating_sub(1);
        let t = config.thresholds;

        self.attempts_at_current_stage = self.attempts_at_current_stage.saturating_add(1);
        if is_correct {
            self.consecutive_correct = self.consecutive_correct.saturating_add(1);
            self.consecutive_wrong = 0;
        } else {
            self.consecutive_wrong = self.consecutive_wrong.saturating_add(1);
            self.consecutive_correct = 0;
        }

        if self.recent_results.len() >= t.rolling_window_size {
            self.recent_results.pop_front();
        }
        self.recent_results.push_back(is_correct);

        let window_full = self.recent_results.len() >= t.rolling_window_size;
        let window_accuracy = if self.recent_results.is_empty() {
            0.0
        } else {
            let correct_count = self.recent_results.iter().filter(|&&r| r).count();
            correct_count as f32 / self.recent_results.len() as f32
        };

        let from = self.current_stage;

        if is_correct
            && from < max_stage
            && (self.consecutive_correct >= t.promote_streak
                || (window_full && window_accuracy >= t.promote_window_accuracy))
        {
            self.current_stage = from + 1;
            self.reset_stage_counters();
            return DifficultyTransition::Promoted {
                from,
                to: self.current_stage,
            };
        }

        if !is_correct
            && from > 0
            && (self.consecutive_wrong >= t.demote_streak
                || (window_full && window_accuracy <= t.demote_window_accuracy))
        {
            self.current_stage = from - 1;
            self.reset_stage_counters();
            return DifficultyTransition::Demoted {
                from,
                to: self.current_stage,
            };
        }

        DifficultyTransition::Unchanged { stage: from }
    }

    fn reset_stage_counters(&mut self) {
        self.consecutive_correct = 0;
        self.consecutive_wrong = 0;
        self.attempts_at_current_stage = 0;
        self.recent_results.clear();
    }
}
