use bevy::asset::{AssetPath, embedded_asset, embedded_path};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dPlugin};

/// Uniform uploaded each frame to [`castle_stone.wgsl`](../src/castle_stone.wgsl).
#[derive(ShaderType, Debug, Clone, Copy, Default)]
pub struct CastleStoneUniform {
    pub lit_stone: LinearRgba,
    pub shade_stone: LinearRgba,
    pub moss_tint: LinearRgba,
    pub torch_glow: LinearRgba,
    /// `x` = azimuth_x, `y` = daylight, `z` = elapsed_secs, `w` = celebration_boost.
    pub params: Vec4,
    /// `x` = block_scale_x, `y` = block_scale_y, `z` = torch_strength, `w` = moss_height.
    pub style: Vec4,
}

/// Custom 2D WGSL material for shaded medieval castle ashlar masonry with moss and torchlight bounce.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct CastleStoneMaterial {
    #[uniform(0)]
    pub data: CastleStoneUniform,
    #[texture(1)]
    #[sampler(2)]
    pub tile: Handle<Image>,
}

impl Default for CastleStoneMaterial {
    fn default() -> Self {
        Self {
            tile: default(),
            data: CastleStoneUniform {
                lit_stone: LinearRgba::rgb(0.66, 0.64, 0.62),
                shade_stone: LinearRgba::rgb(0.32, 0.34, 0.42),
                moss_tint: LinearRgba::rgb(0.24, 0.38, 0.22),
                torch_glow: LinearRgba::rgb(1.0, 0.66, 0.26),
                params: Vec4::new(0.0, 1.0, 0.0, 0.0),
                style: Vec4::new(6.0, 10.0, 0.0, 0.22),
            },
        }
    }
}

impl Material2d for CastleStoneMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("castle_stone.wgsl")).with_source("embedded"),
        )
    }
    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// Uniform uploaded each frame to [`castle_roof.wgsl`](../src/castle_roof.wgsl).
#[derive(ShaderType, Debug, Clone, Copy, Default)]
pub struct CastleRoofUniform {
    pub lit_slate: LinearRgba,
    pub shade_slate: LinearRgba,
    pub glint_color: LinearRgba,
    /// `x` = azimuth_x, `y` = daylight, `z` = elapsed_secs, `w` = celebration_boost.
    pub params: Vec4,
    /// `x` = tile_cols, `y` = tile_rows, `z` = sheen_strength, `w` = tint_shift.
    pub style: Vec4,
}

/// Custom 2D WGSL material for scalloped medieval slate-shingle turret roofs.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct CastleRoofMaterial {
    #[uniform(0)]
    pub data: CastleRoofUniform,
}

impl Default for CastleRoofMaterial {
    fn default() -> Self {
        Self {
            data: CastleRoofUniform {
                lit_slate: LinearRgba::rgb(0.26, 0.34, 0.56),
                shade_slate: LinearRgba::rgb(0.11, 0.14, 0.28),
                glint_color: LinearRgba::rgb(0.84, 0.90, 1.0),
                params: Vec4::new(0.0, 1.0, 0.0, 0.0),
                style: Vec4::new(7.0, 9.0, 0.65, 0.0),
            },
        }
    }
}

impl Material2d for CastleRoofMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("castle_roof.wgsl")).with_source("embedded"),
        )
    }
    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// Uniform uploaded each frame to [`castle_water.wgsl`](../src/castle_water.wgsl).
#[derive(ShaderType, Debug, Clone, Copy, Default)]
pub struct CastleWaterUniform {
    pub shallow_tint: LinearRgba,
    pub deep_tint: LinearRgba,
    pub glint_color: LinearRgba,
    pub torch_reflect: LinearRgba,
    /// `x` = elapsed_secs, `y` = daylight, `z` = light x in world units, `w` = celebration_boost.
    pub params: Vec4,
    /// `x` = night_glow, `y` = mist, `z` = gate anchor, `w` = bridge span.
    pub details: Vec4,
}

/// Custom 2D WGSL material for the reflective medieval castle moat with warm night lantern reflections.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct CastleWaterMaterial {
    #[uniform(0)]
    pub data: CastleWaterUniform,
    #[texture(1)]
    #[sampler(2)]
    pub tile: Handle<Image>,
}

impl Default for CastleWaterMaterial {
    fn default() -> Self {
        Self {
            tile: default(),
            data: CastleWaterUniform {
                shallow_tint: LinearRgba::rgb(0.24, 0.52, 0.68),
                deep_tint: LinearRgba::rgb(0.09, 0.24, 0.42),
                glint_color: LinearRgba::rgb(0.92, 0.96, 1.0),
                torch_reflect: LinearRgba::rgb(1.0, 0.72, 0.30),
                params: Vec4::new(0.0, 1.0, 0.0, 0.0),
                details: Vec4::new(0.0, 0.0, 1.0, 0.0),
            },
        }
    }
}

impl Material2d for CastleWaterMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("castle_water.wgsl")).with_source("embedded"),
        )
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// Indexed scenery with directional light and a separate alpha atlas for foliage.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(crate) struct Detail {
    #[uniform(0)]
    pub tint: LinearRgba,
    #[uniform(0)]
    pub haze: LinearRgba,
    /// Surface, light azimuth, daylight, covered dial radius squared.
    #[uniform(0)]
    pub light: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub tile: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub leaves: Handle<Image>,
    #[uniform(5)]
    pub sky: crate::sky_shader::DiurnalSkyUniform,
}

impl Material2d for Detail {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("castle_detail.wgsl")).with_source("embedded"),
        )
    }
    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// Plugin embedding all custom Medieval Castle WGSL shaders and registering their 2D pipelines.
pub struct CastleShadersPlugin;

impl Plugin for CastleShadersPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "castle_stone.wgsl");
        embedded_asset!(app, "castle_roof.wgsl");
        embedded_asset!(app, "castle_water.wgsl");
        embedded_asset!(app, "castle_detail.wgsl");
        app.add_plugins((
            Material2dPlugin::<Detail>::default(),
            Material2dPlugin::<CastleStoneMaterial>::default(),
            Material2dPlugin::<CastleRoofMaterial>::default(),
            Material2dPlugin::<CastleWaterMaterial>::default(),
        ));
    }
}
