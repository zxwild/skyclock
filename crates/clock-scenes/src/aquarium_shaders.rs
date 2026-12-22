use bevy::asset::{AssetPath, embedded_asset, embedded_path};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dPlugin};

/// Uniform uploaded each frame to [`aquarium_water.wgsl`](../src/aquarium_water.wgsl).
#[derive(ShaderType, Debug, Clone, Copy)]
pub struct AquariumWaterUniform {
    pub shallow_tint: LinearRgba,
    pub deep_tint: LinearRgba,
    pub caustic_color: LinearRgba,
    pub surface_color: LinearRgba,
    /// `x` = elapsed_secs, `y` = daylight, `z` = sun/moon azimuth_x, `w` = celebration_boost.
    pub params: Vec4,
    /// `x` = mist_dim, `y` = surface_v, `z` = caustic_strength, `w` = unused.
    pub details: Vec4,
}

/// Custom 2D WGSL material for crystal-clear aquarium water, meniscus wave, and caustic rays.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct AquariumWaterMaterial {
    #[uniform(0)]
    pub data: AquariumWaterUniform,
}

impl Default for AquariumWaterMaterial {
    fn default() -> Self {
        Self {
            data: AquariumWaterUniform {
                shallow_tint: LinearRgba::rgb(0.18, 0.72, 0.88),
                deep_tint: LinearRgba::rgb(0.06, 0.34, 0.52),
                caustic_color: LinearRgba::rgb(0.84, 0.98, 1.0),
                surface_color: LinearRgba::rgb(0.82, 0.97, 1.0),
                params: Vec4::new(0.0, 1.0, 0.0, 0.0),
                details: Vec4::new(0.0, 0.055, 0.75, 0.0),
            },
        }
    }
}

impl Material2d for AquariumWaterMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("aquarium_water.wgsl")).with_source("embedded"),
        )
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// Uniform uploaded each frame to [`aquarium_sand.wgsl`](../src/aquarium_sand.wgsl).
#[derive(ShaderType, Debug, Clone, Copy)]
pub struct AquariumSandUniform {
    pub lit_sand: LinearRgba,
    pub shade_sand: LinearRgba,
    pub caustic_color: LinearRgba,
    pub haze_color: LinearRgba,
    /// `x` = azimuth_x, `y` = daylight, `z` = elapsed_secs, `w` = celebration_boost.
    pub params: Vec4,
    /// `x` = wave_freq, `y` = wave_phase, `z` = distance_haze, `w` = pearl_glow_strength.
    pub contour: Vec4,
}

/// Custom 2D WGSL material for underwater coral sand with projected animated caustics & pearl bounce.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct AquariumSandMaterial {
    #[uniform(0)]
    pub data: AquariumSandUniform,
}

impl Default for AquariumSandMaterial {
    fn default() -> Self {
        Self {
            data: AquariumSandUniform {
                lit_sand: LinearRgba::rgb(0.90, 0.80, 0.58),
                shade_sand: LinearRgba::rgb(0.46, 0.50, 0.48),
                caustic_color: LinearRgba::rgb(0.84, 0.98, 1.0),
                haze_color: LinearRgba::rgb(0.14, 0.48, 0.62),
                params: Vec4::new(0.0, 1.0, 0.0, 0.0),
                contour: Vec4::new(1.8, 0.4, 0.14, 0.0),
            },
        }
    }
}

impl Material2d for AquariumSandMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("aquarium_sand.wgsl")).with_source("embedded"),
        )
    }
}

/// Uniform uploaded each frame to [`aquarium_coral.wgsl`](../src/aquarium_coral.wgsl).
#[derive(ShaderType, Debug, Clone, Copy)]
pub struct AquariumCoralUniform {
    pub day_color: LinearRgba,
    pub tip_color: LinearRgba,
    pub biolum_color: LinearRgba,
    pub shade_color: LinearRgba,
    /// `x` = daylight, `y` = biolum_strength, `z` = elapsed_secs, `w` = phase.
    pub params: Vec4,
    /// `x` = azimuth_x, `y` = celebration, `z` = wrong_dim, `w` = pore_scale.
    pub style: Vec4,
}

/// Custom 2D WGSL material for shaded porous branching corals with fluorescent night bioluminescence.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct AquariumCoralMaterial {
    #[uniform(0)]
    pub data: AquariumCoralUniform,
}

impl Default for AquariumCoralMaterial {
    fn default() -> Self {
        Self {
            data: AquariumCoralUniform {
                day_color: LinearRgba::rgb(0.94, 0.42, 0.36),
                tip_color: LinearRgba::rgb(1.0, 0.72, 0.46),
                biolum_color: LinearRgba::rgb(1.0, 0.36, 0.64),
                shade_color: LinearRgba::rgb(0.42, 0.16, 0.24),
                params: Vec4::new(1.0, 0.0, 0.0, 0.0),
                style: Vec4::new(0.0, 0.0, 0.0, 1.0),
            },
        }
    }
}

impl Material2d for AquariumCoralMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("aquarium_coral.wgsl")).with_source("embedded"),
        )
    }
}

/// Plugin embedding all custom Aquarium WGSL shaders and registering their 2D render pipelines.
pub struct AquariumShadersPlugin;

impl Plugin for AquariumShadersPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "aquarium_water.wgsl");
        embedded_asset!(app, "aquarium_sand.wgsl");
        embedded_asset!(app, "aquarium_coral.wgsl");
        app.add_plugins((
            Material2dPlugin::<AquariumWaterMaterial>::default(),
            Material2dPlugin::<AquariumSandMaterial>::default(),
            Material2dPlugin::<AquariumCoralMaterial>::default(),
        ));
    }
}
