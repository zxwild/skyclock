use std::f64::consts::{PI, TAU};
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::config::{DayPeriodConfig, DiurnalConfig};
use crate::error::{CoreError, CoreResult};

pub const SECONDS_PER_MINUTE: u32 = 60;
pub const SECONDS_PER_HOUR: u32 = 3_600;
pub const SECONDS_PER_HALF_DAY: u32 = 43_200;
pub const SECONDS_PER_DAY: u32 = 86_400;

pub const SECONDS_PER_MINUTE_F64: f64 = 60.0;
pub const SECONDS_PER_HOUR_F64: f64 = 3_600.0;
pub const SECONDS_PER_HALF_DAY_F64: f64 = 43_200.0;
pub const SECONDS_PER_DAY_F64: f64 = 86_400.0;

/// Two 12-hour periods of the day used in 12-hour answer format ("Day" / "Night").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DayPeriod {
    Night,
    Day,
}

impl DayPeriod {
    pub fn toggle(self) -> Self {
        match self {
            Self::Night => Self::Day,
            Self::Day => Self::Night,
        }
    }

    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Day => "period-day",
            Self::Night => "period-night",
        }
    }
}

/// Four qualitative phases of the animated diurnal cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimeOfDayPhase {
    Morning,
    Day,
    Evening,
    Night,
}

impl TimeOfDayPhase {
    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Morning => "phase-morning",
            Self::Day => "phase-day",
            Self::Evening => "phase-evening",
            Self::Night => "phase-night",
        }
    }
}

/// Smooth normalized blend weights across the four diurnal phases (sum = 1.0).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhaseWeights {
    pub morning: f32,
    pub day: f32,
    pub evening: f32,
    pub night: f32,
}

/// Position of a celestial body (Sun or Moon) on its normalized sky arc.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CelestialBodyState {
    /// Orbital phase angle in radians (`0` = rising, `PI/2` = zenith, `PI` = setting, `3PI/2` = nadir).
    pub orbital_angle_rad: f64,
    /// Normalized horizontal sky coordinate in `[-1.0, 1.0]` (`-1` = east/left, `0` = center, `+1` = west/right).
    pub azimuth_x: f32,
    /// Normalized vertical elevation in `[-1.0, 1.0]` (`+1` = zenith, `0` = horizon, `-1` = nadir).
    pub elevation: f32,
    /// Whether the center of the celestial body is at or above the horizon.
    pub is_above_horizon: bool,
}

/// Complete diurnal snapshot derived uniquely from a [`ContinuousGameTime`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DiurnalState {
    /// Normalized fraction of the 24-hour day in `[0.0, 1.0)`.
    pub day_fraction: f64,
    /// Dominant phase of day.
    pub phase: TimeOfDayPhase,
    /// Smoothly blended weights for shader and lighting palette interpolation.
    pub weights: PhaseWeights,
    /// Sun orbital state.
    pub sun: CelestialBodyState,
    /// Moon orbital state (antipodal to Sun).
    pub moon: CelestialBodyState,
    /// Smooth daylight intensity in `[0.0, 1.0]` (`0.0` = deep night, `1.0` = bright day).
    pub daylight_factor: f32,
}

/// 12-hour representation paired with [`DayPeriod`] (no AM/PM).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Time12Hour {
    /// Hour on the 12-hour dial (`1..=12`).
    pub hour: u8,
    /// Minute (`0..=59`).
    pub minute: u8,
    /// Second (`0..=59`).
    pub second: u8,
    /// Period of day determined by [`DayPeriodConfig`].
    pub period: DayPeriod,
}

/// Discrete 24-hour game time (`00:00:00` ..= `23:59:59`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct GameTime {
    hour: u8,
    minute: u8,
    second: u8,
}

impl GameTime {
    /// Creates a validated [`GameTime`].
    pub fn new(hour: u8, minute: u8, second: u8) -> CoreResult<Self> {
        if hour >= 24 || minute >= 60 || second >= 60 {
            return Err(CoreError::InvalidTime {
                hour,
                minute,
                second,
            });
        }
        Ok(Self {
            hour,
            minute,
            second,
        })
    }

    /// Creates a [`GameTime`] from total seconds since midnight (wrapping modulo 24h).
    pub fn from_total_seconds(total_seconds: u32) -> Self {
        let wrapped = total_seconds % SECONDS_PER_DAY;
        let hour = (wrapped / SECONDS_PER_HOUR) as u8;
        let minute = ((wrapped % SECONDS_PER_HOUR) / SECONDS_PER_MINUTE) as u8;
        let second = (wrapped % SECONDS_PER_MINUTE) as u8;
        Self {
            hour,
            minute,
            second,
        }
    }

    /// Converts a 12-hour reading (`1..=12`) plus [`DayPeriod`] into canonical 24-hour [`GameTime`]
    /// using the centralized [`DayPeriodConfig`].
    pub fn from_12h(
        hour_12: u8,
        minute: u8,
        second: u8,
        period: DayPeriod,
        periods: &DayPeriodConfig,
    ) -> CoreResult<Self> {
        if !(1..=12).contains(&hour_12) {
            return Err(CoreError::InvalidHour12 { hour: hour_12 });
        }
        if minute >= 60 || second >= 60 {
            return Err(CoreError::InvalidTime {
                hour: hour_12,
                minute,
                second,
            });
        }
        let hour_24 = periods.to_24_hour(hour_12, period)?;
        Ok(Self {
            hour: hour_24,
            minute,
            second,
        })
    }

    pub fn hour(self) -> u8 {
        self.hour
    }

    pub fn minute(self) -> u8 {
        self.minute
    }

    pub fn second(self) -> u8 {
        self.second
    }

    /// Returns the 12-hour clock face hour in `1..=12` (0 -> 12, 12 -> 12, 13 -> 1, ...).
    pub fn hour_12(self) -> u8 {
        match self.hour % 12 {
            0 => 12,
            h => h,
        }
    }

    pub fn to_total_seconds(self) -> u32 {
        u32::from(self.hour) * SECONDS_PER_HOUR
            + u32::from(self.minute) * SECONDS_PER_MINUTE
            + u32::from(self.second)
    }

    pub fn to_continuous(self) -> ContinuousGameTime {
        ContinuousGameTime::new(f64::from(self.to_total_seconds()))
    }

    /// Fixed teaching intervals are independent of the sky's daylight transitions.
    pub fn task_phase(self) -> TimeOfDayPhase {
        match self.hour {
            0..=5 => TimeOfDayPhase::Night,
            6..=11 => TimeOfDayPhase::Morning,
            12..=17 => TimeOfDayPhase::Day,
            _ => TimeOfDayPhase::Evening,
        }
    }

    /// Returns a copy with seconds zeroed out.
    pub fn without_seconds(self) -> Self {
        Self {
            hour: self.hour,
            minute: self.minute,
            second: 0,
        }
    }

    /// Returns the [`DayPeriod`] according to the centralized period configuration.
    pub fn day_period(self, periods: &DayPeriodConfig) -> DayPeriod {
        periods.period_for_hour(self.hour)
    }

    /// Converts to 12-hour representation using the centralized period configuration.
    pub fn to_12h(self, periods: &DayPeriodConfig) -> Time12Hour {
        Time12Hour {
            hour: self.hour_12(),
            minute: self.minute,
            second: self.second,
            period: self.day_period(periods),
        }
    }
}

impl fmt::Display for GameTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}:{:02}", self.hour, self.minute, self.second)
    }
}

/// Unified continuous game time model in seconds.
///
/// `total_seconds` may exceed 86,400 during multi-revolution clock spin animations so that
/// hand rotations, diurnal lighting, and celestial motion all stay strictly coupled and continuous.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default, Serialize, Deserialize)]
pub struct ContinuousGameTime {
    total_seconds: f64,
}

impl ContinuousGameTime {
    pub fn new(total_seconds: f64) -> Self {
        Self { total_seconds }
    }

    pub fn from_game_time(time: GameTime) -> Self {
        Self::new(f64::from(time.to_total_seconds()))
    }

    /// Raw unwrapped seconds (can exceed 86,400 during animated spins).
    pub fn total_seconds(self) -> f64 {
        self.total_seconds
    }

    /// Time of day in `[0.0, 86400.0)` seconds.
    pub fn time_of_day_seconds(self) -> f64 {
        self.total_seconds.rem_euclid(SECONDS_PER_DAY_F64)
    }

    /// Time of day in `[0.0, 24.0)` hours.
    pub fn hour_of_day_f64(self) -> f64 {
        self.time_of_day_seconds() / SECONDS_PER_HOUR_F64
    }

    /// Normalized fraction of a 24-hour day in `[0.0, 1.0)`.
    pub fn day_fraction(self) -> f64 {
        self.time_of_day_seconds() / SECONDS_PER_DAY_F64
    }

    pub fn advance_by_seconds(&mut self, delta_seconds: f64) {
        self.total_seconds += delta_seconds;
    }

    /// Discrete [`GameTime`] truncated to whole seconds.
    pub fn to_game_time_floor(self) -> GameTime {
        let secs = self.time_of_day_seconds().floor() as u32;
        GameTime::from_total_seconds(secs)
    }

    /// Discrete [`GameTime`] rounded to the nearest whole second.
    pub fn to_game_time_rounded(self) -> GameTime {
        let secs = self.time_of_day_seconds().round() as u32;
        GameTime::from_total_seconds(secs)
    }

    pub fn day_period(self, periods: &DayPeriodConfig) -> DayPeriod {
        let hour = (self.hour_of_day_f64().floor() as u8) % 24;
        periods.period_for_hour(hour)
    }

    /// Computes the complete diurnal lighting & celestial state for this instant.
    pub fn diurnal_state(self, diurnal: &DiurnalConfig) -> DiurnalState {
        let day_fraction = self.day_fraction();
        let hour_f = day_fraction * 24.0;

        // Sun rises at 06:00 (0.25), zenith at 12:00 (0.50), sets at 18:00 (0.75), nadir at 00:00 (0.00).
        let sun_angle = (day_fraction - 0.25).rem_euclid(1.0) * TAU;
        let moon_angle = (sun_angle + PI).rem_euclid(TAU);

        let sun = celestial_from_angle(sun_angle);
        let moon = celestial_from_angle(moon_angle);

        let phase = diurnal.phase_for_hour(hour_f);
        let weights = diurnal.phase_weights(hour_f);

        // Smooth daylight intensity driven by sun elevation across civil twilight (-0.15 .. +0.25).
        let daylight_factor = smoothstep(-0.15, 0.25, sun.elevation);

        DiurnalState {
            day_fraction,
            phase,
            weights,
            sun,
            moon,
            daylight_factor,
        }
    }
}

fn celestial_from_angle(orbital_angle_rad: f64) -> CelestialBodyState {
    let elevation = orbital_angle_rad.sin() as f32;
    let azimuth_x = (-orbital_angle_rad.cos()) as f32;
    CelestialBodyState {
        orbital_angle_rad,
        azimuth_x,
        elevation,
        is_above_horizon: elevation >= 0.0,
    }
}

pub(crate) fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    if (edge1 - edge0).abs() < f32::EPSILON {
        return if x < edge0 { 0.0 } else { 1.0 };
    }
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
