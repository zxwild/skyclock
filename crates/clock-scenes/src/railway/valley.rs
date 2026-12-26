//! Aerial perspective, autumn woods and the fields seen through the arches.
use super::{Art, hash, line};
use bevy::prelude::*;

pub(super) fn hills() -> Mesh {
    let mut a = Art::default();
    // Adjacent silhouettes share their boundary so each forest pixel is shaded once.
    let bands = [
        (72., 0x617a86, 0x8a9888),
        (22., 0x435e55, 0x71826c),
        (-31., 0x445435, 0x727c4b),
        (-88., 0x334926, 0x7e773a),
        (-142., 0x28391d, 0x625c29),
    ];
    let ridge = |i: i32, layer: usize| {
        let x = i as f32 * 3.;
        let Some(&(height, _, _)) = bands.get(layer) else {
            return vec2(x, -208.);
        };
        let t = layer as f32;
        let y = height
            + (x * 0.008 + t * 4.).sin() * (13. + t)
            + (x * 0.018 - t * 1.1).cos() * 6.
            + (x * 0.042 + t * 3.).sin() * 3.
            + (hash(i + layer as i32 * 700) - 0.5) * (5. + t * 1.6);
        vec2(x, y)
    };
    for (layer, (_, top, base)) in bands.iter().copied().enumerate() {
        a.ribbon(
            (-325..=325).map(|i| (ridge(i, layer), ridge(i, layer + 1))),
            top,
            base,
        );
    }
    a.mesh()
}

pub(super) fn fields() -> Mesh {
    let mut a = Art::default();
    let bank = |i: i32, j: i32| {
        let x = 92. * i as f32 + hash(i + 67 * j) * 51.;
        vec2(
            x,
            -172. - j as f32 * 34.
                + 11. * (0.021 * x + j as f32 * 1.73).sin()
                + 8. * hash(23 * i + j),
        )
    };
    for j in 0..7 {
        for i in -11..11 {
            let l = bank(i, j);
            let r = bank(i + 1, j);
            let tint = [0xa39c51, 0xb89b5a, 0x78803f, 0xc6b35d, 0x85914e]
                [(hash(7 * i + j * 183) * 4.99) as usize];
            a.band([l, r], [bank(i, j + 1), bank(i + 1, j + 1)], tint, 0x686f36);
            line(&mut a, l, r, 2., 0x435231);
            for k in 0..2 {
                let p = l.lerp(r, hash(k + 15 * i + 23 * j));
                let h = 1. + hash(k * 3 + i * 43 + j) * 5.;
                a.oval(p.x, p.y + h * 0.5, h * 0.7, h, 0x39492d);
                a.oval(p.x + h * 0.2, p.y + h, h * 0.6, h * 0.5, 0x657335);
            }
        }
    }
    // A small winding stream catches the sky beyond the centre span.
    // Joined banks taper towards the treeline, with no gaps on sharp turns.
    for (width, near, far) in [(11., 0x334630, 0x67794d), (7.6, 0xa3bbbc, 0x7295a0)] {
        let edges = (0..=86).map(|i| {
            let t = i as f32 / 86.;
            let p = vec2(
                16. + 32. * (t * 9.).sin() + 14. * (t * 18.).cos(),
                -168. - t * 196.,
            );
            let normal = vec2(196., 288. * (9. * t).cos() - 252. * (18. * t).sin()).normalize();
            let offset = normal * t * width;
            (p - offset, p + offset)
        });
        a.ribbon(edges, near, far);
    }
    a.mesh()
}

pub(super) fn farm() -> (Mesh, Mesh) {
    let (mut a, mut windows) = (Art::default(), Art::default());
    for (x, y, w) in [
        (-31., 1., 18.),
        (-4., 0., 26.),
        (25., -6., 20.),
        (43., 9., 13.),
    ] {
        a.disc(vec2(x, y), vec2(w * 1.1, 4.), 0x3c3626, 0.85, 0.);
        a.rect(x - w * 0.5, y, w, 11., 0xe9d2a0);
        a.rect(x - w * 0.5, y, 6., 11., 0xb19069);
        a.rect(x + 2., y + 13., 2., 7., 0x7d6653);
        a.poly(
            &[
                (x - w * 0.5 - 2., y + 10.),
                (x - w * 0.5 + 3., y + 17.),
                (x + w * 0.5 - 3., y + 17.),
                (x + w * 0.5 + 2., y + 10.),
            ],
            0x9a4930,
        );
        for dx in [-3., 3.] {
            a.rect(x + dx, y + 4., 2.6, 4., 0x534330);
            windows.rect(x + dx, y + 4., 2.6, 4., 0xffcc67);
            windows.disc(vec2(x + dx + 1., y + 6.), vec2(8., 6.), 0xff983e, 0.5, 0.);
        }
    }
    (a.mesh(), windows.mesh())
}

pub(super) fn verge() -> Mesh {
    let mut a = Art::default();
    a.poly(&[(0., 0.), (198., 0.), (114., 21.), (0., 53.)], 0x383727);
    for i in 0..25 {
        let x = 131. * hash(27 + i);
        let y = 29. - 0.2 * x;
        let s = 8. + 24. * hash(i + 111);
        let top = [
            (x - s, y),
            (x - 0.45 * s, y + 0.63 * s),
            (x + s * 0.6, y + 0.54 * s),
            (x + s, y),
        ];
        a.poly(&top, 0x726652);
        a.poly(
            &[
                (x - s, y),
                (x - 0.45 * s, y + 0.63 * s),
                (x + 0.2 * s, y + 0.21 * s),
                (x + s, y),
                (x + s, 0.),
                (x - s, 0.),
            ],
            0x403c37,
        );
        line(
            &mut a,
            vec2(x - s * 0.45, y + 0.64 * s),
            vec2(x + 0.6 * s, y + 0.55 * s),
            1.7,
            0x9d914e,
        );
    }
    for i in 0..130 {
        let x = hash(i + 51) * 206.;
        let y = (28. - 0.18 * x) * hash(i + 95);
        let start = vec2(x, y);
        let h = hash(i + 132) * 35. + 8.;
        let end = start + vec2(hash(i + 391) * 25. - 8., h);
        let straw = [0xc1933d, 0xe2ba5c, 0x7e7128, 0x574a20][i as usize % 4];
        a.arc(start, start + vec2(0., h * 0.77), end, (1.8, 0.2), straw);
        if i % 4 == 0 {
            a.oval(end.x, end.y, 1.1, 2.6, 0xeec675);
        }
    }
    a.mesh()
}

pub(super) fn branch() -> Mesh {
    let mut a = Art::default();
    for (end, seed) in [
        (vec2(206., -19.), 0),
        (vec2(142., -65.), 157),
        (vec2(81., -109.), 303),
    ] {
        a.arc(vec2(-11., -43.), vec2(66., 6.), end, (11., 0.7), 0x39271c);
        for j in 0..11 {
            let t = j as f32 * 0.082 + 0.15;
            let start = vec2(-11., -43.)
                .lerp(vec2(66., 6.), t)
                .lerp(vec2(66., 6.).lerp(end, t), t);
            let tip = start + vec2(21., if j % 2 == 0 { 29. } else { -26. }) * hash(j + seed + 40);
            line(&mut a, start, tip, 1.8, 0x51371f);
            for i in 0..9 {
                let k = seed + j * 11 + i;
                let p = tip + vec2(hash(k * 3) - 0.5, hash(k + 87) - 0.5) * 22.;
                let b = Vec2::from_angle(hash(k + 622) * 5.) * (6. + hash(k * 7) * 7.);
                let v = b.perp() * 0.31;
                let m = p + b * 0.44;
                let color = [0x8a451e, 0xb95914, 0xe38314, 0xeeb333, 0x84451c][k as usize % 5];
                a.band([p, m + v], [m - v, p + b], color, 0x79451d);
            }
        }
    }
    a.mesh()
}

pub(super) fn smoke() -> Mesh {
    let mut a = Art::default();
    for i in 0..20 {
        let p = vec2(hash(i + 1) - 0.5, hash(i + 44) - 0.5);
        a.disc(
            p * 38.,
            vec2(14., 13.) * (0.6 + hash(i + 7)),
            0xf7ede1,
            0.34,
            0.,
        );
    }
    a.mesh()
}

pub(super) const SUN_RADIUS: f32 = 20.;

pub(super) fn sun() -> Mesh {
    let mut a = Art::default();
    for (r, alpha) in [(96., 0.11), (51., 0.24), (29., 0.5)] {
        a.disc(Vec2::ZERO, Vec2::splat(r), 0xffdc98, alpha, 0.);
    }
    let outline: [(f32, f32); 48] = std::array::from_fn(|i| {
        let p = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 48.) * SUN_RADIUS;
        (p.x, p.y)
    });
    a.poly(&outline, 0xfffee8);
    a.mesh()
}
