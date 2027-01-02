//! The runway and access roads converge at the same point on the horizon.
use super::{Art, band, launch::lamp, line};
use bevy::prelude::*;

fn skyline(a: &mut Art, lights: &mut Art) {
    band(a, -970., -228., 1940., 15., 0x849351, 0x51603c);
    // Hangars, cylindrical fuel stores and a radar site break up the tree line.
    for (x, w, h) in [
        (-815., 76., 23.),
        (-574., 46., 14.),
        (-346., 58., 25.),
        (-280., 38., 16.),
        (277., 53., 14.),
        (339., 67., 23.),
        (614., 84., 29.),
        (779., 48., 13.),
    ] {
        let y = -218.;
        let side = w * 0.23;
        a.disc(vec2(x + w * 0.45, y), vec2(w, 4.), 0x182831, 0.61, 0.);
        band(a, x, y, w, h, 0xb4c0c2, 0x637181);
        band(a, x, y, side, h, 0x697987, 0x404f5b);
        a.poly(
            &[
                (x, y + h),
                (x + w * 0.54, y + h * 1.25),
                (x + w, y + h),
                (x + side, y + h - 1.),
            ],
            0xcdd3cf,
        );
        a.rect(x + side, y + h - 1., w - side, 1.3, 0x425365);
        for i in 0..3 {
            let u = x + side + 2. + w * 0.24 * i as f32;
            band(a, u, y, w * 0.185, h * 0.65, 0x263947, 0x5a6973);
            a.rect(u, y + h * 0.76, w * 0.185, 1.3, 0x536474);
            lights.rect(u, y + h * 0.76, w * 0.185, 0.9, 0xffd48e);
        }
    }
    for x in [-690., -390., 433., 707.] {
        for i in 0..3 {
            let u = x + 13. * i as f32;
            a.oval(u, -201., 5.7, 3., 0xced7d2);
            a.band(
                [vec2(u - 6., -201.), vec2(u - 6., -218.)],
                [vec2(u, -201.), vec2(u, -218.)],
                0x455160,
                0xdde1de,
            );
            a.band(
                [vec2(u, -201.), vec2(u, -218.)],
                [vec2(u + 6., -201.), vec2(u + 6., -218.)],
                0xdde1de,
                0x8e979d,
            );
            a.rect(u - 6., -207., 12., 1.6, 0xa5654a);
        }
        band(a, x - 15., -220., 48., 4., 0x596a76, 0x303d44);
    }
    for x in [-748., -406., 334., 672.] {
        a.rect(x - 1., -214., 2., 46., 0x4f5b65);
        a.rect(x - 0.5, -177., 1., 21., 0x6b7274);
        for side in [-1., 1.] {
            line(a, vec2(x + side * 4., -217.), vec2(x, -166.), 0.9, 0x576675);
        }
        for dy in [0., 5., 10.] {
            a.rect(x - 3., -185. + dy, 6., 1., 0x505b60);
        }
        lamp(lights, x, -156., 1., 0xff3421);
    }
    for i in -39..=39 {
        let x = 24. * i as f32;
        lamp(lights, x, -222., 0.52, 0xffbf64);
    }
}

// Half-widths and offsets at the near edge, shared by the kerbs and verges.
const RUNWAY: f32 = 212.;
const ACCESS: f32 = 687.;
const LANE: f32 = 80.;

fn project(t: f32, x: f32) -> Vec2 {
    let y = -224. - t * 146.;
    vec2(x * (-174. - y) / 196., y)
}

fn route(a: &mut Art, lights: &mut Art, axis: f32, width: f32) {
    let runway = axis == 0.;
    let p = |t, x| project(t, axis + x * width);
    let start = if runway { 0. } else { 0.22 };
    for side in [-1., 1.] {
        a.band(
            [p(start, side), p(start, side * 1.06)],
            [p(1., side), p(1., side * 1.06)],
            0x958d73,
            0x393e38,
        );
    }
    a.band(
        [p(start, -1.), p(start, 1.)],
        [p(1., -1.), p(1., 1.)],
        0x878b8b,
        0x424853,
    );
    for side in [-1., 1.] {
        for (edge, w, c) in [
            (0.992, 0.008, 0x323435),
            (0.95, 0.018, 0xe5ddc8),
            (0.54, 0.005, 0x4c5359),
        ] {
            let x = side * edge;
            a.band(
                [p(start, x - w), p(start, x + w)],
                [p(1., x - w), p(1., x + w)],
                c,
                c,
            );
        }
    }
    // Equal intervals in the world project to increasingly long slabs.
    let depth = |i: f32| start + (1. - start) * i / (4. - 3. * i);
    for i in 0..14 {
        let t = depth(i as f32 / 14.);
        let k = depth((i as f32 + 0.54) / 14.);
        let w = if runway { 0.015 } else { 0.022 };
        line(a, p(t, -1.), p(t, 1.), 0.36 + t * 0.65, 0x393e45);
        a.band([p(t, -w), p(t, w)], [p(k, -w), p(k, w)], 0xd6d3c7, 0xe9e0cb);
        for side in [-1., 1.] {
            let pos = p(t, 1.025 * side);
            let r = 0.42 + 1.77 * t;
            a.oval(pos.x, pos.y, r * 1.7, r * 0.63, 0x373f42);
            a.oval(pos.x, pos.y + r * 0.29, r, r * 0.56, 0xd4bb80);
            lamp(lights, pos.x, pos.y + r * 0.44, r, 0xffc572);
            lights.disc(pos - Vec2::Y * r, vec2(r * 1.7, r * 5.), 0xed9a44, 0.16, 0.);
        }
    }
    if runway {
        for i in -4_i32..=4 {
            if i == 0 {
                continue;
            }
            let x = i as f32 * 0.2;
            line(a, p(0., x), p(1., x), 0.7, 0x43484f);
            if i.abs() > 1 {
                a.band(
                    [p(0.62, x - 0.024), p(0.62, x + 0.024)],
                    [p(0.78, x - 0.024), p(0.78, x + 0.024)],
                    0xd7d7d0,
                    0xbcc1c2,
                );
            }
        }
    }
}

pub(super) fn ground() -> (Mesh, Mesh) {
    let (mut a, mut lights) = (Art::default(), Art::default());
    skyline(&mut a, &mut lights);
    // Split the verges at the kerbs to avoid shading grass under pavement.
    let shoulder = 48. / 146.;
    for side in [-1., 1.] {
        for (lo, hi) in [(RUNWAY, ACCESS - LANE), (ACCESS + LANE, 1960.)] {
            a.band(
                [project(shoulder, side * lo), project(shoulder, side * hi)],
                [project(1., side * lo), project(1., side * hi)],
                0x85964a,
                0x505f2d,
            );
        }
        a.band(
            [project(0., side * RUNWAY), vec2(side * 967., -224.)],
            [project(shoulder, side * RUNWAY), vec2(side * 967., -272.)],
            0xb6b7ad,
            0x878784,
        );
    }
    for i in -26..=26 {
        let x = i as f32 * 152.;
        line(&mut a, project(0., x), project(0.33, x), 0.78, 0x626668);
    }
    for y in [-227., -232., -241., -254., -271.] {
        a.rect(-967., y, 1934., 0.73, 0x595f64);
        a.rect(-967., y + 0.73, 1934., 0.48, 0xb7b8ae);
    }
    for axis in [-ACCESS, ACCESS] {
        route(&mut a, &mut lights, axis, LANE);
    }
    route(&mut a, &mut lights, 0., RUNWAY);
    a.disc(vec2(0., -302.), vec2(262., 24.), 0x132333, 0.66, 0.);
    (a.mesh(), lights.mesh())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runway_and_roads_converge_without_gaps_at_the_verges() {
        let horizon = vec2(0., -174.);
        for x in [RUNWAY, ACCESS - LANE, ACCESS + LANE] {
            let far = project(0., x) - horizon;
            let near = project(1., x) - horizon;
            assert!(near.x > far.x && far.x > 0.);
            assert!(near.y < far.y && far.y < 0.);
            assert!(far.normalize().abs_diff_eq(near.normalize(), 1e-5));
        }
        // The shoulders cover the widest supported field of view.
        assert!(project(48. / 146., 1960.).x >= super::super::SKY_W * 0.5);
    }
}
