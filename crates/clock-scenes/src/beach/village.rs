//! The villa facades and their night lights share the same window positions.
use crate::art::{Art, band, hash, line};
use bevy::prelude::*;
use std::f32::consts::PI;

pub(super) const LANTERN: Vec2 = vec2(220., 194.);

fn window(a: &mut Art, lights: &mut Art, p: Vec2, w: f32, h: f32, lit: bool) {
    a.rect(p.x - 0.8, p.y - 1., w + 1.6, h + 2., 0xf7e3bc);
    band(a, p.x, p.y, w, h, 0x152f3a, 0x50717a);
    if lit {
        lights.disc(p + vec2(w, h) * 0.5, vec2(w, h) * 1.9, 0xffa547, 0.34, 0.);
        lights.rect(p.x, p.y, w, h, 0xffdf8a);
    }
}

pub(super) fn houses() -> (Mesh, Mesh) {
    let mut a = Art::default();
    let mut lights = Art::default();
    // Two streets descend towards the lighthouse.
    for (k, (x, y, w, h)) in [
        (-7., 149., 43., 54.),
        (34., 142., 29., 43.),
        (63., 128., 42., 40.),
        (108., 116., 29., 52.),
        (141., 104., 37., 40.),
        (10., 139., 38., 27.),
        (54., 122., 36., 27.),
        (88., 118., 31., 23.),
        (123., 104., 34., 27.),
        (164., 98., 29., 24.),
        (227., 93., 27., 19.),
    ]
    .into_iter()
    .enumerate()
    {
        let c = [0xffefd5, 0xf0bb81, 0xf6d7ac, 0xf5e1c3, 0xf0a681][k % 5];
        let d = w * 0.24;
        band(&mut a, x - 3., y - 7., w + 6., 9., 0xdbbd96, 0x74614f);
        band(&mut a, x, y, w, h, c, 0xc69e80);
        a.band(
            [vec2(x - d, y + h - 3.), vec2(x, y + h)],
            [vec2(x - d, y - 2.), vec2(x, y)],
            0x857066,
            0xb78c6f,
        );
        a.rect(x, y + h - 2.5, w, 2.5, 0x946647);
        for row in 0..(h / 13.) as i32 {
            for col in 0..3 {
                let p = vec2(
                    x + 0.166 * w + col as f32 * w / 3. - 1.9,
                    y + 5. + row as f32 * 12.,
                );
                a.rect(
                    p.x - 2.,
                    p.y,
                    7.8,
                    6.,
                    if k % 2 == 0 { 0x375953 } else { 0x406073 },
                );
                window(
                    &mut a,
                    &mut lights,
                    p,
                    3.8,
                    6.,
                    hash(k as i32 * 67 + row * 7 + col) > 0.39,
                );
            }
        }
        let e = y + h;
        a.poly(
            &[(x - d - 2., e - 3.), (x - 1., e), (x + 0.18 * w, e + 8.)],
            0x653f36,
        );
        a.band(
            [vec2(x + 0.18 * w, e + 8.), vec2(x + 0.82 * w, e + 8.)],
            [vec2(x - 2., e), vec2(x + w + 2., e)],
            0xf29864,
            0xa4422e,
        );
        for j in 1..4 {
            let f = j as f32 * 0.25;
            a.rect(
                x + 0.18 * w * f,
                e + 8. * f,
                w * (1. - 0.36 * f),
                0.7,
                0xba5a39,
            );
        }
        if k % 3 == 0 {
            a.rect(x + 6., e + 5., 3., 7., 0xeac9aa);
            a.rect(x + 5., e + 12., 5., 1.7, 0x92513a);
        }
    }
    // Tapered masonry, warm reflected light on the seaward face.
    let x = LANTERN.x;
    band(&mut a, x - 22., 91., 44., 9., 0xfce2ae, 0x7c6651);
    for (lo, hi, bright, dark) in [
        (98., 123., 0xfff3db, 0x8e887f),
        (123., 134., 0xe76245, 0x7d3330),
        (134., 154., 0xfff3db, 0x8e887f),
        (154., 165., 0xe76245, 0x7d3330),
        (165., 183., 0xfff3db, 0x8e887f),
    ] {
        let at = |y: f32, f: f32| vec2(x + f * (14. - 0.065 * (y - 98.)), y);
        for (f, g, c, d) in [(-1., 0.32, dark, bright), (0.32, 1., bright, dark)] {
            a.band([at(lo, f), at(hi, f)], [at(lo, g), at(hi, g)], c, d);
        }
    }
    for y in [110., 143., 170.] {
        window(&mut a, &mut lights, vec2(x - 2., y), 3.5, 6.5, true);
    }
    for (y, w, h, c) in [
        (180., 24., 3., 0x4b4740),
        (183., 30., 3., 0xffdfbb),
        (186., 16., 16., 0x164457),
        (201., 22., 2., 0x473f37),
    ] {
        a.rect(x - 0.5 * w, y, w, h, c);
    }
    band(&mut a, x - 6., 188., 12., 12., 0x6db6c1, 0xffe4b1);
    for j in -4..=4 {
        a.rect(x + j as f32 * 3.5, 186., 0.92, 6., 0x403937);
    }
    a.rect(x - 14., 191., 28., 1., 0x403937);
    a.poly(&[(x - 11., 203.), (x, 213.), (x + 11., 203.)], 0x295358);
    a.rect(x - 0.7, 212., 1.4, 9., 0x3d4952);
    lights.disc(LANTERN, Vec2::splat(31.), 0xffb454, 0.59, 0.);
    lights.rect(x - 6., 190., 12., 9., 0xfff8cb);
    (a.mesh(), lights.mesh())
}

pub(super) fn beam() -> Mesh {
    let mut a = Art::default();
    for y in [-1., 1.] {
        for (x, intensity) in [(0., 0.38), (64., 0.19), (320., 0.)] {
            for v in [0., 1.] {
                let p = vec2(x, y * v * (4. + 0.13 * x));
                let j = a.vertex(p, p, [1., 0.93, 0.67, intensity * (1. - v)]);
                if x > 0. && v > 0. {
                    a.strip(j);
                }
            }
        }
    }
    a.mesh()
}

pub(super) fn trees() -> Mesh {
    let mut a = Art::default();
    for (i, x) in [4., 44., 49., 86., 104., 142., 150., 185., 193., 252.]
        .into_iter()
        .enumerate()
    {
        let y = 148. - x * 0.265;
        let h = 28. + hash(i as i32 + 31) * 46.;
        a.rect(x - 1., y, 2., 12., 0x473b2c);
        a.ribbon(
            (0..=20).map(|j| {
                let t = j as f32 * 0.05;
                let r =
                    (t * PI).sin().max(0.).sqrt() * (1.4 - t) * (4.4 + hash(j + 7 * i as i32) * 2.);
                let p = vec2(x + t * t * 2., y + 6. + t * h);
                (p - Vec2::X * r, p + Vec2::X * r)
            }),
            0x12382e,
            0x648146,
        );
    }
    for i in 0..3 {
        let x = 15. + i as f32 * 82.;
        let base = vec2(x, 132. - x * 0.29);
        for j in -2..=2 {
            let p = base + vec2(j as f32 * 9., 21. + 7. * hash(i + j));
            line(&mut a, base, p, 2.8, 0x574336);
            a.ribbon(
                (-7..=7).map(|k| {
                    let v = k as f32 / 7.;
                    let r = (1. - v * v).sqrt();
                    let pt = p + vec2(v * 15., 0.);
                    (
                        pt + Vec2::Y * r * (7. + 4. * hash(j + k)),
                        pt - Vec2::Y * r * 4.,
                    )
                }),
                0x799349,
                0x203d30,
            );
        }
    }
    for i in 0..3 {
        a.ribbon(
            (0..=120).map(|j| {
                let x = j as f32 * 2.21;
                let y = 146. - x * 0.26 - i as f32 * 6. + 4. * (x * 0.17).sin();
                (vec2(x, y + hash(i * 120 + j) * 8.), vec2(x, y - 10.))
            }),
            [0x79964e, 0x446339, 0x858e46][i as usize],
            0x2c4931,
        );
    }
    a.mesh()
}
