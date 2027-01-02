//! Launch complex shader.
use bevy::asset::{AssetPath, embedded_asset, embedded_path};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dPlugin};

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct PortMaterial {
    #[uniform(0)]
    pub sky: crate::sky_shader::DiurnalSkyUniform,
    #[uniform(1)]
    pub surface: Vec4,
    #[texture(2)]
    #[sampler(3)]
    pub tile: Handle<Image>,
    /// Ground: tower and control bases for cast shadows. Sky and range:
    /// layer size, vertical center and squared radius hidden by the dial.
    #[uniform(4)]
    pub geometry: Vec4,
}

impl Material2d for PortMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("port.wgsl")).with_source("embedded"),
        )
    }
    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

pub(crate) struct SpaceportShaders;
impl Plugin for SpaceportShaders {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "port.wgsl");
        app.add_plugins(Material2dPlugin::<PortMaterial>::default());
    }
}
