//! Bounded surfaces share one shader. Each draw uses a single uniform branch.
use bevy::asset::{AssetPath, embedded_asset, embedded_path};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dPlugin};

#[derive(ShaderType, Default, Clone, Debug, Copy)]
pub(super) struct Light {
    pub tint: LinearRgba,
    pub sky: LinearRgba,
    /// Time, daylight, sun direction, celebration.
    pub sun: Vec4,
    /// Moon direction, morning, evening, surface index.
    pub air: Vec4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub(super) enum Surface {
    Rock,
    Lake,
    Forest,
    Falls,
    Mist,
}

pub(super) const SURFACES: [Surface; 5] = [
    Surface::Rock,
    Surface::Lake,
    Surface::Forest,
    Surface::Falls,
    Surface::Mist,
];

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct AlpineMaterial {
    #[uniform(0)]
    pub light: Light,
    pub surface: Surface,
}

impl Material2d for AlpineMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("alpine.wgsl")).with_source("embedded"),
        )
    }
    fn alpha_mode(&self) -> AlphaMode2d {
        match self.surface {
            Surface::Falls | Surface::Mist => AlphaMode2d::Blend,
            _ => AlphaMode2d::Opaque,
        }
    }
}

pub(crate) struct AlpineShaders;
impl Plugin for AlpineShaders {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "alpine.wgsl");
        app.add_plugins(Material2dPlugin::<AlpineMaterial>::default());
    }
}
