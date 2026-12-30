//! Geometry is local to the mouth of a balloon or to the centre of the hull.
use super::*;

pub(super) fn basket() -> Mesh {
    let mut a = Art::default();
    for x in [-14., -8., 8., 14.] {
        line(&mut a, vec2(x, -21.), vec2(x * 1.19, 9.), 1.2, 0x342c29);
        line(&mut a, vec2(x, -19.), vec2(x * 0.46, -12.), 0.95, 0x594835);
    }
    band(&mut a, -13., -3., 26., 5., 0x593e34, 0x271822);
    band(&mut a, -6., -13., 12., 4., 0xe8bb69, 0x40271d);
    for j in 0..7 {
        let y = -34. + j as f32 * 2.;
        let w = 12.6 + 0.18 * j as f32;
        a.band(
            [vec2(-w, y), vec2(-w, y + 2.)],
            [vec2(w, y), vec2(w, y + 2.)],
            0x6d351e,
            if j % 2 == 0 { 0xd79049 } else { 0xf2b861 },
        );
    }
    for x in [-12., -6., 6., 12.] {
        line(&mut a, vec2(x, -34.), vec2(x * 1.14, -20.), 1.65, 0x553425);
    }
    band(&mut a, -15., -22., 30., 4., 0xbb7541, 0x432623);
    band(&mut a, -13., -36., 26., 3., 0x814328, 0x351f19);
    a.mesh()
}

pub(super) fn burner() -> Mesh {
    let mut a = Art::default();
    a.disc(vec2(0., 0.), vec2(23., 31.), 0xff871a, 0.7, 0.);
    a.disc(vec2(0., -3.), vec2(7., 12.), 0xffd83e, 1., 0.);
    a.disc(vec2(0., -5.), vec2(4., 6.), 0xfff6ce, 1., 0.14);
    a.mesh()
}

pub(super) const PROP: Vec2 = vec2(-87., -24.);

pub(super) fn ship() -> (Mesh, Mesh) {
    let mut a = Art::default();
    let mut glow = Art::default();
    // Tail fins and rudder trim. The stern of the envelope covers their roots.
    for side in [-1., 1.] {
        let y = side * 37.;
        a.poly(
            &[(-122., y), (-89., y * 0.92), (-54., 0.), (-99., 0.)],
            0x163647,
        );
        a.poly(
            &[
                (-119., y * 0.94),
                (-92., y * 0.84),
                (-63., side * 3.),
                (-101., side * 4.),
            ],
            0x9d3028,
        );
        line(
            &mut a,
            vec2(-113., y * 0.65),
            vec2(-77., side * 9.),
            2.,
            0xffc667,
        );
    }
    for x in [-51., -29., -1., 29., 54.] {
        line(&mut a, vec2(x, -19.), vec2(0.7 * x, -43.), 1.8, 0x273339);
        line(
            &mut a,
            vec2(x, -19.),
            vec2(0.7 * x + 15., -41.),
            1.2,
            0x463b32,
        );
    }
    line(&mut a, PROP, vec2(-50., -21.), 4., 0x654534);
    a.oval(-77., -24., 11., 4.8, 0x243743);
    // Copper-framed observation cabin.
    a.band(
        [vec2(-40., -37.), vec2(58., -37.)],
        [vec2(-31., -55.), vec2(42., -55.)],
        0xa35828,
        0x1d272c,
    );
    band(&mut a, -41., -40., 100., 4., 0xf0cf85, 0x654822);
    for i in 0..10 {
        let x = -33. + 8.6 * i as f32;
        band(&mut a, x, -49., 6.7, 8., 0x112434, 0x8abac8);
        glow.rect(x, -49., 6.7, 8., 0xffce71);
        glow.disc(vec2(x + 3., -45.), vec2(11., 9.), 0xffb14c, 0.38, 0.);
    }
    line(&mut a, vec2(-34., -51.), vec2(47., -51.), 1.6, 0xd2a15d);
    a.oval(10., -56., 9., 3.1, 0x1c303d);
    glow.disc(vec2(10., -58.), Vec2::splat(7.), 0xf85531, 0.97, 0.);
    (a.mesh(), glow.mesh())
}

pub(super) fn screw() -> Mesh {
    let mut a = Art::default();
    a.oval(0., 0., 3.7, 3.7, 0xefad56);
    for s in [-1., 1.] {
        a.arc(
            Vec2::ZERO,
            vec2(-2. * s, 13. * s),
            vec2(0., 17. * s),
            (4., 1.),
            0x654829,
        );
        a.oval(0., s * 16., 1.6, 1.8, 0xffce63);
    }
    a.mesh()
}

pub(super) fn kite() -> Mesh {
    let mut a = Art::default();
    for s in [-1., 1.] {
        a.poly(
            &[(0., 19.), (s * 14., 2.), (0., 2.)],
            if s < 0. { 0xdd442e } else { 0xffbb43 },
        );
        a.poly(
            &[(0., -23.), (s * 14., 2.), (0., 2.)],
            if s < 0. { 0xffcf60 } else { 0xc74627 },
        );
    }
    a.arc(
        vec2(0., -23.),
        vec2(-6., -53.),
        vec2(-39., -64.),
        (1.45, 0.6),
        0x723423,
    );
    for i in 1..=4 {
        let t = i as f32 * 0.21;
        let p = vec2(0., -23.) + vec2(-12., -60.) * t + vec2(-27., 19.) * t * t;
        for x in [-5., 5.] {
            a.poly(
                &[(p.x, p.y), (p.x + x, p.y - 3.), (p.x + x, p.y + 3.)],
                0xcc4b23,
            );
        }
    }
    a.mesh()
}
