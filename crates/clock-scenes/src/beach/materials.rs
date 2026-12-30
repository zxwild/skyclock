//! Custom WGSL `Material2d` definitions for the Azure Coast (`beach`) world.
use bevy::asset::{AssetPath, embedded_asset, embedded_path};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dPlugin};

/// Uniform uploaded to `beach_cliff.wgsl`.
#[derive(ShaderType, Default, Clone, Copy, Debug)]
pub struct BeachCliffUniform {
    pub tint: LinearRgba,
    pub haze: LinearRgba,
    pub warm_rim: LinearRgba,
    /// `x` = depth layer, `y` = daylight, `z` = sun_dir, `w` = twilight.
    pub params: Vec4,
    /// `x` = celebration, `y` = haze_strength, `z` = reserved, `w` = animation time.
    pub extra: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug, Default)]
pub struct BeachCliffMaterial {
    #[uniform(0)]
    pub data: BeachCliffUniform,
}

impl Material2d for BeachCliffMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("beach_cliff.wgsl")).with_source("embedded"),
        )
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// Uniform uploaded to `beach_water.wgsl`.
#[derive(ShaderType, Default, Clone, Copy, Debug)]
pub struct BeachWaterUniform {
    pub sky_zenith: LinearRgba,
    pub sky_horizon: LinearRgba,
    pub deep_water: LinearRgba,
    pub shallow_water: LinearRgba,
    pub seabed_color: LinearRgba,
    pub glint_color: LinearRgba,
    pub foam_color: LinearRgba,
    /// `x` = elapsed_secs, `y` = daylight, `z` = light_x, `w` = boat waterline.
    pub params: Vec4,
    /// `x` = viewport half-width, `y` = village_glow, `z` = celebration, `w` = correction wave.
    pub extra: Vec4,
    /// Lighthouse and boat in world coordinates, boat scale and squared dial mask radius.
    pub coast: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug, Default)]
pub struct BeachWaterMaterial {
    #[uniform(0)]
    pub data: BeachWaterUniform,
    #[texture(1)]
    #[sampler(2)]
    pub flow: Handle<Image>,
}

impl Material2d for BeachWaterMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("beach_water.wgsl")).with_source("embedded"),
        )
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// Uniform uploaded to `beach_sand.wgsl`.
#[derive(ShaderType, Default, Clone, Copy, Debug)]
pub struct BeachSandUniform {
    pub dry_sand: LinearRgba,
    pub wet_sand: LinearRgba,
    pub sky_reflect: LinearRgba,
    pub shadow_tint: LinearRgba,
    /// `x` = elapsed_secs, `y` = daylight, `z` = light_x, `w` = viewport half-width.
    pub params: Vec4,
    /// `x` = twilight, `y` = celebration, `z` = squared dial mask radius, `w` = reserved.
    pub extra: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug, Default)]
pub struct BeachSandMaterial {
    #[uniform(0)]
    pub data: BeachSandUniform,
}

impl Material2d for BeachSandMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("beach_sand.wgsl")).with_source("embedded"),
        )
    }
}

/// Uniform uploaded to `beach_foliage.wgsl`.
#[derive(ShaderType, Default, Clone, Copy, Debug)]
pub struct BeachFoliageUniform {
    pub tint: LinearRgba,
    pub sunlit_rim: LinearRgba,
    /// `x` = elapsed_secs, `y` = daylight, `z` = twilight, `w` = celebration.
    pub params: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug, Default)]
pub struct BeachFoliageMaterial {
    #[uniform(0)]
    pub data: BeachFoliageUniform,
}

impl Material2d for BeachFoliageMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("beach_foliage.wgsl")).with_source("embedded"),
        )
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// Registers all embedded WGSL shaders and `Material2d` plugins for the Beach scene.
pub(crate) struct BeachShaders;

impl Plugin for BeachShaders {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "beach_cliff.wgsl");
        embedded_asset!(app, "beach_water.wgsl");
        embedded_asset!(app, "beach_sand.wgsl");
        embedded_asset!(app, "beach_foliage.wgsl");
        app.add_plugins((
            Material2dPlugin::<BeachCliffMaterial>::default(),
            Material2dPlugin::<BeachWaterMaterial>::default(),
            Material2dPlugin::<BeachSandMaterial>::default(),
            Material2dPlugin::<BeachFoliageMaterial>::default(),
        ));
    }
}
