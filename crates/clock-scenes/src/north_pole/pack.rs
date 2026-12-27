//! Pressure ice, the open lead and wind-carved snow. World units increase upward.
use super::*;
use bevy::mesh::VertexAttributeValues;

pub(super) fn sky() -> Mesh {
    let mut a = Art::default();
    band(&mut a, -1024., -81., 2048., 450., 0xffffff, 0xffffff);
    a.mesh()
}

pub(super) fn stars() -> Mesh {
    let mut a = Art::default();
    for i in 0..990 {
        let x = hash(i + 10) * 2048. - 1024.;
        let y = hash(i + 4210) * 340. + 26.;
        let m = hash(i + 3300);
        let l = m * m * (y / 240.).min(1.);
        if l < 0.11 {
            continue;
        }
        let c = if i % 6 == 0 { 0xffe9c9 } else { 0xcbebff };
        let p = vec2(x, y);
        if l > 0.89 {
            a.disc(p, Vec2::splat(3.25), c, 0.12, 0.);
        }
        a.disc(p, Vec2::splat(0.55 + 0.76 * l), c, l, 0.);
    }
    a.mesh()
}

// The mesh follows the folded lower edge. Keep the original ray height in UV.y.
pub(super) fn curtain() -> Mesh {
    let mut a = Art::default();
    a.ribbon(
        (0..=256).map(|i| {
            let x = i as f32 * 8. - 1024.;
            (vec2(x, 213.), vec2(x, -67.))
        }),
        0xffffff,
        0xffffff,
    );
    let mut m = a.mesh();
    if let Some(VertexAttributeValues::Float32x3(positions)) =
        m.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for [x, y, _] in positions {
            *y += 137.
                + 42. * (*x * 0.009).sin()
                + 25. * (*x * 0.016 + 1.).sin()
                + 11. * (*x * 0.024).cos();
        }
    }
    m
}

pub(super) fn horizon() -> Mesh {
    let mut a = Art::default();
    // Overlapping ridges lose contrast towards the horizon.
    for (j, top, base) in [
        (0, 0xc4dae8, 0xe0f1fa),
        (1, 0xafcde4, 0xd5e7f1),
        (2, 0x92b8d2, 0xc4d9eb),
    ] {
        let edge = |i: i32| {
            let x = i as f32 * 8. - 1024.;
            let r = hash(i + 122 * j);
            let y = -61. - j as f32 * 6.
                + (0.5 + 0.3 * (x * 0.017 + j as f32).sin() + 0.21 * (x * 0.031).cos())
                    * (41. - j as f32 * 11.)
                + r * 4.;
            vec2(x, y)
        };
        a.ribbon(
            (0..=256).map(|i| {
                let p = edge(i);
                (p, vec2(p.x, -78.))
            }),
            top,
            base,
        );
        for i in 0..256 {
            let p = edge(i);
            let q = edge(i + 1);
            if p.y > q.y && j != 0 {
                a.band(
                    [p, q],
                    [p - vec2(9., 12.), q - vec2(3., 8.)],
                    0xf0f9ff,
                    base,
                );
            }
        }
    }
    a.mesh()
}

pub(super) fn sea() -> Mesh {
    let mut a = Art::default();
    band(&mut a, -1024., -207., 2048., 135., 0x78b2ce, 0x083952);
    a.mesh()
}

// A crevassed calving face. Its shelves are asymmetric, with snow caps of
// varying thickness and blue shadows behind the projecting ledges.
pub(super) fn berg(right: bool) -> Mesh {
    let mut a = Art::default();
    let shape: &[(f32, f32)] = if right {
        &[
            (-165., 0.),
            (-147., 27.),
            (-113., 37.),
            (-100., 70.),
            (-73., 77.),
            (-64., 111.),
            (-37., 112.),
            (-21., 98.),
            (2., 96.),
            (30., 154.),
            (46., 149.),
            (62., 161.),
            (97., 137.),
            (108., 82.),
            (133., 65.),
            (149., 22.),
            (180., 0.),
        ]
    } else {
        &[
            (-179., 0.),
            (-157., 24.),
            (-135., 29.),
            (-127., 79.),
            (-102., 98.),
            (-74., 115.),
            (-36., 121.),
            (-21., 117.),
            (-6., 128.),
            (37., 134.),
            (70., 126.),
            (91., 82.),
            (101., 54.),
            (123., 50.),
            (138., 17.),
            (160., 0.),
        ]
    };
    let seed = if right { 322 } else { 123 };
    let mut rim = Vec::new();
    for (k, pair) in shape.windows(2).enumerate() {
        let (l, r) = (Vec2::from(pair[0]), Vec2::from(pair[1]));
        for j in 0..5 {
            let p = l.lerp(r, j as f32 / 5.);
            rim.push(p + vec2(0., (hash(k as i32 * 5 + j + seed) - 0.5) * 4.));
        }
    }
    rim.push(Vec2::from(*shape.last().unwrap()));
    let foot = |p: Vec2| vec2(p.x * 1.08 - 7., 0.);
    let shoulder = |p: Vec2| p.lerp(foot(p), 0.17) + vec2((p.x * 0.045).sin() * 6., 0.);
    for (i, w) in rim.windows(2).enumerate() {
        let id = i as i32 + seed;
        let [p, q] = [w[0], w[1]];
        let sh = [shoulder(p), shoulder(q)];
        let shade =
            (0.5 + 0.38 * (p.x * 0.127).sin() + 0.31 * (p.x * 0.052).cos() + 0.27 * hash(id))
                .clamp(0., 1.);
        let (top, bottom) = if shade < 0.31 {
            (0x73accb, 0x216a91)
        } else if shade < 0.6 {
            (0x99d4e5, 0x318bad)
        } else if shade < 0.85 {
            (0xcbecfa, 0x64bdd5)
        } else {
            (0xedfaff, 0x8cdbea)
        };
        let feet = [foot(p), foot(q)];
        a.band(sh, feet, top, bottom);
        a.band(
            [p, q],
            sh,
            0xffffff,
            if p.y > q.y { 0xd3edff } else { 0x8fb9d8 },
        );
        let extent = 0.1 + hash(id + 153) * 0.84;
        let end = sh[0].lerp(feet[0], extent);
        let width = 1. + 2. * hash(id + 96);
        a.poly(
            &[sh[0].into(), (sh[0] + Vec2::X * width).into(), end.into()],
            if i % 3 == 0 { 0x5396b7 } else { 0xc1e9f3 },
        );
        if i % 5 == 0 {
            let ledge = sh[0].lerp(feet[0], 0.43);
            a.poly(
                &[
                    (ledge.x - 5., ledge.y - 2.),
                    (ledge.x + 9., ledge.y + 1.),
                    (ledge.x + 4., ledge.y - 3.),
                ],
                0xd8f6ff,
            );
        }
    }
    for i in 0..22 {
        let x = hash(i + seed) * 330. - 165.;
        let y = hash(i + 51) * 5.;
        a.disc(vec2(x, y), vec2(28., 3.), 0xb8fbff, 0.47, 0.);
        a.oval(x, y, hash(i + 60) * 11. + 1., 0.62, 0xe3fcff);
    }
    a.mesh()
}

fn floe(a: &mut Art, p: Vec2, w: f32, h: f32) {
    // Each face shares vertices along the irregular edge.
    let edge = [
        (-1., 0.),
        (-0.48, -0.34),
        (0.13, -0.55),
        (0.64, -0.36),
        (1., 0.),
    ]
    .map(|(x, y)| p + vec2(x * w, y * h));
    a.ribbon(
        edge.into_iter().map(|q| (q, q - Vec2::Y * (h * 0.39))),
        0x96d9e9,
        0x30849e,
    );
    a.ribbon(
        edge.into_iter()
            .map(|q| (vec2(q.x, p.y + (1. - (q.x - p.x).abs() / w) * h * 0.56), q)),
        0xc9e3f4,
        0xf9ffff,
    );
    if h > 3. {
        a.poly(
            &[
                (p.x - 0.8 * w, p.y - h),
                (p.x + 0.8 * w, p.y - h),
                (p.x, p.y - h + 1.),
            ],
            0xb2e7f7,
        );
    }
}

pub(super) fn floes() -> Mesh {
    let mut a = Art::default();
    for i in 0..148 {
        let x = hash(i + 916) * 2020. - 1010.;
        let d = hash(i + 821);
        let y = -78. - d * d * 46.;
        floe(
            &mut a,
            vec2(x, y),
            3. + d * hash(i + 626) * 23.,
            1. + d * d * 4.,
        );
    }
    for i in 0..34 {
        let x = -42. - hash(i + 68) * 910.;
        let d = hash(i);
        floe(
            &mut a,
            vec2(x, -130. - d * 43.),
            6. + hash(35 + i) * 25.,
            2. + 6. * d,
        );
    }
    a.mesh()
}

fn shore(x: f32) -> f32 {
    -193. + 7. * (x * 0.012).sin() + 4. * (x * 0.034).cos() + 1.7 * (x * 0.127).sin()
}

// A tilted slab has a milk-white crust, a translucent blue lip and a deep split at its foot.
fn slab(a: &mut Art, base: Vec2, w: f32, h: f32, f: f32) {
    let p = base + vec2(-w, 0.);
    let q = base + vec2(w, 0.);
    let l = base + vec2(-w * (0.75 - f * 0.35), h * (0.47 + 0.49 * f));
    let r = base + vec2(w * 0.55, h * (1.0 - 0.54 * f));
    let joint = l.lerp(r, 0.58) - vec2(0., h * 0.17);
    let toe = base + vec2(0.39 * w, 0.);
    a.band([l, joint], [p, toe], 0xacf1f6, 0x448aaf);
    a.band([joint, r], [toe, q], 0x6cb9dc, 0x245479);
    a.band(
        [l, r],
        [l - vec2(w * 0.21, h * 0.15), joint],
        0xffffff,
        0xdaf3ff,
    );
    a.poly(&[l.into(), joint.into(), r.into()], 0xf5fdff);
}

pub(super) fn shelf() -> Mesh {
    let mut a = Art::default();
    band(&mut a, -1024., -372., 2048., 151., 0xc2e0f1, 0xf0faff);
    a.ribbon(
        (0..=512).map(|i| {
            let x = i as f32 * 4. - 1024.;
            (vec2(x, shore(x)), vec2(x, -223.))
        }),
        0xfaffff,
        0xc2e0f1,
    );
    for i in 0..290 {
        let x = hash(i + 800) * 2048. - 1024.;
        let y = shore(x) - hash(i + 21) * 9.;
        let ridge = (x * 0.018).cos() * 0.5 + 0.5;
        slab(
            &mut a,
            vec2(x, y),
            5. + hash(i + 50) * 18.,
            5. + hash(i + 62) * (11. + ridge * 23.),
            hash(i + 8005),
        );
    }
    // Wind scallops. Dark hollows terminate in bright, slightly undercut edges.
    for i in 0..355 {
        let x = hash(i + 125) * 2048. - 1024.;
        let z = hash(i + 426);
        let y = shore(x) - 11. - z * 160.;
        let w = (0.16 + hash(i + 15)) * (44. + z * 56.);
        let h = 1. + hash(i + 21) * z * 5.;
        let p = vec2(x, y);
        if i % 2 == 0 {
            a.disc(p, vec2(w, h * 2.), 0x558cbb, 0.24, 0.);
        }
        // The windward lip tapers to a point on the lee side.
        a.ribbon(
            (0..=3).map(|i| {
                let u = i as f32 / 3.;
                let crest = p + vec2(w * (1.36 * u - 0.51), h * u * (1.9 - u));
                (crest, crest - vec2(0., h * 0.55 * (1. - u)))
            }),
            0xffffff,
            0xeaf4fc,
        );
    }
    for i in 0..36 {
        let x = hash(i + 224) * 2020. - 1010.;
        let p = vec2(x, -335. - hash(i + 700) * 41.);
        let w = 11. + hash(i + 181) * 53.;
        a.disc(p, vec2(w, 10.), 0x3876a1, 0.44, 0.);
        if i % 4 == 0 {
            slab(&mut a, p, w * 0.56, w * 0.4, hash(i + 28));
        }
        a.arc(
            p - vec2(w * 0.81, 2.),
            p + vec2(w * 0.4, 4.),
            p + vec2(w, 8.),
            (2.3, 0.2),
            0xfaffff,
        );
    }
    a.mesh()
}

pub(super) fn spindrift() -> Mesh {
    let mut a = Art::default();
    for i in 0..34 {
        let x = hash(i + 5) * 286. - 143.;
        let y = hash(i + 89) * 16. + 3. * (x * 0.04).sin();
        a.disc(
            vec2(x, y),
            vec2(12. + hash(i) * 39., 0.6 + hash(i + 18) * 2.8),
            0xffffff,
            0.45,
            0.,
        );
    }
    a.mesh()
}
