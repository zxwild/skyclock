//! Shore coordinates start at a bottom corner and point inland along the beach.
use crate::art::{Art, hash, line};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

pub(super) const CROWNS: [Vec2; 2] = [vec2(39., 471.), vec2(151., 390.)];

pub(super) fn trunks() -> Mesh {
    let mut a = Art::default();
    for (i, crown) in CROWNS.into_iter().enumerate() {
        let foot = vec2(8. + i as f32 * 34., 0.);
        let control = foot + vec2(-14., 270.);
        let cross = |t: f32, f: f32| {
            let p = foot.lerp(control, t);
            let q = control.lerp(crown, t);
            let radius = 13. - 8. * t + 2. * (1. - 9. * t).max(0.);
            p.lerp(q, t) + (p - q).normalize().perp() * radius * f
        };
        a.disc(foot, vec2(46., 10.), 0x402e25, 0.91, 0.);
        a.disc(foot + vec2(51., -4.), vec2(108., 10.), 0x46383b, 0.44, 0.);
        for (l, r, c, d) in [
            (-1., 0.24, 0x372824, 0x997555),
            (0.24, 0.85, 0x997555, 0xd5ac7c),
            (0.85, 1., 0xd5ac7c, 0x96654a),
        ] {
            a.ribbon(
                (0..=48).map(|j| {
                    let t = j as f32 / 48.;
                    (cross(t, l), cross(t, r))
                }),
                c,
                d,
            );
        }
        for j in 1..58 {
            let t = (j as f32 + 0.54 * hash(j)) / 59.;
            let p = cross(t, -1.);
            let q = cross(t + 0.003, 1.);
            a.arc(p, cross(t - 0.013, 0.), q, (2.9, 0.67), 0x53392d);
            line(&mut a, cross(t - 0.003, 0.23), q, 1.1, 0xf3c18c);
        }
        // Sand, pebbles and fallen leaf bases interrupt the straight foot of the trunk.
        for j in 0..12 {
            let p = foot + vec2((hash(j + 13) - 0.5) * 33., -0.7 + hash(j) * 1.7);
            a.disc(p, vec2(6., 1.5), 0xcbb388, 0.83, 0.);
        }
        for j in 0..7 {
            let p = crown + vec2((hash(j) - 0.5) * 25., -hash(j + 5) * 17.);
            a.oval(
                p.x,
                p.y,
                5.,
                7.,
                if j % 2 == 0 { 0x523519 } else { 0x745328 },
            );
        }
    }
    a.mesh()
}

// Curved bands carry a local midrib and signed distance to the leaf edge.
// The foliage shader separates leaflets without a mesh for every blade.
pub(super) fn crown(seed: i32) -> Mesh {
    let mut a = Art::default();
    for j in 0..19 {
        let k = seed + 23 * j;
        let angle = (j as f32 * 2.4 + seed as f32).rem_euclid(TAU);
        let dx = angle.cos() * (96. + hash(k) * 49.);
        let dy = angle.sin() * (72. + hash(k + 2) * 33.) - 30.;
        let curl = 34. + hash(k + 19) * 33.;
        let reach = vec2(dx, dy);
        let width = 10. + hash(k + 7) * 14.;
        let g = 0.056 + 0.147 * hash(k + 11) + 0.048 * angle.sin();
        for m in 0..=20 {
            let t = m as f32 / 20.;
            let p = t * reach + Vec2::Y * (4. * curl * t * (1. - t));
            let n = (reach + Vec2::Y * (4. * curl * (1. - 2. * t)))
                .normalize_or_zero()
                .perp();
            let w = width * (PI * t).sin().max(0.).sqrt() * (1.15 - 0.4 * t);
            for side in [-1., 1.] {
                let q = p + n * w * side;
                let idx = a.vertex(q, vec2(t, 0.5 + 0.5 * side), [g * 0.43, g, g * 0.15, 1.]);
                if m > 0 && side > 0. {
                    a.strip(idx);
                }
            }
        }
    }
    a.mesh()
}

pub(super) fn grass(left: bool) -> Mesh {
    let mut a = Art::default();
    for i in 0..if left { 42 } else { 71 } {
        let k = if left { i } else { 104 + i };
        let x = hash(k) * if left { 112. } else { 168. };
        let base = vec2(x, hash(k + 162) * 13. - 4.);
        let reach = vec2(
            54. * (hash(k + 234) - 0.46),
            10. + (1. - x / 170.) * 58. * hash(k + 9),
        );
        let bend = vec2(reach.x * 0.23, reach.y * 0.96);
        a.ribbon(
            (0..=6).map(|j| {
                let t = j as f32 / 6.;
                let p = base + reach * t * t + 2. * t * (1. - t) * bend;
                (p, p + Vec2::X * (1. - t) * (2. + 6. * hash(k + 4)))
            }),
            [0x30513b, 0x436343, 0x648147][i as usize % 3],
            0xb1bd61,
        );
    }
    a.mesh()
}

pub(super) fn props(left: bool) -> Mesh {
    let mut a = Art::default();
    if left {
        let foot = vec2(115., 79.);
        let peak = foot + vec2(14., 101.);
        a.disc(foot - vec2(23., 0.), vec2(97., 16.), 0x543d37, 0.74, 0.);
        line(&mut a, foot, peak, 4., 0x78543c);
        line(&mut a, foot + Vec2::X, peak + Vec2::X, 1.3, 0xf5dfb9);
        let edge = |v: f32| peak + vec2(89. * v, -29. - 10. * v - 13. * (1. - v * v).sqrt());
        for j in 0..10 {
            let v0 = j as f32 * 0.2 - 1.;
            let v1 = (j + 1) as f32 * 0.2 - 1.;
            let (light, dark) = if j % 2 == 0 {
                (0xf06b45, 0xa83220)
            } else {
                (0xfffee9, 0xd5b88e)
            };
            let sail = |v: f32, t: f32| peak.lerp(edge(v), t) + Vec2::Y * t * (1. - t) * 53.;
            a.ribbon(
                (0..=8).map(|i| {
                    let t = i as f32 / 8.;
                    (sail(v0, t), sail(v1, t))
                }),
                light,
                dark,
            );
            let l = edge(v0);
            let r = edge(v1);
            a.ribbon(
                (0..=8).map(|i| {
                    let t = i as f32 / 8.;
                    let p = l.lerp(r, t);
                    (p, p - Vec2::Y * (5. + 4. * (PI * t).sin()))
                }),
                dark,
                light,
            );
        }
        a.oval(peak.x, peak.y, 3., 3., 0x8f4c2c);
        // Low slatted deck chair, canvas sling and the shadow underneath.
        a.disc(vec2(154., 70.), vec2(63., 7.), 0x472f28, 0.74, 0.);
        for d in [vec2(5., 4.), vec2(-5., 0.)] {
            let p = vec2(156., 71.) + d;
            for (x, y) in [(-32., 39.), (29., 23.)] {
                line(&mut a, p - Vec2::X * x, p + vec2(x, y), 3.6, 0x744531);
                line(
                    &mut a,
                    p - Vec2::X * x + Vec2::Y,
                    p + vec2(x, y + 1.),
                    1.,
                    0xffda8a,
                );
            }
            a.ribbon(
                (0..=15).map(|j| {
                    let t = j as f32 / 15.;
                    let q = p + vec2(-32. + 61. * t, 39. - 16. * t - 50. * t * (1. - t));
                    (q + vec2(11., 4.), q)
                }),
                0xf9ffff,
                0x538ea5,
            );
        }
    }
    for i in 0..24 {
        let i = if left { i } else { i + 43 };
        let x = 81. + hash(i + 5) * 215.;
        let y = 9. + hash(i + 33) * 42.;
        let r = 1.4 + hash(i + 78) * 3.7;
        a.disc(
            vec2(x - 1., y),
            vec2(r * 1.68, r * 0.62),
            0x67402d,
            0.66,
            0.,
        );
        a.oval(
            x,
            y + r * 0.32,
            r,
            r * 0.53,
            if i % 2 == 0 { 0xcf9366 } else { 0xfbefba },
        );
    }
    for p in if left {
        [vec2(153., 22.), vec2(228., 38.)]
    } else {
        [vec2(195., 15.), vec2(249., 53.)]
    } {
        a.disc(p, vec2(15., 5.), 0x614124, 0.64, 0.);
        for i in 0..10 {
            let dir = Vec2::from_angle(0.57 + i as f32 * 0.221);
            let tip = p + vec2(dir.x * 14., dir.y * 9.);
            a.band(
                [tip, tip + Vec2::X * 2.5],
                [p, p + Vec2::X],
                0xfff8df,
                if i % 2 == 0 { 0xdd9166 } else { 0x964330 },
            );
        }
    }
    a.mesh()
}
