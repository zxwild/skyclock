use bevy::asset::{AssetPath, embedded_asset, embedded_path};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dPlugin};

/// Uniform uploaded each frame to [`forest_bark.wgsl`](../src/forest_bark.wgsl).
#[derive(ShaderType, Debug, Clone, Copy)]
pub struct ForestBarkUniform {
    pub bark_lit: LinearRgba,
    pub bark_shade: LinearRgba,
    pub moss_color: LinearRgba,
    pub rim_color: LinearRgba,
    /// `x` = sun_azimuth, `y` = daylight, `z` = elapsed_secs, `w` = side_sign (`-1.0` left, `+1.0` right).
    pub params: Vec4,
    /// `x` = moss_density, `y` = lantern_glow, `z` = lantern_v, `w` = mist_dim.
    pub details: Vec4,
}

/// Custom 2D WGSL material for ancient oak bark with furrowed fissures, moss, and diurnal rim lighting.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct ForestBarkMaterial {
    #[uniform(0)]
    pub data: ForestBarkUniform,
}

impl Default for ForestBarkMaterial {
    fn default() -> Self {
        Self {
            data: ForestBarkUniform {
                bark_lit: LinearRgba::rgb(0.42, 0.28, 0.18),
                bark_shade: LinearRgba::rgb(0.14, 0.10, 0.08),
                moss_color: LinearRgba::rgb(0.18, 0.52, 0.24),
                rim_color: LinearRgba::rgb(0.95, 0.84, 0.56),
                params: Vec4::new(0.0, 1.0, 0.0, -1.0),
                details: Vec4::new(0.65, 0.0, 0.42, 0.0),
            },
        }
    }
}

impl Material2d for ForestBarkMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("forest_bark.wgsl")).with_source("embedded"),
        )
    }
}

/// Uniform uploaded each frame to [`forest_glade.wgsl`](../src/forest_glade.wgsl).
#[derive(ShaderType, Debug, Clone, Copy)]
pub struct ForestGladeUniform {
    pub lit_moss: LinearRgba,
    pub deep_moss: LinearRgba,
    pub crest_rim: LinearRgba,
    pub mist_color: LinearRgba,
    /// `x` = sun_azimuth, `y` = daylight, `z` = elapsed_secs, `w` = dew_shimmer.
    pub params: Vec4,
    /// `x` = wave_freq, `y` = wave_phase, `z` = distance_haze, `w` = biolum_strength.
    pub contour: Vec4,
    /// `x` = celebration_boost, `y` = wrong_dim, `z` = glow_u_left, `w` = glow_u_right.
    pub accent: Vec4,
}

/// Custom 2D WGSL material for mossy rolling woodland glade contours with dappled light and night glow pools.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct ForestGladeMaterial {
    #[uniform(0)]
    pub data: ForestGladeUniform,
}

impl Default for ForestGladeMaterial {
    fn default() -> Self {
        Self {
            data: ForestGladeUniform {
                lit_moss: LinearRgba::rgb(0.24, 0.54, 0.26),
                deep_moss: LinearRgba::rgb(0.09, 0.26, 0.16),
                crest_rim: LinearRgba::rgb(0.56, 0.84, 0.42),
                mist_color: LinearRgba::rgb(0.76, 0.90, 0.84),
                params: Vec4::new(0.0, 1.0, 0.0, 0.3),
                contour: Vec4::new(1.6, 0.3, 0.14, 0.0),
                accent: Vec4::new(0.0, 0.0, 0.38, 0.62),
            },
        }
    }
}

impl Material2d for ForestGladeMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("forest_glade.wgsl")).with_source("embedded"),
        )
    }
}

/// Uniform uploaded each frame to [`forest_mist.wgsl`](../src/forest_mist.wgsl).
#[derive(ShaderType, Debug, Clone, Copy)]
pub struct ForestMistUniform {
    pub mist_color: LinearRgba,
    pub accent_color: LinearRgba,
    /// `x` = elapsed_secs, `y` = opacity, `z` = drift_speed, `w` = seed_offset.
    pub params: Vec4,
}

/// Custom 2D WGSL material for curling fBm dawn/twilight woodland mist with soft alpha feathering.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct ForestMistMaterial {
    #[uniform(0)]
    pub data: ForestMistUniform,
}

impl Default for ForestMistMaterial {
    fn default() -> Self {
        Self {
            data: ForestMistUniform {
                mist_color: LinearRgba::rgb(0.92, 0.95, 0.98),
                accent_color: LinearRgba::rgb(1.0, 0.88, 0.72),
                params: Vec4::new(0.0, 0.35, 0.32, 0.0),
            },
        }
    }
}

impl Material2d for ForestMistMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("forest_mist.wgsl")).with_source("embedded"),
        )
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// Uniform uploaded each frame to [`forest_mushroom.wgsl`](../src/forest_mushroom.wgsl).
#[derive(ShaderType, Debug, Clone, Copy)]
pub struct ForestMushroomUniform {
    pub day_cap_color: LinearRgba,
    pub spot_color: LinearRgba,
    pub biolum_color: LinearRgba,
    pub gill_color: LinearRgba,
    /// `x` = daylight, `y` = biolum_strength, `z` = elapsed_secs, `w` = phase_offset.
    pub params: Vec4,
    /// `x` = sun_azimuth, `y` = spot_pattern (`0.0` speckles, `1.0` polka dots), `z` = celebration, `w` = wrong_dim.
    pub style: Vec4,
}

/// Custom 2D WGSL material for shaded fairytale mushroom caps with pulsing night bioluminescence.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct ForestMushroomMaterial {
    #[uniform(0)]
    pub data: ForestMushroomUniform,
}

impl Default for ForestMushroomMaterial {
    fn default() -> Self {
        Self {
            data: ForestMushroomUniform {
                day_cap_color: LinearRgba::rgb(0.86, 0.24, 0.22),
                spot_color: LinearRgba::rgb(0.99, 0.95, 0.86),
                biolum_color: LinearRgba::rgb(0.24, 0.96, 0.78),
                gill_color: LinearRgba::rgb(0.94, 0.84, 0.66),
                params: Vec4::new(1.0, 0.0, 0.0, 0.0),
                style: Vec4::new(0.0, 1.0, 0.0, 0.0),
            },
        }
    }
}

impl Material2d for ForestMushroomMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("forest_mushroom.wgsl"))
                .with_source("embedded"),
        )
    }
}

/// Plugin embedding all custom Fairy Forest WGSL shaders and registering their 2D render pipelines.
pub struct ForestShadersPlugin;

impl Plugin for ForestShadersPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "forest_bark.wgsl");
        embedded_asset!(app, "forest_glade.wgsl");
        embedded_asset!(app, "forest_mist.wgsl");
        embedded_asset!(app, "forest_mushroom.wgsl");
        app.add_plugins((
            Material2dPlugin::<ForestBarkMaterial>::default(),
            Material2dPlugin::<ForestGladeMaterial>::default(),
            Material2dPlugin::<ForestMistMaterial>::default(),
            Material2dPlugin::<ForestMushroomMaterial>::default(),
        ));
    }
}
