//! Living coastal elements for the Azure Coast world:
//! classic Mediterranean sailboat with waterline foam & night lantern, gliding seagulls,
//! and playful leaping dolphins in open turquoise bay water.
use crate::art::Art;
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

    // Billowing sunlit mainsail (soft warm-cream linen with subtle shadowed belly).
    a.poly(
        &[(1.6, 88.0), (31.0, 27.5), (22.0, 26.5), (1.6, 26.5)],
        0xfcf8ef,
    );
    a.poly(
        &[
            (1.6, 88.0),
            (13.0, 52.0),
            (31.0, 27.5),
            (21.0, 26.5),
            (9.0, 48.0),
            (1.6, 72.0),
        ],
        0xeae1cf,
    );

    // Forward triangular jib sail catching the coastal breeze.
    a.poly(
        &[(-1.8, 84.0), (-32.0, 14.0), (-11.0, 22.0), (-1.8, 22.0)],
        0xf7f1e3,
    );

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
    // Arched slate-blue back & streamlined torso.
    a.arc(
        vec2(-18.0, -4.0),
        vec2(0.0, 7.5),
        vec2(18.0, -2.5),
        (6.8, 4.4),
        0x487292,
    );
    // Pale silver-cream belly underside.
    a.arc(
        vec2(-12.0, -4.2),
        vec2(1.0, 3.0),
        vec2(15.0, -3.5),
        (3.8, 2.4),
        0xcbd9e4,
    );
    // Curved dorsal fin.
    a.poly(&[(-1.0, 5.5), (-6.0, 13.0), (5.5, 5.0)], 0x3b607e);
    // Snout beak.
    a.poly(&[(15.5, -1.0), (24.5, -3.8), (15.5, -4.2)], 0x527c9c);
    // Tail flukes.
    a.poly(&[(-16.5, -3.5), (-25.5, 2.0), (-21.0, -5.0)], 0x3d6380);
    a.poly(&[(-16.5, -4.2), (-24.5, -9.8), (-20.0, -4.8)], 0x3d6380);
    a.mesh()
}

/// Expanding open-water splash foam ring at the dolphin's entry/exit point.
pub(super) fn splash_ring() -> Mesh {
    let mut a = Art::default();
    a.disc(Vec2::ZERO, vec2(26.0, 5.5), 0xffffff, 0.62, 0.0);
    a.disc(Vec2::ZERO, vec2(15.0, 3.2), 0xdff8ff, 0.78, 0.0);
    a.mesh()
}
