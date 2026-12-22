use super::art::Art;
use bevy::prelude::*;

/// Distant stepped shrines peek through gaps in a series of scalloped ridges.
pub(super) fn hills() -> Mesh {
    let mut a = Art::default();
    for (layer, (base, color, lit)) in [
        (24., 0x69a99a, 0x89bd9c),
        (-54., 0x32877b, 0x449980),
        (-119., 0x12595a, 0x217462),
    ]
    .into_iter()
    .enumerate()
    {
        let phase = layer as f32 * 3.2;
        for i in -22..=22 {
            let x = i as f32 * 42.;
            let noise = (i as f32 * 4.67 + layer as f32).sin();
            let y = base + 42. * (x * 0.013 + phase).sin() + 22. * (x * 0.025 + phase).cos();
            let bottom = [-155., -235., -410.][layer];
            a.rect(x - 22., bottom, 44., y - bottom, color);
            a.oval(x, y, 52., 32., color);
            a.oval(x + 7., y + 19. + noise * 7., 25., 16. + noise * 6., lit);
            a.oval(x - 19., y + 17. - noise * 10., 22., 16., lit);
            a.oval(x + 5., y + 4., 32. + 5. * noise, 19., color);
        }
        if layer == 0 {
            for (x, y, s) in [
                (-596., -10., 1.2),
                (-320., -17., 1.25),
                (331., -14., 1.12),
                (518., 10., 1.6),
                (691., -18., 0.82),
            ] {
                for step in 0..6 {
                    let w = (53. - step as f32 * 7.) * s;
                    a.rect(x - w, y + step as f32 * 10. * s, 2. * w, 11. * s, 0x50867f);
                }
                a.rect(x - 12. * s, y + 60. * s, 24. * s, 22. * s, 0x50867f);
                a.rect(x - 15. * s, y + 80. * s, 30. * s, 4. * s, 0x50867f);
                a.rect(x - 6. * s, y + 84. * s, 12. * s, 12. * s, 0x50867f);
            }
        }
    }
    a.mesh()
}

pub(super) fn temple() -> Mesh {
    let mut a = Art::default();
    // A foreshortened flank, alternating cornices and a flight of projecting steps.
    for i in 0..6 {
        let y = i as f32 * 32.;
        let r = 134. - i as f32 * 14.;
        let d = 62. - i as f32 * 6.;
        a.poly(
            &[
                (r - 8., y + 27.),
                (r + d - 6., y + 41.),
                (r + d - 19., y + 26.),
                (r - 19., y + 22.),
            ],
            0x7b5c3f,
        );
        a.poly(
            &[
                (r, y),
                (r + d, y + 14.),
                (r + d - 11., y + 43.),
                (r - 8., y + 30.),
            ],
            0x887659,
        );
        a.poly(
            &[(-r, y), (r, y), (r - 8., y + 32.), (-r + 8., y + 32.)],
            0xd6b580,
        );
        a.rect(-r + 5., y + 20., 2. * r - 10., 6., 0x916d4b);
        a.rect(-r, y + 26., 2. * r, 6., 0xf9da94);
        a.poly(
            &[
                (r, y + 26.),
                (r + d - 3., y + 39.),
                (r + d - 3., y + 45.),
                (r, y + 32.),
            ],
            0xb09769,
        );
        for s in [-1., 1.] {
            let x = (r - 25.) * s;
            a.rect(x - 8., y + 3., 16., 16., 0x70543e);
            a.rect(x - 6., y + 5., 12., 12., 0xe3b76a);
            a.poly(
                &[
                    (x - 5., y + 11.),
                    (x, y + 16.),
                    (x + 5., y + 11.),
                    (x, y + 6.),
                ],
                0x19b49a,
            );
        }
    }
    for i in 0..32 {
        let y = i as f32 * 6.;
        let r = 43. - 0.14 * y;
        a.rect(-r, y, r * 2., 6., 0x836247);
        a.rect(-r, y + 2.7, r * 2., 3.3, 0xf2cf91);
    }
    for s in [-1., 1.] {
        let x = 42. * s;
        let top = 16. * s;
        a.poly(
            &[
                (x, 0.),
                (x + s * 15., 0.),
                (top + s * 8., 192.),
                (top, 192.),
            ],
            0xf3d996,
        );
        a.poly(
            &[(x, 0.), (x + s * 5., 0.), (top + s * 3., 192.), (top, 192.)],
            0x987346,
        );
    }
    // Corbelled entrance, roof comb and a stepped jade frieze.
    a.poly(
        &[(45., 192.), (71., 206.), (71., 247.), (45., 238.)],
        0x97734c,
    );
    a.rect(-44., 192., 89., 46., 0xeacf92);
    a.rect(-16., 192., 32., 37., 0x493732);
    a.rect(-11., 192., 22., 33., 0x201f27);
    for x in [-36., 21.] {
        a.rect(x, 196., 15., 32., 0x99603d);
        for i in 0..3 {
            a.rect(x + 2., 199. + i as f32 * 10., 11., 6., 0x14ae95);
        }
    }
    a.rect(-52., 232., 106., 6., 0x855640);
    a.rect(-57., 238., 116., 8., 0xf8d695);
    a.rect(-36., 246., 72., 9., 0xb58242);
    a.rect(-27., 255., 54., 9., 0xfbe19d);
    a.rect(-16., 264., 32., 8., 0xc49053);
    a.oval(0., 257., 15., 15., 0xfcd55c);
    a.oval(0., 257., 10., 10., 0x00c9a5);
    a.poly(&[(-6., 257.), (0., 264.), (6., 257.), (0., 250.)], 0xffe987);
    for x in [-49., 49.] {
        a.rect(x - 5., 191., 10., 16., 0x533a34);
        a.poly(
            &[
                (x - 5., 205.),
                (x + 5., 205.),
                (x + 12., 215.),
                (x - 12., 215.),
            ],
            0xb3703a,
        );
        a.rect(x - 12., 213., 24., 3., 0xf0b84b);
    }
    for (x, y) in [
        (-84., 94.),
        (-68., 157.),
        (90., 123.),
        (117., 61.),
        (64., 191.),
    ] {
        for i in 0..3 {
            let p = vec2(x + i as f32 * 7., y);
            let q = p + vec2(-3., -28. - i as f32 * 6.);
            a.arc(p, p + vec2(8., -24.), q, (5., 0.8), 0x317344);
            a.oval(p.x, p.y, 10., 3., 0x70a13f);
            a.oval(q.x + 3., q.y + 11., 5., 3., 0x5c972e);
        }
    }
    a.mesh()
}

/// Waterfall cliffs, broken arch, carved stela and a crouching spotted stone cat.
pub(super) fn ruins() -> Mesh {
    let mut a = Art::default();
    a.rect(-179., 0., 433., 74., 0x24444b);
    for (x, h, r) in [
        (-136., 104., 50.),
        (-80., 129., 44.),
        (0., 136., 57.),
        (62., 170., 36.),
        (121., 148., 45.),
        (176., 121., 40.),
        (232., 99., 37.),
    ] {
        a.poly(
            &[
                (x - r - 9., 0.),
                (x + r, 0.),
                (x + r * 0.9, h - 18.),
                (x + r * 0.45, h + 8.),
                (x - r * 0.78, h),
                (x - r, h - 24.),
            ],
            0x44605b,
        );
        a.poly(
            &[
                (x + 4., h),
                (x + r * 0.45, h + 8.),
                (x + r * 0.9, h - 18.),
                (x + r, 0.),
                (x + 12., 0.),
            ],
            0x253f47,
        );
        a.oval(x, h, r * 0.94, 10., 0x427e39);
        a.oval(x - 4., h + 6., r * 0.66, 7., 0x8fb740);
        a.arc(
            vec2(x - r * 0.6, h),
            vec2(x - r * 0.94, h - 26.),
            vec2(x - r * 0.73, h - 46.),
            (6., 0.2),
            0x649839,
        );
    }
    for (x, h) in [(-80., 53.), (53., 68.)] {
        a.rect(x - 19., 3., 39., h + 2., 0x596053);
        a.rect(x - 26., 3., 52., 14., 0x737961);
        a.rect(x - 22., h - 6., 45., 7., 0xbca573);
        for i in 0..4 {
            a.rect(x - 16., h + i as f32 * 24., 33., 23., 0x9f9367);
            a.rect(x + 7., h + i as f32 * 24., 10., 23., 0x6c7053);
        }
        a.rect(x - 22., h + 95., 45., 8., 0xdac28e);
    }
    a.poly(
        &[
            (-94., 156.),
            (-47., 156.),
            (-18., 193.),
            (-26., 206.),
            (-72., 194.),
        ],
        0xb9b17d,
    );
    a.poly(
        &[
            (70., 168.),
            (30., 168.),
            (12., 189.),
            (22., 203.),
            (62., 195.),
        ],
        0x9d9267,
    );
    a.arc(
        vec2(82., 214.),
        vec2(31., 180.),
        vec2(56., 125.),
        (16., 2.),
        0x473a29,
    );
    a.arc(
        vec2(73., 200.),
        vec2(67., 162.),
        vec2(20., 157.),
        (10., 1.),
        0x674831,
    );
    // Fractured arch blocks with vines rooting into the stone joints.
    a.poly(
        &[(-94., 156.), (-72., 194.), (-26., 206.), (-57., 184.)],
        0xdcca97,
    );
    a.poly(
        &[(-47., 156.), (-18., 193.), (-26., 206.), (-58., 167.)],
        0x847755,
    );
    for (x, y) in [(-68., 165.), (-54., 174.), (-42., 185.)] {
        a.poly(
            &[(x - 6., y), (x, y + 6.), (x + 5., y), (x, y - 5.)],
            0x436b54,
        );
        a.oval(x, y, 2.7, 2.7, 0x75dfa4);
    }
    for (x, y) in [(-97., 159.), (-71., 198.), (-36., 204.), (93., 140.)] {
        a.oval(x, y, 17., 5., 0x557e38);
        a.arc(
            vec2(x, y),
            vec2(x - 29., y - 19.),
            vec2(x - 16., y - 58.),
            (5., 1.),
            0x315737,
        );
        for j in 0..4 {
            a.oval(
                x - 15. + (j as f32 * 3.).cos() * 6.,
                y - 10. - j as f32 * 10.,
                7.,
                3.,
                0x6ea336,
            );
        }
    }
    a.rect(94., 5., 44., 125., 0x9d926b);
    a.rect(99., 10., 32., 114., 0x454c3f);
    for i in 0..4 {
        let y = 18. + i as f32 * 26.;
        a.rect(102., y, 25., 22., 0xc2ad75);
        a.rect(106., y + 4., 16., 14., 0x736040);
        a.rect(112., y + 9., 10., 4., 0x31c49e);
    }
    // Jaguar guardian sits above the lip, facing the inner pool.
    a.rect(24., 169., 79., 8., 0xe6ce8d);
    a.oval(70., 189., 30., 17., 0xb8a571);
    a.oval(86., 187., 18., 13., 0x807453);
    a.oval(49., 181., 20., 5., 0xedce91);
    a.oval(77., 181., 14., 5., 0xd7ba7a);
    for x in [36., 56.] {
        a.oval(x, 209., 6., 7., 0x5f5744);
    }
    a.oval(46., 199., 19., 16., 0xd1b474);
    for x in [37., 54.] {
        a.oval(x, 202., 5., 4., 0x345046);
        a.oval(x, 202., 3., 2., 0x11dbc2);
    }
    a.oval(45., 192., 13., 7., 0xf1da9d);
    a.poly(&[(39., 197.), (51., 197.), (45., 191.)], 0x403731);
    for (x, y) in [
        (74., 199.),
        (84., 196.),
        (68., 191.),
        (93., 189.),
        (46., 209.),
    ] {
        a.oval(x, y, 3., 3., 0x6d583d);
    }
    a.mesh()
}

/// The left and right banks track the camera crop separately. Local +x points
/// along world +x, and s is the sign of the bank's world x coordinate.
pub(super) fn ceiba(s: f32) -> Mesh {
    let mut a = Art::default();
    let base = vec2(s * 157., -276.);
    let fork = vec2(s * 136., 146.);
    a.arc(base, vec2(s * 99., -102.), fork, (141., 82.), 0x422d32);
    a.arc(base, vec2(s * 104., -102.), fork, (89., 63.), 0x784534);
    a.arc(base, vec2(s * 68., -72.), fork, (21., 4.), 0xad693c);
    for i in 0..7 {
        let x = i as f32 * 18.;
        a.arc(
            vec2((90. + x) * s, -280.),
            vec2((36. + x) * s, -51.),
            vec2((104. + x * 0.58) * s, 153.),
            (9., 2.),
            0x52332c,
        );
    }
    for (x, y) in [(-25., -297.), (66., -325.), (265., -280.), (380., -249.)] {
        a.arc(
            vec2(s * 133., -94.),
            vec2(s * 120., -267.),
            vec2(s * x, y),
            (89., 4.),
            0x4c332d,
        );
        a.arc(
            vec2(s * 106., -106.),
            vec2(s * 104., -245.),
            vec2(s * x, y + 2.),
            (13., 1.),
            0x97704a,
        );
    }
    for (x, y) in [(-84., 148.), (22., 363.), (236., 380.), (376., 221.)] {
        let start = fork - vec2(0., 69.);
        let c = vec2(128. * s, 216.);
        let end = vec2(s * x, y);
        a.arc(start, c, end, (84., 8.), 0x533228);
        a.arc(start, c + vec2(0., 18.), end, (44., 4.), 0x7f4e32);
        a.arc(start, c + vec2(0., 22.), end, (13., 2.), 0x929744);
    }
    // Small twigs, knot and folding bark hide the joins at the fork.
    for j in 0..3 {
        let p = vec2((118. + j as f32 * 16.) * s, 93.);
        a.arc(
            p + vec2(s * 8., 38.),
            p,
            p + vec2(-s * 3., -67.),
            (14., 1.),
            0x69402a,
        );
    }
    let twig = vec2(-81. * s, 149.);
    for sign in [-1., 1.] {
        a.arc(
            twig,
            twig + vec2(-12. * s, 0.),
            twig + vec2(-20. * s, sign * 14.),
            (5., 0.2),
            0x513424,
        );
        a.arc(
            twig + vec2(-9. * s, sign * 4.),
            twig + vec2(-24. * s, sign * 17.),
            twig + vec2(-42. * s, sign * 10.),
            (13., 0.1),
            0x488f38,
        );
    }
    a.oval(124. * s, 40., 15., 23., 0x492e29);
    a.oval(124. * s, 40., 10., 17., 0x321f26);
    for i in 0..13 {
        let t = i as f32;
        let x = s * (t * 45. - 160.);
        let y = 401. - (t * 18.).min(139.) + (1.7 * t).sin() * 35.;
        a.oval(x, y, 91., 74., 0x15453a);
        a.oval(x - s * 29., y - 23., 57., 35., 0x196340);
        a.oval(x - s * 26., y - 36., 29., 18., 0x378446);
    }
    // Palm fronds arch outward from the two high forks.
    for (x, y) in [(143., 214.), (336., 80.)] {
        for i in 0..9 {
            let angle = i as f32 * 0.42 - 0.19;
            let start = vec2(x * s, y);
            let dir = Vec2::from_angle(angle);
            let bend = start + dir * 87. + vec2(0., 55.);
            let end = start + dir * 142. - vec2(0., 48.);
            a.arc(
                start,
                bend,
                end,
                (28., 2.),
                if i % 2 == 0 { 0x1a6541 } else { 0x459d43 },
            );
            for j in 1..=6 {
                let t = j as f32 / 7.;
                let p = start.lerp(bend, t).lerp(bend.lerp(end, t), t);
                a.poly(
                    &[
                        (p.x - 9., p.y),
                        (p.x + 10., p.y + 3.),
                        (p.x + dir.x * 23., p.y - 39. + t * 24.),
                    ],
                    0x277340,
                );
            }
        }
    }
    for i in 0..4 {
        let x = s * (195. + i as f32 * 60.);
        a.arc(
            vec2(x, 232.),
            vec2(x - 46., 64.),
            vec2(x + 10., -168.),
            (23., 34.),
            0x11393a,
        );
        a.oval(x, -128., 61., 83., 0x165444);
        a.oval(x + 34., -185., 92., 69., 0x207444);
    }
    a.mesh()
}

pub(super) fn vine(s: f32) -> Mesh {
    let mut a = Art::default();
    for (x, len) in [(0., 218.), (-58., 150.), (74., 285.)] {
        let start = vec2(x * s, 0.);
        let control = start + vec2(44. * s, -len * 0.66);
        let end = start + vec2(-17. * s, -len);
        a.arc(start, control, end, (6., 2.), 0x195639);
        for i in 2..=7 {
            let t = i as f32 / 8.;
            let p = start.lerp(control, t).lerp(control.lerp(end, t), t);
            let dir = if i % 2 == 0 { 1. } else { -1. };
            a.arc(
                p,
                p + vec2(dir * 24., 1.),
                p + vec2(dir * 29., -25.),
                (13., 0.),
                if dir > 0. { 0x56a93b } else { 0x218043 },
            );
        }
    }
    a.mesh()
}

pub(super) fn grove(s: f32) -> Mesh {
    let mut a = Art::default();
    for i in 0..12 {
        let t = i as f32;
        let base = vec2(s * (t * 48. - 116.), (t * 1.3).sin() * 12.);
        let dir = vec2(-s * (40. + t * 2.), -80. + (t * 1.7).sin() * 46.);
        a.leaf(
            base,
            dir,
            20. + 6. * (t * 0.9).sin(),
            12.,
            i % 3 == 0,
            if i % 2 == 0 { 0x0e6848 } else { 0x368938 },
        );
        a.leaf(base, vec2(s * 39., -81.), 16., -8., false, 0x155635);
    }
    a.mesh()
}

pub(super) fn leaves(s: f32) -> Mesh {
    let mut a = Art::default();
    for j in 0..4 {
        let p = vec2(s * (j as f32 * 156. - 122.), -16.);
        for i in 0..7 {
            let angle = 0.23 + i as f32 * 0.45;
            let length = 88. + 30. * (i as f32 * 1.61 + j as f32).sin();
            let d = Vec2::from_angle(angle) * length;
            let color = [0x19795b, 0x51ad37, 0x167347, 0x095637][(i + j) % 4];
            a.leaf(p, d, 19. + i as f32, 12., (i + j) % 3 == 1, color);
        }
        // Fern frond with paired frondlets.
        let d = vec2(-s * 69., 113.);
        for i in 1..10 {
            let t = i as f32 * 0.1;
            let q = p + d * t;
            for k in [-1., 1.] {
                a.leaf(
                    q,
                    vec2(k * 39. * (1. - 0.67 * t), 13.),
                    4.4,
                    k * 3.,
                    false,
                    0x81bd38,
                );
            }
        }
        a.leaf(p, d, 2., 0., false, 0xb4d744);
    }
    a.mesh()
}

pub(super) fn bank(s: f32) -> Mesh {
    let mut a = Art::default();
    a.oval(123. * s, -339., 398., 60., 0x0c3534);
    a.oval(283. * s, -278., 192., 111., 0x123e3a);
    if s < 0. {
        a.oval(-23., -284., 268., 56., 0x275a38);
        a.oval(-33., -260., 221., 17., 0x528c37);
        a.oval(20., -251., 141., 6., 0x374f36);
        for i in 0..6 {
            let y = -253. - i as f32 * 6.;
            let x = -25. + i as f32 * 5.;
            a.oval(x, y - 1., 17. + i as f32, 3., 0x524936);
            a.oval(x, y + 1., 17. + i as f32, 3., 0xaa985f);
        }
        for i in 0..25 {
            let x = i as f32 * 17. - 214.;
            if x.abs() < 45. {
                continue;
            }
            let y = -257. - (x * 0.22).sin() * 7.;
            a.oval(x, y, 19., 10., 0x296634);
            a.oval(x - 4., y + 5., 13., 6., 0x599c39);
            a.oval(x + 4., y + 2., 7., 3., 0x89b336);
        }
    }
    for i in 0..16 {
        let x = (i as f32 * 39. - 141.) * s;
        let y = -315. + (i as f32 * 1.79).sin() * 9.;
        a.oval(x, y, 26., 16., 0x234142);
        a.oval(x - 4., y + 8., 21., 8., 0x3d784c);
    }
    if s > 0. {
        for (x, y) in [(-145., -278.), (-226., -313.), (-53., -298.), (58., -272.)] {
            a.oval(x, y - 3., 30., 6., 0x105953);
            a.oval(x, y, 29., 6., 0x77b845);
            for j in -2_i32..=2 {
                let tip = vec2(x + j as f32 * 7., y + 18. - j.abs() as f32 * 4.);
                a.arc(
                    vec2(x, y),
                    vec2(tip.x, y + 1.),
                    tip,
                    (9., 0.1),
                    if j % 2 == 0 { 0xff99ac } else { 0xffdfdf },
                );
            }
            a.oval(x, y + 3., 5., 3., 0xffca36);
        }
    }
    a.mesh()
}

pub(super) fn flowers(s: f32) -> Mesh {
    let mut a = Art::default();
    for x in [-106., 43., 178., 285.] {
        let p = vec2(s * x, 0.);
        let h = 68. + 27. * (x * 0.19 + s * 0.8).cos();
        a.arc(
            p,
            p + vec2(12., h * 0.7),
            p + vec2(0., h),
            (4., 2.),
            0x7aac35,
        );
        for j in 0..5 {
            let k = if j % 2 == 0 { 1. } else { -1. };
            let q = p + vec2(4., h - 40. + j as f32 * 9.);
            a.arc(
                q,
                q + vec2(k * 15., -3.),
                q + vec2(20. * k, 17.),
                (12., 1.),
                if j % 2 == 0 { 0xfc4823 } else { 0xff9122 },
            );
            a.oval(q.x + 19. * k, q.y + 16., 2.5, 3., 0xffdf55);
        }
        // Five orchid petals and a speckled throat.
        let q = p + vec2(40., 29.);
        for i in 0..5 {
            let tip = q + Vec2::from_angle(i as f32 * 1.2566 + 0.3) * 10.;
            a.oval(
                tip.x,
                tip.y,
                8.,
                8.,
                if i % 2 == 0 { 0xff7eb2 } else { 0xe4438c },
            );
        }
        a.oval(q.x, q.y, 7., 5., 0xffebb2);
        a.oval(q.x, q.y, 3., 3., 0xffac25);
    }
    a.mesh()
}
