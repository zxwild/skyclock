use serde::{Deserialize, Serialize};

use crate::config::DayPeriodConfig;
use crate::difficulty::DifficultyStage;
use crate::error::{CoreError, CoreResult};
use crate::time::{DayPeriod, GameTime, Time12Hour};

/// Answer input format required by the active difficulty stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimeFormat {
    TwelveHour,
    TwentyFourHour,
}

/// Answer submitted by the child via the digital rollers (and Day/Night switch in 12h mode).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlayerAnswer {
    TwelveHour {
        /// Selected hour in `1..=12`.
        hour: u8,
        /// Selected minute in `0..=59`.
        minute: u8,
        /// Selected second in `0..=59` when the second hand is active.
        second: Option<u8>,
        /// Selected period ("Day" or "Night", never AM/PM).
        period: DayPeriod,
    },
    TwentyFourHour {
        /// Selected hour in `0..=23`.
        hour: u8,
        /// Selected minute in `0..=59`.
        minute: u8,
        /// Selected second in `0..=59` when the second hand is active.
        second: Option<u8>,
    },
}

impl PlayerAnswer {
    pub fn format(self) -> TimeFormat {
        match self {
            Self::TwelveHour { .. } => TimeFormat::TwelveHour,
            Self::TwentyFourHour { .. } => TimeFormat::TwentyFourHour,
        }
    }

    /// Converts the submitted answer into a canonical 24-hour [`GameTime`] using `periods`.
    pub fn to_game_time(self, periods: &DayPeriodConfig) -> CoreResult<GameTime> {
        match self {
            Self::TwelveHour {
                hour,
                minute,
                second,
                period,
            } => GameTime::from_12h(hour, minute, second.unwrap_or(0), period, periods),
            Self::TwentyFourHour {
                hour,
                minute,
                second,
            } => GameTime::new(hour, minute, second.unwrap_or(0)),
        }
    }
}

/// Detailed result of checking a [`PlayerAnswer`] against a target [`GameTime`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnswerEvaluation {
    pub is_correct: bool,
    pub expected: GameTime,
    pub submitted: GameTime,
    pub expected_12h: Time12Hour,
    pub format: TimeFormat,
    pub second_hand_active: bool,
    /// True if the 12-hour dial hour matches (even if Day/Night was swapped).
    pub dial_hour_correct: bool,
    /// True if the exact 24-hour hour matches.
    pub hour_24_correct: bool,
    /// True if the Day/Night period matches.
    pub period_correct: bool,
    /// True if the minutes match.
    pub minute_correct: bool,
    /// True if the seconds match (or seconds are disabled on the current stage).
    pub second_correct: bool,
}

/// Validates and evaluates a [`PlayerAnswer`] against `target` under the given `stage` and `periods`.
pub fn evaluate_answer(
    target: GameTime,
    answer: PlayerAnswer,
    stage: &DifficultyStage,
    periods: &DayPeriodConfig,
) -> CoreResult<AnswerEvaluation> {
    if answer.format() != stage.time_format {
        return Err(CoreError::InvalidConfig(format!(
            "answer format {:?} does not match active difficulty format {:?}",
            answer.format(),
            stage.time_format
        )));
    }

    let expected = if stage.show_second_hand {
        target
    } else {
        target.without_seconds()
    };

    let submitted_raw = answer.to_game_time(periods)?;
    let submitted = if stage.show_second_hand {
        submitted_raw
    } else {
        submitted_raw.without_seconds()
    };

    let expected_12h = expected.to_12h(periods);
    let submitted_12h = submitted.to_12h(periods);

    let dial_hour_correct = expected_12h.hour == submitted_12h.hour;
    let period_correct = expected_12h.period == submitted_12h.period;
    let hour_24_correct = expected.hour() == submitted.hour();
    let minute_correct = expected.minute() == submitted.minute();
    let second_correct = !stage.show_second_hand || expected.second() == submitted.second();

    let is_correct = hour_24_correct && minute_correct && second_correct;

    Ok(AnswerEvaluation {
        is_correct,
        expected,
        submitted,
        expected_12h,
        format: stage.time_format,
        second_hand_active: stage.show_second_hand,
        dial_hour_correct,
        hour_24_correct,
        period_correct,
        minute_correct,
        second_correct,
    })
}
