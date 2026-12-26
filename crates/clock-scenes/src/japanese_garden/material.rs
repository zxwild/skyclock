//! Reuse the same brushes and atmosphere across the individual garden layers.
use super::hash;
use bevy::asset::{AssetPath, RenderAssetUsages, embedded_asset, embedded_path};
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dPlugin};

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct GardenMaterial {
    #[uniform(0)]
    pub sky: crate::sky_shader::DiurnalSkyUniform,
    #[uniform(1)]
    pub surface: Vec4,
    #[uniform(4)]
    pub light: Vec4,
    #[texture(5)]
    #[sampler(6)]
    pub foliage: Handle<Image>,
    #[uniform(7)]
    pub banks: Vec4,
    #[uniform(8)]
    pub ripple: Vec4,
    #[texture(2)]
    #[sampler(3)]
    pub tile: Handle<Image>,
}

impl Material2d for GardenMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("garden.wgsl")).with_source("embedded"),
        )
    }
    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

pub(crate) struct GardenShaders;
impl Plugin for GardenShaders {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "garden.wgsl");
        app.add_plugins(Material2dPlugin::<GardenMaterial>::default());
    }
}

/// Four monochrome brushes: cherry blossom, broadleaf, pine bough and distant cedar.
/// Overlapping dabs keep the edges irregular even on the nearest branches.
pub(super) fn brushes() -> Image {
    const W: usize = 256;
    let mut pixels = vec![0u8; W * W * 2];
    for cell in 0..4 {
        let mut dab = |p: Vec2, r: Vec2, light: f32| {
            let p = p + Vec2::splat(64.);
            let lo = (p - r).floor().max(Vec2::splat(2.)).as_uvec2();
            let hi = (p + r).ceil().min(Vec2::splat(126.)).as_uvec2();
            for y in lo.y..hi.y {
                for x in lo.x..hi.x {
                    let d = (vec2(x as f32 + 0.5, y as f32 + 0.5) - p) / r;
                    if d.length_squared() < 1. {
                        let k = 2
                            * (x as usize + (cell % 2) * 128 + (y as usize + (cell / 2) * 128) * W);
                        pixels[k] = (255. * light * (1. - 0.15 * d.y)) as u8;
                        pixels[k + 1] = 255;
                    }
                }
            }
        };
        if cell == 3 {
            for i in 0..120 {
                let t = i as f32 / 120.;
                let y = 58. - 116. * t;
                let w = 3. + (0.4 + 0.6 * hash(i)) * (1. - t) * 54.;
                dab(vec2(0., y), vec2(2., 4.), 0.32);
                for k in 0..28 {
                    let x = hash(i * 37 + k) * 2. - 1.;
                    dab(
                        vec2(x * w, y + x.abs() * 9.),
                        vec2(1.9, 3.),
                        0.25 + 0.6 * hash(93 + i * 47 + k),
                    );
                }
            }
            continue;
        }
        let pine = cell == 2;
        let blossom = cell == 0;
        for j in 0..54 {
            let center = Vec2::from_angle(j as f32 * 2.4)
                * vec2(44., if pine { 26. } else { 40. })
                * hash(j + 673).sqrt();
            let shade = 0.27 - 0.003 * center.y + 0.23 * hash(j * 33 + 8);
            for i in 0..70 {
                let id = 100 * j + i;
                let offset =
                    Vec2::from_angle(hash(id + 24) * std::f32::consts::TAU) * hash(id + 127).sqrt();
                let p = center + offset * vec2(17., if pine { 9. } else { 17. });
                let bright = shade * (1.15 - 0.55 * offset.y + 0.65 * (hash(id) - 0.5));
                if blossom {
                    dab(p, Vec2::splat(2.8), bright + 0.17);
                    if i % 5 == 0 {
                        for k in 0..5 {
                            dab(
                                p + Vec2::from_angle(k as f32 * 1.257) * 2.6,
                                Vec2::splat(1.8),
                                bright + 0.39,
                            );
                        }
                        dab(p, Vec2::splat(1.25), 0.19);
                    }
                } else if pine {
                    for k in 0..5 {
                        dab(p + offset * k as f32, Vec2::splat(0.96), bright);
                    }
                } else {
                    dab(p, vec2(2.7, 1.6), bright);
                }
            }
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: W as u32,
            height: W as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rg8Unorm,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::linear();
    img
}
