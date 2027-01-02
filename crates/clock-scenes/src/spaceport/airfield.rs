//! Tracking station, glazed control room and satellite.
use super::{
    Art, band, hash,
    launch::{beam, lamp, mast},
    line,
};
use bevy::prelude::*;

fn dish(a: &mut Art, x: f32, y: f32, side: f32) {
    let c = vec2(x, y + 18.);
    let axis = vec2(side * 0.61, 0.793);
    let rim = |i: i32| {
        let t = (i - 12) as f32 / 12.;
        let p = c + axis.perp() * 18. * t + axis * 7.;
        let offset = axis * (4.9 * (1. - t * t).max(0.).sqrt());
        (p + offset, p - offset)
    };
    band(a, x - 7., y, 14., 4., 0xc0ced5, 0x233746);
    line(a, vec2(x, y + 3.), c - axis * 3., 6., 0x384957);
    a.oval(x, y + 15., 4.2, 4.2, 0x80939f);
    for i in 0..24 {
        let (p, q) = rim(i);
        let (r, s) = rim(i + 1);
        a.band([q, s], [c - axis * 2.; 2], 0x92a8b8, 0x243549);
        if i % 3 == 0 {
            line(a, c - axis * 2., q, 0.85, 0x384b5c);
        }
        a.band([p, r], [q, s], 0x71889f, 0xdce3e2);
        line(a, q, s, 0.95, 0xe8ebea);
    }
    for i in [0, 12, 24] {
        line(a, rim(i).1, c + axis * 21., 0.78, 0x344855);
    }
    line(a, c + axis * 18., c + axis * 23., 3., 0x313a4a);
}

fn station(a: &mut Art, glow: &mut Art) {
    // Recessed bays either side of the entrance, beneath the projecting eaves.
    for side in [-1., 1.] {
        let end = if side < 0. { 134. } else { 149. };
        let at = |x, y| vec2(side * x, y);
        a.band(
            [at(27., 39.), at(end - 13., 39.)],
            [at(31., 0.), at(end, 0.)],
            0x45505e,
            0xc5c9c7,
        );
        for i in 0..3 {
            let u = 38. + i as f32 * 28.;
            a.band(
                [at(u, 31.), at(u + 26., 31.)],
                [at(u + 7., 3.), at(u + 33., 3.)],
                0x192630,
                0x444c54,
            );
            a.band(
                [at(u + 4., 21.), at(u + 26., 21.)],
                [at(u + 8., 4.), at(u + 30., 4.)],
                0x525e6b,
                0x859299,
            );
            for j in 0..4 {
                let h = j as f32 * 4.;
                line(
                    a,
                    at(u + 8. - h * 0.22, 5. + h),
                    at(u + 29. - h * 0.22, 5. + h),
                    0.63,
                    0x444a54,
                );
            }
            for j in 0..3 {
                let x = u + 3. + j as f32 * 7.4;
                let v = at(x, 24.);
                let left = v.x.min(v.x + side * 6.6);
                band(a, left, 24., 6.6, 4., 0x243e52, 0x72a2b2);
                glow.rect(
                    left,
                    24.,
                    6.6,
                    4.,
                    if (i + j) % 4 == 0 { 0xba9266 } else { 0xffdb9b },
                );
            }
            line(a, at(u + 24., 33.), at(u + 33., 1.), 1.6, 0xa1abad);
        }
        a.band(
            [at(17., 43.), at(end - 13., 43.)],
            [at(15., 33.), at(end - 9., 33.)],
            0xc7d0d5,
            0x546674,
        );
        for y in [31., 35., 42.] {
            line(a, at(14., y), at(end - 10., y), 1.35, 0x2e4051);
        }
        a.band(
            [at(0., 39.), at(30., 39.)],
            [at(0., 0.), at(43., 0.)],
            0x273746,
            0x70838e,
        );
        for j in 0..3 {
            let x = 32. + j as f32 * 3.;
            line(a, at(x, 0.), at(x - 10., 37.), 1.7, 0x263441);
            line(a, at(x + 1., 0.), at(x - 9., 37.), 0.8, 0xbac5c5);
        }
        for y in [9., 16., 23.] {
            line(a, at(19., y), at(24., y), 1., 0x273541);
        }
    }
    band(a, -20., 0., 40., 23., 0x1a242f, 0x222b36);
    for x in [-16., 1.] {
        band(a, x, 0., 15., 19., 0x284154, 0x779aa5);
        a.rect(x + 1., 1., 13., 4., 0x253848);
        a.rect(x + 7., 5., 1., 14., 0x1a2a36);
    }
    band(a, -23., 22., 46., 5., 0xaebbbd, 0x394a5b);
    glow.rect(-17., 20., 34., 1.8, 0x98edff);
    glow.disc(vec2(0., 16.), vec2(32., 20.), 0x63dfff, 0.22, 0.);
    for j in 0..3 {
        let w = 29. - j as f32 * 3.;
        band(a, -w, -5. + 2. * j as f32, w * 2., 2., 0xb1bbbf, 0x243643);
    }
}

fn gallery(a: &mut Art, glow: &mut Art) {
    // Bowed glass frontage. The ceiling and consoles follow its perspective.
    let frame = |u: f32, h: f32| vec2(u * (62. + h * 0.36), 41. + h + u * u * 5.);
    for i in -6..6 {
        let u = i as f32 / 6.;
        let v = (i + 1) as f32 / 6.;
        let sill = |h| [frame(u, h), frame(v, h)];
        a.band(sill(31.), sill(0.), 0x163047, 0x5599ac);
        a.band(sill(30.), sill(25.), 0x0f1f30, 0x31465b);
        let x = frame(u + 0.083, 0.).x;
        let y = frame(u + 0.083, 0.).y;
        let w = if i % 3 == 1 { 6. } else { 8. };
        band(a, x - w * 0.5, y + 6., w, 6., 0x1a3543, 0x142433);
        band(
            a,
            x - w * 0.5 + 0.6,
            y + 7.,
            w - 1.2,
            4.,
            0x479bab,
            0x356176,
        );
        glow.rect(x - w * 0.5 + 0.6, y + 7., w - 1.2, 4., 0x6adaec);
        a.rect(x - 0.65, y + 3., 1.3, 4., 0x142238);
        a.band(sill(5.), sill(0.), 0x405367, 0x11263b);
        if i % 3 == 0 {
            let ox = x + 4.;
            a.oval(ox, y + 14., 1.45, 1.85, 0x213948);
            a.oval(ox, y + 9., 2.6, 4., 0x203346);
        }
        // Reflection of the bright cloud bank on the upper panes.
        let k = 18. + (4. * u).sin() * 1.8;
        a.band(
            [frame(u, k + 2.), frame(v, k + 2.5)],
            [frame(u, k), frame(v, k - 0.2)],
            0x487a93,
            0x6191a7,
        );
        line(a, frame(u, 1.), frame(u, 31.), 2.1, 0x14283b);
        line(
            a,
            frame(u + 0.018, 1.),
            frame(u + 0.018, 31.),
            0.7,
            0x9ababf,
        );
        line(a, frame(u, 4.), frame(v, 4.), 1.1, 0x748c97);
        glow.disc(frame(u + 0.08, 12.), vec2(17., 22.), 0x39caff, 0.16, 0.);
        let lo = sill(31.);
        let hi = [
            vec2(u * 43., 99. + u * u * 2.),
            vec2(v * 43., 99. + v * v * 2.),
        ];
        a.band(hi, lo, 0xc3cdd1, 0x546a7b);
        line(a, hi[0], lo[0], 1., 0x4f6372);
        a.band(sill(35.), sill(30.), 0x8095a0, 0x192938);
        a.band(sill(2.), sill(-2.), 0x9eaab1, 0x1c303f);
        let base = |s: f32| vec2(s * 56., 80. + s * s * 3.);
        let top = |s: f32| vec2(s * 48., 87. + s * s * 3.);
        a.band([top(u), top(v)], [base(u), base(v)], 0x253746, 0x384e62);
        let glass = (
            [top(u + 0.02), top(v - 0.02)],
            [base(u + 0.02), base(v - 0.02)],
        );
        a.band(glass.0, glass.1, 0x495e72, 0xb3d6e0);
        glow.band(glass.0, glass.1, 0xb87c42, 0xffeabc);
    }
    line(a, frame(1., 1.), frame(1., 31.), 2., 0x223b48);
    band(a, -44., 96., 88., 4., 0x8f9ca7, 0x263948);
    a.oval(0., 100., 23., 10., 0x95a3ae);
    band(a, -24., 99., 48., 5., 0x768f9c, 0x1e293a);
    for i in -2..=2 {
        a.rect(i as f32 * 7. - 3., 100., 6., 3., 0x447d92);
        glow.rect(i as f32 * 7. - 3., 100., 6., 3., 0x78dfeb);
    }
    for x in [-17., -5., 9.] {
        a.rect(x, 106., 1., 22. + x * 0.54, 0x3f5264);
    }
}

pub(super) fn control() -> (Mesh, Mesh, Mesh) {
    let (mut a, mut glow, mut beacon) = (Art::default(), Art::default(), Art::default());
    a.disc(vec2(0., -4.), vec2(178., 16.), 0x071627, 0.96, 0.);
    for (x, h) in [(66., 184.), (107., 120.), (-13., 144.)] {
        mast(&mut a, x, 24., h - 24., 11.);
        a.rect(x - 0.9, h, 1.8, 25., 0x425362);
        for dy in [15., 25.] {
            band(&mut a, x - 8., h - dy, 16., 2.5, 0xa4b0b9, 0x233345);
        }
        a.oval(x + 5., h - 22., 3.5, 5., 0x748593);
        a.oval(x + 6., h - 21., 2.1, 4., 0xb9c0c3);
        lamp(&mut beacon, x, h + 25., 1.6, 0xff3120);
    }
    station(&mut a, &mut glow);
    gallery(&mut a, &mut glow);
    for (x, y, side) in [(-102., 42., 1.), (-48., 87., 1.), (103., 42., -1.)] {
        dish(&mut a, x, y, side);
    }
    beam(&mut glow, vec2(-57., 76.), vec2(-161., 184.), 42.);
    lamp(&mut glow, -57., 76., 1.3, 0xfff3ce);
    for side in [-1., 1.] {
        glow.disc(vec2(side * 50., 0.), vec2(42., 10.), 0xffc474, 0.16, 0.);
    }
    truck(&mut a, -109., -7.);
    truck(&mut a, 85., -17.);
    (a.mesh(), glow.mesh(), beacon.mesh())
}

fn truck(a: &mut Art, x: f32, y: f32) {
    a.disc(vec2(x, y), vec2(28., 4.), 0x071320, 0.98, 0.);
    band(a, x - 20., y + 3., 40., 4., 0x556571, 0x1a2634);
    band(a, x - 6., y + 7., 24., 13., 0xbfc6c6, 0x707b82);
    band(a, x + 13., y + 7., 6., 13., 0x859396, 0x404c5b);
    a.poly(
        &[
            (x - 20., y + 6.),
            (x - 18., y + 11.),
            (x - 15., y + 16.),
            (x - 8., y + 16.),
            (x - 8., y + 6.),
        ],
        0xbac5c5,
    );
    a.poly(
        &[
            (x - 18., y + 10.),
            (x - 15., y + 15.),
            (x - 10., y + 15.),
            (x - 10., y + 10.),
        ],
        0x243d4f,
    );
    a.rect(x - 15., y + 11., 0.7, 4., 0x81959c);
    a.rect(x - 20., y + 7., 2., 1.3, 0xf0daaa);
    a.rect(x + 17., y + 6., 2., 1., 0xd74329);
    for i in 0..6 {
        a.rect(x - 4. + 2.8 * i as f32, y + 8., 0.6, 11., 0x7a898c);
    }
    for dx in [-13., 6., 13.] {
        a.oval(x + dx, y + 3., 3.2, 3.2, 0x121720);
        a.oval(x + dx, y + 3., 1.6, 1.6, 0x95a09e);
        a.oval(x + dx, y + 3., 0.8, 0.8, 0x2b3e4f);
    }
}

pub(super) fn stars() -> Mesh {
    let mut a = Art::default();
    for i in 0..1090 {
        let p = vec2((hash(i * 13) - 0.5) * 1880., hash(i * 53 + 3) * 501. - 131.);
        let r = 0.4 + hash(i + 17).powi(5) * 1.35;
        // The faintest stars occupy at most one pixel at reference scale.
        if r < 0.68 {
            a.rect(p.x - r * 0.5, p.y - r * 0.5, r, r, 0x879ab4);
        } else {
            a.disc(p, Vec2::splat(r), 0xc8e5ff, 0.89, 0.);
        }
        if i % 34 == 0 {
            a.disc(p, Vec2::splat(5.), 0x88bfff, 0.12, 0.);
        }
    }
    a.mesh()
}
pub(super) fn satellite() -> Mesh {
    let mut a = Art::default();
    for side in [-1., 1.] {
        for i in 0..6 {
            let x = side * (9. + i as f32 * 3.);
            a.rect(x, -5., 3., 10., 0x97b9db);
            a.rect(x, -4.5, 2.6, 9., 0x304e78);
        }
    }
    band(&mut a, -8., -4., 18., 8., 0xe6f7ff, 0x4e6375);
    a.oval(-7., 0., 4., 6., 0x6a859a);
    lamp(&mut a, 5., 2., 1.35, 0xa9e9ff);
    for i in 0..38 {
        let x = -(i as f32) * 4.;
        a.disc(
            vec2(x, 0.),
            vec2(6., 1.1),
            0xb5e4ff,
            0.49 * (1. + x / 152.),
            0.,
        );
    }
    a.mesh()
}
