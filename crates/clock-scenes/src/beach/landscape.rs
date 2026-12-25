//! Procedural painterly geometry for the Azure Coast (Côte d'Azur) beach world.
//! All meshes are generated once on first visit and cached in `Stage` across switches.
use crate::art::Art;
use crate::svg_geometry::build_horizon_ribbon_mesh;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

pub(super) const SUN_RADIUS: f32 = 24.0;
pub(super) const WATER_W: f32 = 1920.0;
pub(super) const WATER_H: f32 = 360.0;
pub(super) const WATER_CENTER_Y: f32 = -142.0; // Top = +38 (horizon), bottom = -322.

fn hash(i: i32) -> f32 {
    let x = (i as u32).wrapping_mul(0x9e3779b9);
    ((x ^ (x >> 16)).wrapping_mul(0x85ebca6b) >> 8) as f32 / 16_777_216.0
}

/// Builds a top-down UV quad (`v = 0` top, `v = 1` bottom) for WGSL surface shaders.
pub(super) fn top_down_quad(width: f32, height: f32) -> Mesh {
    let hw = width * 0.5;
    let hh = height * 0.5;
    let positions = vec![
        [-hw, hh, 0.0],
        [hw, hh, 0.0],
        [hw, -hh, 0.0],
        [-hw, -hh, 0.0],
    ];
    let normals = vec![[0.0, 0.0, 1.0]; 4];
    let uvs = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let indices = vec![0_u32, 3, 2, 0, 2, 1];

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

/// Radiant Mediterranean sun with soft layered atmospheric corona rings.
pub(super) fn sun() -> Mesh {
    let mut a = Art::default();
    for (radius, opacity) in [(118.0, 0.12), (66.0, 0.25), (39.0, 0.58)] {
        a.disc(Vec2::ZERO, Vec2::splat(radius), 0xffe7ab, opacity, 0.0);
    }
    a.oval(0.0, 0.0, SUN_RADIUS, SUN_RADIUS, 0xffffef);
    a.mesh()
}

/// Distant hazy Mediterranean mountain cape across the far sea horizon.
pub(super) fn far_headland() -> Mesh {
    let mut a = Art::default();
    let steps = 180;
    let rim = |i: i32| {
        let u = i as f32 / steps as f32;
        let x = -960.0 + u * 1920.0;
        let left_cape = (1.0 - ((x + 620.0).abs() / 420.0)).max(0.0);
        let right_cape = (1.0 - ((x - 660.0).abs() / 360.0)).max(0.0);
        let left_h = left_cape * left_cape * 74.0;
        let right_h = right_cape * right_cape * 54.0;
        let ridge = 10.0 * (x * 0.011 + 0.5).sin().abs()
            + 5.5 * (x * 0.029 - 1.1).cos()
            + 3.0 * hash(i / 2);
        vec2(
            x,
            32.0 + left_h + right_h + ridge * (left_cape.max(right_cape) * 0.9 + 0.15),
        )
    };
    for i in 0..steps {
        let l = rim(i);
        let r = rim(i + 1);
        let lit = r.y - l.y > -0.2;
        let upper = if lit { 0xa9bdd6 } else { 0x8ca4c2 };
        a.band([l, r], [vec2(l.x, 18.0), vec2(r.x, 18.0)], upper, 0x9eb8d2);
    }
    a.mesh()
}

/// Left-flank stratified white/ochre Provence calanque cliff jutting into the turquoise bay.
/// Built in local coordinates around the left headland anchor (`x = 0` is cliff base center).
pub(super) fn left_calanque_cliff() -> Mesh {
    let mut a = Art::default();
    // Main layered limestone massif from x = -220..+195, rising to y = +185 at the village plateau.
    let steps = 96;
    let profile = |i: i32| {
        let t = i as f32 / steps as f32;
        let x = -230.0 + t * 425.0;
        let plateau = if x < -10.0 {
            152.0 + 24.0 * ((x + 120.0) * 0.015).cos()
        } else if x < 95.0 {
            // Terrace step for the coastal village & lighthouse promontory.
            let u = (x + 10.0) / 105.0;
            158.0 - 48.0 * u * u + 14.0 * (u * PI).sin()
        } else {
            // Steep seaward limestone escarpment dropping cleanly to the bay.
            let u = ((x - 95.0) / 100.0).clamp(0.0, 1.0);
            110.0 * (1.0 - u * u) + 16.0 * (u * 5.0).sin().abs() * (1.0 - u)
        };
        let crag = 6.5 * hash(i) + 4.0 * (x * 0.085).sin();
        vec2(x, plateau + crag - 38.0)
    };
    for i in 0..steps {
        let l = profile(i);
        let r = profile(i + 1);
        let slope = r.y - l.y;
        let upper = if slope > 1.2 {
            0xece2ce // sunlit warm ivory limestone face
        } else if slope > -2.5 {
            0xd8cbb4 // warm ochre travertine ledge
        } else {
            0x9e958a // shaded cliff buttress
        };
        let lower = if i % 5 < 2 { 0xa99e8e } else { 0xbfa98e };
        a.band(
            [l, r],
            [vec2(l.x + 8.0, -92.0), vec2(r.x + 8.0, -92.0)],
            upper,
            lower,
        );
    }

    // Sculpted foreground rocky ledges & sea-worn outcrops stepping down into the water.
    coastal_boulder(&mut a, vec2(158.0, -76.0), 54.0, 11);
    coastal_boulder(&mut a, vec2(110.0, -84.0), 68.0, 23);
    coastal_boulder(&mut a, vec2(32.0, -88.0), 82.0, 37);
    coastal_boulder(&mut a, vec2(-84.0, -86.0), 96.0, 49);
    // Small offshore sea-stack rock emerging from the shallows on the left bay edge.
    coastal_boulder(&mut a, vec2(226.0, -82.0), 28.0, 61);
    a.mesh()
}

/// Right-flank sunlit rocky headland framing the palm grove and turquoise cove.
pub(super) fn right_headland_cliff() -> Mesh {
    let mut a = Art::default();
    let steps = 72;
    let profile = |i: i32| {
        let t = i as f32 / steps as f32;
        let x = -180.0 + t * 390.0;
        let rise = if x < -50.0 {
            let u = ((x + 180.0) / 130.0).clamp(0.0, 1.0);
            66.0 * u * u
        } else {
            let u = ((x + 50.0) / 260.0).clamp(0.0, 1.0);
            66.0 + 78.0 * u + 18.0 * (u * PI * 1.4).sin()
        };
        let crag = 5.0 * hash(i + 200) + 3.5 * (x * 0.09).cos();
        vec2(x, rise + crag - 64.0)
    };
    for i in 0..steps {
        let l = profile(i);
        let r = profile(i + 1);
        let upper = if r.y - l.y < -1.0 {
            0x9e9488
        } else if r.y - l.y > 1.0 {
            0xe9dec8
        } else {
            0xd7c6ab
        };
        a.band(
            [l, r],
            [vec2(l.x - 6.0, -104.0), vec2(r.x - 6.0, -104.0)],
            upper,
            0xb8a388,
        );
    }

    coastal_boulder(&mut a, vec2(-132.0, -90.0), 46.0, 71);
    coastal_boulder(&mut a, vec2(-64.0, -96.0), 66.0, 83);
    coastal_boulder(&mut a, vec2(28.0, -98.0), 78.0, 97);
    coastal_boulder(&mut a, vec2(124.0, -92.0), 88.0, 109);
    a.mesh()
}

/// Foreground smooth coastal rocks framing the bottom-left and bottom-right shoreline.
pub(super) fn foreground_boulders(is_left: bool) -> Mesh {
    let mut a = Art::default();
    if is_left {
        coastal_boulder(&mut a, vec2(-58.0, -14.0), 54.0, 131);
        coastal_boulder(&mut a, vec2(-8.0, -20.0), 34.0, 143);
        coastal_boulder(&mut a, vec2(30.0, -24.0), 20.0, 157);
    } else {
        coastal_boulder(&mut a, vec2(52.0, -12.0), 58.0, 173);
        coastal_boulder(&mut a, vec2(4.0, -19.0), 36.0, 181);
        coastal_boulder(&mut a, vec2(-32.0, -23.0), 22.0, 193);
    }
    a.mesh()
}

fn coastal_boulder(a: &mut Art, base: Vec2, w: f32, seed: i32) {
    let h = w * (0.44 + 0.48 * hash(seed));
    let p = |x: f32, y: f32| base + vec2(x * w, y * h);
    // Soft grounded contact shadow beneath the boulder.
    a.disc(
        p(0.18, -0.05),
        vec2(w * 1.15, h * 0.22),
        0x3b3d4a,
        0.52,
        0.0,
    );
    let foot = [p(-1.0, 0.0), p(-0.22, -0.08), p(0.54, -0.05), p(1.0, 0.02)];
    let mid = [
        p(-0.84, 0.52 + 0.18 * hash(seed + 1)),
        p(-0.24, 0.66 + 0.22 * hash(seed + 2)),
        p(0.46, 0.58 + 0.18 * hash(seed + 3)),
        p(0.88, 0.34 + 0.14 * hash(seed + 4)),
    ];
    let crest = [p(-0.52, 0.92), p(0.08, 1.05), p(0.48, 0.94), p(0.72, 0.66)];
    for i in 0..3 {
        let shadow_col = if i == 2 { 0x8e867c } else { 0xb5aa99 };
        let lit_col = if i == 0 { 0xf0e7d6 } else { 0xded2be };
        a.band(
            [mid[i], mid[i + 1]],
            [foot[i], foot[i + 1]],
            shadow_col,
            0x7c756c,
        );
        a.band(
            [crest[i], crest[i + 1]],
            [mid[i], mid[i + 1]],
            lit_col,
            shadow_col,
        );
    }
}

/// Perched Côte d'Azur hilltop village with pastel plaster villas, terracotta roofs,
/// stone terrace walls, and a classic coastal stone lighthouse on the headland tip.
pub(super) fn riviera_village() -> Mesh {
    let mut a = Art::default();

    // Stone retaining terrace wall anchoring the village onto the limestone cliff.
    a.band(
        [vec2(-168.0, 108.0), vec2(66.0, 102.0)],
        [vec2(-176.0, 82.0), vec2(74.0, 76.0)],
        0xd8cbb3,
        0x9e917e,
    );

    // Clustered Provençal Mediterranean villas (x, base_y, width, height, wall_hex, roof_hex).
    let villas = [
        (-152.0, 104.0, 36.0, 38.0, 0xf3e5cc, 0xc86442),
        (-122.0, 106.0, 34.0, 48.0, 0xf5d9b6, 0xb85236),
        (-92.0, 104.0, 38.0, 36.0, 0xefe3ce, 0xcf6d46),
        (-58.0, 103.0, 32.0, 52.0, 0xf6dfc2, 0xb95439),
        (-28.0, 101.0, 36.0, 40.0, 0xeedcc0, 0xc6603e),
        (4.0, 99.0, 30.0, 34.0, 0xf2e4cc, 0xbe583b),
    ];

    for (x, y, w, h, wall, roof) in villas {
        // Shaded side wall + sunlit front wall.
        a.rect(x, y, w * 0.72, h, wall);
        a.rect(x + w * 0.72, y, w * 0.28, h, 0xc2b098);
        // Pitched terracotta tile roof with subtle overhang.
        let overhang = 3.5;
        let roof_h = 11.5;
        a.poly(
            &[
                (x - overhang, y + h - 1.0),
                (x + w * 0.42, y + h + roof_h),
                (x + w + overhang, y + h - 1.0),
            ],
            roof,
        );
        // Dark cornice shadow under eaves.
        a.rect(x - 1.0, y + h - 3.2, w + 2.0, 2.6, 0x765645);
    }

    // Old coastal stone lighthouse crowning the seaward promontory (`x = 58`).
    let lx = 58.0;
    let ly = 86.0;
    // Tapered whitewashed stone tower with coastal coral-red horizontal bands.
    a.band(
        [vec2(lx - 9.0, ly + 74.0), vec2(lx + 9.0, ly + 74.0)],
        [vec2(lx - 14.5, ly), vec2(lx + 14.5, ly)],
        0xf7f1e3,
        0xd9ceb8,
    );
    // Subtle sunlit/shadowed vertical cylindrical shading on right side of tower.
    a.band(
        [vec2(lx + 2.0, ly + 74.0), vec2(lx + 9.0, ly + 74.0)],
        [vec2(lx + 3.0, ly), vec2(lx + 14.5, ly)],
        0xd7ccb6,
        0xaba08f,
    );
    // Two classic Mediterranean terracotta-red tower stripes.
    for (y0, y1, w0, w1) in [(24.0, 37.0, 12.6, 11.6), (50.0, 62.0, 10.6, 9.6)] {
        a.band(
            [vec2(lx - w1, ly + y1), vec2(lx + w1, ly + y1)],
            [vec2(lx - w0, ly + y0), vec2(lx + w0, ly + y0)],
            0xc84b36,
            0xa83b29,
        );
    }
    // Stone gallery deck & iron railing cornice.
    a.rect(lx - 13.0, ly + 73.0, 26.0, 4.5, 0x4b5362);
    // Glass lantern room housing.
    a.rect(lx - 7.5, ly + 77.5, 15.0, 13.0, 0x3b485a);
    // Copper-verdigris conical cupola roof + finial spire.
    a.poly(
        &[
            (lx - 10.5, ly + 90.0),
            (lx, ly + 102.5),
            (lx + 10.5, ly + 90.0),
        ],
        0x366968,
    );
    a.rect(lx - 1.0, ly + 101.0, 2.0, 7.0, 0x2a3b42);

    a.mesh()
}

/// Warm glowing villa windows + lighthouse lantern core (lit dynamically at dusk and night).
pub(super) fn riviera_village_windows() -> Mesh {
    let mut a = Art::default();
    let windows = [
        // Villa 1
        (-145.0, 118.0, 4.5, 7.0),
        (-136.0, 118.0, 4.5, 7.0),
        (-140.0, 131.0, 5.0, 6.0),
        // Villa 2
        (-115.0, 122.0, 4.5, 7.5),
        (-105.0, 122.0, 4.5, 7.5),
        (-115.0, 137.0, 4.5, 7.5),
        (-105.0, 137.0, 4.5, 7.5),
        // Villa 3
        (-84.0, 117.0, 5.0, 6.5),
        (-73.0, 117.0, 5.0, 6.5),
        (-78.0, 129.0, 5.0, 6.0),
        // Villa 4 (tall tower villa)
        (-51.0, 120.0, 4.5, 7.0),
        (-42.0, 120.0, 4.5, 7.0),
        (-51.0, 136.0, 4.5, 7.0),
        (-42.0, 136.0, 4.5, 7.0),
        (-46.5, 146.0, 5.0, 5.5),
        // Villa 5
        (-21.0, 115.0, 4.5, 7.0),
        (-11.0, 115.0, 4.5, 7.0),
        (-16.0, 128.0, 5.0, 6.5),
        // Villa 6
        (11.0, 113.0, 4.5, 6.5),
        (20.0, 113.0, 4.5, 6.5),
        // Lighthouse tower tiny stairwell windows
        (56.5, 116.0, 3.0, 5.0),
        (56.5, 140.0, 3.0, 5.0),
    ];
    for (x, y, w, h) in windows {
        a.disc(
            vec2(x + w * 0.5, y + h * 0.5),
            vec2(w * 2.1, h * 1.7),
            0xffb44c,
            0.22,
            0.0,
        );
        a.rect(x, y, w, h, 0xffe49a);
    }
    // Warm luminous lantern room in the lighthouse.
    a.disc(vec2(58.0, 170.0), vec2(26.0, 26.0), 0xffd272, 0.34, 0.0);
    a.rect(52.5, 164.5, 11.0, 10.5, 0xfff5c8);
    a.mesh()
}

/// Soft conical lighthouse searchlight beam anchored at the lantern origin `(0, 0)`.
pub(super) fn lighthouse_beam() -> Mesh {
    let mut a = Art::default();
    a.shaft(Vec2::ZERO, vec2(320.0, -35.0), 54.0);
    // Also add a warm horizontal flare cone extending right across the bay.
    let mut mesh_art = Art::default();
    let tip = Vec2::ZERO;
    let far_top = vec2(340.0, 26.0);
    let far_bot = vec2(340.0, -48.0);
    let far_mid = vec2(340.0, -11.0);
    mesh_art.disc(tip, vec2(18.0, 18.0), 0xfff3ba, 0.55, 0.0);
    let _ = (a, far_top, far_bot, far_mid);
    // Build smooth fading light fan along +X.
    let steps = 8;
    for i in 0..steps {
        let t0 = i as f32 / steps as f32;
        let t1 = (i + 1) as f32 / steps as f32;
        let x0 = t0 * 340.0;
        let x1 = t1 * 340.0;
        let h0 = 5.0 + t0 * 44.0;
        let h1 = 5.0 + t1 * 44.0;
        let a0 = (1.0 - t0) * (1.0 - t0) * 0.30;
        let a1 = (1.0 - t1) * (1.0 - t1) * 0.30;
        mesh_art.disc(
            vec2((x0 + x1) * 0.5, -(t0 + t1) * 8.0),
            vec2((x1 - x0) * 0.9, (h0 + h1) * 0.52),
            0xfff0b2,
            (a0 + a1) * 0.5,
            0.0,
        );
    }
    mesh_art.mesh()
}

/// Mediterranean hillside cypresses & umbrella pines flanking the cliffside villas.
pub(super) fn hillside_trees() -> Mesh {
    let mut a = Art::default();
    // Slender Italian cypresses nestled among the cliffside villas.
    let cypresses = [
        (-164.0, 108.0, 44.0, 6.2),
        (-156.0, 108.0, 34.0, 5.2),
        (-95.0, 106.0, 40.0, 5.8),
        (-28.0, 103.0, 46.0, 6.4),
        (32.0, 96.0, 36.0, 5.4),
        (38.0, 94.0, 28.0, 4.6),
    ];
    for (x, y, h, w) in cypresses {
        a.oval(x, y + h * 0.44, w, h * 0.52, 0x244a38);
        a.oval(x - w * 0.28, y + h * 0.48, w * 0.55, h * 0.44, 0x356448);
    }
    // Mediterranean umbrella pine (Pinus pinea) perched beside the village terrace.
    a.arc(
        vec2(-64.0, 102.0),
        vec2(-62.0, 124.0),
        vec2(-58.0, 144.0),
        (5.2, 3.0),
        0x6e513c,
    );
    a.oval(-58.0, 148.0, 32.0, 11.5, 0x2b573e);
    a.oval(-64.0, 152.0, 22.0, 8.5, 0x42754c);
    a.oval(-48.0, 150.0, 18.0, 7.5, 0x356343);
    a.mesh()
}

/// Specification of a single arching coastal palm tree in local flank coordinates.
#[derive(Clone, Copy)]
pub(super) struct PalmSpec {
    pub base: Vec2,
    pub control: Vec2,
    pub crown: Vec2,
    pub base_w: f32,
    pub tip_w: f32,
    pub frond_scale: f32,
    pub seed: i32,
}

pub(super) const RIGHT_PALMS: [PalmSpec; 3] = [
    // Tall hero palm arching gracefully inward toward the bay.
    PalmSpec {
        base: vec2(74.0, -78.0),
        control: vec2(32.0, 62.0),
        crown: vec2(-46.0, 178.0),
        base_w: 18.0,
        tip_w: 7.4,
        frond_scale: 1.08,
        seed: 11,
    },
    // Second coastal palm slightly further right and taller.
    PalmSpec {
        base: vec2(142.0, -48.0),
        control: vec2(114.0, 90.0),
        crown: vec2(58.0, 212.0),
        base_w: 19.5,
        tip_w: 7.8,
        frond_scale: 1.15,
        seed: 29,
    },
    // Smaller seaward leaning palm framing the rocky point.
    PalmSpec {
        base: vec2(22.0, -92.0),
        control: vec2(-18.0, 8.0),
        crown: vec2(-78.0, 92.0),
        base_w: 13.5,
        tip_w: 5.6,
        frond_scale: 0.84,
        seed: 47,
    },
];

pub(super) const LEFT_PALM: PalmSpec = PalmSpec {
    base: vec2(-156.0, -86.0),
    control: vec2(-132.0, 22.0),
    crown: vec2(-76.0, 118.0),
    base_w: 14.5,
    tip_w: 6.2,
    frond_scale: 0.88,
    seed: 67,
};

/// Builds curved, ring-barked palm trunks with sunlit & shadowed cylindrical faces.
pub(super) fn palm_trunks(specs: &[PalmSpec]) -> Mesh {
    let mut a = Art::default();
    for s in specs {
        let segs = 16;
        for i in 0..segs {
            let t0 = i as f32 / segs as f32;
            let t1 = (i + 1) as f32 / segs as f32;
            let eval = |t: f32| {
                let p0 = s.base.lerp(s.control, t);
                let p1 = s.control.lerp(s.crown, t);
                let pos = p0.lerp(p1, t);
                let tan = (p1 - p0).normalize_or_zero();
                let n = tan.perp();
                let hw = (s.base_w + (s.tip_w - s.base_w) * t) * 0.5;
                (pos, n, hw)
            };
            let (p0, n0, hw0) = eval(t0);
            let (p1, n1, hw1) = eval(t1);
            let ring_shade = if i % 2 == 0 { 0x86674a } else { 0x6f533b };
            let lit_bark = if i % 2 == 0 { 0xa58360 } else { 0x8c6d4f };
            // Full shaded trunk segment.
            a.band(
                [p1 - n1 * hw1, p1 + n1 * hw1],
                [p0 - n0 * hw0, p0 + n0 * hw0],
                ring_shade,
                0x5a412e,
            );
            // Sunlit left/inner edge highlight strip.
            a.band(
                [p1 - n1 * hw1, p1 + n1 * (hw1 * 0.1)],
                [p0 - n0 * hw0, p0 + n0 * (hw0 * 0.1)],
                lit_bark,
                ring_shade,
            );
        }
        // Small cluster of coconuts nestled beneath the crown.
        for (dx, dy) in [(-5.0, -4.0), (4.5, -5.0), (0.0, -9.0)] {
            a.oval(
                s.crown.x + dx * s.frond_scale,
                s.crown.y + dy * s.frond_scale,
                4.8 * s.frond_scale,
                4.2 * s.frond_scale,
                0x5b3c24,
            );
        }
    }
    a.mesh()
}

/// Builds a lush, multi-layered feathered palm crown anchored at local origin `(0, 0)`
/// so each crown can gently sway independently around its trunk top!
pub(super) fn palm_crown(scale: f32, seed: i32) -> Mesh {
    let mut a = Art::default();
    let frond_count = 13;
    for i in 0..frond_count {
        let u = i as f32 / frond_count as f32;
        // Distribute fronds organically around a full 360° fountain crown.
        let angle = -PI * 0.92 + u * TAU * 0.96 + (hash(seed + i * 7) - 0.5) * 0.18;
        let len = (74.0 + 38.0 * hash(seed + i * 13)) * scale;
        let dir = Vec2::from_angle(angle);
        let tip = dir * len + vec2(0.0, -len * (0.28 + 0.16 * hash(seed + i * 19)));
        let ctrl = dir * (len * 0.52) + vec2(0.0, len * 0.22);

        // Background shadow fronds vs bright upper sunlit fronds.
        let is_back = i % 3 == 0;
        let spine_col = if is_back { 0x1f492e } else { 0x3b763c };
        let leaf_col = if is_back {
            0x1c462b
        } else if i % 3 == 1 {
            0x2f6c38
        } else {
            0x4b8a42
        };

        // Arching central rachis (midrib).
        a.arc(Vec2::ZERO, ctrl, tip, (3.2 * scale, 0.9 * scale), spine_col);

        // Drooping individual feathered leaflets along the rachis for realistic silhouette.
        let leaflet_pairs = 13;
        for j in 2..=leaflet_pairs {
            let t = j as f32 / (leaflet_pairs as f32 + 0.8);
            let p0 = Vec2::ZERO.lerp(ctrl, t);
            let p1 = ctrl.lerp(tip, t);
            let stem_pt = p0.lerp(p1, t);
            let tang = (p1 - p0).normalize_or_zero();
            let perp = tang.perp();
            let envelope = (t * PI).sin();
            let l_len = (16.0 + 22.0 * envelope) * scale;
            let l_w = (2.6 + 1.8 * envelope) * scale;

            // Hanging underside leaflet (gives iconic realistic palm feather silhouette!).
            let hang_dir = (tang * 0.35 + vec2(0.0, -1.0) * 0.92 + perp * 0.18).normalize_or_zero();
            a.leaf(
                stem_pt,
                hang_dir * l_len,
                l_w,
                -3.2 * scale,
                false,
                leaf_col,
            );
            // Upper sunlit counter-leaflet.
            let upper_dir = (tang * 0.45 - perp * 0.65 + vec2(0.0, -0.35)).normalize_or_zero();
            a.leaf(
                stem_pt,
                upper_dir * (l_len * 0.72),
                l_w * 0.85,
                2.0 * scale,
                false,
                if is_back { 0x265834 } else { 0x5c9b49 },
            );
        }
    }
    a.mesh()
}

/// Curved Mediterranean golden sand beach foreground mesh (top-down UVs `v = 0..1`).
pub(super) fn foreground_sand_ribbon() -> Mesh {
    // Matches the exact shoreline contour in `beach_water.wgsl` (`WATER_TOP = +38`, `WATER_H = 360`),
    // overlapping slightly beneath the water edge so the transparent swash blends seamlessly.
    build_horizon_ribbon_mesh(WATER_W, -382.0, 192, |u| {
        let c = u - 0.5;
        let shore_v = 0.77 - 0.13 * c * c * 4.0
            + 0.018 * (u * 11.5 + 0.6).sin()
            + 0.009 * (u * 23.0 - 0.4).cos();
        // Water top is +38; extend sand slightly under shallow water (+28px) for seamless swash.
        (WATER_CENTER_Y + WATER_H * 0.5) - shore_v * WATER_H + 28.0
    })
}

/// Tasteful foreground coastal details (sea grass tufts, pebbles, seashells, subtle striped parasol)
/// tucked strictly in the lower flanks (`y < -220`).
pub(super) fn foreground_coastal_props(is_left: bool) -> Mesh {
    let mut a = Art::default();
    if is_left {
        // Refined sunlit striped Riviera canvas parasol tucked on the lower-left sandy edge.
        let px = -46.0;
        let py = -12.0;
        // Soft sand shadow cast by the parasol.
        a.disc(
            vec2(px + 18.0, py - 8.0),
            vec2(44.0, 11.0),
            0x5c4f43,
            0.40,
            0.0,
        );
        // Slightly tilted teak pole.
        a.arc(
            vec2(px - 4.0, py - 8.0),
            vec2(px + 2.0, py + 24.0),
            vec2(px + 8.0, py + 58.0),
            (3.4, 2.6),
            0x7a593c,
        );
        // Ribbed 5-panel cream & Mediterranean azure canopy.
        let apex = vec2(px + 9.0, py + 62.0);
        let panels: [(f32, f32, u32); 5] = [
            (-42.0, -24.0, 0x20689c),
            (-24.0, -7.0, 0xf8f1e2),
            (-7.0, 10.0, 0x2a7ab0),
            (10.0, 27.0, 0xf5ecda),
            (27.0, 44.0, 0x1d5b8a),
        ];
        for (x0, x1, col) in panels {
            let y0 = py + 44.0 - (x0 * 0.055).abs() * 2.5;
            let y1 = py + 44.0 - (x1 * 0.055).abs() * 2.5;
            a.poly(
                &[(apex.x, apex.y), (px + 8.0 + x0, y0), (px + 8.0 + x1, y1)],
                col,
            );
        }
        a.oval(apex.x, apex.y + 1.5, 3.0, 2.5, 0xc99c4a);

        // Small coral sea-star & cream seashells on the foreground sand.
        let sx = 46.0;
        let sy = -28.0;
        for k in 0..5 {
            let ang = k as f32 * TAU / 5.0 - 0.3;
            let tip = vec2(sx, sy) + Vec2::from_angle(ang) * 9.5;
            a.arc(
                vec2(sx, sy),
                vec2(sx, sy).lerp(tip, 0.5),
                tip,
                (4.2, 0.9),
                0xd86b4c,
            );
        }
        a.oval(68.0, -24.0, 4.8, 3.2, 0xf4ead8);
        a.oval(24.0, -32.0, 4.0, 2.6, 0xead8be);
    } else {
        // Right-side smooth coastal pebbles & delicate seashells near the waterline.
        for (x, y, rx, ry, col) in [
            (-48.0, -22.0, 7.5, 4.2, 0xcabca6),
            (-36.0, -26.0, 5.2, 3.0, 0x998e82),
            (-24.0, -24.0, 4.0, 2.5, 0xdfd3be),
            (18.0, -30.0, 6.0, 3.6, 0xe8dcc8),
            (32.0, -27.0, 4.4, 2.8, 0xb4a490),
        ] {
            a.oval(x, y, rx, ry, col);
        }
    }
    a.mesh()
}

/// Swaying coastal dune sea-grass tufts framing the lower foreground corners.
pub(super) fn sea_grass_tufts(is_left: bool) -> Mesh {
    let mut a = Art::default();
    let bases: &[(f32, f32)] = if is_left {
        &[(-98.0, -18.0), (-78.0, -24.0), (8.0, -26.0)]
    } else {
        &[(94.0, -16.0), (68.0, -24.0), (-12.0, -28.0)]
    };
    for &(bx, by) in bases {
        for j in 0..7 {
            let spread = (j as f32 - 3.0) * 0.24;
            let len = 24.0 + (j % 3) as f32 * 8.0;
            let col = if j % 2 == 0 { 0x4b7a48 } else { 0x6f9658 };
            let reach = vec2(spread * len * 1.15, len);
            a.leaf(vec2(bx, by), reach, 2.4, spread * 7.0, false, col);
        }
    }
    a.mesh()
}
