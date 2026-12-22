//! A single lighting model shared by the five small, geometry-bounded jungle materials.
use bevy::asset::{AssetPath, embedded_asset, embedded_path};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dPlugin};

#[derive(ShaderType, Debug, Clone, Copy, Default)]
pub struct MayaLight {
    pub tint: LinearRgba,
    pub horizon: LinearRgba,
    /// Time, daylight, horizontal solar direction, celebration intensity.
    pub sun: Vec4,
    /// Horizontal lunar direction, mist opacity, dawn weight, dusk weight.
    pub air: Vec4,
}

macro_rules! material {
    ($name:ident, $shader:literal, $mode:ident) => {
        #[derive(Asset, TypePath, AsBindGroup, Default, Clone, Debug)]
        pub struct $name {
            #[uniform(0)]
            pub light: MayaLight,
        }
        impl Material2d for $name {
            fn fragment_shader() -> ShaderRef {
                ShaderRef::Path(
                    AssetPath::from_path_buf(embedded_path!($shader)).with_source("embedded"),
                )
            }
            fn alpha_mode(&self) -> AlphaMode2d {
                AlphaMode2d::$mode
            }
        }
    };
}
material!(MayaTempleMaterial, "maya_temple.wgsl", Opaque);
material!(MayaWaterMaterial, "maya_water.wgsl", Opaque);
material!(MayaWaterfallMaterial, "maya_waterfall.wgsl", Blend);
material!(MayaFoliageMaterial, "maya_foliage.wgsl", Opaque);
material!(MayaMistMaterial, "maya_mist.wgsl", Blend);

pub struct MayaShadersPlugin;

impl Plugin for MayaShadersPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "maya_temple.wgsl");
        embedded_asset!(app, "maya_water.wgsl");
        embedded_asset!(app, "maya_waterfall.wgsl");
        embedded_asset!(app, "maya_foliage.wgsl");
        embedded_asset!(app, "maya_mist.wgsl");
        app.add_plugins((
            Material2dPlugin::<MayaTempleMaterial>::default(),
            Material2dPlugin::<MayaWaterMaterial>::default(),
            Material2dPlugin::<MayaWaterfallMaterial>::default(),
            Material2dPlugin::<MayaFoliageMaterial>::default(),
            Material2dPlugin::<MayaMistMaterial>::default(),
        ));
    }
}
