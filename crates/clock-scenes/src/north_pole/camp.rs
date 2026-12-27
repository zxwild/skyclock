use super::*;
use std::f32::consts::FRAC_PI_2;

// A latitude ring projects to an ellipse. Mortar narrows towards the outer edges.
fn dome(a: &mut Art, center: Vec2, r: Vec2, rows: i32) {
    let point = |h: f32, angle: f32| {
        let radius = (1. - h * h).max(0.).sqrt();
        center + r * vec2(radius * angle.sin(), h - 0.09 * angle.cos() * radius)
    };
    for row in 0..rows {
        let lo = row as f32 / rows as f32;
        let hi = (row + 1) as f32 / rows as f32;
        let count = ((1. - lo * lo).sqrt() * 11.).ceil() as i32;
        let step = std::f32::consts::PI / count as f32;
        let offset = (row % 2) as f32 * 0.5;
        for j in 0..=count {
            let start = -FRAC_PI_2 + (j as f32 - offset) * step;
            let end = start + step;
            let f = |v: f32| (start + step * v).clamp(-FRAC_PI_2, FRAC_PI_2);
            if start >= FRAC_PI_2 {
                break;
            }
            let light = 0.6 * lo - 0.33 * start.sin() + hash(row * 34 + j) * 0.15;
            let (high, low) = if light > 0.57 {
                (0xfffffb, 0xd9edf7)
            } else if light > 0.32 {
                (0xeafaff, 0xbdd9ec)
            } else if light > 0.07 {
                (0xcbe3f3, 0x90b3d1)
            } else {
                (0x8ab2d3, 0x628ba9)
            };
            a.ribbon(
                (0..=3).map(|i| {
                    let theta = f(i as f32 / 3.);
                    (point(hi, theta), point(lo, theta))
                }),
                0xa4c7df,
                0x537d9e,
            );
            a.ribbon(
                (0..=3).map(|i| {
                    let theta = f(0.024 + i as f32 * 0.32);
                    (point(hi, theta), point(lo + 0.01, theta))
                }),
                high,
                low,
            );
            let x = point(hi, f(0.));
            let y = point(hi, end.min(FRAC_PI_2));
            a.arc(
                x,
                point(hi, f(0.5)) - Vec2::Y * 0.6,
                y,
                (0.85, 0.32),
                0xffffff,
            );
        }
    }
}

pub(super) fn shelter() -> Mesh {
    let mut a = Art::default();
    a.disc(vec2(1., -6.), vec2(139., 19.), 0x2b597f, 0.82, 0.);
    dome(&mut a, vec2(-6., 2.), vec2(93., 80.), 8);
    // A wind-loaded crown and the bank of snow against the foot.
    a.arc(
        vec2(-72., 58.),
        vec2(-23., 103.),
        vec2(48., 68.),
        (0.3, 5.),
        0xf4fcff,
    );
    a.arc(
        vec2(-115., -4.),
        vec2(-64., 18.),
        vec2(37., -7.),
        (5., 0.4),
        0xe1f3fc,
    );
    a.disc(vec2(-64., -6.), vec2(54., 10.), 0xebf7fd, 1., 0.);
    a.band(
        [vec2(20., 31.), vec2(72., 31.)],
        [vec2(15., -4.), vec2(69., -10.)],
        0xc6deef,
        0x6495b6,
    );
    for i in 0..4 {
        let p = vec2(8. + i as f32 * 13., -7.);
        a.arc(
            p,
            p + vec2(-2., 32.),
            p + vec2(17., 38.),
            (1., 0.56),
            0x6285a0,
        );
    }
    dome(&mut a, vec2(67., -5.), vec2(36., 37.), 4);
    for (x, rx, ry, c) in [
        (67., 25., 29., 0xe5f6ff),
        (68., 23., 27., 0x557790),
        (69., 19., 24., 0x273c51),
        (72., 14., 19., 0x142238),
    ] {
        a.ribbon(
            (0..=28).map(|j| {
                let t = (j as f32 / 28. - 0.5) * std::f32::consts::PI;
                let p = vec2(x + rx * t.sin(), -9. + ry * t.cos());
                (p, vec2(p.x, -10.))
            }),
            c,
            c,
        );
    }
    a.arc(
        vec2(20., -13.),
        vec2(32., -4.),
        vec2(54., -10.),
        (1., 3.),
        0xdef1f9,
    );
    a.arc(
        vec2(85., -11.),
        vec2(98., -5.),
        vec2(119., -10.),
        (4., 0.5),
        0xc1d9e9,
    );
    // Weathered marker with guy lines, a steel collar and a signal pennant.
    line(&mut a, vec2(-119., -1.), vec2(-113., 119.), 4., 0x633629);
    for i in 0..6 {
        let p = vec2(-119., 0.) + vec2(1., 20.) * i as f32;
        line(&mut a, p, p + vec2(0.55, 11.), 4.3, 0xd45135);
        line(&mut a, p - Vec2::X, p + vec2(-0.55, 10.), 1.2, 0xff9771);
        line(&mut a, p + vec2(0.55, 11.), p + vec2(1., 20.), 4., 0xeee6cc);
    }
    a.oval(-113., 120., 2.7, 2.3, 0x313f51);
    for x in [-155., -97.] {
        line(&mut a, vec2(x, -2.), vec2(-115., 77.), 0.9, 0x3c5466);
        a.oval(x, -2., 7., 1.6, 0x8db0ca);
    }
    a.mesh()
}

pub(super) fn flag() -> Mesh {
    let mut a = Art::default();
    for (l, r, u, v, c, b) in [
        (1., 12., 0., 1.4, 0xeb4b29, 0xba221b),
        (12., 19., 1.4, -1., 0xfa6237, 0xbe251b),
        (19., 40., -1., -2., 0xe24c24, 0x9a1113),
    ] {
        a.band(
            [vec2(l, u), vec2(r, v)],
            [vec2(l, u - 15. + l * 0.25), vec2(r, v - 15. + r * 0.25)],
            c,
            b,
        );
    }
    a.mesh()
}

pub(super) fn glow() -> Mesh {
    let mut a = Art::default();
    a.disc(vec2(68., 1.), vec2(59., 46.), 0xff972e, 0.44, 0.);
    a.disc(vec2(87., -13.), vec2(67., 9.), 0xffa13e, 0.76, 0.);
    a.disc(vec2(71., -5.), vec2(14., 16.), 0xffac42, 1., 0.4);
    a.disc(vec2(73., -7.), vec2(9., 11.), 0xfff6b9, 1., 0.);
    a.mesh()
}

pub(super) fn sled() -> Mesh {
    let mut a = Art::default();
    a.disc(Vec2::ZERO, vec2(71., 8.), 0x375879, 0.69, 0.);
    for y in [6., 0.] {
        line(&mut a, vec2(-49., y), vec2(38., y), 3., 0x633324);
        a.arc(
            vec2(38., y),
            vec2(58., y),
            vec2(57., y + 16.),
            (3., 1.7),
            0x804121,
        );
        for i in 0..5 {
            let x = i as f32 * 18. - 36.;
            line(&mut a, vec2(x, y), vec2(x + 3., y + 10.), 3., 0xb98550);
        }
        line(
            &mut a,
            vec2(-44., y + 10.),
            vec2(47., y + 10.),
            3.,
            0x5e392b,
        );
    }
    for (x, c) in [(-40., 0x8c4f2f), (-17., 0xaf722e), (8., 0x3a616e)] {
        band(&mut a, x, 12., 21., 13., 0xd6b58a, c);
        for dx in [4., 17.] {
            a.rect(x + dx, 12., 2., 13., 0x303a42);
        }
        a.arc(
            vec2(x, 25.),
            vec2(x + 12., 28.),
            vec2(x + 21., 25.),
            (2., 1.),
            0xf5ffff,
        );
    }
    line(&mut a, vec2(-41., 10.), vec2(-52., 42.), 3., 0x70412b);
    a.arc(
        vec2(-72., -2.),
        vec2(-46., 6.),
        vec2(-10., -1.),
        (0.5, 5.),
        0xe8f4fc,
    );
    a.mesh()
}
