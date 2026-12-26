//! Masonry is built around open spans. The village is visible through the actual geometry.
use super::{Art, band, hash, line};
use bevy::prelude::*;
use std::f32::consts::PI;

pub(super) const SPAN: f32 = 176.;

pub(super) fn stone() -> Mesh {
    let mut a = Art::default();
    for i in -6..=6 {
        let x = i as f32 * SPAN;
        let l = x - 88.;
        // Tapered pier and its projecting impost.
        a.band(
            [vec2(l - 13., -107.), vec2(l + 13., -107.)],
            [vec2(l - 21., -390.), vec2(l + 21., -390.)],
            0xa4957b,
            0x655746,
        );
        a.poly(
            &[
                (l + 13., -107.),
                (l + 21., -390.),
                (l + 32., -390.),
                (l + 20., -107.),
            ],
            0x47403a,
        );
        a.rect(l - 15., -109., 31., 6., 0x625442);
        a.rect(l - 17., -104., 34., 5., 0xbaab8e);
        let at = |j: i32, r: f32| vec2(x, -99.) + Vec2::from_angle(j as f32 * PI / 27.) * r;
        for j in 0..27 {
            let (p, q) = (at(j, 74.), at(j + 1, 74.));
            let (b, c) = (at(j, 86.), at(j + 1, 86.));
            a.band(
                [vec2(b.x, -11.), vec2(c.x, -11.)],
                [b, c],
                0x766552,
                0xa7987c,
            );
            // The shadowed underside is recessed behind the front stones.
            let inset = vec2(6., -6.);
            a.band([p, q], [p + inset, q + inset], 0x3c3631, 0x61544b);
            let color = if j == 13 {
                0xe0c89f
            } else {
                [0xc7b79e, 0xb7a080, 0xb9aa94, 0x93816a][(hash(i * 40 + j) * 3.99) as usize]
            };
            a.band([b, c], [p, q], color, 0x887560);
            line(&mut a, p, b, 1.2, 0x5f5345);
            line(&mut a, b, c, 1.4, 0x605546);
        }
        a.rect(l - 2., -99., 4., 88., 0x95836c);
        a.rect(l - 88., -14., 176., 9., 0x87745b);
    }
    a.mesh()
}

pub(super) fn track() -> Mesh {
    let mut a = Art::default();
    band(&mut a, -1100., -11., 2200., 5., 0xe0c699, 0x786554);
    a.rect(-1100., -6., 2200., 5., 0x352f2f);
    for i in -98..99 {
        let x = i as f32 * 11.;
        a.rect(x, -6., 6., 4., 0x73533a);
        a.rect(x, -3., 6., 1., 0xbca180);
        if i % 3 == 0 {
            a.rect(x, -1., 1.6, 17., 0x302e2a);
            a.rect(x, 15., 1.8, 2., 0xc0985e);
        }
    }
    for y in [6., 15.] {
        a.rect(-1100., y, 2200., 1.2, 0x413a31);
    }
    a.rect(-1100., -1.5, 2200., 1.5, 0xe5d5b5);
    a.mesh()
}

pub(super) fn post() -> (Mesh, Mesh) {
    let (mut a, mut glow) = (Art::default(), Art::default());
    // Brick signal box, viewed slightly from below, with a glazed upper storey.
    a.rect(-64., 0., 126., 90., 0x88462f);
    for row in 0..11 {
        for col in 0..11 {
            let x = -63. + col as f32 * 11. + (row % 2) as f32 * 5.;
            a.rect(
                x,
                row as f32 * 4.5,
                10.3,
                3.9,
                [0xa95e3c, 0xb76b46, 0x9e5434, 0x9b4f34][(hash(row * 31 + col) * 3.99) as usize],
            );
        }
    }
    a.rect(-64., 0., 126., 12., 0x6e6557);
    a.rect(-64., 11., 126., 2., 0xb09980);
    a.rect(-64., 0., 25., 92., 0x563828);
    a.rect(-35., 1., 21., 42., 0x3c3026);
    a.rect(-33., 3., 17., 36., 0x5b4832);
    a.rect(-30., 25., 11., 12., 0x273535);
    for x in [0., 26.] {
        a.rect(x, 22., 17., 16., 0xd2a47b);
        a.rect(x + 2., 24., 13., 12., 0x21333a);
        a.rect(x + 8., 24., 1.3, 12., 0xaa805a);
    }
    for i in 0..8 {
        let x = -60. + i as f32 * 15.;
        band(&mut a, x, 54., 12., 32., 0x242b2b, 0x94a7a3);
        for (y, h) in [(54., 13.), (69., 16.)] {
            band(&mut glow, x, y, 12., h, 0xffda86, 0xb46321);
            glow.rect(x + 5.4, y, 1.1, h, 0x8a502a);
        }
        a.rect(x + 5.4, 54., 1.2, 32., 0x50392b);
        a.rect(x, 67., 12., 2., 0x553928);
        glow.disc(vec2(x + 6., 67.), vec2(20., 32.), 0xff9635, 0.21, 0.);
    }
    for y in [50., 86.] {
        band(&mut a, -68., y, 135., 5., 0xa37850, 0x39291d);
    }
    for x in [-65., -41., 57.] {
        a.rect(x, 53., 4., 36., 0x452b1c);
    }
    a.rect(24., 109., 13., 30., 0x7f4833);
    a.rect(22., 133., 17., 4., 0xbd8664);
    a.rect(-74., 89., 149., 4., 0x3e3023);
    a.poly(
        &[(-75., 93.), (-20., 128.), (33., 128.), (75., 93.)],
        0xb2542f,
    );
    a.poly(&[(-75., 93.), (-20., 128.), (-34., 93.)], 0x683424);
    for j in 0..6 {
        let y = 94. + j as f32 * 6.;
        a.rect(
            -71. + 9. * j as f32,
            y,
            144. - 16. * j as f32,
            1.6,
            0x793b27,
        );
    }
    for j in 0..16 {
        let t = j as f32 / 16.;
        line(
            &mut a,
            vec2(-34. + 108. * t, 93.),
            vec2(-20. + t * 53., 128.),
            1.45,
            0xdd814b,
        );
    }
    a.rect(-21., 127., 55., 2.5, 0xe29762);
    // Exterior stair, railing and shaded eaves.
    for j in 0..10 {
        let x = 9. + 6.1 * j as f32;
        let y = 49. - j as f32 * 4.6;
        a.rect(x, y, 9., 1.6, 0x2b2521);
        if j % 3 == 0 {
            a.rect(x, y, 1.6, 14., 0x342922);
        }
    }
    for y in [50., 64.] {
        line(&mut a, vec2(8., y), vec2(72., y - 48.), 2., 0x2f241c);
    }
    // Trackside signal, with ladder, white post and cast iron finial.
    a.rect(-114., 0., 14., 21., 0x28231d);
    a.rect(-110., 20., 6., 85., 0xe5d9c1);
    a.rect(-106., 20., 2., 85., 0x60594c);
    a.rect(-98., 0., 1.6, 100., 0x3a342c);
    for i in 1..14 {
        a.rect(-105., i as f32 * 7., 8., 1.1, 0x423c31);
    }
    a.rect(-112., 94., 11., 17., 0x322e26);
    a.oval(-107., 111., 4., 5., 0xb38b4b);
    (a.mesh(), glow.mesh())
}

pub(super) fn signal() -> Mesh {
    let mut a = Art::default();
    a.rect(-42., -4., 43., 8., 0x632519);
    a.rect(-41., -3., 40., 6., 0xd33c1d);
    a.rect(-33., -3., 5., 6., 0xffecd6);
    a.oval(0., 0., 7., 7., 0x262623);
    a.oval(0., 0., 4., 4., 0x0d161a);
    a.mesh()
}
