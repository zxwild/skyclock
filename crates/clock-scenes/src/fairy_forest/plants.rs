//! Four light/coverage brushes. Leaves, grass blades and fern pinnae use the
//! same tapered stroke so their silhouettes stay detailed on a two-triangle card.
use crate::art::{Art, hash};
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

#[derive(Clone, Copy)]
pub(super) enum Brush {
    Crown,
    Twig,
    Grass,
    Fern,
}

impl Brush {
    pub(super) fn paint(self, a: &mut Art, p: Vec2, size: Vec2, tilt: f32, color: u32) {
        let i = self as u8;
        let origin = vec2((i % 2) as f32, (i / 2) as f32) * 0.5;
        a.stamp(
            p,
            size,
            tilt,
            Rect::from_corners(origin, origin + Vec2::splat(0.5)),
            color,
        );
    }
}

const W: usize = 512;
struct Atlas(Vec<u8>);
impl Atlas {
    // Walk across each stroke in its own frame, independent of its inclination.
    fn stroke(&mut self, brush: Brush, start: Vec2, end: Vec2, width: f32, value: f32) {
        let i = brush as usize;
        let origin = i % 2 * 256 + i / 2 * 256 * W;
        let axis = end - start;
        let steps = (axis.length() * 1.5).ceil().max(1.) as usize;
        let normal = axis.normalize_or_zero().perp();
        for j in 0..=steps {
            let t = j as f32 / steps as f32;
            let p = start + axis * t;
            let radius = (width * 4. * t * (1. - t)).ceil() as i32;
            for d in -radius..=radius {
                let q = (p + normal * d as f32).as_ivec2();
                if !(2..254).contains(&q.x) || !(2..254).contains(&q.y) {
                    continue;
                }
                let k = 2 * (origin + q.x as usize + W * q.y as usize);
                let shade = if d < 0 {
                    0.72
                } else if d == 0 {
                    1.18
                } else {
                    1.
                };
                self.0[k] = (255. * value * shade) as u8;
                self.0[k + 1] = 255;
            }
        }
    }
}

pub(super) fn atlas() -> Image {
    use Brush::*;
    let mut a = Atlas(vec![0; W * W * 2]);
    let center = Vec2::splat(128.);
    for cluster in 0..78 {
        let p = center + Vec2::from_angle(cluster as f32 * 2.4) * hash(cluster + 952).sqrt() * 98.;
        let shade = 0.18 + 0.37 * hash(cluster + 542) + (128. - p.y) * 0.0012;
        for leaf in 0..46 {
            let k = cluster * 103 + leaf;
            let delta =
                Vec2::from_angle(hash(k + 831) * std::f32::consts::TAU) * hash(k + 31).sqrt() * 27.;
            let tip = Vec2::from_angle(2.75 * hash(k + 192) - 1.18) * (6. + hash(k + 17) * 10.);
            let v = shade + hash(k + 533) * 0.25 - delta.y * 0.009;
            a.stroke(
                Crown,
                p + delta - tip * 0.5,
                p + delta + tip * 0.5,
                1.1 + hash(k + 723) * 2.1,
                v,
            );
        }
    }
    // Lobed oak leaves on an irregular spray of twigs.
    for i in 0..8 {
        let p = vec2(24. + i as f32 * 27., 102. + (i as f32 * 0.84).sin() * 24.);
        let reach = vec2(9. + 30. * hash(i + 60), if i % 2 == 0 { -78. } else { 77. });
        a.stroke(Twig, p, p + reach, 1.1, 0.35);
        if i < 7 {
            a.stroke(
                Twig,
                p,
                vec2(p.x + 27., 102. + ((i + 1) as f32 * 0.84).sin() * 24.),
                2.,
                0.25,
            );
        }
        for j in 0..5 {
            let k = 13 * i + j;
            let base = p + reach * (0.19 + j as f32 * 0.18);
            let dir = vec2(
                if j % 2 == 0 { -1. } else { 1. },
                hash(k + 382) * 1.7 - 0.61,
            )
            .normalize();
            let len = 24. + hash(k + 234) * 20.;
            let v = 0.27 + 0.61 * hash(k + 91);
            a.stroke(Twig, base, base + dir * len, 6., v);
            for l in 1..=4 {
                let b = base + dir * len * (l as f32 * 0.16);
                for side in [-1., 1.] {
                    a.stroke(Twig, b, b + dir * 7. + side * dir.perp() * 9., 2.4, v);
                }
            }
        }
    }
    for i in 0..230 {
        let p = vec2(32. + 195. * hash(i + 4), 219. + 33. * hash(i + 437));
        let bend = vec2(76. * (hash(i + 12) - 0.5), -42. - hash(i + 609) * 167.);
        a.stroke(
            Grass,
            p,
            p + bend,
            0.6 + hash(i + 275) * 2.1,
            0.15 + hash(i + 22) * 0.75,
        );
    }
    let spine = |t: f32| vec2(109. + 36. * t * t, 249. - 239. * t);

    for i in 0..30 {
        let t = i as f32 / 30.;
        let p = spine(t);
        a.stroke(Fern, p, spine(t + 0.035), 1.5 - 0.9 * t, 0.86);
        for s in [-1., 1.] {
            let len =
                (1. - t).sqrt() * (68. + 30. * hash(i + 67)) * (0.55 + 0.45 * (t * 9.).min(1.));
            let q = p + vec2(s * len, -len * (0.16 + 0.42 * t));
            let l = 0.32 + t * 0.38 + 0.18 * hash(i + 513) + 0.08 * s;
            a.stroke(Fern, p, q, 3., l);
            for j in 1..10 {
                let b = p.lerp(q, j as f32 * 0.09);
                a.stroke(Fern, b, b + vec2(s * 6., -5.), 1.3, l);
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
        a.0,
        TextureFormat::Rg8Unorm,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::linear();
    img
}
