use std::f64::consts::TAU;

use crate::time::{
    ContinuousGameTime, GameTime, SECONDS_PER_DAY_F64, SECONDS_PER_HALF_DAY_F64,
    SECONDS_PER_HOUR_F64, SECONDS_PER_MINUTE_F64,
};

/// Angles of the three clock hands measured clockwise from 12 o'clock in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HandAngles {
    /// Hour hand clockwise angle from 12 o'clock in `[0, TAU)` radians.
    pub hour_cw_rad: f64,
    /// Minute hand clockwise angle from 12 o'clock in `[0, TAU)` radians.
    pub minute_cw_rad: f64,
    /// Second hand clockwise angle from 12 o'clock in `[0, TAU)` radians.
    pub second_cw_rad: f64,
    /// Unwrapped hour hand clockwise angle (preserves total turns during spin animations).
    pub hour_unwrapped_cw_rad: f64,
    /// Unwrapped minute hand clockwise angle.
    pub minute_unwrapped_cw_rad: f64,
    /// Unwrapped second hand clockwise angle.
    pub second_unwrapped_cw_rad: f64,
}

impl HandAngles {
    /// Computes exact, coupled hand angles for a continuous time instant.
    ///
    /// - Second hand completes 1 revolution per 60 seconds.
    /// - Minute hand completes 1 revolution per 3,600 seconds (continuously tracks seconds).
    /// - Hour hand completes 1 revolution per 43,200 seconds (continuously tracks minutes & seconds).
    pub fn from_continuous(time: ContinuousGameTime) -> Self {
        let t = time.total_seconds();
        let second_unwrapped_cw_rad = (t / SECONDS_PER_MINUTE_F64) * TAU;
        let minute_unwrapped_cw_rad = (t / SECONDS_PER_HOUR_F64) * TAU;
        let hour_unwrapped_cw_rad = (t / SECONDS_PER_HALF_DAY_F64) * TAU;

        Self {
            hour_cw_rad: hour_unwrapped_cw_rad.rem_euclid(TAU),
            minute_cw_rad: minute_unwrapped_cw_rad.rem_euclid(TAU),
            second_cw_rad: second_unwrapped_cw_rad.rem_euclid(TAU),
            hour_unwrapped_cw_rad,
            minute_unwrapped_cw_rad,
            second_unwrapped_cw_rad,
        }
    }

    pub fn from_game_time(time: GameTime) -> Self {
        Self::from_continuous(time.to_continuous())
    }

    pub fn hour_degrees(self) -> f64 {
        self.hour_cw_rad.to_degrees()
    }

    pub fn minute_degrees(self) -> f64 {
        self.minute_cw_rad.to_degrees()
    }

    pub fn second_degrees(self) -> f64 {
        self.second_cw_rad.to_degrees()
    }

    /// Converts a clockwise angle from 12 o'clock into a right-handed 2D Z rotation
    /// (suitable for meshes/sprites oriented along `+Y` at angle `0`).
    pub fn cw_to_z_rotation(cw_rad: f64) -> f32 {
        (-cw_rad) as f32
    }

    /// Returns the unit direction `(x, y)` on a clock face where 12 o'clock is `(0, 1)`
    /// and 3 o'clock is `(1, 0)`.
    pub fn cw_to_unit_vec2(cw_rad: f64) -> (f32, f32) {
        (cw_rad.sin() as f32, cw_rad.cos() as f32)
    }

    pub fn hour_z_rotation(self) -> f32 {
        Self::cw_to_z_rotation(self.hour_cw_rad)
    }

    pub fn minute_z_rotation(self) -> f32 {
        Self::cw_to_z_rotation(self.minute_cw_rad)
    }

    pub fn second_z_rotation(self) -> f32 {
        Self::cw_to_z_rotation(self.second_cw_rad)
    }
}

/// Visual hint sector representing the active hour wedge on the dial
/// (crucial for boundary readings such as `11:55`, where the hour hand nears `12`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HourSector {
    /// Active 12-hour number (`1..=12`). For `11:55`, this is `11`.
    pub hour_12: u8,
    /// Clockwise start angle from 12 o'clock in radians.
    pub start_cw_rad: f64,
    /// Clockwise end angle from 12 o'clock in radians (`start_cw_rad + PI/6`).
    pub end_cw_rad: f64,
    /// Progress of the hour hand through this hour sector in `[0.0, 1.0)`.
    pub progress_in_hour: f64,
    /// True when the hour hand is close to the next hour mark (`minute >= 45`),
    /// where young learners commonly misread the next hour.
    pub is_boundary_case: bool,
}

impl HourSector {
    pub const SECTOR_SPAN_RAD: f64 = TAU / 12.0;

    pub fn from_game_time(time: GameTime) -> Self {
        let hour_12 = time.hour_12();
        let slot = u32::from(time.hour() % 12);
        let start_cw_rad = f64::from(slot) * Self::SECTOR_SPAN_RAD;
        let end_cw_rad = start_cw_rad + Self::SECTOR_SPAN_RAD;
        let seconds_in_hour = f64::from(u32::from(time.minute()) * 60 + u32::from(time.second()));
        let progress_in_hour = seconds_in_hour / SECONDS_PER_HOUR_F64;

        Self {
            hour_12,
            start_cw_rad,
            end_cw_rad,
            progress_in_hour,
            is_boundary_case: time.minute() >= 45,
        }
    }

    pub fn from_continuous(time: ContinuousGameTime) -> Self {
        let tod = time.time_of_day_seconds();
        let half_day_secs = tod.rem_euclid(SECONDS_PER_HALF_DAY_F64);
        let slot = (half_day_secs / SECONDS_PER_HOUR_F64).floor() as u32 % 12;
        let hour_12 = if slot == 0 { 12 } else { slot as u8 };
        let start_cw_rad = f64::from(slot) * Self::SECTOR_SPAN_RAD;
        let end_cw_rad = start_cw_rad + Self::SECTOR_SPAN_RAD;
        let progress_in_hour =
            (half_day_secs - f64::from(slot) * SECONDS_PER_HOUR_F64) / SECONDS_PER_HOUR_F64;

        Self {
            hour_12,
            start_cw_rad,
            end_cw_rad,
            progress_in_hour,
            is_boundary_case: progress_in_hour >= 0.75,
        }
    }
}

/// Smooth spin trajectory that accelerates and decelerates clock hands & diurnal time
/// from a starting [`ContinuousGameTime`] to an exact target [`GameTime`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpinTrajectory {
    start_seconds: f64,
    end_seconds: f64,
    duration_seconds: f32,
}

/// Instantaneous sample along a [`SpinTrajectory`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpinSample {
    pub time: ContinuousGameTime,
    pub angles: HandAngles,
    /// Normalized progress `0.0..=1.0`.
    pub progress: f32,
    /// Normalized speed intensity `0.0..=1.0` (useful for 2D/3D tilt, motion blur, and spin audio).
    pub speed_intensity: f32,
    pub finished: bool,
}

impl SpinTrajectory {
    /// Plans a strictly forward spin from `from` to `target` covering at least `extra_full_days`
    /// full 24-hour revolutions (or `extra_half_days` 12-hour revolutions when `extra_full_days == 0`).
    pub fn plan(
        from: ContinuousGameTime,
        target: GameTime,
        extra_full_days: u32,
        duration_seconds: f32,
    ) -> Self {
        let start_seconds = from.total_seconds();
        let start_tod = from.time_of_day_seconds();
        let target_tod = f64::from(target.to_total_seconds());

        // Forward delta within one 24-hour day so the target time-of-day matches exactly.
        let mut forward_delta = (target_tod - start_tod).rem_euclid(SECONDS_PER_DAY_F64);
        // Ensure noticeable motion even if target == start and extra_full_days == 0.
        if forward_delta < 1.0 && extra_full_days == 0 {
            forward_delta += SECONDS_PER_DAY_F64;
        }
        let total_delta = forward_delta + f64::from(extra_full_days) * SECONDS_PER_DAY_F64;

        Self {
            start_seconds,
            end_seconds: start_seconds + total_delta,
            duration_seconds: duration_seconds.max(0.05),
        }
    }

    pub fn start_time(self) -> ContinuousGameTime {
        ContinuousGameTime::new(self.start_seconds)
    }

    pub fn end_time(self) -> ContinuousGameTime {
        ContinuousGameTime::new(self.end_seconds)
    }

    pub fn duration_seconds(self) -> f32 {
        self.duration_seconds
    }

    /// Samples the spin at `elapsed_seconds` using a fast-ramp, smooth-deceleration easing curve.
    pub fn sample(self, elapsed_seconds: f32) -> SpinSample {
        let u = (elapsed_seconds / self.duration_seconds).clamp(0.0, 1.0);
        let eased = spin_ease(f64::from(u));
        let derivative = spin_ease_derivative(f64::from(u));
        // Peak derivative of `spin_ease` occurs at u = 1/3 with value 16/9; normalize to [0, 1].
        let speed_intensity = (derivative / (16.0 / 9.0)).clamp(0.0, 1.0) as f32;

        let current_seconds = if u >= 1.0 {
            self.end_seconds
        } else {
            self.start_seconds + (self.end_seconds - self.start_seconds) * eased
        };

        let time = ContinuousGameTime::new(current_seconds);
        SpinSample {
            time,
            angles: HandAngles::from_continuous(time),
            progress: u,
            speed_intensity,
            finished: u >= 1.0,
        }
    }
}

/// Asymmetric ease-in-out curve tailored for a dramatic clock spin:
/// quick energetic wind-up followed by a long, gratifying ease-out to an exact stop.
///
/// Satisfies `f(0) = 0`, `f(1) = 1`, `f'(0) = 0`, `f'(1) = 0`, and strictly monotonic on `(0, 1)`.
fn spin_ease(u: f64) -> f64 {
    // Quintic-like asymmetric blend: u^2 * (1 - (1 - u)^3) normalized? Let's use an exact C1 polynomial:
    // Let s(u) = 1 - (1 - u)^3 (fast ease-out), blended smoothly at u=0 with smoother ramp:
    // f(u) = 1 - (1 - u)^3 * (1 + 3u) is wait: let's check derivatives!
    // p(u) = 1 - (1 - u)^3 * (1 + 3u) => p(0)=0, p(1)=1.
    // p'(u) = 3(1-u)^2*(1+3u) - 3(1-u)^3 = 3(1-u)^2 * (1 + 3u - 1 + u) = 12 * u * (1 - u)^2!
    // Look how clean that is:
    // - p(0) = 0, p(1) = 1
    // - p'(0) = 0, p'(1) = 0
    // - p'(u) > 0 for all u in (0, 1) -> strictly increasing!
    // - Peak velocity at u = 1/3 (fast wind-up, long dramatic deceleration over the final 2/3!),
    //   with max p'(1/3) = 12 * (1/3) * (4/9) = 16/9 ≈ 1.778.
    let one_minus = 1.0 - u;
    1.0 - one_minus * one_minus * one_minus * (1.0 + 3.0 * u)
}

fn spin_ease_derivative(u: f64) -> f64 {
    let one_minus = 1.0 - u;
    12.0 * u * one_minus * one_minus
}

/// Computes the angular position (clockwise radians from 12) for a tick mark index `0..total_ticks`.
pub fn tick_angle_cw_rad(index: u8, total_ticks: u8) -> f64 {
    assert!(total_ticks > 0, "total_ticks must be positive");
    (f64::from(index % total_ticks) / f64::from(total_ticks)) * TAU
}
