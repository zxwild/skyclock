//! Living coastal elements for the Azure Coast world:
//! classic Mediterranean sailboat with waterline foam & night lantern, gliding seagulls,
//! and playful leaping dolphins in open turquoise bay water.
use crate::art::{Art, hash, line};
use bevy::prelude::*;

/// Classic Mediterranean white sailboat (`barque` / sloop) anchored cleanly at its waterline `(0, 0)`.
pub(super) fn sailboat() -> Mesh {
    let mut a = Art::default();

    // Subtle dark hull reflection in the water directly underneath.
    a.disc(vec2(0.0, -4.0), vec2(36.0, 5.5), 0x103c59, 0.35, 0.0);

    // Sleek cream-white hull with curved sheer line & navy-azure waterline stripe.
    a.poly(
        &[
            (-36.0, 8.5),
            (-26.0, -2.5),
            (24.0, -2.5),
            (38.0, 10.5),
            (28.0, 12.0),
            (-30.0, 11.0),
        ],
        0xf6f0e4,
    );
    // Shaded lower hull belly.
    a.band(
        [vec2(-31.0, 4.0), vec2(32.0, 4.5)],
        [vec2(-26.0, -2.5), vec2(24.0, -2.5)],
        0xd9d0be,
        0x20547d,
    );
    // Warm teak gunwale deck trim & low cabin roof.
    a.rect(-14.0, 10.5, 22.0, 6.5, 0xe9dec9);
    a.rect(-15.5, 16.5, 25.0, 2.5, 0x8f623e);
    a.band(
        [vec2(-34.0, 10.5), vec2(36.0, 11.8)],
        [vec2(-33.0, 8.5), vec2(35.0, 9.8)],
        0x9c6e46,
        0x785032,
    );

    // Slender spruce mast & horizontal boom.
    a.rect(-1.4, 14.0, 2.8, 78.0, 0x735238);
    a.rect(0.0, 24.0, 32.0, 2.4, 0x7c593d);

    for x in [-7.5, 0.5] {
        a.oval(x, 13.5, 2.4, 2., 0x163c53);
    }
    // The stays run to the stem and stern. Each sail bows between its hems.
    for side in [-1., 1.] {
        line(&mut a, vec2(side * 36., 10.), vec2(0., 90.), 0.9, 0x574a37);
        let edge = |t: f32| {
            vec2(
                side * (2. + 28. * t + 4. * t * (1. - t)),
                86. - t * if side > 0. { 59. } else { 70. },
            )
        };
        let mast = |t: f32| {
            vec2(
                side * (2. + if side < 0. { 6. * t * t } else { 0. }),
                86. - t * if side > 0. { 60. } else { 65. },
            )
        };
        a.ribbon(
            (0..=16).map(|j| {
                let t = j as f32 / 16.;
                (edge(t), mast(t))
            }),
            0xfefcea,
            if side > 0. { 0xcabda8 } else { 0xe7ebec },
        );
        for j in 1..6 {
            let t = j as f32 / 6.;
            let l = mast(t);
            let r = edge(t);
            a.arc(l, l.lerp(r, 0.58) - Vec2::Y * 1.9, r, (0.7, 0.5), 0xb5afb0);
        }
    }

    // Tiny coastal coral pennant fluttering at the masthead.
    a.poly(&[(0.0, 92.0), (-11.0, 89.5), (0.0, 86.5)], 0xd9563c);

    a.mesh()
}

/// Crisp white waterline foam collar hugging the sailboat hull in open water.
pub(super) fn sailboat_foam() -> Mesh {
    let mut a = Art::default();
    a.disc(vec2(0.0, -2.5), vec2(44.0, 4.2), 0xffffff, 0.55, 0.0);
    a.disc(vec2(-8.0, -2.2), vec2(26.0, 2.8), 0xf0fbff, 0.72, 0.0);
    a.mesh()
}

/// Warm amber cabin portholes & masthead anchor lantern glowing at dusk and night.
pub(super) fn sailboat_lantern() -> Mesh {
    let mut a = Art::default();
    // Cabin portholes.
    for x in [-7.5, 0.5] {
        a.disc(vec2(x, 13.5), vec2(6.5, 5.5), 0xffb84d, 0.28, 0.0);
        a.oval(x, 13.5, 2.2, 2.0, 0xffe8a6);
    }
    // Masthead lantern.
    a.disc(vec2(0.0, 93.0), vec2(11.0, 11.0), 0xffd170, 0.36, 0.0);
    a.oval(0.0, 93.0, 2.4, 2.4, 0xfff5c8);
    a.mesh()
}

/// Graceful Mediterranean seagull silhouette (left + right wing meshes for articulated flapping).
pub(super) fn seagull_body() -> Mesh {
    let mut a = Art::default();
    a.oval(0.0, 0.0, 7.5, 2.6, 0xf7f6f2);
    a.poly(&[(6.0, 0.6), (11.0, -0.4), (6.2, -1.2)], 0xe39e38);
    a.poly(&[(-6.0, 0.8), (-11.5, 2.2), (-10.0, -1.0)], 0xe4e6ea);
    a.mesh()
}

/// Single articulated seagull wing (`side = -1.0` left, `+1.0` right), pivoted at `(0, 0)`.
pub(super) fn seagull_wing(side: f32) -> Mesh {
    let mut a = Art::default();
    let mid = vec2(side * 10.5, 5.2);
    let tip = vec2(side * 22.0, 1.5);
    a.arc(Vec2::ZERO, mid, tip, (4.2, 1.0), 0xf6f6f2);
    // Dark slate primary wingtip feathers for authentic Mediterranean gull realism.
    a.arc(
        mid.lerp(tip, 0.45),
        mid.lerp(tip, 0.78),
        tip,
        (2.4, 0.8),
        0x3b4858,
    );
    a.mesh()
}

/// Sleek arcing Mediterranean dolphin silhouette (faces `+X`, pivoted near body center).
pub(super) fn dolphin() -> Mesh {
    let mut a = Art::default();
    let contour = |t: f32| {
        let axis = vec2(-29. + 53. * t, -8. + 9. * (2.78 * t).sin());
        let thickness = 1.1 + 7.8 * t * (1. - t * t).sqrt() * (0.8 + t);
        (axis + Vec2::Y * thickness, axis - Vec2::Y * thickness)
    };
    a.arc(
        vec2(-2., 4.),
        vec2(-3., 12.),
        vec2(-9., 15.),
        (10., 0.5),
        0x23475e,
    );
    for y in [-1., 1.] {
        a.arc(
            vec2(-28., -8.),
            vec2(-34., -7.),
            vec2(-38., -7. + 7. * y),
            (5., 0.4),
            0x315874,
        );
    }
    a.ribbon(
        (0..=32).map(|i| contour(i as f32 / 32.)),
        0x1d435e,
        0x85abbf,
    );
    a.ribbon(
        (0..=32).map(|i| {
            let (u, l) = contour(i as f32 / 32.);
            (l.lerp(u, 0.39), l)
        }),
        0x7fabbc,
        0xf4efe0,
    );
    a.arc(
        vec2(-21., -0.6),
        vec2(0., 11.5),
        vec2(18., 6.),
        (0.2, 1.6),
        0x95c0cd,
    );
    a.arc(
        vec2(13., -2.),
        vec2(8., -11.),
        vec2(0., -14.),
        (6., 0.38),
        0x234157,
    );
    a.arc(
        vec2(21., -5.),
        vec2(28., -7.),
        vec2(31., -5.6),
        (4.6, 2.),
        0x507384,
    );
    a.oval(18., -1.3, 1.15, 1.15, 0x0c2633);
    a.mesh()
}

/// A broken elliptical wake with short sprays at the two sides.
pub(super) fn splash_ring() -> Mesh {
    let mut a = Art::default();
    for j in 0..31 {
        let u = std::f32::consts::TAU * j as f32 / 31.;
        let p = vec2(u.cos() * 25., u.sin() * 4.);
        a.disc(p, vec2(3. + 4. * hash(j), 1.9), 0xe5fdff, 0.97, 0.);
        let q = vec2(p.x * 0.7, 0.);
        a.arc(
            q,
            q + vec2(p.x * 0.32, 12. * hash(31 + j)),
            vec2(p.x * 1.3, 7. * hash(54 + j)),
            (1.6, 0.25),
            0xcaf4ff,
        );
        a.oval(p.x * 1.5, 19. * hash(j + 46), 1., 1., 0xf5ffff);
    }
    a.mesh()
}
