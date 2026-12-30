use bevy::asset::{AssetPath, embedded_asset, embedded_path};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dPlugin};

/// Uniform uploaded each frame to [`sky_harbor_balloon.wgsl`](../src/sky_harbor_balloon.wgsl).
#[derive(ShaderType, Debug, Clone, Copy, Default)]
pub struct SkyBalloonUniform {
    pub primary_color: LinearRgba,
    pub secondary_color: LinearRgba,
    pub accent_color: LinearRgba,
    pub burner_color: LinearRgba,
    /// `x` = azimuth_x, `y` = daylight, `z` = elapsed_secs, `w` = celebration_boost.
    pub params: Vec4,
    /// `x` = pattern_mode (`0`=stripes, `1`=chevron, `2`=patchwork, `3`=airship),
    /// `y` = stripe_count, `z` = burner_strength, `w` = phase.
    pub style: Vec4,
}

/// Custom 2D WGSL material for silk hot-air balloon domes and airship hulls with night burner glow.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct SkyBalloonMaterial {
    #[uniform(0)]
    pub data: SkyBalloonUniform,
}

impl Default for SkyBalloonMaterial {
    fn default() -> Self {
        Self {
            data: SkyBalloonUniform {
                primary_color: LinearRgba::rgb(0.95, 0.34, 0.30),
                secondary_color: LinearRgba::rgb(1.0, 0.88, 0.36),
                accent_color: LinearRgba::rgb(0.96, 0.78, 0.30),
                burner_color: LinearRgba::rgb(1.0, 0.74, 0.24),
                params: Vec4::new(0.0, 1.0, 0.0, 0.0),
                style: Vec4::new(0.0, 6.0, 0.0, 0.0),
            },
        }
    }
}

impl Material2d for SkyBalloonMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("sky_harbor_balloon.wgsl"))
                .with_source("embedded"),
        )
    }
    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// Uniform uploaded each frame to [`sky_harbor_cloud.wgsl`](../src/sky_harbor_cloud.wgsl).
#[derive(ShaderType, Debug, Clone, Copy, Default)]
pub struct SkyCloudUniform {
    pub lit_top: LinearRgba,
    pub shade_mid: LinearRgba,
    pub underbelly_tint: LinearRgba,
    /// `x` = elapsed_secs, `y` = daylight, `z` = azimuth_x, `w` = celebration_boost.
    pub params: Vec4,
    /// `x` = dial mask radius squared, `y` = haze, `z` = reserved, `w` = opacity.
    pub style: Vec4,
}

/// Custom 2D WGSL material for volumetric cumulus clouds and the lower cloud sea.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct SkyCloudMaterial {
    #[uniform(0)]
    pub data: SkyCloudUniform,
    #[texture(1)]
    #[sampler(2)]
    pub relief: Handle<Image>,
}

impl Default for SkyCloudMaterial {
    fn default() -> Self {
        Self {
            relief: default(),
            data: SkyCloudUniform {
                lit_top: LinearRgba::rgb(0.99, 0.99, 1.0),
                shade_mid: LinearRgba::rgb(0.84, 0.90, 0.98),
                underbelly_tint: LinearRgba::rgb(0.96, 0.88, 0.84),
                params: Vec4::new(0.0, 1.0, 0.0, 0.0),
                style: Vec4::new(0.08, 0.0, 1.0, 0.94),
            },
        }
    }
}

impl Material2d for SkyCloudMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("sky_harbor_cloud.wgsl"))
                .with_source("embedded"),
        )
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// Uniform uploaded each frame to [`sky_harbor_island.wgsl`](../src/sky_harbor_island.wgsl).
#[derive(ShaderType, Debug, Clone, Copy, Default)]
pub struct SkyIslandUniform {
    pub lit_color: LinearRgba,
    pub shade_color: LinearRgba,
    pub accent_color: LinearRgba,
    pub lantern_glow: LinearRgba,
    /// `x` = azimuth_x, `y` = daylight, `z` = elapsed_secs, `w` = celebration_boost.
    pub params: Vec4,
    /// `x` = surface index (see Sky Harbor’s Surface enum),
    /// `y` = distance haze, `z` = lantern strength, `w` = flame opacity.
    pub style: Vec4,
}

/// Custom 2D WGSL material for floating sky-island cliffs and wooden airship docks.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct SkyIslandMaterial {
    #[uniform(0)]
    pub data: SkyIslandUniform,
}

impl Default for SkyIslandMaterial {
    fn default() -> Self {
        Self {
            data: SkyIslandUniform {
                lit_color: LinearRgba::rgb(0.76, 0.62, 0.48),
                shade_color: LinearRgba::rgb(0.38, 0.30, 0.34),
                accent_color: LinearRgba::rgb(0.32, 0.66, 0.34),
                lantern_glow: LinearRgba::rgb(1.0, 0.78, 0.32),
                params: Vec4::new(0.0, 1.0, 0.0, 0.0),
                style: Vec4::new(0.0, 1.0, 0.0, 0.65),
            },
        }
    }
}

impl Material2d for SkyIslandMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("sky_harbor_island.wgsl"))
                .with_source("embedded"),
        )
    }
    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// Plugin embedding all custom Sky Harbor WGSL shaders and registering their 2D pipelines.
pub struct SkyHarborShadersPlugin;

impl Plugin for SkyHarborShadersPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "sky_harbor_balloon.wgsl");
        embedded_asset!(app, "sky_harbor_cloud.wgsl");
        embedded_asset!(app, "sky_harbor_island.wgsl");
        app.add_plugins((
            Material2dPlugin::<SkyBalloonMaterial>::default(),
            Material2dPlugin::<SkyCloudMaterial>::default(),
            Material2dPlugin::<SkyIslandMaterial>::default(),
        ));
    }
}
