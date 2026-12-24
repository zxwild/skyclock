use bevy::asset::{AssetPath, embedded_asset, embedded_path};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dPlugin};

/// Uniform uploaded each frame to [`desert_moon.wgsl`](../src/desert_moon.wgsl).
#[derive(ShaderType, Debug, Clone, Copy)]
pub struct DesertMoonUniform {
    pub base_color: LinearRgba,
    pub halo_color: LinearRgba,
    /// `x` = opacity `[0..1]`, `y` = elapsed seconds, `z` = daylight factor, `w` = celebration boost.
    pub params: Vec4,
}

/// Custom 2D WGSL material rendering a cratered crescent with silvery atmospheric halo.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct DesertMoonMaterial {
    #[uniform(0)]
    pub data: DesertMoonUniform,
}

impl Default for DesertMoonMaterial {
    fn default() -> Self {
        Self {
            data: DesertMoonUniform {
                base_color: LinearRgba::rgb(0.95, 0.94, 0.86),
                halo_color: LinearRgba::rgb(0.68, 0.80, 1.0),
                params: Vec4::new(1.0, 0.0, 0.0, 0.0),
            },
        }
    }
}

impl Material2d for DesertMoonMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("desert_moon.wgsl")).with_source("embedded"),
        )
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// Uniform uploaded each frame to [`desert_pyramid.wgsl`](../src/desert_pyramid.wgsl).
#[derive(ShaderType, Debug, Clone, Copy, PartialEq)]
pub struct DesertPyramidUniform {
    pub lit_color: LinearRgba,
    pub shade_color: LinearRgba,
    pub haze_color: LinearRgba,
    /// `x` = face_lit `[0..1]`, `y` = is_left_face (`1.0`/`0.0`), `z` = daylight `[0..1]`, `w` = light azimuth.
    pub lighting: Vec4,
    /// `x` = limestone courses, `y` = aerial_haze `[0..1]`, `z` = celebration_boost, `w` = sand_haze_dim.
    pub details: Vec4,
}

/// Custom 2D WGSL material for limestone masonry pyramid faces with eroded joints and dust haze.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct DesertPyramidMaterial {
    #[uniform(0)]
    pub data: DesertPyramidUniform,
}

impl Default for DesertPyramidMaterial {
    fn default() -> Self {
        Self {
            data: DesertPyramidUniform {
                lit_color: LinearRgba::rgb(0.92, 0.72, 0.42),
                shade_color: LinearRgba::rgb(0.52, 0.36, 0.24),
                haze_color: LinearRgba::rgb(0.92, 0.82, 0.62),
                lighting: Vec4::new(0.75, 1.0, 1.0, 0.0),
                details: Vec4::new(22.0, 0.20, 0.0, 0.0),
            },
        }
    }
}

impl Material2d for DesertPyramidMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("desert_pyramid.wgsl")).with_source("embedded"),
        )
    }
}

/// Uniform uploaded each frame to [`desert_dune.wgsl`](../src/desert_dune.wgsl).
#[derive(ShaderType, Debug, Clone, Copy)]
pub struct DesertDuneUniform {
    pub sunlit_color: LinearRgba,
    pub shadow_color: LinearRgba,
    pub crest_rim_color: LinearRgba,
    pub haze_color: LinearRgba,
    /// `x` = light azimuth, `y` = daylight, `z` = elapsed_secs, `w` = light elevation.
    pub params: Vec4,
    /// `x` = ridge_freq, `y` = ridge_phase, `z` = distance_haze, `w` = sand_mist_dim.
    pub contour: Vec4,
    /// `x` = morning weight, `y` = evening weight, `z` = celebration_boost, `w` = layer_depth.
    pub accent: Vec4,
}

/// Custom 2D WGSL material for wind-rippled sculpted dunes with colored leeward shadows.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct DesertDuneMaterial {
    #[uniform(0)]
    pub data: DesertDuneUniform,
}

impl Default for DesertDuneMaterial {
    fn default() -> Self {
        Self {
            data: DesertDuneUniform {
                sunlit_color: LinearRgba::rgb(0.94, 0.72, 0.36),
                shadow_color: LinearRgba::rgb(0.46, 0.36, 0.48),
                crest_rim_color: LinearRgba::rgb(1.0, 0.90, 0.64),
                haze_color: LinearRgba::rgb(0.94, 0.84, 0.64),
                params: Vec4::new(0.0, 1.0, 0.0, 0.0),
                contour: Vec4::new(1.3, 0.5, 0.15, 0.0),
                accent: Vec4::new(0.60, 0.0, 0.0, 0.0),
            },
        }
    }
}

impl Material2d for DesertDuneMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("desert_dune.wgsl")).with_source("embedded"),
        )
    }
}

/// Uniform uploaded each frame to [`desert_water.wgsl`](../src/desert_water.wgsl).
#[derive(ShaderType, Debug, Clone, Copy)]
pub struct DesertWaterUniform {
    pub sky_zenith: LinearRgba,
    pub sky_horizon: LinearRgba,
    /// Oasis village center and horizontal scale in UV, then sunset weight and night light.
    /// A zero scale selects the woodland spring.
    pub shore: Vec4,
    pub deep_water: LinearRgba,
    pub glint_color: LinearRgba,
    /// `x` = elapsed_secs, `y` = daylight, `z` = active_celestial_u `[0..1]`, `w` = torch_glow `[0..1]`.
    pub params: Vec4,
}

/// Custom 2D WGSL material for shimmering desert oasis water reflecting sky, sun/moon, and torches.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct DesertWaterMaterial {
    #[uniform(0)]
    pub data: DesertWaterUniform,
}

impl Default for DesertWaterMaterial {
    fn default() -> Self {
        Self {
            data: DesertWaterUniform {
                sky_zenith: LinearRgba::rgb(0.16, 0.52, 0.88),
                sky_horizon: LinearRgba::rgb(0.94, 0.86, 0.64),
                shore: Vec4::ZERO,
                deep_water: LinearRgba::rgb(0.08, 0.44, 0.54),
                glint_color: LinearRgba::rgb(1.0, 0.94, 0.68),
                params: Vec4::new(0.0, 1.0, 0.5, 0.0),
            },
        }
    }
}

impl Material2d for DesertWaterMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("desert_water.wgsl")).with_source("embedded"),
        )
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// Material shared by all painted props, with a separate haze pass for the escarpment.
#[derive(ShaderType, Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct DesertReliefUniform {
    pub tint: LinearRgba,
    pub haze: LinearRgba,
    /// Distant rock flag, daylight, twilight and blowing sand.
    pub params: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default)]
pub(super) struct DesertReliefMaterial {
    #[uniform(0)]
    pub data: DesertReliefUniform,
}

impl Material2d for DesertReliefMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("desert_relief.wgsl")).with_source("embedded"),
        )
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// Plugin embedding all custom Desert WGSL shaders and registering their 2D render pipelines.
pub struct DesertShadersPlugin;

impl Plugin for DesertShadersPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "desert_moon.wgsl");
        embedded_asset!(app, "desert_pyramid.wgsl");
        embedded_asset!(app, "desert_dune.wgsl");
        embedded_asset!(app, "desert_water.wgsl");
        embedded_asset!(app, "desert_relief.wgsl");
        app.add_plugins((
            Material2dPlugin::<DesertMoonMaterial>::default(),
            Material2dPlugin::<DesertPyramidMaterial>::default(),
            Material2dPlugin::<DesertDuneMaterial>::default(),
            Material2dPlugin::<DesertWaterMaterial>::default(),
            Material2dPlugin::<DesertReliefMaterial>::default(),
        ));
    }
}
