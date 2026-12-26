//! Garden elevations. Each pair of meshes keeps masonry and fine foliage separate.
use super::{Art, band, hash, line};
use bevy::prelude::*;
use std::f32::consts::PI;

#[derive(Default)]
struct Bank {
    stone: Art,
    leaves: Art,
}

fn sprig(a: &mut Art, cell: usize, p: Vec2, size: Vec2, angle: f32, c: u32) {
    let start = vec2((cell % 2) as f32, (cell / 2) as f32) * 0.5;
    a.stamp(
        p,
        size,
        angle,
        Rect::from_corners(start, start + Vec2::splat(0.5)),
        c,
    );
}

impl Bank {
    fn finish(self) -> (Mesh, Mesh) {
        (self.stone.mesh(), self.leaves.mesh())
    }

    fn shrub(&mut self, p: Vec2, width: f32, seed: i32) {
        let colors = [0x365236, 0x557337, 0x80933e, 0x9bb94c];
        for i in 0..15 {
            let x = hash(seed + i) * 2. - 1.;
            let y = (1. - x * x) * (0.12 + 0.26 * hash(seed + 51 + i));
            let size = width * (0.25 + hash(seed - i) * 0.32);
            let shade = if i > 11 && seed % 3 == 0 {
                0xdd5476
            } else {
                colors[(i / 4) as usize]
            };
            sprig(
                &mut self.leaves,
                1,
                p + vec2(x * 0.45, y) * width,
                vec2(size, size * 0.8),
                x * -0.24,
                shade,
            );
        }
    }

    fn rock(&mut self, p: Vec2, w: f32, h: f32, seed: i32) {
        let a = &mut self.stone;
        let pt = |x: f32, y: f32| p + vec2(w * x, h * y);
        let edge = |i: i32| {
            let t = i as f32 / 12.;
            let y = (1. - (t * 2. - 1.).abs().powi(3)).sqrt();
            pt(t - 0.5, 0.1 + y * (0.62 + hash(seed + i) * 0.15 + 0.19 * t))
        };
        let lip = |i| edge(i) - vec2(w * 0.043, h * (0.08 + hash(seed - i) * 0.19));
        a.disc(p, vec2(w * 0.81, h * 0.4), 0x101d23, 0.78, 0.);
        for i in 0..12 {
            let shade = if i < 4 {
                0x41464b
            } else if i < 9 {
                0x737268
            } else {
                0x58595c
            };
            a.band(
                [lip(i), lip(i + 1)],
                [
                    pt(i as f32 / 12. - 0.5, -0.09),
                    pt((i + 1) as f32 / 12. - 0.5, -0.09),
                ],
                shade,
                0x232c34,
            );
            a.band(
                [edge(i), edge(i + 1)],
                [lip(i), lip(i + 1)],
                0xb6ada0,
                0x807d72,
            );
        }
        for i in 2..10 {
            if hash(seed + i + 43) > 0.35 {
                sprig(
                    &mut self.leaves,
                    1,
                    edge(i),
                    vec2(w * 0.27, h * 0.41),
                    0.1,
                    0x8e9a47,
                );
            }
        }
        line(a, lip(7), pt(0.04, 0.28), w * 0.016, 0x343d41);
    }
}

/// Tree line at the water's edge, with higher ridges behind it.
pub(super) fn hills() -> (Mesh, Mesh) {
    let mut b = Bank::default();
    for (j, base, top, bottom) in [
        (0, -58., 0x7996ac, 0xb6c9ce),
        (1, -90., 0x486d81, 0x98abad),
        (2, -121., 0x355962, 0x476657),
    ] {
        let y = |i: i32| {
            let x = i as f32 * 6.;
            base + 14. * (x * 0.017 + 3.7 * j as f32).sin()
                + 11. * (x * 0.033 + 2.1 * j as f32).sin()
                + hash(i + j * 900) * 6.
        };
        b.stone.ribbon(
            (-163..=163).map(|i| {
                let x = i as f32 * 6.;
                (vec2(x, y(i)), vec2(x, if j < 2 { -153. } else { -151. }))
            }),
            top,
            bottom,
        );
        for i in -160..=160 {
            let h = (4. + hash(i + 175) * 19.) * if j == 2 { 1. } else { 0.5 };
            sprig(
                &mut b.leaves,
                3,
                vec2(i as f32 * 6., y(i) - 1.),
                vec2(h * 0.54, h),
                0.,
                top,
            );
        }
    }
    b.finish()
}

pub(super) fn bridge() -> (Mesh, Mesh) {
    let mut b = Bank::default();
    for side in [-1., 1.] {
        let seed = if side < 0. { 111 } else { 374 };
        b.shrub(vec2(129. * side, 14.), 89., seed);
        for i in 0..7 {
            let d = hash(seed + i);
            b.rock(
                vec2(side * (97. + i as f32 * 13.), 3. + 5. * d),
                38. + 20. * d,
                18. + 17. * d,
                seed + i,
            );
        }
    }
    let a = &mut b.stone;
    let rail = |i: i32, dy: f32| {
        let t = (i - 32) as f32 / 32.;
        vec2(t * 119., 10. + 34. * (1. - t * t) + dy)
    };
    for (y, h, c, d) in [
        (-7., 12., 0x762517, 0x351f1b),
        (3., 6., 0xaf3925, 0x661c10),
        (9., 3., 0xdda361, 0x863818),
        (12., 2., 0x903522, 0x361d19),
        (22., 2., 0xbc4424, 0x832012),
        (31., 4., 0xe86938, 0x8f2015),
        (35., 1., 0xf9bb72, 0xfb8850),
    ] {
        a.ribbon((0..=64).map(|i| (rail(i, y + h), rail(i, y))), c, d);
    }
    for i in 1..64 {
        line(a, rail(i, 3.), rail(i, 8.), 0.74, 0x652014);
        if i % 2 == 0 {
            line(a, rail(i, 13.), rail(i, 31.), 1.7, 0xb03318);
        }
    }
    for i in (0..=64).step_by(8) {
        let v = rail(i, 0.);
        band(a, v.x - 3., v.y - 2., 6., 42., 0xe75226, 0x771c18);
        a.rect(v.x - 3., v.y, 1., 39., 0xffad72);
        a.rect(v.x - 4., v.y + 38., 8., 3., 0x354241);
        a.oval(v.x, v.y + 43., 2.9, 3., 0x485548);
        a.oval(v.x - 0.8, v.y + 44., 1., 1., 0xeec184);
        if i == 8 || i == 56 {
            band(a, v.x - 5., -1., 10., v.y, 0x671913, 0x251a19);
        }
    }
    b.finish()
}

fn roof(a: &mut Art, y: f32, r: f32, h: f32) {
    let pt = |i: i32, t: f32| {
        let u = i as f32 / 32. - 1.;
        vec2(
            u * r * (1. - 0.83 * t),
            y + h * t + r * 0.16 * u.powi(4) * (1. - t) - h * 0.22 * (PI * t).sin(),
        )
    };
    for i in 0..64 {
        let p = pt(i, 0.);
        let q = pt(i + 1, 0.);
        a.band(
            [p, q],
            [p - vec2(0., 5.), q - vec2(0., 5.)],
            0x6f3f27,
            0x231a1c,
        );
        for j in 0..4 {
            let pair = |n: i32| [pt(i, n as f32 / 4.), pt(i + 1, n as f32 / 4.)];
            let color = if i % 2 == 0 { 0x394651 } else { 0x59666d };
            a.band(
                pair(j + 1),
                pair(j),
                if j == 3 { 0x27333d } else { color },
                if j == 0 { 0x798683 } else { color },
            );
        }
        line(a, p, q, 2.3, 0x172c36);
        line(a, p + Vec2::Y, q + Vec2::Y, 0.75, 0xc9bb90);
    }
    for i in [0, 64] {
        let v = pt(i, 0.);
        a.oval(v.x, v.y + 2., 2., 4., 0x273b3e);
    }
}

pub(super) fn pagoda() -> (Mesh, Mesh, Mesh) {
    let mut b = Bank::default();
    let mut lights = Art::default();
    let a = &mut b.stone;
    // A stone plinth descends into the pond.
    a.band(
        [vec2(-84., 54.), vec2(85., 54.)],
        [vec2(-151., 0.), vec2(184., 0.)],
        0x777957,
        0x1a332b,
    );
    for i in 0..8 {
        let w = 74. - i as f32 * 2.;
        band(a, -w, 26. + i as f32 * 3., 2. * w, 3., 0xb6a78d, 0x4e4c40);
    }
    let mut y = 50.;
    for r in [89., 73., 57.] {
        let w = r * 0.60;
        band(a, -w, y, 2. * w, 44., 0x451812, 0xb74c2f);
        for j in -3..=3 {
            let x = w * j as f32 / 3.5;
            let width = w / 4.65;
            band(a, x - width * 0.5, y + 7., width, 23., 0x43302b, 0xede3c4);
            // Split the lantern light at the wooden lattice.
            for dx in [-0.45, 0.07] {
                for dy in [7., 15., 24.] {
                    lights.rect(x + width * dx, y + dy, width * 0.38, 5.7, 0xffbc60);
                }
            }
            for dy in [11., 17., 23.] {
                a.rect(x - width * 0.5, y + dy, width, 1., 0x603425);
            }
            a.rect(x, y + 7., 1., 22., 0x603425);
            a.rect(x - width * 0.55, y, 2.5, 39., 0x9b2c16);
        }
        for (dy, extra, h) in [(0., 12., 4.), (13., 11., 2.), (30., 6., 4.), (38., 14., 3.)] {
            band(
                a,
                -w - extra,
                y + dy,
                2. * (w + extra),
                h,
                0xe37344,
                0x652313,
            );
        }
        for j in -13..=13 {
            let x = (w + 10.) * j as f32 / 13.;
            a.rect(x, y + 4., 1.7, 10., 0xb04121);
            line(a, vec2(x, y + 31.), vec2(x * 1.14, y + 40.), 2., 0x8a3822);
        }
        roof(a, y + 42., r, if r > 60. { 27. } else { 42. });
        y += 57.;
    }
    a.rect(-1.6, y + 22., 3.2, 58., 0x374047);
    for j in 0..9 {
        let w = 7. - j as f32 * 0.42;
        band(
            a,
            -w,
            y + 24. + j as f32 * 4.,
            w * 2.,
            2.6,
            0xaf9865,
            0x243039,
        );
    }
    a.oval(0., y + 66., 3.8, 6., 0xa38342);
    for side in [-1., 1.] {
        for j in 0..7 {
            let x = side * (54. + j as f32 * 15.);
            let h = hash(j + 17) * 55. + 47.;
            sprig(
                &mut b.leaves,
                3,
                vec2(x, 26. + 0.5 * h),
                vec2(0.52 * h, h),
                0.,
                0x144639,
            );
            b.rock(vec2(x, 4.), 57., 21. + hash(j) * 21., j * 72 + 63);
        }
        b.shrub(vec2(side * 98., 18.), 103., 328);
        b.shrub(vec2(side * 63., 15.), 66., 99);
    }
    (b.stone.mesh(), b.leaves.mesh(), lights.mesh())
}

/// Quadratic B-splines interpolate the position and radius together. Each
/// pair of spans shares its endpoint and tangent, including through forks.
fn trunk_sections(path: &[(f32, f32, f32)]) -> Vec<(Vec2, Vec2)> {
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

fn limb(a: &mut Art, path: &[(f32, f32, f32)]) {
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

fn blossoms(a: &mut Art, base: Vec2, tip: Vec2, seed: i32) {
    for i in 0..26 {
        let p = base.lerp(tip, hash(i + seed));
        let d = Vec2::from_angle(i as f32 * 2.4) * vec2(33., 29.) * hash(i + seed + 61);
        let w = 10. + hash(i + seed + 117) * 43.;
        let color = match i {
            0..=7 => 0xca7891,
            8..=16 => 0xffacbb,
            _ => 0xffe2dd,
        };
        sprig(
            a,
            0,
            p + d + Vec2::Y * (i as f32 - 13.),
            vec2(w, w * 0.81),
            0.37 * d.y.sin(),
            color,
        );
    }
}

pub(super) fn cherry() -> (Mesh, Mesh) {
    let mut b = Bank::default();
    // Paint the main limbs last so the twigs emerge from behind the bark.
    for (i, (x, y, u, v)) in [
        (25., 220., 111., 271.),
        (90., 174., 156., 155.),
        (119., 203., 166., 236.),
        (153., 205., 230., 210.),
        (51., 155., 71., 259.),
        (51., 275., 11., 338.),
        (56., 332., 73., 394.),
        (-8., 392., 52., 440.),
        (20., 76., 74., 103.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = vec2(x, y);
        let q = vec2(u, v);
        let branch = p.lerp(q, 0.5) + vec2(9., -13.);
        b.stone.arc(p, branch, q, (7., 0.8), 0x372127);
        for k in 0..5 {
            let id = i as i32 * 53 + k;
            let end = q + vec2(37. * hash(id) - 15., 63. * hash(id + 17) - 29.);
            b.stone
                .arc(branch.lerp(q, 0.4), q, end, (2.5, 0.45), 0x512c30);
        }
        blossoms(&mut b.leaves, branch, q, i as i32 * 173);
    }
    limb(
        &mut b.stone,
        &[
            (-19., 8., 39.),
            (17., 32., 33.),
            (19., 85., 27.),
            (45., 140., 21.),
            (18., 200., 19.),
            (27., 227., 15.),
            (-14., 316., 14.),
            (-6., 370., 10.),
            (-25., 461., 5.),
        ],
    );
    limb(
        &mut b.stone,
        &[
            (24., 106., 1.),
            (34., 136., 18.),
            (53., 156., 17.),
            (91., 173., 10.),
            (116., 201., 6.),
            (152., 204., 4.),
            (204., 234., 0.9),
        ],
    );
    limb(
        &mut b.stone,
        &[
            (22., 192., 1.),
            (22., 221., 14.),
            (54., 276., 10.),
            (48., 302., 7.),
            (74., 378., 2.),
        ],
    );
    b.rock(vec2(14., -29.), 90., 39., 231);
    b.rock(vec2(56., -26.), 51., 28., 179);
    b.shrub(vec2(29., 1.), 64., 151);
    b.finish()
}

/// A separate high branch sways slowly from its off-screen hinge.
pub(super) fn canopy() -> (Mesh, Mesh) {
    let mut b = Bank::default();
    limb(
        &mut b.stone,
        &[
            (-22., -32., 13.),
            (44., 3., 10.),
            (107., 8., 7.),
            (142., 31., 6.),
            (250., 55., 1.),
        ],
    );
    for (i, (x, y, u, v)) in [
        (0., 0., 48., -47.),
        (34., 0., 75., 39.),
        (95., 8., 189., -8.),
        (125., 20., 156., 48.),
        (160., 34., 267., 19.),
        (222., 48., 319., 39.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = vec2(x, y);
        let q = vec2(u, v);
        b.stone
            .arc(p, p.lerp(q, 0.7) - Vec2::Y * 15., q, (4., 0.7), 0x493432);
        b.stone.arc(
            q,
            q + vec2(1., -9.),
            q + vec2(-4., -25.),
            (1.6, 0.6),
            0x493432,
        );
        blossoms(&mut b.leaves, p, q, i as i32 * 733);
    }
    b.finish()
}

pub(super) fn pine() -> (Mesh, Mesh) {
    let mut b = Bank::default();
    // Paint the main limbs last so the twigs emerge from behind the bark.
    for (i, (x, y, u, v)) in [
        (-35., 100., -121., 132.),
        (-31., 125., -89., 165.),
        (-12., 161., -4., 229.),
        (-47., 214., -137., 211.),
        (-39., 244., -96., 251.),
        (-40., 250., -14., 297.),
        (-62., 274., -163., 289.),
        (-83., 295., -109., 324.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = vec2(x, y);
        let q = vec2(u, v);
        b.stone
            .arc(p, p.lerp(q, 0.6) - Vec2::Y * 38., q, (9., 1.5), 0x312626);
        for j in 0..9 {
            let id = (i * 99 + j) as i32;
            let x = 86. * hash(id + 53) - 43.;
            let at = q + vec2(x, 14. * hash(id) - x.abs() * 0.31);
            line(&mut b.stone, q - vec2(-7., 13.), at, 1.4, 0x302228);
            let size = vec2(58. + hash(id + 3) * 22., 47.);
            sprig(&mut b.leaves, 2, at, size, 0.1, 0x10332c);
            sprig(
                &mut b.leaves,
                2,
                at + Vec2::Y * 9.,
                size * 0.84,
                0.04,
                if j < 6 { 0x296143 } else { 0x668b45 },
            );
        }
    }
    limb(
        &mut b.stone,
        &[
            (14., 8., 24.),
            (-38., 31., 23.),
            (-48., 105., 18.),
            (-14., 138., 15.),
            (-12., 165., 12.),
            (-51., 207., 10.),
            (-38., 251., 8.),
            (-62., 274., 6.),
            (-110., 313., 2.),
        ],
    );
    b.rock(vec2(-3., -21.), 93., 44., 198);
    b.shrub(vec2(-6., 11.), 79., 107);
    b.finish()
}

pub(super) const FLAME_Y: f32 = 79.;

pub(super) fn lantern() -> (Mesh, Mesh, Mesh) {
    let mut b = Bank::default();
    b.rock(vec2(0., 3.), 103., 32., 184);
    b.shrub(vec2(68., 7.), 79., 246);
    let a = &mut b.stone;
    for (y, r, t, h, c, d) in [
        (19., 25., 19., 9., 0x9d9884, 0x524a45),
        (28., 15., 10., 7., 0x58554e, 0x92897c),
        (35., 10., 8., 19., 0x9e998c, 0x545652),
        (54., 12., 24., 8., 0x514e44, 0x96968c),
        (62., 24., 24., 6., 0xa7a596, 0x69655d),
        (68., 17., 17., 23., 0x482e24, 0xe49748),
        (91., 28., 26., 5., 0x53534e, 0x201f22),
        (96., 36., 14., 10., 0x757268, 0x464641),
        (106., 14., 7., 8., 0xafaa96, 0x88847b),
        (114., 9., 6., 6., 0x5b5b53, 0x333b3b),
    ] {
        a.band(
            [vec2(-t, y + h), vec2(t, y + h)],
            [vec2(-r, y), vec2(r, y)],
            c,
            d,
        );
        a.band(
            [vec2(t * 0.49, y + h), vec2(t, y + h)],
            [vec2(r * 0.49, y), vec2(r, y)],
            0x343639,
            0x53524c,
        );
    }
    a.oval(0., 124., 6., 6., 0x54544f);
    let mut fire = Art::default();
    for i in -2..=2 {
        a.rect(i as f32 * 8. - 1.6, 68., 3.2, 24., 0x474742);
        if i < 2 {
            fire.rect(i as f32 * 8. + 1.6, 69., 4.8, 21., 0xffdf81);
        }
    }
    fire.disc(vec2(0., FLAME_Y), vec2(50., 42.), 0xff9e34, 0.47, 0.);
    fire.disc(vec2(0., FLAME_Y), vec2(92., 100.), 0xff8e33, 0.16, 0.);
    fire.disc(vec2(0., 21.), vec2(48., 14.), 0xffab36, 0.25, 0.);
    for i in -3..=3 {
        sprig(
            &mut b.leaves,
            1,
            vec2(i as f32 * 9., 105. - (i as f32).abs() * 2.),
            vec2(18., 10.),
            0.,
            0x808443,
        );
    }
    (b.stone.mesh(), b.leaves.mesh(), fire.mesh())
}

/// Near shore, with gaps in the reeds and low flowering azaleas.
pub(super) fn shore() -> (Mesh, Mesh) {
    let mut b = Bank::default();
    for i in 0..8 {
        let h = hash(i + 12) * 31. + 19.;
        let x = i as f32 * 21.;
        b.rock(vec2(x, -10. - x * 0.09), 52., h, 71 * i);
        for j in 0..11 {
            let n = i * 13 + j;
            let p = vec2(x, -2.);
            let v = vec2(39. * hash(n) - 11., h * (0.58 + 0.85 * hash(n + 55)));
            b.stone.arc(
                p,
                p + Vec2::Y * v.y,
                v + p,
                (2.4, 0.15),
                if j % 2 == 0 { 0x829844 } else { 0x425f32 },
            );
        }
    }
    b.shrub(vec2(33., 10.), 115., 51);
    b.finish()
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
