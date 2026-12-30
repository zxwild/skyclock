//! Indexed landforms from distant ridges down to the tide line.
//! All meshes are generated once on first visit and cached in `Stage` across switches.
use crate::art::{Art, hash};
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

pub(super) const SUN_RADIUS: f32 = 24.0;
pub(super) const WATER_W: f32 = 1920.0;
pub(super) const WATER_H: f32 = 360.0;
pub(super) const WATER_CENTER_Y: f32 = -142.0; // Top = +38 (horizon), bottom = -322.

/// Builds a top-down UV quad (`v = 0` top, `v = 1` bottom) for WGSL surface shaders.
pub(super) fn top_down_quad(width: f32, height: f32) -> Mesh {
    let hw = width * 0.5;
    let hh = height * 0.5;
    let positions = vec![
        [-hw, hh, 0.0],
        [hw, hh, 0.0],
        [hw, -hh, 0.0],
        [-hw, -hh, 0.0],
    ];
    let normals = vec![[0.0, 0.0, 1.0]; 4];
    let uvs = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let indices = vec![0_u32, 3, 2, 0, 2, 1];

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

/// Radiant Mediterranean sun with soft layered atmospheric corona rings.
pub(super) fn sun() -> Mesh {
    let mut a = Art::default();
    for (radius, opacity) in [(118.0, 0.12), (66.0, 0.25), (39.0, 0.58)] {
        a.disc(Vec2::ZERO, Vec2::splat(radius), 0xffe7ab, opacity, 0.0);
    }
    a.oval(0.0, 0.0, SUN_RADIUS, SUN_RADIUS, 0xffffef);
    a.mesh()
}

// Profiles use local distances from the edge of the frame towards open water.
pub(super) fn far_headland() -> Mesh {
    let mut a = Art::default();
    for (k, (top, base)) in [
        (0x6f8ba6, 0xb6cbd2),
        (0x497289, 0x92adb2),
        (0x385e70, 0x689399),
    ]
    .into_iter()
    .enumerate()
    {
        a.ribbon(
            (0..=400).map(|i| {
                let x = i as f32 * 4.8 - 960.;
                let u = x * 0.011 + 2.4 * k as f32;
                let h = 77. - k as f32 * 23.
                    + 24. * u.sin()
                    + 11. * (2.37 * u).sin()
                    + 5. * (6.4 * u).cos()
                    + hash(i) * 4.;
                (
                    vec2(x, 38. + h * (0.38 + 0.61 * (x / 520.).abs().min(1.))),
                    vec2(x, 35.),
                )
            }),
            top,
            base,
        );
    }
    a.mesh()
}

pub(super) fn left_calanque_cliff() -> Mesh {
    cape(true)
}
pub(super) fn right_headland_cliff() -> Mesh {
    cape(false)
}

fn eastern_ridge(x: f32) -> f32 {
    (102. - 0.31 * x + 13. * (x * 0.052).sin()).max(17.)
}

fn cape(left: bool) -> Mesh {
    let mut a = Art::default();
    let profile = |x: f32| {
        if left {
            if x < 175. {
                156. - 0.31 * x + 6. * (x * 0.065).sin()
            } else if x < 249. {
                99. + 3. * (x * 0.18).cos()
            } else {
                86. * (1. - (x - 249.) / 93.).max(0.)
            }
        } else {
            eastern_ridge(x)
        }
    };
    let toe = |x: f32| 0.033 * x + 2.4 * (x * 0.067).sin();
    // Stagger the joints so that the cliff breaks into tilted limestone buttresses.
    let span = if left { 343. } else { 300. };
    a.ribbon(
        (0..=132).map(|i| {
            let x = i as f32 * span / 132.;
            (vec2(x, profile(x) + hash(i) * 6.), vec2(x, toe(x)))
        }),
        0x958970,
        0x3f5057,
    );
    // Cross-cut bedding planes at different scales. The near ledges hide the
    // lower ends of the vertical joints and cast shadows on the next shelf.
    for i in 0..14 {
        let n = if left { i * 71 } else { i * 53 + 87 };
        let x = i as f32 * span / 14.;
        let height = (profile(x) - toe(x)).max(4.);
        let width = 12. + hash(n + 3) * 34.;
        let ridge = |j: i32| {
            let t = j as f32 / 14.;
            vec2(
                x + width * 0.3 + height * (0.18 + 0.18 * hash(n)) * (1. - t) + 9. * hash(j + n),
                toe(x) + height * t,
            )
        };
        for side in [-1., 1.] {
            let (hi, lo) = if side > 0. {
                (0xffebca, 0xb7a594)
            } else {
                (0x777474, 0xbcb09f)
            };
            a.ribbon(
                (0..=14).map(|j| {
                    let p = ridge(j);
                    (
                        p,
                        p + vec2(
                            width * side * (0.39 + 0.42 * hash(n + 2 * j)),
                            -6. * hash(j),
                        ),
                    )
                }),
                hi,
                lo,
            );
        }
    }
    for i in 0..74 {
        let n = if left { i * 29 } else { i * 7 + 13 };
        let x = hash(n + 88) * (span - 10.);
        let h = (profile(x) - toe(x)).max(4.);
        let depth = 1. - i as f32 / 74.;
        let w = 8. + hash(n + 2) * 28.;
        let y = toe(x) + h * depth * 0.88;
        let height = (6. + hash(n + 16) * 37.).min(y - toe(x) + 4.);
        let tilt = 0.26 * hash(n + 47) - 0.18;
        let lip = |j: i32| {
            let t = j as f32 / 4. - 1.;
            vec2(
                x + w * t,
                y + tilt * w * t + (hash(n + j) - 0.55) * 5. - height * t.abs() * 0.36,
            )
        };
        let c = [0xe8cfaa, 0xc1ab98, 0xffe8c2, 0xd9cabe, 0xf4e1c2][i as usize % 5];
        let face = if hash(n + 27) > 0.38 {
            0x948778
        } else {
            0x505665
        };
        a.ribbon(
            (0..=8).map(|j| {
                let p = lip(j);
                let offset = (1. - ((j as f32 - 4.) * 0.25).abs()) * height;
                (p, p + vec2(offset * 0.36, -offset))
            }),
            c,
            face,
        );
        a.ribbon(
            (0..=8).map(|j| {
                let p = lip(j);
                (p, p + vec2(-2., 0.26 * height * hash(n + j)))
            }),
            0xf2ddb9,
            c,
        );
        if hash(n + 96) > 0.61 && y > 24. {
            a.ribbon(
                (0..=12).map(|j| {
                    let v = j as f32 / 6. - 1.;
                    let p = lip(4) + vec2(v * w * 0.7, 0.);
                    (
                        p + Vec2::Y * (1. - v * v) * (4. + 7. * hash(n + j)),
                        p - Vec2::Y * 3.,
                    )
                }),
                0x83954d,
                0x344638,
            );
        }
    }
    for i in 0..29 {
        let x = i as f32 * span / 29.;
        let p = vec2(x, toe(x) + 1.);
        let w = 6. + hash(67 + i) * 14.;
        let h = 1. + hash(88 + i) * 15.;
        a.ribbon(
            (-4..=4).map(|j| {
                let v = j as f32 / 4.;
                let q = p + Vec2::X * w * v;
                (
                    q + Vec2::Y * (1. - v.abs()) * h * (0.65 + hash(j + i) * 0.5),
                    q - Vec2::Y * 3.,
                )
            }),
            0xf6e0bc,
            0x45515d,
        );
        a.disc(p - Vec2::Y * 4., vec2(w * 1.3, 4.), 0x142c35, 0.81, 0.);
        a.disc(p - Vec2::Y * 5., vec2(w, 1.8), 0xffffff, 0.98, 0.);
    }
    a.mesh()
}

pub(super) fn eastern_grove() -> Mesh {
    let mut a = Art::default();
    for i in 0..9 {
        let x = 49. + i as f32 * 20.;
        let foot = vec2(x, eastern_ridge(x) - 7.);
        let fork = foot + vec2(-6., 16. + 10. * hash(i + 743));
        a.arc(foot, foot + Vec2::Y * 10., fork, (4., 2.), 0x493b30);
        for j in -1..=1 {
            let p = fork + vec2(9. * j as f32, 4. + 5. * hash(i + j));
            a.arc(fork - Vec2::Y * 4., fork, p, (2., 1.), 0x453b36);
            a.ribbon(
                (-8..=8).map(|k| {
                    let t = k as f32 / 8.;
                    let q = p + Vec2::X * 15. * t;
                    let h = (1. - t * t).sqrt();
                    (
                        q + Vec2::Y * h * (4. + 6. * hash(k + 31 * i)),
                        q - Vec2::Y * h * 4.,
                    )
                }),
                0x708147,
                0x1c4239,
            );
        }
    }
    for i in 0..3 {
        a.ribbon(
            (0..=150).map(|j| {
                let x = j as f32 * 1.34;
                let y = eastern_ridge(x) + 6. - i as f32 * 6.;
                (
                    vec2(x, y + hash(i * 151 + j) * 7. + 5. * (x * 0.15).sin()),
                    vec2(x, (y - 10.).max(14.)),
                )
            }),
            [0x658150, 0x426245, 0x677448][i as usize],
            0x263c34,
        );
    }
    a.mesh()
}

pub(super) fn foreground_sand_ribbon() -> Mesh {
    let mut a = Art::default();
    a.stamp(
        vec2(0., -257.),
        vec2(WATER_W, 220.),
        0.,
        Rect::new(0., 0., 1., 1.),
        0xffffff,
    );
    a.mesh()
}

pub(super) fn foreground_boulders(left: bool) -> Mesh {
    let mut a = Art::default();
    let rocks = if left {
        [
            (6., 53., 38.),
            (26., 34., 32.),
            (53., 20., 18.),
            (69., 11., 9.),
        ]
    } else {
        [
            (0., 37., 56.),
            (44., 57., 30.),
            (83., 23., 39.),
            (126., 12., 19.),
        ]
    };
    for (i, (x, y, r)) in rocks.into_iter().enumerate() {
        let p = vec2(x, y);
        a.disc(
            p - vec2(-0.3 * r, 0.24 * r),
            vec2(r * 1.53, r * 0.34),
            0x3c2b26,
            0.85,
            0.,
        );
        let h = r * (0.48 + 0.43 * hash(i as i32 + 47));
        let contour = |j: i32| {
            let t = j as f32 / 8. - 1.;
            let arc = (1. - t * t).max(0.).sqrt();
            let foot = p + vec2(t * r, -0.34 * arc * h);
            (
                foot,
                p + vec2(t * r, h * arc * (0.87 + 0.16 * hash(j + i as i32))),
            )
        };
        a.ribbon(
            (0..=16).map(|j| {
                let (b, t) = contour(j);
                (t, b)
            }),
            0xd0b78e,
            0x433f44,
        );
        a.ribbon(
            (0..=16).map(|j| {
                let (b, t) = contour(j);
                (t, b.lerp(t, 0.49 + 0.37 * hash(j + 4)))
            }),
            0xffebc3,
            0xb8a38b,
        );
    }
    a.mesh()
}
// Irregular banks of sunlit vapour. Vertex opacity keeps the edges soft
// without evaluating fractal fields across the whole screen.
pub(super) fn clouds() -> Mesh {
    let mut a = Art::default();
    for (j, (x, y, w, h)) in [
        (-760., 155., 210., 35.),
        (-492., 206., 173., 26.),
        (-329., 166., 104., 12.),
        (-590., 300., 147., 17.),
        (-230., 259., 186., 22.),
        (454., 168., 253., 24.),
        (662., 227., 139., 34.),
        (832., 138., 152., 23.),
        (258., 274., 161., 12.),
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..19 {
            let k = i + 53 * j as i32;
            let v = hash(k + 9) * 2. - 1.;
            let extent = (1. - v * v).sqrt();
            let p = vec2(x + w * v, y + 0.047 * w * v + extent * h * hash(k + 3));
            let radii = vec2((0.21 + hash(k) * 0.25) * w, h * (0.3 + hash(k + 6))) * extent;
            a.disc(p, radii, 0xe8f6ff, 0.17, 0.);
            a.disc(
                p + Vec2::Y * radii.y * 0.27,
                radii * vec2(0.63, 0.55),
                0xfffcf2,
                0.145,
                0.,
            );
        }
    }
    a.mesh()
}
