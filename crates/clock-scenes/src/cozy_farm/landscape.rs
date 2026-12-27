//! Fixed elevations, drawn back to front in the local frames of the two hills.
use super::{Art, band, hash, line};
use crate::botany::limb;
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

fn crown(a: &mut Art, p: Vec2, w: f32, h: f32, shade: u32) {
    a.stamp(p, vec2(w, h), 0., Rect::new(0.5, 0., 1., 0.5), shade);
}

pub(super) fn valley() -> (Mesh, Mesh) {
    let mut land = Art::default();
    let mut trees = Art::default();
    for (j, (top, low)) in [
        (0x6794b0, 0x91aeb9),
        (0x4f8089, 0x829e94),
        (0x517456, 0x98ab6c),
        (0xa1a24d, 0x6f803c),
        (0xd4ac4d, 0x836e36),
        (0x858f37, 0x475732),
    ]
    .into_iter()
    .enumerate()
    {
        let seed = j as i32 * 527;
        let ridge = |i: i32, row: usize| {
            let x = i as f32 * 6.;
            let u = row as f32;
            let y = 42. - u * 34.
                + (x * 0.012 + u * 1.42).sin() * (25. - u * 2.)
                + (x * 0.029 - u * 2.1).sin() * (8. - u)
                + hash(row as i32 * 527 + i) * (6. - u);
            vec2(x, y)
        };
        // Stop each strip just below the next crest to avoid shading
        // several hidden layers of hills behind every pixel of the field.
        land.ribbon(
            (-160..=160).map(|i| {
                let p = ridge(i, j);
                let foot = if j == 5 {
                    -165.
                } else {
                    ridge(i, j + 1).y.min(p.y) - 2.
                };
                (p, vec2(p.x, foot))
            }),
            top,
            low,
        );
        if j > 1 {
            for i in -160..160 {
                let k = seed + i;
                if j >= 3 && (i as f32 * 0.11 + j as f32).cos() > 0.43 {
                    continue;
                }
                let h = (14. + hash(k + 4) * 17.) * (j as f32 * 0.22);
                let p = ridge(i, j);
                crown(
                    &mut trees,
                    p,
                    h * 1.45,
                    h,
                    if j == 2 { 0x506b68 } else { 0x324d2a },
                );
                if i % 4 == 0 {
                    crown(
                        &mut trees,
                        p + vec2(2., h * 0.21),
                        h * 0.76,
                        h * 1.21,
                        if j == 2 { 0x6c8673 } else { 0x637537 },
                    );
                }
            }
        }
    }
    // Let groups of poplars rise from a shared hedgerow.
    for i in -11..11 {
        let x = i as f32 * 86. + hash(i + 403) * 55.;
        let y = -102. + (x * 0.012 + 5.68).sin() * 17.;
        for j in 0..3 {
            let h = 19. + hash(i * 7 + j + 2635) * 35.;
            let p = vec2(x + j as f32 * 13., y);
            crown(&mut trees, p + Vec2::Y * h * 0.38, h * 0.37, h, 0x374f32);
            crown(&mut trees, p, 30., 14., 0x506526);
        }
    }
    (land.mesh(), trees.mesh())
}

// Grass and loose stones soften the transition from masonry to open ground.
fn verge(a: &mut Art, start: f32, y: f32, span: f32, seed: i32) {
    for i in 0..10 {
        let k = seed + i;
        let x = start + span * hash(k);
        let p = vec2(x, y - hash(k + 31) * 6.);
        let h = 3. + 9. * hash(k + 83);
        if i % 3 == 0 {
            a.disc(p, vec2(9., 2.8), 0x372c1b, 0.8, 0.);
            a.oval(p.x, p.y + 1., h * 0.52, h * 0.29, 0x756045);
            a.oval(p.x, p.y + 2., h * 0.43, h * 0.19, 0xaa9260);
        }
        for j in -3..=3 {
            let lean = j as f32;
            let tip = p + vec2(lean * 2.6, h * (1. - lean.abs() * 0.14));
            a.band(
                [tip, tip + vec2(0.28, 0.)],
                [p - Vec2::X, p + Vec2::X],
                if j % 2 == 0 { 0xa59c36 } else { 0x77852c },
                0x47471e,
            );
        }
    }
}

pub(super) fn tower() -> Mesh {
    let mut a = Art::default();
    a.disc(vec2(1., -3.), vec2(105., 16.), 0x291e13, 0.8, 0.);
    // Taper the staves in perspective. Each face takes a slightly different light.
    for i in 0..36 {
        let x = |n: i32| ((n as f32 / 36. - 0.5) * std::f32::consts::PI).sin();
        let (l, r) = (x(i), x(i + 1));
        let tint = [0xb79163, 0xa77a52, 0xaa8054, 0x976449][i as usize % 4];
        a.band(
            [vec2(l * 31., 178.), vec2(r * 31., 178.)],
            [vec2(l * 55., 4.), vec2(r * 55., 4.)],
            tint,
            0x65462e,
        );
        line(
            &mut a,
            vec2(l * 31., 178.),
            vec2(l * 55., 5.),
            0.72,
            0x49301f,
        );
    }
    for row in 0..6 {
        for i in 0..10 {
            let x = -55. + 11. * i as f32;
            let off = if row % 2 == 0 { 0. } else { 4. };
            band(
                &mut a,
                x + off,
                row as f32 * 5.,
                11.,
                5.,
                [0x908570, 0xb5a78d, 0xb0a794][(row + i) % 3],
                0x484438,
            );
        }
    }
    for y in [28., 65., 115., 151., 173.] {
        let w = 57. - 0.135 * y;
        band(&mut a, -w, y, 2. * w, 4., 0x654534, 0x201f1f);
    }
    band(&mut a, -14., 0., 28., 42., 0x513025, 0x302620);
    for x in -3..4 {
        a.rect(x as f32 * 4., 0., 1., 39., 0x241f1c);
    }
    for y in [7., 33.] {
        a.rect(-13., y, 26., 2., 0x100f10);
    }
    band(&mut a, -19., 41., 38., 4., 0xaa8361, 0x4b3423);
    for y in [83., 126.] {
        band(&mut a, -9., y - 2., 18., 21., 0xd2b181, 0x916540);
        band(&mut a, -7., y, 14., 17., 0x182023, 0x54605e);
        a.rect(-0.7, y, 1.4, 17., 0xe1cda7);
        a.rect(-7., y + 8., 14., 1.2, 0xd6c7a6);
        band(&mut a, -11., y - 3., 22., 3., 0xe2c18c, 0x2f2519);
    }
    // Braced gallery, rails and a shingled cap.
    for side in [-1., 1.] {
        for x in [51., 67.] {
            line(
                &mut a,
                vec2(47. * side, 38.),
                vec2(x * side, 65.),
                4.,
                0x38291f,
            );
        }
    }
    band(&mut a, -72., 62., 144., 7., 0x875c35, 0x362419);
    for i in -7..=7 {
        a.rect(i as f32 * 10., 68., 2., 16., 0x4b3121);
    }
    band(&mut a, -71., 82., 144., 3., 0xd3b282, 0x63442f);
    for i in 0..9 {
        let u = i as f32 / 9.;
        let y = 175. + i as f32 * 4.;
        let w = 43. * (1. - u * u);
        a.band(
            [vec2(-w + 6., y + 5.), vec2(w - 6., y + 5.)],
            [vec2(-w, y), vec2(w, y)],
            0x726664,
            0x312932,
        );
    }
    verge(&mut a, -73., 1., 54., 240);
    verge(&mut a, 21., 1., 68., 381);
    a.oval(0., 212., 5., 4., 0x4d3827);
    a.mesh()
}

pub(super) fn sails() -> Mesh {
    let mut a = Art::default();
    for i in 0..4 {
        let axis = Vec2::from_angle(i as f32 * FRAC_PI_2);
        let p = |x, y| axis * x + axis.perp() * y;
        for j in 0..11 {
            let x = 26. + j as f32 * 8.;
            let w = 15. + j as f32 * 0.94;
            for k in 0..3 {
                let y = w * k as f32 / 3.;
                a.band(
                    [p(x, y + w / 3.), p(x + 8., y + w / 3.)],
                    [p(x, y), p(x + 8., y)],
                    0xfff6d8,
                    0xbca785,
                );
            }
            line(&mut a, p(x, -4.), p(x, w + 2.), 1.1, 0x754529);
        }
        for r in [0.5, 1.] {
            line(&mut a, p(26., 15. * r), p(114., 25. * r), 1.2, 0x5a3926);
        }
        line(&mut a, p(114., -3.), p(114., 26.), 2., 0x46291d);
        line(&mut a, p(4., 0.), p(118., 0.), 5., 0x46291d);
        line(&mut a, p(6., -1.), p(118., -1.), 1.5, 0xa6794a);
        line(&mut a, p(17., 0.), p(27., 14.), 2., 0x65441d);
    }
    for (r, c) in [
        (12., 0x261d17),
        (10., 0x96643a),
        (6., 0x312828),
        (4., 0xb49863),
    ] {
        a.oval(0., 0., r, r, c);
    }
    a.mesh()
}

pub(super) const LAMP: Vec2 = vec2(-52., 55.);
pub(super) fn barn() -> (Mesh, Mesh) {
    let mut a = Art::default();
    let mut lights = Art::default();
    a.disc(vec2(1., -3.), vec2(138., 16.), 0x302115, 0.86, 0.);
    // The far wall and ridge recede towards a common vanishing point.
    let front = |x: f32, y: f32| vec2(x - 28., y * (1. - x * 0.0006) + x * 0.04);
    let side = |x: f32, y: f32| front(70., y) + vec2(x * 82., x * (15. - y * 0.22));
    for j in 0..25 {
        let x = j as f32 * 3.28;
        let tint = [0x783025, 0x8a372c, 0x73211d][j % 3];
        band(
            &mut a,
            42. + x,
            3. + x * 0.18,
            3.32,
            78. - x * 0.22,
            tint,
            0x49241b,
        );
    }
    for (x, y, u, v) in [(68., 77., 43., 126.), (43., 126., 0., 149.)] {
        a.band(
            [front(x, y), side(1., y) + vec2(x - 70., 0.)],
            [front(u, v), side(1., v) + vec2(u - 70., 0.)],
            0x272c31,
            0x798184,
        );
        for k in 0..12 {
            let t = k as f32 / 11.;
            let point = |x, y| front(x, y).lerp(side(1., y) + vec2(x - 70., 0.), t);
            line(&mut a, point(x, y), point(u, v), 1.8, 0x36383b);
        }
    }
    for i in 0..28 {
        let x = i as f32 * 5. - 70.;
        let high = |x: f32| 149. - 0.535 * x.abs() - 1.25 * (x.abs() - 43.).max(0.);
        let tint = [0xcc4f33, 0xaf4229, 0xbc4932, 0xc6503c, 0xa53d2b][i % 5];
        a.band(
            [front(x, high(x)), front(x + 5., high(x + 5.))],
            [front(x, 0.), front(x + 5., 0.)],
            tint,
            0x77251b,
        );
        line(&mut a, front(x, 0.), front(x, high(x)), 0.8, 0x672319);
    }
    for side in [-1., 1.] {
        for (x, y, u, v) in [(0., 150., 44., 126.), (44., 126., 75., 71.)] {
            let (p, q) = (front(x * side, y), front(u * side, v));
            line(&mut a, p - Vec2::Y * 4., q - Vec2::Y * 4., 8., 0x5c251e);
            line(&mut a, p, q, 6., 0x2f2c29);
            line(&mut a, p - Vec2::Y * 2., q - Vec2::Y * 2., 3., 0xffe3af);
        }
        line(
            &mut a,
            front(68. * side, 0.),
            front(68. * side, 77.),
            4.,
            0xe4c598,
        );
    }
    band(&mut a, -61., -2., 67., 65., 0x221410, 0x533122);
    for y in [0., 13.] {
        band(&mut a, -45., y, 22., 12., 0xb38941, 0x6e4523);
        for i in 0..9 {
            let x = -44. + 2.5 * i as f32;
            line(&mut a, vec2(x, y), vec2(x - 1., y + 9.), 1., 0xa67833);
        }
    }
    for x in [-71., -23.] {
        band(&mut a, x, 0., 32., 61., 0x873321, 0x571f16);
        for i in 0..6 {
            a.rect(x + i as f32 * 5., 0., 1., 60., 0x471d19);
        }
        for u in [x, x + 29.] {
            a.rect(u, 0., 3., 61., 0xf1dab3);
        }
        for y in [0., 29., 58.] {
            a.rect(x, y, 32., 3., 0xebcda1);
        }
        for (u, v) in [(0., 32.), (32., 0.)] {
            line(&mut a, vec2(x + u, 1.), vec2(x + v, 60.), 2.5, 0xe4c491);
        }
    }
    for (x, y, w, h) in [
        (-28., 94., 30., 26.),
        (-80., 43., 11., 14.),
        (24., 43., 11., 14.),
    ] {
        band(
            &mut a,
            x - w / 2. - 2.,
            y - 2.,
            w + 4.,
            h + 4.,
            0xf2cf9e,
            0xb38865,
        );
        for i in 0..3 {
            for j in 0..2 {
                let u = x - w / 2. + i as f32 * w / 3.;
                let v = y + j as f32 * h / 2.;
                band(&mut a, u, v, w / 3. - 1., h / 2. - 1., 0x1b1f23, 0x74726a);
                lights.rect(u, v, w / 3. - 1., h / 2. - 1., 0xffac47);
            }
        }
    }
    band(&mut a, -92., 65., 129., 5., 0x2c1e16, 0x58251a);
    band(&mut a, -77., 61., 94., 4., 0xffedc5, 0x8a6954);
    a.rect(LAMP.x - 3., LAMP.y - 5., 6., 10., 0x241a14);
    a.rect(LAMP.x - 2., LAMP.y - 3., 4., 6., 0xffe7ad);
    lights.disc(LAMP, vec2(49., 49.), 0xff9b25, 0.39, 0.);
    lights.disc(LAMP, vec2(14., 14.), 0xffbc44, 0.91, 0.);
    lights.oval(LAMP.x, LAMP.y, 2., 3., 0xfff6a5);
    lights.shaft(LAMP, LAMP - vec2(3., 68.), 44.);
    lights.disc(LAMP - vec2(2., 56.), vec2(37., 7.), 0xffbc48, 0.52, 0.);
    verge(&mut a, -116., 0., 42., 635);
    verge(&mut a, 12., 3., 67., 460);
    (a.mesh(), lights.mesh())
}

pub(super) fn apple() -> (Mesh, Mesh) {
    let mut a = Art::default();
    let mut leaves = Art::default();
    a.disc(Vec2::ZERO, vec2(93., 13.), 0x30291e, 0.73, 0.);
    limb(
        &mut a,
        &[
            (1., 0., 16.),
            (0., 26., 11.),
            (-9., 54., 9.),
            (5., 85., 7.),
            (1., 137., 2.),
        ],
    );
    for (i, (u, v)) in [
        (-49., 104.),
        (-75., 84.),
        (-36., 148.),
        (-7., 170.),
        (47., 92.),
        (31., 144.),
        (60., 119.),
    ]
    .into_iter()
    .enumerate()
    {
        let tip = vec2(u, v);
        limb(
            &mut a,
            &[
                (-6., 48., 6.),
                (u * 0.65, 68., 5.),
                (u * 0.62, v - 17., 3.),
                (u, v, 1.),
            ],
        );
        for j in 0..16 {
            let k = i as i32 * 23 + j;
            let x = hash(k + 13) * 63. - 31.;
            let p = tip + vec2(x, hash(k + 64) * 40. - x.abs() * 0.46 - 6.);
            let size = 26. + hash(k + 95) * 34.;
            let c = [0x173727, 0x245334, 0x427133, 0x7b9836][j as usize / 4];
            crown(&mut leaves, p, size, size * 0.83, c);
        }
    }
    for i in 0..17 {
        crown(
            &mut leaves,
            vec2(hash(i + 76) * 97. - 46., -1. + hash(i) * 4.),
            33.,
            13.,
            0x606929,
        );
    }
    (a.mesh(), leaves.mesh())
}

pub(super) fn fence() -> Mesh {
    let mut a = Art::default();
    for j in 0..7 {
        let x = -146. + j as f32 * 52.;
        for y in [13., 29.] {
            band(&mut a, x, y, 53., 5., 0xc59a61, 0x584334);
            a.rect(x, y + 5., 53., 1., 0xeecd8c);
        }
        band(&mut a, x, -1., 7., 42., 0x977251, 0x523729);
        a.rect(x, 0., 2., 41., 0xcdad79);
        a.oval(x + 3., 41., 4., 1.3, 0xdfb985);
        for y in [15., 31.] {
            a.oval(x + 3., y, 1., 1., 0x372b29);
        }
    }
    a.mesh()
}

/// A small sheaf has one pivot. Individual awns still catch light at different angles.
pub(super) fn wheat(seed: i32) -> Mesh {
    let mut a = Art::default();
    for i in 0..14 {
        let k = seed * 83 + i;
        let x = hash(k) * 112. - 56.;
        let root = vec2(x, 0.);
        let tip = root + vec2(19. * hash(k + 18) - 9., 26. + hash(k + 37) * 54.);
        let axis = Vec2::from_angle(hash(k + 74) * 1.35 - 0.76).rotate(Vec2::Y);
        let n = axis.perp();
        let c = [0xc89238, 0xe5b155, 0xf3cc70, 0xb97b2b][i as usize % 4];
        a.arc(root, tip - axis * 21., tip + axis * 2., (1.8, 0.83), c);
        a.arc(
            root.lerp(tip, 0.4),
            root + vec2(-8., 42.),
            root + vec2(-22., 30.),
            (2., 0.2),
            0xba8c37,
        );
        line(&mut a, tip, tip + axis * 19., 1., 0xb07324);
        for j in 0..8 {
            let p = tip + axis * (j as f32 * 2.);
            for side in [-1., 1.] {
                let r = n * side;
                let q = p + r * (2.6 - j as f32 * 0.12) + axis * 5.;
                a.band(
                    [p, p + r * 1.1],
                    [q - r * 0.5, q + r * 0.5],
                    0x915918,
                    if side > 0. { 0xffde84 } else { c },
                );
                if j % 2 == 0 {
                    line(&mut a, q, q + axis * 10. + r * 2.5, 0.4, 0xffdc84);
                }
            }
        }
    }
    a.mesh()
}

pub(super) fn flowers() -> Mesh {
    let mut a = Art::default();
    for i in 0..84 {
        let p = vec2(165. * hash(i), 0.);
        let h = (16. + 41. * hash(i + 116)) * (1. - p.x / 210.);
        let u = vec2(hash(i + 175) * 32. - 16., h);
        a.leaf(
            p,
            u,
            2.1,
            3.,
            false,
            [0x56691e, 0x85882b, 0xc79f46][i as usize % 3],
        );
    }
    for i in 0..18 {
        let x = 9. + hash(i + 4) * 138.;
        let p = vec2(x, 25. + hash(i + 38) * 47. - 0.13 * x);
        a.arc(
            vec2(x - 8., 0.),
            p - vec2(-6., 20.),
            p,
            (1.7, 0.86),
            0x62721e,
        );
        let (color, petals, w) = match i % 4 {
            0 => (0x4865c2, 8, 3.7),
            1 => (0xd93a17, 5, 5.3),
            _ => (0xbd6578, 7, 2.5),
        };
        let w = w * (0.67 + hash(i + 81) * 0.44);
        let tilt = hash(i + 104) * 0.48 + 0.33;
        for j in 0..petals {
            let axis = Vec2::from_angle(j as f32 * TAU / petals as f32);
            let q = p + axis * vec2(w, tilt * w);
            a.oval(q.x, q.y, w * 0.73, w * tilt * 0.82, color);
            if axis.y > 0. {
                a.disc(
                    q + Vec2::Y * w * 0.24,
                    vec2(w * 0.6, w * 0.35),
                    0xffdeb1,
                    0.54,
                    0.,
                );
            }
        }
        a.oval(
            p.x,
            p.y,
            w * 0.48,
            w * 0.45,
            if i % 4 == 1 { 0x3c2423 } else { 0xffdd92 },
        );
    }
    a.mesh()
}

pub(super) fn insect(moth: bool) -> Mesh {
    let mut a = Art::default();
    a.oval(0., 0., 4., 2.2, 0x30231a);
    for x in [-2., 0.] {
        a.rect(x, -1.7, 1., 3.4, 0xfac24a);
    }
    for side in [-1., 1.] {
        a.disc(
            vec2(2. * side, 3.),
            vec2(2.3, 3.4),
            if moth { 0xffda88 } else { 0xfffbea },
            0.92,
            0.55,
        );
    }
    a.mesh()
}
