//! Runway, tracking dishes and glazed control room.
use super::{
    Art, band, hash,
    launch::{lamp, mast},
    line,
};
use bevy::prelude::*;

fn dish(a: &mut Art, x: f32, y: f32, side: f32) {
    a.rect(x - 3., y, 6., 14., 0x465766);
    a.rect(x - 7., y, 14., 4., 0x283947);
    let centre = vec2(x, y + 18.);
    let axis = vec2(side * 0.65, 0.76);
    let rim = |i: i32| {
        let t = (i as f32 - 8.) / 8.;
        centre + axis.perp() * 18. * t + axis * (8. * t * t)
    };
    for i in 0..16 {
        a.band(
            [rim(i), rim(i + 1)],
            [centre - axis * 3., centre - axis * 3.],
            0xa6bacb,
            0x485568,
        );
        a.band(
            [rim(i), rim(i + 1)],
            [rim(i) - axis * 2., rim(i + 1) - axis * 2.],
            0xe1ebf1,
            0x41556b,
        );
        line(a, centre - axis * 3., rim(i), 1., 0x657a90);
    }
    for i in [0, 8, 16] {
        line(a, rim(i), centre + axis * 20., 0.85, 0x27384b);
    }
    a.oval(x + axis.x * 20., y + 18. + axis.y * 20., 2., 2., 0x142a40);
}

pub(super) fn control() -> (Mesh, Mesh, Mesh) {
    let (mut a, mut glow, mut beacon) = (Art::default(), Art::default(), Art::default());
    a.disc(vec2(0., -4.), vec2(194., 15.), 0x14212c, 0.91, 0.);
    for (x, h) in [(66., 184.), (107., 107.), (-10., 141.)] {
        mast(&mut a, x, 24., h - 24., 11.);
        a.rect(x - 1., h, 2., 25., 0x425362);
        a.rect(x - 9., h - 15., 18., 3., 0x25405a);
        a.oval(x + 5., h - 23., 4., 7., 0xb9c0c3);
        lamp(&mut beacon, x, h + 25., 2., 0xff3120);
    }
    for (x, y, side) in [(-102., 38., 1.), (-44., 79., 1.), (93., 38., -1.)] {
        dish(&mut a, x, y, side);
    }
    a.band(
        [vec2(-121., 40.), vec2(142., 40.)],
        [vec2(-137., 0.), vec2(151., 0.)],
        0xc7cdd2,
        0x5d6976,
    );
    band(&mut a, -126., 34., 268., 6., 0x606976, 0x22394c);
    for j in -6..=6 {
        let x = j as f32 * 20.;
        a.rect(x - 8., 3., 17., 30., 0x354658);
        band(&mut a, x - 7., 6., 15., 17., 0x8594a1, 0x4f5e69);
        a.rect(x - 7., 26., 14., 5., 0xcce5ed);
        glow.rect(x - 7., 26., 14., 5., 0xffdc91);
    }
    a.poly(&[(-41., 0.), (-29., 39.), (29., 39.), (41., 0.)], 0x414e5a);
    a.rect(-19., 0., 38., 24., 0x192836);
    for x in [-16., 1.] {
        band(&mut a, x, 0., 15., 21., 0x84d2e8, 0x233948);
    }
    glow.rect(-18., 20., 36., 2., 0x89eeff);
    glow.disc(vec2(0., 16.), vec2(32., 20.), 0x63dfff, 0.28, 0.);
    for side in [-1., 1.] {
        for j in 0..3 {
            let x = side * (34. + j as f32 * 2.5);
            line(&mut a, vec2(x, 0.), vec2(x * 0.7, 38.), 1.3, 0x8197aa);
        }
        for j in 0..6 {
            a.rect(44. * side - 9., 3. + j as f32 * 3., 18., 1.6, 0x464e58);
        }
    }
    band(&mut a, -27., -2., 54., 4., 0xa5bcc0, 0x343d52);
    for i in -4..=4 {
        let x = i as f32 * 15.;
        let b = vec2(x * 0.85, 44.);
        let t = vec2(x, 70.);
        a.band(
            [t - Vec2::X * 7.5, t + Vec2::X * 7.5],
            [b - Vec2::X * 6.5, b + Vec2::X * 6.5],
            0x183b58,
            0x94c3cd,
        );
        a.rect(b.x - 5., 44., 10., 6., 0x32425a);
        glow.rect(b.x - 4., 47., 7., 4., 0x78e8ff);
        glow.disc(t - Vec2::Y * 16., vec2(23., 20.), 0x32cbff, 0.21, 0.);
        line(&mut a, b - vec2(6., 0.), t - vec2(7.5, 0.), 2., 0x2a404f);
        line(&mut a, b + vec2(4., 8.), t + vec2(3., -2.), 1., 0xcddfdf);
    }
    for (y, r, top, c, d) in [
        (69., 79., 46., 0xa1b1bf, 0xdee4e9),
        (83., 50., 28., 0xe1e3e2, 0x718192),
        (96., 29., 16., 0xf5f5f6, 0x8598a7),
    ] {
        a.band(
            [vec2(-top, y + 13.), vec2(top, y + 13.)],
            [vec2(-r, y), vec2(r, y)],
            c,
            d,
        );
        band(&mut a, -r, y, r * 2., 3., 0x475b71, 0x20354a);
        for i in -3..=3 {
            let u = i as f32 / 4.;
            line(
                &mut a,
                vec2(r * u, y + 3.),
                vec2(top * u, y + 13.),
                1.,
                0x768696,
            );
        }
    }
    for (y, r) in [(42., 64.), (63., 69.), (80., 56.), (98., 25.)] {
        a.rect(-r, y, r * 2., 2., 0x23394a);
    }
    for i in -3..=3 {
        let x = i as f32 * 14. - 6.;
        a.rect(x, 74., 12., 5., 0x4b7184);
        glow.rect(x, 74., 12., 5., 0xffca76);
    }
    glow.shaft(vec2(-57., 76.), vec2(-161., 184.), 42.);
    for i in -9..=9 {
        let x = i as f32 * 6.;
        a.rect(x, 40., 1., 7., 0x566975);
    }
    a.rect(-54., 46., 108., 1., 0x435364);
    truck(&mut a, -110., -7.);
    truck(&mut a, 63., -19.);
    (a.mesh(), glow.mesh(), beacon.mesh())
}

fn truck(a: &mut Art, x: f32, y: f32) {
    a.disc(vec2(x, y), vec2(24., 4.), 0x0e1820, 0.92, 0.);
    band(a, x - 17., y + 3., 34., 9., 0xfff6da, 0x556073);
    band(a, x - 14., y + 11., 14., 6., 0xa9ccde, 0x152633);
    a.rect(x - 1., y + 11., 18., 4., 0x929eaa);
    for dx in [-11., 9., 14.] {
        a.oval(x + dx, y + 3., 3., 3., 0x16212f);
        a.oval(x + dx, y + 3., 1.4, 1.4, 0xb8b2ac);
    }
}

pub(super) fn ground() -> (Mesh, Mesh) {
    let (mut a, mut lights) = (Art::default(), Art::default());
    for (j, y, c, d) in [
        (0, -194., 0x7890aa, 0xabc7db),
        (1, -208., 0x637e8c, 0x839795),
        (2, -218., 0x354d4d, 0x657363),
    ] {
        let edges = (-244..=244).map(|i| {
            let x = i as f32 * 4.;
            let h = y
                + (0.016 * x + j as f32 * 4.).sin() * 5.
                + (x * 0.04).sin() * 2.
                + hash(i + j * 529) * (3. + j as f32);
            (vec2(x, h), vec2(x, y - 28.))
        });
        a.ribbon(edges, c, d);
    }
    band(&mut a, -975., -370., 1950., 146., 0x95a360, 0x55612f);
    band(&mut a, -975., -270., 1950., 45., 0xa9acac, 0x848b8f);
    for i in -16..16 {
        let x = i as f32 * 62.;
        line(&mut a, vec2(x, -225.), vec2(x * 1.2, -270.), 0.8, 0x666d70);
    }
    for side in [-1., 1.] {
        let road =
            |t: f32, x: f32| vec2((320. + t * 304. + x * (0.46 + t)) * side, -260. - t * 110.);
        a.band(
            [road(0., -49.), road(0., 49.)],
            [road(1., -49.), road(1., 49.)],
            0x828689,
            0x4e5766,
        );
        for edge in [-1., 1.] {
            line(
                &mut a,
                road(0., 49. * edge),
                road(1., 49. * edge),
                1.7,
                0xe8dec9,
            );
            for i in 0..10 {
                let t = (i as f32 / 10.).powi(2);
                let p = road(t, 54. * edge);
                lamp(&mut lights, p.x, p.y, 1. + t * 1.5, 0xffb34d);
            }
        }
        for i in 0..10 {
            let t = i as f32 / 10.;
            line(&mut a, road(t, 0.), road(t + 0.044, 0.), 1.65, 0xfff7e2);
        }
    }
    let strip = |t: f32, x: f32| vec2(x * (62. + 145. * t), -224. - 146. * t);
    a.band(
        [strip(0., -1.), strip(0., 1.)],
        [strip(1., -1.), strip(1., 1.)],
        0x8e979e,
        0x575f6b,
    );
    for x in [-1., 1.] {
        for dx in [0.36, 0.58, 0.75, 0.96, 1.] {
            line(
                &mut a,
                strip(0., dx * x),
                strip(1., dx * x),
                if dx > 0.9 { 1.8 } else { 0.7 },
                if dx > 0.9 { 0xdad3b9 } else { 0x495463 },
            );
        }
    }
    for i in 0..14 {
        let t = (i as f32 / 14.).powi(2);
        line(&mut a, strip(t, -1.), strip(t, 1.), 0.75, 0x424e56);
        line(
            &mut a,
            strip(t, 0.),
            strip(t + 0.032 + 0.042 * t, 0.),
            1.8 + t * 3.,
            0xfdf3de,
        );
        for x in [-1., 1.] {
            let p = strip(t, x);
            lamp(&mut lights, p.x, p.y, 0.7 + 1.8 * t, 0xffd483);
        }
    }
    a.disc(vec2(0., -304.), vec2(266., 24.), 0x132333, 0.66, 0.);
    (a.mesh(), lights.mesh())
}

pub(super) fn stars() -> Mesh {
    let mut a = Art::default();
    for i in 0..1090 {
        let p = vec2((hash(i * 13) - 0.5) * 1880., hash(i * 53 + 3) * 501. - 131.);
        let r = 0.4 + hash(i + 17).powi(5) * 1.35;
        a.disc(p, Vec2::splat(r), 0xc8e5ff, 0.89, 0.);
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
