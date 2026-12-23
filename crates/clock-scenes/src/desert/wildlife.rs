use crate::art::Art;
use bevy::prelude::*;

pub(super) fn falcon() -> Mesh {
    let mut a = Art::default();
    for d in [-1., 1.] {
        a.arc(
            vec2(0., -1.),
            vec2(9. * d, 6.),
            vec2(21. * d, 3.),
            (3.2, 0.4),
            0x352d2b,
        );
        a.poly(&[(d * 2., 0.), (0., -4.), (d * 3., -5.)], 0x352d2b);
    }
    a.oval(0., 0., 1.6, 3.4, 0x3b2b24);
    a.mesh()
}

// A small string of pack camels crossing the shelf below the pyramids.
pub(super) fn caravan() -> Mesh {
    let mut a = Art::default();
    let shade = 0x37241f;
    let hide = 0x583427;
    let mut last = None;
    for (x, y, s, step) in [
        (-100., 0., 0.83, 0.93),
        (-49., 5., 1.06, -0.92),
        (13., 13., 0.94, 0.34),
        (70., 15., 1.03, -0.55),
    ] {
        let p = |u, v| vec2(x, y) + s * vec2(u, v);
        if let Some(start) = last {
            a.arc(start, p(-25., 15.), p(-6., 24.), (0.78, 0.78), shade);
        }
        a.disc(p(11., -1.), s * vec2(35., 3.), 0x402120, 0.66, 0.);
        for (hip, stride, coat) in [
            (-9., -1., shade),
            (8., 1., shade),
            (-7., 1., hide),
            (10., -1., hide),
        ] {
            let dx = stride * step;
            let foot = hip + 8. * dx;
            let knee = hip + 3. * dx + if hip < 0. { -2.5 } else { 1.3 };
            a.arc(p(hip, 19.), p(hip, 14.), p(knee, 9.), (4.8, 1.5), coat);
            a.arc(p(knee, 10.), p(foot, 3.), p(foot, 0.), (1.6, 1.1), coat);
            a.oval(x + s * (foot + 0.64), y, 1.63 * s, 0.77 * s, shade);
        }
        a.oval(x, y + s * 20., s * 13., s * 6.1, hide);
        a.oval(x - s * 1.8, y + s * 24., s * 7.4, s * 5.8, hide);
        a.arc(p(-10., 22.), p(-15., 21.), p(-15., 11.), (1.7, 0.6), shade);
        a.arc(
            p(9., 19.),
            p(18., 13.),
            p(21., 30. + step * 3.),
            (6.9, 2.9),
            hide,
        );
        let head = p(22., 30. + step * 3.);
        a.oval(head.x, head.y, 3.4 * s, 2.1 * s, hide);
        a.oval(head.x + 3. * s, head.y - s, 2.2 * s, 1.3 * s, shade);
        a.poly(
            &[
                (head - vec2(2., 0.)).into(),
                (head - vec2(3., -4.)).into(),
                head.into(),
            ],
            shade,
        );
        a.arc(head, p(15., 18.), p(6., 26.), (0.82, 0.65), shade);
        let saddle = p(-9., 19.);
        a.rect(saddle.x, saddle.y, 15. * s, 6.5 * s, 0x733429);
        a.rect(saddle.x, saddle.y + 2. * s, 15. * s, 1.1 * s, 0xd0955e);
        a.oval(x - 2. * s, y + 27. * s, 6.2 * s, 3.4 * s, 0x382624);
        last = Some(head);
    }
    // A guide in a loose robe, holding the lead rope.
    let hand = vec2(105., 30.);
    if let Some(start) = last {
        a.arc(start, vec2(101., 24.), hand, (0.74, 0.74), shade);
    }
    a.disc(vec2(119., 15.), vec2(16., 2.), shade, 0.64, 0.);
    a.arc(
        vec2(110., 24.),
        vec2(110., 20.),
        vec2(105., 15.),
        (2., 1.2),
        shade,
    );
    a.arc(
        vec2(111., 24.),
        vec2(111., 20.),
        vec2(114., 15.),
        (2., 1.2),
        shade,
    );
    a.band(
        [vec2(108., 34.), vec2(112., 34.)],
        [vec2(104., 19.), vec2(114., 20.)],
        0x564433,
        0x2f2420,
    );
    a.arc(vec2(110., 33.), vec2(109., 28.), hand, (2., 1.3), shade);
    a.oval(110., 36., 2.2, 2.9, shade);
    a.oval(110., 37.5, 2.7, 1.6, 0xefd3a3);
    a.mesh()
}
