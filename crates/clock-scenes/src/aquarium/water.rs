use super::*;
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageSampler};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// A seamless tile of refracting cells. Compute the two nearest wave centres
/// once, leaving only filtered texture lookups for the moving underwater light.
pub(super) fn flow_map() -> Image {
    const N: i32 = 192;
    const CELLS: i32 = 7;
    let mut pixels = Vec::with_capacity((N * N * 4) as usize);
    for y in 0..N {
        for x in 0..N {
            let q = vec2(x as f32, y as f32) / N as f32;
            let p = q * CELLS as f32;
            let cell = p.floor().as_ivec2();
            let mut nearest = 100.;
            let mut second = 100.;
            for j in -1..=1 {
                for i in -1..=1 {
                    let c = cell + ivec2(i, j);
                    let k = c.x.rem_euclid(CELLS) + CELLS * c.y.rem_euclid(CELLS);
                    let center = c.as_vec2() + 0.19 + vec2(hash(k + 9), hash(k + 172)) * 0.62;
                    let dist = p.distance_squared(center);
                    if dist < nearest {
                        second = nearest;
                        nearest = dist;
                    } else if dist < second {
                        second = dist;
                    }
                }
            }
            let edge = (1. - (second.sqrt() - nearest.sqrt()) * 7.).max(0.);
            let a = q.x * TAU;
            let b = q.y * TAU;
            let ripple = 0.5
                + 0.21 * (4. * a + 3. * b).sin()
                + 0.15 * (7. * a - 5. * b).cos()
                + 0.14 * (13. * a + 8. * b).cos();
            let swell = 0.5
                + 0.24 * (2. * a + b + 0.76 * (b * 2.).sin()).sin()
                + 0.16 * (3. * b - a).sin()
                + 0.1 * (a * 5. + b * 4.).cos();
            pixels.extend([edge * edge, ripple, swell, hash(x + y * N)].map(|v| (255. * v) as u8));
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: N as u32,
            height: N as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::linear();
    let s = img.sampler.get_or_init_descriptor();
    s.address_mode_u = ImageAddressMode::Repeat;
    s.address_mode_v = ImageAddressMode::Repeat;
    img
}

pub(super) fn bank(index: usize) -> Mesh {
    let mut a = Art::default();
    let front = index == 1;
    for i in 0..=144 {
        let u = i as f32 / 144.;
        let x = WIDTH * (u - 0.5);
        let y = if front {
            -273. + 14. * (x * 0.009).cos() + 7. * (x * 0.024).sin()
        } else {
            -212. + 21. * (x * 0.012).sin() + 6. * (x * 0.029).cos()
        };
        a.vertex(vec2(x, y), vec2(u, 0.), [1.; 4]);
        let j = a.vertex(
            vec2(x, if front { -364. } else { -299. }),
            vec2(u, 1.),
            [1.; 4],
        );
        if i > 0 {
            a.strip(j);
        }
    }
    a.mesh()
}
