//! Alpine cut-paper illustrations. Each layer is tessellated once.
use crate::art::Art;
use bevy::prelude::*;
use std::f32::consts::TAU;

fn noise(i: i32) -> f32 {
    let x = (i as u32).wrapping_mul(0x9e3779b9);
    let x = (x ^ (x >> 16)).wrapping_mul(0x85ebca6b);
    (x >> 8) as f32 / 16777216.
}

pub fn sky_disc(moon: bool) -> Mesh {
    let mut a = Art::default();
    let c = if moon { 0xcbefff } else { 0xfff4af };
    for (r, opacity) in [(109., 0.07), (68., 0.16), (45., 0.22)] {
        a.disc(Vec2::ZERO, Vec2::splat(r), c, opacity, 0.);
    }
    a.oval(0., 0., 29., 29., if moon { 0xf3fcff } else { 0xffffdb });
    if moon {
        for (x, y, r) in [
            (-12., 10., 6.),
            (-9., -3., 3.),
            (11., -9., 8.),
            (17., 3., 3.),
        ] {
            a.oval(x, y, r, r * 0.9, 0xdceaf5);
        }
    }
    a.mesh()
}

pub fn cloud() -> Mesh {
    let mut a = Art::default();
    for (x, y, r, h) in [
        (-79., 0., 56., 10.),
        (-34., 8., 54., 19.),
        (5., 15., 45., 29.),
        (39., 7., 42., 17.),
        (78., 1., 44., 9.),
    ] {
        a.disc(vec2(x, y), vec2(r * 1.25, h * 1.32), 0xd8e7f5, 0.84, 0.);
        a.disc(vec2(x - 3., y + 3.), vec2(r, h), 0xfffcf3, 0.98, 0.05);
    }
    a.disc(vec2(9., -2.), vec2(135., 12.), 0xc9def4, 0.72, 0.);
    a.mesh()
}

// A broken ridge with a snow cornice and alternating spurs descending
// from the crest. Each spur has a lit plane and a blue occluded face.
fn massif(a: &mut Art, x: f32, y: f32, w: f32, h: f32, seed: i32, far: bool) {
    let floor = y - h;
    let shade = if far {
        [0x859dc4, 0x9dbddd, 0xd1e2f6, 0xf6f8fc]
    } else {
        [0x475683, 0x7184a5, 0xa4c7ea, 0xfff9ef]
    };
    let peak = (x, y);
    let foot = (x - w * 0.22, floor);
    for side in [-1., 1.] {
        let lit = side < 0.;
        let (stone, snow) = if lit {
            (shade[1], shade[3])
        } else {
            (shade[0], shade[2])
        };
        let project = |i: i32| {
            let k = i as f32 / 21.;
            let bend = (k * 17. + seed as f32).sin() * 0.035;
            (
                x + w * side * (k + bend * k),
                y - h * (k + (noise(43 * seed + i) * 0.14 - 0.07) * k.sqrt() + bend * k),
            )
        };
        for i in 0..21 {
            let (p, q) = (project(i), project(i + 1));
            a.poly(&[foot, p, q], stone);
            let depth = |j: i32| 0.06 + noise(j + seed * 31) * 0.38;
            let down = |p: (f32, f32), j: i32| {
                (
                    p.0 + (foot.0 - p.0) * depth(j),
                    p.1 + (floor - p.1) * depth(j),
                )
            };
            let (u, v) = (down(p, i), down(q, i + 1));
            if i < 11 {
                a.poly(&[p, q, v], snow);
                a.poly(&[p, v, u], snow);
            }
            if i > 0 && i < 16 {
                let k = noise(113 * seed + i * 7);
                let tip = (
                    q.0 + w * side * (0.04 + k * 0.17),
                    (q.1 - h * (0.2 + k * 0.3)).max(floor),
                );
                a.poly(&[p, q, tip], if i < 8 { shade[2] } else { shade[1] });
                a.poly(
                    &[p, tip, (tip.0 - side * 0.093 * w, tip.1)],
                    if i < 6 && lit { shade[3] } else { shade[0] },
                );
                if i < 10 {
                    a.poly(
                        &[p, ((q.0 + p.0) * 0.5, q.1), (tip.0, tip.1 + h * 0.08)],
                        snow,
                    );
                }
            }
        }
    }
    let mut crag = peak;
    for i in 1..10 {
        let next = (
            x - (0.03 * i as f32 + noise(seed + i) * 0.075) * w,
            y - h * i as f32 * 0.091,
        );
        a.poly(
            &[
                crag,
                next,
                (
                    next.0 + w * (0.06 + noise(i + seed) * 0.13),
                    next.1 - h * 0.11,
                ),
            ],
            if i < 4 { shade[2] } else { shade[0] },
        );
        a.poly(
            &[crag, next, (next.0 - w * 0.095, next.1 - h * 0.078)],
            if i < 6 { shade[3] } else { shade[1] },
        );
        crag = next;
    }
}

pub fn peaks() -> Mesh {
    let mut a = Art::default();
    a.rect(-1000., -250., 2000., 266., 0x9bb1cf);
    for i in -6..=6 {
        massif(
            &mut a,
            i as f32 * 152.,
            62. + noise(i + 71) * 105.,
            170.,
            230.,
            i + 17,
            true,
        );
    }
    for (i, (x, y, w, h)) in [
        (-732., 179., 274., 374.),
        (726., 248., 220., 437.),
        (-267., 146., 211., 318.),
        (316., 158., 223., 347.),
        (-475., 256., 246., 433.),
        (504., 212., 213., 402.),
        (-620., 104., 203., 292.),
        (659., 132., 208., 320.),
    ]
    .into_iter()
    .enumerate()
    {
        massif(&mut a, x, y, w, h, i as i32 + 5, false);
    }
    a.mesh()
}

fn pine(a: &mut Art, x: f32, y: f32, h: f32, c: u32, lit: u32) {
    a.rect(x - h * 0.027, y, h * 0.054, h * 0.85, 0x513a38);
    for i in 0..5 {
        let k = i as f32;
        let r = h * (0.216 - k * 0.031);
        let b = y + h * (0.14 + k * 0.14);
        let top = (x, b + h * (0.39 - k * 0.023));
        a.poly(&[(x - r, b), (x, b + 0.05 * h), (x + r, b), top], c);
        a.poly(&[(x - r, b), (x - r * 0.19, b + 0.066 * h), top], lit);
        if h > 60. {
            for s in [-1., 1.] {
                a.poly(
                    &[
                        (x + s * r, b),
                        (x + s * 0.78 * r, b + 0.018 * h),
                        (x + s * 1.14 * r, b - 0.047 * h),
                    ],
                    c,
                );
                a.poly(
                    &[
                        top,
                        (x + s * r * 0.32, b + 0.13 * h),
                        (x + s * r * 0.91, b + 0.096 * h),
                    ],
                    if s < 0. { lit } else { c },
                );
            }
        }
    }
}

pub fn forest() -> Mesh {
    let mut a = Art::default();
    for (k, (dark, light)) in [
        (0x4a7290, 0x679094),
        (0x286371, 0x3d7c76),
        (0x184653, 0x286361),
    ]
    .into_iter()
    .enumerate()
    {
        let mut last = None;
        for i in -86..=86 {
            let x = i as f32 * 11.;
            let y = -144. + (x.abs() * 0.22).min(135.) + 25. * (x * 0.011 + k as f32 * 1.7).sin()
                - k as f32 * 36.;
            if let Some((px, py)) = last {
                a.poly(&[(px, -255.), (x, -255.), (x, y), (px, py)], dark);
            }
            last = Some((x, y));
            let h = 9. + noise(11 * i + k as i32) * 23. + k as f32 * 6.;
            a.poly(&[(x - 8., y - 3.), (x + 8., y - 4.), (x, y + h)], dark);
            a.poly(&[(x - 5., y + 6.), (x, y + h), (x + 1., y + 10.)], light);
        }
    }
    a.mesh()
}

pub fn grove() -> Mesh {
    let mut a = Art::default();
    for (x, h) in [
        (-36., 95.),
        (33., 125.),
        (12., 173.),
        (-13., 144.),
        (51., 70.),
    ] {
        pine(&mut a, x, 0., h, 0x103e41, 0x30705a);
    }
    a.mesh()
}

fn stone(a: &mut Art, x: f32, y: f32, r: f32) {
    a.poly(
        &[
            (x - r, y),
            (x - r * 0.8, y + r * 0.54),
            (x - r * 0.36, y + r * 0.76),
            (x + r * 0.55, y + r * 0.65),
            (x + r, y),
        ],
        0x536576,
    );
    a.poly(
        &[
            (x - r, y),
            (x - r * 0.36, y + r * 0.76),
            (x + r * 0.55, y + r * 0.65),
            (x, y + r * 0.44),
        ],
        0xb3c0b8,
    );
    a.poly(
        &[
            (x, y + r * 0.44),
            (x + r * 0.55, y + r * 0.65),
            (x + r, y),
            (x + r * 0.13, y),
        ],
        0x82919a,
    );
}

fn flower(a: &mut Art, x: f32, y: f32, r: f32, color: u32) {
    for j in 0..7 {
        let v = Vec2::from_angle(TAU * j as f32 / 7.);
        let p = vec2(x, y);
        let u = v.perp() * r * 0.24;
        let tip = p + v * r;
        let mid = p + v * r * 0.58;
        a.poly(
            &[
                (x, y),
                (mid.x - u.x, mid.y - u.y),
                (tip.x, tip.y),
                (mid.x + u.x, mid.y + u.y),
            ],
            color,
        );
    }
    a.oval(x, y, r * 0.32, r * 0.31, 0xffb830);
}

/// The lake narrows into a winding outlet between two flower meadows.
pub fn meadow() -> Mesh {
    let mut a = Art::default();
    for side in [-1., 1.] {
        let mut last = None;
        for i in 0..=52 {
            let t = i as f32 / 52.;
            let y = -177. - t * 200.;
            let edge = side * (410. * (1. - t).powi(3) + 56. + 20. * (t * 13.).sin())
                + 87. * (t * 11.).sin();
            let outer = 980. * side;
            if let Some((px, py)) = last {
                for (dx, c) in [
                    (0., 0xbfe8df),
                    (5., 0x418684),
                    (11., 0x468a55),
                    (24., 0x84bc52),
                    (52., 0x639e39),
                ] {
                    let d = side * dx;
                    a.poly(&[(px + d, py), (outer, py), (outer, y), (edge + d, y)], c);
                }
            }
            last = Some((edge, y));
            if i % 3 == 0 && i > 8 {
                stone(&mut a, edge + side * 7., y, 3. + noise(i) * 7.);
            }
        }
        for i in 1..140 {
            let x = side * (190. + noise(i * 17) * 610.);
            let y = -357. + noise(i * 71) * 98.;
            let r = 1. + noise(11 * i) * 5.;
            a.poly(
                &[(x - r, y), (x, y + r * 0.35), (x + r * 2., y)],
                if i % 2 == 0 { 0x96bf4b } else { 0x478536 },
            );
        }
    }
    a.mesh()
}

pub fn wildflowers() -> Mesh {
    let mut a = Art::default();
    for i in 0..55 {
        let x = 2. + noise(i + 92) * 278.;
        let y = noise(17 * i) * 21. - 17.;
        let h = noise(13 * i) * 31. + 5.;
        let c = if i % 2 == 0 { 0x235f3c } else { 0x398046 };
        a.poly(&[(x - 3., y), (x + h * 0.35, y + h), (x + 2., y)], c);
        a.poly(&[(x - 1., y), (x - h * 0.47, y + h * 0.65), (x + 3., y)], c);
        if i % 2 == 0 {
            flower(
                &mut a,
                x + h * 0.35,
                y + h,
                3. + h * 0.13,
                [0xffeed9, 0xf5faff, 0xff9270, 0xb7a6ff, 0xffcc40][i as usize % 5],
            );
        }
    }
    a.mesh()
}

// Local origin is the sill of the chalet. The smoke and lamps use the same frame.
pub const CHIMNEY: Vec2 = Vec2::new(-43., 116.);
pub fn chalet(lights: bool) -> Mesh {
    let mut a = Art::default();
    if !lights {
        a.oval(-4., -2., 115., 16., 0x427640);
        for i in 0..10 {
            let t = i as f32 / 9.;
            let x = 12. + 43. * (t * 4.).sin();
            a.oval(x, -7. - 65. * t, 10. + t * 7., 2. + t * 1.6, 0xe5c495);
        }
        for i in -9..=8 {
            if (-3..=4).contains(&i) {
                continue;
            }
            let x = i as f32 * 18.;
            a.rect(x, -20., 4., 24., 0x633923);
            a.rect(x, -10., 18., 3., 0x995635);
            a.rect(x, -17., 18., 3., 0x995635);
            a.rect(x, -8., 18., 1., 0xffcb82);
        }
        a.rect(-65., 0., 130., 28., 0x908479);
        for i in -4..4 {
            for j in 0..3 {
                a.rect(
                    i as f32 * 15. + (j % 2) as f32 * 4.,
                    j as f32 * 8.,
                    14.,
                    7.,
                    0xc9b89c,
                );
            }
        }
        a.rect(-65., 23., 130., 56., 0x62352b);
        for j in 0..10 {
            a.rect(
                -67.,
                25. + j as f32 * 5.4,
                134.,
                4.6,
                if j % 2 == 0 { 0xac5734 } else { 0xbf7341 },
            );
        }
        a.poly(&[(-65., 73.), (0., 114.), (65., 73.)], 0x80422b);
        for x in [-64., -46., -17., 14., 42., 60.] {
            a.rect(x, 0., 5., 73., 0x502e24);
        }
        a.rect(-50., 82., 14., 34., 0x844437);
        for i in 0..5 {
            a.rect(-49., 87. + i as f32 * 6., 11., 4., 0xc66a47);
        }
        a.rect(-53., 113., 20., 5., 0x54302d);
        a.rect(-52., 117., 18., 3., 0xfff4de);
        for s in [-1., 1.] {
            let roof = |p: f32| s * p;
            a.poly(
                &[(0., 121.), (roof(83.), 72.), (roof(79.), 60.), (0., 107.)],
                0x4b2925,
            );
            a.poly(
                &[(0., 124.), (roof(85.), 75.), (roof(83.), 69.), (0., 117.)],
                0xb54228,
            );
            for j in 0..12 {
                let x = j as f32 * 6.8;
                a.arc(
                    vec2(roof(x), 124. - x * 0.58),
                    vec2(roof(x + 1.), 121. - x * 0.58),
                    vec2(roof(x + 2.), 117. - x * 0.58),
                    (2., 1.),
                    0xf98a4b,
                );
            }
            a.arc(
                vec2(0., 113.),
                vec2(s * 44., 88.),
                vec2(s * 84., 65.),
                (2.4, 2.4),
                0xffd899,
            );
        }
        a.rect(-12., 0., 24., 37., 0x492725);
        a.rect(-9., 1., 18., 33., 0x7e402b);
        a.oval(6., 16., 1.6, 1.6, 0xffc258);
        a.rect(-16., -2., 32., 4., 0xd7c59e);
        a.rect(-71., 40., 142., 6., 0x482920);
        for i in -9..=9 {
            let x = i as f32 * 7.5;
            a.rect(x - 1., 46., 2.5, 12., 0x6b3721);
            a.oval(x, 52., 2.5, 3., 0xea9753);
        }
        a.rect(-72., 56., 144., 3., 0x663321);
        a.rect(-72., 58., 144., 1.8, 0xffc478);
    }
    for (x, y) in [
        (-33., 17.),
        (33., 17.),
        (-30., 68.),
        (30., 68.),
        (0., 90.),
        (0., 68.),
    ] {
        if lights {
            a.disc(vec2(x, y), Vec2::splat(24.), 0xff992b, 0.59, 0.);
        } else {
            a.rect(x - 11., y - 10., 22., 21., 0x422329);
            a.rect(x - 16., y - 9., 5., 18., 0x184738);
            a.rect(x + 11., y - 9., 5., 18., 0x184738);
            a.rect(x - 14., y - 11., 28., 3., 0xffb666);
            if y < 50. {
                for i in 0..6 {
                    a.oval(x - 11. + i as f32 * 4., y - 10., 4., 3., 0x386330);
                    a.oval(
                        x - 10. + i as f32 * 4.,
                        y - 8. + (i % 2) as f32 * 2.,
                        2.1,
                        2.,
                        0xff5044,
                    );
                }
            }
        }
        for u in [-8., 1.] {
            for v in [-7., 1.] {
                a.rect(
                    x + u,
                    y + v,
                    7.,
                    7.,
                    if lights { 0xffdf7c } else { 0x87b5b5 },
                );
            }
        }
    }
    if lights {
        a.disc(vec2(86., 29.), Vec2::splat(35.), 0xffb326, 0.68, 0.);
    } else {
        a.rect(84., -10., 4., 35., 0x472929);
        a.rect(80., 23., 12., 14., 0x313444);
        a.poly(&[(77., 36.), (86., 44.), (95., 36.)], 0x33333c);
    }
    a.rect(82., 25., 8., 10., if lights { 0xffee89 } else { 0xffc05f });
    a.mesh()
}

pub fn ledge(lights: bool) -> Mesh {
    let mut a = Art::default();
    if !lights {
        // Split the wet rock face into irregular, overlapping shelves.
        a.poly(
            &[
                (-165., 0.),
                (-85., 127.),
                (11., 155.),
                (98., 159.),
                (310., 206.),
                (310., 0.),
            ],
            0x364859,
        );
        for (i, (x, y, w, h)) in [
            (-60., 134., 58., 96.),
            (-12., 151., 43., 101.),
            (24., 157., 29., 124.),
            (93., 167., 44., 101.),
            (156., 184., 54., 129.),
            (215., 195., 48., 94.),
            (268., 204., 50., 118.),
            (-63., 94., 64., 86.),
            (-2., 83., 39., 73.),
            (108., 117., 42., 108.),
            (176., 94., 60., 96.),
            (262., 115., 68., 122.),
            (10., 46., 27., 47.),
            (91., 60., 32., 65.),
        ]
        .into_iter()
        .enumerate()
        {
            let k = noise(i as i32 + 33);
            let foot = x - w * (0.33 + k * 0.59);
            let base = y - h;
            let edge = x + w * (0.14 + k * 0.34);
            let mid = y - h * (0.26 + 0.38 * k);
            a.poly(
                &[
                    (x - w, y - 17.),
                    (x, y),
                    (x + w, y - 6.),
                    (x + w * 0.72, mid),
                    (x + w * 0.4, base),
                    (foot, base + 8.),
                ],
                0x49566a,
            );
            a.poly(
                &[
                    (x - w, y - 17.),
                    (x, y),
                    (edge, y - 7.),
                    (x - 0.24 * w, mid),
                    (foot, base + 8.),
                ],
                if i % 3 == 0 { 0x82929a } else { 0x697987 },
            );
            a.poly(
                &[(edge, y - 7.), (x + w, y - 6.), (x - 0.24 * w, mid)],
                0x596575,
            );
            a.poly(
                &[
                    (foot, base + 8.),
                    (x - 0.24 * w, mid),
                    (x + 0.34 * w, mid + 8.),
                ],
                0x384a5c,
            );
            a.poly(
                &[
                    (x - w, y - 17.),
                    (x, y + 2.),
                    (x + w, y - 6.),
                    (x - 0.24 * w, y - 10.),
                ],
                0x608345,
            );
            a.poly(
                &[
                    (x - w, y - 17.),
                    (x, y + 3.),
                    (x + 0.47 * w, y - 2.),
                    (x - 0.26 * w, y - 4.),
                ],
                0x94b952,
            );
            if i < 7 || i == 9 {
                for j in 0..4 {
                    let dx = (j as f32 - 1.5) * 0.33 * w;
                    if (x + dx - 45.).abs() > 24. {
                        pine(
                            &mut a,
                            x + dx,
                            y - 2. - dx.abs() * 0.22,
                            17. + noise(i as i32 * 4 + j) * 41.,
                            0x124742,
                            0x45815d,
                        );
                    }
                }
            }
        }
        a.poly(
            &[(33., 154.), (52., 162.), (71., 161.), (57., 154.)],
            0x9ae1ef,
        );
        for i in 0..6 {
            stone(
                &mut a,
                72. + i as f32 * 10.,
                3. + noise(i + 8) * 6.,
                6. + noise(i + 21) * 12.,
            );
        }
        a.poly(
            &[(-208., 0.), (-113., 53.), (-42., 61.), (23., 8.), (31., 0.)],
            0x598644,
        );
        a.oval(-69., 2., 98., 12., 0x377664);
        for i in 0..9 {
            stone(&mut a, 97. + i as f32 * 28., 0., 18. + noise(i) * 14.);
        }
        for i in 0..10 {
            pine(
                &mut a,
                -150. + i as f32 * 15.,
                21. + noise(i) * 13.,
                28. + noise(i + 9) * 39.,
                0x20504d,
                0x457c5e,
            );
        }
    }
    for (x, y, h) in [
        (-136., 15., 15.),
        (-111., 20., 22.),
        (-82., 24., 26.),
        (-52., 20., 17.),
        (-25., 17., 13.),
    ] {
        if !lights {
            a.rect(x - 13., y, 26., h, 0xffd6a2);
            a.rect(x + 5., y, 8., h, 0xcd9069);
            a.poly(
                &[(x - 17., y + h), (x - 5., y + h + 11.), (x + 7., y + h)],
                0xffe3af,
            );
            a.poly(
                &[
                    (x - 5., y + h + 11.),
                    (x + 6., y + h + 11.),
                    (x + 17., y + h),
                    (x + 4., y + h),
                ],
                0xb04827,
            );
            if h > 24. {
                a.rect(x - 6., y + 19., 12., 36., 0xffedcc);
                a.poly(
                    &[(x - 9., y + 55.), (x, y + 86.), (x + 9., y + 55.)],
                    0x363d51,
                );
                a.rect(x - 1., y + 81., 2., 13., 0xcc9327);
                a.rect(x - 4., y + 89., 8., 1.5, 0xeab441);
                a.oval(x, y + 47., 4., 4., 0x5b3732);
            }
        }
        for u in [-7., 0., 7.] {
            if lights {
                a.disc(vec2(x + u, y + 9.), Vec2::splat(11.), 0xff8c24, 0.58, 0.);
            }
            a.rect(
                x + u - 1.5,
                y + 6.,
                3.,
                5.,
                if lights { 0xffdc72 } else { 0x614030 },
            );
        }
    }
    a.mesh()
}

pub fn foam() -> Mesh {
    let mut a = Art::default();
    a.disc(Vec2::ZERO, vec2(63., 8.), 0xe6ffff, 0.93, 0.);
    for i in 0..28 {
        let x = noise(i + 100) * 62. - 31.;
        a.disc(
            vec2(x, noise(14 * i) * 10.),
            vec2(9., 14.) * noise(i + 7),
            0xf4ffff,
            0.85,
            0.,
        );
    }
    for i in 0..4 {
        let w = 30. + 10. * i as f32;
        a.arc(
            vec2(-w, -3. - 4. * i as f32),
            vec2(0., -12. - 5. * i as f32),
            vec2(w, -3. - 4. * i as f32),
            (1.4, 0.35),
            0xabfaf7,
        );
    }
    a.mesh()
}
