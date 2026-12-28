//! Shared tree profiles and leaf brushes, generated once per scene.
use crate::art::{Art, hash};
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use std::f32::consts::PI;

/// Quadratic B-splines interpolate the position and radius together. Each
/// pair of spans shares its endpoint and tangent, including through forks.
pub(crate) fn trunk_sections(path: &[(f32, f32, f32)]) -> Vec<(Vec2, Vec2)> {
    let knot = |i: usize| {
        let (x, y, width) = path[i];
        vec3(x, y, width)
    };
    let mut sections = Vec::with_capacity(6 * path.len());
    let last = path.len() - 1;
    for i in 0..=last {
        let b = knot(i);
        let a = (knot(i.saturating_sub(1)) + b) * 0.5;
        let c = (knot((i + 1).min(last)) + b) * 0.5;
        let steps = if i == 0 || i == last { 1 } else { 6 };
        for j in 0..steps {
            let t = j as f32 / steps as f32;
            let l = a.lerp(b, t);
            let r = b.lerp(c, t);
            let p = l.lerp(r, t);
            let direction = (r - l)
                .truncate()
                .normalize_or((c - a).truncate().normalize());
            sections.push((p.truncate(), -direction.perp() * p.z));
        }
    }
    let end = knot(last);
    let axis = (end - knot(last - 1)).truncate().normalize();
    sections.push((end.truncate(), -axis.perp() * end.z));
    sections
}

pub(crate) fn limb(a: &mut Art, path: &[(f32, f32, f32)]) {
    let sections = trunk_sections(path);
    // Adjacent strips share their edges, so the light follows the curvature.
    let bark = [
        (1., 0x2b2021),
        (0.72, 0x50352a),
        (0.36, 0x35241e),
        (0.1, 0x54372c),
        (-0.44, 0x76503c),
        (-0.76, 0x4c3229),
        (-1., 0x261d21),
    ];
    for pair in bark.windows(2) {
        let (u, high) = pair[0];
        let (v, low) = pair[1];
        a.ribbon(
            sections.iter().map(|&(p, n)| (p + n * u, p + n * v)),
            high,
            low,
        );
    }
    // Interrupted furrows curve with the cambium and narrow at both ends.
    for (i, run) in sections.windows(6).enumerate().step_by(2) {
        let k = i as i32 * 7;
        let offset = (hash(k + 9) - 0.5) * 1.68;
        let ink = if i % 6 == 0 { 0x946c4a } else { 0x2d1e1f };
        a.ribbon(
            run.iter().enumerate().map(|(j, &(p, n))| {
                let bulge = (j as f32 * PI / 5.).sin();
                let o = offset + bulge * 0.055;
                (p + n * o, p + n * (o + bulge * 0.072))
            }),
            ink,
            ink,
        );
    }
}

/// Four monochrome brushes: cherry blossom, broadleaf, pine bough and distant cedar.
/// Overlapping dabs keep the edges irregular even on the nearest branches.
pub(crate) fn brushes() -> Image {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fork_rounds_the_elbow_and_tapers_to_the_tip() {
        let sections = trunk_sections(&[(0., 0., 24.), (0., 90., 13.), (80., 90., 2.)]);
        let mut prev = Vec2::Y;
        for pair in sections.windows(2) {
            let (p, n) = pair[0];
            let (q, next) = pair[1];
            let direction = (q - p).normalize();
            assert!(direction.dot(prev) > 0.9);
            assert!(n.length() > next.length());
            for side in [-1., 1.] {
                let edge = (q + next * side) - (p + n * side);
                assert!(direction.dot(edge) > 0.);
            }
            prev = direction;
        }
        assert!(prev.dot(Vec2::X) > 0.99);
    }
}
