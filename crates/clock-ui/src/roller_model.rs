use std::f32::consts::FRAC_PI_4;

/// Which unit a digital roller controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RollerKind {
    Hour,
    Minute,
    Second,
}

/// Visual cylindrical projection for a single visible slot on a 3D rotating digital drum.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrumSlotProjection {
    /// Numeric value displayed in this drum slot.
    pub value: u8,
    /// Vertical pixel offset from drum center (`+` downward in UI coordinates).
    pub y_offset_px: f32,
    /// Horizontal foreshortening scale on the cylinder surface.
    pub scale_x: f32,
    /// Vertical foreshortening scale (`cos(theta)`) giving genuine 3D drum curvature.
    pub scale_y: f32,
    /// Text opacity fading smoothly toward the drum edges.
    pub alpha: f32,
    /// Whether this slot is the active center selection.
    pub is_selected: bool,
}

/// Pure, deterministic state machine for a cyclic volumetric digital roller supporting:
/// - Discrete `+` / `−` stepping with wrap-around
/// - Smooth mouse-wheel and pixel-level trackpad scrolling with accumulator
/// - Cursor / touch drag with flick inertia, smooth deceleration, and magnetic snap
/// - Smooth shortest-arc cylindrical spring animation
#[derive(Debug, Clone)]
pub struct RollerWheel {
    values: Vec<u8>,
    selected_index: usize,
    /// Continuous position in index space `[0, values.len())` used for smooth 3D drum animation.
    continuous_pos: f32,
    is_dragging: bool,
    /// Current inertial coast velocity in index-steps per second (`+` increases value).
    velocity: f32,
    /// Seconds elapsed since the last pointer drag motion (cancels fling if user pauses before release).
    drag_idle_sec: f32,
    wheel_accumulator: f32,
    /// Pixels of vertical drag per 1 discrete roller step.
    pixels_per_step: f32,
}

impl RollerWheel {
    /// Minimum release speed (steps/sec) required to coast after a drag flick.
    const MIN_FLING_VELOCITY: f32 = 1.8;
    /// Maximum inertial coast speed (steps/sec) so vigorous swipes stay controllable.
    const MAX_FLING_VELOCITY: f32 = 28.0;
    /// Speed (steps/sec) below which coasting hands off to the magnetic spring snap.
    const STOP_FLING_VELOCITY: f32 = 1.1;
    /// Exponential viscous friction rate (1/sec); coast distance is roughly `v0 / 4.6`.
    const INERTIA_DECAY_RATE: f32 = 4.6;
    /// Gentle linear brake (steps/sec^2) that brings slow tails to a decisive rest.
    const INERTIA_LINEAR_BRAKE: f32 = 1.2;

    /// Creates a new cyclic roller over `values` (non-empty).
    pub fn new(values: Vec<u8>) -> Self {
        let values = if values.is_empty() { vec![0] } else { values };
        Self {
            values,
            selected_index: 0,
            continuous_pos: 0.0,
            is_dragging: false,
            velocity: 0.0,
            drag_idle_sec: 0.0,
            wheel_accumulator: 0.0,
            pixels_per_step: 42.0,
        }
    }

    /// Replaces the allowed values (e.g. when adaptive difficulty changes roller step or 12h/24h)
    /// while preserving the closest numeric value.
    pub fn set_values(&mut self, values: Vec<u8>) {
        let prev_val = self.value();
        let values = if values.is_empty() { vec![0] } else { values };
        let best_idx = values
            .iter()
            .enumerate()
            .min_by_key(|(_, v)| v.abs_diff(prev_val))
            .map(|(idx, _)| idx)
            .unwrap_or(0);
        self.values = values;
        self.selected_index = best_idx;
        self.continuous_pos = best_idx as f32;
        self.is_dragging = false;
        self.velocity = 0.0;
        self.drag_idle_sec = 0.0;
        self.wheel_accumulator = 0.0;
    }

    pub fn values(&self) -> &[u8] {
        &self.values
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    pub fn selected_index(&self) -> usize {
        self.selected_index
    }

    pub fn continuous_pos(&self) -> f32 {
        self.continuous_pos
    }

    pub fn is_dragging(&self) -> bool {
        self.is_dragging
    }

    pub fn velocity(&self) -> f32 {
        self.velocity
    }

    pub fn is_coasting(&self) -> bool {
        !self.is_dragging && self.velocity.abs() > 0.0
    }

    pub fn value(&self) -> u8 {
        self.values[self.selected_index]
    }

    /// Directly snaps the roller to `target_value` if present (or nearest valid value).
    pub fn set_value_snapped(&mut self, target_value: u8) {
        let best_idx = self
            .values
            .iter()
            .enumerate()
            .min_by_key(|(_, v)| v.abs_diff(target_value))
            .map(|(idx, _)| idx)
            .unwrap_or(0);
        self.selected_index = best_idx;
        self.continuous_pos = best_idx as f32;
        self.velocity = 0.0;
        self.drag_idle_sec = 0.0;
        self.wheel_accumulator = 0.0;
    }

    /// Steps cyclically by `delta` (`+1` for next value, `-1` for previous value).
    /// Returns `true` if the selected value actually changed.
    pub fn step_by(&mut self, delta: i32) -> bool {
        let n = self.values.len() as i32;
        if n <= 1 || delta == 0 {
            return false;
        }
        self.velocity = 0.0;
        self.drag_idle_sec = 0.0;
        let next = (self.selected_index as i32 + delta).rem_euclid(n) as usize;
        if next != self.selected_index {
            self.selected_index = next;
            true
        } else {
            false
        }
    }

    /// Applies mouse wheel or trackpad vertical scroll input.
    /// `is_pixel_unit`: true for smooth touchpad pixel deltas, false for discrete mouse wheel lines.
    /// Returns the number of discrete steps triggered (nonzero -> play click/tick cue).
    pub fn apply_scroll(&mut self, delta_y: f32, is_pixel_unit: bool) -> i32 {
        if self.values.len() <= 1 || delta_y.abs() < 1e-4 {
            return 0;
        }
        self.velocity = 0.0;
        self.drag_idle_sec = 0.0;
        if !is_pixel_unit && delta_y.abs() >= 0.85 {
            // Discrete mouse wheel notches (±1.0, ±2.0, etc.) step immediately 1-to-1.
            self.wheel_accumulator = 0.0;
            let whole_steps = delta_y.round() as i32;
            if whole_steps != 0 {
                self.step_by(whole_steps);
            }
            return whole_steps;
        }

        // Smooth trackpad pixels OR macOS fractional accelerated Line ticks (< 0.85).
        let step_delta = if is_pixel_unit {
            delta_y / 24.0
        } else {
            delta_y * 2.5
        };
        if self.wheel_accumulator != 0.0 && self.wheel_accumulator.signum() != step_delta.signum() {
            self.wheel_accumulator = 0.0;
        }
        self.wheel_accumulator += step_delta;
        let whole_steps = self.wheel_accumulator.trunc() as i32;
        if whole_steps != 0 {
            self.wheel_accumulator -= whole_steps as f32;
            self.step_by(whole_steps);
        }
        whole_steps
    }

    /// Adjust the gesture distance without resetting a drag or its selected value.
    pub fn set_pixels_per_step(&mut self, pixels: f32) {
        self.pixels_per_step = pixels.max(1.);
    }

    pub fn begin_drag(&mut self) {
        // If stationary, start from the snapped slot; if catching a coasting drum, keep its
        // live visual angle under the finger without jumping.
        if self.velocity == 0.0 {
            self.continuous_pos = self.selected_index as f32;
        }
        self.is_dragging = true;
        self.velocity = 0.0;
        self.drag_idle_sec = 0.0;
        self.wheel_accumulator = 0.0;
    }

    /// Applies vertical cursor drag delta in screen pixels (`+Y` downward) without tracking
    /// flick velocity (instant magnetic snap on release).
    /// Dragging upward increases value (`+`), dragging downward decreases value (`-`).
    /// Returns `true` if the nearest snapped index crossed into a new slot (for haptic/audio tick).
    pub fn drag_delta_y(&mut self, delta_y_px: f32) -> bool {
        self.drag_delta_y_inner(delta_y_px, None)
    }

    /// Applies vertical cursor / touch drag delta in screen pixels (`+Y` downward) over frame
    /// interval `dt` seconds, updating smoothed flick velocity for inertial coasting on release.
    pub fn drag_delta_y_with_dt(&mut self, delta_y_px: f32, dt: f32) -> bool {
        self.drag_delta_y_inner(delta_y_px, Some(dt))
    }

    fn drag_delta_y_inner(&mut self, delta_y_px: f32, dt: Option<f32>) -> bool {
        let n = self.values.len();
        if n <= 1 {
            return false;
        }
        self.is_dragging = true;
        let nf = n as f32;
        let step_delta = -delta_y_px / self.pixels_per_step;
        self.continuous_pos = (self.continuous_pos + step_delta).rem_euclid(nf);

        if let Some(dt) = dt
            && step_delta.abs() > 1e-4
        {
            let sample_dt = dt.clamp(0.008, 0.08);
            let instant_v =
                (step_delta / sample_dt).clamp(-Self::MAX_FLING_VELOCITY, Self::MAX_FLING_VELOCITY);
            // Reset EMA when reversing swipe direction so quick direction flips feel crisp.
            if self.velocity != 0.0 && self.velocity.signum() != instant_v.signum() {
                self.velocity = instant_v * 0.65;
            } else {
                self.velocity += (instant_v - self.velocity) * 0.55;
            }
            self.drag_idle_sec = 0.0;
        }

        let nearest = (self.continuous_pos.round() as i32).rem_euclid(n as i32) as usize;
        if nearest != self.selected_index {
            self.selected_index = nearest;
            true
        } else {
            false
        }
    }

    /// Ends cursor / touch drag. A brisk flick coasts smoothly with inertia before snapping;
    /// a slow drag or paused release locks immediately to the nearest discrete slot.
    pub fn end_drag(&mut self) {
        let n = self.values.len();
        self.is_dragging = false;
        self.drag_idle_sec = 0.0;
        if n <= 1 || self.velocity.abs() < Self::MIN_FLING_VELOCITY {
            self.velocity = 0.0;
            if n > 0 {
                self.selected_index =
                    (self.continuous_pos.round() as i32).rem_euclid(n as i32) as usize;
            }
        } else {
            self.velocity = self
                .velocity
                .clamp(-Self::MAX_FLING_VELOCITY, Self::MAX_FLING_VELOCITY);
        }
    }

    /// Advances inertial coasting and smooth shortest-arc magnetic snapping toward `selected_index`.
    /// Returns `true` when inertial coasting crosses into a new discrete slot (for tick audio).
    pub fn tick_animation(&mut self, dt: f32) -> bool {
        let dt = dt.clamp(0.0, 0.1);
        if self.values.len() <= 1 || dt <= 0.0 {
            return false;
        }

        if self.is_dragging {
            // If the pointer stays still before release, bleed off stored flick velocity so
            // careful positioning never overshoots when lifting a finger.
            self.drag_idle_sec += dt;
            if self.drag_idle_sec > 0.045 && self.velocity != 0.0 {
                self.velocity *= (-24.0 * dt).exp();
                if self.velocity.abs() < 0.5 {
                    self.velocity = 0.0;
                }
            }
            return false;
        }

        let n = self.values.len();
        let nf = n as f32;

        if self.velocity != 0.0 {
            self.continuous_pos = (self.continuous_pos + self.velocity * dt).rem_euclid(nf);

            let v_exp = self.velocity * (-Self::INERTIA_DECAY_RATE * dt).exp();
            let brake = Self::INERTIA_LINEAR_BRAKE * dt;
            self.velocity = if v_exp.abs() <= brake {
                0.0
            } else {
                v_exp - v_exp.signum() * brake
            };

            let mut stepped = false;
            if self.velocity.abs() < Self::STOP_FLING_VELOCITY {
                // Bias snap slightly along the residual coast direction so the drum never
                // kicks backward right as it comes to rest.
                let settle_pos = self.continuous_pos + self.velocity * 0.04;
                let nearest = (settle_pos.round() as i32).rem_euclid(n as i32) as usize;
                self.velocity = 0.0;
                if nearest != self.selected_index {
                    self.selected_index = nearest;
                    stepped = true;
                }
            } else {
                let nearest = (self.continuous_pos.round() as i32).rem_euclid(n as i32) as usize;
                if nearest != self.selected_index {
                    self.selected_index = nearest;
                    stepped = true;
                }
            }
            return stepped;
        }

        let target = self.selected_index as f32;
        let diff = shortest_cyclic_delta(self.continuous_pos, target, nf);
        if diff.abs() < 0.001 {
            self.continuous_pos = target;
            return false;
        }
        // Exponential critically-damped approach (~16 rad/s -> crisp ~120ms snap).
        let blend = 1.0 - (-16.0 * dt).exp();
        self.continuous_pos = (self.continuous_pos + diff * blend).rem_euclid(nf);
        false
    }

    /// Cylinder angular spacing per slot when steppers are hidden and the taller drum
    /// displays 5 clearly readable numbers (`-2..=2`) plus softly fading edge numbers (`±3`).
    pub const EXPANDED_SLOT_ANGLE_RAD: f32 = 0.48;

    /// Projects the 5 visible cylindrical drum slots (`offset in -2..=2`) onto the UI plane.
    pub fn visible_slots(&self, drum_radius_px: f32) -> [DrumSlotProjection; 5] {
        let extended = self.visible_slots_extended(drum_radius_px, false);
        [
            extended[1],
            extended[2],
            extended[3],
            extended[4],
            extended[5],
        ]
    }

    /// Projects 7 cylindrical drum slots (`offset in -3..=3`) onto the UI plane.
    ///
    /// When `expanded` is `false` (stepper buttons visible), only `-2..=2` are visible at 45°
    /// spacing (matching [`Self::visible_slots`]) and the outer `±3` slots stay transparent.
    /// When `expanded` is `true` (stepper buttons hidden), the taller drum uses tighter angular
    /// spacing so 5 full numbers (`-2..=2`) are clearly readable and `±3` glide smoothly in.
    pub fn visible_slots_extended(
        &self,
        drum_radius_px: f32,
        expanded: bool,
    ) -> [DrumSlotProjection; 7] {
        let n = self.values.len() as i32;
        let base_idx = self.continuous_pos.floor() as i32;
        let frac = self.continuous_pos - base_idx as f32;

        // If the roller only has 1 allowed value (e.g. step=60), keep center clean and hide neighbors.
        let single_value = n <= 1;
        let angle_step = if expanded {
            Self::EXPANDED_SLOT_ANGLE_RAD
        } else {
            FRAC_PI_4
        };
        let alpha_power = if expanded { 1.55 } else { 1.65 };

        [-3_i32, -2, -1, 0, 1, 2, 3].map(|slot_offset| {
            let signed_dist = slot_offset as f32 - frac;
            let idx = (base_idx + slot_offset).rem_euclid(n) as usize;
            let value = self.values[idx];

            let theta = (signed_dist * angle_step).clamp(-1.45, 1.45);
            let cos_t = theta.cos().max(0.0);
            let sin_t = theta.sin();

            // Higher values appear below center; smaller values appear above center.
            let y_offset_px = sin_t * drum_radius_px;
            let scale_y = (cos_t * 0.92 + 0.08).clamp(0.18, 1.0);
            let scale_x = (0.78 + 0.22 * cos_t).clamp(0.78, 1.0);
            let hidden_slot =
                (single_value && slot_offset != 0) || (!expanded && slot_offset.abs() > 2);
            let alpha = if hidden_slot {
                0.0
            } else {
                cos_t.powf(alpha_power)
            };

            DrumSlotProjection {
                value,
                y_offset_px,
                scale_x,
                scale_y,
                alpha,
                is_selected: signed_dist.abs() < 0.45,
            }
        })
    }

    /// Formats a roller value cleanly: 2 digits for minutes/seconds and 24-hour hours;
    /// natural 1..=12 for 12-hour mode.
    pub fn format_value(value: u8, pad_two_digits: bool) -> String {
        if pad_two_digits {
            format!("{value:02}")
        } else {
            value.to_string()
        }
    }
}

/// Shortest signed delta from `from` to `to` on a ring of length `period`.
pub fn shortest_cyclic_delta(from: f32, to: f32, period: f32) -> f32 {
    if period <= 0.0 {
        return 0.0;
    }
    let mut d = (to - from).rem_euclid(period);
    if d > period * 0.5 {
        d -= period;
    }
    d
}
