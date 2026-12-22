//! Articulated silhouettes. Parts are drawn relative to the joint they rotate around.
use crate::art::Art;
use bevy::prelude::*;

fn eye(a: &mut Art, x: f32, y: f32, r: f32) {
    a.oval(x, y, r, r, 0x16192b);
    a.oval(x + r * 0.23, y + r * 0.32, r * 0.32, r * 0.32, 0xffffff);
}

pub(super) fn toucan(head: bool) -> Mesh {
    let mut a = Art::default();
    if head {
        a.oval(0., 10., 20., 19., 0x15223c);
        a.oval(-6., 7., 14., 13., 0xffedab);
        a.poly(
            &[
                (-12., 23.),
                (-31., 24.),
                (-52., 19.),
                (-61., 8.),
                (-54., 4.),
                (-14., 3.),
            ],
            0xffb924,
        );
        a.poly(
            &[(-11., 10.), (-46., 9.), (-55., 4.), (-21., -1.), (-11., 2.)],
            0xf06128,
        );
        a.poly(
            &[(-51., 19.), (-60., 13.), (-62., 3.), (-58., 0.), (-48., 7.)],
            0x9f2341,
        );
        a.oval(-8., 13., 6., 6., 0x18b9af);
        eye(&mut a, -9., 13., 3.6);
    } else {
        a.poly(
            &[(6., -18.), (34., -7.), (63., -55.), (57., -62.)],
            0x14253a,
        );
        for x in [0., 15.] {
            a.oval(x, -34., 8., 4., 0xff9638);
        }
        a.oval(9., -8., 23., 28., 0x0c1d2e);
        a.oval(0., -5., 14., 20., 0xffcd40);
        a.oval(0., 1., 15., 15., 0xffedab);
        a.arc(
            vec2(15., 2.),
            vec2(23., -23.),
            vec2(40., -28.),
            (20., 1.),
            0x21425c,
        );
        a.oval(6., -27., 7., 4., 0xff4732);
    }
    a.mesh()
}

pub(super) fn monkey() -> Mesh {
    let mut a = Art::default();
    a.arc(
        Vec2::ZERO,
        vec2(-17., -55.),
        vec2(2., -157.),
        (5., 3.),
        0x42722b,
    );
    a.arc(
        vec2(4., -123.),
        vec2(-59., -159.),
        vec2(-46., -106.),
        (9., 5.),
        0x6d3623,
    );
    a.arc(
        vec2(-46., -106.),
        vec2(-40., -94.),
        vec2(-33., -112.),
        (5., 2.),
        0x6d3623,
    );
    a.arc(
        vec2(0., -75.),
        vec2(-38., -75.),
        vec2(-8., -112.),
        (8., 10.),
        0x743920,
    );
    a.arc(
        vec2(8., -117.),
        vec2(43., -129.),
        vec2(38., -94.),
        (10., 6.),
        0x673223,
    );
    a.oval(38., -94., 5., 6., 0xf0af64);
    a.oval(-5., -76., 6., 5., 0xf0af64);
    for s in [-1., 1.] {
        a.arc(
            vec2(4. * s, -127.),
            vec2(32. * s, -141.),
            vec2(12. * s, -151.),
            (14., 7.),
            0x663027,
        );
        a.oval(11. * s, -151., 7., 5., 0xf2b870);
        a.oval(21. * s, -95., 9., 10., 0x5b3025);
        a.oval(21. * s, -95., 5., 6., 0xdf925d);
    }
    a.oval(0., -120., 17., 23., 0x8b4728);
    a.oval(2., -122., 11., 14., 0xe2a969);
    a.oval(0., -93., 22., 21., 0x733a24);
    for x in [-7., 8.] {
        a.oval(x, -93., 10., 12., 0xffca87);
        eye(&mut a, x + 2., -93., 3.4);
    }
    a.oval(1., -102., 13., 8., 0xf5bd7d);
    a.oval(1., -99., 3., 2., 0x482820);
    a.arc(
        vec2(-5., -102.),
        vec2(1., -109.),
        vec2(8., -101.),
        (1.6, 1.4),
        0x552623,
    );
    a.oval(-9., -101., 3., 1.6, 0xf38b66);
    a.oval(12., -101., 3., 1.6, 0xf38b66);
    a.mesh()
}

pub(super) fn macaw(wing: bool, scarlet: bool) -> Mesh {
    let mut a = Art::default();
    let plumage = if scarlet { 0xef3927 } else { 0x007dba };
    if wing {
        for j in 0..5 {
            let x = -33. + j as f32 * 9.;
            a.arc(
                vec2(0., 2.),
                vec2(x * 0.35, 22.),
                vec2(x, 28. + j as f32 * 3.),
                (12., 1.),
                0x1749a6,
            );
        }
        a.poly(
            &[(-10., 2.), (-19., 23.), (3., 33.), (8., 22.), (9., 3.)],
            if scarlet { 0xffca19 } else { 0x21cfd6 },
        );
        a.oval(-2., 10., 12., 12., plumage);
    } else {
        a.poly(&[(2., 5.), (-59., -14.), (-15., -12.), (3., -4.)], 0x164592);
        a.poly(&[(0., 4.), (-62., -8.), (-18., -8.), (0., -3.)], plumage);
        a.oval(-2., 0., 20., 10., if scarlet { 0xf54323 } else { 0xffbc19 });
        a.oval(13., 7., 11., 11., plumage);
        a.oval(16., 8., 7., 6., 0xfff6d4);
        a.arc(
            vec2(22., 9.),
            vec2(32., 10.),
            vec2(27., -1.),
            (9., 2.),
            0x252039,
        );
        eye(&mut a, 17., 10., 2.5);
    }
    a.mesh()
}

pub(super) fn morpho() -> Mesh {
    let mut a = Art::default();
    for s in [-1., 1.] {
        a.oval(s * 7., -4., 6., 6., 0x112b50);
        a.oval(s * 9., 5., 9., 7., 0x142348);
        a.oval(s * 8., 4., 7., 5., 0x1686e2);
        a.oval(s * 6., -4., 4., 4., 0x187ccf);
        a.oval(s * 12., 6., 2., 2., 0x93ffff);
        a.oval(s * 5., 2., 3., 4., 0x2ae5ff);
    }
    a.oval(0., 0., 1.6, 8., 0x0a253a);
    a.mesh()
}

pub(super) fn frog() -> Mesh {
    let mut a = Art::default();
    for x in [-10., 10.] {
        a.oval(x, 4., 6., 6., 0x4eb62d);
        a.oval(x, 0., 7., 2., 0xff9526);
    }
    a.oval(0., 6., 11., 7., 0xc8e954);
    a.oval(0., 12., 13., 7., 0x64cd2a);
    for x in [-8., 8.] {
        a.oval(x, 17., 6., 6., 0xa3ef41);
        a.oval(x, 17., 4., 4., 0xfd4b25);
        eye(&mut a, x, 17., 2.3);
    }
    a.arc(
        vec2(-5., 11.),
        vec2(0., 7.),
        vec2(5., 11.),
        (1.2, 1.2),
        0x1e5042,
    );
    a.mesh()
}
