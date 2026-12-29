//! Reef swimmers. Each caudal fin pivots at the end of its own peduncle.
use super::*;
use crate::art::line;

const INK: u32 = 0x101827;
const GOLD: u32 = 0xffb629;
const ICE: u32 = 0xc2fbff;

fn fin(a: &mut Art, origin: Vec2, reach: Vec2, width: f32, colors: [u32; 3]) {
    let axis = reach.normalize().perp();
    let end = |u: f32| origin + reach * (1. - 0.25 * u * u) + axis * width * u;
    a.ribbon(
        (0..=16).map(|i| {
            let u = i as f32 / 8. - 1.;
            (end(u), origin + axis * width * 0.31 * u)
        }),
        colors[0],
        colors[1],
    );
    for i in -5..=5 {
        let u = i as f32 / 5.;
        line(a, origin + axis * width * 0.22 * u, end(u), 0.35, colors[2]);
        line(a, end(u), end((u + 0.2).min(1.)), 1.6, colors[2]);
    }
}

pub(super) fn tail(i: usize) -> Mesh {
    let mut a = Art::default();
    let c = if i == 0 {
        [0xe85a13, 0xf9a432, INK]
    } else {
        [0xffd329, 0xd4750a, 0x925520]
    };
    if i == 1 {
        for s in [-1., 1.] {
            a.ribbon(
                (0..=14).map(|j| {
                    let v = j as f32 / 14.;
                    let inner = vec2(-18. - 9. * v * v, s * 21. * v);
                    (inner, vec2(4., s * 6. * v))
                }),
                GOLD,
                0xffed68,
            );
            line(&mut a, vec2(4., s * 5.), vec2(-27., s * 21.), 2.2, INK);
        }
    } else {
        fin(&mut a, Vec2::ZERO, vec2(-27., 0.), 14., c);
    }
    a.mesh()
}

pub(super) fn fish(i: usize) -> Mesh {
    let mut a = Art::default();
    let (height, scale, edge) = match i {
        0 => (24., 0xff791a, INK),
        1 => (27., 0x1a66cf, 0x111230),
        _ => (34., 0xffd028, 0xb85c0c),
    };
    // Dorsal and anal rays follow the body, with a split dorsal on the clownfish.
    for s in [1., -1.] {
        let root = |t: f32| {
            vec2(
                -32. + 57. * t,
                s * (7. + (height - 7.) * (t * PI * 0.77).sin()) * if s < 0. { 0.80 } else { 1. },
            )
        };
        let tip = |t: f32| {
            let lobe = if i == 0 {
                (t * TAU).sin().abs() * 6.
            } else {
                3.
            };
            root(t)
                + vec2(
                    -6. * (1. - t),
                    s * (lobe + 4.) * (t * PI).sin().max(0.).sqrt(),
                )
        };
        a.ribbon(
            (0..=25).map(|j| {
                let u = j as f32 / 25.;
                (tip(u), root(u) * vec2(1., 0.62))
            }),
            scale,
            edge,
        );
        for j in 0..25 {
            let v = j as f32 / 25.;
            line(&mut a, tip(v), tip(v + 0.04), 2., edge);
            line(&mut a, tip(v), root(v) * vec2(1., 0.72), 0.41, edge);
        }
    }
    fin(
        &mut a,
        vec2(14., -height * 0.62),
        vec2(-13., -14.),
        5.,
        [scale, edge, edge],
    );
    // One continuous contour from the narrow tail stock to the mouth.
    // A negative red channel identifies the UV-mapped skin in the reef shader.
    for j in 0..=48 {
        let u = j as f32 / 48.;
        let x = -46. + 98. * u;
        let belly = (4. * u * (1. - u)).sqrt();
        let h = height * belly * (0.12 + 0.88 * (u * 2.1).min(1.)) + 6. * (1. - u * 3.).max(0.);
        let y = 2.5 * (u * PI).sin() - 2.2 * u;
        for v in [0., 1.] {
            let k = a.vertex(
                vec2(x, y + h * (1. - 2. * v)),
                vec2(u, v),
                [-1., 0., 0., 1.],
            );
            if j > 0 && v > 0. {
                a.strip(k);
            }
        }
    }
    let eye = vec2(33., height * 0.23);
    a.arc(
        vec2(22., height * 0.67),
        vec2(11., 0.),
        vec2(25., -height * 0.67),
        (0.7, 1.4),
        if i == 0 { 0xb44512 } else { 0x244360 },
    );
    fin(
        &mut a,
        vec2(19., -3.),
        vec2(-18., -8.),
        7.,
        [scale, if i == 1 { 0x2493dc } else { 0xffbe32 }, edge],
    );
    for (r, c) in [(5.9, INK), (4.8, 0xe5ad55), (3.7, 0x0b1322)] {
        a.oval(eye.x, eye.y, r, r, c);
    }
    a.oval(eye.x + 1., eye.y + 1.6, 1.35, 1.2, 0xffffff);
    a.arc(
        vec2(51., -2.),
        vec2(48., -4.),
        vec2(42., -4.5),
        (1.5, 0.48),
        0x372527,
    );
    a.mesh()
}

pub(super) fn shoal() -> Mesh {
    let mut a = Art::default();
    for i in 0..13 {
        let p = vec2(i as f32 * 16. - 92., hash(i * 19 + 55) * 42. - 24.);
        let s = 0.38 + hash(91 + i) * 0.68;
        let axis = Vec2::from_angle(0.19 * (i as f32).sin()) * s;
        let pt = |x, y| p + axis * x + axis.perp() * y;
        a.ribbon(
            (0..=8).map(|j| {
                let u = j as f32 / 8.;
                let x = 24. * u - 12.;
                let h = 3.6 * (PI * u).sin();
                (pt(x, h), pt(x, -h))
            }),
            0x0f5974,
            0x8bdeed,
        );
        for y in [-5., 5.] {
            a.band(
                [pt(-10., 1.), pt(-10., -1.)],
                [pt(-16., y), pt(-14., 0.)],
                0x277894,
                0x78c4cb,
            );
        }
        line(&mut a, pt(-9., 0.), pt(8., 0.), 0.84, 0xc0eeea);
    }
    a.mesh()
}

pub(super) fn medusa() -> Mesh {
    let mut a = Art::default();
    for i in -6..=6 {
        let x = i as f32 * 3.6;
        let len = 39. + hash(i + 42) * 40.;
        let phase = i as f32 * 1.7;
        for j in 0..=19 {
            let v = j as f32 / 19.;
            let p = vec2(
                x + (4. + 5. * v) * (v * 6. + phase).sin() + v * 6.,
                -len * v,
            );
            for sign in [-1., 1.] {
                let width = if i % 3 == 0 { 1.7 } else { 0.55 };
                let k = a.vertex(
                    p + Vec2::X * sign * width * (1. - 0.96 * v),
                    p,
                    [0.54, 0.88, 1., 0.58 * (1. - v)],
                );
                if j > 0 && sign > 0. {
                    a.strip(k);
                }
            }
        }
    }
    a.disc(vec2(0., 7.), vec2(48., 39.), 0x65dcff, 0.28, 0.);
    a.disc(Vec2::ZERO, vec2(26., 5.), ICE, 0.6, 0.1);
    let curve = |u: f32| vec2(28. * u.cos(), 25. * u.sin());
    for j in 0..=32 {
        let u = j as f32 * PI / 32.;
        let p = curve(u);
        let v = vec2(p.x, 2. * (u * 12.).sin());
        a.vertex(p, p, [0.62, 0.95, 1., 0.75]);
        let k = a.vertex(v, v, [0.17, 0.46, 0.94, 0.29]);
        if j > 0 {
            a.strip(k);
        }
    }
    a.disc(vec2(-7., 17.), vec2(11., 4.), 0xf8ffff, 0.94, 0.);
    a.mesh()
}

pub(super) fn bubbles() -> Mesh {
    let mut a = Art::default();
    for i in 0..7 {
        let p = vec2(24. * (hash(i + 11) - 0.5), i as f32 * 9.);
        let r = 1.7 + 4.4 * hash(i + 166);
        a.disc(p, Vec2::splat(r), 0xb8ffff, 0.01, 0.41);
        a.disc(p, Vec2::splat(r * 0.94), 0x13779a, 0.03, 0.32);
        a.oval(p.x - 0.33 * r, p.y + 0.5 * r, 0.29 * r, 0.20 * r, 0xe5ffff);
        a.disc(
            p - vec2(-0.3, 0.51) * r,
            vec2(0.42 * r, 0.23 * r),
            0x7fffff,
            0.83,
            0.,
        );
    }
    a.mesh()
}
