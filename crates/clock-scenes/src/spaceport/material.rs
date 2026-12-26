//! Packed periodic cloud and grain textures for the launch complex.
use super::hash;
use bevy::asset::{AssetPath, RenderAssetUsages, embedded_asset, embedded_path};
use bevy::image::{ImageAddressMode, ImageSampler};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat};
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

pub(super) fn atmosphere() -> Image {
    const N: i32 = 256;
    let mut pixels = Vec::with_capacity((N * N * 2) as usize);
    for y in 0..N {
        for x in 0..N {
            let mut value = 0.;
            for (octave, weight) in [0.48, 0.25, 0.14, 0.08, 0.05].into_iter().enumerate() {
                let cells = 8 << octave;
                let p = vec2(x as f32, y as f32) * cells as f32 / N as f32;
                let q = p.as_ivec2();
                let f = p.fract();
                let t = f * f * (3. - 2. * f);
                let row = |j: i32| {
                    let sample = |i: i32| {
                        hash((q.x + i) % cells + (q.y + j) % cells * N + octave as i32 * N * N)
                    };
                    sample(0).lerp(sample(1), t.x)
                };
                value += weight * row(0).lerp(row(1), t.y);
            }
            pixels.extend([(value * 255.) as u8, (hash(x + y * N) * 255.) as u8]);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: N as u32,
            height: N as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rg8Unorm,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::linear();
    let sampler = image.sampler.get_or_init_descriptor();
    sampler.address_mode_u = ImageAddressMode::Repeat;
    sampler.address_mode_v = ImageAddressMode::Repeat;
    image
}
