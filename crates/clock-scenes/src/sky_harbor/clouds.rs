//! Bake the relief of four banks of cumulus clouds. Only the illumination and
//! placement change at runtime. Each stamp takes one filtered texture sample.
use super::*;
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

const W: usize = 320;
const H: usize = 144;
const BANKS: usize = 4;

pub(super) fn atlas() -> Image {
    let mut pixels = Vec::with_capacity(W * H * BANKS * 4);
    let mut relief = vec![0_f32; W * H];
    for bank in 0..BANKS {
        relief.fill(0.);
        let seed = bank as i32 * 137;
        // Project lobes of vapour onto the front surface, smoothing the joins.
        for i in 0..68 {
            let k = seed + 31 * i;
            let v = if i < 12 {
                i as f32 / 5.5 - 1.
            } else {
                hash(k + 7) * 2. - 1.
            };
            let lift = 1. - v * v;
            let r = (if i < 12 {
                22. + 17. * lift
            } else {
                6. + 15. * hash(k + 2)
            }) * (0.8 + 0.35 * hash(k + 19));
            let cx = 160. + v * 124.;
            let cy = 97.
                - lift
                    * if i < 12 {
                        25. * hash(k + 13)
                    } else {
                        57. * hash(k + 3)
                    }
                + 9. * hash(k + 5);
            let z = 4. + 14. * hash(k + 8);
            for y in ((cy - r).max(0.) as usize)..((cy + r + 1.) as usize).min(H) {
                for x in ((cx - r).max(0.) as usize)..((cx + r + 1.) as usize).min(W) {
                    let dz = r * r - (x as f32 - cx).powi(2) - (y as f32 - cy).powi(2);
                    if dz <= 0. {
                        continue;
                    }
                    let h = dz.sqrt() + z * (dz * 0.05).min(1.);
                    let old = &mut relief[y * W + x];
                    *old = h.max(*old) + (6. - (h - *old).abs()).max(0.).powi(2) / 24.;
                }
            }
        }
        // Encode two slopes and optical thickness. A soft lower boundary
        // makes adjacent banks overlap without straight edges.
        for y in 0..H {
            for x in 0..W {
                let i = y * W + x;
                let edge = x.min(W - 1 - x).min(y).min(H - 1 - y);
                if edge < 3 {
                    pixels.extend([128, 128, 0, 0]);
                    continue;
                }
                let n = vec3(
                    relief[i - 3] - relief[i + 3],
                    relief[i + 3 * W] - relief[i - 3 * W],
                    10.,
                )
                .normalize();
                let density = relief[i] / 52.;
                let fade =
                    ((edge - 3) as f32 / 17.).min(1.) * ((132. - y as f32) / 28.).clamp(0., 1.);
                pixels.extend(
                    [
                        0.5 + n.x * 0.5,
                        0.5 + n.y * 0.5,
                        density,
                        fade * (density * 2.7).min(1.),
                    ]
                    .map(|v| (255. * v) as u8),
                );
            }
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: W as u32,
            height: (H * BANKS) as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::linear();
    image
}

pub(super) fn bank(row: usize) -> Mesh {
    let mut a = Art::default();
    let size = [236., 340., 448., 564.][row];
    for i in -6..=6 {
        let k = row as i32 * 11 + i;
        let x = i as f32 * size * 0.63;
        if x.abs() > 1000. + size * 0.5 {
            continue;
        }
        let y = (hash(k + 41) - 0.5) * size * 0.14;
        let w = size * (0.88 + 0.31 * hash(k + 15));
        let h = w * (0.31 + 0.13 * hash(k + 79));
        let v = k.rem_euclid(4) as f32 / 4.;
        a.stamp(
            vec2(x, y),
            vec2(w, h),
            0.,
            Rect::new(0., v, 1., v + 0.25),
            0xffffff,
        );
    }
    a.mesh()
}

pub(super) fn peaks() -> Mesh {
    let mut a = Art::default();
    for k in 0..3 {
        let color = [0x829db8, 0x536f98, 0x324c72][k as usize];
        let ridge = |i: i32| {
            let x = i as f32 * 5.;
            let u = x * 0.013 + 4. * k as f32;
            let y =
                28. + 44. * u.cos() + 27. * (u * 2.6).sin() + 11. * (u * 6.1).cos() + hash(i) * 9.
                    - k as f32 * 59.;
            vec2(x, y)
        };
        a.ribbon(
            (-192..=192).map(|i| {
                let p = ridge(i);
                (p, vec2(p.x, -366.))
            }),
            color,
            0xbed6e6,
        );
        for i in -192..192 {
            let p = ridge(i);
            let q = ridge(i + 1);
            let foot = vec2(-16., -37.) * (hash(i + 76) + 0.42);
            let snow = p.y > 42. - k as f32 * 10.;
            if q.y > p.y || snow {
                a.band(
                    [p, q],
                    [p + foot, q + foot * 0.73],
                    if snow { 0xe6effa } else { 0x789aba },
                    color,
                );
            }
        }
    }
    a.mesh()
}
