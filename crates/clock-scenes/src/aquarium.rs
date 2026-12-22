use std::f32::consts::{PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use clock_core::{GameLoopPhase, SceneId, SceneMetadata};
use clock_engine::game_loop::GameLoopState;
use clock_engine::resources::{
    AnswerEvaluatedMessage, ClockDialStyle, ClockHandStyle, ClockTheme, ClockVisualExtras,
    GameClockState, SpawnSceneMessage,
};
use clock_engine::scene_plugin::{ActiveScene, ClockScenePlugin, SceneRoot};
use clock_engine::viewport::SCENE_2D_LAYER;

use crate::aquarium_shaders::{
    AquariumCoralMaterial, AquariumCoralUniform, AquariumSandMaterial, AquariumSandUniform,
    AquariumWaterMaterial, AquariumWaterUniform,
};
use crate::desert_shaders::{DesertMoonMaterial, DesertMoonUniform};
use crate::particles::{ParticleBurstMessage, ParticleShape};
use crate::sky_shader::{DiurnalSkyMaterial, DiurnalSkyPalette, blend_phase_color};
use crate::svg_geometry::{build_horizon_ribbon_mesh, build_star_mesh, build_svg_polygon_mesh};

pub const AQUARIUM_SCENE_ID: &str = "aquarium";

const SKY_W: f32 = 2400.0;
const SKY_H: f32 = 1080.0;
const ARC_RX: f32 = 340.0;
const ARC_RY: f32 = 290.0;
const HORIZON_Y: f32 = 34.0;

/// Crystal-clear coastal sky palette seen *through* the aquarium glass so the Sun, crescent Moon,
/// and stars shine vividly behind the translucent water, caustics, and swimming fish.
pub const AQUARIUM_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.34, 0.62, 0.88],
    zenith_day: [0.16, 0.60, 0.94],
    zenith_evening: [0.30, 0.22, 0.54],
    zenith_night: [0.04, 0.09, 0.24],
    horizon_morning: [0.99, 0.78, 0.58],
    horizon_day: [0.76, 0.94, 1.00],
    horizon_evening: [0.98, 0.52, 0.38],
    horizon_night: [0.10, 0.20, 0.40],
    sun_glow_morning: [1.0, 0.86, 0.52],
    sun_glow_day: [1.0, 0.96, 0.70],
    sun_glow_evening: [1.0, 0.56, 0.34],
    star_intensity: 1.0,
    heat_shimmer: 0.08,
    cloud_density: 0.40,
};

/// Mother-of-pearl & sea-glass turquoise porthole clock theme paired with Aquarium View.
pub fn aquarium_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.16, 0.62, 0.74),
        bezel_metallic: 0.54,
        face_color: Color::srgb(0.97, 0.99, 1.0),
        inner_ring_color: Color::srgb(0.74, 0.90, 0.94),
        major_tick_color: Color::srgb(0.06, 0.20, 0.36),
        minor_tick_color: Color::srgb(0.32, 0.52, 0.64),
        hour_numeral_color: Color::srgb(0.06, 0.19, 0.34),
        minute_numeral_color: Color::srgb(0.96, 0.98, 1.0),
        hour_hand_color: Color::srgb(0.07, 0.22, 0.42),
        minute_hand_color: Color::srgb(0.08, 0.58, 0.68),
        second_hand_color: Color::srgb(0.96, 0.38, 0.24),
        hour_hand_hint_color: Color::srgb(0.92, 0.36, 0.24),
        minute_hand_hint_color: Color::srgb(0.08, 0.64, 0.78),
        second_hand_hint_color: Color::srgb(0.18, 0.74, 0.50),
        center_cap_color: Color::srgb(0.96, 0.80, 0.32),
        hour_sector_color: Color::srgba(0.98, 0.66, 0.28, 0.32),
        minute_arc_color: Color::srgba(0.14, 0.72, 0.86, 0.38),
        spin_glint_color: Color::srgba(0.76, 0.98, 1.0, 0.86),
    }
}

/// World 4: Aquarium View plugin — looking through crystal aquarium glass with WGSL water,
/// caustic shafts, sandy seabed, glowing corals, bubbling pearl chest, multi-part fish, and jellyfish.
pub struct AquariumScenePlugin;

impl ClockScenePlugin for AquariumScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(AQUARIUM_SCENE_ID),
            title_i18n_key: "scene-aquarium-title".to_string(),
            description_i18n_key: "scene-aquarium-desc".to_string(),
            music_profile_id: "aquarium".to_string(),
            accent_rgb: [0.18, 0.70, 0.82],
        }
    }

    fn build_scene(&self, app: &mut App) {
        app.init_resource::<AquariumState>()
            .init_resource::<Assets<DesertMoonMaterial>>()
            .init_resource::<Assets<AquariumWaterMaterial>>()
            .init_resource::<Assets<AquariumSandMaterial>>()
            .init_resource::<Assets<AquariumCoralMaterial>>()
            .add_systems(
                Update,
                (
                    spawn_aquarium_scene,
                    animate_aquarium_sky_and_celestials,
                    animate_aquarium_water_and_sand,
                    animate_aquarium_reef_and_life,
                ),
            )
            .add_systems(
                PostUpdate,
                emit_aquarium_particles_and_feedback.before(crate::particles::ParticleSpawnSet),
            );
    }
}

#[derive(Resource, Default)]
struct AquariumState {
    bubble_timer: f32,
    mote_timer: f32,
    celebration_aura: f32,
    wrong_dim: f32,
}

#[derive(Component)]
struct AquariumSceneRoot;

#[derive(Component)]
struct AquariumSkyBackdrop;

#[derive(Component)]
struct AquariumSunDisc;

#[derive(Component)]
struct AquariumSunCorona;

#[derive(Component)]
struct AquariumSunHalo;

#[derive(Component)]
struct AquariumMoonCrescent;

#[derive(Component)]
struct AquariumDistantReef;

#[derive(Component)]
struct AquariumWaterVolume;

#[derive(Component)]
struct AquariumSandLayer {
    wave_freq: f32,
    wave_phase: f32,
    distance_haze: f32,
    depth_index: u8,
}

#[derive(Component)]
struct AquariumPearlGlow;

#[derive(Component)]
struct AquariumPearlOrb;

#[derive(Component)]
struct AquariumKelp {
    base_angle: f32,
    sway_phase: f32,
    sway_amp: f32,
    is_back: bool,
}

#[derive(Component)]
struct AquariumCoral {
    day_rgb: [f32; 3],
    tip_rgb: [f32; 3],
    biolum_rgb: [f32; 3],
    shade_rgb: [f32; 3],
    phase: f32,
    pore_scale: f32,
}

#[derive(Component)]
struct AquariumCoralHalo {
    phase: f32,
    rgb: [f32; 3],
    base_scale: f32,
}

#[derive(Component)]
struct AquariumFish {
    base_y: f32,
    speed: f32,
    direction: f32,
    phase: f32,
    scale: f32,
    bob_amp: f32,
    is_bg: bool,
}

#[derive(Component)]
struct AquariumFishTail {
    phase: f32,
    wag_speed: f32,
}

#[derive(Component)]
struct AquariumJellyfish {
    base_x: f32,
    base_y: f32,
    phase: f32,
    base_scale: f32,
    rgb: [f32; 3],
}

#[derive(Component)]
struct AquariumJellyGlow {
    phase: f32,
    rgb: [f32; 3],
}

#[allow(clippy::too_many_arguments)]
fn spawn_aquarium_scene(
    mut commands: Commands,
    mut spawn_events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut moon_mats: ResMut<Assets<DesertMoonMaterial>>,
    mut water_mats: ResMut<Assets<AquariumWaterMaterial>>,
    mut sand_mats: ResMut<Assets<AquariumSandMaterial>>,
    mut coral_mats: ResMut<Assets<AquariumCoralMaterial>>,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
    mut state: ResMut<AquariumState>,
) {
    let should_spawn = spawn_events
        .read()
        .any(|ev| ev.0.as_str() == AQUARIUM_SCENE_ID);
    if !should_spawn {
        return;
    }

    *theme = aquarium_clock_theme();
    *extras = ClockVisualExtras {
        hand_style: ClockHandStyle::Nautical,
        dial_style: ClockDialStyle::AquariumPearl,
        // Gentle aqua-pearl internal glow keeps dark-navy numerals crystal clear at night.
        night_face_backlight: LinearRgba::rgb(0.36, 0.46, 0.50),
        ..default()
    };
    *state = AquariumState::default();
    let layer = RenderLayers::layer(SCENE_2D_LAYER);

    let sun_halo_mesh = meshes.add(build_radial_glow_mesh(98.0, 32));
    let pearl_glow_mesh = meshes.add(build_radial_glow_mesh(54.0, 28));
    let coral_glow_mesh = meshes.add(build_radial_glow_mesh(58.0, 28));
    let jelly_glow_mesh = meshes.add(build_radial_glow_mesh(48.0, 28));

    let kelp_tall_mesh = meshes.add(build_kelp_ribbon_mesh(24.0, 235.0, 22.0, 18));
    let kelp_short_mesh = meshes.add(build_kelp_ribbon_mesh(18.0, 155.0, 16.0, 14));
    let coral_fan_mesh = meshes.add(build_coral_branch_mesh(66.0, 96.0, 0.25, 16));
    let coral_stag_mesh = meshes.add(build_coral_branch_mesh(52.0, 112.0, 0.08, 16));

    // Shared multi-part tropical fish geometry (body, dorsal fin, tail fin, eye sclera & pupil).
    let hero_body_mesh = meshes.add(build_svg_polygon_mesh(
        "M 30 0 Q 16 19 -14 14 Q -24 6 -24 0 Q -24 -6 -14 -14 Q 16 -19 30 0 Z",
        10,
    ));
    let hero_stripe_mesh = meshes.add(build_svg_polygon_mesh(
        "M 6 14 L -3 14 L -5 -14 L 4 -14 Z",
        4,
    ));
    let hero_stripe2_mesh = meshes.add(build_svg_polygon_mesh(
        "M -9 12 L -15 11 L -16 -11 L -10 -12 Z",
        4,
    ));
    let hero_dorsal_mesh = meshes.add(build_svg_polygon_mesh(
        "M 10 12 Q -2 28 -18 16 L -12 10 Z",
        6,
    ));
    let hero_tail_mesh = meshes.add(build_svg_polygon_mesh(
        "M 0 0 L -18 17 Q -12 0 -18 -17 Z",
        6,
    ));
    let eye_sclera_mesh = meshes.add(Circle::new(4.3));
    let eye_pupil_mesh = meshes.add(Circle::new(2.3));
    let bg_fish_mesh = meshes.add(build_svg_polygon_mesh(
        "M 14 0 Q 7 8 -6 5 L -14 9 L -11 0 L -14 -9 L -6 -5 Q 7 -8 14 0 Z",
        6,
    ));

    let jelly_bell_mesh = meshes.add(build_svg_polygon_mesh(
        "M -22 0 Q -22 26 0 28 Q 22 26 22 0 Q 10 -4 0 2 Q -10 -4 -22 0 Z",
        10,
    ));
    let jelly_tentacle_mesh = meshes.add(build_svg_polygon_mesh(
        "M -2 0 Q -6 -18 2 -36 Q 6 -52 -2 -66 Q -5 -52 -1 -36 Q 3 -18 2 0 Z",
        6,
    ));

    commands
        .spawn((
            Name::new("AquariumSceneRoot"),
            SceneRoot,
            AquariumSceneRoot,
            Transform::default(),
            Visibility::Visible,
            layer.clone(),
        ))
        .with_children(|root| {
            // 1. Outdoor WGSL Diurnal Sky seen vividly through the aquarium back glass.
            let sky_mat = sky_mats.add(DiurnalSkyMaterial::default());
            root.spawn((
                AquariumSkyBackdrop,
                Mesh2d(meshes.add(Rectangle::new(SKY_W, SKY_H))),
                MeshMaterial2d(sky_mat),
                Transform::from_xyz(0.0, 0.0, -50.0),
                layer.clone(),
            ));

            // 2. Layered Sun (smooth radial halo + rotating corona + disc) & WGSL Crescent Moon.
            root.spawn((
                AquariumSunHalo,
                Mesh2d(sun_halo_mesh),
                MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                    1.0, 0.94, 0.64, 0.44,
                )))),
                Transform::from_xyz(0.0, 240.0, -47.0),
                layer.clone(),
            ));
            root.spawn((
                AquariumSunCorona,
                Mesh2d(meshes.add(build_star_mesh(16, 68.0, 46.0))),
                MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                    1.0, 0.90, 0.46, 0.36,
                )))),
                Transform::from_xyz(0.0, 240.0, -46.5),
                layer.clone(),
            ));
            root.spawn((
                AquariumSunDisc,
                Mesh2d(meshes.add(Circle::new(42.0))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.97, 0.78))),
                ),
                Transform::from_xyz(0.0, 240.0, -46.0),
                layer.clone(),
            ));

            let moon_mat = moon_mats.add(DesertMoonMaterial {
                data: DesertMoonUniform {
                    base_color: LinearRgba::rgb(0.94, 0.99, 0.96),
                    halo_color: LinearRgba::rgb(0.58, 0.88, 1.0),
                    params: Vec4::new(1.0, 0.0, 0.0, 0.0),
                },
            });
            root.spawn((
                AquariumMoonCrescent,
                Mesh2d(meshes.add(Rectangle::new(116.0, 116.0))),
                MeshMaterial2d(moon_mat),
                Transform::from_xyz(0.0, -240.0, -46.0),
                layer.clone(),
            ));

            // 3. Distant hazy underwater reef silhouette ridge.
            let far_reef = meshes.add(build_horizon_ribbon_mesh(SKY_W, -430.0, 96, |u| {
                -196.0
                    + 28.0 * (u * TAU * 3.8 + 0.5).sin().abs()
                    + 18.0 * (u * TAU * 9.5 + 1.2).cos()
            }));
            root.spawn((
                AquariumDistantReef,
                Mesh2d(far_reef),
                MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                    0.10, 0.42, 0.56, 0.62,
                )))),
                Transform::from_xyz(0.0, 0.0, -38.0),
                layer.clone(),
            ));

            // 4. WGSL Translucent Water Volume, Shimmering Surface Meniscus & Caustic Shafts.
            root.spawn((
                AquariumWaterVolume,
                Mesh2d(meshes.add(Rectangle::new(SKY_W, 740.0))),
                MeshMaterial2d(water_mats.add(AquariumWaterMaterial::default())),
                Transform::from_xyz(0.0, -22.0, -34.0),
                layer.clone(),
            ));

            // 5. Two Parallax WGSL Sandy Seabed Hills with animated caustic webs.
            let back_sand = meshes.add(build_horizon_ribbon_mesh(SKY_W, -430.0, 96, |u| {
                -244.0 + 22.0 * (u * TAU * 1.6 + 0.3).sin() + 10.0 * (u * TAU * 3.8 + 1.4).cos()
            }));
            root.spawn((
                AquariumSandLayer {
                    wave_freq: 1.6,
                    wave_phase: 0.3,
                    distance_haze: 0.24,
                    depth_index: 0,
                },
                Mesh2d(back_sand),
                MeshMaterial2d(sand_mats.add(AquariumSandMaterial::default())),
                Transform::from_xyz(0.0, 0.0, -24.0),
                layer.clone(),
            ));

            let front_sand = meshes.add(build_horizon_ribbon_mesh(SKY_W, -440.0, 96, |u| {
                -286.0 + 18.0 * (u * TAU * 2.1 + 1.9).sin() + 8.0 * (u * TAU * 4.5 + 0.4).cos()
            }));
            root.spawn((
                AquariumSandLayer {
                    wave_freq: 2.1,
                    wave_phase: 1.9,
                    distance_haze: 0.08,
                    depth_index: 1,
                },
                Mesh2d(front_sand),
                MeshMaterial2d(sand_mats.add(AquariumSandMaterial::default())),
                Transform::from_xyz(0.0, 0.0, -16.0),
                layer.clone(),
            ));

            // Smooth river pebbles resting on the seabed.
            for &(px, py, rx, ry, col) in &[
                (
                    -435.0_f32,
                    -310.0_f32,
                    26.0_f32,
                    13.0_f32,
                    Color::srgb(0.42, 0.54, 0.62),
                ),
                (-348.0, -318.0, 20.0, 11.0, Color::srgb(0.64, 0.52, 0.44)),
                (-215.0, -324.0, 17.0, 9.0, Color::srgb(0.48, 0.60, 0.64)),
                (218.0, -322.0, 18.0, 10.0, Color::srgb(0.60, 0.52, 0.46)),
                (362.0, -314.0, 26.0, 13.0, Color::srgb(0.40, 0.52, 0.60)),
                (452.0, -308.0, 22.0, 11.0, Color::srgb(0.68, 0.56, 0.46)),
            ] {
                root.spawn((
                    Mesh2d(meshes.add(Ellipse::new(rx, ry))),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(col))),
                    Transform::from_xyz(px, py, -15.4),
                    layer.clone(),
                ));
            }

            // 6. Sunken Reef Arch + Bubbling Pearl Treasure Chest (safe 60% center focal anchor!).
            root.spawn((
                Mesh2d(meshes.add(build_svg_polygon_mesh(
                    "M -104 0 Q -110 62 -52 80 Q 0 92 52 80 Q 110 62 104 0 \
                     L 68 0 Q 64 44 26 52 Q 0 58 -26 52 Q -64 44 -68 0 Z",
                    10,
                ))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.26, 0.36, 0.42))),
                ),
                Transform::from_xyz(0.0, -314.0, -15.2),
                layer.clone(),
            ));
            // Chest base (warm timber + brass bands).
            root.spawn((
                Mesh2d(meshes.add(Rectangle::new(56.0, 28.0))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.46, 0.28, 0.14))),
                ),
                Transform::from_xyz(0.0, -296.0, -14.4),
                layer.clone(),
            ));
            for bx in [-18.0_f32, 18.0_f32] {
                root.spawn((
                    Mesh2d(meshes.add(Rectangle::new(6.0, 30.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.88, 0.70, 0.24))),
                    ),
                    Transform::from_xyz(bx, -296.0, -14.2),
                    layer.clone(),
                ));
            }
            // Open curved chest lid tilted back.
            root.spawn((
                Mesh2d(meshes.add(build_svg_polygon_mesh(
                    "M -28 0 Q -26 18 0 20 Q 26 18 28 0 Z",
                    8,
                ))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.38, 0.22, 0.11))),
                ),
                Transform::from_xyz(0.0, -281.0, -14.6),
                layer.clone(),
            ));
            // Soft warm-gold glowing pearl aura + lustrous white pearl orb (main aerator!).
            root.spawn((
                AquariumPearlGlow,
                Mesh2d(pearl_glow_mesh),
                MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                    1.0, 0.90, 0.56, 0.24,
                )))),
                Transform::from_xyz(0.0, -279.0, -14.1),
                layer.clone(),
            ));
            root.spawn((
                AquariumPearlOrb,
                Mesh2d(meshes.add(Circle::new(10.5))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.99, 0.98, 0.92))),
                ),
                Transform::from_xyz(0.0, -280.0, -13.8),
                layer.clone(),
            ));

            // 7. Multi-Layer Swaying Kelp & Seagrass (darker back ribbons + bright front ribbons).
            let kelp_specs: [(f32, f32, f32, f32, bool, bool); 10] = [
                (-515.0, -310.0, 1.08, 0.0, true, true),
                (-468.0, -314.0, 0.96, 1.1, false, true),
                (-408.0, -316.0, 0.80, 2.2, true, false),
                (-338.0, -312.0, 0.92, 0.7, false, true),
                (-302.0, -318.0, 0.68, 3.1, true, false),
                (306.0, -318.0, 0.70, 1.7, true, false),
                (342.0, -312.0, 0.94, 2.6, false, true),
                (412.0, -316.0, 0.82, 0.4, true, false),
                (472.0, -312.0, 0.98, 1.9, false, true),
                (520.0, -308.0, 1.10, 3.4, true, true),
            ];
            for &(kx, ky, sc, phase, is_back, is_tall) in &kelp_specs {
                let col = if is_back {
                    Color::srgb(0.08, 0.44, 0.34)
                } else {
                    Color::srgb(0.16, 0.68, 0.46)
                };
                let kz = if is_back { -18.0 } else { -9.2 };
                root.spawn((
                    AquariumKelp {
                        base_angle: (phase.sin()) * 0.08,
                        sway_phase: phase,
                        sway_amp: if is_back { 0.065 } else { 0.095 },
                        is_back,
                    },
                    Mesh2d(if is_tall {
                        kelp_tall_mesh.clone()
                    } else {
                        kelp_short_mesh.clone()
                    }),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(col))),
                    Transform::from_xyz(kx, ky, kz).with_scale(Vec3::splat(sc)),
                    layer.clone(),
                ));
            }

            // 8. Sculpted WGSL Branching Corals & Fluorescent Night Halos (safe 60% + outer edges).
            struct CoralSpec {
                x: f32,
                y: f32,
                sc: f32,
                tilt: f32,
                is_fan: bool,
                day_rgb: [f32; 3],
                tip_rgb: [f32; 3],
                biolum_rgb: [f32; 3],
                shade_rgb: [f32; 3],
                phase: f32,
                pore_scale: f32,
            }
            let corals: [CoralSpec; 8] = [
                CoralSpec {
                    x: -475.0,
                    y: -308.0,
                    sc: 0.96,
                    tilt: 0.08,
                    is_fan: true,
                    day_rgb: [0.76, 0.34, 0.78],
                    tip_rgb: [0.98, 0.68, 0.96],
                    biolum_rgb: [0.80, 0.42, 1.0],
                    shade_rgb: [0.34, 0.14, 0.42],
                    phase: 0.3,
                    pore_scale: 1.2,
                },
                CoralSpec {
                    x: -362.0,
                    y: -312.0,
                    sc: 1.05,
                    tilt: -0.06,
                    is_fan: false,
                    day_rgb: [0.94, 0.38, 0.34],
                    tip_rgb: [1.0, 0.72, 0.48],
                    biolum_rgb: [1.0, 0.36, 0.56],
                    shade_rgb: [0.44, 0.14, 0.20],
                    phase: 1.1,
                    pore_scale: 1.0,
                },
                CoralSpec {
                    x: -252.0,
                    y: -312.0,
                    sc: 0.88,
                    tilt: 0.10,
                    is_fan: true,
                    day_rgb: [0.96, 0.58, 0.22],
                    tip_rgb: [1.0, 0.88, 0.44],
                    biolum_rgb: [1.0, 0.74, 0.28],
                    shade_rgb: [0.46, 0.24, 0.12],
                    phase: 2.0,
                    pore_scale: 1.4,
                },
                CoralSpec {
                    x: -178.0,
                    y: -314.0,
                    sc: 0.72,
                    tilt: -0.09,
                    is_fan: false,
                    day_rgb: [0.22, 0.74, 0.68],
                    tip_rgb: [0.68, 1.0, 0.92],
                    biolum_rgb: [0.22, 1.0, 0.86],
                    shade_rgb: [0.08, 0.34, 0.36],
                    phase: 2.8,
                    pore_scale: 1.1,
                },
                CoralSpec {
                    x: 182.0,
                    y: -314.0,
                    sc: 0.76,
                    tilt: 0.08,
                    is_fan: false,
                    day_rgb: [0.94, 0.42, 0.62],
                    tip_rgb: [1.0, 0.78, 0.86],
                    biolum_rgb: [1.0, 0.46, 0.78],
                    shade_rgb: [0.44, 0.16, 0.30],
                    phase: 3.5,
                    pore_scale: 1.1,
                },
                CoralSpec {
                    x: 256.0,
                    y: -310.0,
                    sc: 0.92,
                    tilt: -0.08,
                    is_fan: true,
                    day_rgb: [0.24, 0.68, 0.86],
                    tip_rgb: [0.70, 0.96, 1.0],
                    biolum_rgb: [0.32, 0.90, 1.0],
                    shade_rgb: [0.08, 0.28, 0.44],
                    phase: 4.3,
                    pore_scale: 1.3,
                },
                CoralSpec {
                    x: 368.0,
                    y: -310.0,
                    sc: 1.06,
                    tilt: 0.07,
                    is_fan: false,
                    day_rgb: [0.98, 0.54, 0.28],
                    tip_rgb: [1.0, 0.86, 0.48],
                    biolum_rgb: [1.0, 0.62, 0.28],
                    shade_rgb: [0.46, 0.20, 0.12],
                    phase: 5.0,
                    pore_scale: 1.0,
                },
                CoralSpec {
                    x: 478.0,
                    y: -308.0,
                    sc: 0.96,
                    tilt: -0.08,
                    is_fan: true,
                    day_rgb: [0.64, 0.38, 0.88],
                    tip_rgb: [0.92, 0.74, 1.0],
                    biolum_rgb: [0.72, 0.48, 1.0],
                    shade_rgb: [0.28, 0.16, 0.46],
                    phase: 5.8,
                    pore_scale: 1.3,
                },
            ];

            for (ci, spec) in corals.iter().enumerate() {
                let cz = -12.4 + (ci % 3) as f32 * 0.6;
                root.spawn((
                    AquariumCoralHalo {
                        phase: spec.phase,
                        rgb: spec.biolum_rgb,
                        base_scale: spec.sc,
                    },
                    Mesh2d(coral_glow_mesh.clone()),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                        spec.biolum_rgb[0],
                        spec.biolum_rgb[1],
                        spec.biolum_rgb[2],
                        0.0,
                    )))),
                    Transform::from_xyz(spec.x, spec.y + 44.0 * spec.sc, cz - 0.3)
                        .with_scale(Vec3::splat(spec.sc)),
                    layer.clone(),
                ));

                root.spawn((
                    AquariumCoral {
                        day_rgb: spec.day_rgb,
                        tip_rgb: spec.tip_rgb,
                        biolum_rgb: spec.biolum_rgb,
                        shade_rgb: spec.shade_rgb,
                        phase: spec.phase,
                        pore_scale: spec.pore_scale,
                    },
                    Mesh2d(if spec.is_fan {
                        coral_fan_mesh.clone()
                    } else {
                        coral_stag_mesh.clone()
                    }),
                    MeshMaterial2d(coral_mats.add(AquariumCoralMaterial::default())),
                    Transform::from_xyz(spec.x, spec.y, cz)
                        .with_rotation(Quat::from_rotation_z(spec.tilt))
                        .with_scale(Vec3::splat(spec.sc)),
                    layer.clone(),
                ));
            }

            // 9. Distant background school of tiny shimmering fish for depth.
            let school_specs: [(f32, f32, f32, f32, f32); 4] = [
                (-310.0, 96.0, 34.0, 1.0, 0.2),
                (-276.0, 118.0, 32.0, 1.0, 1.0),
                (290.0, 146.0, 30.0, -1.0, 2.3),
                (245.0, -110.0, 36.0, -1.0, 3.6),
            ];
            for &(fx, fy, speed, dir, phase) in &school_specs {
                root.spawn((
                    AquariumFish {
                        base_y: fy,
                        speed,
                        direction: dir,
                        phase,
                        scale: 0.72,
                        bob_amp: 8.0,
                        is_bg: true,
                    },
                    Mesh2d(bg_fish_mesh.clone()),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                        0.66, 0.90, 0.96, 0.62,
                    )))),
                    Transform::from_xyz(fx, fy, -14.5).with_scale(Vec3::new(0.72 * dir, 0.72, 1.0)),
                    layer.clone(),
                ));
            }

            // 10. Expressive Multi-Part Tropical Hero Fish (striped body, dorsal fin, wagging tail, eye!).
            struct FishSpec {
                x: f32,
                y: f32,
                speed: f32,
                dir: f32,
                phase: f32,
                scale: f32,
                body: Color,
                stripe: Color,
                fin: Color,
            }
            let hero_fish: [FishSpec; 6] = [
                // Clownfish (bright orange with crisp white bands)
                FishSpec {
                    x: -340.0,
                    y: 168.0,
                    speed: 52.0,
                    dir: 1.0,
                    phase: 0.0,
                    scale: 1.06,
                    body: Color::srgb(0.98, 0.44, 0.12),
                    stripe: Color::srgb(0.99, 0.99, 0.98),
                    fin: Color::srgb(1.0, 0.64, 0.22),
                },
                // Royal Blue Tang (deep sapphire + sunny yellow tail/fin)
                FishSpec {
                    x: 320.0,
                    y: -148.0,
                    speed: 46.0,
                    dir: -1.0,
                    phase: 1.4,
                    scale: 0.96,
                    body: Color::srgb(0.14, 0.48, 0.94),
                    stripe: Color::srgb(0.08, 0.14, 0.30),
                    fin: Color::srgb(0.98, 0.86, 0.18),
                },
                // Golden Butterflyfish
                FishSpec {
                    x: -180.0,
                    y: -212.0,
                    speed: 58.0,
                    dir: 1.0,
                    phase: 2.7,
                    scale: 0.88,
                    body: Color::srgb(0.98, 0.82, 0.20),
                    stripe: Color::srgb(0.24, 0.20, 0.14),
                    fin: Color::srgb(1.0, 0.94, 0.56),
                },
                // Turquoise Angelfish
                FishSpec {
                    x: 240.0,
                    y: 204.0,
                    speed: 42.0,
                    dir: -1.0,
                    phase: 3.9,
                    scale: 0.86,
                    body: Color::srgb(0.18, 0.82, 0.78),
                    stripe: Color::srgb(0.96, 0.98, 1.0),
                    fin: Color::srgb(0.12, 0.58, 0.74),
                },
                // Coral Chromis
                FishSpec {
                    x: -440.0,
                    y: -48.0,
                    speed: 50.0,
                    dir: 1.0,
                    phase: 4.8,
                    scale: 0.82,
                    body: Color::srgb(0.96, 0.38, 0.58),
                    stripe: Color::srgb(1.0, 0.86, 0.90),
                    fin: Color::srgb(1.0, 0.62, 0.44),
                },
                // Sunset Anthias
                FishSpec {
                    x: 410.0,
                    y: 66.0,
                    speed: 48.0,
                    dir: -1.0,
                    phase: 5.5,
                    scale: 0.80,
                    body: Color::srgb(0.98, 0.56, 0.28),
                    stripe: Color::srgb(0.96, 0.30, 0.52),
                    fin: Color::srgb(1.0, 0.80, 0.30),
                },
            ];
            let sclera_mat = color_mats.add(ColorMaterial::from_color(Color::WHITE));
            let pupil_mat =
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.06, 0.08, 0.14)));

            for (fi, spec) in hero_fish.iter().enumerate() {
                let z = -8.0 + (fi % 3) as f32 * 0.6;
                let fin_mat = color_mats.add(ColorMaterial::from_color(spec.fin));
                let stripe_mat = color_mats.add(ColorMaterial::from_color(spec.stripe));
                root.spawn((
                    AquariumFish {
                        base_y: spec.y,
                        speed: spec.speed,
                        direction: spec.dir,
                        phase: spec.phase,
                        scale: spec.scale,
                        bob_amp: 14.0,
                        is_bg: false,
                    },
                    Mesh2d(hero_body_mesh.clone()),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(spec.body))),
                    Transform::from_xyz(spec.x, spec.y, z).with_scale(Vec3::new(
                        spec.scale * spec.dir,
                        spec.scale,
                        1.0,
                    )),
                    layer.clone(),
                ))
                .with_children(|fish| {
                    // Decorative body stripes.
                    fish.spawn((
                        Mesh2d(hero_stripe_mesh.clone()),
                        MeshMaterial2d(stripe_mat.clone()),
                        Transform::from_xyz(0.0, 0.0, 0.12),
                        layer.clone(),
                    ));
                    fish.spawn((
                        Mesh2d(hero_stripe2_mesh.clone()),
                        MeshMaterial2d(stripe_mat),
                        Transform::from_xyz(0.0, 0.0, 0.12),
                        layer.clone(),
                    ));
                    // Dorsal fin.
                    fish.spawn((
                        Mesh2d(hero_dorsal_mesh.clone()),
                        MeshMaterial2d(fin_mat.clone()),
                        Transform::from_xyz(0.0, 0.0, -0.08),
                        layer.clone(),
                    ));
                    // Wagging tail fin.
                    fish.spawn((
                        AquariumFishTail {
                            phase: spec.phase,
                            wag_speed: 6.8 + fi as f32 * 0.4,
                        },
                        Mesh2d(hero_tail_mesh.clone()),
                        MeshMaterial2d(fin_mat),
                        Transform::from_xyz(-20.0, 0.0, -0.10),
                        layer.clone(),
                    ));
                    // Expressive glossy eye (sclera + pupil).
                    fish.spawn((
                        Mesh2d(eye_sclera_mesh.clone()),
                        MeshMaterial2d(sclera_mat.clone()),
                        Transform::from_xyz(14.5, 4.2, 0.22),
                        layer.clone(),
                    ));
                    fish.spawn((
                        Mesh2d(eye_pupil_mesh.clone()),
                        MeshMaterial2d(pupil_mat.clone()),
                        Transform::from_xyz(15.6, 4.2, 0.28),
                        layer.clone(),
                    ));
                });
            }

            // 11. Two Graceful Nighttime Moon Jellyfish with soft glowing radial auras.
            for &(jx, jy, sc, phase, rgb) in &[
                (-286.0_f32, 34.0_f32, 0.96_f32, 0.4_f32, [0.46, 0.90, 1.0]),
                (292.0, -18.0, 0.84, 2.7, [0.80, 0.58, 1.0]),
            ] {
                root.spawn((
                    AquariumJellyGlow { phase, rgb },
                    Mesh2d(jelly_glow_mesh.clone()),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                        rgb[0], rgb[1], rgb[2], 0.0,
                    )))),
                    Transform::from_xyz(jx, jy + 8.0, -6.8).with_scale(Vec3::splat(sc)),
                    layer.clone(),
                ));
                root.spawn((
                    AquariumJellyfish {
                        base_x: jx,
                        base_y: jy,
                        phase,
                        base_scale: sc,
                        rgb,
                    },
                    Mesh2d(jelly_bell_mesh.clone()),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                        rgb[0], rgb[1], rgb[2], 0.0,
                    )))),
                    Transform::from_xyz(jx, jy, -6.5).with_scale(Vec3::splat(sc)),
                    layer.clone(),
                ))
                .with_children(|jelly| {
                    for &tx in &[-10.0_f32, 0.0_f32, 10.0_f32] {
                        jelly.spawn((
                            Mesh2d(jelly_tentacle_mesh.clone()),
                            MeshMaterial2d(color_mats.add(ColorMaterial::from_color(
                                Color::srgba(rgb[0], rgb[1], rgb[2], 0.36),
                            ))),
                            Transform::from_xyz(tx, 0.0, -0.1),
                            layer.clone(),
                        ));
                    }
                });
            }

            // 12. Soft Feathered Diagonal Aquarium Glass Sheen & Sleek Rim Frame (center crystal clear!).
            let wide_sheen = meshes.add(build_glass_sheen_mesh(62.0, 960.0));
            let thin_sheen = meshes.add(build_glass_sheen_mesh(28.0, 960.0));
            for &(gx, is_wide) in &[(-520.0_f32, true), (-456.0, false), (484.0, true)] {
                root.spawn((
                    Mesh2d(if is_wide {
                        wide_sheen.clone()
                    } else {
                        thin_sheen.clone()
                    }),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                        0.92, 0.99, 1.0, 0.14,
                    )))),
                    Transform::from_xyz(gx, 0.0, 3.6).with_rotation(Quat::from_rotation_z(-0.24)),
                    layer.clone(),
                ));
            }
            for ry in [-354.0_f32, 354.0_f32] {
                root.spawn((
                    Mesh2d(meshes.add(Rectangle::new(SKY_W, 14.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.10, 0.22, 0.30))),
                    ),
                    Transform::from_xyz(0.0, ry, 4.0),
                    layer.clone(),
                ));
            }
        });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_aquarium_sky_and_celestials(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    state: Res<AquariumState>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut moon_mats: ResMut<Assets<DesertMoonMaterial>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    sky_q: Query<&MeshMaterial2d<DiurnalSkyMaterial>, With<AquariumSkyBackdrop>>,
    mut sun_q: Query<
        (&mut Transform, &mut Visibility),
        (
            With<AquariumSunDisc>,
            Without<AquariumSunCorona>,
            Without<AquariumSunHalo>,
            Without<AquariumMoonCrescent>,
        ),
    >,
    mut corona_q: Query<
        (
            &mut Transform,
            &mut Visibility,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            With<AquariumSunCorona>,
            Without<AquariumSunDisc>,
            Without<AquariumSunHalo>,
            Without<AquariumMoonCrescent>,
        ),
    >,
    mut halo_q: Query<
        (
            &mut Transform,
            &mut Visibility,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            With<AquariumSunHalo>,
            Without<AquariumSunDisc>,
            Without<AquariumSunCorona>,
            Without<AquariumMoonCrescent>,
        ),
    >,
    mut moon_q: Query<
        (
            &mut Transform,
            &mut Visibility,
            &MeshMaterial2d<DesertMoonMaterial>,
        ),
        (
            With<AquariumMoonCrescent>,
            Without<AquariumSunDisc>,
            Without<AquariumSunCorona>,
            Without<AquariumSunHalo>,
        ),
    >,
) {
    if active_scene.current.as_str() != AQUARIUM_SCENE_ID {
        return;
    }

    let d = clock.diurnal;
    let w = d.weights;
    let t = time.elapsed_secs();

    let sun_x = d.sun.azimuth_x * ARC_RX;
    let sun_y = HORIZON_Y + d.sun.elevation * ARC_RY;
    let moon_x = d.moon.azimuth_x * ARC_RX;
    let moon_y = HORIZON_Y + d.moon.elevation * ARC_RY;

    for handle in &sky_q {
        if let Some(mut mat) = sky_mats.get_mut(&handle.0) {
            mat.data = AQUARIUM_SKY_PALETTE.evaluate_uniform(
                &d,
                t,
                state.celebration_aura,
                SKY_W,
                SKY_H,
                ARC_RX,
                ARC_RY,
                HORIZON_Y,
            );
        }
    }

    let sun_vis = if d.sun.elevation > -0.18 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    let sun_alpha = ((d.sun.elevation + 0.12) / 0.35).clamp(0.0, 1.0);

    for (mut tr, mut vis) in &mut sun_q {
        tr.translation.x = sun_x;
        tr.translation.y = sun_y;
        *vis = sun_vis;
    }
    for (mut tr, mut vis, mat_h) in &mut corona_q {
        tr.translation.x = sun_x;
        tr.translation.y = sun_y;
        tr.rotation = Quat::from_rotation_z(t * 0.22);
        tr.scale = Vec3::splat(1.0 + 0.06 * (t * 2.1).sin() + state.celebration_aura * 0.18);
        *vis = sun_vis;
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = blend_phase_color(
                w,
                [1.0, 0.84, 0.46],
                [1.0, 0.94, 0.62],
                [1.0, 0.56, 0.34],
                [0.8, 0.8, 0.8],
            )
            .with_alpha(0.38 * sun_alpha);
        }
    }
    for (mut tr, mut vis, mat_h) in &mut halo_q {
        tr.translation.x = sun_x;
        tr.translation.y = sun_y;
        tr.scale = Vec3::splat(1.16 + 0.08 * (t * 1.4).cos());
        *vis = sun_vis;
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = blend_phase_color(
                w,
                [1.0, 0.86, 0.56],
                [1.0, 0.96, 0.74],
                [1.0, 0.58, 0.38],
                [0.6, 0.8, 0.9],
            )
            .with_alpha(0.46 * sun_alpha);
        }
    }

    let moon_alpha = ((d.moon.elevation + 0.10) / 0.30).clamp(0.0, 1.0);
    let moon_vis = if d.moon.elevation > -0.15 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for (mut tr, mut vis, mat_h) in &mut moon_q {
        tr.translation.x = moon_x;
        tr.translation.y = moon_y;
        *vis = moon_vis;
        if let Some(mut mat) = moon_mats.get_mut(&mat_h.0) {
            mat.data.params = Vec4::new(moon_alpha, t, d.daylight_factor, state.celebration_aura);
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_aquarium_water_and_sand(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    state: Res<AquariumState>,
    mut water_mats: ResMut<Assets<AquariumWaterMaterial>>,
    mut sand_mats: ResMut<Assets<AquariumSandMaterial>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    reef_q: Query<&MeshMaterial2d<ColorMaterial>, With<AquariumDistantReef>>,
    water_q: Query<&MeshMaterial2d<AquariumWaterMaterial>, With<AquariumWaterVolume>>,
    sand_q: Query<(&AquariumSandLayer, &MeshMaterial2d<AquariumSandMaterial>)>,
) {
    if active_scene.current.as_str() != AQUARIUM_SCENE_ID {
        return;
    }

    let d = clock.diurnal;
    let w = d.weights;
    let t = time.elapsed_secs();
    let active_body = if d.daylight_factor >= 0.35 {
        d.sun
    } else {
        d.moon
    };

    // Distant hazy underwater coral ridge color.
    let reef_col = blend_phase_color(
        w,
        [0.18, 0.44, 0.58],
        [0.10, 0.46, 0.62],
        [0.24, 0.24, 0.46],
        [0.04, 0.13, 0.26],
    )
    .with_alpha(0.64);
    for mat_h in &reef_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = reef_col;
        }
    }

    // WGSL water volume, surface meniscus & refracted caustic shafts.
    let shallow = blend_phase_color(
        w,
        [0.44, 0.76, 0.88],
        [0.20, 0.78, 0.94],
        [0.48, 0.38, 0.64],
        [0.06, 0.22, 0.44],
    )
    .to_linear();
    let deep = blend_phase_color(
        w,
        [0.12, 0.38, 0.54],
        [0.06, 0.38, 0.56],
        [0.14, 0.16, 0.36],
        [0.02, 0.10, 0.24],
    )
    .to_linear();
    let caustic = blend_phase_color(
        w,
        [1.0, 0.92, 0.74],
        [0.86, 0.99, 1.0],
        [1.0, 0.74, 0.64],
        [0.48, 0.86, 0.98],
    )
    .to_linear();
    let surface = blend_phase_color(
        w,
        [1.0, 0.92, 0.80],
        [0.86, 0.98, 1.0],
        [1.0, 0.72, 0.66],
        [0.62, 0.88, 1.0],
    )
    .to_linear();
    for mat_h in &water_q {
        if let Some(mut mat) = water_mats.get_mut(&mat_h.0) {
            mat.data = AquariumWaterUniform {
                shallow_tint: shallow,
                deep_tint: deep,
                caustic_color: caustic,
                surface_color: surface,
                params: Vec4::new(
                    t,
                    d.daylight_factor,
                    active_body.azimuth_x,
                    state.celebration_aura,
                ),
                details: Vec4::new(state.wrong_dim, 0.052, 0.78, 0.0),
            };
        }
    }

    // WGSL sandy seabed mounds with dancing caustic web & pearl glow bounce.
    let night_factor = (1.0 - d.daylight_factor).clamp(0.0, 1.0);
    let pearl_glow = ((night_factor * 0.95 + w.evening * 0.52).clamp(0.0, 1.0)
        * (1.0 - state.wrong_dim * 0.65)
        + state.celebration_aura * 0.55)
        .clamp(0.0, 1.4);
    let lit_sand = blend_phase_color(
        w,
        [0.90, 0.78, 0.60],
        [0.92, 0.84, 0.62],
        [0.74, 0.56, 0.58],
        [0.24, 0.36, 0.44],
    )
    .to_linear();
    let shade_sand = blend_phase_color(
        w,
        [0.44, 0.46, 0.48],
        [0.42, 0.50, 0.50],
        [0.32, 0.28, 0.38],
        [0.08, 0.14, 0.24],
    )
    .to_linear();
    for (layer, mat_h) in &sand_q {
        if let Some(mut mat) = sand_mats.get_mut(&mat_h.0) {
            let dim = if layer.depth_index == 0 { 0.84 } else { 1.0 };
            mat.data = AquariumSandUniform {
                lit_sand: LinearRgba::rgb(
                    lit_sand.red * dim,
                    lit_sand.green * dim,
                    lit_sand.blue * dim,
                ),
                shade_sand: LinearRgba::rgb(
                    shade_sand.red * dim,
                    shade_sand.green * dim,
                    shade_sand.blue * dim,
                ),
                caustic_color: caustic,
                haze_color: deep,
                params: Vec4::new(
                    active_body.azimuth_x,
                    d.daylight_factor,
                    t,
                    state.celebration_aura,
                ),
                contour: Vec4::new(
                    layer.wave_freq,
                    layer.wave_phase,
                    layer.distance_haze,
                    if layer.depth_index == 1 {
                        pearl_glow
                    } else {
                        pearl_glow * 0.35
                    },
                ),
            };
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_aquarium_reef_and_life(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    mut state: ResMut<AquariumState>,
    mut coral_mats: ResMut<Assets<AquariumCoralMaterial>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    mut kelp_q: Query<
        (
            &AquariumKelp,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<AquariumFish>,
            Without<AquariumFishTail>,
            Without<AquariumCoralHalo>,
            Without<AquariumPearlGlow>,
            Without<AquariumJellyfish>,
            Without<AquariumJellyGlow>,
        ),
    >,
    coral_q: Query<(&AquariumCoral, &MeshMaterial2d<AquariumCoralMaterial>)>,
    mut coral_halo_q: Query<
        (
            &AquariumCoralHalo,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<AquariumKelp>,
            Without<AquariumFish>,
            Without<AquariumFishTail>,
            Without<AquariumPearlGlow>,
            Without<AquariumJellyfish>,
            Without<AquariumJellyGlow>,
        ),
    >,
    mut pearl_glow_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<AquariumPearlGlow>,
            Without<AquariumKelp>,
            Without<AquariumFish>,
            Without<AquariumFishTail>,
            Without<AquariumCoralHalo>,
            Without<AquariumJellyfish>,
            Without<AquariumJellyGlow>,
        ),
    >,
    mut fish_q: Query<
        (&AquariumFish, &mut Transform),
        (
            Without<AquariumKelp>,
            Without<AquariumFishTail>,
            Without<AquariumCoralHalo>,
            Without<AquariumPearlGlow>,
            Without<AquariumJellyfish>,
            Without<AquariumJellyGlow>,
        ),
    >,
    mut tail_q: Query<
        (&AquariumFishTail, &mut Transform),
        (
            Without<AquariumKelp>,
            Without<AquariumFish>,
            Without<AquariumCoralHalo>,
            Without<AquariumPearlGlow>,
            Without<AquariumJellyfish>,
            Without<AquariumJellyGlow>,
        ),
    >,
    mut jelly_q: Query<
        (
            &AquariumJellyfish,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<AquariumKelp>,
            Without<AquariumFish>,
            Without<AquariumFishTail>,
            Without<AquariumCoralHalo>,
            Without<AquariumPearlGlow>,
            Without<AquariumJellyGlow>,
        ),
    >,
    mut jelly_glow_q: Query<
        (
            &AquariumJellyGlow,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<AquariumKelp>,
            Without<AquariumFish>,
            Without<AquariumFishTail>,
            Without<AquariumCoralHalo>,
            Without<AquariumPearlGlow>,
            Without<AquariumJellyfish>,
        ),
    >,
) {
    if active_scene.current.as_str() != AQUARIUM_SCENE_ID {
        return;
    }

    let dt = time.delta_secs().min(0.05);
    let t = time.elapsed_secs();
    state.celebration_aura = (state.celebration_aura - dt * 0.60).max(0.0);
    state.wrong_dim = (state.wrong_dim - dt * 0.50).max(0.0);

    let d = clock.diurnal;
    let w = d.weights;
    let night_factor = (1.0 - d.daylight_factor).clamp(0.0, 1.0);
    let active_body = if d.daylight_factor >= 0.35 {
        d.sun
    } else {
        d.moon
    };
    let biolum_power = ((night_factor * 0.92 + w.evening * 0.45 + 0.06 * d.daylight_factor)
        .clamp(0.0, 1.0)
        * (1.0 - state.wrong_dim * 0.65)
        + state.celebration_aura * 0.55)
        .clamp(0.0, 1.4);

    // Swaying multi-layer kelp ribbons.
    let kelp_back = blend_phase_color(
        w,
        [0.10, 0.40, 0.36],
        [0.08, 0.46, 0.36],
        [0.10, 0.24, 0.32],
        [0.03, 0.16, 0.22],
    );
    let kelp_front = blend_phase_color(
        w,
        [0.18, 0.62, 0.44],
        [0.16, 0.70, 0.46],
        [0.16, 0.36, 0.40],
        [0.06, 0.26, 0.28],
    );
    for (kelp, mut tr, mat_h) in &mut kelp_q {
        let sway = (t * 1.35 + kelp.sway_phase).sin() * kelp.sway_amp;
        tr.rotation = Quat::from_rotation_z(kelp.base_angle + sway);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = if kelp.is_back { kelp_back } else { kelp_front };
        }
    }

    // WGSL branching corals with porous shading & night fluorescence.
    for (coral, mat_h) in &coral_q {
        if let Some(mut mat) = coral_mats.get_mut(&mat_h.0) {
            mat.data = AquariumCoralUniform {
                day_color: Color::srgb(coral.day_rgb[0], coral.day_rgb[1], coral.day_rgb[2])
                    .to_linear(),
                tip_color: Color::srgb(coral.tip_rgb[0], coral.tip_rgb[1], coral.tip_rgb[2])
                    .to_linear(),
                biolum_color: Color::srgb(
                    coral.biolum_rgb[0],
                    coral.biolum_rgb[1],
                    coral.biolum_rgb[2],
                )
                .to_linear(),
                shade_color: Color::srgb(
                    coral.shade_rgb[0],
                    coral.shade_rgb[1],
                    coral.shade_rgb[2],
                )
                .to_linear(),
                params: Vec4::new(d.daylight_factor, biolum_power, t, coral.phase),
                style: Vec4::new(
                    active_body.azimuth_x,
                    state.celebration_aura,
                    state.wrong_dim,
                    coral.pore_scale,
                ),
            };
        }
    }

    // Smooth radial fluorescent coral halos at night & celebration.
    for (halo, mut tr, mat_h) in &mut coral_halo_q {
        let pulse = 0.80 + 0.20 * (t * 1.9 + halo.phase).sin();
        tr.scale =
            Vec3::splat(halo.base_scale * (0.94 + 0.14 * pulse + state.celebration_aura * 0.22));
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let alpha = (0.46 * biolum_power * pulse).clamp(0.0, 0.78);
            mat.color = Color::srgba(halo.rgb[0], halo.rgb[1], halo.rgb[2], alpha);
        }
    }

    // Central pearl treasure chest warm-gold pulse.
    for (mut tr, mat_h) in &mut pearl_glow_q {
        let pulse = 0.86 + 0.14 * (t * 2.6).sin();
        tr.scale = Vec3::splat(0.95 + 0.14 * pulse + state.celebration_aura * 0.45);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let alpha = (0.24 + 0.42 * night_factor + state.celebration_aura * 0.34)
                * (1.0 - state.wrong_dim * 0.50);
            mat.color = Color::srgba(1.0, 0.90, 0.56, alpha.clamp(0.08, 0.86));
        }
    }

    // Swimming tropical fish (speed surges joyfully on celebration, calms on wrong answer).
    let speed_mult = (1.0 + state.celebration_aura * 0.95) * (1.0 - state.wrong_dim * 0.45);
    let wrap_half = 680.0;
    for (fish, mut tr) in &mut fish_q {
        tr.translation.x += fish.direction * fish.speed * speed_mult * dt;
        if fish.direction > 0.0 && tr.translation.x > wrap_half {
            tr.translation.x = -wrap_half;
        } else if fish.direction < 0.0 && tr.translation.x < -wrap_half {
            tr.translation.x = wrap_half;
        }
        let bob_rate = if fish.is_bg { 1.3 } else { 1.85 };
        tr.translation.y = fish.base_y + (t * bob_rate + fish.phase).sin() * fish.bob_amp;
        let pulse = 1.0 + 0.04 * (t * 5.0 + fish.phase).sin();
        tr.scale = Vec3::new(fish.scale * fish.direction * pulse, fish.scale, 1.0);
    }

    for (tail, mut tr) in &mut tail_q {
        let wag = (t * tail.wag_speed * speed_mult + tail.phase).sin() * 0.24;
        tr.rotation = Quat::from_rotation_z(wag);
    }

    // Graceful bioluminescent moon jellyfish rising softly at dusk & night.
    let jelly_vis = ((night_factor * 0.95 + w.evening * 0.65).clamp(0.0, 1.0)
        * (1.0 - state.wrong_dim * 0.55)
        + state.celebration_aura * 0.45)
        .clamp(0.0, 1.0);
    for (jelly, mut tr, mat_h) in &mut jelly_q {
        let pulse = (t * 1.65 + jelly.phase).sin();
        tr.translation.x = jelly.base_x + (t * 0.55 + jelly.phase).sin() * 18.0;
        tr.translation.y = jelly.base_y + (t * 0.72 + jelly.phase).cos() * 24.0;
        tr.scale = Vec3::new(
            jelly.base_scale * (1.0 + 0.10 * pulse),
            jelly.base_scale * (1.0 - 0.08 * pulse),
            1.0,
        );
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(
                jelly.rgb[0],
                jelly.rgb[1],
                jelly.rgb[2],
                (0.72 * jelly_vis).clamp(0.0, 0.85),
            );
        }
    }
    for (glow, mut tr, mat_h) in &mut jelly_glow_q {
        tr.translation.y = -18.0 + (t * 0.72 + glow.phase).cos() * 24.0 + 8.0;
        tr.translation.x =
            (if glow.phase < 1.5 { -286.0 } else { 292.0 }) + (t * 0.55 + glow.phase).sin() * 18.0;
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(
                glow.rgb[0],
                glow.rgb[1],
                glow.rgb[2],
                (0.42 * jelly_vis).clamp(0.0, 0.65),
            );
        }
    }
}

fn emit_aquarium_particles_and_feedback(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    loop_state: Res<GameLoopState>,
    time: Res<Time>,
    mut state: ResMut<AquariumState>,
    mut answers: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    if active_scene.current.as_str() != AQUARIUM_SCENE_ID {
        for _ in answers.read() {}
        return;
    }

    let dt = time.delta_secs().min(0.05);
    let t = time.elapsed_secs();
    let daylight = clock.diurnal.daylight_factor;

    // Continuous rising pearl-chest aerator & reef bubble streams!
    state.bubble_timer += dt;
    let interval = if matches!(loop_state.phase, GameLoopPhase::Spinning) {
        0.14
    } else {
        0.34
    };
    if state.bubble_timer >= interval {
        state.bubble_timer = 0.0;
        let phase_slot = ((t * 2.0) as usize) % 3;
        let ox = match phase_slot {
            0 => 0.0,    // Central pearl treasure chest aerator
            1 => -290.0, // Left coral reef stream
            _ => 290.0,  // Right coral reef stream
        };
        bursts.write(ParticleBurstMessage {
            origin: Vec2::new(ox, -278.0),
            spread: Vec2::new(if phase_slot == 0 { 22.0 } else { 38.0 }, 12.0),
            count: 2,
            shape: ParticleShape::Circle,
            colors: vec![
                Color::srgba(0.88, 0.98, 1.0, 0.78),
                Color::srgba(0.72, 0.94, 1.0, 0.66),
            ],
            speed_min: 52.0,
            speed_max: 96.0,
            angle_min_rad: PI * 0.42,
            angle_max_rad: PI * 0.58,
            gravity: Vec2::new(0.0, 22.0),
            lifetime_min: 2.2,
            lifetime_max: 3.8,
            start_scale: 0.46,
            end_scale: 0.92,
            z_depth: -2.0,
        });
    }

    // Subtle floating sunlit water motes by day / glowing plankton motes by night.
    state.mote_timer += dt;
    if state.mote_timer >= 0.55 {
        state.mote_timer = 0.0;
        let colors = if daylight > 0.45 {
            vec![
                Color::srgba(0.92, 0.99, 1.0, 0.56),
                Color::srgba(1.0, 0.96, 0.72, 0.50),
            ]
        } else {
            vec![
                Color::srgba(0.32, 1.0, 0.92, 0.72),
                Color::srgba(0.76, 0.60, 1.0, 0.66),
            ]
        };
        bursts.write(ParticleBurstMessage {
            origin: Vec2::new((t * 0.45).sin() * 280.0, -40.0 + (t * 0.3).cos() * 140.0),
            spread: Vec2::new(220.0, 140.0),
            count: 2,
            shape: if daylight > 0.45 {
                ParticleShape::Circle
            } else {
                ParticleShape::Diamond
            },
            colors,
            speed_min: 10.0,
            speed_max: 24.0,
            angle_min_rad: 0.0,
            angle_max_rad: TAU,
            gravity: Vec2::new(6.0, 6.0),
            lifetime_min: 2.4,
            lifetime_max: 4.0,
            start_scale: 0.40,
            end_scale: 0.14,
            z_depth: -3.0,
        });
    }

    for ev in answers.read() {
        if ev.evaluation.is_correct {
            state.celebration_aura = 1.5;
            // Joyful fountain of iridescent bubbles & golden sea-stars around the porthole clock!
            bursts.write(ParticleBurstMessage {
                origin: Vec2::ZERO,
                spread: Vec2::new(115.0, 115.0),
                count: 42,
                shape: ParticleShape::Star,
                colors: vec![
                    Color::srgb(1.0, 0.88, 0.28),
                    Color::srgb(0.28, 0.96, 1.0),
                    Color::srgb(1.0, 0.56, 0.78),
                    Color::srgb(0.92, 1.0, 0.98),
                ],
                speed_min: 96.0,
                speed_max: 240.0,
                angle_min_rad: 0.0,
                angle_max_rad: TAU,
                gravity: Vec2::new(0.0, 32.0),
                lifetime_min: 1.3,
                lifetime_max: 2.3,
                start_scale: 1.20,
                end_scale: 0.30,
                z_depth: 5.0,
            });
            // Twin coral-reef celebratory bubble geysers!
            for &gx in &[-250.0_f32, 250.0_f32] {
                bursts.write(ParticleBurstMessage {
                    origin: Vec2::new(gx, -270.0),
                    spread: Vec2::new(40.0, 14.0),
                    count: 16,
                    shape: ParticleShape::Circle,
                    colors: vec![
                        Color::srgba(0.90, 0.99, 1.0, 0.86),
                        Color::srgba(0.46, 0.94, 1.0, 0.80),
                    ],
                    speed_min: 110.0,
                    speed_max: 215.0,
                    angle_min_rad: PI * 0.36,
                    angle_max_rad: PI * 0.64,
                    gravity: Vec2::new(0.0, 38.0),
                    lifetime_min: 1.4,
                    lifetime_max: 2.6,
                    start_scale: 0.62,
                    end_scale: 1.18,
                    z_depth: 4.2,
                });
            }
        } else {
            state.wrong_dim = 1.0;
            // Cool gentle underwater mist drift during correction display.
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(0.0, 90.0),
                spread: Vec2::new(260.0, 70.0),
                count: 18,
                shape: ParticleShape::Circle,
                colors: vec![
                    Color::srgba(0.56, 0.80, 0.90, 0.44),
                    Color::srgba(0.36, 0.62, 0.78, 0.40),
                ],
                speed_min: 18.0,
                speed_max: 44.0,
                angle_min_rad: -PI * 0.70,
                angle_max_rad: -PI * 0.30,
                gravity: Vec2::new(6.0, -14.0),
                lifetime_min: 1.6,
                lifetime_max: 2.8,
                start_scale: 0.92,
                end_scale: 1.38,
                z_depth: 3.5,
            });
        }
    }
}

/// Builds a gracefully undulating kelp ribbon mesh with clean `[0..1]` UVs and tapered blade tip.
pub fn build_kelp_ribbon_mesh(width: f32, height: f32, sway_curve: f32, segments: usize) -> Mesh {
    let segs = segments.max(6);
    let mut positions = Vec::with_capacity((segs + 1) * 2);
    let mut normals = Vec::with_capacity((segs + 1) * 2);
    let mut colors = Vec::with_capacity((segs + 1) * 2);
    let mut uvs = Vec::with_capacity((segs + 1) * 2);
    let mut indices = Vec::with_capacity(segs * 6);

    for i in 0..=segs {
        let v = i as f32 / segs as f32;
        let y = v * height;
        let cx = (v * TAU * 1.15).sin() * sway_curve * v;
        let hw = width * 0.5 * (1.0 - v * 0.72) * (0.85 + 0.15 * (v * PI * 3.0).sin());
        // Slightly darker near roots for natural seabed depth, bright near sunlit tips.
        let shade = 0.62 + 0.38 * v;

        positions.push([cx - hw, y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        colors.push([shade * 0.88, shade, shade * 0.96, 1.0]);
        uvs.push([0.0, v]);

        positions.push([cx + hw, y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        colors.push([shade, shade * 1.04, shade, 1.0]);
        uvs.push([1.0, v]);
    }

    for i in 0..segs as u32 {
        let bl = i * 2;
        let br = bl + 1;
        let tl = bl + 2;
        let tr = bl + 3;
        indices.extend_from_slice(&[bl, br, tr, bl, tr, tl]);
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

/// Builds a sculpted branching coral / sea-fan mesh with clean `[0..1]` UVs tailored for [`AquariumCoralMaterial`].
pub fn build_coral_branch_mesh(width: f32, height: f32, fan_spread: f32, segments: usize) -> Mesh {
    let segs = segments.max(8);
    let mut positions = Vec::with_capacity((segs + 1) * 2);
    let mut normals = Vec::with_capacity((segs + 1) * 2);
    let mut uvs = Vec::with_capacity((segs + 1) * 2);
    let mut indices = Vec::with_capacity(segs * 6);

    // Three overlapping sculptural fronds combined into one clean UV-mapped mesh!
    let branches: [(f32, f32, f32, f32); 3] = [
        (-0.55 - fan_spread, -width * 0.14, 0.80, 0.72),
        (0.0, 0.0, 1.0, 0.86),
        (0.55 + fan_spread, width * 0.14, 0.84, 0.74),
    ];

    let rows = 8_usize;
    let cols = segs.min(10);
    let mut base_vtx = 0_u32;

    for &(tilt, x_off, h_scale, w_scale) in &branches {
        let bh = height * h_scale;
        let bw = width * 0.24 * w_scale;
        for r in 0..=rows {
            let v = r as f32 / rows as f32;
            let len = v * bh;
            // Rounded bulbous tip at v -> 1.0 so coral tips look organic and soft.
            let tip_taper = if v > 0.82 {
                (1.0 - ((v - 0.82) / 0.18) * ((v - 0.82) / 0.18))
                    .max(0.0)
                    .sqrt()
            } else {
                0.78 + 0.34 * v
            };
            let cx = x_off + tilt.sin() * len + (v * PI * 2.0 + tilt * 3.0).sin() * 4.0;
            let cy = tilt.cos() * len;
            let hw = (bw * tip_taper).max(1.2);
            let nx = tilt.cos();
            let ny = -tilt.sin();

            for c in 0..=cols {
                let u = c as f32 / cols as f32;
                let s = (u - 0.5) * 2.0;
                positions.push([cx + nx * s * hw, cy + ny * s * hw, 0.0]);
                normals.push([0.0, 0.0, 1.0]);
                uvs.push([u, v]);
            }
        }
        let stride = (cols + 1) as u32;
        for r in 0..rows as u32 {
            for c in 0..cols as u32 {
                let bl = base_vtx + r * stride + c;
                let br = bl + 1;
                let tl = bl + stride;
                let tr = tl + 1;
                indices.extend_from_slice(&[bl, br, tr, bl, tr, tl]);
            }
        }
        base_vtx += ((rows + 1) * (cols + 1)) as u32;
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

/// Builds a soft feathered diagonal glass-reflection strip fading cleanly to alpha 0 at both sides.
fn build_glass_sheen_mesh(width: f32, height: f32) -> Mesh {
    let hw = width * 0.5;
    let hh = height * 0.5;
    let cols: [(f32, f32); 3] = [(-hw, 0.0), (0.0, 1.0), (hw, 0.0)];
    let rows: [(f32, f32); 2] = [(-hh, 0.85), (hh, 0.65)];

    let mut positions = Vec::with_capacity(6);
    let mut normals = Vec::with_capacity(6);
    let mut colors = Vec::with_capacity(6);
    let mut uvs = Vec::with_capacity(6);

    for (ri, &(y, ra)) in rows.iter().enumerate() {
        for (ci, &(x, ca)) in cols.iter().enumerate() {
            positions.push([x, y, 0.0]);
            normals.push([0.0, 0.0, 1.0]);
            colors.push([1.0, 1.0, 1.0, ra * ca]);
            uvs.push([ci as f32 * 0.5, ri as f32]);
        }
    }

    let indices = vec![0, 1, 4, 0, 4, 3, 1, 2, 5, 1, 5, 4];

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

/// Builds a smooth concentric radial-falloff disc using vertex alpha for soft sun, pearl, coral & jellyfish glows.
fn build_radial_glow_mesh(radius: f32, segments: usize) -> Mesh {
    let segs = segments.max(12);
    let rings: [(f32, f32); 3] = [(0.36, 0.52), (0.70, 0.16), (1.0, 0.0)];

    let mut positions = Vec::with_capacity(1 + rings.len() * segs);
    let mut normals = Vec::with_capacity(1 + rings.len() * segs);
    let mut colors = Vec::with_capacity(1 + rings.len() * segs);
    let mut uvs = Vec::with_capacity(1 + rings.len() * segs);
    let mut indices = Vec::with_capacity(segs * 3 + (rings.len() - 1) * segs * 6);

    positions.push([0.0, 0.0, 0.0]);
    normals.push([0.0, 0.0, 1.0]);
    colors.push([1.0, 1.0, 1.0, 1.0]);
    uvs.push([0.5, 0.5]);

    for &(frac, alpha) in &rings {
        let r = radius * frac;
        for i in 0..segs {
            let a = (i as f32 / segs as f32) * TAU;
            let (ca, sa) = (a.cos(), a.sin());
            positions.push([ca * r, sa * r, 0.0]);
            normals.push([0.0, 0.0, 1.0]);
            colors.push([1.0, 1.0, 1.0, alpha]);
            uvs.push([0.5 + ca * frac * 0.5, 0.5 + sa * frac * 0.5]);
        }
    }

    for i in 0..segs {
        let next = (i + 1) % segs;
        indices.extend_from_slice(&[0, 1 + i as u32, 1 + next as u32]);
    }

    for ring_idx in 0..(rings.len() - 1) {
        let base_in = 1 + (ring_idx * segs) as u32;
        let base_out = 1 + ((ring_idx + 1) * segs) as u32;
        for i in 0..segs {
            let next = ((i + 1) % segs) as u32;
            let i0 = base_in + i as u32;
            let i1 = base_in + next;
            let o0 = base_out + i as u32;
            let o1 = base_out + next;
            indices.extend_from_slice(&[i0, o0, o1, i0, o1, i1]);
        }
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
