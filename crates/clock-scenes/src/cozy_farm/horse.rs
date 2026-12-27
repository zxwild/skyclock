//! A grazing bay mare. Positions are in hoof space, except for the poll and jaw.
use super::{Art, ease, hash, line};
use bevy::prelude::*;

pub(super) const SHOULDER: Vec2 = vec2(-39., 76.);
pub(super) const DOCK: Vec2 = vec2(52., 85.);
const NECK: Vec2 = vec2(-50., 35.);
pub(super) struct Pose {
    pub poll: Vec2,
    pub neck: f32,
    pub head: f32,
    pub flick: f32,
    pub tail: f32,
    pub chew: f32,
}

pub(super) fn pose(t: f32, win: f32) -> Pose {
    let phase = t.rem_euclid(14.);
    let alert = (ease((phase - 5.) / 1.35) * ease((10.3 - phase) / 2.)).max(ease(win * 1.25));
    let neck = 1.22 - 1.24 * alert + 0.021 * (t * 2.9).sin();
    Pose {
        neck,
        poll: SHOULDER + Vec2::from_angle(neck).rotate(NECK),
        head: 0.12 - 0.37 * alert + 0.036 * (t * 2.4).sin(),
        flick: 0.3 * (t * 9.).sin() * ease((t * 1.9).cos() * 3. - 1.95),
        chew: (1. - alert) * (0.5 + 0.5 * (t * 8.).sin()),
        tail: 0.06 + 0.069 * (t * 2.).sin() + 0.5 * ease((t * 1.5).sin() * 3. - 2.),
    }
}

// Interpolate the two contours together. A separate strip above the muscle
// line carries the highlight over the croup, withers and cheek.
fn coat(a: &mut Art, points: &[(f32, f32, f32)], colors: [u32; 3]) {
    let last = points.len() - 1;
    let knot = |i: usize| {
        let (x, y, z) = points[i.min(last)];
        vec3(x, y, z)
    };
    let sample = |j: usize| {
        let i = j / 5;
        let t = (j % 5) as f32 * 0.2;
        let (p, q, r, s) = (knot(i.saturating_sub(1)), knot(i), knot(i + 1), knot(i + 2));
        q + (r - p + ((2. * p - 5. * q + 4. * r - s) + (3. * (q - r) + s - p) * t) * t) * (0.5 * t)
    };
    for k in 0..2 {
        a.ribbon(
            (0..=5 * last).map(|j| {
                let v = sample(j);
                let p = vec2(v.x, v.y);
                let q = vec2(v.x, v.z);
                let ridge = p.lerp(q, 0.29);
                if k == 0 { (p, ridge) } else { (ridge, q) }
            }),
            colors[k],
            colors[k + 1],
        );
    }
}

fn leg(a: &mut Art, x: f32, hind: bool, far: bool) {
    let offset = if far {
        if hind { -13. } else { 9. }
    } else {
        0.
    };
    let knee = x + if hind { 6. } else { -1. } + offset * 0.8;
    let hoof = x + offset;
    let c = if far { 0x40241d } else { 0x653427 };
    a.arc(
        vec2(x, 70.),
        vec2(x + offset * 0.5 - 3., 48.),
        vec2(knee, 34.),
        (21., 7.),
        c,
    );
    a.oval(knee, 34., 4.5, 5., c);
    a.arc(
        vec2(knee, 35.),
        vec2(hoof + 1., 23.),
        vec2(hoof, 10.),
        (6., 4.5),
        0x2c2221,
    );
    a.oval(hoof, 10., 3.7, 3.6, 0x332523);
    line(
        a,
        vec2(hoof, 10.),
        vec2(hoof - 3., 4.),
        5.,
        if far { 0x312324 } else { 0xb28a66 },
    );
    a.band(
        [vec2(hoof - 6., 5.), vec2(hoof, 5.)],
        [vec2(hoof - 9., 0.), vec2(hoof + 1., 0.)],
        0x423430,
        0x201d20,
    );
}

pub(super) fn body() -> Mesh {
    let mut a = Art::default();
    a.disc(vec2(-5., 1.), vec2(98., 10.), 0x231c18, 0.7, 0.);
    for far in [true, false] {
        leg(&mut a, -38., false, far);
        leg(&mut a, if far { 28. } else { 39. }, true, far);
    }
    coat(
        &mut a,
        &[
            (-54., 73., 68.),
            (-49., 85., 60.),
            (-36., 94., 56.),
            (-10., 90., 52.),
            (11., 90., 54.),
            (31., 95., 60.),
            (47., 91., 52.),
            (55., 83., 66.),
            (56., 76., 75.),
        ],
        [0x672e1d, 0xb35a31, 0x48251d],
    );
    coat(
        &mut a,
        &[
            (20., 76., 76.),
            (28., 88., 63.),
            (39., 93., 51.),
            (48., 89., 57.),
            (54., 80., 73.),
        ],
        [0x9d4725, 0xbd6335, 0x583125],
    );
    a.disc(vec2(-35., 71.), vec2(17., 17.), 0xa05229, 0.95, 0.);
    a.disc(vec2(-8., 75.), vec2(28., 16.), 0xffb360, 0.21, 0.);
    a.mesh()
}

pub(super) fn neck() -> Mesh {
    let mut a = Art::default();
    coat(
        &mut a,
        &[
            (-57., 36., 30.),
            (-49., 42., 24.),
            (-29., 37., 5.),
            (-13., 28., -9.),
            (0., 17., -15.),
            (10., 9., -2.),
            (13., 4., 3.),
        ],
        [0x46251b, 0xa94a25, 0x582b20],
    );
    a.arc(
        vec2(-51., 37.),
        vec2(-30., 40.),
        vec2(6., 14.),
        (11., 6.),
        0x2a1815,
    );
    for j in 0..30 {
        let u = j as f32 / 30.;
        let p = vec2(-52. + 55. * u, 42. - 7. * u - 18. * u * u);
        a.arc(
            p,
            p + vec2(6., 2.),
            p + vec2(12. + 5. * hash(j), -9. - hash(j + 87) * 9.),
            (3.5, 0.36),
            if j % 5 == 0 { 0x513326 } else { 0x261c1c },
        );
    }
    a.mesh()
}
pub(super) fn jaw() -> Mesh {
    let mut a = Art::default();
    a.arc(
        vec2(0., -14.),
        vec2(-9., -32.),
        vec2(-19., -37.),
        (12., 6.),
        0x4c2c22,
    );
    a.oval(-18., -37., 5., 2.2, 0x382522);
    a.mesh()
}

pub(super) fn head() -> Mesh {
    let mut a = Art::default();
    a.poly(&[(3., 0.), (8., 12.), (9., 6.), (7., -1.)], 0x321f17);
    coat(
        &mut a,
        &[
            (-24., -29., -34.),
            (-21., -20., -38.),
            (-17., -11., -38.),
            (-10., 1., -29.),
            (-4., 5., -23.),
            (6., 3., -23.),
            (12., -5., -17.),
            (12.5, -9., -13.),
        ],
        [0x683320, 0xb15a2d, 0x553022],
    );
    a.disc(vec2(1., -14.), vec2(9., 9.), 0xd17a41, 0.6, 0.);
    a.oval(-18., -33., 7., 5.8, 0x46302a);
    a.oval(-21., -32., 2., 1.36, 0x171516);
    a.arc(
        vec2(-24., -35.),
        vec2(-20., -36.),
        vec2(-14., -35.),
        (1., 0.4),
        0x231a18,
    );
    a.arc(
        vec2(-11., -4.),
        vec2(-17., -12.),
        vec2(-21., -26.),
        (4., 1.),
        0xf0d8ae,
    );
    a.oval(-7., -9., 2.6, 1.9, 0x211819);
    a.oval(-7.7, -8.5, 0.7, 0.7, 0xffefd5);
    for j in 0..6 {
        a.arc(
            vec2(2., 4.),
            vec2(-7., 9.),
            vec2(-12., -j as f32),
            (3., 0.6),
            0x291a1b,
        );
    }
    a.mesh()
}
pub(super) fn ear() -> Mesh {
    let mut a = Art::default();
    a.arc(
        vec2(-3., 0.),
        vec2(-6., 8.),
        vec2(-5., 15.),
        (7., 0.6),
        0x402019,
    );
    a.arc(
        vec2(-4., 3.),
        vec2(-6., 9.),
        vec2(-5., 12.),
        (3., 0.2),
        0xbd7749,
    );
    a.mesh()
}
pub(super) fn tail() -> Mesh {
    let mut a = Art::default();
    for i in 0..29 {
        let h = hash(i + 115);
        let p = vec2(11. + hash(i) * 20., -55. - h * 15.);
        a.arc(
            Vec2::ZERO,
            vec2(17. + h * 10., -8.),
            p,
            (6., 0.4),
            if i % 5 == 0 { 0x4e3024 } else { 0x221b1c },
        );
    }
    a.mesh()
}
