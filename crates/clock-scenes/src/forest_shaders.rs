//! The forest shares one pipeline, a periodic noise tile and a botanical atlas.
use crate::sky_shader::DiurnalSkyUniform;
use bevy::asset::{AssetPath, embedded_asset, embedded_path};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dPlugin};

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct ForestMaterial {
    #[uniform(0)]
    pub sky: DiurnalSkyUniform,
    /// Surface index, half viewport width, spring x and local scale.
    #[uniform(1)]
    pub scene: Vec4,
    #[texture(2)]
    #[sampler(3)]
    pub tile: Handle<Image>,
    #[uniform(4)]
    pub light: Vec4,
    #[texture(5)]
    #[sampler(6)]
    pub plants: Handle<Image>,
    /// Leaf contact position, ripple age and celebration intensity.
    #[uniform(7)]
    pub ripple: Vec4,
    /// Squared occlusion radius and precomputed linear woodland light.
    #[uniform(8)]
    pub cover: Vec4,
}

impl Material2d for ForestMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("forest.wgsl")).with_source("embedded"),
        )
    }
    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

pub struct ForestShadersPlugin;

impl Plugin for ForestShadersPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "forest.wgsl");
        app.add_plugins(Material2dPlugin::<ForestMaterial>::default());
    }
}
