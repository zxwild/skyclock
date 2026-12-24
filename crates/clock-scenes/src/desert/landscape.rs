//! The dunes are drawn in a 1280-unit panorama. Props have local, undistorted frames.
use super::{HALF, build_horizon_ribbon_mesh};
use crate::art::Art;
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

fn hash(i: i32) -> f32 {
    let x = (i as u32).wrapping_mul(0x9e3779b9);
    ((x ^ (x >> 16)).wrapping_mul(0x85ebca6b) >> 8) as f32 / 16777216.
}

pub(super) const SUN_RADIUS: f32 = 24.;

pub(super) fn sun() -> Mesh {
    let mut a = Art::default();
    for (radius, opacity) in [(132., 0.14), (72., 0.28), (44., 0.68)] {
        a.disc(Vec2::ZERO, Vec2::splat(radius), 0xffe7ab, opacity, 0.);
    }
    a.oval(0., 0., SUN_RADIUS, SUN_RADIUS, 0xffffef);
    a.mesh()
}

// A distant chain of hills behind a broken limestone escarpment. The gully
// shader adds fine strata only where the rock actually covers the screen.
pub(super) fn mesas() -> Mesh {
    let mut a = Art::default();
    for far in [true, false] {
        let rim = |i: i32| {
            let x = -642. + i as f32 * 2.5;
            let tooth =
                |cx: f32, w: f32, flat: f32| (1. - ((x - cx).abs() - flat).max(0.) / w).max(0.);
            let y = if far {
                -12. + 0.076 * x
                    + 31. * (x * 0.019 + 1.3).cos().abs()
                    + 16. * (x * 0.063).sin()
                    + 42. * tooth(560., 66., 4.)
                    + 19. * tooth(-373., 141., 27.)
            } else {
                -18. + 40. * tooth(-563., 119., 96.)
                    + 35. * tooth(-338., 113., 12.)
                    + 56. * tooth(375., 50., 56.)
                    + 26. * tooth(386., 12., 23.)
                    + 53. * tooth(540., 150., 78.)
                    + 49. * tooth(572., 49., 34.)
                    + 27. * tooth(591., 27., 18.)
                    + 21. * tooth(522., 16., 10.)
            };
            let rough = 6. * hash(i) + 7. * hash(i / 4) + 4. * (x * 0.122).sin();
            vec2(x, y + rough)
        };
        for i in 0..514 {
            let l = rim(i);
            let r = rim(i + 1);
            let upper = if far {
                0xc69985
            } else if r.y - l.y + 4. * (l.x * 0.13).cos() > 0. {
                0xab714f
            } else {
                0x754b47
            };
            let foot = |p: Vec2| vec2(p.x - 28. * (p.x * 0.018).cos(), -75.);
            a.band([l, r], [foot(l), foot(r)], upper, 0xd19c73);
        }
    }
    a.mesh()
}

pub(super) const WAVES: [(f32, f32); 4] = [(3.8, 1.4), (2.35, -0.15), (2.16, 1.72), (1.31, 0.68)];

pub(super) fn dune(index: usize) -> Mesh {
    let (freq, phase) = WAVES[index];
    let base = [-15., -69., -114., -248.][index];
    let height = [20., 39., 36., 24.][index];
    let bottom = [-135., -173., -287., -397.][index];
    build_horizon_ribbon_mesh(1284., bottom, 224, |u| {
        let a = u * TAU * freq + phase;
        base + height * (a.sin() + 0.23 * (a * 2. + 0.8).sin())
    })
}

pub(super) const POOL_WIDTH: f32 = 256.;

pub(super) fn pool() -> Mesh {
    Mesh::from(Rectangle::new(POOL_WIDTH, 36.)).translated_by(vec3(-24., -14., 0.))
}

// Each rock is built from a sloped cap, a weathered face and a darker joint.
// Cast shadows and small fragments tie the outcrops into the foreground sand.
fn boulder(a: &mut Art, base: Vec2, w: f32, seed: i32) {
    let h = w * (0.48 + 0.63 * hash(seed));
    let p = |x, y| base + vec2(x * w, y * h);
    a.disc(p(0.59, -0.02), vec2(w * 1.94, h * 0.23), 0x442724, 0.72, 0.);
    let foot = [p(-1., 0.), p(-0.14, -0.07), p(0.7, -0.03), p(1., 0.03)];
    let edge = [
        p(-0.87, 0.49 + 0.3 * hash(seed + 2)),
        p(-0.31, 0.56 + 0.44 * hash(seed + 3)),
        p(0.51, 0.54 + 0.22 * hash(seed + 4)),
        p(0.89, 0.29 + 0.2 * hash(seed + 5)),
    ];
    let top = [p(-0.56, 0.92), p(0.15, 1.06), p(0.54, 0.99), p(0.72, 0.73)];
    for i in 0..3 {
        a.band(
            [top[i], top[i + 1]],
            [edge[i], edge[i + 1]],
            0xe5b175,
            [0xc08753, 0xba814f, 0x875336][i],
        );
        a.band(
            [edge[i], edge[i + 1]],
            [foot[i], foot[i + 1]],
            [0xb47140, 0x885033, 0x50332c][i],
            0x3a2521,
        );
    }
    for i in 0..5 {
        let x = hash(seed + 4 * i) * 1.2 - 0.72;
        let y = hash(seed + 3 * i) * 0.49 + 0.10;
        a.poly(
            &[
                p(x, y).into(),
                p(x + 0.23, y + 0.05).into(),
                p(x + 0.13, y + 0.025).into(),
            ],
            0x533125,
        );
    }
}

fn tuft(a: &mut Art, base: Vec2, height: f32, seed: i32, green: bool) {
    let palette = if green {
        [0x293326, 0x4e532a, 0x6b7437, 0x96924b]
    } else {
        [0x593c28, 0x836031, 0xbf8f47, 0xe8c47a]
    };
    a.disc(base, vec2(height * 1.2, height * 0.18), 0x35261e, 0.84, 0.);
    for k in 0..23 {
        let id = seed + 31 * k;
        let start = base + Vec2::X * height * 0.58 * (hash(id) - 0.5);
        let tip = start + height * vec2((hash(id + 1) - 0.41) * 1.35, 0.22 + hash(id + 2) * 0.86);
        let bend = start.lerp(tip, 0.5) + height * vec2(-0.14 * hash(id + 4), 0.16 * hash(id + 6));
        let w = Vec2::X * (0.47 + height * 0.025);
        let c = palette[(k % 4) as usize];
        a.band(
            [bend - w * 0.54, bend + w * 0.54],
            [start - w, start + w],
            c,
            palette[0],
        );
        a.poly(
            &[
                (bend - w * 0.54).into(),
                tip.into(),
                (bend + w * 0.54).into(),
            ],
            c,
        );
    }
}

pub(super) fn foreground() -> Mesh {
    let mut a = Art::default();
    for i in 0..240 {
        let x = (hash(i) * 2. - 1.) * HALF;
        let y = -302. - 62. * hash(i + 1000) + 32. * (x * 0.006).sin();
        let r = 0.5 + 2.2 * hash(121 + i).powi(4);
        a.disc(vec2(x + r, y), vec2(2.2 * r, r * 0.57), 0x45281f, 0.62, 0.);
        a.poly(
            &[(x - r, y), (x - r * 0.28, y + r * 0.68), (x + r, y)],
            0x865436,
        );
    }
    for (i, (x, y, size)) in [
        (-636., -337., 48.),
        (-600., -348., 42.),
        (-522., -350., 17.),
        (-454., -365., 24.),
        (-279., -366., 11.),
        (332., -353., 11.),
        (493., -342., 19.),
        (621., -356., 37.),
    ]
    .into_iter()
    .enumerate()
    {
        let seed = 79 * i as i32;
        boulder(&mut a, vec2(x, y), size, seed);
        for k in 1..6 {
            let p = vec2(
                x + size * (hash(seed + k) - 0.5) * 4.,
                y - size * 0.32 * hash(seed + 20 + k),
            );
            boulder(
                &mut a,
                p,
                size * (0.08 + 0.33 * hash(seed + 9 * k)),
                seed + 14 * k,
            );
        }
        tuft(
            &mut a,
            vec2(x + size * 0.79, y - 2.),
            size * 0.71 + 6.,
            seed,
            false,
        );
    }
    a.mesh()
}

// The date palm is split at the crown, so the wind can move the fronds
// without making the trunk slide across the ground.
pub(super) const CROWN: Vec2 = Vec2::new(-49., 283.);

pub(super) fn trunk() -> Mesh {
    let mut a = Art::default();
    a.disc(vec2(5., -1.), vec2(37., 6.), 0x35231e, 0.78, 0.);
    let center = |u: f32| CROWN * u + vec2(12. * (u * PI).sin(), 0.);
    for i in 0..48 {
        let t = i as f32 / 48.;
        let base = center(t);
        let end = center(t + 1. / 48.);
        let r = Vec2::X * (7.8 - 3.7 * t + hash(i));
        for (l, h, c) in [
            (-1., -0.54, 0xc59255),
            (-0.54, 0.34, 0x865534),
            (0.34, 1., 0x473024),
        ] {
            a.band(
                [end + r * l, end + r * h],
                [base + r * l, base + r * h],
                c,
                0x40291e,
            );
        }
        a.poly(
            &[
                (base - r).into(),
                (end - r * 0.37).into(),
                (base + r * 0.42).into(),
            ],
            0x5a3521,
        );
        if i > 29 {
            let side = if i % 2 == 0 { 1. } else { -1. };
            a.poly(
                &[
                    (base + r * side * 0.7).into(),
                    (end + r * side * 1.7 + Vec2::Y * 7.).into(),
                    (end + r * side * 0.45).into(),
                ],
                0x543320,
            );
        }
    }
    boulder(&mut a, vec2(-10., -4.), 12., 77);
    boulder(&mut a, vec2(7., -6.), 7., 47);
    tuft(&mut a, vec2(-19., -4.), 23., 63, false);
    tuft(&mut a, vec2(4., -8.), 15., 13, true);
    a.mesh()
}

fn leaves(a: &mut Art, at: Vec2, size: f32, seed: i32, close: bool) {
    let n = if close { 26 } else { 13 };
    let count = if close { 24 } else { 9 };
    for j in 0..n {
        let axis = if j % 2 == 0 { 1. } else { -1. };
        let id = seed + j * 51;
        let f = j as f32 / n as f32;
        let dx = axis * (0.57 + hash(id) * 0.62) * (1. - 0.99 * f * f);
        let dy = -0.58 + f * 1.24 + 0.42 * (hash(id + 2) - 0.5);
        let tip = at + size * vec2(dx, dy);
        let ctrl = at + size * vec2(dx * 0.42, 0.19 + 0.57 * f + 0.44 * hash(id + 3));
        let palette = match j {
            0..=2 => [0x453323, 0x634426, 0x906338],
            _ if j % 3 == 0 => [0x3c482e, 0x5a602b, 0x979249],
            _ => [0x1b2b22, 0x29381f, 0x525931],
        };
        a.arc(at, ctrl, tip, (size * 0.027, 0.4), palette[1]);
        for k in 1..count {
            let u = k as f32 / count as f32;
            let (l, r) = (at.lerp(ctrl, u), ctrl.lerp(tip, u));
            let p = l.lerp(r, u);
            let tangent = (r - l).normalize_or_zero();
            let blade = size * (0.046 + 0.16 * (PI * u).sin()) * (0.62 + 0.59 * hash(id + k));
            let w = size * 0.49 / count as f32;
            let e = p + tangent * blade * 0.58 - Vec2::Y * blade;
            a.poly(
                &[(p - tangent * w).into(), (p + tangent * w).into(), e.into()],
                palette[(k % 2) as usize],
            );
            if close {
                let sunward = p + tangent * blade * 0.8 + tangent.perp() * axis * blade * 0.46;
                a.poly(
                    &[
                        (p - tangent * w).into(),
                        (p + tangent * w).into(),
                        sunward.into(),
                    ],
                    palette[1 + (k % 2) as usize],
                );
            }
        }
    }
}

pub(super) fn fronds() -> Mesh {
    let mut a = Art::default();
    leaves(&mut a, Vec2::ZERO, 112., 82, true);
    a.mesh()
}

fn palm(a: &mut Art, x: f32, y: f32, h: f32, seed: i32) {
    let p = vec2(x, y);
    let top = p + vec2((hash(seed) - 0.5) * h * 0.58, h);
    a.arc(
        p,
        p + Vec2::Y * h * 0.58,
        top,
        (h * 0.074, h * 0.036),
        0x483227,
    );
    leaves(a, top, h * 0.64, seed, false);
}

pub(super) fn shoreline() -> Mesh {
    let mut a = Art::default();
    for (i, (x, h)) in [
        (-127., 39.),
        (-101., 46.),
        (-39., 43.),
        (67., 53.),
        (88., 46.),
    ]
    .into_iter()
    .enumerate()
    {
        palm(&mut a, x, 1., h, 235 * i as i32 + 31);
    }
    for i in 0..24 {
        let x = hash(i + 56) * 237. - 133.;
        boulder(
            &mut a,
            vec2(x, 1. + hash(i) * 4.),
            2. + 8. * hash(i + 8),
            i + 17,
        );
    }

    for (i, x) in [-131., -116., -109., -66., 43., 48., 82., 93.]
        .into_iter()
        .enumerate()
    {
        let u = (x + 24.) / 128.;
        let base = vec2(x, -14. - 16. * (1. - u * u).sqrt());
        let seed = 917 + i as i32 * 42;
        boulder(&mut a, base, 2. + hash(seed) * 4., seed);
        tuft(&mut a, base, 5. + 11. * hash(seed + 1), seed, true);
    }
    a.mesh()
}

// Flat-roofed mud-brick houses with timber ends, recessed windows and a
// battered watchtower. Light is a second mesh, independent of the wall tint.
fn house(a: &mut Art, lamps: &mut Art, base: Vec2, w: f32, h: f32, seed: i32) {
    let at = |x, y| base + vec2(x, y);
    let wall = w * 0.62;
    let roof = h + 1.2 * hash(seed);
    let mud = [0xdda569, 0xf0c38d, 0xc58a56, 0xd9a875][seed as usize % 4];
    a.band(
        [at(1., h), at(wall, roof)],
        [at(0., 0.), at(wall, 0.)],
        mud,
        0x94603e,
    );
    a.band(
        [at(wall, roof), at(w - 1., h - 1.)],
        [at(wall, 0.), at(w, 0.)],
        0x956041,
        0x51342c,
    );
    a.band(
        [at(0., h + 1.), at(wall, roof + 1.)],
        [at(0., h - 1.), at(wall, roof - 1.)],
        0xffdea0,
        0xc99561,
    );
    a.band(
        [at(wall, roof + 1.), at(w, h)],
        [at(wall, roof - 1.), at(w, h - 2.)],
        0xb58053,
        0x704634,
    );
    for j in 0..(w / 4.) as i32 {
        let p = at(1. + j as f32 * 3.9, h - 3.5 + hash(seed + j));
        a.rect(p.x, p.y, 1.4, 1., 0x67412c);
    }
    let floors = ((h - 2.) / 12.).floor() as i32;
    for floor in 0..floors {
        for col in 0..3 {
            let i = seed + floor * 17 + col * 166;
            let x = w * [0.12, 0.37, 0.73][col as usize];
            let p = at(x, h - 11. - floor as f32 * 12.);
            let width = w * 0.129;
            a.rect(p.x, p.y, width, 4.9, 0x3c2721);
            a.rect(p.x - 0.4, p.y + 4.4, width + 0.8, 0.9, 0x785038);
            if floor == 0 && hash(i) > 0.49 {
                lamps.disc(p + vec2(width / 2., 2.), vec2(7., 8.), 0xff9327, 0.29, 0.);
                lamps.rect(p.x + 0.3, p.y, width - 0.6, 3.9, 0xffda89);
            }
        }
    }
}

pub(super) fn village() -> (Mesh, Mesh) {
    let mut a = Art::default();
    let mut lamps = Art::default();
    a.disc(vec2(-11., 2.), vec2(158., 23.), 0x352421, 0.86, 0.);
    for (i, (x, h)) in [
        (-111., 63.),
        (-86., 74.),
        (-52., 55.),
        (53., 66.),
        (76., 91.),
        (108., 59.),
    ]
    .into_iter()
    .enumerate()
    {
        palm(&mut a, x, 7., h, 157 * i as i32 + 37);
    }
    house(&mut a, &mut lamps, vec2(3., 1.), 31., 82., 112);
    house(&mut a, &mut lamps, vec2(5., 82.), 27., 14., 129);
    for j in 0..5 {
        a.rect(
            5. + j as f32 * 6.,
            96.,
            3.,
            3.,
            if j < 3 { 0xe0b681 } else { 0x906142 },
        );
    }
    for row in 0..3 {
        let mut x = -87. - row as f32 * 8.;
        for j in 0..7 {
            let seed = 172 * row + 41 * j;
            let w = 22. + hash(seed + 1) * 11.;
            let h = 46. - row as f32 * 17. + hash(seed + 3) * 19.;
            house(
                &mut a,
                &mut lamps,
                vec2(x, 3. + hash(seed + 2) * 3.),
                w,
                h,
                seed,
            );
            x += w - 3.;
        }
    }
    (a.mesh(), lamps.mesh())
}
