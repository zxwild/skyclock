//! The far coppice is fixed in world space. The near trunks frame the
//! viewport, with a separate wind pivot for each overhanging branch.
use super::plants::Brush::*;
use crate::art::{Art, hash};
use crate::botany::trunk_sections;
use bevy::prelude::*;

pub(super) fn grove(near: bool) -> (Mesh, Mesh) {
    let mut a = Art::default();
    let mut b = Art::default();
    let n = if near { 26 } else { 46 };
    for i in 0..n {
        let k = i * 173 + if near { 758 } else { 82 };
        let x = -960. + 1920. * (i as f32 + hash(k) * 0.95) / n as f32;
        let base = if near { -149. } else { -107. };
        let h = if near {
            227. + 190. * hash(k + 3)
        } else {
            176. + 152. * hash(k + 3)
        };
        let p = vec2(x, base);
        let q = p + vec2(87. * (hash(k + 1) - 0.5), h);
        let w = if near {
            5. + hash(k + 2) * 17.
        } else {
            2. + hash(k + 2) * 9.
        };
        let stem = if near { 0x192e27 } else { 0x486963 };
        let col = if near {
            [0x255141, 0x436335, 0x628a39, 0x244b3c]
        } else {
            [0x467262, 0x578864, 0x789b57, 0x59946d]
        };
        let curve = p.lerp(q, 0.56) + Vec2::X * (hash(k + 6) - 0.5) * 39.;
        a.arc(p, curve, q, (w, w * 0.31), stem);
        a.arc(
            p + Vec2::X * w * 0.34,
            curve + Vec2::X * w * 0.22,
            q,
            (w * 0.16, 0.23),
            0x736846,
        );
        for j in 0..4 {
            let t = 0.43 + 0.15 * j as f32;
            let joint = p.lerp(curve, t).lerp(curve.lerp(q, t), t);
            let side = if j % 2 == 0 { 1. } else { -1. };
            let tip = joint
                + vec2(
                    side * (22. + hash(k + j + 9) * 49.),
                    h * (0.1 + 0.06 * hash(k + j + 90)),
                );
            a.arc(
                joint,
                joint.lerp(tip, 0.54) - Vec2::Y * 19.,
                tip,
                (w * 0.38, 0.45),
                stem,
            );
            if j == 1 || j == 3 || (j == 0 && hash(k + 11) > 0.66) {
                let size = 55. + 72. * hash(k + 23 + j);
                Crown.paint(
                    &mut b,
                    tip,
                    vec2(size, size * 0.67),
                    0.34 * side,
                    col[j as usize],
                );
            }
        }
        Crown.paint(
            &mut b,
            q,
            vec2(107., 96.),
            hash(k + 42),
            col[i as usize % 4],
        );
    }
    // A broken sunlit edge to the understorey, at different depths.
    for i in 0..68 {
        let k = i * 151 + if near { 143 } else { 61 };
        let p = vec2(-954. + 28. * i as f32, if near { -129. } else { -82. });
        let r = 32. + hash(k) * 51.;
        Crown.paint(
            &mut b,
            p + Vec2::Y * hash(k + 2) * 29.,
            vec2(73., r),
            hash(k + 5),
            if near {
                [0x2d5632, 0x557827, 0x738e2b][i as usize % 3]
            } else {
                0x80a261
            },
        );
    }
    (a.mesh(), b.mesh())
}

// Store radial distance across a limb and distance down its spine in the UVs.
// This keeps the ridges and knots parallel to the bark all the way around a bend.
fn limb(a: &mut Art, path: &[(f32, f32, f32)], seed: f32) {
    let sections = trunk_sections(path);
    let mut prev = sections[0].0;
    let mut length = 0.;
    for (j, (p, n)) in sections.into_iter().enumerate() {
        length += prev.distance(p);
        prev = p;
        let ink = [n.length(), seed, 0., if j == 0 { 0. } else { 1. }];
        a.vertex(p - n, vec2(0., -length), ink);
        let end = a.vertex(p + n, vec2(1., -length), ink);
        if j > 0 {
            a.strip(end);
        }
    }
}

pub(super) fn oak() -> (Mesh, Mesh) {
    let mut a = Art::default();
    let mut b = Art::default();
    let limbs: &[&[(f32, f32, f32)]] = &[
        &[
            (29., -26., 47.),
            (113., -1., 35.),
            (190., 40., 22.),
            (209., 115., 18.),
            (282., 152., 9.),
            (302., 211., 1.),
        ],
        &[
            (185., 43., 18.),
            (261., 69., 9.),
            (304., 66., 6.),
            (360., 117., 1.),
        ],
        &[(68., -54., 48.), (-16., 53., 36.), (-61., 143., 10.)],
        &[
            (43., -219., 94.),
            (54., -153., 63.),
            (38., -87., 53.),
            (64., 24., 55.),
            (11., 115., 42.),
            (32., 205., 34.),
            (-14., 297., 26.),
            (52., 421., 14.),
        ],
        &[
            (24., 101., 39.),
            (12., 180., 28.),
            (84., 254., 21.),
            (149., 245., 13.),
            (196., 302., 9.),
            (277., 346., 2.),
        ],
        &[
            (76., 244., 19.),
            (128., 289., 14.),
            (107., 365., 10.),
            (176., 413., 2.),
        ],
        &[
            (31., -87., 30.),
            (43., -166., 31.),
            (117., -156., 19.),
            (147., -205., 13.),
            (209., -213., 6.),
            (263., -250., 1.),
        ],
        &[
            (46., -143., 30.),
            (64., -191., 22.),
            (105., -216., 15.),
            (82., -246., 6.),
            (135., -257., 1.),
        ],
        &[
            (39., -134., 28.),
            (11., -180., 24.),
            (-14., -230., 20.),
            (-65., -239., 2.),
        ],
        &[
            (37., -166., 21.),
            (8., -221., 15.),
            (55., -234., 8.),
            (73., -270., 1.),
        ],
    ];
    for (i, path) in limbs.iter().enumerate() {
        limb(&mut a, path, i as f32 * 0.91);
    }
    for (i, (x, y)) in [
        (265., 134.),
        (315., 91.),
        (196., 74.),
        (282., 188.),
        (141., 253.),
        (39., 192.),
        (121., 325.),
        (217., 329.),
        (3., 331.),
        (20., -180.),
        (92., -159.),
        (154., -200.),
    ]
    .into_iter()
    .enumerate()
    {
        let moss = i >= 9;
        for j in 0..if moss { 7 } else { 10 } {
            let k = i as i32 * 135 + j;
            let d = Vec2::from_angle(j as f32 * 2.4) * hash(k + 847).sqrt();
            let r = if moss { 0.32 } else { 1. };
            let size = r * (37. + 65. * hash(k + 41));
            let p = vec2(x, y) + r * d * vec2(73., 49.);
            let col = if d.y < -0.5 {
                0x103825
            } else if d.y > 0.42 {
                0x829c27
            } else {
                [0x2c5a21, 0x4f781e, 0x214725][j as usize % 3]
            };
            Crown.paint(&mut b, p, vec2(size, size * 0.65), hash(k + 12) - 0.48, col);
        }
    }
    (a.mesh(), b.mesh())
}

pub(super) fn canopy(right: bool) -> (Mesh, Mesh) {
    let mut a = Art::default();
    let mut b = Art::default();
    // Local coordinates extend inward from each upper corner.
    limb(
        &mut a,
        &[
            (-45., -42., 23.),
            (44., -17., 14.),
            (111., -61., 9.),
            (195., -23., 5.),
            (296., -41., 1.),
        ],
        2.,
    );
    for j in 0..11 {
        let k = j * 29 + if right { 532 } else { 74 };
        let x = j as f32 * 25.;
        let y = -32. - 12. * (x * 0.026 - 1.).sin();
        let end = vec2(
            x + 58.,
            y + if j % 2 == 0 {
                -27. - 67. * hash(k)
            } else {
                67.
            },
        );
        limb(
            &mut a,
            &[(x, y, 4.), (x + 47., y - 11., 2.), (end.x, end.y, 0.3)],
            j as f32,
        );
        for l in [0, 2, 4] {
            let p = end + vec2(hash(k + 21 + l) - 0.5, hash(k + l) - 0.29) * 86.;
            let tone = [
                0x184524, 0x27611b, 0x618e22, 0x97ad26, 0x46771f, 0x2a4c16, 0x376421,
            ][l as usize];
            Crown.paint(&mut b, p, vec2(106., 82.), hash(k + l) * 0.85, tone);
        }
        Twig.paint(
            &mut b,
            end - Vec2::Y * 34.,
            vec2(85., 84.),
            -hash(k + 21),
            if j % 2 == 0 { 0x668126 } else { 0x294c1a },
        );
    }
    (a.mesh(), b.mesh())
}

pub(super) fn birches() -> (Mesh, Mesh) {
    let mut a = Art::default();
    let mut b = Art::default();
    for (i, (base, tip, r)) in [(24., 104., 28.), (94., -22., 15.), (128., 228., 11.)]
        .into_iter()
        .enumerate()
    {
        let path = [
            (base, -185., r * 1.38),
            (base + 8., -94., r),
            (base * 0.7 + tip * 0.3, 88., r * 0.81),
            (tip, 253., r * 0.62),
            (tip - 26., 405., r * 0.29),
        ];
        let spine = trunk_sections(&path);
        for j in 0..6 {
            let k = i as i32 * 127 + j;
            let joint = spine[4 + j as usize * 2 + i].0;
            let x = joint.x;
            let y = joint.y + hash(k + 357) * 16.;
            let ex = x + if j % 2 == 0 {
                54. + hash(k + 49) * 62.
            } else {
                -51.
            };
            let ey = y + 37. + 86. * hash(k + 32);
            limb(
                &mut a,
                &[(x, y, 5.3), (x.lerp(ex, 0.65), y + 25., 3.1), (ex, ey, 0.5)],
                j as f32,
            );
            for l in 0..3 {
                let p = vec2(
                    ex + hash(k + 83 * l) * 93. - 33.,
                    ey + hash(k + 69 * l) * 55. - 22.,
                );
                Crown.paint(
                    &mut b,
                    p,
                    vec2(92., 65.),
                    hash(k + l) - 0.3,
                    [0x28542a, 0x648930, 0x3f7921][l as usize % 3],
                );
            }
        }
        limb(&mut a, &path, i as f32 + 4.);
    }
    for j in 0..20 {
        let p = vec2(8. * j as f32, -171. + hash(j + 51) * 16.);
        Crown.paint(
            &mut b,
            p,
            vec2(76., 56.),
            hash(j + 31),
            [0x254622, 0x678933, 0x3e6019][j as usize % 3],
        );
    }
    (a.mesh(), b.mesh())
}
