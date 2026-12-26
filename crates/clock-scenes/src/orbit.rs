use bevy::prelude::*;
use clock_core::CelestialBodyState;
use clock_engine::viewport::WORLD_HEIGHT;
pub(crate) const MOON_RADIUS: f32 = 35.;

/// The sun, crescent and both shader halos share one projection of the game clock.
pub(crate) struct SkyOrbit {
    pub(crate) radii: Vec2,
    pub(crate) horizon: f32,
    radius: f32,
    dial_radius: f32,
}

impl SkyOrbit {
    pub(crate) fn new(half: f32, dial_radius: f32, min_horizon: f32) -> Self {
        // In a tight view, leave the upper left corner free for the compact profile.
        let side_gap = (half - dial_radius) * 0.5;
        let radius = (MOON_RADIUS * (half / 450.).clamp(0.66, 1.)).min(side_gap.max(14.));
        let rx = (half * 0.76).max(345.).min(half - radius - 9.);
        // Raise both ends together when a narrow viewport leaves little space beside the dial.
        let clearance = dial_radius + radius + 6.;
        let horizon = min_horizon.max((clearance * clearance - rx * rx).max(0.).sqrt());
        let peak = ((WORLD_HEIGHT * 0.5 + dial_radius) * 0.5).max(265.);
        SkyOrbit {
            radii: vec2(rx, peak - horizon),
            horizon,
            radius,
            dial_radius,
        }
    }

    pub(crate) fn opacity(body: CelestialBodyState) -> f32 {
        ((body.elevation + 0.14) / 0.24).clamp(0., 1.)
    }

    pub(crate) fn position(&self, body: CelestialBodyState) -> Vec2 {
        vec2(body.azimuth_x, body.elevation) * self.radii + Vec2::Y * self.horizon
    }

    pub(crate) fn scale(&self, position: Vec2) -> f32 {
        // At high clock zoom, fit the disc into the gap above the rim without bending its path.
        let gap = (position.length() - self.dial_radius).min(WORLD_HEIGHT * 0.5 - position.y);
        self.radius.min(0.9 * gap.max(0.)) / MOON_RADIUS
    }
}
