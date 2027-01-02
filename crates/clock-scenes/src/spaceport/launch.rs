//! Side elevation relative to the launch mount. The centre engine sits at (0, 0).
use super::{Art, band, line};
use bevy::prelude::*;

/// Keep one curved highlight across adjoining lengths of the same tank.
fn shell(a: &mut Art, x: f32, y: f32, h: f32, r: f32, top: f32, palette: [u32; 5]) {
    let stops = [-1., -0.62, 0.24, 0.63, 1.];
    for (i, pair) in stops.windows(2).enumerate() {
        let edge = |s: f32| [vec2(x + s * r, y), vec2(x + s * top, y + h)];
        a.band(edge(pair[0]), edge(pair[1]), palette[i], palette[i + 1]);
    }
}
const WHITE: [u32; 5] = [0x254059, 0x8796ab, 0xfffdf6, 0xd8e1e4, 0x51677c];
const RED: [u32; 5] = [0x351d28, 0x902526, 0xe85036, 0xb3301c, 0x54252b];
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
    // Service raceway, fairing seam and recessed telemetry ports.
    for (offset, w, color) in [
        (-8.4, 2.2, 0x495660),
        (-7.9, 0.95, 0xc0cbce),
        (6.8, 0.65, 0x778999),
    ] {
        line(
            &mut a,
            vec2(offset * 1.43, 76.),
            vec2(offset, 169.),
            w,
            color,
        );
    }
    for y in [125., 157., 165., 186., 215.] {
        a.rect(-11., y, 22., 0.8, 0x78889a);
    }
    for x in [-8., -4., 0., 4., 8.] {
        a.rect(x, 174., 1.3, 4., 0xd7c7ad);
        a.rect(x, 134., 1., 2., 0xebd8a0);
    }
    for y in [133., 138., 171., 182., 192., 200.] {
        a.arc(
            vec2(-11., y),
            vec2(0., y - 1.6),
            vec2(11., y),
            (0.72, 0.72),
            0x474a4e,
        );
    }
    for x in [-8., 6.] {
        a.oval(x, 205., 2.6, 3.6, 0xc1c7c7);
        a.oval(x, 205., 2., 3., 0x17334b);
        a.oval(x + 0.4, 206., 1., 1., 0x8eaebe);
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
        for h in [24., 28., 36., 42., 64., 79.] {
            let w = if h < 55. { 9.7 } else { 7. };
            a.arc(
                vec2(x - w, h),
                vec2(x, h - 1.6),
                vec2(x + w, h),
                (0.77, 0.8),
                0x495969,
            );
        }
        line(
            &mut a,
            vec2(x + side * 5., 27.),
            vec2(x + side * 3., 78.),
            1.3,
            0x637581,
        );
        line(
            &mut a,
            vec2(x + side * 6., 27.),
            vec2(x + side * 4., 78.),
            0.66,
            0xe3ebea,
        );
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
        for y in [1., 3., 5., 7., 9.] {
            let r = 7.9 - y * 0.21;
            a.rect(x - r, y, 2. * r, 0.76, 0x595f63);
        }
        for dx in [-7., -5., 5., 7.] {
            a.rect(x + dx, 12., 0.72, 12., 0x892420);
        }
        a.rect(x - 7., 0., 14., 1.6, 0xc67e42);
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
    a.arc(
        vec2(1., -3.),
        vec2(19., -13.),
        vec2(40., -3.),
        (1.2, 1.1),
        0x262e35,
    );
    a.arc(
        vec2(1., -3.),
        vec2(25., -9.),
        vec2(40., -2.),
        (0.86, 0.66),
        0x92533c,
    );
    band(&mut a, 36., -4., 6., 8., 0xd69b53, 0x475460);
    line(&mut a, vec2(0., -23.), vec2(24., -4.), 3., 0x485361);
    a.mesh()
}

// Fade in both directions so a floodlight dissolves into the night sky.
pub(super) fn beam(a: &mut Art, source: Vec2, end: Vec2, width: f32) {
    let normal = (end - source).normalize().perp();
    for side in [-1., 1.] {
        for i in 0..=7 {
            let t = i as f32 / 7.;
            let p = source.lerp(end, t);
            let strength = 0.22 * (1. - t) * (1. - t);
            let q = p + normal * (3. + t * width) * side;
            a.vertex(p, p, [0.94, 0.88, 0.7, strength]);
            let v = a.vertex(q, q, [0.94, 0.88, 0.7, 0.]);
            if i > 0 {
                a.strip(v);
            }
        }
    }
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
    // Back wall, hoist guides and the shaded landing behind the lattice.
    band(&mut a, -121., -24., 22., 311., 0x253647, 0x111f32);
    for x in [-117., -113., -107.] {
        a.rect(x, -21., 2., 314., 0x4f6574);
    }
    for (y, r) in [(194., 94.), (77., 142.), (38., 136.)] {
        a.arc(
            vec2(-120., y + r),
            vec2(-144., y + r * 0.29),
            vec2(-121., y),
            (1.4, 1.35),
            0x26384e,
        );
    }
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
        for x in [-121., -101., -62.] {
            a.rect(x, y, 1.1, 38., 0x15222d);
            band(&mut a, x - 1., y, 8., 7., 0x586671, 0x192a39);
            for dx in [0., 4.] {
                a.oval(x + dx, y + 4., 0.63, 0.63, 0xbab8ae);
            }
        }
        // Stair flights, landing and double safety rails.
        let (base, top) = if j % 2 == 0 {
            (-98., -63.)
        } else {
            (-63., -98.)
        };
        for (dy, width, color) in [(0., 2., 0x354656), (6., 0.8, 0x926634)] {
            line(
                &mut a,
                vec2(base, y + dy),
                vec2(top, y + dy + 37.),
                width,
                color,
            );
        }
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
            a.rect(-134., y + 10., 83., 0.7, 0xcca461);
            for x in [-119., -91., -65.] {
                band(&mut a, x, y - 5., 8., 1.9, 0xd8be8b, 0x42525b);
                glow.rect(x, y - 5., 8., 1.4, 0xffdf99);
                glow.disc(vec2(x + 4., y - 12.), vec2(14., 20.), 0xffbf7c, 0.24, 0.);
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

    for x in [-150., -31.] {
        band(&mut a, x - 3., -33., 14., 9., 0x7b8b91, 0x13263a);
        a.rect(x - 3., -27., 14., 1.4, 0xc49a5c);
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
    for i in -9..=9 {
        a.rect(i as f32 * 5.8, 0., 0.82, 6.5, 0x776242);
    }
    for y in [3., 6.] {
        a.rect(-52., y, 105., 0.72, 0xc8a067);
    }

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
        beam(&mut glow, vec2(x, 60.), vec2(x + 66., 164.), 32.);
    }
    beam(&mut glow, vec2(-54., 145.), vec2(10., 92.), 27.);
    (a.mesh(), glow.mesh(), warning.mesh())
}

// Parked tanker. The elliptical end cap, straps and inspection hatch
// share the cylindrical tank's highlight.
fn tanker(a: &mut Art, x: f32, y: f32) {
    a.disc(vec2(x, y), vec2(69., 9.), 0x0c1420, 0.96, 0.);
    a.disc(vec2(x + 3., y + 2.), vec2(58., 5.), 0x071522, 1., 0.);
    band(a, x - 44., y + 6., 96., 7., 0x405261, 0x17202a);
    for dx in [-35., -25., 23., 33., 48.] {
        a.oval(x + dx, y + 5., 5.3, 5.3, 0x101620);
        a.oval(x + dx, y + 5., 3.1, 3.1, 0x626d71);
        a.oval(x + dx, y + 5., 2.2, 2.2, 0x252e36);
        a.oval(x + dx, y + 5., 1., 1., 0xadb7bb);
    }
    a.oval(x - 39., y + 23., 6., 10., 0x4d5963);
    for (h, w, c, b) in [
        (13., 6., 0x5b676b, 0x263344),
        (19., 8., 0xcbd1d0, 0x657686),
        (27., 3., 0xe1e7e8, 0xb8c8cd),
        (30., 3., 0x677a8f, 0xe1e7e8),
    ] {
        band(a, x - 39., y + h, 68., w, c, b);
    }
    a.oval(x + 29., y + 23., 6., 10., 0x273847);
    a.oval(x + 30., y + 23., 5., 9., 0x657585);
    a.oval(x + 31., y + 24., 3.5, 7.8, 0x8698a4);
    for dx in [-35., -12., 12., 26.] {
        a.arc(
            vec2(x + dx, y + 13.),
            vec2(x + dx - 3., y + 21.),
            vec2(x + dx, y + 33.),
            (2., 1.4),
            0x263745,
        );
    }
    a.rect(x - 39., y + 18., 66., 1.4, 0xb75a35);
    band(a, x - 18., y + 33., 13., 2., 0x495461, 0x2b3d52);
    for dx in [-32., -26.] {
        a.rect(x + dx, y + 10., 0.8, 25., 0x172431);
    }
    for i in 0..6 {
        a.rect(x - 32., y + 13. + 4. * i as f32, 6., 0.8, 0x233442);
    }
    a.poly(
        &[
            (x + 36., y + 11.),
            (x + 36., y + 30.),
            (x + 48., y + 30.),
            (x + 54., y + 21.),
            (x + 55., y + 10.),
        ],
        0x9ea9af,
    );
    a.poly(
        &[
            (x + 39., y + 20.),
            (x + 39., y + 28.),
            (x + 47., y + 28.),
            (x + 51., y + 20.),
        ],
        0x1f364b,
    );
    a.rect(x + 46., y + 20., 1., 8., 0x71858a);
    a.rect(x + 39., y + 17., 4., 1.5, 0x303841);
    a.rect(x + 36., y + 29., 13., 1.5, 0xdde5df);
    a.rect(x + 51., y + 13., 5., 2., 0xffda96);
    a.rect(x + 51., y + 8., 6., 2., 0x1f2731);
    band(a, x - 16., y + 3., 26., 7., 0x90a0ae, 0x283242);
    for dx in [-12., 6.] {
        a.rect(x + dx, y + 3., 1.5, 7., 0x192639);
    }
}

pub(super) fn service() -> Mesh {
    let mut a = Art::default();
    a.band(
        [vec2(-190., 91.), vec2(169., 91.)],
        [vec2(-190., -12.), vec2(100., -12.)],
        0x8c9093,
        0x464953,
    );
    for y in [9., 38., 60., 77., 90.] {
        let x = 108. + y * 0.66;
        a.rect(-190., y, x + 190., 0.92, 0x42464a);
        a.rect(-190., y + 1., x + 190., 0.6, 0xa6a59f);
    }
    for x in [-140., -70., 0., 70., 140.] {
        line(&mut a, vec2(x, -12.), vec2(x * 0.64, 91.), 1., 0x404549);
    }
    line(&mut a, vec2(96., -12.), vec2(165., 90.), 1.8, 0xbba476);
    tanker(&mut a, -108., 31.);

    // Feed lines are supported by sleepers, and converge towards the pad.
    for i in 0..3 {
        let path = |j: i32| {
            let t = j as f32 / 40.;
            vec2(
                i as f32 * (14. - 7. * t) - 25. + (t * 2.18).sin() * 97. - t.powi(4) * 65.,
                t * 102. - 15.,
            )
        };
        let edge = |j: i32, w: f32| {
            let n = (path(j + 1) - path(j - 1)).normalize().perp();
            path(j) + n * w * (1.21 - j as f32 * 0.019)
        };
        for (lo, hi, c, b) in [
            (-6., 5.8, 0x1d2631, 0x3d4143),
            (-3.9, -0.8, 0x1c2835, 0x919ca1),
            (-0.8, 1., 0xc6b083, 0xe0cead),
            (1., 3.6, 0xb09467, 0x41474e),
        ] {
            a.ribbon((0..=40).map(|j| (edge(j, lo), edge(j, hi))), c, b);
        }
        for j in (3..40).step_by(5) {
            line(&mut a, edge(j, -5.), edge(j, 5.), 2.6, 0x1b2736);
            line(&mut a, edge(j, -0.5), edge(j, 4.), 1.3, 0x9baab1);
        }
    }
    // Feed lines terminate in a valve manifold on the apron.
    band(&mut a, -23., 83., 38., 13., 0x4f6674, 0x203042);
    band(&mut a, -24., 95., 40., 2., 0xc9c2a8, 0x526273);
    for x in [-14., -4., 6.] {
        band(&mut a, x - 2., 82., 4., 12., 0xaf895a, 0x3a4850);
        a.oval(x, 91., 2.8, 2.8, 0xc34e28);
        a.oval(x, 91., 1.3, 1.3, 0x445061);
    }
    for (x, y) in [(90., 46.), (126., 71.)] {
        a.disc(vec2(x + 10., y), vec2(27., 4.), 0x162338, 0.95, 0.);
        band(&mut a, x, y, 23., 17., 0xadb5b5, 0x455566);
        a.rect(x, y, 6., 17., 0x414b58);
        a.rect(x, y + 16., 23., 1., 0xd0d2ca);
        for j in 0..5 {
            a.rect(x + 8. + j as f32 * 3., y + 2., 1.4, 12., 0x34414f);
        }
    }
    a.mesh()
}
