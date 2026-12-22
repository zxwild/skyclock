use bevy::asset::{AssetPath, embedded_asset, embedded_path};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dPlugin};

/// Uniform uploaded each frame to [`north_pole_aurora.wgsl`](../src/north_pole_aurora.wgsl).
#[derive(ShaderType, Debug, Clone, Copy, Default)]
pub struct NorthPoleAuroraUniform {
    pub aurora_low: LinearRgba,
    pub aurora_mid: LinearRgba,
    pub aurora_high: LinearRgba,
    /// `x` = elapsed_secs, `y` = visibility `[0..1]`, `z` = celebration_boost, `w` = daylight.
    pub params: Vec4,
}

/// Custom 2D WGSL material rendering multi-curtain dancing Aurora Borealis ribbons.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct NorthPoleAuroraMaterial {
    #[uniform(0)]
    pub data: NorthPoleAuroraUniform,
}

impl Default for NorthPoleAuroraMaterial {
    fn default() -> Self {
        Self {
            data: NorthPoleAuroraUniform {
                aurora_low: LinearRgba::rgb(0.16, 0.98, 0.66),
                aurora_mid: LinearRgba::rgb(0.20, 0.78, 0.98),
                aurora_high: LinearRgba::rgb(0.66, 0.36, 0.98),
                params: Vec4::new(0.0, 0.0, 0.0, 1.0),
            },
        }
    }
}

impl Material2d for NorthPoleAuroraMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("north_pole_aurora.wgsl"))
                .with_source("embedded"),
        )
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// Uniform uploaded each frame to [`north_pole_ice.wgsl`](../src/north_pole_ice.wgsl).
#[derive(ShaderType, Debug, Clone, Copy, Default)]
pub struct NorthPoleIceUniform {
    pub lit_ice: LinearRgba,
    pub shade_ice: LinearRgba,
    pub aurora_tint: LinearRgba,
    pub hearth_glow: LinearRgba,
    /// `x` = azimuth_x, `y` = daylight, `z` = elapsed_secs, `w` = celebration_boost.
    pub params: Vec4,
    /// `x` = mode (`0`=iceberg, `1`=igloo blocks), `y` = detail_scale, `z` = aurora_strength, `w` = hearth_strength.
    pub style: Vec4,
}

/// Custom 2D WGSL material for faceted Arctic icebergs and cozy glowing snow-block igloos.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct NorthPoleIceMaterial {
    #[uniform(0)]
    pub data: NorthPoleIceUniform,
}

impl Default for NorthPoleIceMaterial {
    fn default() -> Self {
        Self {
            data: NorthPoleIceUniform {
                lit_ice: LinearRgba::rgb(0.86, 0.96, 1.0),
                shade_ice: LinearRgba::rgb(0.42, 0.66, 0.88),
                aurora_tint: LinearRgba::rgb(0.22, 0.94, 0.72),
                hearth_glow: LinearRgba::rgb(1.0, 0.78, 0.28),
                params: Vec4::new(0.0, 1.0, 0.0, 0.0),
                style: Vec4::new(0.0, 1.0, 0.0, 0.0),
            },
        }
    }
}

impl Material2d for NorthPoleIceMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("north_pole_ice.wgsl"))
                .with_source("embedded"),
        )
    }
}

/// Uniform uploaded each frame to [`north_pole_water.wgsl`](../src/north_pole_water.wgsl).
#[derive(ShaderType, Debug, Clone, Copy, Default)]
pub struct NorthPoleWaterUniform {
    pub shallow_tint: LinearRgba,
    pub deep_tint: LinearRgba,
    pub glint_color: LinearRgba,
    pub aurora_reflect: LinearRgba,
    /// `x` = elapsed_secs, `y` = daylight, `z` = azimuth_x, `w` = celebration_boost.
    pub params: Vec4,
    /// `x` = aurora_strength, `y` = ripple_scale, `z` = unused, `w` = unused.
    pub details: Vec4,
}

/// Custom 2D WGSL material for the reflective Arctic ocean with Sun/Moon glints & Aurora reflection.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct NorthPoleWaterMaterial {
    #[uniform(0)]
    pub data: NorthPoleWaterUniform,
}

impl Default for NorthPoleWaterMaterial {
    fn default() -> Self {
        Self {
            data: NorthPoleWaterUniform {
                shallow_tint: LinearRgba::rgb(0.18, 0.52, 0.78),
                deep_tint: LinearRgba::rgb(0.06, 0.22, 0.44),
                glint_color: LinearRgba::rgb(0.96, 0.98, 1.0),
                aurora_reflect: LinearRgba::rgb(0.22, 0.96, 0.72),
                params: Vec4::new(0.0, 1.0, 0.0, 0.0),
                details: Vec4::new(0.0, 1.0, 0.0, 0.0),
            },
        }
    }
}

impl Material2d for NorthPoleWaterMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("north_pole_water.wgsl"))
                .with_source("embedded"),
        )
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// Uniform uploaded each frame to [`north_pole_snow.wgsl`](../src/north_pole_snow.wgsl).
#[derive(ShaderType, Debug, Clone, Copy, Default)]
pub struct NorthPoleSnowUniform {
    pub lit_snow: LinearRgba,
    pub shade_snow: LinearRgba,
    pub aurora_tint: LinearRgba,
    pub lantern_glow: LinearRgba,
    /// `x` = elapsed_secs, `y` = daylight, `z` = azimuth_x, `w` = celebration_boost.
    pub params: Vec4,
    /// `x` = aurora_strength, `y` = lantern_strength, `z` = drift_scale, `w` = unused.
    pub style: Vec4,
}

/// Custom 2D WGSL material for sparkling wind-swept Arctic snowdrifts & ice shelves.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct NorthPoleSnowMaterial {
    #[uniform(0)]
    pub data: NorthPoleSnowUniform,
}

impl Default for NorthPoleSnowMaterial {
    fn default() -> Self {
        Self {
            data: NorthPoleSnowUniform {
                lit_snow: LinearRgba::rgb(0.96, 0.98, 1.0),
                shade_snow: LinearRgba::rgb(0.72, 0.84, 0.96),
                aurora_tint: LinearRgba::rgb(0.22, 0.94, 0.72),
                lantern_glow: LinearRgba::rgb(1.0, 0.78, 0.30),
                params: Vec4::new(0.0, 1.0, 0.0, 0.0),
                style: Vec4::new(0.0, 0.0, 1.0, 0.0),
            },
        }
    }
}

impl Material2d for NorthPoleSnowMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("north_pole_snow.wgsl"))
                .with_source("embedded"),
        )
    }
}

/// Plugin embedding all custom North Pole WGSL shaders and registering their 2D pipelines.
pub struct NorthPoleShadersPlugin;

impl Plugin for NorthPoleShadersPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "north_pole_aurora.wgsl");
        embedded_asset!(app, "north_pole_ice.wgsl");
        embedded_asset!(app, "north_pole_water.wgsl");
        embedded_asset!(app, "north_pole_snow.wgsl");
        app.add_plugins((
            Material2dPlugin::<NorthPoleAuroraMaterial>::default(),
            Material2dPlugin::<NorthPoleIceMaterial>::default(),
            Material2dPlugin::<NorthPoleWaterMaterial>::default(),
            Material2dPlugin::<NorthPoleSnowMaterial>::default(),
        ));
    }
}
