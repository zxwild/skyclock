//! Curved, softly shaded silhouettes. Each head rotates about the base of the neck.
use super::*;

// Catmull-Rom sections (x, top, bottom) keep the shoulder, belly and muzzle continuous.
fn coat(a: &mut Art, points: &[(f32, f32, f32)], high: u32, mid: u32, low: u32) {
    let sample = |i: usize| {
        let k = (i / 6).min(points.len() - 2);
        let t = i as f32 / 6. - k as f32;
        let get = |j: usize| Vec3::from(points[j.min(points.len() - 1)]);
        let (p, q, r, s) = (get(k.saturating_sub(1)), get(k), get(k + 1), get(k + 2));
        let v = q
            + (r - p + (2. * p - 5. * q + 4. * r - s + (3. * (q - r) + s - p) * t) * t) * (t * 0.5);
        (v.xy(), v.xz())
    };
    let steps = (points.len() - 1) * 6;
    for (start, end, c, d) in [(0., 0.43, high, mid), (0.43, 1., mid, low)] {
        a.ribbon(
            (0..=steps).map(|i| {
                let (p, q) = sample(i);
                (p.lerp(q, start), p.lerp(q, end))
            }),
            c,
            d,
        );
    }
}

fn leg(a: &mut Art, x: f32, offset: f32, far: bool) {
    let (lit, shade) = if far {
        (0x9fb4bc, 0x607894)
    } else {
        (0xeee8d4, 0x9cbbcd)
    };
    let paw = x + offset;
    let curve = |t: f32| {
        let w = 8.6 + 8. * (t * t) + 1.5 * (t * 7.).sin();
        let k = paw - offset * t + 3.1 * (t * 4.6).sin();
        (vec2(k - w, 6. + t * 49.), vec2(k + w, 6. + t * 49.))
    };
    a.ribbon((0..=16).map(|i| curve(i as f32 / 16.)), lit, shade);
    a.disc(vec2(paw - 4., 5.), vec2(13., 5.5), lit, 1., 1.);
    a.oval(paw - 5., 1.9, 12., 1.4, shade);
    for i in 0..3 {
        a.oval(paw - 16. + i as f32 * 2., 2.8, 1.35, 0.82, 0x445665);
    }
}

pub(super) fn body() -> Mesh {
    let mut a = Art::default();
    for x in [-39., 30.] {
        leg(&mut a, x, if x < 0. { -13. } else { -8. }, true);
    }
    a.oval(60., 49., 6., 10., 0xe3e0d3);
    coat(
        &mut a,
        &[
            (-63., 60., 51.),
            (-55., 71., 39.),
            (-32., 80., 26.),
            (-5., 77., 22.),
            (18., 79., 23.),
            (41., 75., 25.),
            (56., 64., 31.),
            (61., 49., 45.),
        ],
        0xfffae5,
        0xf8f2dd,
        0x8daabe,
    );
    leg(&mut a, -38., -1., false);
    leg(&mut a, 38., 7., false);
    for (x, r) in [(-38., 20.), (38., 23.)] {
        a.disc(vec2(x, 51.), vec2(r, 21.), 0xfdf3d8, 0.97, 0.);
        a.arc(
            vec2(x + 11., 16.),
            vec2(x + 4., 45.),
            vec2(x + 17., 62.),
            (1.1, 0.),
            0xb2bdba,
        );
    }
    // Fine guard hairs are concentrated around the contour.
    for i in 0..88 {
        let x = hash(i) * 68. - 29.;
        let y = 78. + 1.45 * (x * 0.18).sin() - hash(i + 226) * 2.;
        a.poly(
            &[
                (x, y - 2.),
                (x + 2., y + hash(i + 108) * 3.),
                (x + 2.4, y - 2.),
            ],
            0xfffae5,
        );
    }
    a.mesh()
}

pub(super) fn head(cub: bool) -> Mesh {
    let mut a = Art::default();
    let k = if cub { 1.22 } else { 1. };
    a.oval(-30., 16., 5. * k, 6. * k, 0xb3b9af);
    coat(
        &mut a,
        &[
            (-69., -1., -6.),
            (-62., 3., -13.),
            (-49., 8., -16.),
            (-39., 14., -19.),
            (-24., 16., -18.),
            (-5., 16., -19.),
            (9., 13., -21.),
            (16., 5., -11.),
        ],
        0xfff9e4,
        0xf7eed7,
        0xb5c8cc,
    );
    a.disc(vec2(-25., 1.), vec2(16., 14.), 0xfffaed, 0.84, 0.);
    a.oval(-22., 14., 5.8 * k, 6. * k, 0xf8f0d7);
    a.oval(-22.9, 14., 3.85 * k, 4. * k, 0x766a5b);
    a.oval(-21., 13., 2.2 * k, 2.8 * k, 0xb3a07e);
    a.oval(-66., -3., 5.4, 4., 0x172133);
    a.oval(-67., -1.3, 2.1, 0.65, 0x8493a1);
    a.arc(
        vec2(-67., -6.),
        vec2(-61., -12.),
        vec2(-50., -9.),
        (1.3, 0.45),
        0x433933,
    );
    a.oval(-42., 3., 3.1 * k, 2.2 * k, 0x897758);
    a.oval(-42.6, 3.2, 2. * k, 2. * k, 0x121c26);
    a.oval(-43.1, 3.9, 0.63 * k, 0.63 * k, 0xffffff);
    a.arc(
        vec2(-47., 6.),
        vec2(-44., 10.),
        vec2(-38., 7.),
        (0.9, 0.1),
        0xd0bc93,
    );
    for i in 0..13 {
        a.oval(
            -62. + hash(i + 71) * 10.,
            -3. - hash(i + 111) * 4.,
            0.46,
            0.35,
            0x907f6c,
        );
    }
    a.mesh()
}

pub(super) fn tracks() -> Mesh {
    let mut a = Art::default();
    for i in 0..10 {
        let t = i as f32 / 9.;
        let x = 79. + t * t * 160. + if i % 2 == 0 { 6. } else { -6. };
        let p = vec2(x, -41. - t * 77.);
        let r = vec2(5.4, 3.0) * (0.71 + t * 0.97);
        a.disc(p - Vec2::Y, r * 1.3, 0xfaffff, 0.94, 0.);
        a.disc(p, r, 0x5384a1, 0.9, 0.22);
        for j in -2..=2 {
            let dir = Vec2::from_angle(2.6 + 0.49 * j as f32);
            a.disc(p + dir * r * 1.1, r * 0.34, 0x5b80a0, 0.92, 0.);
        }
    }
    a.mesh()
}

pub(super) fn shadow() -> Mesh {
    let mut a = Art::default();
    a.disc(vec2(-2., 2.), vec2(86., 9.), 0x355380, 0.83, 0.);
    for x in [-55., -40., 20., 43.] {
        a.disc(vec2(x, 1.), vec2(21., 3.), 0x214061, 0.91, 0.);
    }
    a.mesh()
}

pub(super) fn narwhal() -> Mesh {
    let mut a = Art::default();
    coat(
        &mut a,
        &[
            (-53., 3., 0.),
            (-47., 11., 0.),
            (-29., 16., 0.),
            (-11., 17., 0.),
            (19., 13., 0.),
            (40., 6., 0.),
            (54., 0., 0.),
        ],
        0x9bacb0,
        0x42546b,
        0x233853,
    );
    for i in 0..138 {
        let x = hash(i + 300) * 77. - 42.;
        let y = 1.4 + hash(i + 81) * (11. - 0.004 * x * x);
        a.oval(
            x,
            y,
            0.34 + hash(i) * 1.1,
            0.66,
            if i % 3 == 0 { 0x273347 } else { 0xa6b6bf },
        );
    }
    a.arc(
        vec2(-51., 6.),
        vec2(-75., 12.),
        vec2(-101., 19.),
        (3.9, 0.16),
        0xffedc6,
    );
    for i in 0..10 {
        let p = vec2(-52., 5.) + vec2(-3., 0.82) * i as f32;
        line(&mut a, p, p + vec2(-1., 2.6), 0.7, 0xc6a885);
    }
    a.oval(-40., 5.8, 1.7, 1.25, 0x172334);
    a.oval(-40.4, 6.2, 0.45, 0.45, 0xffffff);
    a.mesh()
}

pub(super) fn foam() -> Mesh {
    let mut a = Art::default();
    for i in 0..60 {
        let x = hash(i + 220) * 133. - 66.;
        a.disc(
            vec2(x, hash(i + 82) * 2.),
            vec2(2. + hash(i) * 6., 1.25),
            0xe0fcff,
            0.92,
            0.,
        );
    }
    for i in [1., -1.] {
        a.arc(
            vec2(-75., 0.),
            vec2(0., i * 10.),
            vec2(79., 1.),
            (0.22, 1.1),
            0xb0e9ee,
        );
    }
    a.mesh()
}

pub(super) fn breath() -> Mesh {
    let mut a = Art::default();
    for i in 0..10 {
        let p = vec2(hash(38 + i) - 0.5, hash(105 + i)) * 16.;
        a.disc(
            p + Vec2::X * p.y * 0.4,
            Vec2::splat(5. + p.y * 0.54),
            0xe9ffff,
            0.28,
            0.,
        );
    }
    a.mesh()
}
