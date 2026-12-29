use bevy::prelude::*;
use clock_core::CelestialBodyState;
use clock_engine::viewport::WORLD_HEIGHT;
pub(crate) const COASTAL_RADIUS: f32 = 34.;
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
        Self::project(
            half,
            dial_radius,
            min_horizon,
            MOON_RADIUS,
            (half * 0.76).max(345.),
            265.,
        )
    }

    // Sunny Beach and Medieval Castle share the same arc, with a skyline
    // chosen by each scene. Keep the crest above even a tall skyline.
    pub(crate) fn coastal(half: f32, dial_radius: f32, min_horizon: f32) -> Self {
        let mut orbit = Self::project(
            half,
            dial_radius,
            min_horizon,
            COASTAL_RADIUS,
            (half * 0.74).max(320.),
            268.,
        );
        orbit.radii.y = orbit.radii.y.max(40.);
        orbit
    }

    fn project(
        half: f32,
        dial_radius: f32,
        min_horizon: f32,
        nominal: f32,
        reach: f32,
        min_peak: f32,
    ) -> Self {
        let gap = (half - dial_radius) * 0.5;
        let radius = (nominal * (half / 450.).clamp(0.66, 1.)).min(gap.max(14.));
        let rx = reach.min(half - radius - 9.);
        // Raise both ends together when a narrow viewport leaves little space beside the dial.
        let clearance = dial_radius + radius + 6.;
        let horizon = min_horizon.max((clearance * clearance - rx * rx).max(0.).sqrt());
        let peak = ((WORLD_HEIGHT * 0.5 + dial_radius) * 0.5).max(min_peak);
        Self {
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
        self.disc_radius(position) / MOON_RADIUS
    }

    pub(crate) fn disc_radius(&self, position: Vec2) -> f32 {
        // At high clock zoom, fit the disc into the gap above the rim without bending its path.
        let gap = (position.length() - self.dial_radius).min(WORLD_HEIGHT * 0.5 - position.y);
        self.radius.min(0.9 * gap.max(0.))
    }
}

#[cfg(test)]
pub(crate) fn check_clearance(project: impl Fn(f32, f32) -> SkyOrbit) {
    use clock_core::{FrameLayout, GameConfig, GameTime};
    use clock_engine::viewport::{
        BASE_CLOCK_DIAMETER, compute_clock_world_scale, compute_effective_clock_scale,
    };
    let config = GameConfig::default();
    let mut cfg = config.layout;
    let day: Vec<_> = (0..24)
        .flat_map(|h| (0..60).step_by(10).map(move |m| (h, m)))
        .map(|(h, m)| {
            GameTime::new(h, m, 0)
                .unwrap()
                .to_continuous()
                .diurnal_state(&config.diurnal)
        })
        .collect();
    for (w, h) in [(800., 600.), (1280., 720.), (3440., 1440.)] {
        for panel in (20..=50).step_by(5) {
            cfg.answer_panel_width_percent = panel;
            for scale in [50, 100, 120] {
                cfg.answer_clock_scale_percent = scale;
                let base = compute_clock_world_scale(w, h, &cfg);
                for reveal in [0., 0.5, 1.] {
                    let view = FrameLayout::compute(w, h, reveal, &cfg).scene_viewport;
                    let half = WORLD_HEIGHT * 0.5 * view.width / view.height;
                    let r = compute_effective_clock_scale(base, reveal, &cfg)
                        * BASE_CLOCK_DIAMETER
                        * 0.5;
                    let orbit = project(half, r);
                    for d in &day {
                        for body in [d.sun, d.moon] {
                            if SkyOrbit::opacity(body) == 0. {
                                continue;
                            }
                            let p = orbit.position(body);
                            let size = orbit.scale(p) * MOON_RADIUS;
                            assert!(
                                size > 0.
                                    && p.x.abs() + size < half
                                    && p.y + size < WORLD_HEIGHT * 0.5
                            );
                            assert!(p.length() > r + size);
                        }
                    }
                }
            }
        }
    }
}
