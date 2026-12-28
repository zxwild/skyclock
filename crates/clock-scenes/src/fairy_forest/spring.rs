//! Rocks, gills and the two near banks. The outlet of the spring is the
//! origin of the cascade, its foam and the travelling surface rings.
use super::plants::Brush::*;
use crate::art::{Art, hash, line};
use bevy::prelude::*;
use std::f32::consts::PI;

fn stone(a: &mut Art, p: Vec2, r: Vec2, k: i32) {
    a.disc(
        p - Vec2::Y * r.y * 0.65,
        r * vec2(1.48, 0.69),
        0x0f1716,
        0.84,
        0.,
    );
    let outline: [Vec2; 13] = std::array::from_fn(|i| {
        let angle = 2. * PI * (i % 12) as f32 / 12.;
        let s = 0.88 + 0.21 * hash(i as i32 % 12 + 34 * k);
        p + Vec2::from_angle(angle) * r * s
    });
    let ridge = p + r * vec2(-0.1, 0.31);
    let base = if k % 2 == 0 { 0x465458 } else { 0x5f5b54 };
    for (j, pair) in outline.windows(2).enumerate() {
        let lit = if j < 5 { 0xa4a393 } else { base };
        let shade = if j < 6 { base } else { 0x1c2729 };
        let edge = |q: Vec2| ridge.lerp(q, 0.49 + hash(j as i32 + k) * 0.21);
        let mid = [edge(pair[0]), edge(pair[1])];
        a.band([ridge, ridge], mid, 0x938d7b, lit);
        a.band(mid, [pair[0], pair[1]], lit, shade);
    }
    for j in 0..5 {
        let q = p + r * vec2(hash(k + j) - 0.5, hash(k + 3 * j) * 0.54 - 0.15);
        line(a, q, q + vec2(r.x * 0.15, 0.4), 0.7, 0xcfd7bc);
    }
}

fn fern(a: &mut Art, p: Vec2, size: f32, k: i32) {
    for j in 0..11 {
        let angle = (j as f32 - 5.) * 0.26 + hash(k + 7 * j) * 0.22;
        let dir = Vec2::from_angle(angle).perp();
        let h = size * (0.52 + 0.54 * hash(k + 3 * j));
        let col = [0x1c481e, 0x688622, 0x377127, 0x91aa27, 0x4e9326][j as usize % 5];
        Fern.paint(a, p + dir * h * 0.44, vec2(h * 0.36, h), angle, col);
    }
}

pub(super) fn banks() -> (Mesh, Mesh) {
    let mut stones = Art::default();
    let mut plants = Art::default();
    for (i, (x, y, w, h)) in [
        (-44., 41., 78., 43.),
        (17., 35., 43., 26.),
        (-26., 21., 49., 30.),
        (34., 11., 28., 14.),
        (-86., 9., 49., 18.),
        (-53., -5., 24., 10.),
        (70., 8., 25., 12.),
        (103., 11., 19., 10.),
    ]
    .into_iter()
    .enumerate()
    {
        stone(&mut stones, vec2(x, y), vec2(w, h), i as i32);
        for j in 0..6 {
            let k = i as i32 * 23 + j;
            let dx = hash(k + 552) - 0.55;
            let p = vec2(x + dx * w * 1.47, y + h * (0.9 - dx * dx));
            Crown.paint(
                &mut plants,
                p,
                vec2(w * 0.66, h * 0.54),
                hash(k + 14) * 0.47,
                [0x374819, 0x657e20, 0x899628][j as usize % 3],
            );
        }
    }
    for (x, y, s) in [
        (-105., 50., 66.),
        (-68., 60., 44.),
        (42., 47., 50.),
        (92., 20., 37.),
    ] {
        fern(&mut plants, vec2(x, y), s, s as i32);
    }
    (stones.mesh(), plants.mesh())
}

pub(super) fn cascade() -> Mesh {
    let mut a = Art::default();
    for (x, h, w) in [(-12., 61., 8.), (-20., 57., 3.5), (-5., 57., 4.1)] {
        a.ribbon(
            (0..=18).map(|i| {
                let t = i as f32 / 18.;
                let q = vec2(x + 15. * t, -1. + h * (1. - t * t));
                let r = w * (1. - t * 0.39);
                (q - Vec2::X * r, q + Vec2::X * r)
            }),
            0xbadad8,
            0xf5ffff,
        );
    }
    a.disc(Vec2::ZERO, vec2(35., 5.), 0xf4ffff, 0.92, 0.);
    for j in 0..48 {
        a.oval(
            (hash(j + 12) - 0.5) * 45.,
            hash(j + 48) * 6. - 1.,
            0.6 + hash(j + 73) * 2.4,
            0.75,
            0xfafffc,
        );
    }
    a.mesh()
}

fn mushroom(a: &mut Art, g: &mut Art, p: Vec2, h: f32, k: i32) {
    let w = h * (0.33 + hash(k + 30) * 0.23);
    let q = p + vec2((hash(k + 71) - 0.5) * w, h * 0.72);
    a.disc(p, vec2(w * 0.67, 3.), 0x251c0f, 0.88, 0.);
    a.arc(
        p,
        p.lerp(q, 0.5) + vec2(w * 0.26, 0.),
        q,
        (h * 0.25, h * 0.12),
        0xb19268,
    );
    a.arc(
        p - vec2(1., 0.),
        p.lerp(q, 0.5) + vec2(w * 0.16, 0.),
        q,
        (h * 0.12, h * 0.08),
        0xf4dfad,
    );
    let rim = |t: f32| q + vec2(w * t, h * (0.065 * t * t + 0.02 * t));
    let cap = |t: f32| rim(t) + Vec2::Y * h * 0.36 * (1. - t * t).max(0.).sqrt();
    a.ribbon(
        (0..=24).map(|i| {
            let t = i as f32 / 12. - 1.;
            (cap(t), rim(t))
        }),
        if k % 2 == 0 { 0xbe4b19 } else { 0xd27d26 },
        0x702710,
    );
    a.disc(
        q + vec2(-w * 0.26, h * 0.26),
        vec2(w * 0.53, h * 0.09),
        0xffce7d,
        0.9,
        0.,
    );
    a.ribbon(
        (0..=18).map(|j| {
            let t = j as f32 / 9. - 1.;
            (rim(t) + Vec2::Y * (1. - t * t) * h * 0.09, rim(t))
        }),
        0xffeab1,
        0xdca561,
    );
    g.disc(q, Vec2::splat(h * 1.05), 0x78efa2, 0.12, 0.);
    g.disc(q, vec2(w * 1.24, h * 0.21), 0x8affc0, 0.61, 0.);
    for j in 0..17 {
        let t = j as f32 / 8. - 1.;
        line(
            g,
            q + vec2(t * w * 0.35, 0.),
            rim(t) + Vec2::Y * (1. - t * t) * h * 0.08,
            0.96,
            0xe4ffbf,
        );
    }
}

pub(super) fn foreground(right: bool) -> (Mesh, Mesh, Mesh) {
    let mut a = Art::default();
    let mut f = Art::default();
    let mut g = Art::default();
    a.ribbon(
        (0..=30).map(|i| {
            let x = i as f32 * 10.;
            (vec2(x, 64. - x * 0.26 + hash(i + 91) * 8.), vec2(x, -16.))
        }),
        0x424c1a,
        0x142116,
    );
    for j in 0..9 {
        let x = 36. + j as f32 * 27.;
        let h = 12. + hash(j + 44) * 15.;
        let y = 57. - x * 0.24;
        stone(&mut a, vec2(x, y), vec2(16. + 1.25 * h, h), j + 44);
        for l in 0..4 {
            let p = vec2(x + (hash(j + 17 * l) - 0.5) * 31., y + h * 0.83);
            Crown.paint(
                &mut f,
                p,
                vec2(46., 16.),
                0.26 - hash(l + 41) * 0.6,
                if l % 2 == 0 { 0x516614 } else { 0x334b0f },
            );
        }
    }
    let offset = if right { 37. } else { 0. };
    fern(&mut f, vec2(23. + offset, 63.), 83., 34);
    fern(&mut f, vec2(54., 31.), 107., 82);
    fern(&mut f, vec2(192. + offset, 17.), 49., 3);
    for j in 0..28 {
        let x = hash(j + 872) * 201.;
        Grass.paint(
            &mut f,
            vec2(x, 20. + hash(j + 8) * 11.),
            vec2(38., 22. + hash(j + 14) * 48.),
            hash(j + 112) - 0.5,
            if j % 2 == 0 { 0x667923 } else { 0x354b1c },
        );
    }
    for (i, (x, y, h)) in [
        (86., 58., 33.),
        (109., 49., 49.),
        (129., 46., 27.),
        (158., 37., 18.),
    ]
    .into_iter()
    .enumerate()
    {
        mushroom(
            &mut a,
            &mut g,
            vec2(x + offset, y - 0.25 * offset),
            if right { h * 0.78 } else { h },
            i as i32 + 1,
        );
    }
    (a.mesh(), f.mesh(), g.mesh())
}

pub(super) fn clearing() -> Mesh {
    let mut a = Art::default();
    for j in 0..285 {
        let x = hash(j + 619) * 1850. - 925.;
        let p = vec2(x, -168. - hash(j + 726) * 80.);
        let s = hash(j + 529);
        Grass.paint(
            &mut a,
            p,
            vec2(26. + 43. * s, 12. + 14. * s),
            hash(j) * 0.61 - 0.31,
            [0x6b8129, 0xadc24d, 0x809931, 0x718725][j as usize % 4],
        );
    }
    a.mesh()
}

pub(super) fn leaf() -> Mesh {
    let mut a = Art::default();
    a.leaf(vec2(-17., 0.), vec2(33., 3.), 8., 0.4, true, 0xe7861e);
    line(&mut a, vec2(-21., 0.), vec2(13., 3.), 1.1, 0xffcc48);
    a.mesh()
}
