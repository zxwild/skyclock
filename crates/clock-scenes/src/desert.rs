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

use crate::desert_shaders::{
    DesertDuneMaterial, DesertDuneUniform, DesertMoonMaterial, DesertMoonUniform,
    DesertPyramidMaterial, DesertPyramidUniform, DesertWaterMaterial, DesertWaterUniform,
};
use crate::particles::{ParticleBurstMessage, ParticleShape};
use crate::sky_shader::{DiurnalSkyMaterial, DiurnalSkyPalette, blend_phase_color};
use crate::svg_geometry::{build_horizon_ribbon_mesh, build_star_mesh, build_svg_polygon_mesh};

pub const DESERT_SCENE_ID: &str = "desert";

const SKY_W: f32 = 2400.0;
const SKY_H: f32 = 1080.0;
const ARC_RX: f32 = 345.0;
const ARC_RY: f32 = 286.0;
const HORIZON_Y: f32 = 28.0;

/// Diurnal WGSL sky palette tailored for the Golden Desert world.
pub const DESERT_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.32, 0.48, 0.78],
    zenith_day: [0.14, 0.50, 0.88],
    zenith_evening: [0.26, 0.16, 0.44],
    zenith_night: [0.03, 0.05, 0.15],
    horizon_morning: [1.00, 0.70, 0.42],
    horizon_day: [0.95, 0.86, 0.64],
    horizon_evening: [0.98, 0.42, 0.22],
    horizon_night: [0.09, 0.12, 0.27],
    sun_glow_morning: [1.0, 0.78, 0.40],
    sun_glow_day: [1.0, 0.93, 0.62],
    sun_glow_evening: [1.0, 0.48, 0.20],
    star_intensity: 1.0,
    heat_shimmer: 0.90,
    cloud_density: 0.30,
};

/// Stylized carved Egyptian sandstone, brushed gold, alabaster & lapis-lazuli clock theme.
pub fn desert_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.84, 0.66, 0.38),
        bezel_metallic: 0.22,
        face_color: Color::srgb(0.99, 0.96, 0.88),
        inner_ring_color: Color::srgb(0.84, 0.64, 0.24),
        major_tick_color: Color::srgb(0.11, 0.17, 0.34),
        minor_tick_color: Color::srgb(0.54, 0.40, 0.22),
        hour_numeral_color: Color::srgb(0.09, 0.15, 0.32),
        minute_numeral_color: Color::srgb(0.20, 0.11, 0.04),
        hour_hand_color: Color::srgb(0.82, 0.56, 0.14),
        minute_hand_color: Color::srgb(0.08, 0.30, 0.66),
        second_hand_color: Color::srgb(0.86, 0.30, 0.16),
        hour_hand_hint_color: Color::srgb(0.86, 0.44, 0.12),
        minute_hand_hint_color: Color::srgb(0.08, 0.36, 0.74),
        second_hand_hint_color: Color::srgb(0.88, 0.32, 0.18),
        center_cap_color: Color::srgb(0.95, 0.76, 0.26),
        hour_sector_color: Color::srgba(0.98, 0.74, 0.18, 0.34),
        minute_arc_color: Color::srgba(0.12, 0.48, 0.78, 0.38),
        spin_glint_color: Color::srgba(1.0, 0.90, 0.42, 0.86),
    }
}

/// Scene 1: Detailed Golden Desert with Pyramids plugin implementing [`ClockScenePlugin`]
/// without modifying `clock-core`.
pub struct DesertScenePlugin;

impl ClockScenePlugin for DesertScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(DESERT_SCENE_ID),
            title_i18n_key: "scene-desert-title".to_string(),
            description_i18n_key: "scene-desert-desc".to_string(),
            music_profile_id: "desert".to_string(),
            accent_rgb: [0.92, 0.66, 0.24],
        }
    }

    fn build_scene(&self, app: &mut App) {
        // Ensure custom desert material asset storages exist even in headless MinimalPlugins tests.
        app.init_resource::<Assets<DesertMoonMaterial>>()
            .init_resource::<Assets<DesertPyramidMaterial>>()
            .init_resource::<Assets<DesertDuneMaterial>>()
            .init_resource::<Assets<DesertWaterMaterial>>()
            .init_resource::<DesertAmbientTimer>()
            .add_systems(
                Update,
                (
                    spawn_desert_scene,
                    animate_desert_sky_and_celestials,
                    animate_desert_pyramids_dunes_and_oasis,
                    animate_desert_flora_birds_and_torches,
                ),
            )
            .add_systems(
                PostUpdate,
                emit_desert_particles_and_feedback.before(crate::particles::ParticleSpawnSet),
            );
    }
}

#[derive(Resource, Default)]
struct DesertAmbientTimer {
    sand_timer: f32,
    ember_timer: f32,
    moon_dust_timer: f32,
    celebration_aura: f32,
    sand_mist_veil: f32,
}

#[derive(Component)]
struct DesertSkyBackdrop;

#[derive(Component)]
struct DesertSunDisc;

#[derive(Component)]
struct DesertSunCorona {
    spin_speed: f32,
}

#[derive(Component)]
struct DesertMoonDisc;

#[derive(Component)]
struct DesertCelebrationRay {
    base_scale: f32,
    spin_speed: f32,
}

#[derive(Component)]
struct PyramidFace {
    is_left_face: bool,
    courses: f32,
    aerial_haze: f32,
}

#[derive(Component)]
struct DesertDuneLayer {
    layer_idx: u8,
    ridge_freq: f32,
    ridge_phase: f32,
    ripple_scale: f32,
    distance_haze: f32,
}

#[derive(Component)]
struct OasisWaterPool;

#[derive(Component)]
struct DesertMonumentShade {
    is_lit_side: bool,
    is_foreground: bool,
}

#[derive(Component)]
struct DesertPalmTrunkPart {
    is_highlight: bool,
}

#[derive(Component)]
struct DesertPalmFrond {
    base_angle: f32,
    sway_phase: f32,
    sway_amp: f32,
    is_back_layer: bool,
}

#[derive(Component)]
struct DesertGrassTuft {
    base_angle: f32,
    phase: f32,
}

#[derive(Component)]
struct DesertBird {
    base_y: f32,
    speed: f32,
    phase: f32,
    celebration_only: bool,
}

#[derive(Component)]
struct OasisTorchFlame {
    phase: f32,
}

#[derive(Component)]
struct OasisTorchGlow {
    phase: f32,
}

#[derive(Component)]
struct DesertSandHazeVeil;

/// Builds a single pyramid triangular face with clean UV `(u: outer->ridge, v: base->apex)`
/// so limestone courses stay strictly horizontal and the gilded pyramidion sits at `v >= 0.86`.
pub fn build_pyramid_face_mesh(base_outer_x: f32, ridge_x: f32, height: f32) -> Mesh {
    let is_left = base_outer_x < ridge_x;
    let positions = if is_left {
        vec![
            [base_outer_x, 0.0, 0.0],
            [ridge_x, 0.0, 0.0],
            [ridge_x, height, 0.0],
        ]
    } else {
        vec![
            [ridge_x, 0.0, 0.0],
            [base_outer_x, 0.0, 0.0],
            [ridge_x, height, 0.0],
        ]
    };
    let uvs = if is_left {
        vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]]
    } else {
        vec![[1.0, 0.0], [0.0, 0.0], [1.0, 1.0]]
    };
    let normals = vec![[0.0, 0.0, 1.0]; 3];
    let indices = vec![0_u32, 1, 2];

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

#[allow(clippy::too_many_arguments)]
fn spawn_desert_scene(
    mut commands: Commands,
    mut spawn_events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut moon_mats: ResMut<Assets<DesertMoonMaterial>>,
    mut pyr_mats: ResMut<Assets<DesertPyramidMaterial>>,
    mut dune_mats: ResMut<Assets<DesertDuneMaterial>>,
    mut water_mats: ResMut<Assets<DesertWaterMaterial>>,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
    mut ambient_timer: ResMut<DesertAmbientTimer>,
) {
    let should_spawn = spawn_events
        .read()
        .any(|ev| ev.0.as_str() == DESERT_SCENE_ID);
    if !should_spawn {
        return;
    }

    *theme = desert_clock_theme();
    *extras = ClockVisualExtras {
        hand_style: ClockHandStyle::Desert,
        dial_style: ClockDialStyle::DesertCarved,
        night_face_backlight: LinearRgba::rgb(0.32, 0.26, 0.15),
        ..default()
    };
    *ambient_timer = DesertAmbientTimer::default();

    let layer = RenderLayers::layer(SCENE_2D_LAYER);

    let sky_mat = sky_mats.add(DiurnalSkyMaterial::default());
    let moon_mat = moon_mats.add(DesertMoonMaterial::default());
    let water_mat = water_mats.add(DesertWaterMaterial::default());

    let sun_core_mat = color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.96, 0.70)));
    let sun_corona_outer_mat = color_mats.add(ColorMaterial::from_color(Color::srgba(
        1.0, 0.84, 0.34, 0.30,
    )));
    let sun_corona_inner_mat = color_mats.add(ColorMaterial::from_color(Color::srgba(
        1.0, 0.92, 0.56, 0.44,
    )));

    let celeb_ray_mat = color_mats.add(ColorMaterial::from_color(Color::srgba(
        1.0, 0.90, 0.46, 0.0,
    )));
    let sand_veil_mat = color_mats.add(ColorMaterial::from_color(Color::srgba(
        0.86, 0.72, 0.52, 0.0,
    )));

    let monument_lit_mat = color_mats.add(ColorMaterial::from_color(Color::srgb(0.84, 0.66, 0.40)));
    let monument_shade_mat =
        color_mats.add(ColorMaterial::from_color(Color::srgb(0.50, 0.37, 0.25)));
    let fg_stone_lit_mat = color_mats.add(ColorMaterial::from_color(Color::srgb(0.76, 0.56, 0.32)));
    let fg_stone_shade_mat =
        color_mats.add(ColorMaterial::from_color(Color::srgb(0.42, 0.28, 0.18)));
    let gold_cap_mat = color_mats.add(ColorMaterial::from_color(Color::srgb(0.96, 0.78, 0.28)));

    let trunk_shade_mat = color_mats.add(ColorMaterial::from_color(Color::srgb(0.36, 0.22, 0.12)));
    let trunk_lit_mat = color_mats.add(ColorMaterial::from_color(Color::srgb(0.56, 0.38, 0.22)));
    let date_cluster_mat = color_mats.add(ColorMaterial::from_color(Color::srgb(0.74, 0.42, 0.12)));
    let frond_front_mat = color_mats.add(ColorMaterial::from_color(Color::srgb(0.24, 0.58, 0.26)));
    let frond_back_mat = color_mats.add(ColorMaterial::from_color(Color::srgb(0.14, 0.38, 0.20)));
    let grass_mat = color_mats.add(ColorMaterial::from_color(Color::srgb(0.34, 0.48, 0.22)));
    let bird_mat = color_mats.add(ColorMaterial::from_color(Color::srgba(
        0.22, 0.16, 0.12, 0.88,
    )));

    let torch_flame_mat = color_mats.add(ColorMaterial::from_color(Color::srgba(
        1.0, 0.82, 0.28, 0.0,
    )));
    let torch_glow_mat = color_mats.add(ColorMaterial::from_color(Color::srgba(
        1.0, 0.58, 0.16, 0.0,
    )));

    // Detailed SVG silhouettes for desert flora, monuments, birds, and grass.
    let trunk_mesh = meshes.add(build_svg_polygon_mesh(
        "M -13 0 Q -20 68 -5 152 L 8 150 Q -5 68 12 0 Z",
        10,
    ));
    let trunk_hl_mesh = meshes.add(build_svg_polygon_mesh(
        "M -9 0 Q -15 68 -2 151 L 4 150 Q -8 68 2 0 Z",
        10,
    ));
    let frond_mesh = meshes.add(build_svg_polygon_mesh(
        "M 0 0 Q 38 30 98 10 Q 74 12 62 4 Q 44 10 26 2 Q 12 4 0 -8 Z",
        10,
    ));
    let grass_mesh = meshes.add(build_svg_polygon_mesh(
        "M -3 0 Q -8 24 -16 42 Q -4 26 1 0 Z",
        6,
    ));
    let bird_mesh = meshes.add(build_svg_polygon_mesh(
        "M -22 6 Q -10 17 0 2 Q 10 17 22 6 Q 11 8 0 -4 Q -11 8 -22 6 Z",
        6,
    ));
    let sphinx_body_mesh = meshes.add(build_svg_polygon_mesh(
        "M -46 0 L -42 18 Q -30 28 -12 24 L 8 24 L 14 40 Q 22 50 32 42 L 38 22 L 50 10 L 52 0 Z",
        8,
    ));
    let sphinx_hl_mesh = meshes.add(build_svg_polygon_mesh(
        "M -38 14 Q -26 26 -10 22 L 8 22 L 15 39 Q 22 47 28 42 L 22 24 L -12 18 Z",
        6,
    ));

    // 4 sculpted parallax dune horizon ribbons spanning full 21:9 width.
    let dune_specs: [(u8, f32, f32, f32, f32, f32, f32); 4] = [
        // (idx, z, base_y, freq, phase, ripple_scale, dist_haze)
        (0, -32.0, -134.0, 1.45, 0.45, 0.70, 0.34),
        (1, -25.0, -186.0, 1.15, -0.85, 0.95, 0.18),
        (2, -18.5, -242.0, 1.35, 1.65, 1.20, 0.08),
        (3, -12.0, -304.0, 1.60, -2.10, 1.45, 0.02),
    ];

    commands
        .spawn((
            Name::new("DesertSceneRoot"),
            SceneRoot,
            Transform::default(),
            Visibility::Visible,
            layer.clone(),
        ))
        .with_children(|root| {
            // 1. WGSL Diurnal Sky Backdrop (multi-step gradient, Milky Way, sun rays, 11-16h heat shimmer).
            root.spawn((
                DesertSkyBackdrop,
                Mesh2d(meshes.add(Rectangle::new(SKY_W, SKY_H))),
                MeshMaterial2d(sky_mat),
                Transform::from_xyz(0.0, 0.0, -60.0),
                layer.clone(),
            ));

            // 2. Radiant Desert Sun + Dual Counter-Rotating Solar Coronas.
            root.spawn((
                DesertSunCorona { spin_speed: 0.22 },
                Mesh2d(meshes.add(build_star_mesh(16, 82.0, 50.0))),
                MeshMaterial2d(sun_corona_outer_mat),
                Transform::from_xyz(0.0, 220.0, -49.0),
                layer.clone(),
            ));
            root.spawn((
                DesertSunCorona { spin_speed: -0.34 },
                Mesh2d(meshes.add(build_star_mesh(12, 58.0, 40.0))),
                MeshMaterial2d(sun_corona_inner_mat),
                Transform::from_xyz(0.0, 220.0, -47.5),
                layer.clone(),
            ));
            root.spawn((
                DesertSunDisc,
                Mesh2d(meshes.add(Circle::new(36.0))),
                MeshMaterial2d(sun_core_mat),
                Transform::from_xyz(0.0, 220.0, -46.0),
                layer.clone(),
            ));

            // 3. Procedural WGSL Cratered Moon with Silvery Halo.
            root.spawn((
                DesertMoonDisc,
                Mesh2d(meshes.add(Rectangle::new(152.0, 152.0))),
                MeshMaterial2d(moon_mat),
                Transform::from_xyz(0.0, -220.0, -46.0),
                layer.clone(),
            ));

            // 4. Festive Celebration Golden Sunbeams (behind clock + radiating from pyramid apices).
            for &(rx, ry, r_scale, spin) in &[
                (0.0_f32, 0.0_f32, 2.35_f32, 0.45_f32),
                (-268.0, -22.0, 0.92, -0.65),
                (264.0, -42.0, 0.82, 0.72),
            ] {
                root.spawn((
                    DesertCelebrationRay {
                        base_scale: r_scale,
                        spin_speed: spin,
                    },
                    Mesh2d(meshes.add(build_star_mesh(14, 150.0, 38.0))),
                    MeshMaterial2d(celeb_ray_mat.clone()),
                    Transform::from_xyz(rx, ry, -42.0).with_scale(Vec3::splat(r_scale)),
                    Visibility::Hidden,
                    layer.clone(),
                ));
            }

            // 5. Distant Horizon Landmarks: Sphinx silhouette & Ancient Obelisk with golden tip.
            root.spawn((
                DesertMonumentShade {
                    is_lit_side: false,
                    is_foreground: false,
                },
                Mesh2d(sphinx_body_mesh),
                MeshMaterial2d(monument_shade_mat.clone()),
                Transform::from_xyz(-386.0, -152.0, -37.5).with_scale(Vec3::splat(1.05)),
                layer.clone(),
            ));
            root.spawn((
                DesertMonumentShade {
                    is_lit_side: true,
                    is_foreground: false,
                },
                Mesh2d(sphinx_hl_mesh),
                MeshMaterial2d(monument_lit_mat.clone()),
                Transform::from_xyz(-386.0, -152.0, -37.2).with_scale(Vec3::splat(1.05)),
                layer.clone(),
            ));

            // Slender ancient obelisk rising on the eastern horizon inside safe 60% view.
            let ob_left = meshes.add(build_svg_polygon_mesh("M -9 0 L -5 72 L 0 72 L 0 0 Z", 2));
            let ob_right = meshes.add(build_svg_polygon_mesh("M 0 0 L 0 72 L 5 72 L 9 0 Z", 2));
            let ob_cap = meshes.add(build_svg_polygon_mesh("M -5 72 L 0 84 L 5 72 Z", 2));
            root.spawn((
                DesertMonumentShade {
                    is_lit_side: true,
                    is_foreground: false,
                },
                Mesh2d(ob_left),
                MeshMaterial2d(monument_lit_mat.clone()),
                Transform::from_xyz(172.0, -162.0, -37.0),
                layer.clone(),
            ));
            root.spawn((
                DesertMonumentShade {
                    is_lit_side: false,
                    is_foreground: false,
                },
                Mesh2d(ob_right),
                MeshMaterial2d(monument_shade_mat.clone()),
                Transform::from_xyz(172.0, -162.0, -37.0),
                layer.clone(),
            ));
            root.spawn((
                Mesh2d(ob_cap),
                MeshMaterial2d(gold_cap_mat.clone()),
                Transform::from_xyz(172.0, -162.0, -36.8),
                layer.clone(),
            ));

            // 6. Three Monumental Limestone Pyramids with WGSL Masonry, Gold Pyramidion & Aerial Haze.
            // Positioned inside the safe 60% viewport zone so they remain iconic even with panel open!
            for &(px, py, pz, width, height, courses, haze) in &[
                (
                    -162.0_f32, -164.0_f32, -38.5_f32, 138.0_f32, 104.0_f32, 20.0_f32, 0.34_f32,
                ),
                (-268.0, -168.0, -36.0, 206.0, 150.0, 28.0, 0.22),
                (264.0, -168.0, -36.5, 182.0, 130.0, 24.0, 0.26),
            ] {
                let half_w = width * 0.5;
                let ridge_x = width * 0.10;
                let left_mesh = meshes.add(build_pyramid_face_mesh(-half_w, ridge_x, height));
                let right_mesh = meshes.add(build_pyramid_face_mesh(half_w, ridge_x, height));

                let left_mat = pyr_mats.add(DesertPyramidMaterial::default());
                let right_mat = pyr_mats.add(DesertPyramidMaterial::default());

                root.spawn((
                    PyramidFace {
                        is_left_face: true,
                        courses,
                        aerial_haze: haze,
                    },
                    Mesh2d(left_mesh),
                    MeshMaterial2d(left_mat),
                    Transform::from_xyz(px, py, pz),
                    layer.clone(),
                ));
                root.spawn((
                    PyramidFace {
                        is_left_face: false,
                        courses,
                        aerial_haze: haze,
                    },
                    Mesh2d(right_mesh),
                    MeshMaterial2d(right_mat),
                    Transform::from_xyz(px, py, pz),
                    layer.clone(),
                ));
            }

            // 7. Four Multi-Layer Parallax Sculpted Sand Dunes (WGSL wind ripples + colored shadows).
            for &(idx, z, base_y, freq, phase, ripple_scale, dist_haze) in &dune_specs {
                let amp1 = 36.0 - idx as f32 * 4.0;
                let amp2 = 16.0 - idx as f32 * 2.0;
                let dune_mesh = meshes.add(build_horizon_ribbon_mesh(SKY_W, -430.0, 96, |u| {
                    base_y
                        + amp1 * (u * TAU * freq + phase).sin()
                        + amp2 * (u * TAU * freq * 2.05 + phase * 1.4).cos()
                }));
                let mat = dune_mats.add(DesertDuneMaterial::default());
                root.spawn((
                    DesertDuneLayer {
                        layer_idx: idx,
                        ridge_freq: freq,
                        ridge_phase: phase,
                        ripple_scale,
                        distance_haze: dist_haze,
                    },
                    Mesh2d(dune_mesh),
                    MeshMaterial2d(mat),
                    Transform::from_xyz(0.0, 0.0, z),
                    layer.clone(),
                ));
            }

            // 8. Shimmering WGSL Oasis Pool nestled cleanly inside the 60% safe zone below the clock.
            root.spawn((
                OasisWaterPool,
                Mesh2d(meshes.add(Rectangle::new(268.0, 74.0))),
                MeshMaterial2d(water_mat),
                Transform::from_xyz(108.0, -292.0, -14.5),
                layer.clone(),
            ));

            // 9. Carved Stone Oasis Arch / Pavilion + Twin Dusk-Lit Flickering Braziers.
            let arch_x = 224.0_f32;
            let arch_y = -286.0_f32;
            // Left & right sandstone pillars (two-tone lit + shaded faces).
            for &px_off in &[-24.0_f32, 24.0_f32] {
                root.spawn((
                    DesertMonumentShade {
                        is_lit_side: true,
                        is_foreground: true,
                    },
                    Mesh2d(meshes.add(Rectangle::new(7.5, 48.0))),
                    MeshMaterial2d(monument_lit_mat.clone()),
                    Transform::from_xyz(arch_x + px_off - 3.5, arch_y + 24.0, -13.2),
                    layer.clone(),
                ));
                root.spawn((
                    DesertMonumentShade {
                        is_lit_side: false,
                        is_foreground: true,
                    },
                    Mesh2d(meshes.add(Rectangle::new(6.5, 48.0))),
                    MeshMaterial2d(monument_shade_mat.clone()),
                    Transform::from_xyz(arch_x + px_off + 3.2, arch_y + 24.0, -13.2),
                    layer.clone(),
                ));
            }
            // Carved winged lintel beam crowning the oasis arch.
            root.spawn((
                DesertMonumentShade {
                    is_lit_side: true,
                    is_foreground: true,
                },
                Mesh2d(meshes.add(build_svg_polygon_mesh(
                    "M -36 0 L -32 13 L 32 13 L 36 0 Z",
                    2,
                ))),
                MeshMaterial2d(monument_lit_mat.clone()),
                Transform::from_xyz(arch_x, arch_y + 46.0, -13.0),
                layer.clone(),
            ));
            root.spawn((
                DesertMonumentShade {
                    is_lit_side: false,
                    is_foreground: true,
                },
                Mesh2d(meshes.add(Rectangle::new(60.0, 4.0))),
                MeshMaterial2d(monument_shade_mat.clone()),
                Transform::from_xyz(arch_x, arch_y + 46.5, -12.9),
                layer.clone(),
            ));

            // Twin dusk-lit flickering braziers flanking the stone arch.
            for &(tx, ty, phase) in &[
                (arch_x - 36.0, arch_y + 22.0, 0.0_f32),
                (arch_x + 36.0, arch_y + 22.0, 2.4_f32),
            ] {
                // Bronze brazier stand & bowl.
                root.spawn((
                    DesertMonumentShade {
                        is_lit_side: false,
                        is_foreground: true,
                    },
                    Mesh2d(meshes.add(Rectangle::new(4.5, 22.0))),
                    MeshMaterial2d(fg_stone_shade_mat.clone()),
                    Transform::from_xyz(tx, ty - 11.0, -12.8),
                    layer.clone(),
                ));
                root.spawn((
                    Mesh2d(meshes.add(build_svg_polygon_mesh("M -9 0 L -6 -7 L 6 -7 L 9 0 Z", 2))),
                    MeshMaterial2d(gold_cap_mat.clone()),
                    Transform::from_xyz(tx, ty + 2.0, -12.6),
                    layer.clone(),
                ));
                // Warm radial flickering torch aura + inner flame teardrop.
                root.spawn((
                    OasisTorchGlow { phase },
                    Mesh2d(meshes.add(build_radial_glow_mesh(58.0, 32))),
                    MeshMaterial2d(torch_glow_mat.clone()),
                    Transform::from_xyz(tx, ty + 8.0, -11.4),
                    layer.clone(),
                ));
                root.spawn((
                    OasisTorchFlame { phase },
                    Mesh2d(meshes.add(build_svg_polygon_mesh(
                        "M 0 15 Q 9 5 5 -3 Q 0 -6 -5 -3 Q -9 5 0 15 Z",
                        6,
                    ))),
                    MeshMaterial2d(torch_flame_mat.clone()),
                    Transform::from_xyz(tx, ty + 6.0, -11.0),
                    layer.clone(),
                ));
            }

            // 10. Multi-Layered Date Palms (safe-zone oasis cluster + widescreen framing palms).
            for &(tree_x, tree_y, flip_x, tree_scale, z_pos) in &[
                (-248.0_f32, -326.0_f32, 1.0_f32, 0.92_f32, -11.2_f32),
                (274.0, -322.0, -1.0, 0.88, -11.0),
                (212.0, -310.0, -1.0, 0.64, -13.6),
                (-418.0, -342.0, 1.0, 1.12, -9.8),
                (428.0, -338.0, -1.0, 1.06, -9.8),
            ] {
                root.spawn((
                    DesertPalmTrunkPart {
                        is_highlight: false,
                    },
                    Mesh2d(trunk_mesh.clone()),
                    MeshMaterial2d(trunk_shade_mat.clone()),
                    Transform::from_xyz(tree_x, tree_y, z_pos).with_scale(Vec3::new(
                        flip_x * tree_scale,
                        tree_scale,
                        1.0,
                    )),
                    layer.clone(),
                ))
                .with_children(|palm| {
                    // Sunlit inner trunk ridge for 3D cylindrical volume.
                    palm.spawn((
                        DesertPalmTrunkPart { is_highlight: true },
                        Mesh2d(trunk_hl_mesh.clone()),
                        MeshMaterial2d(trunk_lit_mat.clone()),
                        Transform::from_xyz(0.0, 0.0, 0.2),
                        layer.clone(),
                    ));

                    let crown = Vec3::new(2.0, 150.0, 0.8);
                    // Hanging golden date clusters beneath the crown.
                    for &(dx, dy) in &[(-9.0_f32, -10.0_f32), (9.0, -11.0)] {
                        palm.spawn((
                            Mesh2d(meshes.add(Ellipse::new(6.0, 9.0))),
                            MeshMaterial2d(date_cluster_mat.clone()),
                            Transform::from_xyz(crown.x + dx, crown.y + dy, 0.5),
                            layer.clone(),
                        ));
                    }

                    // Back darker canopy fronds + front sunlit fronds for lush 3D depth.
                    let frond_specs: [(f32, bool, f32); 8] = [
                        (-0.78, true, 0.88),
                        (-0.32, false, 1.04),
                        (0.14, true, 0.92),
                        (0.54, false, 0.98),
                        (2.38, true, 0.90),
                        (2.74, false, 1.05),
                        (3.12, true, 0.94),
                        (3.48, false, 0.88),
                    ];
                    for (fi, &(ang, is_back, f_scale)) in frond_specs.iter().enumerate() {
                        palm.spawn((
                            DesertPalmFrond {
                                base_angle: ang,
                                sway_phase: fi as f32 * 0.92 + tree_x * 0.013,
                                sway_amp: 0.055 + (fi % 3) as f32 * 0.018,
                                is_back_layer: is_back,
                            },
                            Mesh2d(frond_mesh.clone()),
                            MeshMaterial2d(if is_back {
                                frond_back_mat.clone()
                            } else {
                                frond_front_mat.clone()
                            }),
                            Transform::from_xyz(crown.x, crown.y, if is_back { 0.3 } else { 1.1 })
                                .with_rotation(Quat::from_rotation_z(ang))
                                .with_scale(Vec3::splat(f_scale)),
                            layer.clone(),
                        ));
                    }
                });
            }

            // 11. Foreground Carved Sandstone Blocks, Ruined Column Drums & Desert Grasses
            // Placed along lower outer corners to enrich 16:9 / 21:9 without obscuring the clock or 60% crop.
            for &(bx, by, bw, bh, rot) in &[
                (-480.0_f32, -338.0_f32, 92.0_f32, 46.0_f32, 0.04_f32),
                (-438.0, -304.0, 56.0, 32.0, -0.05),
                (476.0, -336.0, 96.0, 48.0, -0.03),
                (530.0, -310.0, 48.0, 68.0, 0.02),
            ] {
                root.spawn((
                    DesertMonumentShade {
                        is_lit_side: true,
                        is_foreground: true,
                    },
                    Mesh2d(meshes.add(Rectangle::new(bw, bh))),
                    MeshMaterial2d(fg_stone_lit_mat.clone()),
                    Transform::from_xyz(bx, by, -8.5).with_rotation(Quat::from_rotation_z(rot)),
                    layer.clone(),
                ))
                .with_children(|blk| {
                    // Shaded right/bottom bevel on each carved stone block.
                    blk.spawn((
                        DesertMonumentShade {
                            is_lit_side: false,
                            is_foreground: true,
                        },
                        Mesh2d(meshes.add(Rectangle::new(bw * 0.34, bh))),
                        MeshMaterial2d(fg_stone_shade_mat.clone()),
                        Transform::from_xyz(bw * 0.33, 0.0, 0.1),
                        layer.clone(),
                    ));
                    // Subtle carved decorative horizontal frieze band.
                    blk.spawn((
                        Mesh2d(meshes.add(Rectangle::new(bw * 0.86, 4.5))),
                        MeshMaterial2d(gold_cap_mat.clone()),
                        Transform::from_xyz(0.0, bh * 0.22, 0.2),
                        layer.clone(),
                    ));
                });
            }

            // Swaying desert grass tufts tucked cleanly along the lower dune edges.
            for &(gx, gy, g_scale) in &[
                (-318.0_f32, -350.0_f32, 0.85_f32),
                (-192.0, -352.0, 0.72),
                (312.0, -350.0, 0.82),
                (452.0, -346.0, 0.95),
                (-460.0, -346.0, 0.92),
            ] {
                for (bi, &ang) in [-0.36_f32, -0.10, 0.16, 0.42].iter().enumerate() {
                    root.spawn((
                        DesertGrassTuft {
                            base_angle: ang,
                            phase: gx * 0.02 + bi as f32 * 0.8,
                        },
                        Mesh2d(grass_mesh.clone()),
                        MeshMaterial2d(grass_mat.clone()),
                        Transform::from_xyz(gx + (bi as f32 - 1.5) * 6.0, gy, -8.0)
                            .with_rotation(Quat::from_rotation_z(ang))
                            .with_scale(Vec3::splat(g_scale)),
                        layer.clone(),
                    ));
                }
            }

            // 12. Soaring Desert Birds (3 ambient daytime gliders + 4 celebratory flock birds).
            for &(bx, by, speed, phase, celeb_only, b_scale) in &[
                (-280.0_f32, 232.0_f32, 38.0_f32, 0.0_f32, false, 0.72_f32),
                (-340.0, 206.0, 44.0, 1.7, false, 0.62),
                (190.0, 246.0, 34.0, 3.1, false, 0.56),
                (-380.0, 172.0, 128.0, 0.4, true, 0.82),
                (-430.0, 198.0, 138.0, 1.2, true, 0.74),
                (-475.0, 154.0, 132.0, 2.0, true, 0.78),
                (-520.0, 214.0, 146.0, 2.8, true, 0.68),
            ] {
                root.spawn((
                    DesertBird {
                        base_y: by,
                        speed,
                        phase,
                        celebration_only: celeb_only,
                    },
                    Mesh2d(bird_mesh.clone()),
                    MeshMaterial2d(bird_mat.clone()),
                    Transform::from_xyz(bx, by, -27.0).with_scale(Vec3::splat(b_scale)),
                    if celeb_only {
                        Visibility::Hidden
                    } else {
                        Visibility::Visible
                    },
                    layer.clone(),
                ));
            }

            // 13. Gentle Atmospheric Sand-Mist Dimming Veil for Wrong-Answer Feedback.
            root.spawn((
                DesertSandHazeVeil,
                Mesh2d(meshes.add(Rectangle::new(SKY_W, SKY_H))),
                MeshMaterial2d(sand_veil_mat),
                Transform::from_xyz(0.0, 0.0, -5.0),
                layer.clone(),
            ));
        });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_desert_sky_and_celestials(
    time: Res<Time>,
    clock: Res<GameClockState>,
    loop_state: Res<GameLoopState>,
    mut ambient: ResMut<DesertAmbientTimer>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut moon_mats: ResMut<Assets<DesertMoonMaterial>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    sky_q: Query<&MeshMaterial2d<DiurnalSkyMaterial>, With<DesertSkyBackdrop>>,
    mut sun_q: Query<
        (&mut Transform, &mut Visibility),
        (
            With<DesertSunDisc>,
            Without<DesertSunCorona>,
            Without<DesertMoonDisc>,
            Without<DesertCelebrationRay>,
        ),
    >,
    mut corona_q: Query<
        (&DesertSunCorona, &mut Transform, &mut Visibility),
        (
            Without<DesertSunDisc>,
            Without<DesertMoonDisc>,
            Without<DesertCelebrationRay>,
        ),
    >,
    mut moon_q: Query<
        (
            &mut Transform,
            &mut Visibility,
            &MeshMaterial2d<DesertMoonMaterial>,
        ),
        (
            With<DesertMoonDisc>,
            Without<DesertSunDisc>,
            Without<DesertSunCorona>,
            Without<DesertCelebrationRay>,
        ),
    >,
    mut ray_q: Query<
        (
            &DesertCelebrationRay,
            &mut Transform,
            &mut Visibility,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<DesertSunDisc>,
            Without<DesertSunCorona>,
            Without<DesertMoonDisc>,
        ),
    >,
    veil_q: Query<
        &MeshMaterial2d<ColorMaterial>,
        (With<DesertSandHazeVeil>, Without<DesertCelebrationRay>),
    >,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();

    let target_aura = if loop_state.phase == GameLoopPhase::Celebrating {
        1.0
    } else {
        0.0
    };
    ambient.celebration_aura += (target_aura - ambient.celebration_aura) * (dt * 4.5).min(1.0);

    let target_mist = if loop_state.phase == GameLoopPhase::ShowingCorrection {
        1.0
    } else {
        0.0
    };
    ambient.sand_mist_veil += (target_mist - ambient.sand_mist_veil) * (dt * 3.8).min(1.0);

    // Peak desert heat shimmer between 11:00 and 16:00 (smooth bell curve around 13:30).
    let hour_of_day = (clock.current.total_seconds() / 3600.0) as f32;
    let hot_hours = ((hour_of_day - 10.5_f32) / 1.0_f32).clamp(0.0, 1.0)
        * ((16.5_f32 - hour_of_day) / 1.0_f32).clamp(0.0, 1.0);

    let mut uniform = DESERT_SKY_PALETTE.evaluate_uniform(
        &clock.diurnal,
        t,
        ambient.celebration_aura,
        SKY_W,
        SKY_H,
        ARC_RX,
        ARC_RY,
        HORIZON_Y,
    );
    uniform.atmosphere.y = (0.18 + 0.92 * hot_hours) * DESERT_SKY_PALETTE.heat_shimmer;

    for mat_h in &sky_q {
        if let Some(mut mat) = sky_mats.get_mut(&mat_h.0) {
            mat.data = uniform;
        }
    }

    // Sun position & dual counter-rotating coronas.
    let sun_pos = Vec3::new(
        clock.diurnal.sun.azimuth_x * ARC_RX,
        HORIZON_Y + clock.diurnal.sun.elevation * ARC_RY,
        -46.0,
    );
    let sun_vis = if clock.diurnal.sun.elevation > -0.26 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };

    for (mut tr, mut vis) in &mut sun_q {
        tr.translation = sun_pos;
        *vis = sun_vis;
    }
    for (corona, mut tr, mut vis) in &mut corona_q {
        tr.translation = Vec3::new(sun_pos.x, sun_pos.y, tr.translation.z);
        tr.rotation = Quat::from_rotation_z(t * corona.spin_speed);
        let pulse = 1.0 + 0.06 * (t * 2.2 + corona.spin_speed * 5.0).sin();
        tr.scale = Vec3::splat(pulse);
        *vis = sun_vis;
    }

    // Cratered WGSL Moon position & silvery glow.
    let moon_pos = Vec3::new(
        clock.diurnal.moon.azimuth_x * ARC_RX,
        HORIZON_Y + clock.diurnal.moon.elevation * ARC_RY,
        -46.0,
    );
    let moon_elev = clock.diurnal.moon.elevation;
    let moon_vis = if moon_elev > -0.26 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    let moon_opacity =
        ((moon_elev + 0.24) / 0.35).clamp(0.0, 1.0) * (1.0 - clock.diurnal.daylight_factor * 0.55);

    for (mut tr, mut vis, mat_h) in &mut moon_q {
        tr.translation = moon_pos;
        *vis = moon_vis;
        if let Some(mut mat) = moon_mats.get_mut(&mat_h.0) {
            mat.data = DesertMoonUniform {
                base_color: LinearRgba::rgb(0.96, 0.95, 0.87),
                halo_color: LinearRgba::rgb(0.70, 0.82, 1.0),
                params: Vec4::new(
                    moon_opacity,
                    t,
                    clock.diurnal.daylight_factor,
                    ambient.celebration_aura,
                ),
            };
        }
    }

    // Festive golden sunbeams fanning from clock & pyramid tips on Celebrating.
    for (ray, mut tr, mut vis, mat_h) in &mut ray_q {
        if ambient.celebration_aura > 0.02 {
            *vis = Visibility::Visible;
            tr.rotation = Quat::from_rotation_z(t * ray.spin_speed);
            let s = ray.base_scale * (0.85 + 0.22 * ambient.celebration_aura);
            tr.scale = Vec3::splat(s);
            if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
                mat.color = Color::srgba(1.0, 0.90, 0.44, ambient.celebration_aura * 0.32);
            }
        } else {
            *vis = Visibility::Hidden;
        }
    }

    // Subtle dusty sand-mist veil during wrong-answer correction display.
    let veil_tint = blend_phase_color(
        clock.diurnal.weights,
        [0.84, 0.68, 0.52],
        [0.88, 0.74, 0.50],
        [0.64, 0.42, 0.36],
        [0.14, 0.16, 0.26],
    )
    .to_srgba();
    for mat_h in &veil_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(
                veil_tint.red,
                veil_tint.green,
                veil_tint.blue,
                ambient.sand_mist_veil * 0.24,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn animate_desert_pyramids_dunes_and_oasis(
    time: Res<Time>,
    clock: Res<GameClockState>,
    ambient: Res<DesertAmbientTimer>,
    mut pyr_mats: ResMut<Assets<DesertPyramidMaterial>>,
    mut dune_mats: ResMut<Assets<DesertDuneMaterial>>,
    mut water_mats: ResMut<Assets<DesertWaterMaterial>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    pyr_q: Query<(&PyramidFace, &MeshMaterial2d<DesertPyramidMaterial>)>,
    dune_q: Query<(&DesertDuneLayer, &MeshMaterial2d<DesertDuneMaterial>)>,
    water_q: Query<&MeshMaterial2d<DesertWaterMaterial>, With<OasisWaterPool>>,
    monument_q: Query<(&DesertMonumentShade, &MeshMaterial2d<ColorMaterial>)>,
) {
    let w = clock.diurnal.weights;
    let t = time.elapsed_secs();
    let daylight = clock.diurnal.daylight_factor;

    // Active celestial azimuth drives dynamic sunlit/shaded faces seamlessly day AND night.
    let active_body = if daylight >= 0.35 {
        clock.diurnal.sun
    } else {
        clock.diurnal.moon
    };
    let sun_x = active_body.azimuth_x;
    let left_lit = ((1.0 - sun_x) * 0.5).clamp(0.08, 0.98);
    let right_lit = ((1.0 + sun_x) * 0.5).clamp(0.08, 0.98);

    let haze_color = blend_phase_color(
        w,
        [0.98, 0.72, 0.48],
        [0.94, 0.85, 0.64],
        [0.92, 0.44, 0.28],
        [0.09, 0.12, 0.26],
    )
    .to_linear();

    // 1. Update WGSL Limestone Pyramids.
    let pyr_lit = blend_phase_color(
        w,
        [0.96, 0.72, 0.44],
        [0.95, 0.80, 0.50],
        [0.90, 0.48, 0.28],
        [0.24, 0.28, 0.44],
    )
    .to_linear();
    let pyr_shade = blend_phase_color(
        w,
        [0.54, 0.38, 0.34],
        [0.54, 0.42, 0.34],
        [0.38, 0.22, 0.26],
        [0.08, 0.10, 0.21],
    )
    .to_linear();
    let pyr_gold = blend_phase_color(
        w,
        [1.00, 0.78, 0.30],
        [1.00, 0.84, 0.28],
        [0.98, 0.58, 0.20],
        [0.64, 0.66, 0.78],
    )
    .to_linear();

    for (face, mat_h) in &pyr_q {
        let lit = if face.is_left_face {
            left_lit
        } else {
            right_lit
        };
        if let Some(mut mat) = pyr_mats.get_mut(&mat_h.0) {
            mat.data = DesertPyramidUniform {
                lit_color: pyr_lit,
                shade_color: pyr_shade,
                haze_color,
                gold_color: pyr_gold,
                lighting: Vec4::new(
                    lit,
                    if face.is_left_face { 1.0 } else { 0.0 },
                    daylight,
                    sun_x,
                ),
                details: Vec4::new(
                    face.courses,
                    face.aerial_haze,
                    ambient.celebration_aura,
                    ambient.sand_mist_veil,
                ),
            };
        }
    }

    // 2. Update WGSL Sculpted Dunes (warm sunlit windward + violet-blue day / indigo night leeward).
    let night_torch =
        ((1.0 - daylight).powf(1.4) + ambient.celebration_aura * 0.45).clamp(0.0, 1.2);
    let torch_flicker = 0.86 + 0.14 * (t * 11.4).sin() * (t * 7.3).cos();
    let torch_u = 0.5 + 224.0 / SKY_W;

    let dune_lit_pal = [
        blend_phase_color(
            w,
            [0.92, 0.66, 0.42],
            [0.94, 0.76, 0.44],
            [0.82, 0.42, 0.28],
            [0.19, 0.22, 0.36],
        ),
        blend_phase_color(
            w,
            [0.95, 0.68, 0.38],
            [0.96, 0.78, 0.40],
            [0.84, 0.44, 0.24],
            [0.16, 0.19, 0.32],
        ),
        blend_phase_color(
            w,
            [0.88, 0.58, 0.34],
            [0.92, 0.70, 0.34],
            [0.74, 0.36, 0.22],
            [0.13, 0.15, 0.27],
        ),
        blend_phase_color(
            w,
            [0.80, 0.50, 0.28],
            [0.86, 0.62, 0.28],
            [0.64, 0.28, 0.18],
            [0.10, 0.12, 0.22],
        ),
    ];
    let dune_shadow_pal = [
        blend_phase_color(
            w,
            [0.56, 0.42, 0.48],
            [0.54, 0.44, 0.52],
            [0.40, 0.24, 0.34],
            [0.09, 0.10, 0.22],
        ),
        blend_phase_color(
            w,
            [0.52, 0.38, 0.46],
            [0.50, 0.40, 0.50],
            [0.36, 0.20, 0.32],
            [0.07, 0.08, 0.19],
        ),
        blend_phase_color(
            w,
            [0.46, 0.32, 0.40],
            [0.44, 0.34, 0.44],
            [0.30, 0.16, 0.28],
            [0.06, 0.07, 0.16],
        ),
        blend_phase_color(
            w,
            [0.38, 0.26, 0.34],
            [0.38, 0.28, 0.38],
            [0.24, 0.14, 0.22],
            [0.04, 0.05, 0.13],
        ),
    ];
    let crest_rim = blend_phase_color(
        w,
        [1.00, 0.84, 0.58],
        [1.00, 0.92, 0.68],
        [1.00, 0.64, 0.36],
        [0.44, 0.52, 0.72],
    )
    .to_linear();

    for (layer, mat_h) in &dune_q {
        let idx = (layer.layer_idx as usize).min(3);
        let layer_torch = if idx >= 2 {
            night_torch * torch_flicker
        } else {
            0.0
        };
        if let Some(mut mat) = dune_mats.get_mut(&mat_h.0) {
            mat.data = DesertDuneUniform {
                sunlit_color: dune_lit_pal[idx].to_linear(),
                shadow_color: dune_shadow_pal[idx].to_linear(),
                crest_rim_color: crest_rim,
                haze_color,
                params: Vec4::new(sun_x, daylight, t, layer.ripple_scale),
                contour: Vec4::new(
                    layer.ridge_freq,
                    layer.ridge_phase,
                    layer.distance_haze,
                    ambient.sand_mist_veil,
                ),
                accent: Vec4::new(
                    torch_u,
                    layer_torch,
                    ambient.celebration_aura,
                    idx as f32 / 3.0,
                ),
            };
        }
    }

    // 3. Update WGSL Oasis Water Pool (live sky reflection + sun/moon glint + torch reflection).
    let sky_zenith = blend_phase_color(
        w,
        DESERT_SKY_PALETTE.zenith_morning,
        DESERT_SKY_PALETTE.zenith_day,
        DESERT_SKY_PALETTE.zenith_evening,
        DESERT_SKY_PALETTE.zenith_night,
    )
    .to_linear();
    let deep_water = blend_phase_color(
        w,
        [0.14, 0.48, 0.58],
        [0.08, 0.48, 0.60],
        [0.24, 0.24, 0.44],
        [0.04, 0.10, 0.24],
    )
    .to_linear();
    let glint_color = blend_phase_color(
        w,
        [1.0, 0.84, 0.52],
        [1.0, 0.96, 0.74],
        [1.0, 0.62, 0.34],
        [0.74, 0.86, 1.0],
    )
    .to_linear();
    let active_cel_u = (0.5 + active_body.azimuth_x * 0.36).clamp(0.14, 0.86);

    for mat_h in &water_q {
        if let Some(mut mat) = water_mats.get_mut(&mat_h.0) {
            mat.data = DesertWaterUniform {
                sky_zenith,
                sky_horizon: haze_color,
                deep_water,
                glint_color,
                params: Vec4::new(t, daylight, active_cel_u, night_torch * torch_flicker),
            };
        }
    }

    // 4. Update carved stone monuments, Sphinx, obelisk, and foreground ruins.
    let bg_lit = blend_phase_color(
        w,
        [0.90, 0.66, 0.42],
        [0.90, 0.74, 0.46],
        [0.78, 0.40, 0.26],
        [0.20, 0.23, 0.36],
    );
    let bg_shade = blend_phase_color(
        w,
        [0.52, 0.38, 0.34],
        [0.54, 0.42, 0.34],
        [0.36, 0.20, 0.24],
        [0.08, 0.10, 0.20],
    );
    let fg_lit = blend_phase_color(
        w,
        [0.80, 0.56, 0.34],
        [0.82, 0.62, 0.34],
        [0.64, 0.32, 0.20],
        [0.14, 0.16, 0.26],
    );
    let fg_shade = blend_phase_color(
        w,
        [0.44, 0.28, 0.24],
        [0.44, 0.30, 0.24],
        [0.28, 0.14, 0.16],
        [0.06, 0.07, 0.14],
    );

    for (mon, mat_h) in &monument_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = match (mon.is_foreground, mon.is_lit_side) {
                (false, true) => bg_lit,
                (false, false) => bg_shade,
                (true, true) => fg_lit,
                (true, false) => fg_shade,
            };
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_desert_flora_birds_and_torches(
    time: Res<Time>,
    clock: Res<GameClockState>,
    loop_state: Res<GameLoopState>,
    ambient: Res<DesertAmbientTimer>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    trunk_q: Query<(&DesertPalmTrunkPart, &MeshMaterial2d<ColorMaterial>)>,
    mut frond_q: Query<
        (
            &DesertPalmFrond,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<DesertGrassTuft>,
            Without<DesertBird>,
            Without<OasisTorchFlame>,
            Without<OasisTorchGlow>,
        ),
    >,
    mut grass_q: Query<
        (
            &DesertGrassTuft,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<DesertPalmFrond>,
            Without<DesertBird>,
            Without<OasisTorchFlame>,
            Without<OasisTorchGlow>,
        ),
    >,
    mut bird_q: Query<
        (&DesertBird, &mut Transform, &mut Visibility),
        (
            Without<DesertPalmFrond>,
            Without<DesertGrassTuft>,
            Without<OasisTorchFlame>,
            Without<OasisTorchGlow>,
        ),
    >,
    mut flame_q: Query<
        (
            &OasisTorchFlame,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<DesertPalmFrond>,
            Without<DesertGrassTuft>,
            Without<DesertBird>,
            Without<OasisTorchGlow>,
        ),
    >,
    mut glow_q: Query<
        (
            &OasisTorchGlow,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<DesertPalmFrond>,
            Without<DesertGrassTuft>,
            Without<DesertBird>,
            Without<OasisTorchFlame>,
        ),
    >,
) {
    let w = clock.diurnal.weights;
    let t = time.elapsed_secs();
    let dt = time.delta_secs();
    let daylight = clock.diurnal.daylight_factor;

    // 1. Palm trunks & multi-layered swaying fronds.
    let trunk_shade = blend_phase_color(
        w,
        [0.36, 0.22, 0.16],
        [0.38, 0.24, 0.14],
        [0.28, 0.14, 0.12],
        [0.08, 0.08, 0.15],
    );
    let trunk_lit = blend_phase_color(
        w,
        [0.58, 0.38, 0.22],
        [0.60, 0.42, 0.22],
        [0.46, 0.24, 0.16],
        [0.14, 0.14, 0.24],
    );
    for (part, mat_h) in &trunk_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = if part.is_highlight {
                trunk_lit
            } else {
                trunk_shade
            };
        }
    }

    let (sway_speed, sway_mult, droop_offset) = match loop_state.phase {
        GameLoopPhase::Celebrating => (5.0, 2.1, 0.07),
        GameLoopPhase::ShowingCorrection => (1.1, 0.45, -0.12),
        _ => (1.85, 1.0, 0.0),
    };
    let frond_front = blend_phase_color(
        w,
        [0.24, 0.54, 0.28],
        [0.22, 0.60, 0.26],
        [0.26, 0.34, 0.20],
        [0.08, 0.17, 0.17],
    );
    let frond_back = blend_phase_color(
        w,
        [0.15, 0.36, 0.22],
        [0.14, 0.42, 0.20],
        [0.16, 0.22, 0.16],
        [0.05, 0.11, 0.13],
    );
    for (frond, mut tr, mat_h) in &mut frond_q {
        let sway = (t * sway_speed + frond.sway_phase).sin() * frond.sway_amp * sway_mult;
        tr.rotation = Quat::from_rotation_z(frond.base_angle + sway + droop_offset);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = if frond.is_back_layer {
                frond_back
            } else {
                frond_front
            };
        }
    }

    // 2. Foreground desert grass tufts swaying gently.
    let grass_col = blend_phase_color(
        w,
        [0.34, 0.46, 0.22],
        [0.36, 0.52, 0.22],
        [0.30, 0.28, 0.16],
        [0.07, 0.11, 0.13],
    );
    for (grass, mut tr, mat_h) in &mut grass_q {
        let sway = (t * 2.4 + grass.phase).sin() * 0.08 * sway_mult;
        tr.rotation = Quat::from_rotation_z(grass.base_angle + sway);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = grass_col;
        }
    }

    // 3. Ambient daytime soaring birds + celebratory soaring flock.
    let is_celebrating =
        loop_state.phase == GameLoopPhase::Celebrating || ambient.celebration_aura > 0.15;
    let show_ambient_birds = daylight > 0.32;
    for (bird, mut tr, mut vis) in &mut bird_q {
        let visible = if bird.celebration_only {
            is_celebrating
        } else {
            show_ambient_birds || is_celebrating
        };
        *vis = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if visible {
            let span = 1850.0;
            let boost = if is_celebrating && !bird.celebration_only {
                1.9
            } else {
                1.0
            };
            let x = ((tr.translation.x + bird.speed * boost * dt + span * 0.5).rem_euclid(span))
                - span * 0.5;
            let y = bird.base_y + (t * 2.5 + bird.phase).sin() * 14.0;
            tr.translation.x = x;
            tr.translation.y = y;
            tr.scale.y = (0.58 + 0.42 * (t * 8.2 + bird.phase).sin().abs()) * tr.scale.x.abs();
        }
    }

    // 4. Dusk-lit flickering oasis torches / braziers (flaring brightly during Celebrating!).
    let torch_strength =
        ((1.0 - daylight).powf(1.35) + ambient.celebration_aura * 0.85).clamp(0.0, 1.35);
    for (flame, mut tr, mat_h) in &mut flame_q {
        let flick = 0.84 + 0.16 * (t * 13.0 + flame.phase).sin() * (t * 8.3 - flame.phase).cos();
        let flare = 1.0 + ambient.celebration_aura * 0.55;
        tr.scale = Vec3::new(0.88 + 0.18 * flick, (0.90 + 0.25 * flick) * flare, 1.0);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(1.0, 0.86, 0.34, (torch_strength * flick).clamp(0.0, 1.0));
        }
    }
    for (glow, mut tr, mat_h) in &mut glow_q {
        let flick = 0.86 + 0.14 * (t * 10.5 + glow.phase).sin();
        let flare = 1.0 + ambient.celebration_aura * 0.50;
        tr.scale = Vec3::splat((0.92 + 0.14 * flick) * flare);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(
                1.0,
                0.60,
                0.16,
                (torch_strength * 0.36 * flick).clamp(0.0, 0.65),
            );
        }
    }
}

fn emit_desert_particles_and_feedback(
    time: Res<Time>,
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    mut ambient: ResMut<DesertAmbientTimer>,
    mut eval_reader: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    if active_scene.current.as_str() != DESERT_SCENE_ID {
        return;
    }

    let dt = time.delta_secs();
    let daylight = clock.diurnal.daylight_factor;

    // 1. Ambient wind-swept golden sand streams drifting along dune crests by day.
    if daylight > 0.30 {
        ambient.sand_timer += dt;
        if ambient.sand_timer >= 0.36 {
            ambient.sand_timer = 0.0;
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(-390.0, -225.0),
                spread: Vec2::new(60.0, 68.0),
                count: 3,
                shape: ParticleShape::Circle,
                colors: vec![
                    Color::srgba(1.0, 0.88, 0.56, 0.52),
                    Color::srgba(0.96, 0.78, 0.44, 0.42),
                ],
                speed_min: 88.0,
                speed_max: 165.0,
                angle_min_rad: -0.08,
                angle_max_rad: 0.14,
                gravity: Vec2::new(14.0, -5.0),
                lifetime_min: 2.0,
                lifetime_max: 3.4,
                start_scale: 0.42,
                end_scale: 0.14,
                z_depth: -9.5,
            });
        }
    }

    // 2. Ambient nighttime glowing torch sparks & soft moonlit dust motes.
    if daylight < 0.48 {
        ambient.ember_timer += dt;
        if ambient.ember_timer >= 0.38 {
            ambient.ember_timer = 0.0;
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(224.0, -250.0),
                spread: Vec2::new(42.0, 8.0),
                count: 2,
                shape: ParticleShape::Diamond,
                colors: vec![
                    Color::srgba(1.0, 0.78, 0.24, 0.92),
                    Color::srgba(1.0, 0.52, 0.14, 0.82),
                ],
                speed_min: 24.0,
                speed_max: 52.0,
                angle_min_rad: PI * 0.36,
                angle_max_rad: PI * 0.64,
                gravity: Vec2::new(8.0, 12.0),
                lifetime_min: 1.2,
                lifetime_max: 2.2,
                start_scale: 0.36,
                end_scale: 0.08,
                z_depth: -8.2,
            });
        }

        ambient.moon_dust_timer += dt;
        if ambient.moon_dust_timer >= 0.65 {
            ambient.moon_dust_timer = 0.0;
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(40.0, -140.0),
                spread: Vec2::new(280.0, 160.0),
                count: 2,
                shape: ParticleShape::Circle,
                colors: vec![
                    Color::srgba(0.84, 0.92, 1.0, 0.58),
                    Color::srgba(1.0, 0.94, 0.68, 0.52),
                ],
                speed_min: 8.0,
                speed_max: 22.0,
                angle_min_rad: 0.2,
                angle_max_rad: PI - 0.2,
                gravity: Vec2::new(3.0, 4.0),
                lifetime_min: 2.2,
                lifetime_max: 3.6,
                start_scale: 0.28,
                end_scale: 0.48,
                z_depth: -8.0,
            });
        }
    }

    // 3. Thematic celebratory or gentle-sad particle bursts on answer evaluation!
    for ev in eval_reader.read() {
        if ev.evaluation.is_correct {
            // Festive vortex of golden desert stars & lapis/turquoise gems around the clock!
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(0.0, -20.0),
                spread: Vec2::new(190.0, 140.0),
                count: 42,
                shape: ParticleShape::Star,
                colors: vec![
                    Color::srgb(1.0, 0.86, 0.22),
                    Color::srgb(0.18, 0.78, 0.86),
                    Color::srgb(1.0, 0.60, 0.22),
                    Color::srgb(1.0, 0.96, 0.72),
                ],
                speed_min: 115.0,
                speed_max: 275.0,
                angle_min_rad: 0.0,
                angle_max_rad: TAU,
                gravity: Vec2::new(0.0, -135.0),
                lifetime_min: 1.3,
                lifetime_max: 2.4,
                start_scale: 1.35,
                end_scale: 0.32,
                z_depth: 5.0,
            });
            // Twin golden sparkle fountains rising from the Great & Eastern pyramid apices!
            for &tip in &[Vec2::new(-268.0, -20.0), Vec2::new(264.0, -40.0)] {
                bursts.write(ParticleBurstMessage {
                    origin: tip,
                    spread: Vec2::new(16.0, 12.0),
                    count: 14,
                    shape: ParticleShape::Diamond,
                    colors: vec![Color::srgb(1.0, 0.90, 0.32), Color::srgb(1.0, 0.98, 0.78)],
                    speed_min: 80.0,
                    speed_max: 195.0,
                    angle_min_rad: PI * 0.25,
                    angle_max_rad: PI * 0.75,
                    gravity: Vec2::new(0.0, -110.0),
                    lifetime_min: 1.1,
                    lifetime_max: 2.0,
                    start_scale: 0.95,
                    end_scale: 0.20,
                    z_depth: 4.5,
                });
            }
        } else {
            // Soft gust of warm desert sand mist settling gently downward.
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(-80.0, 120.0),
                spread: Vec2::new(260.0, 60.0),
                count: 24,
                shape: ParticleShape::Circle,
                colors: vec![
                    Color::srgba(0.84, 0.68, 0.48, 0.48),
                    Color::srgba(0.68, 0.56, 0.64, 0.42),
                ],
                speed_min: 28.0,
                speed_max: 68.0,
                angle_min_rad: -PI * 0.65,
                angle_max_rad: -PI * 0.12,
                gravity: Vec2::new(16.0, -22.0),
                lifetime_min: 1.6,
                lifetime_max: 2.8,
                start_scale: 1.15,
                end_scale: 1.65,
                z_depth: 4.0,
            });
        }
    }
}

/// Builds a smooth concentric radial-falloff disc using vertex alpha for soft torch glow without hard circle edges.
fn build_radial_glow_mesh(radius: f32, segments: usize) -> Mesh {
    let segs = segments.max(12);
    let rings: [(f32, f32); 3] = [(0.36, 0.50), (0.70, 0.16), (1.0, 0.0)];

    let mut positions = Vec::with_capacity(1 + rings.len() * segs);
    let mut normals = Vec::with_capacity(1 + rings.len() * segs);
    let mut colors = Vec::with_capacity(1 + rings.len() * segs);
    let mut uvs = Vec::with_capacity(1 + rings.len() * segs);
    let mut indices = Vec::with_capacity(segs * 3 + (rings.len() - 1) * segs * 6);

    // Center vertex.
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

    // Center fan to ring 0.
    for i in 0..segs {
        let next = (i + 1) % segs;
        indices.extend_from_slice(&[0, 1 + i as u32, 1 + next as u32]);
    }

    // Concentric fade quads between rings.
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
