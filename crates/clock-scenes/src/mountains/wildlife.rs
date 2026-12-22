use crate::art::Art;
use bevy::prelude::*;

// The cable and the suspension clamp use the exact same catenary approximation.
pub fn cable_y(u: f32) -> f32 {
    419. - 290. * u + 61. * u * u
}

pub fn cable() -> Mesh {
    let mut a = Art::default();
    for dy in [0., 5.] {
        a.arc(
            vec2(0., cable_y(0.) + dy),
            vec2(352., 419. - 145. * 1.1 + dy),
            vec2(704., cable_y(1.1) + dy),
            (2.1, 2.1),
            0x31354b,
        );
    }
    a.mesh()
}
pub fn gondola() -> Mesh {
    let mut a = Art::default();
    for x in [-5., 5.] {
        a.oval(x, 2., 3., 3., 0x212b3d);
    }
    a.rect(-8., -2., 16., 4., 0x182c3d);
    a.arc(
        vec2(-2., 0.),
        vec2(-9., -13.),
        vec2(2., -16.),
        (3., 4.),
        0x223146,
    );
    a.poly(
        &[
            (-22., -15.),
            (19., -15.),
            (24., -24.),
            (21., -51.),
            (-20., -51.),
            (-24., -40.),
        ],
        0x81203a,
    );
    a.rect(-21., -48., 39., 30., 0xef342e);
    a.rect(-23., -35., 46., 17., 0x222c43);
    for x in [-21., -9., 3., 15.] {
        let w = if x == 15. { 6. } else { 10. };
        a.rect(x, -33., w, 13., 0x539cb5);
        a.poly(&[(x, -32.), (x, -20.), (x + w, -20.)], 0xb5e8ee);
    }
    a.rect(-22., -40., 44., 3., 0xffefd0);
    a.rect(-21., -17., 42., 2., 0xff8c4b);
    a.rect(-17., -52., 35., 3., 0x353445);
    a.oval(0., -43., 3., 3., 0xffe189);
    a.mesh()
}
pub fn eagle(wing: bool) -> Mesh {
    let mut a = Art::default();
    if wing {
        for s in [-1., 1.] {
            a.poly(
                &[(0., 0.), (s * 10., 10.), (s * 25., 9.), (s * 9., 1.)],
                0x452e35,
            );
            a.poly(
                &[(0., 2.), (s * 11., 11.), (s * 24., 9.), (s * 10., 7.)],
                0x936141,
            );
            for i in 0..5 {
                let y = 11. - 1.6 * i as f32;
                a.poly(
                    &[
                        (s * 12., y),
                        (s * (29. - i as f32), y - 1. - i as f32),
                        (s * 10., y - 3.),
                    ],
                    0x352a39,
                );
            }
        }
    } else {
        a.poly(&[(-2., 1.), (-5., -9.), (5., -9.), (2., 2.)], 0x422e34);
        a.oval(0., 0., 4., 6., 0x764329);
        a.oval(0., 3., 3., 2.8, 0xffe5ad);
        a.poly(&[(2., 4.), (6., 3.), (2., 2.)], 0xffae31);
    }
    a.mesh()
}
pub fn chamois(part: u8) -> Mesh {
    let mut a = Art::default();
    let dark = 0x492d2c;
    match part {
        0 => {
            a.oval(0., 0., 18., 8., 0x984f2d);
            a.oval(1., -3., 13., 5., 0xf2c486);
            a.oval(-11., 0., 7., 7., 0xbd6c32);
            a.poly(&[(-16., 4.), (-22., 11.), (-17., 1.)], dark);
            a.poly(&[(6., 4.), (16., 15.), (20., 10.), (13., -6.)], 0x91502d);
        }
        1 => {
            for dx in [-3., 2.] {
                a.arc(
                    vec2(dx, 5.),
                    vec2(dx - 2., 20.),
                    vec2(dx - 6., 14.),
                    (2., 0.9),
                    dark,
                );
            }
            a.poly(&[(0., 3.), (-10., 10.), (-7., 3.)], dark);
            a.oval(1., 2., 7., 6., 0xd08745);
            a.poly(
                &[(0., 4.), (6., 5.), (12., -3.), (9., -6.), (1., -4.)],
                0xffdc99,
            );
            a.arc(vec2(-3., 5.), vec2(4., 4.), vec2(11., -3.), (3., 2.), dark);
            a.oval(4., 3., 1.6, 1.6, 0x1c1825);
            a.oval(10., -3., 2., 2., dark);
        }
        _ => {
            a.poly(&[(-3., 0.), (2., 0.), (3., -10.), (-1., -11.)], 0x8d4929);
            a.poly(&[(-1., -9.), (2., -9.), (0., -20.), (-2., -20.)], dark);
            a.rect(-2., -21., 5., 2., dark);
        }
    }
    a.mesh()
}
pub fn marmot(rock: bool) -> Mesh {
    let mut a = Art::default();
    if rock {
        a.poly(
            &[
                (-38., -31.),
                (-29., -5.),
                (-9., 1.),
                (19., -1.),
                (34., -11.),
                (38., -31.),
            ],
            0x454559,
        );
        a.poly(
            &[
                (-38., -26.),
                (-29., -5.),
                (-9., 1.),
                (6., -6.),
                (-17., -12.),
            ],
            0x99989a,
        );
        a.poly(&[(-9., 1.), (19., -1.), (34., -11.), (7., -7.)], 0x757989);
    } else {
        a.oval(0., 4., 12., 16., 0x8e5032);
        a.oval(1., 4., 8., 12., 0xf6c68e);
        for x in [-8., 8.] {
            a.oval(x, 23., 4., 4., 0x643429);
        }
        a.oval(0., 17., 12., 11., 0xbf7737);
        for x in [-5., 5.] {
            a.oval(x, 19., 2.2, 2.7, 0x271e26);
            a.oval(x - 0.5, 20., 0.65, 0.8, 0xffffff);
            a.oval(x * 0.64, 13., 4.8, 3.7, 0xffd9a1);
            a.oval(x * 1.9, 3., 3.4, 4.6, 0x864029);
        }
        a.oval(0., 16., 3., 2., 0x3a2020);
    }
    a.mesh()
}
pub fn butterfly() -> Mesh {
    let mut a = Art::default();
    for s in [-1., 1.] {
        a.oval(s * 4., 2., 4., 5., 0x47293c);
        a.oval(s * 4., 2., 3.2, 4., 0xff9130);
        a.oval(s * 3., -3., 2.8, 2.5, 0xffd041);
        a.oval(s * 5., 4., 1., 1., 0xffefd9);
    }
    a.oval(0., 0., 1.1, 4., 0x452638);
    a.mesh()
}
