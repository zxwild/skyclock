use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use clock_core::{GameLoopPhase, HandAngles, HourSector, TickMarks, tick_angle_cw_rad};

use crate::game_loop::GameLoopState;
use crate::numerals::{build_atlas_quad_mesh, build_numeral_atlas};
use crate::resources::{
    ActiveDifficulty, ClockDialStyle, ClockHandStyle, ClockTheme, ClockVisualExtras, GameClockState,
};
use crate::viewport::{BASE_CLOCK_DIAMETER, CLOCK_3D_LAYER};

const CLOCK_RADIUS: f32 = BASE_CLOCK_DIAMETER * 0.5; // 280.0
const POLAR_RIM_RADIUS: f32 = 287.;
const TURNED_RIM_RADIUS: f32 = 287.;
const ALPINE_RIM_RADIUS: f32 = 288.;
const DESERT_RIM_RADIUS: f32 = CLOCK_RADIUS * 1.032;
const ORBITAL_RIM_RADIUS: f32 = 288.;
const RAILWAY_RIM_RADIUS: f32 = 286.;
const RIVIERA_RIM_RADIUS: f32 = 289.;
const FACE_RADIUS: f32 = CLOCK_RADIUS * 0.89; // 249.2

/// Top-level scale/position anchor for the procedural 3D clock (scaled by `ViewportLayoutPlugin`).
#[derive(Component, Debug)]
pub struct ClockRigRoot;

/// Inner 3D gimbal node that tilts, pops, and bounces during 2D/3D spin and celebration.
#[derive(Component, Debug)]
pub struct ClockDialGimbal;

#[derive(Component, Debug)]
pub struct HourHandEntity;

#[derive(Component, Debug)]
pub struct MinuteHandEntity;

#[derive(Component, Debug)]
pub struct SecondHandEntity;

#[derive(Component, Debug)]
struct HourHandShadowEntity;

#[derive(Component, Debug)]
struct MinuteHandShadowEntity;

#[derive(Component, Debug)]
struct SecondHandShadowEntity;

/// Optional bespoke child ornament attached to a hand for a specific [`ClockHandStyle`].
#[derive(Component, Debug)]
struct HandStyleOrnament {
    style: ClockHandStyle,
    requires_second_hand: bool,
}

/// Optional bespoke bezel/dial ornament shown only when [`ClockVisualExtras::dial_style`] matches.
#[derive(Component, Debug)]
struct DialStyleOrnament(ClockDialStyle);

#[derive(Component, Debug)]
struct ClockHourNumeralShadow(u8);

#[derive(Component, Debug)]
struct ClockMinuteNumeralShadow(u8);

#[derive(Component, Debug)]
pub struct HourSectorOverlay;

#[derive(Component, Debug)]
pub struct MinuteArcOverlay;

#[derive(Component, Debug)]
pub struct SpinGlintRing;

#[derive(Component, Debug)]
pub struct ClockTickMark {
    pub is_major: bool,
}

#[derive(Component, Debug)]
pub struct ClockHourNumeral(pub u8);

#[derive(Component, Debug)]
pub struct ClockMinuteNumeral(pub u8);

#[derive(Component, Debug)]
pub struct ClockDiurnalKeyLight;

#[derive(Component, Debug)]
pub struct ClockRimLight;

/// Cached handles for dynamic color/material updates without reallocating materials every frame.
#[derive(Resource)]
struct ClockMaterialHandles {
    bezel: Handle<StandardMaterial>,
    face: Handle<StandardMaterial>,
    paper: Handle<Image>,
    inner_ring: Handle<StandardMaterial>,
    major_tick: Handle<StandardMaterial>,
    minor_tick: Handle<StandardMaterial>,
    hour_numeral: Handle<StandardMaterial>,
    minute_numeral: Handle<StandardMaterial>,
    hour_hand: Handle<StandardMaterial>,
    minute_hand: Handle<StandardMaterial>,
    second_hand: Handle<StandardMaterial>,
    center_cap: Handle<StandardMaterial>,
    hour_sector: Handle<StandardMaterial>,
    minute_arc: Handle<StandardMaterial>,
    spin_glint: Handle<StandardMaterial>,
    minute_arc_mesh: Handle<Mesh>,
}

/// Pre-generated 3D hand + soft-feathered shadow meshes for each [`ClockHandStyle`] so switching worlds swaps in O(1).
struct HandStylePair {
    hour: Handle<Mesh>,
    minute: Handle<Mesh>,
    hour_shadow: Handle<Mesh>,
    minute_shadow: Handle<Mesh>,
}

#[derive(Resource)]
struct ClockHandStyleMeshes {
    classic: HandStylePair,
    desert: HandStylePair,
    railway: HandStylePair,
    aviation: HandStylePair,
    brushstroke: HandStylePair,
    oak_leaf: HandStylePair,
    wood_farm: HandStylePair,
    spaceport: HandStylePair,
    nautical: HandStylePair,
    royal: HandStylePair,
    maya: HandStylePair,
    alpine: HandStylePair,
    frost_crystal: HandStylePair,
}

impl ClockHandStyleMeshes {
    fn entry(&self, style: ClockHandStyle) -> &HandStylePair {
        match style {
            ClockHandStyle::Classic => &self.classic,
            ClockHandStyle::Desert => &self.desert,
            ClockHandStyle::Railway => &self.railway,
            ClockHandStyle::Aviation => &self.aviation,
            ClockHandStyle::Brushstroke => &self.brushstroke,
            ClockHandStyle::OakLeaf => &self.oak_leaf,
            ClockHandStyle::WoodFarm => &self.wood_farm,
            ClockHandStyle::Spaceport => &self.spaceport,
            ClockHandStyle::Nautical => &self.nautical,
            ClockHandStyle::Royal => &self.royal,
            ClockHandStyle::Maya => &self.maya,
            ClockHandStyle::Alpine => &self.alpine,
            ClockHandStyle::FrostCrystal => &self.frost_crystal,
        }
    }

    fn for_style(&self, style: ClockHandStyle) -> (&Handle<Mesh>, &Handle<Mesh>) {
        let e = self.entry(style);
        (&e.hour, &e.minute)
    }

    fn shadows_for_style(&self, style: ClockHandStyle) -> (&Handle<Mesh>, &Handle<Mesh>) {
        let e = self.entry(style);
        (&e.hour_shadow, &e.minute_shadow)
    }
}

/// Plugin spawning and animating the procedural 3D clock face, hands, hints, and 3D spin effects.
pub struct ProceduralClockPlugin;

impl Plugin for ProceduralClockPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Assets<Image>>()
            .init_resource::<ClockTheme>()
            .init_resource::<ClockVisualExtras>()
            .add_systems(Startup, spawn_procedural_clock)
            .add_systems(
                Update,
                (
                    sync_clock_theme_and_difficulty,
                    sync_clock_ornaments_and_shadows,
                    sync_clock_hands_and_hints,
                    animate_clock_3d_spin_and_feedback,
                    sync_clock_diurnal_lighting,
                ),
            );
    }
}

fn spawn_procedural_clock(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    theme: Res<ClockTheme>,
) {
    let layer = RenderLayers::layer(CLOCK_3D_LAYER);

    // Build ultra-clean analytical SDF numeral & soft-shadow atlases once at startup (~2 triangles per glyph!).
    const HOUR_LABELS: [&str; 12] = [
        "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12",
    ];
    const MINUTE_LABELS: [&str; 12] = [
        "00", "05", "10", "15", "20", "25", "30", "35", "40", "45", "50", "55",
    ];
    let hour_atlas = build_numeral_atlas(&HOUR_LABELS, 160, 128, 0.088);
    let min_atlas = build_numeral_atlas(&MINUTE_LABELS, 120, 96, 0.095);

    let hour_face_tex = images.add(hour_atlas.face_image);
    let hour_shadow_tex = images.add(hour_atlas.shadow_image);
    let min_face_tex = images.add(min_atlas.face_image);
    let min_shadow_tex = images.add(min_atlas.shadow_image);

    // 3D Lighting calibrated for Bevy's default Exposure::BLENDER (EV100=9.7) so colors stay rich,
    // saturated, and high-contrast without over-exposure washout or specular glare on flat numerals.
    commands.spawn((
        Name::new("ClockDiurnalKeyLight"),
        ClockDiurnalKeyLight,
        DirectionalLight {
            color: Color::srgb(1.0, 0.98, 0.95),
            illuminance: 3_300.0,
            ..default()
        },
        Transform::from_xyz(300.0, 320.0, 480.0).looking_at(Vec3::ZERO, Vec3::Y),
        layer.clone(),
    ));

    commands.spawn((
        Name::new("ClockRimLight"),
        ClockRimLight,
        PointLight {
            color: Color::srgb(0.94, 0.96, 1.0),
            intensity: 380_000.0,
            range: 2400.0,
            ..default()
        },
        Transform::from_xyz(-340.0, -260.0, 420.0),
        layer.clone(),
    ));

    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.98, 0.97, 1.0),
        brightness: 260.0,
        affects_lightmapped_meshes: true,
    });

    let handles = ClockMaterialHandles {
        paper: images.add(washi()),
        bezel: materials.add(StandardMaterial {
            base_color: theme.bezel_color,
            metallic: (theme.bezel_metallic * 0.42).clamp(0.0, 0.34),
            perceptual_roughness: 0.38,
            reflectance: 0.36,
            ..default()
        }),
        face: materials.add(StandardMaterial {
            base_color: theme.face_color,
            perceptual_roughness: 0.88,
            reflectance: 0.05,
            metallic: 0.0,
            ..default()
        }),
        inner_ring: materials.add(StandardMaterial {
            base_color: theme.inner_ring_color,
            perceptual_roughness: 0.82,
            reflectance: 0.08,
            metallic: 0.0,
            ..default()
        }),
        major_tick: materials.add(StandardMaterial {
            base_color: theme.major_tick_color,
            perceptual_roughness: 0.92,
            reflectance: 0.03,
            metallic: 0.0,
            ..default()
        }),
        minor_tick: materials.add(StandardMaterial {
            base_color: theme.minor_tick_color,
            perceptual_roughness: 0.92,
            reflectance: 0.03,
            metallic: 0.0,
            ..default()
        }),
        hour_numeral: materials.add(StandardMaterial {
            base_color: theme.hour_numeral_color,
            base_color_texture: Some(hour_face_tex.clone()),
            emissive_texture: Some(hour_face_tex),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.84,
            reflectance: 0.06,
            metallic: 0.0,
            ..default()
        }),
        minute_numeral: materials.add(StandardMaterial {
            base_color: theme.minute_numeral_color,
            base_color_texture: Some(min_face_tex.clone()),
            emissive_texture: Some(min_face_tex),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.84,
            reflectance: 0.06,
            metallic: 0.0,
            ..default()
        }),
        hour_hand: materials.add(StandardMaterial {
            base_color: theme.hour_hand_hint_color,
            metallic: 0.08,
            perceptual_roughness: 0.52,
            reflectance: 0.18,
            ..default()
        }),
        minute_hand: materials.add(StandardMaterial {
            base_color: theme.minute_hand_hint_color,
            metallic: 0.08,
            perceptual_roughness: 0.50,
            reflectance: 0.18,
            ..default()
        }),
        second_hand: materials.add(StandardMaterial {
            base_color: theme.second_hand_hint_color,
            metallic: 0.08,
            perceptual_roughness: 0.48,
            reflectance: 0.18,
            ..default()
        }),
        center_cap: materials.add(StandardMaterial {
            base_color: theme.center_cap_color,
            metallic: 0.34,
            perceptual_roughness: 0.28,
            reflectance: 0.45,
            ..default()
        }),
        hour_sector: materials.add(StandardMaterial {
            base_color: theme.hour_sector_color,
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        minute_arc: materials.add(StandardMaterial {
            base_color: theme.minute_arc_color,
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        spin_glint: materials.add(StandardMaterial {
            base_color: theme.spin_glint_color,
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        minute_arc_mesh: meshes.add(build_annular_wedge_mesh(
            FACE_RADIUS * 0.87,
            FACE_RADIUS * 0.95,
            0.0,
            0.01,
            24,
        )),
    };

    let bezel_mesh = meshes.add(build_bezel_ring_mesh(
        FACE_RADIUS * 0.98,
        CLOCK_RADIUS,
        26.0,
        72,
    ));
    let face_mesh = meshes.add(Cylinder::new(FACE_RADIUS, 12.0));
    let inner_ring_mesh = meshes.add(build_annular_wedge_mesh(
        FACE_RADIUS * 0.56,
        FACE_RADIUS * 0.585,
        0.0,
        TAU,
        64,
    ));
    let hour_sector_mesh = meshes.add(build_annular_wedge_mesh(
        18.0,
        FACE_RADIUS * 0.78,
        0.0,
        HourSector::SECTOR_SPAN_RAD as f32,
        18,
    ));
    let spin_glint_mesh = meshes.add(build_annular_wedge_mesh(
        CLOCK_RADIUS * 0.96,
        CLOCK_RADIUS * 1.03,
        0.0,
        1.2,
        24,
    ));

    let major_tick_mesh = meshes.add(Cuboid::new(7.5, 22.0, 5.0));
    let minor_tick_mesh = meshes.add(Cuboid::new(3.2, 11.5, 3.2));

    let hour_hand_mesh = meshes.add(build_tapered_hand_mesh(
        FACE_RADIUS * 0.53,
        FACE_RADIUS * 0.12,
        16.0,
        7.0,
        6.5,
    ));
    let minute_hand_mesh = meshes.add(build_tapered_hand_mesh(
        FACE_RADIUS * 0.77,
        FACE_RADIUS * 0.15,
        11.5,
        4.5,
        5.5,
    ));
    let second_hand_mesh = meshes.add(build_tapered_hand_mesh(
        FACE_RADIUS * 0.85,
        FACE_RADIUS * 0.22,
        4.5,
        2.0,
        3.5,
    ));
    let cap_mesh = meshes.add(Sphere::new(15.2));

    // Materials & meshes for DesertCarved ornamentation and subtle physical drop shadows.
    let brushed_gold_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.77, 0.28),
        metallic: 0.44,
        perceptual_roughness: 0.26,
        reflectance: 0.56,
        ..default()
    });
    let carved_stone_step_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.58, 0.34),
        metallic: 0.04,
        perceptual_roughness: 0.72,
        reflectance: 0.14,
        ..default()
    });
    let faience_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.13, 0.92, 0.82),
        metallic: 0.12,
        perceptual_roughness: 0.62,
        reflectance: 0.22,
        ..default()
    });
    let cardinal_border_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.11, 0.16, 0.30),
        metallic: 0.08,
        perceptual_roughness: 0.58,
        reflectance: 0.12,
        ..default()
    });
    let recessed_shadow_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let drop_shadow_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.08, 0.05, 0.03, 0.28),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let hour_shadow_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.08, 0.05, 0.03, 0.34),
        base_color_texture: Some(hour_shadow_tex),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let minute_shadow_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.08, 0.05, 0.03, 0.32),
        base_color_texture: Some(min_shadow_tex),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let second_tip_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.90, 0.38, 0.18),
        metallic: 0.32,
        perceptual_roughness: 0.30,
        reflectance: 0.48,
        ..default()
    });

    let style_meshes = build_all_hand_style_meshes(
        &mut meshes,
        hour_hand_mesh.clone(),
        minute_hand_mesh.clone(),
    );
    let second_hand_shadow_mesh = meshes.add(build_soft_hand_shadow_mesh(
        &[
            (-FACE_RADIUS * 0.22, 1.8),
            (0.0, 2.2),
            (FACE_RADIUS * 0.85, 1.0),
        ],
        3.2,
    ));

    let inner_gold_bevel_mesh = meshes.add(build_bezel_ring_mesh(
        FACE_RADIUS * 0.942,
        FACE_RADIUS * 0.992,
        17.0,
        72,
    ));
    let outer_stone_step_mesh = meshes.add(build_bezel_ring_mesh(
        CLOCK_RADIUS * 0.985,
        DESERT_RIM_RADIUS,
        18.0,
        72,
    ));
    let recessed_shadow_mesh = meshes.add(build_radial_gradient_ring_mesh(
        FACE_RADIUS * 0.82,
        FACE_RADIUS * 0.955,
        [0.14, 0.09, 0.04, 0.0],
        [0.12, 0.08, 0.03, 0.30],
        72,
    ));
    let alabaster_vignette_mesh = meshes.add(build_radial_gradient_ring_mesh(
        FACE_RADIUS * 0.38,
        FACE_RADIUS * 0.94,
        [0.98, 0.94, 0.84, 0.0],
        [0.74, 0.58, 0.34, 0.16],
        72,
    ));
    let alabaster_grain_ring_mesh = meshes.add(build_radial_gradient_ring_mesh(
        FACE_RADIUS * 0.54,
        FACE_RADIUS * 0.64,
        [0.82, 0.68, 0.42, 0.07],
        [0.82, 0.68, 0.42, 0.0],
        72,
    ));
    let (gold_lotus, turquoise) = build_desert_inlays();
    let chevron_relief_mesh = meshes.add(build_desert_chevron_relief_mesh(15.0, 12.0, 4.0));
    let gold_stud_mesh = meshes.add(Sphere::new(3.4));
    let cardinal_frame_mesh = meshes.add(Cuboid::new(14.0, 29.0, 4.6));
    let cardinal_gold_mesh = meshes.add(Cuboid::new(8.5, 22.5, 6.2));
    let second_tip_mesh = meshes.add(Sphere::new(5.2));
    let hl = FACE_RADIUS * 0.53;
    let ml = FACE_RADIUS * 0.77;
    let desert_minute_trim_mesh = meshes.add(build_symmetric_hand_mesh(
        &[
            (-36.5, 6.8),
            (-22.0, 5.2),
            (0.0, 7.6),
            (ml * 0.76, 5.6),
            (ml * 0.90, 4.2),
            (ml + 3.0, 0.9),
        ],
        3.2,
    ));

    let (steel, cyan, grid) = orbital_trim();
    let orbital_steel = meshes.add(steel);
    let reflection = meshes.add(orbital_reflection());
    let glass_mat = materials.add(StandardMaterial {
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let orbital_cyan = meshes.add(cyan);
    let orbital_grid = meshes.add(grid);
    let steel_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.64, 0.72, 0.80),
        metallic: 0.59,
        perceptual_roughness: 0.32,
        ..default()
    });
    let mut ink = |base_color| {
        materials.add(StandardMaterial {
            base_color,
            unlit: true,
            ..default()
        })
    };
    let cyan_mat = ink(Color::srgb(0.34, 0.93, 1.));
    let grid_mat = ink(Color::srgb(0.12, 0.27, 0.36));
    let orange_mat = ink(Color::srgb(1., 0.83, 0.51));
    let ice_mat = ink(Color::srgb(0.81, 1., 1.));
    let amber_core = meshes.add(build_symmetric_hand_mesh(
        &[(18., 3.6), (hl - 17., 3.2), (hl - 10., 0.65)],
        0.7,
    ));
    let mut ice = build_symmetric_hand_mesh(&[(18., 2.6), (ml * 0.76 - 11., 2.6)], 0.7);
    ice.merge(&build_annular_wedge_mesh(10., 13., 0., TAU, 40).translated_by(Vec3::Y * ml * 0.76))
        .expect("minute sight");
    ice.merge(&build_symmetric_hand_mesh(
        &[(ml * 0.76 + 11., 2.5), (ml - 10., 2.), (ml - 7., 0.5)],
        0.7,
    ))
    .expect("minute tip");
    let ice_core = meshes.add(ice);
    let (iron, screws) = build_railway_bezel();
    let railway_iron = meshes.add(iron);
    let railway_brass = meshes.add(screws);
    let (wood, trim, petals) = sakura_inlays();
    let lacquer = meshes.add(wood);
    let lips = meshes.add(trim);
    let shells = meshes.add(petals);
    let wheat = meshes.add(wheat_inlays());
    let pearl_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1., 0.77, 0.76),
        metallic: 0.17,
        perceptual_roughness: 0.29,
        ..default()
    });
    let (walnut, brass, flowers) = build_alpine_inlays();
    let alpine_rim = meshes.add(walnut);
    let alpine_brass = meshes.add(brass);
    let edelweiss = meshes.add(flowers);
    let walnut_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.51, 0.245, 0.117),
        perceptual_roughness: 0.48,
        ..default()
    });
    let enamel_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1., 0.97, 0.82),
        perceptual_roughness: 0.32,
        ..default()
    });
    let alpine_counter = meshes.add(build_bezel_ring_mesh(4., 7.6, 2.8, 24));
    let jade_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.045, 0.37, 0.31),
        metallic: 0.18,
        perceptual_roughness: 0.28,
        ..default()
    });
    let (jade, gold) = build_maya_inlays();
    let maya_jade = meshes.add(jade);
    let maya_gold = meshes.add(gold);
    let maya_trim = meshes.add(build_symmetric_hand_mesh(&maya_blade(hl, 2.3), 2.0));
    let maya_shaft = meshes.add(build_symmetric_hand_mesh(
        &[(14.0, 1.5), (ml * 0.5, 1.1), (ml * 0.91, 0.3)],
        0.8,
    ));

    let (riviera_cer, riviera_brs, riviera_prl) = build_riviera_inlays();
    let riviera_ceramic = meshes.add(riviera_cer);
    let riviera_brass = meshes.add(riviera_brs);
    let riviera_pearl = meshes.add(riviera_prl);
    let riviera_ceramic_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.034, 0.32, 0.49),
        metallic: 0.14,
        perceptual_roughness: 0.24,
        reflectance: 0.52,
        ..default()
    });
    let riviera_pearl_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.71, 0.94, 0.92),
        metallic: 0.16,
        perceptual_roughness: 0.20,
        reflectance: 0.58,
        ..default()
    });

    // Materials & meshes for OakWoodland (Fairy Forest ancient oak cross-section clock).
    let oak_bark_step_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.28, 0.17, 0.09),
        metallic: 0.02,
        perceptual_roughness: 0.84,
        reflectance: 0.10,
        ..default()
    });
    let oak_sapwood_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.72, 0.50),
        metallic: 0.04,
        perceptual_roughness: 0.62,
        reflectance: 0.16,
        ..default()
    });
    let oak_carving_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.57, 0.25),
        metallic: 0.02,
        perceptual_roughness: 0.76,
        reflectance: 0.14,
        ..default()
    });
    let oak_amber_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.98, 0.74, 0.22),
        metallic: 0.26,
        perceptual_roughness: 0.22,
        reflectance: 0.62,
        ..default()
    });
    let oak_cardinal_border_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.22, 0.13, 0.07),
        metallic: 0.04,
        perceptual_roughness: 0.70,
        reflectance: 0.14,
        ..default()
    });
    let oak_firefly_tip_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.92, 0.38),
        metallic: 0.18,
        perceptual_roughness: 0.18,
        reflectance: 0.68,
        ..default()
    });

    let oak_grain = meshes.add(build_oak_grain());
    let oak_carving = meshes.add(build_oak_carving());
    let oak_vignette_mesh = meshes.add(build_radial_gradient_ring_mesh(
        FACE_RADIUS * 0.46,
        FACE_RADIUS * 0.945,
        [0.95, 0.90, 0.76, 0.0],
        [0.54, 0.38, 0.20, 0.20],
        72,
    ));
    let oak_moss_tuft_mesh = meshes.add(Sphere::new(6.5));
    let oak_amber_drop_mesh = meshes.add(Sphere::new(3.6));
    let oak_hour_midrib_mesh = meshes.add(build_symmetric_hand_mesh(
        &[
            (-16.0, 1.4),
            (hl * 0.22, 2.0),
            (hl * 0.72, 1.6),
            (hl * 0.94, 0.5),
        ],
        2.2,
    ));
    let oak_acorn_cap_mesh = meshes.add(build_symmetric_hand_mesh(
        &[
            (ml * 0.66, 4.4),
            (ml * 0.73, 12.6),
            (ml * 0.79, 11.4),
            (ml * 0.82, 4.2),
        ],
        2.6,
    ));

    // Materials & meshes for AquariumPearl (mother-of-pearl & turquoise-brass porthole clock).
    let aqua_porthole_step_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.075, 0.235, 0.27),
        metallic: 0.34,
        perceptual_roughness: 0.36,
        reflectance: 0.48,
        ..default()
    });
    let aqua_pearl_collar_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.82, 0.89, 0.87),
        metallic: 0.18,
        perceptual_roughness: 0.26,
        reflectance: 0.56,
        ..default()
    });
    let aqua_pearl_rivet_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.99, 0.86, 0.63),
        metallic: 0.16,
        perceptual_roughness: 0.18,
        reflectance: 0.66,
        ..default()
    });
    let aqua_cardinal_border_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.06, 0.16, 0.30),
        metallic: 0.12,
        perceptual_roughness: 0.50,
        reflectance: 0.22,
        ..default()
    });
    let aqua_cardinal_gold_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.78, 0.28),
        metallic: 0.38,
        perceptual_roughness: 0.24,
        reflectance: 0.58,
        ..default()
    });
    let aqua_coral_accent_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.42, 0.30),
        metallic: 0.22,
        perceptual_roughness: 0.28,
        reflectance: 0.52,
        ..default()
    });
    let aqua_sheen_ring_mesh = meshes.add(build_radial_gradient_ring_mesh(
        FACE_RADIUS * 0.36,
        FACE_RADIUS * 0.94,
        [0.88, 0.98, 1.0, 0.0],
        [0.36, 0.74, 0.84, 0.16],
        72,
    ));
    let aqua_hour_collar_mesh = meshes.add(build_symmetric_hand_mesh(
        &[(-28.0, 4.2), (0.0, 3.2), (hl * 0.72, 2.4), (hl * 0.88, 1.0)],
        2.4,
    ));
    let aqua_min_stripe_mesh = meshes.add(build_symmetric_hand_mesh(
        &[(-18.0, 1.2), (0.0, 1.6), (ml * 0.82, 1.4), (ml * 0.94, 0.6)],
        2.2,
    ));

    // Materials & meshes for CastleRoyal (forged wrought-iron & royal-gold tower clock).
    let castle_iron_step_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.155, 0.168, 0.18),
        metallic: 0.62,
        perceptual_roughness: 0.42,
        reflectance: 0.50,
        ..default()
    });
    let castle_gold_bevel_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.83, 0.62, 0.31),
        metallic: 0.48,
        perceptual_roughness: 0.39,
        reflectance: 0.60,
        ..default()
    });
    let castle_sapphire_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.09, 0.19, 0.30),
        metallic: 0.20,
        perceptual_roughness: 0.34,
        reflectance: 0.48,
        ..default()
    });
    let castle_stud_base_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.20, 0.27),
        metallic: 0.55,
        perceptual_roughness: 0.40,
        reflectance: 0.44,
        ..default()
    });
    let castle_vignette_ring_mesh = meshes.add(build_radial_gradient_ring_mesh(
        FACE_RADIUS * 0.38,
        FACE_RADIUS * 0.94,
        [0.94, 0.90, 0.82, 0.0],
        [0.52, 0.45, 0.36, 0.16],
        72,
    ));
    let royal_hour_ridge_mesh = meshes.add(build_symmetric_hand_mesh(
        &[
            (-26.0, 2.2),
            (0.0, 3.0),
            (hl * 0.66, 2.2),
            (hl * 0.84, 3.6),
            (hl * 0.94, 0.8),
        ],
        2.6,
    ));
    let royal_minute_trim_mesh = meshes.add(build_symmetric_hand_mesh(
        &[
            (-36.0, 5.2),
            (-20.0, 4.4),
            (0.0, 7.6),
            (ml * 0.72, 5.4),
            (ml * 0.90, 3.2),
            (ml * 1.01, 0.9),
        ],
        3.2,
    ));

    // Materials & meshes for SkyHarborBrass (aviator brass & sky-enamel compass dial).
    let sky_enamel_step_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.052, 0.157, 0.247),
        metallic: 0.28,
        perceptual_roughness: 0.44,
        reflectance: 0.56,
        ..default()
    });
    let sky_brass_bevel_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.86, 0.63, 0.29),
        metallic: 0.52,
        perceptual_roughness: 0.42,
        reflectance: 0.62,
        ..default()
    });
    let sky_compass_navy_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.12, 0.26, 0.48),
        metallic: 0.24,
        perceptual_roughness: 0.32,
        reflectance: 0.50,
        ..default()
    });
    let sky_coral_accent_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.94, 0.42, 0.26),
        metallic: 0.22,
        perceptual_roughness: 0.28,
        reflectance: 0.52,
        ..default()
    });
    let sky_vignette_ring_mesh = meshes.add(build_radial_gradient_ring_mesh(
        FACE_RADIUS * 0.36,
        FACE_RADIUS * 0.94,
        [0.98, 0.97, 0.94, 0.0],
        [0.44, 0.70, 0.92, 0.16],
        72,
    ));
    let aviation_hour_spine_mesh = meshes.add(build_symmetric_hand_mesh(
        &[
            (-22.0, 2.2),
            (0.0, 3.4),
            (hl * 0.30, 5.2),
            (hl * 0.58, 5.6),
            (hl * 0.82, 3.2),
            (hl * 0.94, 0.9),
        ],
        2.6,
    ));
    let aviation_minute_trim_mesh = meshes.add(build_symmetric_hand_mesh(
        &[
            (-36.0, 6.2),
            (-10.0, 11.2),
            (ml * 0.20, 13.8),
            (ml * 0.35, 7.6),
            (ml * 0.86, 6.0),
            (ml * 1.01, 1.2),
        ],
        3.2,
    ));

    // Materials & meshes for FrostCrystal (arctic sapphire, frosted silver & aurora crystal clock).
    let (polar_glass, polar_frost) = build_polar_bezel();
    let polar_glass = meshes.add(polar_glass);
    let polar_frost = meshes.add(polar_frost);
    let frost_sapphire_step_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.065, 0.23, 0.39),
        metallic: 0.38,
        perceptual_roughness: 0.24,
        reflectance: 0.62,
        ..default()
    });
    let frost_silver_bevel_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.85, 0.94, 0.98),
        metallic: 0.58,
        perceptual_roughness: 0.18,
        reflectance: 0.68,
        ..default()
    });
    let frost_aurora_mint_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.30, 0.84, 0.78),
        metallic: 0.32,
        perceptual_roughness: 0.22,
        reflectance: 0.60,
        ..default()
    });
    let frost_star_gold_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.82, 0.34),
        metallic: 0.50,
        perceptual_roughness: 0.22,
        reflectance: 0.62,
        ..default()
    });
    let frost_vignette_ring_mesh = meshes.add(build_radial_gradient_ring_mesh(
        FACE_RADIUS * 0.36,
        FACE_RADIUS * 0.94,
        [0.97, 0.99, 1.0, 0.0],
        [0.36, 0.68, 0.92, 0.18],
        72,
    ));
    let frost_hour_spine_mesh = meshes.add(build_symmetric_hand_mesh(
        &[
            (-24.0, 2.0),
            (0.0, 3.2),
            (hl * 0.56, 2.6),
            (hl * 0.74, 6.2),
            (hl * 0.88, 2.4),
            (hl * 0.96, 0.7),
        ],
        2.6,
    ));
    let frost_minute_trim_mesh = meshes.add(build_symmetric_hand_mesh(
        &[
            (-36.0, 4.6),
            (-10.0, 6.8),
            (ml * 0.30, 6.4),
            (ml * 0.76, 4.8),
            (ml * 0.92, 2.6),
            (ml * 1.01, 0.8),
        ],
        3.2,
    ));

    commands
        .spawn((
            Name::new("ClockRigRoot"),
            ClockRigRoot,
            Transform::default(),
            Visibility::Visible,
            layer.clone(),
        ))
        .with_children(|rig| {
            rig.spawn((
                Name::new("ClockDialGimbal"),
                ClockDialGimbal,
                Transform::default(),
                Visibility::Visible,
                layer.clone(),
            ))
            .with_children(|dial| {
                // Beveled 3D outer bezel.
                dial.spawn((
                    Name::new("ClockBezel"),
                    Mesh3d(bezel_mesh),
                    MeshMaterial3d(handles.bezel.clone()),
                    Transform::from_xyz(0.0, 0.0, -2.0),
                    layer.clone(),
                ));

                for (name, mesh, material) in [
                    ("HarvestOak", lacquer.clone(), handles.bezel.clone()),
                    ("HarvestBrass", lips.clone(), brushed_gold_mat.clone()),
                    ("WheatEars", wheat, brushed_gold_mat.clone()),
                ] {
                    dial.spawn((
                        Name::new(name),
                        DialStyleOrnament(ClockDialStyle::Harvest),
                        Mesh3d(mesh),
                        MeshMaterial3d(material),
                        Transform::IDENTITY,
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                }
                for (name, mesh, material) in [
                    ("SakuraLacquer", lacquer, handles.bezel.clone()),
                    ("SakuraBrass", lips, brushed_gold_mat.clone()),
                    ("ShellBlossoms", shells, pearl_mat),
                ] {
                    dial.spawn((
                        Name::new(name),
                        DialStyleOrnament(ClockDialStyle::Sakura),
                        Mesh3d(mesh),
                        MeshMaterial3d(material),
                        Transform::IDENTITY,
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                }
                for (name, mesh, material) in [
                    ("OrbitalSteel", orbital_steel, steel_mat),
                    ("OrbitalGlass", reflection, glass_mat),
                    ("OrbitalTrack", orbital_cyan, cyan_mat),
                    ("OrbitalGrid", orbital_grid, grid_mat),
                ] {
                    dial.spawn((
                        Name::new(name),
                        DialStyleOrnament(ClockDialStyle::Orbital),
                        Mesh3d(mesh),
                        MeshMaterial3d(material),
                        Transform::IDENTITY,
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                }
                for (name, mesh, material) in [
                    ("StationIron", railway_iron, handles.bezel.clone()),
                    ("StationBrass", railway_brass, brushed_gold_mat.clone()),
                ] {
                    dial.spawn((
                        Name::new(name),
                        DialStyleOrnament(ClockDialStyle::RailwayIron),
                        Mesh3d(mesh),
                        MeshMaterial3d(material),
                        Transform::IDENTITY,
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                }
                for (name, mesh, material) in [
                    ("TurnedWalnut", alpine_rim, walnut_mat),
                    ("AlpineBrass", alpine_brass, brushed_gold_mat.clone()),
                    ("Edelweiss", edelweiss, enamel_mat),
                    (
                        "AlpineRecess",
                        recessed_shadow_mesh.clone(),
                        recessed_shadow_mat.clone(),
                    ),
                ] {
                    dial.spawn((
                        Name::new(name),
                        DialStyleOrnament(ClockDialStyle::AlpineWalnut),
                        Mesh3d(mesh),
                        MeshMaterial3d(material),
                        Transform::IDENTITY,
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                }
                for (name, mesh, material) in [
                    ("RivieraCeramicRim", riviera_ceramic, riviera_ceramic_mat),
                    ("RivieraBrass", riviera_brass, brushed_gold_mat.clone()),
                    ("RivieraSeaStar", riviera_pearl, riviera_pearl_mat),
                    (
                        "RivieraRecess",
                        recessed_shadow_mesh.clone(),
                        recessed_shadow_mat.clone(),
                    ),
                ] {
                    dial.spawn((
                        Name::new(name),
                        DialStyleOrnament(ClockDialStyle::RivieraAzure),
                        Mesh3d(mesh),
                        MeshMaterial3d(material),
                        Transform::IDENTITY,
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                }
                // Each solid material uses a single mesh, including all twelve stepped motifs.
                for (name, mesh, material, z) in [
                    ("MayaJadeMolding", maya_jade, jade_mat, 0.0),
                    ("MayaGoldSuns", maya_gold, brushed_gold_mat.clone(), 0.0),
                    (
                        "MayaLimestone",
                        alabaster_vignette_mesh.clone(),
                        recessed_shadow_mat.clone(),
                        0.2,
                    ),
                    (
                        "MayaRimShade",
                        recessed_shadow_mesh.clone(),
                        recessed_shadow_mat.clone(),
                        0.52,
                    ),
                ] {
                    dial.spawn((
                        Name::new(name),
                        DialStyleOrnament(ClockDialStyle::MayaJade),
                        Mesh3d(mesh),
                        MeshMaterial3d(material),
                        Transform::from_xyz(0.0, 0.0, z),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                }

                for (name, mesh, material) in [
                    ("GoldLotuses", gold_lotus, brushed_gold_mat.clone()),
                    ("TurquoiseFaience", turquoise, faience_mat),
                ] {
                    dial.spawn((
                        Name::new(name),
                        DialStyleOrnament(ClockDialStyle::DesertCarved),
                        Mesh3d(meshes.add(mesh)),
                        MeshMaterial3d(material),
                        Transform::IDENTITY,
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                }

                // DesertCarved multi-stepped bezel: outer stone molding + inner brushed-gold bevel.
                dial.spawn((
                    Name::new("DesertOuterStoneStep"),
                    DialStyleOrnament(ClockDialStyle::DesertCarved),
                    Mesh3d(outer_stone_step_mesh.clone()),
                    MeshMaterial3d(carved_stone_step_mat),
                    Transform::from_xyz(0.0, 0.0, -5.0),
                    Visibility::Hidden,
                    layer.clone(),
                ));
                dial.spawn((
                    Name::new("DesertInnerGoldBevel"),
                    DialStyleOrnament(ClockDialStyle::DesertCarved),
                    Mesh3d(inner_gold_bevel_mesh.clone()),
                    MeshMaterial3d(brushed_gold_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, 3.2),
                    Visibility::Hidden,
                    layer.clone(),
                ));

                // OakWoodland multi-stepped bezel: rough dark-oak outer bark + pale sapwood inner collar.
                dial.spawn((
                    Name::new("OakOuterBarkStep"),
                    DialStyleOrnament(ClockDialStyle::OakWoodland),
                    Mesh3d(outer_stone_step_mesh.clone()),
                    MeshMaterial3d(oak_bark_step_mat),
                    Transform::from_xyz(0.0, 0.0, -5.0),
                    Visibility::Hidden,
                    layer.clone(),
                ));
                dial.spawn((
                    Name::new("OakInnerSapwoodBevel"),
                    DialStyleOrnament(ClockDialStyle::OakWoodland),
                    Mesh3d(inner_gold_bevel_mesh.clone()),
                    MeshMaterial3d(oak_sapwood_mat),
                    Transform::from_xyz(0.0, 0.0, 3.2),
                    Visibility::Hidden,
                    layer.clone(),
                ));

                // AquariumPearl multi-stepped porthole bezel: sea-glass turquoise brass + pearlescent collar.
                dial.spawn((
                    Name::new("AquaOuterPortholeStep"),
                    DialStyleOrnament(ClockDialStyle::AquariumPearl),
                    Mesh3d(outer_stone_step_mesh.clone()),
                    MeshMaterial3d(aqua_porthole_step_mat),
                    Transform::from_xyz(0.0, 0.0, -5.0),
                    Visibility::Hidden,
                    layer.clone(),
                ));
                dial.spawn((
                    Name::new("AquaInnerPearlCollar"),
                    DialStyleOrnament(ClockDialStyle::AquariumPearl),
                    Mesh3d(inner_gold_bevel_mesh.clone()),
                    MeshMaterial3d(aqua_pearl_collar_mat),
                    Transform::from_xyz(0.0, 0.0, 3.2),
                    Visibility::Hidden,
                    layer.clone(),
                ));

                // CastleRoyal multi-stepped wrought-iron bezel with gilded inner chamfer.
                dial.spawn((
                    Name::new("CastleOuterIronStep"),
                    DialStyleOrnament(ClockDialStyle::CastleRoyal),
                    Mesh3d(outer_stone_step_mesh.clone()),
                    MeshMaterial3d(castle_iron_step_mat),
                    Transform::from_xyz(0.0, 0.0, -5.0),
                    Visibility::Hidden,
                    layer.clone(),
                ));
                dial.spawn((
                    Name::new("CastleInnerGoldBevel"),
                    DialStyleOrnament(ClockDialStyle::CastleRoyal),
                    Mesh3d(inner_gold_bevel_mesh.clone()),
                    MeshMaterial3d(castle_gold_bevel_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, 3.2),
                    Visibility::Hidden,
                    layer.clone(),
                ));

                // SkyHarborBrass multi-stepped aviator compass bezel: navy enamel rim + brass chamfer.
                dial.spawn((
                    Name::new("SkyHarborOuterEnamelStep"),
                    DialStyleOrnament(ClockDialStyle::SkyHarborBrass),
                    Mesh3d(outer_stone_step_mesh.clone()),
                    MeshMaterial3d(sky_enamel_step_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, -5.0),
                    Visibility::Hidden,
                    layer.clone(),
                ));
                dial.spawn((
                    Name::new("SkyHarborInnerBrassBevel"),
                    DialStyleOrnament(ClockDialStyle::SkyHarborBrass),
                    Mesh3d(inner_gold_bevel_mesh.clone()),
                    MeshMaterial3d(sky_brass_bevel_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, 3.2),
                    Visibility::Hidden,
                    layer.clone(),
                ));

                for (name, mesh, material) in [
                    ("PolarGlass", polar_glass, frost_sapphire_step_mat.clone()),
                    ("PolarFrost", polar_frost, frost_silver_bevel_mat.clone()),
                ] {
                    dial.spawn((
                        Name::new(name),
                        DialStyleOrnament(ClockDialStyle::FrostCrystal),
                        Mesh3d(mesh),
                        MeshMaterial3d(material),
                        Transform::IDENTITY,
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                }

                // 12 bezel ornaments placed strictly midway between minute numerals.
                for idx in 0..12_u8 {
                    let angle_cw = tick_angle_cw_rad(idx, 12) + std::f64::consts::TAU / 24.0;
                    let (ux, uy) = HandAngles::cw_to_unit_vec2(angle_cw);
                    let r = FACE_RADIUS * 1.052;
                    let rot = Quat::from_rotation_z(HandAngles::cw_to_z_rotation(angle_cw));
                    // AquariumPearl: brass-ringed mother-of-pearl porthole rivets between minute numerals.
                    dial.spawn((
                        DialStyleOrnament(ClockDialStyle::AquariumPearl),
                        Mesh3d(oak_moss_tuft_mesh.clone()),
                        MeshMaterial3d(aqua_cardinal_gold_mat.clone()),
                        Transform::from_xyz(ux * r, uy * r, 11.4)
                            .with_scale(Vec3::new(0.86, 0.86, 0.42)),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    dial.spawn((
                        DialStyleOrnament(ClockDialStyle::AquariumPearl),
                        Mesh3d(oak_amber_drop_mesh.clone()),
                        MeshMaterial3d(aqua_pearl_rivet_mat.clone()),
                        Transform::from_xyz(ux * r, uy * r, 13.0)
                            .with_scale(Vec3::new(1.05, 1.05, 0.62)),
                        Visibility::Hidden,
                        layer.clone(),
                    ));

                    // CastleRoyal: forged wrought-iron base + polished brass heraldic studs.
                    dial.spawn((
                        DialStyleOrnament(ClockDialStyle::CastleRoyal),
                        Mesh3d(chevron_relief_mesh.clone()),
                        MeshMaterial3d(castle_stud_base_mat.clone()),
                        Transform::from_xyz(ux * r, uy * r, 11.4).with_rotation(rot),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    dial.spawn((
                        DialStyleOrnament(ClockDialStyle::CastleRoyal),
                        Mesh3d(gold_stud_mesh.clone()),
                        MeshMaterial3d(castle_gold_bevel_mat.clone()),
                        Transform::from_xyz(ux * r, uy * r, 12.9)
                            .with_scale(Vec3::new(1.08, 1.08, 0.62)),
                        Visibility::Hidden,
                        layer.clone(),
                    ));

                    // SkyHarborBrass: sky-enamel grommet + gleaming aviator brass rivet studs.
                    dial.spawn((
                        DialStyleOrnament(ClockDialStyle::SkyHarborBrass),
                        Mesh3d(oak_moss_tuft_mesh.clone()),
                        MeshMaterial3d(sky_enamel_step_mat.clone()),
                        Transform::from_xyz(ux * r, uy * r, 11.4)
                            .with_scale(Vec3::new(0.88, 0.88, 0.44)),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    dial.spawn((
                        DialStyleOrnament(ClockDialStyle::SkyHarborBrass),
                        Mesh3d(gold_stud_mesh.clone()),
                        MeshMaterial3d(sky_brass_bevel_mat.clone()),
                        Transform::from_xyz(ux * r, uy * r, 12.9)
                            .with_scale(Vec3::new(1.06, 1.06, 0.64)),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                }

                // Clock face cylinder rotated so its circular face lies in XY plane facing +Z.
                dial.spawn((
                    Name::new("ClockFaceDisc"),
                    Mesh3d(face_mesh),
                    MeshMaterial3d(handles.face.clone()),
                    Transform::from_xyz(0.0, 0.0, -7.0)
                        .with_rotation(Quat::from_rotation_x(FRAC_PI_2)),
                    layer.clone(),
                ));

                // DesertCarved subtle alabaster vignette + recessed inner bezel shadow ring.
                dial.spawn((
                    Name::new("DesertAlabasterVignette"),
                    DialStyleOrnament(ClockDialStyle::DesertCarved),
                    Mesh3d(alabaster_vignette_mesh),
                    MeshMaterial3d(recessed_shadow_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.18),
                    Visibility::Hidden,
                    layer.clone(),
                ));
                dial.spawn((
                    Name::new("DesertAlabasterGrain"),
                    DialStyleOrnament(ClockDialStyle::DesertCarved),
                    Mesh3d(alabaster_grain_ring_mesh),
                    MeshMaterial3d(recessed_shadow_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.24),
                    Visibility::Hidden,
                    layer.clone(),
                ));
                dial.spawn((
                    Name::new("DesertInnerBezelShadow"),
                    DialStyleOrnament(ClockDialStyle::DesertCarved),
                    Mesh3d(recessed_shadow_mesh.clone()),
                    MeshMaterial3d(recessed_shadow_mat.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.52),
                    Visibility::Hidden,
                    layer.clone(),
                ));

                dial.spawn((
                    Name::new("OakCarving"),
                    DialStyleOrnament(ClockDialStyle::OakWoodland),
                    Mesh3d(oak_carving),
                    MeshMaterial3d(oak_carving_mat),
                    Transform::default(),
                    Visibility::Hidden,
                    layer.clone(),
                ));

                // Fine growth rings, warm oak vignette and recessed rim shadow.
                for (name, ring_mesh, z_off) in [
                    ("OakGrowthRings", oak_grain, 0.16_f32),
                    ("OakVignette", oak_vignette_mesh, 0.30),
                    ("OakInnerBezelShadow", recessed_shadow_mesh.clone(), 0.52),
                ] {
                    dial.spawn((
                        Name::new(name),
                        DialStyleOrnament(ClockDialStyle::OakWoodland),
                        Mesh3d(ring_mesh),
                        MeshMaterial3d(recessed_shadow_mat.clone()),
                        Transform::from_xyz(0.0, 0.0, z_off),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                }

                // AquariumPearl pearlescent ocean sheen + recessed inner porthole shadow ring.
                for (name, ring_mesh, z_off) in [
                    ("AquaPearlSheen", aqua_sheen_ring_mesh, 0.22_f32),
                    ("AquaInnerBezelShadow", recessed_shadow_mesh.clone(), 0.52),
                ] {
                    dial.spawn((
                        Name::new(name),
                        DialStyleOrnament(ClockDialStyle::AquariumPearl),
                        Mesh3d(ring_mesh),
                        MeshMaterial3d(recessed_shadow_mat.clone()),
                        Transform::from_xyz(0.0, 0.0, z_off),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                }

                // CastleRoyal warm parchment vignette + recessed wrought-iron rim shadow ring.
                for (name, ring_mesh, z_off) in [
                    (
                        "CastleParchmentVignette",
                        castle_vignette_ring_mesh,
                        0.22_f32,
                    ),
                    ("CastleInnerBezelShadow", recessed_shadow_mesh.clone(), 0.52),
                ] {
                    dial.spawn((
                        Name::new(name),
                        DialStyleOrnament(ClockDialStyle::CastleRoyal),
                        Mesh3d(ring_mesh),
                        MeshMaterial3d(recessed_shadow_mat.clone()),
                        Transform::from_xyz(0.0, 0.0, z_off),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                }

                // SkyHarborBrass airy sky-porcelain vignette + recessed brass rim shadow ring.
                for (name, ring_mesh, z_off) in [
                    ("SkyHarborSkyVignette", sky_vignette_ring_mesh, 0.22_f32),
                    (
                        "SkyHarborInnerBezelShadow",
                        recessed_shadow_mesh.clone(),
                        0.52,
                    ),
                ] {
                    dial.spawn((
                        Name::new(name),
                        DialStyleOrnament(ClockDialStyle::SkyHarborBrass),
                        Mesh3d(ring_mesh),
                        MeshMaterial3d(recessed_shadow_mat.clone()),
                        Transform::from_xyz(0.0, 0.0, z_off),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                }

                // FrostCrystal icy frost vignette + recessed sapphire rim shadow ring.
                for (name, ring_mesh, z_off) in [
                    ("FrostCrystalVignette", frost_vignette_ring_mesh, 0.22_f32),
                    ("FrostInnerBezelShadow", recessed_shadow_mesh, 0.52),
                ] {
                    dial.spawn((
                        Name::new(name),
                        DialStyleOrnament(ClockDialStyle::FrostCrystal),
                        Mesh3d(ring_mesh),
                        MeshMaterial3d(recessed_shadow_mat.clone()),
                        Transform::from_xyz(0.0, 0.0, z_off),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                }

                // Decorative subtle inner track ring.
                dial.spawn((
                    Name::new("ClockInnerRing"),
                    Mesh3d(inner_ring_mesh),
                    MeshMaterial3d(handles.inner_ring.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.4),
                    layer.clone(),
                ));

                // Hour sector visual hint (30-degree wedge rotated to active hour).
                dial.spawn((
                    Name::new("HourSectorOverlay"),
                    HourSectorOverlay,
                    Mesh3d(hour_sector_mesh),
                    MeshMaterial3d(handles.hour_sector.clone()),
                    Transform::from_xyz(0.0, 0.0, 1.5),
                    Visibility::Visible,
                    layer.clone(),
                ));

                // Minute arc visual hint (00 -> current minute).
                dial.spawn((
                    Name::new("MinuteArcOverlay"),
                    MinuteArcOverlay,
                    Mesh3d(handles.minute_arc_mesh.clone()),
                    MeshMaterial3d(handles.minute_arc.clone()),
                    Transform::from_xyz(0.0, 0.0, 2.0),
                    Visibility::Visible,
                    layer.clone(),
                ));

                // Dynamic spin glint accent ring around bezel (visible during spin).
                dial.spawn((
                    Name::new("SpinGlintRing"),
                    SpinGlintRing,
                    Mesh3d(spin_glint_mesh),
                    MeshMaterial3d(handles.spin_glint.clone()),
                    Transform::from_xyz(0.0, 0.0, 14.0),
                    Visibility::Hidden,
                    layer.clone(),
                ));

                // 60 raised 3D tick marks (12 major + 48 minor).
                for i in 0..60_u8 {
                    let is_major = i.is_multiple_of(5);
                    let angle_cw = tick_angle_cw_rad(i, 60);
                    let (ux, uy) = HandAngles::cw_to_unit_vec2(angle_cw);
                    let r = if is_major {
                        FACE_RADIUS * 0.895
                    } else {
                        FACE_RADIUS * 0.915
                    };
                    let rot = Quat::from_rotation_z(HandAngles::cw_to_z_rotation(angle_cw));
                    dial.spawn((
                        ClockTickMark { is_major },
                        Mesh3d(if is_major {
                            major_tick_mesh.clone()
                        } else {
                            minor_tick_mesh.clone()
                        }),
                        MeshMaterial3d(if is_major {
                            handles.major_tick.clone()
                        } else {
                            handles.minor_tick.clone()
                        }),
                        Transform::from_xyz(ux * r, uy * r, 3.0).with_rotation(rot),
                        Visibility::Visible,
                        layer.clone(),
                    ));

                    // Raised cardinal inlays at 12, 3, 6, 9 for DesertCarved, OakWoodland & AquariumPearl.
                    if i.is_multiple_of(15) {
                        dial.spawn((
                            DialStyleOrnament(ClockDialStyle::DesertCarved),
                            Mesh3d(cardinal_frame_mesh.clone()),
                            MeshMaterial3d(cardinal_border_mat.clone()),
                            Transform::from_xyz(
                                ux * (FACE_RADIUS * 0.886),
                                uy * (FACE_RADIUS * 0.886),
                                3.3,
                            )
                            .with_rotation(rot),
                            Visibility::Hidden,
                            layer.clone(),
                        ));
                        dial.spawn((
                            DialStyleOrnament(ClockDialStyle::DesertCarved),
                            Mesh3d(cardinal_gold_mesh.clone()),
                            MeshMaterial3d(brushed_gold_mat.clone()),
                            Transform::from_xyz(
                                ux * (FACE_RADIUS * 0.886),
                                uy * (FACE_RADIUS * 0.886),
                                4.0,
                            )
                            .with_rotation(rot),
                            Visibility::Hidden,
                            layer.clone(),
                        ));

                        dial.spawn((
                            DialStyleOrnament(ClockDialStyle::OakWoodland),
                            Mesh3d(cardinal_frame_mesh.clone()),
                            MeshMaterial3d(oak_cardinal_border_mat.clone()),
                            Transform::from_xyz(
                                ux * (FACE_RADIUS * 0.886),
                                uy * (FACE_RADIUS * 0.886),
                                3.3,
                            )
                            .with_rotation(rot),
                            Visibility::Hidden,
                            layer.clone(),
                        ));
                        dial.spawn((
                            DialStyleOrnament(ClockDialStyle::OakWoodland),
                            Mesh3d(cardinal_gold_mesh.clone()),
                            MeshMaterial3d(oak_amber_mat.clone()),
                            Transform::from_xyz(
                                ux * (FACE_RADIUS * 0.886),
                                uy * (FACE_RADIUS * 0.886),
                                4.0,
                            )
                            .with_rotation(rot),
                            Visibility::Hidden,
                            layer.clone(),
                        ));

                        dial.spawn((
                            DialStyleOrnament(ClockDialStyle::AquariumPearl),
                            Mesh3d(cardinal_frame_mesh.clone()),
                            MeshMaterial3d(aqua_cardinal_border_mat.clone()),
                            Transform::from_xyz(
                                ux * (FACE_RADIUS * 0.886),
                                uy * (FACE_RADIUS * 0.886),
                                3.3,
                            )
                            .with_rotation(rot),
                            Visibility::Hidden,
                            layer.clone(),
                        ));
                        dial.spawn((
                            DialStyleOrnament(ClockDialStyle::AquariumPearl),
                            Mesh3d(cardinal_gold_mesh.clone()),
                            MeshMaterial3d(aqua_cardinal_gold_mat.clone()),
                            Transform::from_xyz(
                                ux * (FACE_RADIUS * 0.886),
                                uy * (FACE_RADIUS * 0.886),
                                4.0,
                            )
                            .with_rotation(rot),
                            Visibility::Hidden,
                            layer.clone(),
                        ));

                        dial.spawn((
                            DialStyleOrnament(ClockDialStyle::CastleRoyal),
                            Mesh3d(cardinal_frame_mesh.clone()),
                            MeshMaterial3d(castle_sapphire_mat.clone()),
                            Transform::from_xyz(
                                ux * (FACE_RADIUS * 0.886),
                                uy * (FACE_RADIUS * 0.886),
                                3.3,
                            )
                            .with_rotation(rot),
                            Visibility::Hidden,
                            layer.clone(),
                        ));
                        dial.spawn((
                            DialStyleOrnament(ClockDialStyle::CastleRoyal),
                            Mesh3d(cardinal_gold_mesh.clone()),
                            MeshMaterial3d(castle_gold_bevel_mat.clone()),
                            Transform::from_xyz(
                                ux * (FACE_RADIUS * 0.886),
                                uy * (FACE_RADIUS * 0.886),
                                4.0,
                            )
                            .with_rotation(rot),
                            Visibility::Hidden,
                            layer.clone(),
                        ));

                        dial.spawn((
                            DialStyleOrnament(ClockDialStyle::SkyHarborBrass),
                            Mesh3d(cardinal_frame_mesh.clone()),
                            MeshMaterial3d(sky_compass_navy_mat.clone()),
                            Transform::from_xyz(
                                ux * (FACE_RADIUS * 0.886),
                                uy * (FACE_RADIUS * 0.886),
                                3.3,
                            )
                            .with_rotation(rot),
                            Visibility::Hidden,
                            layer.clone(),
                        ));
                        dial.spawn((
                            DialStyleOrnament(ClockDialStyle::SkyHarborBrass),
                            Mesh3d(cardinal_gold_mesh.clone()),
                            MeshMaterial3d(sky_brass_bevel_mat.clone()),
                            Transform::from_xyz(
                                ux * (FACE_RADIUS * 0.886),
                                uy * (FACE_RADIUS * 0.886),
                                4.0,
                            )
                            .with_rotation(rot),
                            Visibility::Hidden,
                            layer.clone(),
                        ));

                        dial.spawn((
                            DialStyleOrnament(ClockDialStyle::FrostCrystal),
                            Mesh3d(cardinal_frame_mesh.clone()),
                            MeshMaterial3d(frost_sapphire_step_mat.clone()),
                            Transform::from_xyz(
                                ux * (FACE_RADIUS * 0.886),
                                uy * (FACE_RADIUS * 0.886),
                                3.3,
                            )
                            .with_rotation(rot),
                            Visibility::Hidden,
                            layer.clone(),
                        ));
                        dial.spawn((
                            DialStyleOrnament(ClockDialStyle::FrostCrystal),
                            Mesh3d(cardinal_gold_mesh.clone()),
                            MeshMaterial3d(frost_aurora_mint_mat.clone()),
                            Transform::from_xyz(
                                ux * (FACE_RADIUS * 0.886),
                                uy * (FACE_RADIUS * 0.886),
                                4.0,
                            )
                            .with_rotation(rot),
                            Visibility::Hidden,
                            layer.clone(),
                        ));
                    }
                }

                // Smooth procedural SDF hour numerals (1..=12, 2 triangles each!) + Gaussian-soft drop shadows.
                for h in 1..=12_u8 {
                    let slot = h % 12;
                    let angle_cw = tick_angle_cw_rad(slot, 12);
                    let (ux, uy) = HandAngles::cw_to_unit_vec2(angle_cw);
                    let r = FACE_RADIUS * 0.705;
                    let idx = (h - 1) as u32;
                    let col = idx % hour_atlas.cols;
                    let row = idx / hour_atlas.cols;
                    let quad = meshes.add(build_atlas_quad_mesh(
                        62.5,
                        50.0,
                        col,
                        row,
                        hour_atlas.cols,
                        hour_atlas.rows,
                        hour_atlas.cell_w,
                        hour_atlas.cell_h,
                    ));
                    dial.spawn((
                        ClockHourNumeralShadow(h),
                        Mesh3d(quad.clone()),
                        MeshMaterial3d(hour_shadow_mat.clone()),
                        Transform::from_xyz(ux * r + 2.2, uy * r - 2.6, 3.6),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    dial.spawn((
                        ClockHourNumeral(h),
                        Mesh3d(quad),
                        MeshMaterial3d(handles.hour_numeral.clone()),
                        Transform::from_xyz(ux * r, uy * r, 4.2),
                        Visibility::Visible,
                        layer.clone(),
                    ));
                }

                // Smooth procedural SDF minute numerals (00, 05, ..., 55) + soft drop shadows on bezel crest.
                for idx in 0..12_u8 {
                    let minute_val = idx * 5;
                    let angle_cw = tick_angle_cw_rad(idx, 12);
                    let (ux, uy) = HandAngles::cw_to_unit_vec2(angle_cw);
                    let r = FACE_RADIUS * 1.052;
                    let col = (idx as u32) % min_atlas.cols;
                    let row = (idx as u32) / min_atlas.cols;
                    let quad = meshes.add(build_atlas_quad_mesh(
                        27.0,
                        21.6,
                        col,
                        row,
                        min_atlas.cols,
                        min_atlas.rows,
                        min_atlas.cell_w,
                        min_atlas.cell_h,
                    ));
                    dial.spawn((
                        ClockMinuteNumeralShadow(minute_val),
                        Mesh3d(quad.clone()),
                        MeshMaterial3d(minute_shadow_mat.clone()),
                        Transform::from_xyz(ux * r + 1.3, uy * r - 1.6, 13.0),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    dial.spawn((
                        ClockMinuteNumeral(minute_val),
                        Mesh3d(quad),
                        MeshMaterial3d(handles.minute_numeral.clone()),
                        Transform::from_xyz(ux * r, uy * r, 13.6),
                        Visibility::Visible,
                        layer.clone(),
                    ));
                }

                // Dynamic soft-feathered projected hand shadows resting cleanly on the dial plane.
                dial.spawn((
                    Name::new("HourHandShadow"),
                    HourHandShadowEntity,
                    Mesh3d(style_meshes.classic.hour_shadow.clone()),
                    MeshMaterial3d(drop_shadow_mat.clone()),
                    Transform::from_xyz(4.0, -5.0, 5.2),
                    layer.clone(),
                ));
                dial.spawn((
                    Name::new("MinuteHandShadow"),
                    MinuteHandShadowEntity,
                    Mesh3d(style_meshes.classic.minute_shadow.clone()),
                    MeshMaterial3d(drop_shadow_mat.clone()),
                    Transform::from_xyz(5.0, -6.0, 5.5),
                    layer.clone(),
                ));
                dial.spawn((
                    Name::new("SecondHandShadow"),
                    SecondHandShadowEntity,
                    Mesh3d(second_hand_shadow_mesh),
                    MeshMaterial3d(drop_shadow_mat),
                    Transform::from_xyz(5.5, -6.5, 5.8),
                    Visibility::Hidden,
                    layer.clone(),
                ));

                // 3D Extruded Hands with clean layered Z depths so they never z-fight.
                dial.spawn((
                    Name::new("HourHand"),
                    HourHandEntity,
                    Mesh3d(hour_hand_mesh),
                    MeshMaterial3d(handles.hour_hand.clone()),
                    Transform::from_xyz(0.0, 0.0, 10.0),
                    layer.clone(),
                ))
                .with_children(|hr_hand| {
                    hr_hand.spawn((
                        Name::new("OrbitalHrCore"),
                        HandStyleOrnament {
                            style: ClockHandStyle::Spaceport,
                            requires_second_hand: false,
                        },
                        Mesh3d(amber_core),
                        MeshMaterial3d(orange_mat),
                        Transform::from_xyz(0., 0., 3.4),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    hr_hand.spawn((
                        Name::new("MayaBladeTrim"),
                        HandStyleOrnament {
                            style: ClockHandStyle::Maya,
                            requires_second_hand: false,
                        },
                        Mesh3d(maya_trim),
                        MeshMaterial3d(brushed_gold_mat.clone()),
                        Transform::from_xyz(0.0, 0.0, -1.7),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    // Golden central leaf vein on ClockHandStyle::OakLeaf hour hand.
                    hr_hand.spawn((
                        Name::new("OakHourMidrib"),
                        HandStyleOrnament {
                            style: ClockHandStyle::OakLeaf,
                            requires_second_hand: false,
                        },
                        Mesh3d(oak_hour_midrib_mesh),
                        MeshMaterial3d(oak_amber_mat.clone()),
                        Transform::from_xyz(0.0, 0.0, 3.0),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    // Sea-gold nautical anchor-collar stripe on ClockHandStyle::Nautical hour hand.
                    hr_hand.spawn((
                        Name::new("NauticalHourGoldCollar"),
                        HandStyleOrnament {
                            style: ClockHandStyle::Nautical,
                            requires_second_hand: false,
                        },
                        Mesh3d(aqua_hour_collar_mesh),
                        MeshMaterial3d(aqua_cardinal_gold_mat),
                        Transform::from_xyz(0.0, 0.0, 3.2),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    // Gilded royal scepter ridge on ClockHandStyle::Royal hour hand.
                    hr_hand.spawn((
                        Name::new("RoyalHourGoldRidge"),
                        HandStyleOrnament {
                            style: ClockHandStyle::Royal,
                            requires_second_hand: false,
                        },
                        Mesh3d(royal_hour_ridge_mesh),
                        MeshMaterial3d(castle_gold_bevel_mat.clone()),
                        Transform::from_xyz(0.0, 0.0, 3.2),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    // Polished brass propeller spine on ClockHandStyle::Aviation hour hand.
                    hr_hand.spawn((
                        Name::new("AviationHourBrassSpine"),
                        HandStyleOrnament {
                            style: ClockHandStyle::Aviation,
                            requires_second_hand: false,
                        },
                        Mesh3d(aviation_hour_spine_mesh),
                        MeshMaterial3d(sky_brass_bevel_mat.clone()),
                        Transform::from_xyz(0.0, 0.0, 3.2),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    // Frosted silver crystal ridge on ClockHandStyle::FrostCrystal hour hand.
                    hr_hand.spawn((
                        Name::new("FrostHourCrystalSpine"),
                        HandStyleOrnament {
                            style: ClockHandStyle::FrostCrystal,
                            requires_second_hand: false,
                        },
                        Mesh3d(frost_hour_spine_mesh),
                        MeshMaterial3d(frost_silver_bevel_mat.clone()),
                        Transform::from_xyz(0.0, 0.0, 3.2),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                });

                dial.spawn((
                    Name::new("MinuteHand"),
                    MinuteHandEntity,
                    Mesh3d(minute_hand_mesh),
                    MeshMaterial3d(handles.minute_hand.clone()),
                    Transform::from_xyz(0.0, 0.0, 16.0),
                    layer.clone(),
                ))
                .with_children(|min_hand| {
                    min_hand.spawn((
                        Name::new("OrbitalMinCore"),
                        HandStyleOrnament {
                            style: ClockHandStyle::Spaceport,
                            requires_second_hand: false,
                        },
                        Mesh3d(ice_core),
                        MeshMaterial3d(ice_mat),
                        Transform::from_xyz(0., 0., 2.9),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    min_hand.spawn((
                        Name::new("MayaFeatherShaft"),
                        HandStyleOrnament {
                            style: ClockHandStyle::Maya,
                            requires_second_hand: false,
                        },
                        Mesh3d(maya_shaft),
                        MeshMaterial3d(brushed_gold_mat.clone()),
                        Transform::from_xyz(0.0, 0.0, 2.7),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    // Thin brushed-gold trim behind the lapis minute hand for ClockHandStyle::Desert.
                    min_hand.spawn((
                        Name::new("DesertMinuteHandTrim"),
                        HandStyleOrnament {
                            style: ClockHandStyle::Desert,
                            requires_second_hand: false,
                        },
                        Mesh3d(desert_minute_trim_mesh),
                        MeshMaterial3d(brushed_gold_mat.clone()),
                        Transform::from_xyz(0.0, 0.0, -1.6),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    // Sculpted golden acorn cap accent for ClockHandStyle::OakLeaf minute hand.
                    min_hand.spawn((
                        Name::new("OakMinuteAcornCap"),
                        HandStyleOrnament {
                            style: ClockHandStyle::OakLeaf,
                            requires_second_hand: false,
                        },
                        Mesh3d(oak_acorn_cap_mesh),
                        MeshMaterial3d(oak_amber_mat),
                        Transform::from_xyz(0.0, 0.0, 2.4),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    // Bright coral-gold center stripe for ClockHandStyle::Nautical minute hand.
                    min_hand.spawn((
                        Name::new("NauticalMinuteCoralStripe"),
                        HandStyleOrnament {
                            style: ClockHandStyle::Nautical,
                            requires_second_hand: false,
                        },
                        Mesh3d(aqua_min_stripe_mesh),
                        MeshMaterial3d(aqua_coral_accent_mat),
                        Transform::from_xyz(0.0, 0.0, 2.6),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    // Fine royal-gold trim behind the sapphire minute blade for ClockHandStyle::Royal.
                    min_hand.spawn((
                        Name::new("RoyalMinuteGoldTrim"),
                        HandStyleOrnament {
                            style: ClockHandStyle::Royal,
                            requires_second_hand: false,
                        },
                        Mesh3d(royal_minute_trim_mesh),
                        MeshMaterial3d(castle_gold_bevel_mat.clone()),
                        Transform::from_xyz(0.0, 0.0, -1.6),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    // Gleaming brass swept-wing outline behind ClockHandStyle::Aviation minute hand.
                    min_hand.spawn((
                        Name::new("AviationMinuteBrassTrim"),
                        HandStyleOrnament {
                            style: ClockHandStyle::Aviation,
                            requires_second_hand: false,
                        },
                        Mesh3d(aviation_minute_trim_mesh),
                        MeshMaterial3d(sky_brass_bevel_mat),
                        Transform::from_xyz(0.0, 0.0, -1.6),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    // Frosted silver crystal trim behind ClockHandStyle::FrostCrystal minute icicle.
                    min_hand.spawn((
                        Name::new("FrostMinuteSilverTrim"),
                        HandStyleOrnament {
                            style: ClockHandStyle::FrostCrystal,
                            requires_second_hand: false,
                        },
                        Mesh3d(frost_minute_trim_mesh),
                        MeshMaterial3d(frost_silver_bevel_mat),
                        Transform::from_xyz(0.0, 0.0, -1.6),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                });

                dial.spawn((
                    Name::new("SecondHand"),
                    SecondHandEntity,
                    Mesh3d(second_hand_mesh),
                    MeshMaterial3d(handles.second_hand.clone()),
                    Transform::from_xyz(0.0, 0.0, 21.5),
                    Visibility::Hidden,
                    layer.clone(),
                ))
                .with_children(|sec_hand| {
                    sec_hand.spawn((
                        Name::new("AlpineCounterweight"),
                        HandStyleOrnament {
                            style: ClockHandStyle::Alpine,
                            requires_second_hand: true,
                        },
                        Mesh3d(alpine_counter),
                        MeshMaterial3d(brushed_gold_mat.clone()),
                        Transform::from_xyz(0., -FACE_RADIUS * 0.17, 2.),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    sec_hand.spawn((
                        Name::new("MayaGoldCounterweight"),
                        HandStyleOrnament {
                            style: ClockHandStyle::Maya,
                            requires_second_hand: true,
                        },
                        Mesh3d(second_tip_mesh.clone()),
                        MeshMaterial3d(brushed_gold_mat.clone()),
                        Transform::from_xyz(0.0, -FACE_RADIUS * 0.18, 0.0),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    // Miniature copper/terracotta sphere tip for ClockHandStyle::Desert.
                    sec_hand.spawn((
                        Name::new("DesertSecondHandTip"),
                        HandStyleOrnament {
                            style: ClockHandStyle::Desert,
                            requires_second_hand: true,
                        },
                        Mesh3d(second_tip_mesh.clone()),
                        MeshMaterial3d(second_tip_mat),
                        Transform::from_xyz(0.0, FACE_RADIUS * 0.84, 0.4),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    // Glowing golden firefly tip for ClockHandStyle::OakLeaf.
                    sec_hand.spawn((
                        Name::new("OakSecondFireflyTip"),
                        HandStyleOrnament {
                            style: ClockHandStyle::OakLeaf,
                            requires_second_hand: true,
                        },
                        Mesh3d(second_tip_mesh.clone()),
                        MeshMaterial3d(oak_firefly_tip_mat),
                        Transform::from_xyz(0.0, FACE_RADIUS * 0.84, 0.4),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    // Gleaming pearl tip for ClockHandStyle::Nautical second hand.
                    sec_hand.spawn((
                        Name::new("NauticalSecondPearlTip"),
                        HandStyleOrnament {
                            style: ClockHandStyle::Nautical,
                            requires_second_hand: true,
                        },
                        Mesh3d(second_tip_mesh.clone()),
                        MeshMaterial3d(aqua_pearl_rivet_mat),
                        Transform::from_xyz(0.0, FACE_RADIUS * 0.84, 0.4),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    // Polished gold orb tip for ClockHandStyle::Royal second hand.
                    sec_hand.spawn((
                        Name::new("RoyalSecondGoldTip"),
                        HandStyleOrnament {
                            style: ClockHandStyle::Royal,
                            requires_second_hand: true,
                        },
                        Mesh3d(second_tip_mesh.clone()),
                        MeshMaterial3d(castle_gold_bevel_mat),
                        Transform::from_xyz(0.0, FACE_RADIUS * 0.84, 0.4),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    // Warm coral balloon-orb tip for ClockHandStyle::Aviation second hand.
                    sec_hand.spawn((
                        Name::new("AviationSecondCoralTip"),
                        HandStyleOrnament {
                            style: ClockHandStyle::Aviation,
                            requires_second_hand: true,
                        },
                        Mesh3d(second_tip_mesh.clone()),
                        MeshMaterial3d(sky_coral_accent_mat),
                        Transform::from_xyz(0.0, FACE_RADIUS * 0.84, 0.4)
                            .with_scale(Vec3::new(1.12, 1.32, 1.0)),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                    // Festive polar-star golden tip for ClockHandStyle::FrostCrystal second hand.
                    sec_hand.spawn((
                        Name::new("FrostSecondGoldStarTip"),
                        HandStyleOrnament {
                            style: ClockHandStyle::FrostCrystal,
                            requires_second_hand: true,
                        },
                        Mesh3d(second_tip_mesh),
                        MeshMaterial3d(frost_star_gold_mat),
                        Transform::from_xyz(0.0, FACE_RADIUS * 0.84, 0.4)
                            .with_scale(Vec3::new(1.18, 1.18, 1.0)),
                        Visibility::Hidden,
                        layer.clone(),
                    ));
                });

                // Metallic center cap covering pivot cleanly.
                dial.spawn((
                    Name::new("CenterCap"),
                    Mesh3d(cap_mesh),
                    MeshMaterial3d(handles.center_cap.clone()),
                    Transform::from_xyz(0.0, 0.0, 23.2).with_scale(Vec3::new(1.0, 1.0, 0.58)),
                    layer.clone(),
                ));
            });
        });

    commands.insert_resource(style_meshes);
    commands.insert_resource(handles);
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sync_clock_theme_and_difficulty(
    theme: Res<ClockTheme>,
    extras: Res<ClockVisualExtras>,
    difficulty: Res<ActiveDifficulty>,
    handles: Res<ClockMaterialHandles>,
    hand_styles: Res<ClockHandStyleMeshes>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut hour_mesh_q: Query<&mut Mesh3d, (With<HourHandEntity>, Without<MinuteHandEntity>)>,
    mut min_mesh_q: Query<&mut Mesh3d, (With<MinuteHandEntity>, Without<HourHandEntity>)>,
    mut tick_q: Query<
        (&ClockTickMark, &mut Visibility),
        (
            Without<ClockHourNumeral>,
            Without<ClockMinuteNumeral>,
            Without<SecondHandEntity>,
            Without<HourSectorOverlay>,
            Without<MinuteArcOverlay>,
        ),
    >,
    mut hour_num_q: Query<
        (&ClockHourNumeral, &mut Visibility),
        (
            Without<ClockTickMark>,
            Without<ClockMinuteNumeral>,
            Without<SecondHandEntity>,
            Without<HourSectorOverlay>,
            Without<MinuteArcOverlay>,
        ),
    >,
    mut min_num_q: Query<
        (&ClockMinuteNumeral, &mut Visibility),
        (
            Without<ClockTickMark>,
            Without<ClockHourNumeral>,
            Without<SecondHandEntity>,
            Without<HourSectorOverlay>,
            Without<MinuteArcOverlay>,
        ),
    >,
    mut sec_hand_q: Query<
        &mut Visibility,
        (
            With<SecondHandEntity>,
            Without<ClockTickMark>,
            Without<ClockHourNumeral>,
            Without<ClockMinuteNumeral>,
            Without<HourSectorOverlay>,
            Without<MinuteArcOverlay>,
        ),
    >,
    mut sector_q: Query<
        &mut Visibility,
        (
            With<HourSectorOverlay>,
            Without<ClockTickMark>,
            Without<ClockHourNumeral>,
            Without<ClockMinuteNumeral>,
            Without<SecondHandEntity>,
            Without<MinuteArcOverlay>,
        ),
    >,
    mut arc_q: Query<
        &mut Visibility,
        (
            With<MinuteArcOverlay>,
            Without<ClockTickMark>,
            Without<ClockHourNumeral>,
            Without<ClockMinuteNumeral>,
            Without<SecondHandEntity>,
            Without<HourSectorOverlay>,
        ),
    >,
) {
    let stage = &difficulty.stage;

    if theme.is_changed() || extras.is_changed() || difficulty.is_changed() {
        let color_coded = stage.visual_hints.color_coded_hands;
        if let Some(mut m) = materials.get_mut(&handles.bezel) {
            m.base_color = theme.bezel_color;
            m.metallic = (theme.bezel_metallic * 0.42).clamp(0.0, 0.34);
            m.emissive = extras.bezel_emissive;
        }
        if let Some(mut m) = materials.get_mut(&handles.face) {
            m.base_color = theme.face_color;
            m.base_color_texture =
                (extras.dial_style == ClockDialStyle::Sakura).then(|| handles.paper.clone());
        }
        if let Some(mut m) = materials.get_mut(&handles.inner_ring) {
            m.base_color = theme.inner_ring_color;
            m.emissive = extras.inner_ring_emissive;
        }
        if let Some(mut m) = materials.get_mut(&handles.major_tick) {
            m.base_color = theme.major_tick_color;
            m.unlit = extras.dial_style == ClockDialStyle::Orbital;
            m.emissive = extras.luminous_dial;
        }
        if let Some(mut m) = materials.get_mut(&handles.minor_tick) {
            m.base_color = theme.minor_tick_color;
            m.unlit = extras.dial_style == ClockDialStyle::Orbital;
            m.emissive = extras.luminous_dial * 0.55;
        }
        if let Some(mut m) = materials.get_mut(&handles.hour_numeral) {
            m.base_color = theme.hour_numeral_color;
            m.unlit = extras.dial_style == ClockDialStyle::Orbital;
            m.emissive = extras.luminous_dial * 0.85;
        }
        if let Some(mut m) = materials.get_mut(&handles.minute_numeral) {
            m.base_color = theme.minute_numeral_color;
            m.unlit = extras.dial_style == ClockDialStyle::Orbital;
            m.emissive = extras.luminous_dial * 0.65;
        }
        if let Some(mut m) = materials.get_mut(&handles.hour_hand) {
            m.base_color = if color_coded {
                theme.hour_hand_hint_color
            } else {
                theme.hour_hand_color
            };
        }
        if let Some(mut m) = materials.get_mut(&handles.minute_hand) {
            m.base_color = if color_coded {
                theme.minute_hand_hint_color
            } else {
                theme.minute_hand_color
            };
        }
        if let Some(mut m) = materials.get_mut(&handles.second_hand) {
            m.base_color = if color_coded {
                theme.second_hand_hint_color
            } else {
                theme.second_hand_color
            };
        }
        if let Some(mut m) = materials.get_mut(&handles.center_cap) {
            m.base_color = theme.center_cap_color;
        }
        if let Some(mut m) = materials.get_mut(&handles.hour_sector) {
            m.base_color = theme.hour_sector_color;
        }
        if let Some(mut m) = materials.get_mut(&handles.minute_arc) {
            m.base_color = theme.minute_arc_color;
        }
        if let Some(mut m) = materials.get_mut(&handles.spin_glint) {
            m.base_color = theme.spin_glint_color;
        }

        let (hour_h, min_h) = hand_styles.for_style(extras.hand_style);
        for mut mesh3d in &mut hour_mesh_q {
            if mesh3d.0 != *hour_h {
                mesh3d.0 = hour_h.clone();
            }
        }
        for mut mesh3d in &mut min_mesh_q {
            if mesh3d.0 != *min_h {
                mesh3d.0 = min_h.clone();
            }
        }
    }

    let show_minor_ticks = stage.tick_marks == TickMarks::Sixty;
    for (tick, mut vis) in &mut tick_q {
        *vis = if tick.is_major || show_minor_ticks {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    let visible_hours = stage.hour_labels.visible_hours();
    for (num, mut vis) in &mut hour_num_q {
        *vis = if visible_hours.contains(&num.0) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    let visible_minutes = stage.minute_labels.visible_minutes();
    for (num, mut vis) in &mut min_num_q {
        *vis = if visible_minutes.contains(&num.0) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    for mut vis in &mut sec_hand_q {
        *vis = if stage.show_second_hand {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    for mut vis in &mut sector_q {
        *vis = if stage.visual_hints.highlight_hour_sector {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    for mut vis in &mut arc_q {
        *vis = if stage.visual_hints.show_minute_arc {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sync_clock_ornaments_and_shadows(
    extras: Res<ClockVisualExtras>,
    difficulty: Res<ActiveDifficulty>,
    hand_styles: Res<ClockHandStyleMeshes>,
    mut dial_orn_q: Query<
        (&DialStyleOrnament, &mut Visibility),
        (
            Without<HandStyleOrnament>,
            Without<ClockHourNumeralShadow>,
            Without<ClockMinuteNumeralShadow>,
            Without<SecondHandShadowEntity>,
        ),
    >,
    mut hand_orn_q: Query<
        (&HandStyleOrnament, &mut Visibility),
        (
            Without<DialStyleOrnament>,
            Without<ClockHourNumeralShadow>,
            Without<ClockMinuteNumeralShadow>,
            Without<SecondHandShadowEntity>,
        ),
    >,
    mut hour_shadow_num_q: Query<
        (&ClockHourNumeralShadow, &mut Visibility),
        (
            Without<DialStyleOrnament>,
            Without<HandStyleOrnament>,
            Without<ClockMinuteNumeralShadow>,
            Without<SecondHandShadowEntity>,
        ),
    >,
    mut min_shadow_num_q: Query<
        (&ClockMinuteNumeralShadow, &mut Visibility),
        (
            Without<DialStyleOrnament>,
            Without<HandStyleOrnament>,
            Without<ClockHourNumeralShadow>,
            Without<SecondHandShadowEntity>,
        ),
    >,
    mut sec_hand_shadow_vis_q: Query<
        &mut Visibility,
        (
            With<SecondHandShadowEntity>,
            Without<DialStyleOrnament>,
            Without<HandStyleOrnament>,
            Without<ClockHourNumeralShadow>,
            Without<ClockMinuteNumeralShadow>,
        ),
    >,
    mut hour_shadow_mesh_q: Query<
        &mut Mesh3d,
        (With<HourHandShadowEntity>, Without<MinuteHandShadowEntity>),
    >,
    mut min_shadow_mesh_q: Query<
        &mut Mesh3d,
        (With<MinuteHandShadowEntity>, Without<HourHandShadowEntity>),
    >,
) {
    let stage = &difficulty.stage;
    let show_numeral_shadows = extras.dial_style != ClockDialStyle::Classic;

    for (orn, mut vis) in &mut dial_orn_q {
        *vis = if orn.0 == extras.dial_style {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    for (orn, mut vis) in &mut hand_orn_q {
        let active =
            orn.style == extras.hand_style && (!orn.requires_second_hand || stage.show_second_hand);
        *vis = if active {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    let visible_hours = stage.hour_labels.visible_hours();
    for (num, mut vis) in &mut hour_shadow_num_q {
        *vis = if show_numeral_shadows && visible_hours.contains(&num.0) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    let visible_minutes = stage.minute_labels.visible_minutes();
    for (num, mut vis) in &mut min_shadow_num_q {
        *vis = if show_numeral_shadows && visible_minutes.contains(&num.0) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    for mut vis in &mut sec_hand_shadow_vis_q {
        *vis = if stage.show_second_hand {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    if extras.is_changed() {
        let (hour_h, min_h) = hand_styles.shadows_for_style(extras.hand_style);
        for mut mesh3d in &mut hour_shadow_mesh_q {
            if mesh3d.0 != *hour_h {
                mesh3d.0 = hour_h.clone();
            }
        }
        for mut mesh3d in &mut min_shadow_mesh_q {
            if mesh3d.0 != *min_h {
                mesh3d.0 = min_h.clone();
            }
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sync_clock_hands_and_hints(
    clock: Res<GameClockState>,
    difficulty: Res<ActiveDifficulty>,
    handles: Res<ClockMaterialHandles>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut hour_q: Query<
        &mut Transform,
        (
            With<HourHandEntity>,
            Without<MinuteHandEntity>,
            Without<SecondHandEntity>,
            Without<HourSectorOverlay>,
            Without<HourHandShadowEntity>,
            Without<MinuteHandShadowEntity>,
            Without<SecondHandShadowEntity>,
        ),
    >,
    mut minute_q: Query<
        &mut Transform,
        (
            With<MinuteHandEntity>,
            Without<HourHandEntity>,
            Without<SecondHandEntity>,
            Without<HourSectorOverlay>,
            Without<HourHandShadowEntity>,
            Without<MinuteHandShadowEntity>,
            Without<SecondHandShadowEntity>,
        ),
    >,
    mut second_q: Query<
        &mut Transform,
        (
            With<SecondHandEntity>,
            Without<HourHandEntity>,
            Without<MinuteHandEntity>,
            Without<HourSectorOverlay>,
            Without<HourHandShadowEntity>,
            Without<MinuteHandShadowEntity>,
            Without<SecondHandShadowEntity>,
        ),
    >,
    mut hour_sh_q: Query<
        &mut Transform,
        (
            With<HourHandShadowEntity>,
            Without<HourHandEntity>,
            Without<MinuteHandEntity>,
            Without<SecondHandEntity>,
            Without<HourSectorOverlay>,
            Without<MinuteHandShadowEntity>,
            Without<SecondHandShadowEntity>,
        ),
    >,
    mut min_sh_q: Query<
        &mut Transform,
        (
            With<MinuteHandShadowEntity>,
            Without<HourHandEntity>,
            Without<MinuteHandEntity>,
            Without<SecondHandEntity>,
            Without<HourSectorOverlay>,
            Without<HourHandShadowEntity>,
            Without<SecondHandShadowEntity>,
        ),
    >,
    mut sec_sh_q: Query<
        &mut Transform,
        (
            With<SecondHandShadowEntity>,
            Without<HourHandEntity>,
            Without<MinuteHandEntity>,
            Without<SecondHandEntity>,
            Without<HourSectorOverlay>,
            Without<HourHandShadowEntity>,
            Without<MinuteHandShadowEntity>,
        ),
    >,
    mut sector_q: Query<
        &mut Transform,
        (
            With<HourSectorOverlay>,
            Without<HourHandEntity>,
            Without<MinuteHandEntity>,
            Without<SecondHandEntity>,
            Without<HourHandShadowEntity>,
            Without<MinuteHandShadowEntity>,
            Without<SecondHandShadowEntity>,
        ),
    >,
) {
    let angles = clock.angles;
    let h_rot = Quat::from_rotation_z(angles.hour_z_rotation());
    let m_rot = Quat::from_rotation_z(angles.minute_z_rotation());
    let s_rot = Quat::from_rotation_z(angles.second_z_rotation());

    // Project hand shadows gently opposite the active sun/moon azimuth & elevation.
    let active_body = if clock.diurnal.daylight_factor >= 0.35 {
        clock.diurnal.sun
    } else {
        clock.diurnal.moon
    };
    let sh_dx = (-active_body.azimuth_x * 6.5).clamp(-6.5, 6.5);
    let sh_dy = -3.8 - active_body.elevation.max(0.0) * 2.8;

    for mut tr in &mut hour_q {
        tr.rotation = h_rot;
    }
    for mut tr in &mut minute_q {
        tr.rotation = m_rot;
    }
    for mut tr in &mut second_q {
        tr.rotation = s_rot;
    }
    for mut tr in &mut hour_sh_q {
        tr.rotation = h_rot;
        tr.translation.x = sh_dx * 0.80;
        tr.translation.y = sh_dy * 0.80;
    }
    for mut tr in &mut min_sh_q {
        tr.rotation = m_rot;
        tr.translation.x = sh_dx * 1.05;
        tr.translation.y = sh_dy * 1.05;
    }
    for mut tr in &mut sec_sh_q {
        tr.rotation = s_rot;
        tr.translation.x = sh_dx * 1.20;
        tr.translation.y = sh_dy * 1.20;
    }

    // Rotate 30-degree hour-sector highlight wedge cleanly to the active hour slot.
    let sector_z_rot = HandAngles::cw_to_z_rotation(clock.hour_sector.start_cw_rad);
    for mut tr in &mut sector_q {
        tr.rotation = Quat::from_rotation_z(sector_z_rot);
    }

    // Update procedural minute arc sweep when enabled.
    if difficulty.stage.visual_hints.show_minute_arc
        && let Some(mut mesh) = meshes.get_mut(&handles.minute_arc_mesh)
    {
        let sweep = (angles.minute_cw_rad as f32).max(0.005);
        *mesh = build_annular_wedge_mesh(FACE_RADIUS * 0.85, FACE_RADIUS * 0.94, 0.0, sweep, 32);
    }
}

#[allow(clippy::type_complexity)]
fn animate_clock_3d_spin_and_feedback(
    time: Res<Time>,
    extras: Res<ClockVisualExtras>,
    clock: Res<GameClockState>,
    loop_state: Res<GameLoopState>,
    mut gimbal_q: Query<&mut Transform, (With<ClockDialGimbal>, Without<SpinGlintRing>)>,
    mut glint_q: Query<
        (&mut Transform, &mut Visibility),
        (With<SpinGlintRing>, Without<ClockDialGimbal>),
    >,
) {
    let t = time.elapsed_secs();
    let intensity = clock.spin_speed_intensity;

    // Include the raised outer rim in the requested diameter, even at 120% scale.
    let rim = match extras.dial_style {
        ClockDialStyle::FrostCrystal => POLAR_RIM_RADIUS,
        ClockDialStyle::AlpineWalnut => ALPINE_RIM_RADIUS,
        ClockDialStyle::DesertCarved
        | ClockDialStyle::OakWoodland
        | ClockDialStyle::SkyHarborBrass
        | ClockDialStyle::AquariumPearl => DESERT_RIM_RADIUS,
        ClockDialStyle::RailwayIron => RAILWAY_RIM_RADIUS,
        ClockDialStyle::Orbital => ORBITAL_RIM_RADIUS,
        ClockDialStyle::Sakura | ClockDialStyle::Harvest => TURNED_RIM_RADIUS,
        ClockDialStyle::RivieraAzure => RIVIERA_RIM_RADIUS,
        _ => CLOCK_RADIUS,
    };
    let rest_scale = Vec3::splat(CLOCK_RADIUS / rim);
    for mut gimbal in &mut gimbal_q {
        match loop_state.phase {
            GameLoopPhase::Spinning => {
                // Playful 3D gyroscopic tilt & subtle pop-forward driven by spin velocity.
                let pitch = (t * 6.8).sin() * 0.24 * intensity;
                let yaw = (t * 5.2).cos() * 0.28 * intensity;
                let roll = (t * 4.1).sin() * 0.06 * intensity;
                gimbal.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);
                gimbal.translation = Vec3::new(0.0, 0.0, 28.0 * intensity);
                gimbal.scale = rest_scale * (1.0 + 0.035 * intensity);
            }
            GameLoopPhase::Celebrating => {
                // Joyful festive 3D bounce and gentle rock.
                let bounce = (loop_state.phase_elapsed * 8.0).sin().abs() * 14.0;
                let rock = (loop_state.phase_elapsed * 6.0).sin() * 0.14;
                gimbal.rotation = Quat::from_euler(EulerRot::YXZ, rock, 0.06, rock * 0.25);
                gimbal.translation = Vec3::new(0.0, bounce, 18.0);
                gimbal.scale = rest_scale * 1.03;
            }
            GameLoopPhase::ShowingCorrection => {
                // Gentle compassionate tilt settling back to steady clear reading posture.
                let decay = (-loop_state.phase_elapsed * 1.4).exp();
                let nod = (loop_state.phase_elapsed * 4.5).sin() * 0.09 * decay;
                gimbal.rotation = Quat::from_euler(EulerRot::YXZ, 0.0, -0.05 * decay, nod);
                gimbal.translation = Vec3::ZERO;
                gimbal.scale = rest_scale;
            }
            _ => {
                // Smoothly settle back to perfectly flat front-facing presentation.
                gimbal.rotation = gimbal.rotation.slerp(Quat::IDENTITY, 0.18);
                gimbal.translation = gimbal.translation.lerp(Vec3::ZERO, 0.18);
                gimbal.scale = gimbal.scale.lerp(rest_scale, 0.18);
            }
        }
    }

    for (mut glint_tr, mut vis) in &mut glint_q {
        if loop_state.phase == GameLoopPhase::Spinning && intensity > 0.03 {
            *vis = Visibility::Visible;
            glint_tr.rotation = Quat::from_rotation_z(-t * 9.5);
            let s = 1.0 + 0.025 * intensity;
            glint_tr.scale = Vec3::splat(s);
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

fn sync_clock_diurnal_lighting(
    clock: Res<GameClockState>,
    extras: Res<ClockVisualExtras>,
    handles: Res<ClockMaterialHandles>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut key_light_q: Query<(&mut DirectionalLight, &mut Transform), With<ClockDiurnalKeyLight>>,
) {
    let d = clock.diurnal.daylight_factor;
    let sun = clock.diurnal.sun;
    let moon = clock.diurnal.moon;

    // Warm golden daylight -> crisp midday -> cool silvery moonlight.
    // Calibrated for Exposure::BLENDER (EV100=9.7) so total surface irradiance stays ~0.72..1.05,
    // preserving deep dark numerals and saturated bezels at every hour of the day.
    let active_body = if d >= 0.35 { sun } else { moon };
    let light_pos = Vec3::new(
        active_body.azimuth_x * 360.0,
        active_body.elevation.max(-0.10) * 320.0 + 160.0,
        480.0,
    );

    let key_color = Color::srgb(0.86 + 0.14 * d, 0.90 + 0.08 * d, 0.99 - 0.04 * d);
    let key_lux = 2_300.0 + 1_100.0 * d;

    for (mut light, mut tr) in &mut key_light_q {
        light.color = key_color;
        light.illuminance = key_lux;
        *tr = Transform::from_translation(light_pos).looking_at(Vec3::ZERO, Vec3::Y);
    }

    ambient.color = Color::srgb(0.84 + 0.14 * d, 0.88 + 0.10 * d, 0.99);
    ambient.brightness = 200.0 + 75.0 * d;

    // Smooth warm inner dial backlight at dusk/night so light alabaster/papyrus faces remain
    // bright and high-contrast at midnight (remains zero when night_face_backlight == BLACK).
    let night_weight = (1.0 - d).clamp(0.0, 1.0).powf(1.35);
    if let Some(mut face_mat) = materials.get_mut(&handles.face) {
        face_mat.emissive = LinearRgba::rgb(
            extras.night_face_backlight.red * night_weight,
            extras.night_face_backlight.green * night_weight,
            extras.night_face_backlight.blue * night_weight,
        );
    }
}

/// Builds a beveled 3D ring mesh for the outer clock bezel.
fn build_bezel_ring_mesh(inner_r: f32, outer_r: f32, depth: f32, segments: usize) -> Mesh {
    let mid_r = (inner_r + outer_r) * 0.5;
    let half_d = depth * 0.5;
    // Closed cross-section profile (radius, z) traced counter-clockwise for outward normals.
    let profile: [(f32, f32); 6] = [
        (inner_r, -half_d * 0.5),
        (outer_r, -half_d * 0.5),
        (outer_r, half_d * 0.55),
        (mid_r + (outer_r - inner_r) * 0.22, half_d),
        (mid_r - (outer_r - inner_r) * 0.22, half_d),
        (inner_r, half_d * 0.45),
    ];

    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();

    for p_idx in 0..profile.len() {
        let (r0, z0) = profile[p_idx];
        let (r1, z1) = profile[(p_idx + 1) % profile.len()];
        let dr = r1 - r0;
        let dz = z1 - z0;
        // Outward normal in (r, z) plane.
        let n_len = (dr * dr + dz * dz).sqrt().max(1e-5);
        let nr = dz / n_len;
        let nz = -dr / n_len;

        let base = positions.len() as u32;
        for s in 0..=segments {
            let u = s as f32 / segments as f32;
            let a = u * TAU;
            let (ca, sa) = (a.cos(), a.sin());

            positions.push([r0 * ca, r0 * sa, z0]);
            normals.push([nr * ca, nr * sa, nz]);
            uvs.push([u, 0.0]);

            positions.push([r1 * ca, r1 * sa, z1]);
            normals.push([nr * ca, nr * sa, nz]);
            uvs.push([u, 1.0]);
        }

        for s in 0..segments as u32 {
            let i = base + s * 2;
            indices.extend_from_slice(&[i, i + 2, i + 3, i, i + 3, i + 1]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Builds a flat XY annular sector mesh sweeping clockwise from 12 o'clock (`+Y`).
pub fn build_annular_wedge_mesh(
    inner_r: f32,
    outer_r: f32,
    start_cw_rad: f32,
    sweep_cw_rad: f32,
    segments: usize,
) -> Mesh {
    let mut positions = Vec::with_capacity((segments + 1) * 2);
    let mut normals = Vec::with_capacity((segments + 1) * 2);
    let mut uvs = Vec::with_capacity((segments + 1) * 2);
    let mut indices = Vec::with_capacity(segments * 6);

    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let cw = start_cw_rad + sweep_cw_rad * t;
        let ux = cw.sin();
        let uy = cw.cos();

        positions.push([ux * inner_r, uy * inner_r, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([t, 0.0]);

        positions.push([ux * outer_r, uy * outer_r, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([t, 1.0]);
    }

    for i in 0..segments as u32 {
        let base = i * 2;
        // Clockwise sweep in XY -> flip winding so front face points toward +Z.
        indices.extend_from_slice(&[base, base + 3, base + 1, base, base + 2, base + 3]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Builds a sleek 3D tapered clock hand mesh oriented along `+Y` (12 o'clock at angle 0).
fn build_tapered_hand_mesh(
    length: f32,
    tail_length: f32,
    base_width: f32,
    tip_width: f32,
    depth: f32,
) -> Mesh {
    let hw_base = base_width * 0.5;
    let hw_tip = tip_width * 0.5;
    let hw_tail = base_width * 0.38;
    let hd = depth * 0.5;

    // 5-point tapered arrow/blade contour in XY (CCW).
    let poly: [[f32; 2]; 5] = [
        [-hw_tail, -tail_length],
        [hw_tail, -tail_length],
        [hw_base, length * 0.10],
        [hw_tip, length * 0.88],
        [0.0, length],
    ];
    let left_mid = [-hw_base, length * 0.10];
    let left_tip = [-hw_tip, length * 0.88];
    let outline: [[f32; 2]; 7] = [
        poly[0], poly[1], poly[2], poly[3], poly[4], left_tip, left_mid,
    ];

    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();

    // Front face (+Z) triangulated from center (0, 0, hd).
    let front_center = 0_u32;
    positions.push([0.0, 0.0, hd]);
    normals.push([0.0, 0.0, 1.0]);
    uvs.push([0.5, 0.5]);

    for p in &outline {
        positions.push([p[0], p[1], hd]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([0.5, 0.5]);
    }
    let n = outline.len() as u32;
    for i in 0..n {
        indices.extend_from_slice(&[front_center, 1 + i, 1 + (i + 1) % n]);
    }

    // Side extruded bevel walls.
    for i in 0..outline.len() {
        let a = outline[i];
        let b = outline[(i + 1) % outline.len()];
        let edge = Vec2::new(b[0] - a[0], b[1] - a[1]);
        let normal2 = Vec2::new(edge.y, -edge.x).normalize_or_zero();
        let base = positions.len() as u32;
        positions.extend_from_slice(&[
            [a[0], a[1], -hd],
            [b[0], b[1], -hd],
            [b[0], b[1], hd],
            [a[0], a[1], hd],
        ]);
        normals.extend_from_slice(&[[normal2.x, normal2.y, 0.0]; 4]);
        uvs.extend_from_slice(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Builds a flat front-face-only shadow mesh with a smooth outward vertex-alpha feathered skirt.
/// Zero side walls means zero alpha self-overdraw artifacts on projected clock hand shadows.
fn build_soft_hand_shadow_mesh(profile: &[(f32, f32)], feather: f32) -> Mesh {
    assert!(profile.len() >= 2);
    let n = profile.len();
    let m = n * 2;

    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(n * 2 + m * 2);
    let mut normals: Vec<[f32; 3]> = Vec::with_capacity(n * 2 + m * 2);
    let mut colors: Vec<[f32; 4]> = Vec::with_capacity(n * 2 + m * 2);
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(n * 2 + m * 2);
    let mut indices: Vec<u32> = Vec::with_capacity((n - 1) * 6 + m * 6);

    // 1. Flat core strip (alpha = 1.0), single-layered so triangles never overlap.
    for &(y, hw) in profile {
        let w = hw.max(0.25);
        positions.push([-w, y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        colors.push([1.0, 1.0, 1.0, 1.0]);
        uvs.push([0.5, 0.5]);

        positions.push([w, y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        colors.push([1.0, 1.0, 1.0, 1.0]);
        uvs.push([0.5, 0.5]);
    }
    for i in 0..(n - 1) {
        let bl = (i * 2) as u32;
        let br = bl + 1;
        let tl = bl + 2;
        let tr = bl + 3;
        indices.extend_from_slice(&[bl, br, tr, bl, tr, tl]);
    }

    // 2. Closed CCW perimeter ring (right edge bottom->top, left edge top->bottom).
    let mut ring: Vec<Vec2> = Vec::with_capacity(m);
    for &(y, hw) in profile {
        ring.push(Vec2::new(hw.max(0.25), y));
    }
    for &(y, hw) in profile.iter().rev() {
        ring.push(Vec2::new(-hw.max(0.25), y));
    }

    // 3. Outward feathered penumbra strip fading smoothly from alpha 1.0 to 0.0.
    let skirt_base = positions.len() as u32;
    for k in 0..m {
        let p_prev = ring[(k + m - 1) % m];
        let p_curr = ring[k];
        let p_next = ring[(k + 1) % m];

        let e_prev = p_curr - p_prev;
        let e_next = p_next - p_curr;
        let n_prev = Vec2::new(e_prev.y, -e_prev.x).normalize_or_zero();
        let n_next = Vec2::new(e_next.y, -e_next.x).normalize_or_zero();
        let out_dir = (n_prev + n_next).normalize_or_zero();
        let p_out = p_curr + out_dir * feather;

        positions.push([p_curr.x, p_curr.y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        colors.push([1.0, 1.0, 1.0, 1.0]);
        uvs.push([0.5, 0.5]);

        positions.push([p_out.x, p_out.y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        colors.push([1.0, 1.0, 1.0, 0.0]);
        uvs.push([0.5, 0.5]);
    }
    for k in 0..m {
        let k_next = (k + 1) % m;
        let in0 = skirt_base + (k * 2) as u32;
        let out0 = in0 + 1;
        let in1 = skirt_base + (k_next * 2) as u32;
        let out1 = in1 + 1;
        indices.extend_from_slice(&[in0, out0, out1, in0, out1, in1]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn build_all_hand_style_meshes(
    meshes: &mut Assets<Mesh>,
    classic_hour: Handle<Mesh>,
    classic_min: Handle<Mesh>,
) -> ClockHandStyleMeshes {
    let hl = FACE_RADIUS * 0.53;
    let ml = FACE_RADIUS * 0.77;

    let make_pair = |meshes: &mut Assets<Mesh>,
                     h_prof: &[(f32, f32)],
                     h_depth: f32,
                     m_prof: &[(f32, f32)],
                     m_depth: f32|
     -> HandStylePair {
        HandStylePair {
            hour: meshes.add(build_symmetric_hand_mesh(h_prof, h_depth)),
            minute: meshes.add(build_symmetric_hand_mesh(m_prof, m_depth)),
            hour_shadow: meshes.add(build_soft_hand_shadow_mesh(h_prof, 4.2)),
            minute_shadow: meshes.add(build_soft_hand_shadow_mesh(m_prof, 3.8)),
        }
    };

    let classic = HandStylePair {
        hour: classic_hour,
        minute: classic_min,
        hour_shadow: meshes.add(build_soft_hand_shadow_mesh(
            &[
                (-FACE_RADIUS * 0.12, 3.0),
                (0.0, 8.0),
                (hl * 0.88, 3.5),
                (hl, 0.8),
            ],
            4.2,
        )),
        minute_shadow: meshes.add(build_soft_hand_shadow_mesh(
            &[
                (-FACE_RADIUS * 0.15, 2.2),
                (0.0, 5.75),
                (ml * 0.88, 2.25),
                (ml, 0.6),
            ],
            3.8,
        )),
    };

    // 0. Desert Sandstone & Gold: bold bronze-gold hour hand with solar-disc/lotus counterweight
    //    and sleek lapis-lazuli minute blade (paired with gold trim child).
    let desert = make_pair(
        meshes,
        &[
            (-40.0, 2.0),
            (-35.0, 10.5),
            (-26.0, 12.8),
            (-18.0, 9.5),
            (-12.0, 5.2),
            (0.0, 10.8),
            (hl * 0.22, 11.4),
            (hl * 0.68, 9.2),
            (hl * 0.80, 12.5),
            (hl * 0.90, 6.2),
            (hl, 1.0),
        ],
        6.8,
        &[
            (-34.0, 4.6),
            (-22.0, 3.4),
            (0.0, 5.8),
            (ml * 0.76, 4.0),
            (ml * 0.90, 2.6),
            (ml, 0.6),
        ],
        5.2,
    );

    // 1. Railway station clock: classic counterweight + bold spade/lollipop pointer.
    let railway = make_pair(
        meshes,
        &[
            (-36.0, 9.5),
            (-24.0, 9.5),
            (-16.0, 5.5),
            (hl * 0.62, 5.8),
            (hl * 0.74, 13.5),
            (hl * 0.88, 7.5),
            (hl, 0.8),
        ],
        6.2,
        &[
            (-42.0, 7.5),
            (-28.0, 7.5),
            (-18.0, 4.2),
            (ml * 0.80, 4.6),
            (ml * 0.88, 9.0),
            (ml, 0.7),
        ],
        5.0,
    );

    // 2. Aviation: sculpted propeller-blade hour hand + sleek swept-wing minute hand.
    let aviation = make_pair(
        meshes,
        &[
            (-28.0, 5.5),
            (-8.0, 7.0),
            (hl * 0.25, 13.0),
            (hl * 0.56, 15.5),
            (hl * 0.84, 9.5),
            (hl, 1.5),
        ],
        6.0,
        &[
            (-34.0, 5.0),
            (-10.0, 9.5),
            (ml * 0.20, 12.0),
            (ml * 0.34, 6.0),
            (ml * 0.86, 4.5),
            (ml, 0.8),
        ],
        5.0,
    );

    // 3. Japanese Brushstroke: graceful calligraphic ink swell tapering to fine brush tip.
    let brushstroke = make_pair(
        meshes,
        &[
            (-24.0, 2.2),
            (-6.0, 8.8),
            (hl * 0.22, 10.2),
            (hl * 0.58, 6.0),
            (hl * 0.86, 2.8),
            (hl, 0.4),
        ],
        5.4,
        &[
            (-28.0, 1.8),
            (-6.0, 6.8),
            (ml * 0.20, 7.6),
            (ml * 0.62, 4.4),
            (ml * 0.88, 2.0),
            (ml, 0.4),
        ],
        4.4,
    );

    // 4. Fairy Forest: lobed oak-leaf hour hand + plump acorn-tipped minute hand.
    let oak_leaf = make_pair(
        meshes,
        &[
            (-26.0, 5.0),
            (hl * 0.24, 5.4),
            (hl * 0.40, 14.0),
            (hl * 0.54, 8.5),
            (hl * 0.70, 14.5),
            (hl * 0.86, 8.5),
            (hl, 1.2),
        ],
        6.0,
        &[
            (-30.0, 4.2),
            (ml * 0.68, 4.0),
            (ml * 0.74, 11.5),
            (ml * 0.84, 9.5),
            (ml * 0.94, 5.8),
            (ml, 0.8),
        ],
        5.0,
    );

    // 5. Cozy Farm: sturdy, warm, chunky rustic wooden farmhouse hands.
    let wood_farm = make_pair(
        meshes,
        &[
            (-30.0, 9.0),
            (hl * 0.14, 12.0),
            (hl * 0.78, 10.2),
            (hl * 0.90, 6.8),
            (hl, 1.6),
        ],
        7.0,
        &[
            (-34.0, 7.2),
            (ml * 0.12, 9.0),
            (ml * 0.82, 7.2),
            (ml * 0.92, 4.6),
            (ml, 1.2),
        ],
        5.6,
    );

    // 6. Spaceport. Keep both luminous inlays within the chamfered blades.
    let spaceport = make_pair(
        meshes,
        &[(-26., 6.), (-20., 12.), (hl - 14., 10.), (hl, 2.)],
        6.,
        &[(-24., 5.), (-17., 9.), (ml - 11., 6.), (ml, 1.)],
        5.,
    );

    for handle in [&spaceport.hour, &spaceport.minute] {
        let mut blade = meshes.get_mut(handle).unwrap();
        orbital_finish(&mut blade, |x, _| if x < 0. { 0.45 } else { 1.48 });
    }

    // 7. Aquarium Porthole: bold anchor-tail ocean-navy hour blade + sleek nautical minute blade.
    let nautical = make_pair(
        meshes,
        &[
            (-38.0, 4.0),
            (-32.0, 12.5),
            (-22.0, 9.5),
            (-14.0, 5.4),
            (0.0, 10.6),
            (hl * 0.62, 8.8),
            (hl * 0.78, 13.0),
            (hl * 0.90, 6.2),
            (hl, 1.0),
        ],
        6.6,
        &[
            (-34.0, 4.4),
            (-20.0, 3.4),
            (0.0, 5.6),
            (ml * 0.78, 4.2),
            (ml * 0.92, 2.4),
            (ml, 0.6),
        ],
        5.0,
    );

    // 8. Royal Medieval Castle: stately scepter/sword hour hand + slender sapphire minute blade.
    let royal = make_pair(
        meshes,
        &[
            (-40.0, 4.2),
            (-32.0, 11.4),
            (-24.0, 5.8),
            (-12.0, 5.6),
            (-4.0, 11.8), // regal cross-guard shoulder
            (6.0, 10.4),
            (hl * 0.62, 7.8),
            (hl * 0.80, 13.6), // heraldic diamond spearhead
            (hl * 0.91, 6.0),
            (hl, 0.8),
        ],
        6.8,
        &[
            (-34.0, 3.6),
            (-22.0, 2.8),
            (-4.0, 5.8),
            (ml * 0.72, 4.0),
            (ml * 0.90, 2.1),
            (ml, 0.5),
        ],
        5.0,
    );

    // 9. North Pole FrostCrystal: faceted snowflake-scepter hour hand + sleek icicle-arrow minute blade.
    let frost_crystal = make_pair(
        meshes,
        &[
            (-30.0, 2.2),
            (-20.0, 8.8), // crystal counterbalance diamond
            (-10.0, 4.8),
            (0.0, 9.4),
            (hl * 0.54, 7.2),
            (hl * 0.74, 14.2), // faceted ice-crystal star swell
            (hl * 0.88, 6.2),
            (hl, 0.8),
        ],
        6.4,
        &[
            (-34.0, 3.0),
            (-10.0, 5.4),
            (ml * 0.30, 5.0),
            (ml * 0.76, 3.6),
            (ml * 0.92, 1.8),
            (ml, 0.5),
        ],
        4.8,
    );

    let maya = make_pair(
        meshes,
        &maya_blade(hl, 0.0),
        6.0,
        &[
            (-30.0, 1.0),
            (-20.0, 6.0),
            (0.0, 4.0),
            (ml * 0.34, 4.0),
            (ml * 0.46, 8.5),
            (ml * 0.48, 6.4),
            (ml * 0.55, 9.0),
            (ml * 0.57, 6.9),
            (ml * 0.64, 8.3),
            (ml * 0.66, 6.2),
            (ml * 0.72, 7.2),
            (ml * 0.88, 4.2),
            (ml, 0.5),
        ],
        4.8,
    );

    let alpine = make_pair(
        meshes,
        &[
            (-25., 2.),
            (-16., 8.),
            (0., 6.),
            (hl * 0.30, 7.),
            (hl * 0.52, 13.),
            (hl * 0.76, 9.),
            (hl, 0.5),
        ],
        5.8,
        &[
            (-31., 0.5),
            (-24., 5.5),
            (0., 3.6),
            (ml * 0.48, 4.1),
            (ml * 0.72, 7.5),
            (ml, 0.45),
        ],
        4.6,
    );
    ClockHandStyleMeshes {
        alpine,
        classic,
        desert,
        railway,
        aviation,
        brushstroke,
        oak_leaf,
        wood_farm,
        spaceport,
        nautical,
        royal,
        maya,
        frost_crystal,
    }
}

fn maya_blade(length: f32, trim: f32) -> [(f32, f32); 7] {
    [
        (-28.0 - trim, 2.0 + trim),
        (-20.0, 10.0 + trim),
        (-11.0, 6.0 + trim),
        (0.0, 8.0 + trim),
        (length * 0.63, 12.5 + trim),
        (length * 0.74, 11.0 + trim),
        (length + trim, 0.5 + trim * 0.4),
    ]
}

/// Bake the relief into two indexed meshes once at startup. The fretwork lies halfway
/// between the minute labels, with the four sun discs centered on the long ticks.
fn build_maya_inlays() -> (Mesh, Mesh) {
    let mut jade = build_bezel_ring_mesh(275.0, 289.0, 18.0, 72);
    let mut gold = build_bezel_ring_mesh(237.0, 246.0, 17.0, 72).translated_by(Vec3::Z * 3.2);
    let add = |mesh: &mut Mesh, part: Mesh, p: Vec3, rot: Quat| {
        mesh.merge(&part.rotated_by(rot).translated_by(p))
            .expect("matching indexed triangle meshes");
    };
    add(
        &mut gold,
        build_bezel_ring_mesh(277.0, 280.5, 3.0, 72),
        Vec3::Z * 9.0,
        Quat::IDENTITY,
    );
    for i in 0..12 {
        let rot = Quat::from_rotation_z((i as f32 + 0.5) * std::f32::consts::TAU / 12.0);
        for (dx, y, width) in [
            (0.0, 269.0, 10.0),
            (0.0, 265.0, 18.0),
            (0.0, 261.0, 26.0),
            (-10.0, 257.0, 6.0),
            (10.0, 257.0, 6.0),
        ] {
            add(
                &mut gold,
                Mesh::from(Cuboid::new(width, 4.0, 2.8)),
                rot * Vec3::new(dx, y, 11.6),
                rot,
            );
        }
    }
    for i in 0..=4 {
        let pivot = i == 4;
        let p = if pivot {
            Vec3::Z * 28.5
        } else {
            Quat::from_rotation_z(i as f32 * FRAC_PI_2) * Vec3::Y * 221.0 + Vec3::Z * 6.2
        };
        let r = if pivot { 14.0 } else { 7.6 };
        add(
            &mut gold,
            build_bezel_ring_mesh(r * 0.52, r, 3.6, 24),
            p,
            Quat::IDENTITY,
        );
        for j in 0..12 {
            let rot = Quat::from_rotation_z(j as f32 * std::f32::consts::TAU / 12.0);
            let ray = build_symmetric_hand_mesh(&[(r * 0.90, r * 0.2), (r * 1.43, 0.2)], 2.2);
            add(&mut gold, ray, p, rot);
        }
        let stone = Sphere::new(r * 0.57)
            .mesh()
            .uv(12, 8)
            .transformed_by(Transform::from_scale(Vec3::new(1.0, 1.0, 0.52)));
        add(
            &mut jade,
            stone,
            p + Vec3::Z * if pivot { 3.5 } else { 0.7 },
            Quat::IDENTITY,
        );
    }
    (jade, gold)
}

/// Builds a vertex-colored annular gradient ring (used for recessed inner bezel shadow and alabaster vignette).
fn build_radial_gradient_ring_mesh(
    inner_r: f32,
    outer_r: f32,
    inner_rgba: [f32; 4],
    outer_rgba: [f32; 4],
    segments: usize,
) -> Mesh {
    let mut positions = Vec::with_capacity((segments + 1) * 2);
    let mut normals = Vec::with_capacity((segments + 1) * 2);
    let mut colors = Vec::with_capacity((segments + 1) * 2);
    let mut uvs = Vec::with_capacity((segments + 1) * 2);
    let mut indices = Vec::with_capacity(segments * 6);

    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let a = t * TAU;
        let (ca, sa) = (a.cos(), a.sin());

        positions.push([ca * inner_r, sa * inner_r, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        colors.push(inner_rgba);
        uvs.push([t, 0.0]);

        positions.push([ca * outer_r, sa * outer_r, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        colors.push(outer_rgba);
        uvs.push([t, 1.0]);
    }

    for i in 0..segments as u32 {
        let base = i * 2;
        indices.extend_from_slice(&[base, base + 2, base + 3, base, base + 3, base + 1]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Builds a carved 3D Egyptian lotus/chevron relief medallion placed around the Desert sandstone bezel.
fn build_desert_chevron_relief_mesh(width: f32, height: f32, depth: f32) -> Mesh {
    let hw = width * 0.5;
    let hh = height * 0.5;
    build_symmetric_hand_mesh(
        &[
            (-hh, 0.6),
            (-hh * 0.45, hw * 0.52),
            (0.0, hw),
            (hh * 0.45, hw * 0.52),
            (hh, 0.6),
        ],
        depth,
    )
}

/// Builds a clean extruded 3D prism mesh from a symmetric `(y, half_width)` profile along `+Y`.
/// Supports arbitrarily concave silhouettes (fins, oak leaves, acorns, rocket wings) without artifacts.
fn build_symmetric_hand_mesh(profile: &[(f32, f32)], depth: f32) -> Mesh {
    let hd = depth * 0.5;
    let m = profile.len().max(2);
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();

    // Front face (+Z): quad strip between consecutive (left, right) profile rows.
    for &(y, hw) in profile {
        positions.push([-hw, y, hd]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([0.0, 0.5]);

        positions.push([hw, y, hd]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([1.0, 0.5]);
    }
    for i in 0..(m as u32 - 1) {
        let a = i * 2;
        let b = a + 1;
        let c = a + 2;
        let d = a + 3;
        indices.extend_from_slice(&[a, b, d, a, d, c]);
    }

    // Perimeter outline in CCW order for clean extruded 3D side bevel walls.
    let mut outline: Vec<[f32; 2]> = Vec::with_capacity(m * 2);
    for &(y, hw) in profile {
        outline.push([hw, y]);
    }
    for &(y, hw) in profile.iter().rev() {
        outline.push([-hw, y]);
    }

    for i in 0..outline.len() {
        let a = outline[i];
        let b = outline[(i + 1) % outline.len()];
        let edge = Vec2::new(b[0] - a[0], b[1] - a[1]);
        if edge.length_squared() < 1e-6 {
            continue;
        }
        let n2 = Vec2::new(edge.y, -edge.x).normalize_or_zero();
        let base = positions.len() as u32;
        positions.extend_from_slice(&[
            [a[0], a[1], -hd],
            [b[0], b[1], -hd],
            [b[0], b[1], hd],
            [a[0], a[1], hd],
        ]);
        normals.extend_from_slice(&[[n2.x, n2.y, 0.0]; 4]);
        uvs.extend_from_slice(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Twelve gold lotus fans with turquoise centers. The minute numerals sit
/// halfway between adjacent flowers, clear of the raised edges.
fn build_desert_inlays() -> (Mesh, Mesh) {
    let mut gold = build_bezel_ring_mesh(275., 278.2, 2., 96).translated_by(Vec3::Z * 9.7);
    let mut blue = build_bezel_ring_mesh(278.2, 280., 1.4, 96).translated_by(Vec3::Z * 8.3);
    let petal = build_symmetric_hand_mesh(&[(0., 0.9), (9., 3.3), (14., 2.6), (19., 0.18)], 1.6);
    let inset = build_symmetric_hand_mesh(&[(4., 0.3), (10., 2.0), (15., 0.2)], 1.2);
    let stud = Sphere::new(2.4).mesh().uv(8, 6);
    for i in 0..12 {
        let rot = Quat::from_rotation_z((i as f32 + 0.5) * std::f32::consts::TAU / 12.);
        let origin = rot * vec3(0., 251., 12.4);
        for j in -2..=2 {
            let turn = rot * Quat::from_rotation_z(j as f32 * 0.46);
            gold.merge(&petal.clone().rotated_by(turn).translated_by(origin))
                .unwrap();
            blue.merge(
                &inset
                    .clone()
                    .rotated_by(turn)
                    .translated_by(origin + Vec3::Z * 1.4),
            )
            .unwrap();
        }
        for x in [-24., 0., 24.] {
            let y = if x == 0. { 252. } else { 261. };
            gold.merge(&stud.clone().translated_by(rot * vec3(x, y, 13.8)))
                .unwrap();
        }
    }
    (gold, blue)
}

// Bake the sheen into the existing trim and blade vertices. The specular
// response to moving sunlight still comes from the metal material.
fn orbital_finish(mesh: &mut Mesh, sheen: impl Fn(f32, f32) -> f32) {
    let bevy::mesh::VertexAttributeValues::Float32x3(points) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap()
    else {
        unreachable!()
    };
    let colors: Vec<_> = points
        .iter()
        .map(|&[x, y, _]| {
            let g = sheen(x, y);
            [g, g, g, 1.]
        })
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
}

/// A soft reflection confined to the top of the glass, behind the learning overlays.
fn orbital_reflection() -> Mesh {
    let mut glass = build_annular_wedge_mesh(1., 237., -1.65, 2.53, 80);
    let colors: Vec<[f32; 4]> = (0..=80)
        .flat_map(|i| {
            let u = i as f32 / 80.;
            let a = 0.17 * (std::f32::consts::PI * u).sin().max(0.).powi(2)
                + 0.12 * (1. - (u - 0.73).abs() * 9.).max(0.);
            [[0.10, 0.30, 0.52, 0.], [0.10, 0.30, 0.52, a]]
        })
        .collect();
    glass.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    glass.translated_by(Vec3::Z * -0.3)
}

/// Bundle the trim by finish. The outer minute labels sit between the steel rails.
fn orbital_trim() -> (Mesh, Mesh, Mesh) {
    let mut steel = build_bezel_ring_mesh(273., ORBITAL_RIM_RADIUS, 18., 128);
    let mut cyan = build_annular_wedge_mesh(238., 239.4, 0., TAU, 160).translated_by(Vec3::Z * 12.);
    let mut grid = build_annular_wedge_mesh(42., 43., 0., TAU, 96);
    let inset = |mesh: &mut Mesh, part: Mesh, z: f32| {
        mesh.merge(&part.translated_by(Vec3::Z * z))
            .expect("indexed chronometer trim");
    };
    inset(&mut steel, build_bezel_ring_mesh(239., 245., 16., 128), 3.6);
    inset(&mut steel, build_bezel_ring_mesh(32., 39., 3., 72), 1.);
    inset(&mut steel, build_bezel_ring_mesh(14., 19., 3., 64), 23.6);
    inset(
        &mut cyan,
        build_annular_wedge_mesh(13.8, 15.5, 0., TAU, 64),
        26.,
    );
    for r in [63., 104., 117., 134.] {
        inset(
            &mut grid,
            build_annular_wedge_mesh(r, r + 0.9, 0., TAU, 128),
            0.,
        );
    }
    for i in 0..60 {
        let start = i as f32 * TAU / 60.;
        let major = i % 5 == 0;
        inset(
            &mut grid,
            build_annular_wedge_mesh(
                if major { 48. } else { 114. },
                121.,
                start,
                if major { 0.008 } else { 0.006 },
                1,
            ),
            0.,
        );
        if major {
            inset(
                &mut cyan,
                build_annular_wedge_mesh(280., 284., start + 0.036, TAU / 12. - 0.072, 16),
                11.6,
            );
            inset(
                &mut cyan,
                build_annular_wedge_mesh(34., 36., start + 0.06, TAU / 12. - 0.12, 6),
                2.8,
            );
            inset(
                &mut steel,
                build_annular_wedge_mesh(246., 275., start + 0.249, 0.026, 3),
                11.65,
            );
        }
    }
    for (radius, z) in [(239., 12.1), (244., 11.6), (273., 10.8), (286., 9.3)] {
        inset(
            &mut steel,
            build_annular_wedge_mesh(radius, radius + 1.15, 0., TAU, 160),
            z,
        );
    }
    orbital_finish(&mut steel, |x, y| {
        let normal = vec2(x, y).normalize_or_zero();
        let key = normal.dot(vec2(0.81, 0.586)).abs();
        let fill = normal.dot(vec2(-0.66, 0.75)).abs();
        0.38 + 0.62 * key.powi(4) + 2.1 * key.powi(42) + 0.85 * fill.powi(18)
    });
    (steel, cyan, grid.translated_by(Vec3::Z * 0.72))
}

/// Twelve slotted brass screws sit between the printed minute numbers.
fn build_railway_bezel() -> (Mesh, Mesh) {
    let mut iron = build_bezel_ring_mesh(274., RAILWAY_RIM_RADIUS, 18., 96);
    let mut brass = build_bezel_ring_mesh(236.5, 243., 16., 96).translated_by(Vec3::Z * 3.4);
    brass
        .merge(&build_bezel_ring_mesh(274., 276., 2., 96).translated_by(Vec3::Z * 9.5))
        .expect("brass lip");
    for i in 0..12 {
        let rot = Quat::from_rotation_z((i as f32 + 0.5) * std::f32::consts::TAU / 12.);
        let p = rot * vec3(0., 259., 12.);
        brass
            .merge(&Sphere::new(4.5).mesh().uv(12, 6).translated_by(p))
            .expect("brass screw");
        iron.merge(
            &Mesh::from(Cuboid::new(6., 1.2, 1.))
                .rotated_by(rot)
                .translated_by(p + Vec3::Z * 4.3),
        )
        .expect("screw slot");
    }
    (iron, brass)
}

/// Blue glass, a fine silver lip and six-branched ice crystals between the numbers.
/// Merge the inlays by material so their complexity does not add draw calls.
fn build_polar_bezel() -> (Mesh, Mesh) {
    let mut glass = build_bezel_ring_mesh(273., POLAR_RIM_RADIUS, 18., 128);
    let mut frost = build_bezel_ring_mesh(282., 285., 2., 128).translated_by(Vec3::Z * 9.);
    for (radius, depth, z) in [(241., 16., 3.4), (273., 2., 9.8)] {
        glass
            .merge(
                &build_bezel_ring_mesh(radius, radius + 3., depth, 128).translated_by(Vec3::Z * z),
            )
            .expect("glass inlay");
    }
    let branch = Mesh::from(Cuboid::new(1.55, 8.4, 1.));
    let tine = Mesh::from(Cuboid::new(1., 3.5, 1.));
    for i in 0..12 {
        let p = vec3(0., 259., 13.8);
        let center = Quat::from_rotation_z((i as f32 + 0.5) * TAU / 12.) * p;
        for j in 0..6 {
            let rot = Quat::from_rotation_z(j as f32 * TAU / 6.);
            glass
                .merge(
                    &branch
                        .clone()
                        .rotated_by(rot)
                        .translated_by(center + rot * vec3(0., 4.2, 0.)),
                )
                .expect("crystal branch");
            for side in [-1., 1.] {
                glass
                    .merge(
                        &tine
                            .clone()
                            .rotated_by(rot * Quat::from_rotation_z(-side * 0.82))
                            .translated_by(center + rot * vec3(side * 1.1, 5.2, 0.)),
                    )
                    .expect("crystal tip");
            }
        }
        frost
            .merge(
                &Sphere::new(2.7)
                    .mesh()
                    .uv(10, 6)
                    .translated_by(center + Vec3::Z * 0.6),
            )
            .expect("frosted bead");
    }
    (glass, frost)
}

fn washi() -> Image {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let bytes = (0..256u32 * 256)
        .flat_map(|i| {
            let grain = i.wrapping_mul(0x9e3779b9);
            let v = 255 - ((grain ^ (grain >> 13)) % 13) as u8;
            [v, v, v, 255]
        })
        .collect();
    Image::new(
        Extent3d {
            width: 256,
            height: 256,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::default(),
    )
}

/// Two ears curve around the dial, midway between minute labels.
fn wheat_inlays() -> Mesh {
    let mut ears = build_annular_wedge_mesh(241., 242., 0., TAU, 112).translated_by(Vec3::Z * 11.7);
    let seed = build_symmetric_hand_mesh(&[(0., 0.2), (3., 1.6), (6., 1.4), (9., 0.2)], 1.);
    for angle in [-1.32, 1.32] {
        for j in -3..=3 {
            let rot = Quat::from_rotation_z(angle + 0.019 * j as f32);
            let p = rot * vec3(0., 259., 12.);
            for side in [-1_f32, 1.] {
                ears.merge(
                    &seed
                        .clone()
                        .rotated_by(
                            rot * Quat::from_rotation_z(
                                angle.signum() * std::f32::consts::FRAC_PI_2 + 0.82 * side,
                            ),
                        )
                        .translated_by(p),
                )
                .expect("wheat grain");
            }
        }
    }
    ears
}

/// Thin rings of grain are turned with the rim. Scatter a few shell blossoms
/// between labels without suggesting extra tick marks.
fn sakura_inlays() -> (Mesh, Mesh, Mesh) {
    let mut wood = build_bezel_ring_mesh(274., TURNED_RIM_RADIUS, 18., 128);
    let mut brass = build_bezel_ring_mesh(238., 244., 16., 128).translated_by(Vec3::Z * 3.4);
    let mut shell =
        build_annular_wedge_mesh(242., 243., 0., TAU, 128).translated_by(Vec3::Z * 11.7);
    for (r, z) in [(274., 11.5), (284., 9.3), (14., 24.)] {
        brass
            .merge(&build_bezel_ring_mesh(r, r + 2.25, 1.8, 112).translated_by(Vec3::Z * z))
            .expect("brass lip");
    }
    for j in 0..12 {
        let angle = j as f32 * TAU / 12.;
        for k in 0..6 {
            let r = 246. + 4.4 * k as f32;
            wood.merge(
                &build_annular_wedge_mesh(r, r + 0.75, angle, TAU / 12., 14)
                    .translated_by(Vec3::Z * 11.16),
            )
            .expect("wood grain");
        }
    }
    let bevy::mesh::VertexAttributeValues::Float32x3(points) =
        wood.attribute(Mesh::ATTRIBUTE_POSITION).unwrap()
    else {
        unreachable!()
    };
    let colors: Vec<_> = points
        .iter()
        .map(|&[x, y, _]| {
            let g = 0.81 + 0.23 * (x * 0.11 + y * 0.043).sin() + 0.15 * (x * 0.04 - y * 0.1).sin();
            [g, g, g, 1.]
        })
        .collect();
    wood.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    let petal = build_symmetric_hand_mesh(
        &[(0., 0.4), (4., 2.4), (7., 2.5), (8.5, 1.7), (9., 0.6)],
        1.,
    );
    for j in [1., 4., 7., 10.] {
        let rot = Quat::from_rotation_z((j + 0.5) * TAU / 12.);
        let p = rot * vec3(0., 259., 12.);
        for k in 0..5 {
            let q = rot * Quat::from_rotation_z(k as f32 * TAU / 5.);
            shell
                .merge(&petal.clone().rotated_by(q).translated_by(p))
                .expect("shell petal");
        }
        for side in [-1., 1.] {
            shell
                .merge(
                    &petal
                        .clone()
                        .rotated_by(rot * Quat::from_rotation_z(side * 1.14))
                        .translated_by(p + rot * vec3(side * 19., -3., 0.)),
                )
                .expect("loose petal");
        }
        brass
            .merge(&Sphere::new(2.).mesh().uv(8, 4).translated_by(p + Vec3::Z))
            .expect("pollen");
    }
    (wood, brass, shell)
}

/// Follow the same undulations across successive annual rings. Keep the
/// grain pale and inside the hour figures. The camera faces positive Z normals.
fn build_oak_grain() -> Mesh {
    const N: u32 = 112;
    let mut points = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();
    for i in 1..=14 {
        let k = i as f32;
        let base = points.len() as u32;
        for j in 0..=N {
            let angle = j as f32 * TAU / N as f32;
            let dir = Vec2::from_angle(angle);
            let r = 16.
                + 10. * k
                + 1.8 * (k * 1.43).sin()
                + 3. * (3. * angle + 0.08 * k).sin()
                + 1.4 * (7. * angle - 0.23 * k).cos()
                + 0.54 * (13. * angle).sin();
            let tone = 0.098 + 0.044 * (angle * 2. + k).cos();
            for (offset, alpha) in [(0., tone), (1.9 + 0.6 * (k + angle).sin(), 0.)] {
                points.push((dir * (r + offset)).extend(0.).to_array());
                colors.push([0.33, 0.14, 0.039, alpha]);
            }
            if j < N {
                let a = base + 2 * j;
                indices.extend([a, a + 1, a + 3, a, a + 3, a + 2]);
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 0., 1.]; points.len()])
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

/// A pair of carved oak leaves and a small acorn between each pair of labels.
fn build_oak_carving() -> Mesh {
    let mut rim = build_bezel_ring_mesh(277., 279., 1.8, 112).translated_by(Vec3::Z * 8.3);
    let leaf = build_symmetric_hand_mesh(
        &[
            (0., 0.6),
            (4., 2.7),
            (5., 1.6),
            (8., 3.3),
            (9., 2.1),
            (12., 2.8),
            (16., 0.23),
        ],
        1.1,
    );
    for i in 0..12 {
        let rot = Quat::from_rotation_z((i as f32 + 0.5) * TAU / 12.);
        let center = rot * vec3(0., 261., 12.);
        for side in [-1., 1.] {
            let tilt = rot * Quat::from_rotation_z(side * 1.21);
            rim.merge(&leaf.clone().rotated_by(tilt).translated_by(center))
                .expect("oak leaf");
        }
        let acorn = Sphere::new(3.3)
            .mesh()
            .uv(10, 6)
            .scaled_by(vec3(1., 1.49, 0.5));
        rim.merge(&acorn.rotated_by(rot).translated_by(center + Vec3::Z))
            .expect("acorn");
    }
    rim
}

/// Turned wood, a sawtooth skyline and twelve enamel flowers between the minute labels.
/// Bake each material into one shared mesh instead of spawning individual petals.
fn build_alpine_inlays() -> (Mesh, Mesh, Mesh) {
    use std::f32::consts::TAU;
    let mut wood = build_bezel_ring_mesh(274., ALPINE_RIM_RADIUS, 18., 96);
    let mut brass = build_bezel_ring_mesh(236.5, 244., 16., 96).translated_by(Vec3::Z * 3.4);
    let mut enamel = build_bezel_ring_mesh(237., 238.8, 1.6, 96).translated_by(Vec3::Z * 11.5);
    let add = |target: &mut Mesh, part: Mesh, p: Vec3, q: Quat| {
        target
            .merge(&part.rotated_by(q).translated_by(p))
            .expect("indexed relief");
    };
    for r in [275., 284.] {
        add(
            &mut brass,
            build_bezel_ring_mesh(r, r + 2.3, 2., 96),
            Vec3::Z * 9.,
            Quat::IDENTITY,
        );
    }
    for i in 0..12 {
        let rot = Quat::from_rotation_z((i as f32 + 0.5) * TAU / 12.);
        let center = rot * vec3(0., 259.5, 12.1);
        let petal = build_symmetric_hand_mesh(&[(0., 0.8), (6., 2.1), (10., 0.2)], 1.6);
        for j in 0..8 {
            add(
                &mut enamel,
                petal.clone(),
                center,
                rot * Quat::from_rotation_z(j as f32 * TAU / 8.),
            );
        }
        add(
            &mut brass,
            Sphere::new(3.3).mesh().uv(10, 6),
            center + Vec3::Z * 1.,
            rot,
        );
        for side in [-1., 1.] {
            for k in 0..3 {
                let y = 252. + 4.7 * k as f32;
                let h = 7.7 - 1.8 * k as f32;
                let chevron = build_symmetric_hand_mesh(&[(0., h), (6., 0.3)], 1.5);
                add(&mut brass, chevron, rot * vec3(side * 20., y, 11.3), rot);
            }
            let slope = Mesh::from(Cuboid::new(13., 2., 2.4));
            add(
                &mut wood,
                slope,
                rot * vec3(side * 14., 267., 11.),
                rot * Quat::from_rotation_z(side * 0.55),
            );
        }
    }
    (wood, brass, enamel)
}

/// Glazed azure-ceramic stepped rim, brushed nautical brass chamfers & wave fillets,
/// and 12 turquoise sea-star compass medallions between minute numerals.
fn build_riviera_inlays() -> (Mesh, Mesh, Mesh) {
    use std::f32::consts::TAU;
    let mut ceramic = build_bezel_ring_mesh(274.5, RIVIERA_RIM_RADIUS, 18.0, 96);
    let mut brass = build_bezel_ring_mesh(236.5, 244.5, 16.5, 96).translated_by(Vec3::Z * 3.4);
    let mut sea_star = build_bezel_ring_mesh(237.2, 239.2, 1.8, 96).translated_by(Vec3::Z * 11.4);
    let add = |target: &mut Mesh, part: Mesh, p: Vec3, q: Quat| {
        target
            .merge(&part.rotated_by(q).translated_by(p))
            .expect("indexed riviera relief");
    };
    for r in [275.5, 285.0] {
        add(
            &mut brass,
            build_bezel_ring_mesh(r, r + 2.2, 2.2, 96),
            Vec3::Z * 9.1,
            Quat::IDENTITY,
        );
    }
    // 12 maritime sea-star / compass-rose medallions midway between minute numerals.
    let major_ray = build_symmetric_hand_mesh(&[(0.0, 1.0), (5.5, 2.8), (11.5, 0.25)], 1.8);
    let minor_ray = build_symmetric_hand_mesh(&[(0.0, 0.8), (4.0, 1.9), (8.2, 0.2)], 1.5);
    let wave_dot = Sphere::new(2.2).mesh().uv(8, 5);
    for i in 0..12 {
        let rot = Quat::from_rotation_z((i as f32 + 0.5) * TAU / 12.0);
        let center = rot * vec3(0.0, 260.0, 12.0);
        for j in 0..8 {
            let ray = if j % 2 == 0 {
                major_ray.clone()
            } else {
                minor_ray.clone()
            };
            add(
                &mut sea_star,
                ray,
                center,
                rot * Quat::from_rotation_z(j as f32 * TAU / 8.0),
            );
        }
        add(
            &mut brass,
            Sphere::new(3.4).mesh().uv(10, 6),
            center + Vec3::Z * 1.1,
            rot,
        );
        for side in [-1.0_f32, 1.0] {
            add(
                &mut brass,
                wave_dot.clone(),
                rot * vec3(side * 17.0, 260.0, 11.4),
                rot,
            );
            add(
                &mut ceramic,
                Mesh::from(Cuboid::new(10.0, 2.2, 2.0)),
                rot * vec3(side * 12.5, 268.0, 10.9),
                rot * Quat::from_rotation_z(side * 0.35),
            );
        }
    }
    // Cardinal 12/3/6/9 subtle brass pearl bezels on the inner rim.
    for i in 0..4 {
        let rot = Quat::from_rotation_z(i as f32 * FRAC_PI_2);
        add(
            &mut brass,
            build_bezel_ring_mesh(3.2, 6.2, 2.8, 20),
            rot * vec3(0.0, 240.5, 11.4),
            rot,
        );
    }
    (ceramic, brass, sea_star)
}
