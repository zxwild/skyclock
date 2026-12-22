use bevy::asset::{AssetPath, embedded_asset, embedded_path};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{Material2d, Material2dPlugin};
use clock_core::{DiurnalState, PhaseWeights};

/// Uniform payload uploaded each frame to [`diurnal_sky.wgsl`](../src/diurnal_sky.wgsl).
#[derive(ShaderType, Debug, Clone, Copy)]
pub struct DiurnalSkyUniform {
    pub zenith_color: LinearRgba,
    pub horizon_color: LinearRgba,
    pub sun_glow_color: LinearRgba,
    /// `xy` = sun UV, `z` = sun elevation, `w` = daylight factor `[0..1]`.
    pub sun_params: Vec4,
    /// `xy` = moon UV, `z` = moon elevation, `w` = elapsed seconds.
    pub moon_params: Vec4,
    /// `x` = star intensity, `y` = heat shimmer, `z` = cloud density, `w` = celebration boost.
    pub atmosphere: Vec4,
}

/// Reusable Bevy 2D GPU material backed by the custom WGSL diurnal sky & lighting shader.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct DiurnalSkyMaterial {
    #[uniform(0)]
    pub data: DiurnalSkyUniform,
}

impl Default for DiurnalSkyMaterial {
    fn default() -> Self {
        Self {
            data: DiurnalSkyUniform {
                zenith_color: LinearRgba::rgb(0.18, 0.48, 0.86),
                horizon_color: LinearRgba::rgb(0.75, 0.86, 0.94),
                sun_glow_color: LinearRgba::rgb(1.0, 0.84, 0.48),
                sun_params: Vec4::new(0.5, 0.25, 0.8, 1.0),
                moon_params: Vec4::new(0.5, 0.85, -0.8, 0.0),
                atmosphere: Vec4::new(1.0, 0.4, 0.5, 0.0),
            },
        }
    }
}

impl Material2d for DiurnalSkyMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("diurnal_sky.wgsl")).with_source("embedded"),
        )
    }
}

/// 4-phase color palette driving smooth diurnal interpolation for any themed scene.
#[derive(Debug, Clone, Copy)]
pub struct DiurnalSkyPalette {
    pub zenith_morning: [f32; 3],
    pub zenith_day: [f32; 3],
    pub zenith_evening: [f32; 3],
    pub zenith_night: [f32; 3],
    pub horizon_morning: [f32; 3],
    pub horizon_day: [f32; 3],
    pub horizon_evening: [f32; 3],
    pub horizon_night: [f32; 3],
    pub sun_glow_morning: [f32; 3],
    pub sun_glow_day: [f32; 3],
    pub sun_glow_evening: [f32; 3],
    pub star_intensity: f32,
    pub heat_shimmer: f32,
    pub cloud_density: f32,
}

impl DiurnalSkyPalette {
    /// Computes the exact frame uniform for `diurnal` and elapsed time.
    #[allow(clippy::too_many_arguments)]
    pub fn evaluate_uniform(
        &self,
        diurnal: &DiurnalState,
        elapsed_secs: f32,
        celebration_boost: f32,
        sky_width: f32,
        sky_height: f32,
        arc_rx: f32,
        arc_ry: f32,
        horizon_y: f32,
    ) -> DiurnalSkyUniform {
        let w = diurnal.weights;
        let zenith = blend_srgb_to_linear(
            w,
            self.zenith_morning,
            self.zenith_day,
            self.zenith_evening,
            self.zenith_night,
        );
        let horizon = blend_srgb_to_linear(
            w,
            self.horizon_morning,
            self.horizon_day,
            self.horizon_evening,
            self.horizon_night,
        );
        let sun_glow = blend_srgb_to_linear(
            w,
            self.sun_glow_morning,
            self.sun_glow_day,
            self.sun_glow_evening,
            [0.25, 0.30, 0.50],
        );

        let world_to_uv = |wx: f32, wy: f32| -> (f32, f32) {
            let u = 0.5 + wx / sky_width.max(1.0);
            let v = 0.5 - wy / sky_height.max(1.0);
            (u, v)
        };

        let (sun_u, sun_v) = world_to_uv(
            diurnal.sun.azimuth_x * arc_rx,
            horizon_y + diurnal.sun.elevation * arc_ry,
        );
        let (moon_u, moon_v) = world_to_uv(
            diurnal.moon.azimuth_x * arc_rx,
            horizon_y + diurnal.moon.elevation * arc_ry,
        );

        DiurnalSkyUniform {
            zenith_color: zenith,
            horizon_color: horizon,
            sun_glow_color: sun_glow,
            sun_params: Vec4::new(sun_u, sun_v, diurnal.sun.elevation, diurnal.daylight_factor),
            moon_params: Vec4::new(moon_u, moon_v, diurnal.moon.elevation, elapsed_secs),
            atmosphere: Vec4::new(
                self.star_intensity,
                self.heat_shimmer,
                self.cloud_density,
                celebration_boost.clamp(0.0, 1.0),
            ),
        }
    }
}

/// Blends 4 sRGB phase colors by `PhaseWeights` into a Bevy `Color`.
pub fn blend_phase_color(
    w: PhaseWeights,
    morning: [f32; 3],
    day: [f32; 3],
    evening: [f32; 3],
    night: [f32; 3],
) -> Color {
    let r = w.morning * morning[0] + w.day * day[0] + w.evening * evening[0] + w.night * night[0];
    let g = w.morning * morning[1] + w.day * day[1] + w.evening * evening[1] + w.night * night[1];
    let b = w.morning * morning[2] + w.day * day[2] + w.evening * evening[2] + w.night * night[2];
    Color::srgb(r.clamp(0.0, 1.0), g.clamp(0.0, 1.0), b.clamp(0.0, 1.0))
}

fn blend_srgb_to_linear(
    w: PhaseWeights,
    morning: [f32; 3],
    day: [f32; 3],
    evening: [f32; 3],
    night: [f32; 3],
) -> LinearRgba {
    blend_phase_color(w, morning, day, evening, night).to_linear()
}

/// Plugin embedding `diurnal_sky.wgsl` and registering [`DiurnalSkyMaterial`] with Bevy's 2D pipeline.
pub struct DiurnalSkyShaderPlugin;

impl Plugin for DiurnalSkyShaderPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "diurnal_sky.wgsl");
        app.add_plugins(Material2dPlugin::<DiurnalSkyMaterial>::default());
    }
}
