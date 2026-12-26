//! Side elevation relative to the launch mount. The centre engine sits at (0, 0).
use super::{Art, band, line};
use bevy::prelude::*;

/// Metres along a tapered shell share one specular strip.
fn shell(a: &mut Art, x: f32, y: f32, h: f32, r: f32, top: f32, palette: [u32; 5]) {
    let stops = [-1., -0.52, 0.32, 0.7, 1.];
    for (i, pair) in stops.windows(2).enumerate() {
        let edge = |s: f32| [vec2(x + s * r, y), vec2(x + s * top, y + h)];
        a.band(edge(pair[0]), edge(pair[1]), palette[i], palette[i + 1]);
    }
}
const WHITE: [u32; 5] = [0x44566e, 0xb3bdca, 0xfffdf6, 0xe2e6e8, 0x7e91a2];
const RED: [u32; 5] = [0x421f28, 0xab3025, 0xf46539, 0xb9341f, 0x662126];
const STEEL: [u32; 5] = [0x162332, 0x435564, 0x8996a0, 0x394557, 0x162030];

pub(super) fn vehicle() -> Mesh {
    let mut a = Art::default();
    shell(&mut a, 0., 10., 179., 16., 10., WHITE);
    for (y, h, r, paint) in [
        (14., 16., 16., STEEL),
        (133., 6., 12.6, STEEL),
        (139., 15., 12.4, RED),
        (171., 12., 11., STEEL),
        (183., 9., 11., WHITE),
        (192., 8., 12., RED),
        (200., 18., 12., WHITE),
    ] {
        shell(&mut a, 0., y, h, r, r, paint);
    }
    for (y, r, t) in [
        (218., 12., 11.),
        (225., 11., 9.),
        (232., 9., 6.),
        (239., 6., 2.),
    ] {
        shell(&mut a, 0., y, 7., r, t, WHITE);
    }
    shell(&mut a, 0., 246., 2., 2., 0., STEEL);
    for y in [125., 157., 165., 186., 215.] {
        a.rect(-11., y, 22., 0.8, 0x78889a);
    }
    for x in [-8., -4., 0., 4., 8.] {
        a.rect(x, 174., 1.3, 4., 0xd7c7ad);
        a.rect(x, 134., 1., 2., 0xebd8a0);
    }
    for x in [-8., 6.] {
        a.rect(x, 201., 2., 7., 0x364457);
    }
    for y in [46., 69.] {
        band(&mut a, -24., y, 48., 4., 0xb2c2c8, 0x263339);
    }
    for side in [-1., 1.] {
        let x = side * 25.;
        a.poly(
            &[(x, 4.), (x + side * 12., 3.), (x + side * 5., 38.)],
            0x973520,
        );
        shell(&mut a, x, 0., 15., 8., 5., STEEL);
        shell(&mut a, x, 9., 17., 10., 10., RED);
        shell(&mut a, x, 26., 14., 10., 10., STEEL);
        shell(&mut a, x, 40., 40., 10., 7., WHITE);
        // The booster tapers inward to the attachment point on the central core.
        let edge = |u: f32| [vec2(x + u * 7., 80.), vec2(side * 13. + u * 1.2, 123.)];
        for (i, pair) in [-1., -0.52, 0.32, 0.7, 1.].windows(2).enumerate() {
            a.band(edge(pair[0]), edge(pair[1]), WHITE[i], WHITE[i + 1]);
        }
    }
    shell(&mut a, 0., 0., 14., 10., 7., STEEL);
    shell(&mut a, 0., 9., 15., 12., 12., RED);
    shell(&mut a, 0., 24., 16., 12., 11., STEEL);
    shell(&mut a, 0., 40., 70., 11., 4., WHITE);
    shell(&mut a, 0., 110., 13., 4., 0., WHITE);
    for x in [-25., 0., 25.] {
        a.rect(x - 7., 0., 14., 1.6, 0xf69141);
    }
    a.mesh()
}

pub(super) fn flame() -> Mesh {
    let mut a = Art::default();
    for x in [-25., 0., 25.] {
        for (size, color, alpha) in [
            (35., 0xff6a1a, 0.45),
            (17., 0xff9e2d, 0.87),
            (10., 0xfff6cc, 1.),
        ] {
            a.disc(vec2(x, -16.), vec2(size, size * 1.75), color, alpha, 0.);
        }
        a.poly(&[(x - 7., 0.), (x + 7., 0.), (x, -46.)], 0xffefb1);
        a.poly(&[(x - 5., 0.), (x + 5., 0.), (x, -27.)], 0xfffffa);
    }
    a.mesh()
}

pub(super) fn arm() -> Mesh {
    let mut a = Art::default();
    for i in 0..5 {
        let x = i as f32 * 8.;
        line(&mut a, vec2(x, -5.), vec2(x + 8., 1.), 1.4, 0x525864);
        a.rect(x, 0., 1., 7., 0x59525a);
    }
    for y in [-5., 0., 4., 7.] {
        a.rect(0., y, 41., 1., 0x47525d);
    }
    band(&mut a, 0., -3., 42., 4., 0xf3ba70, 0x324558);
    line(&mut a, vec2(0., -23.), vec2(24., -4.), 3., 0x485361);
    a.mesh()
}

pub(super) fn lamp(a: &mut Art, x: f32, y: f32, r: f32, c: u32) {
    a.disc(vec2(x, y), Vec2::splat(r * 5.5), c, 0.25, 0.);
    a.disc(vec2(x, y), Vec2::splat(r * 1.7), c, 0.68, 0.);
    a.oval(x, y, r * 0.64, r * 0.64, 0xfff7dd);
}

pub(super) fn mast(a: &mut Art, x: f32, y: f32, h: f32, r: f32) {
    for j in 0..9 {
        let p = |k: i32, side: f32| {
            let t = k as f32 / 9.;
            vec2(x + side * r * (1. - t * 0.81), y + h * t)
        };
        for side in [-1., 1.] {
            line(a, p(j, side), p(j + 1, side), 1.7, 0x304459);
            line(a, p(j, side), p(j + 1, -side), 0.9, 0x637486);
        }
        line(a, p(j, -1.), p(j, 1.), 1.2, 0x354655);
    }
}

pub(super) fn pad() -> (Mesh, Mesh, Mesh) {
    let (mut a, mut glow, mut warning) = (Art::default(), Art::default(), Art::default());
    a.disc(vec2(-30., -32.), vec2(120., 15.), 0x111723, 0.88, 0.);
    mast(&mut a, -84., 289., 97., 7.);
    lamp(&mut warning, -84., 386., 2., 0xff2915);
    for j in 0..8 {
        let y = -21. + 39. * j as f32;
        for (x, w, c) in [(-119., 20., 0x263745), (-99., 41., 0x536271)] {
            line(&mut a, vec2(x, y), vec2(x + w, y + 39.), 3., c);
            line(&mut a, vec2(x + w, y), vec2(x, y + 39.), 3., c);
            line(&mut a, vec2(x, y + 1.), vec2(x + w, y + 40.), 0.8, 0xacb8c0);
            a.rect(x, y, w, 5., c);
        }
        for x in [-121., -101., -62.] {
            a.rect(x, y, 6., 39., 0x263344);
            a.rect(x + 4., y, 2., 39., 0x818c95);
        }
        // Stair flights, landing and double safety rails.
        for k in 0..12 {
            let offset = if j % 2 == 0 { k } else { 11 - k };
            a.rect(
                -98. + offset as f32 * 2.8,
                y + k as f32 * 3.2,
                5.,
                1.4,
                0x9a9687,
            );
        }
        if j % 2 == 1 || j == 4 {
            band(&mut a, -134., y - 4., 83., 7., 0x8594a0, 0x203042);
            for i in 0..12 {
                a.rect(-133. + i as f32 * 7.2, y + 3., 0.9, 7., 0x36404d);
            }
            for dy in [6., 10.] {
                a.rect(-134., y + dy, 83., 0.75, 0x485664);
            }
            lamp(&mut glow, -61., y + 4., 2.1, 0xffcb68);
            lamp(&mut warning, -127., y + 8., 1.6, 0xff3422);
        }
    }
    for side in [-1., 1.] {
        line(
            &mut a,
            vec2(-88. + side * 62., -25.),
            vec2(-88. + side * 26., 90.),
            6.,
            0x364759,
        );
    }

    band(&mut a, -125., 287., 75., 6., 0xa9b3ba, 0x2a3647);
    band(&mut a, -101., 291., 32., 11., 0x627185, 0x242e3d);
    for x in [-115., -108., -65.] {
        band(&mut a, x, -26., 4., 309., 0x778b9c, 0x263043);
        for i in 0..16 {
            a.rect(x, -25. + i as f32 * 19., 4., 1.6, 0x222e39);
        }
    }
    a.rect(-57., -19., 4., 297., 0x414859);
    band(&mut a, -153., -30., 40., 8., 0x8994a2, 0x263244);
    for y in [85., 167., 214.] {
        band(&mut a, -73., y - 8., 22., 11., 0x6d828e, 0x323743);
        lamp(&mut glow, -54., y, 1.6, 0xffdec2);
    }
    for y in [34., 96., 194.] {
        glow.disc(vec2(-94., y), vec2(49., 57.), 0xffbc66, 0.11, 0.);
    }
    band(&mut a, -56., -14., 111., 14., 0x918273, 0x384552);
    a.rect(-54., -6., 108., 3., 0x202130);
    for i in -8..=8 {
        a.rect(i as f32 * 6., -6., 1., 8., 0x515a5d);
    }
    a.rect(-48., 1., 96., 1., 0xac8356);

    band(&mut a, -64., -28., 128., 17., 0x475363, 0x202932);
    for i in -5..=5 {
        let x = i as f32 * 11.;
        a.rect(x, -27., 6., 16., 0x303644);
        a.rect(x, -12., 1., 10., 0x475059);
        a.oval(x, -29., 4., 4., 0x171e27);
    }
    for y in [-11., -5., -2.] {
        a.rect(-65., y, 130., 1., 0x5b4a38);
    }
    for x in [48., 83.] {
        mast(&mut a, x, -33., 94., 4.);
        for i in -1..=1 {
            a.rect(x + i as f32 * 4. - 2., 58., 4., 4., 0xc3c9c9);
            lamp(&mut glow, x + i as f32 * 4., 60., 1.5, 0xffeed2);
        }
        glow.shaft(vec2(x, 60.), vec2(x + 66., 164.), 32.);
    }
    glow.shaft(vec2(-54., 145.), vec2(10., 92.), 27.);
    (a.mesh(), glow.mesh(), warning.mesh())
}

// Service bay in the foreground. The four feed lines bend in perspective.
pub(super) fn service() -> Mesh {
    let mut a = Art::default();
    a.band(
        [vec2(-270., 91.), vec2(167., 91.)],
        [vec2(-270., -12.), vec2(102., -12.)],
        0x858784,
        0x41444b,
    );
    for i in 0..7 {
        let y = i as f32 * 14.;
        line(
            &mut a,
            vec2(-230., y),
            vec2(100. + 0.64 * y, y),
            0.9,
            0x363f45,
        );
    }
    for i in 0..4 {
        let path = |j: i32| {
            let t = j as f32 / 32.;
            vec2(
                i as f32 * 17. - 37. + (t * 1.65).sin() * 89. - t.powi(5) * 147.,
                t * 94. - 13.,
            )
        };
        let edges = |low: f32, high: f32| {
            (0..=32).map(move |j| {
                let p = path(j);
                let n = (path(j + 1) - path(j)).normalize().perp() * (1.28 - j as f32 / 48.);
                (p + n * low, p + n * high)
            })
        };
        a.ribbon(edges(-8., 7.), 0x34313a, 0x443e39);
        a.ribbon(edges(-4., 0.), 0x1e2d3d, 0xb6a87c);
        a.ribbon(edges(0., 4.), 0xb6a87c, 0x384655);
        for j in (2..31).step_by(4) {
            let n = (path(j + 1) - path(j)).normalize().perp() * 5.;
            line(&mut a, path(j) + n, path(j) - n, 2.6, 0x253640);
        }
    }
    for (x, y) in [(-115., 27.), (-72., 53.)] {
        a.disc(vec2(x, y), vec2(64., 10.), 0x19232b, 0.8, 0.);
        band(&mut a, x - 41., y + 4., 87., 8., 0x535861, 0x182030);
        band(&mut a, x - 39., y + 13., 70., 10., 0xa7b2c3, 0x394655);
        band(&mut a, x - 39., y + 23., 70., 10., 0x697a89, 0xa7b2c3);
        a.oval(x + 31., y + 23., 6., 10., 0x425664);
        for dx in [-32., -10., 18., 28.] {
            a.rect(x + dx, y + 13., 2., 20., 0x364556);
        }
        a.rect(x + 36., y + 10., 15., 16., 0x9ba19e);
        a.rect(x + 41., y + 17., 10., 7., 0x253244);
        for dx in [-32., -24., 26., 45.] {
            a.oval(x + dx, y + 5., 5., 5., 0x192132);
            a.oval(x + dx, y + 5., 2., 2., 0x838687);
        }
    }
    for x in [90., 137.] {
        band(&mut a, x, 76., 20., 17., 0xa1b1ba, 0x455465);
        for j in 0..5 {
            a.rect(x + 2. + j as f32 * 3., 78., 1., 12., 0x29313c);
        }
    }
    a.mesh()
}
