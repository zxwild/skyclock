//! One cached field supplies snow relief, fine grain, wavelets and aurora rays.
use crate::art::hash;
use bevy::asset::{AssetPath, RenderAssetUsages, embedded_asset, embedded_path};
use bevy::image::{ImageAddressMode, ImageSampler};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dPlugin};

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(crate) struct PolarMaterial {
    #[uniform(0)]
    pub tint: LinearRgba,
    #[uniform(0)]
    pub air: LinearRgba,
    #[uniform(0)]
    pub sky: LinearRgba,
    /// Daylight, light azimuth, elapsed seconds and surface index.
    #[uniform(0)]
    pub light: Vec4,
    /// Aurora intensity, crest position, celebration envelope and light position.
    #[uniform(0)]
    pub wave: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub tile: Handle<Image>,
}

impl Material2d for PolarMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("north_pole.wgsl")).with_source("embedded"),
        )
    }
    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

pub(crate) struct NorthPoleShadersPlugin;
impl Plugin for NorthPoleShadersPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "north_pole.wgsl");
        app.add_plugins(Material2dPlugin::<PolarMaterial>::default());
    }
}

/// Tileable value noise, evaluated only on the first visit.
fn octave(x: f32, y: f32, n: i32) -> f32 {
    let u = x * n as f32;
    let v = y * n as f32;
    let h = |i, j| hash((u as i32 + i) % n + (v as i32 + j) % n * n + n * 83);
    let smooth = |t: f32| t * t * (3. - 2. * t);
    let a = smooth(u.fract());
    h(0, 0)
        .lerp(h(1, 0), a)
        .lerp(h(0, 1).lerp(h(1, 1), a), smooth(v.fract()))
}

pub(crate) fn frost() -> Image {
    const N: i32 = 256;
    let mut data = Vec::with_capacity((N * N * 4) as usize);
    for j in 0..N {
        for i in 0..N {
            let x = i as f32 / N as f32;
            let y = j as f32 / N as f32;
            let n = |k| octave(x, y, k);
            let drift = 0.46 * n(4) + 0.3 * n(8) + 0.16 * n(16) + 0.08 * n(32);
            let ray = 0.52 * octave(x, 0., 16) + 0.27 * octave(x, 0., 64) + 0.21 * hash(i);
            let ripple = 0.65 * n(32) + 0.35 * n(64);
            data.extend([drift, ray, ripple, hash(j * N + i)].map(|v| (255. * v) as u8));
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
