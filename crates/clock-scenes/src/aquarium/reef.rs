//! Static reef geometry, drawn once in local coordinates at either edge.
use super::*;
use crate::art::line;

pub(super) fn island(side: f32) -> Mesh {
    let mut a = Art::default();
    let seed = if side > 0. { 31 } else { 67 };
    for k in 0..2 {
        let extent = if k == 0 {
            411.
        } else if side > 0. {
            241.
        } else {
            156.
        };
        a.ribbon(
            (0..=88).map(|i| {
                let v = i as f32 / 88.;
                let x = v * (extent + 12.) - 12.;
                let h = if k == 0 {
                    22. + 10. * (0.052 * x + side).cos() + 6. * (x * 0.11).sin()
                } else {
                    17. + 7. * (x * 0.04).cos()
                };
                (
                    vec2(x, (h + hash(seed + i) * 5.) * (1. - v * v)),
                    vec2(x, -12.),
                )
            }),
            if k == 0 { 0x588790 } else { 0x254d45 },
            if k == 0 { 0xb5c9c5 } else { 0x6e8b68 },
        );
    }
    // Layered coastal scrub under the windward palms.
    for (layer, (top, base)) in [
        (0x396548, 0x183e39),
        (0x537c43, 0x183f35),
        (0x719243, 0x315939),
    ]
    .into_iter()
    .enumerate()
    {
        let k = layer as f32;
        let extent = 164. - k * 17. + 16. * side;
        a.ribbon(
            (0..=112).map(|i| {
                let v = i as f32 / 112.;
                let x = v * extent - 5.;
                let crown = 30. - 8. * k + 5. * (x * 0.11 + k).sin() + 3. * (x * 0.32 + side).cos();
                let y = (crown + 8. * hash(seed + i + layer as i32 * 141)) * (1. - v * v);
                (vec2(x, y + 4.), vec2(x, -4.))
            }),
            top,
            base,
        );
    }
    a.ribbon(
        (0..=30).map(|i| {
            let v = i as f32 / 30.;
            let p = vec2(v * 215. - 12., (1. - v) * (11. + 4. * (v * 16.).sin()));
            (p, vec2(p.x, -9.))
        }),
        0xf4d49f,
        0x5c8b7c,
    );
    for i in 0..5 {
        let k = i * 19 + seed;
        let trunk = vec2(5. + i as f32 * (26. + side * 5.) + 8. * hash(k + 42), 6.);
        let h = 27. + hash(k + 3) * 46.;
        let top = trunk + vec2((hash(k) - 0.35) * 49., h);
        a.arc(trunk, trunk + vec2(0., h * 0.7), top, (4.9, 1.65), 0x433733);
        for j in 0..9 {
            let theta = TAU * j as f32 / 9.;
            let span = vec2(theta.cos() * 0.5 + 0.08, theta.sin() * 0.33 - 0.17) * h;
            a.leaf(
                top,
                span,
                h * 0.046,
                span.x * 0.32,
                true,
                if j % 2 == 0 { 0x233f33 } else { 0x3d6236 },
            );
        }
    }
    a.mesh()
}

pub(super) fn distance() -> Mesh {
    let mut a = Art::default();
    for k in 0..2 {
        let h = |x: f32| {
            let u = x * 0.013 + 2.1 * k as f32;
            -103. - 62. * k as f32 + 34. * u.sin() + 18. * (1.74 * u).cos() + 8. * (u * 5.2).sin()
        };
        let shade = if k == 0 { 0x106888 } else { 0x104961 };
        a.ribbon(
            (-200..=200).map(|i| {
                let x = i as f32 * 5.;
                (vec2(x, h(x) + hash(i) * 6.), vec2(x, -247.))
            }),
            shade,
            0x165577,
        );
        for i in -48..=48 {
            let x = i as f32 * 21.;
            let p = vec2(x, h(x));
            let r = 5. + hash(i + 32 * k) * 18.;
            let stem = p + vec2(4., r);
            line(&mut a, p - Vec2::Y * 8., stem, r * 0.36, shade);
            if hash(i + 52 * k) > 0.74 {
                // The outer lip of a shelf coral rises towards the light.
                a.ribbon(
                    (-5..=5).map(|j| {
                        let v = j as f32 / 5.;
                        let lip = stem + vec2(v, 0.16 * v * v + 0.08 * hash(i + j)) * r;
                        (lip, lip - Vec2::Y * r * (0.38 - 0.32 * v.abs()))
                    }),
                    shade,
                    shade,
                );
            } else {
                for j in -1..=1 {
                    let mid = stem + vec2(r * j as f32 * 0.5, hash(i + j) * r * 0.27);
                    line(&mut a, p, mid, 3., shade);
                    line(&mut a, mid, mid + vec2(1., r * 0.39), 2.5, shade);
                }
            }
        }
    }
    a.mesh()
}

pub fn build_kelp_ribbon_mesh(width: f32, height: f32, sway_curve: f32, segments: usize) -> Mesh {
    let mut a = Art::default();
    let n = segments.max(6);
    for i in 0..=n {
        let u = i as f32 / n as f32;
        let x = (u * TAU * 1.26).sin() * sway_curve * u;
        let r = width * 0.5 * (PI * u).sin().max(0.).sqrt() * (0.7 + 0.3 * (u * 11.).sin());
        for (v, c) in [
            (0., [0.02, 0.124, 0.076, 1.]),
            (0.47, [0.27, 0.58, 0.12, 1.]),
            (1., [0.08, 0.26, 0.08, 1.]),
        ] {
            a.vertex(vec2(x + r * (2. * v - 1.), height * u), vec2(v, 1. - u), c);
        }
    }
    // Three vertices per row: the midrib catches the sunlight.
    let mut mesh = a.mesh();
    let mut indices = Vec::with_capacity(n * 12);
    for i in 0..n as u32 {
        for j in [3 * i, 3 * i + 1] {
            indices.extend([j, j + 1, j + 4, j, j + 4, j + 3]);
        }
    }
    mesh.insert_indices(bevy::mesh::Indices::U32(indices));
    mesh
}

// Branching gorgonians grow from a single foot. Each new shoot starts
// on its parent and inherits the current direction.
fn fan(a: &mut Art, p: Vec2, extent: Vec2, spread: f32, seed: i32, n: usize) {
    let colors = if seed % 2 == 0 {
        [0x942056, 0xdf3e60, 0xff835e]
    } else {
        [0x9e372d, 0xe36821, 0xffb537]
    };
    for branch in -4..=4 {
        let u = branch as f32 / 4.;
        let k = seed + branch * 29;
        let point = |v: f32| {
            let x =
                0.5 * u * (v * (2. - v) + 0.09 * (v * 8. + u).sin() * v) + 0.04 * (v * 6.).sin();
            p + extent * vec2(x, v * (1. - spread * u * u) * (0.84 + 0.16 * hash(k)))
        };
        a.ribbon(
            (0..=n).map(|i| {
                let t = i as f32 / n as f32;
                let r = Vec2::X * (extent.x * 0.024 * (1. - t) + 0.63);
                (point(t) - r, point(t) + r)
            }),
            colors[0],
            colors[2],
        );
        for j in 1..=7 {
            let root = point(0.19 + 0.097 * j as f32);
            let s = if j % 2 == 0 { 1. } else { -1. };
            let tip = root
                + extent
                    * vec2(
                        s * (0.043 + hash(k + j) * 0.073),
                        0.10 + hash(k - j) * 0.085,
                    );
            let knee = root.lerp(tip, 0.56) + vec2(2. * s, -3.);
            a.arc(root, knee, tip, (2.86, 1.15), colors[1]);
            let shoot = tip + vec2(-s * 4., 6.);
            line(a, tip, shoot, 1.34, colors[2]);
            line(a, knee, knee + vec2(-4. * s, 7.), 1.24, colors[2]);
        }
    }
}

pub fn build_coral_branch_mesh(width: f32, height: f32, fan_spread: f32, segments: usize) -> Mesh {
    let mut a = Art::default();
    fan(
        &mut a,
        Vec2::ZERO,
        vec2(width, height),
        fan_spread,
        0,
        segments.max(8),
    );
    a.mesh()
}

fn rock(a: &mut Art, p: Vec2, r: Vec2, k: i32) {
    let tone = [0x637166, 0x566a6a, 0x755f57, 0x395a55][k.rem_euclid(4) as usize];
    a.disc(p, vec2(1.25 * r.x, r.y * 0.32), 0x092e3c, 0.76, 0.);
    let rim = |j: i32| {
        let v = j as f32 / 16.;
        let t = v * PI;
        let top = p + r * vec2(
            -t.cos(),
            t.sin().max(0.).sqrt() * (0.84 + hash(k + j) * 0.16),
        );
        (top, vec2(top.x, p.y - 0.06 * r.y * t.sin()))
    };
    a.ribbon(
        (0..=16).map(|i| {
            let (u, v) = rim(i);
            (u, u.lerp(v, 0.27 + 0.09 * hash(k - i)))
        }),
        0xa4ae86,
        tone,
    );
    a.ribbon(
        (0..=16).map(|i| {
            let (u, v) = rim(i);
            (u.lerp(v, 0.27 + 0.09 * hash(k - i)), v)
        }),
        tone,
        0x112f38,
    );
}

fn shelf(a: &mut Art, p: Vec2, width: f32, k: i32) {
    let colors = if k % 2 == 0 {
        [0x693339, 0xd35b46, 0xffb676]
    } else {
        [0x15546c, 0x2c9e9b, 0x8de0be]
    };
    for j in 0..5 {
        let c = p + vec2(width * 0.43 * (hash(k + j) - 0.5), j as f32 * 6.4);
        let w = width * (0.92 - j as f32 * 0.093);
        let edge = |i: i32| {
            let t = i as f32 / 12. - 1.;
            let x = t * w;
            let y = t * t * 6. + 1.8 * (t * 12. + j as f32).sin();
            let r = (1. - t * t).max(0.).sqrt();
            (c + vec2(x, y + 6. * r), c + vec2(x, y - 5. * r))
        };
        a.ribbon(
            (0..=24).map(|i| {
                let (_, q) = edge(i);
                (q, q - vec2(0., 6.))
            }),
            colors[1],
            colors[0],
        );
        a.ribbon((0..=24).map(edge), colors[0], colors[1]);
        a.ribbon(
            (0..=24).map(|i| {
                let (_, q) = edge(i);
                (q, q + Vec2::Y * 1.9)
            }),
            colors[2],
            colors[1],
        );
    }
}

fn sponges(a: &mut Art, p: Vec2, k: i32) {
    for i in 0..6 {
        let x = p.x + i as f32 * 8.;
        let y = p.y + hash(k + i) * 19.;
        let h = 16. + hash(k + 9 * i) * 35.;
        let r = 4.7 + hash(i + k) * 5.;
        let u = x + (i as f32 - 2.5) * 4.;
        let edge = |t: f32| (vec2(u + t * r, y + h), vec2(x + t * 0.5 * r, y - 2.));
        for (lo, hi, c) in [
            (-1., -0.58, 0xc67226),
            (-0.58, 0.28, 0xffae35),
            (0.28, 1., 0xda5c19),
        ] {
            let (a1, b1) = edge(lo);
            let (a2, b2) = edge(hi);
            a.band([a1, a2], [b1, b2], c, 0x712943);
        }
        a.oval(u, y + h, r, 3.9, 0xffcd63);
        a.oval(u, y + h, r * 0.73, 2.5, 0x773524);
    }
}

fn star(a: &mut Art, p: Vec2) {
    a.disc(p - Vec2::Y * 4., vec2(39., 13.), 0x331925, 0.57, 0.);
    for j in 0..5 {
        let dir = Vec2::from_angle(TAU * j as f32 / 5. + 0.43);
        let flatten = vec2(1., 0.51);
        let arm = |v: f32| p + flatten * (dir * 34. * v + dir.perp() * 3.9 * v * v);
        for s in [-1., 1.] {
            a.ribbon(
                (0..=6).map(|i| {
                    let t = i as f32 / 6.;
                    (arm(t), arm(t) + dir.perp() * s * flatten * (8. - 7. * t))
                }),
                0xff9b49,
                0xb32b1a,
            );
        }
        for i in 1..5 {
            let q = arm(i as f32 * 0.18);
            a.oval(q.x, q.y, 1.1, 0.84, 0xffce88);
        }
    }
}

pub(super) fn garden(side: f32) -> (Mesh, Mesh, Mesh) {
    let (mut base, mut coral, mut front) = (Art::default(), Art::default(), Art::default());
    let left = side < 0.;
    let k = if left { 88 } else { 23 };
    // A continuous ledge under the colonies keeps their feet embedded.
    base.ribbon(
        (0..=33).map(|i| {
            let x = i as f32 * 8.;
            (vec2(x, 115. - 0.21 * x + hash(i) * 12.), vec2(x, 36.))
        }),
        0x51675b,
        0x132d34,
    );
    for i in 0..12 {
        let p = vec2(i as f32 * 25., 44. + 24. * hash(k + i));
        rock(
            &mut base,
            p,
            vec2(
                32. + hash(k - i) * 34.,
                (126. - p.x * 0.34) * (0.53 + hash(k + 21 * i) * 0.44),
            ),
            k - i,
        );
    }
    for i in 0..18 {
        let p = vec2(10. + hash(k + i) * 184., 104.);
        let v = vec2(48. * (hash(i) - 0.5), 41. + hash(k - i) * 68.);
        base.leaf(
            p,
            v,
            5.,
            9. * (v.x * 0.14).sin(),
            false,
            if i % 2 == 0 { 0x286653 } else { 0x478e55 },
        );
    }
    fan(
        &mut coral,
        vec2(if left { 99. } else { 148. }, 92.),
        if left {
            vec2(151., 128.)
        } else {
            vec2(137., 104.)
        },
        0.42,
        k,
        12,
    );
    fan(
        &mut coral,
        vec2(if left { 221. } else { 51. }, 73.),
        if left {
            vec2(81., 68.)
        } else {
            vec2(85., 131.)
        },
        0.52,
        k + 1,
        9,
    );
    shelf(
        &mut front,
        if left {
            vec2(58., 81.)
        } else {
            vec2(119., 59.)
        },
        57.,
        k,
    );
    sponges(
        &mut front,
        if left {
            vec2(128., 48.)
        } else {
            vec2(25., 56.)
        },
        k,
    );
    shelf(
        &mut front,
        vec2(218., 41.),
        if left { 49. } else { 64. },
        k + 1,
    );
    for i in 0..17 {
        let x = 17. * i as f32;
        let p = vec2(x, 15. + hash(i - k) * 31.);
        rock(
            &mut front,
            p,
            vec2(12. + 20. * hash(i + k), 8. + hash(i * 43 + k) * 36.),
            i + k,
        );
    }
    for i in 0..18 {
        let x = hash(k + 23 * i) * 341.;
        let p = vec2(x, hash(i - k) * 28.);
        let r = 2. + hash(k + i) * 11.;
        front.disc(p, vec2(r * 1.49, r * 0.51), 0x172326, 0.72, 0.);
        front.oval(p.x, p.y + r * 0.39, r, r * 0.53, 0x6f6559);
        front.oval(p.x - r * 0.12, p.y + r * 0.64, r * 0.87, r * 0.27, 0xb9b494);
    }
    for i in 0..43 {
        let x = hash(i + k) * if left { 132. } else { 179. };
        let p = vec2(x, -8.);
        let v = vec2((hash(i) * 2. - 1.) * 32., 24. + hash(k + i * 3) * 52.);
        front.leaf(
            p,
            v,
            3.5,
            6.,
            false,
            [0x176949, 0x52a23c, 0x78ba4d][i as usize % 3],
        );
    }
    if left {
        star(&mut front, vec2(289., 23.));
    }
    (base.mesh(), coral.mesh(), front.mesh())
}
