//! A small repeating relief map shared by forest, stone and steam.
use super::hash;
use bevy::asset::{AssetPath, RenderAssetUsages, embedded_asset, embedded_path};
use bevy::image::{ImageAddressMode, ImageSampler};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dPlugin};

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct Relief {
    #[uniform(0)]
    pub tint: LinearRgba,
    #[uniform(0)]
    pub air: LinearRgba,
    /// Daylight, light azimuth, dawn mist, surface.
    #[uniform(0)]
    pub light: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub tile: Handle<Image>,
}

impl Material2d for Relief {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("relief.wgsl")).with_source("embedded"),
        )
    }
    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

pub(crate) struct RailwayShaders;
impl Plugin for RailwayShaders {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "relief.wgsl");
        app.add_plugins(Material2dPlugin::<Relief>::default());
    }
}

/// Stamp ellipsoidal tree crowns back to front. R/G store vertical/lateral
/// lighting, B varies the colour of a stand and A supplies independent grain.
pub(super) fn canopy() -> Image {
    const N: i32 = 128;
    let mut data = vec![128; (N * N * 4) as usize];
    for i in 0..N * N {
        data[(i * 4 + 3) as usize] = (hash(i) * 255.) as u8;
    }
    for i in 0..384 {
        let x = (hash(i + 21) * N as f32) as i32;
        let y = i / 3;
        let r = 4 + (hash(i + 802) * 5.) as i32;
        let hue = (hash(i + 42) * 255.) as u8;
        for dy in -r..=r {
            for dx in -r..=r {
                let index = ((y + dy).rem_euclid(N) * N + (x + dx).rem_euclid(N)) as usize * 4;
                let grain = data[index + 3] as f32 / 255. - 0.5;
                let q = vec2(dx as f32, dy as f32) / r as f32;
                let depth = 1. - q.length_squared() + 0.46 * grain;
                if depth <= 0. {
                    continue;
                }
                data[index] = (86. + depth * 69. - 74. * q.y + grain * 60.) as u8;
                data[index + 1] = (128. + q.x * 115.) as u8;
                data[index + 2] = hue;
            }
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: N as u32,
            height: N as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::linear();
    let desc = img.sampler.get_or_init_descriptor();
    desc.address_mode_u = ImageAddressMode::Repeat;
    desc.address_mode_v = ImageAddressMode::Repeat;
    img
}
