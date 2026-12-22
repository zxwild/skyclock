use std::f32::consts::{PI, TAU};

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use clock_core::{GameLoopPhase, SceneId, SceneMetadata};
use clock_engine::game_loop::GameLoopState;
use clock_engine::resources::{
    AnswerEvaluatedMessage, ClockTheme, GameClockState, SpawnSceneMessage,
};
use clock_engine::scene_plugin::{ActiveScene, ClockScenePlugin, SceneRoot};
use clock_engine::viewport::SCENE_2D_LAYER;

use crate::particles::{ParticleBurstMessage, ParticleShape};
use crate::sky_shader::{DiurnalSkyMaterial, DiurnalSkyPalette, blend_phase_color};
use crate::svg_geometry::{build_horizon_ribbon_mesh, build_star_mesh, build_svg_polygon_mesh};

pub const BEACH_SCENE_ID: &str = "beach";

const SKY_W: f32 = 2400.0;
const SKY_H: f32 = 1080.0;
const ARC_RX: f32 = 345.0;
const ARC_RY: f32 = 286.0;
const HORIZON_Y: f32 = 28.0;

/// Diurnal WGSL sky palette tailored for the Sunny Beach coastal world.
pub const BEACH_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.34, 0.58, 0.86],
    zenith_day: [0.10, 0.58, 0.94],
    zenith_evening: [0.34, 0.20, 0.50],
    zenith_night: [0.03, 0.07, 0.20],
    horizon_morning: [1.00, 0.76, 0.54],
    horizon_day: [0.74, 0.94, 0.98],
    horizon_evening: [1.00, 0.46, 0.30],
    horizon_night: [0.08, 0.16, 0.34],
    sun_glow_morning: [1.0, 0.84, 0.46],
    sun_glow_day: [1.0, 0.96, 0.66],
    sun_glow_evening: [1.0, 0.50, 0.26],
    star_intensity: 1.0,
    heat_shimmer: 0.42,
    cloud_density: 0.46,
};

/// Warm driftwood-coral & ocean-blue clock theme paired with the Sunny Beach world.
pub fn beach_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.92, 0.50, 0.34),
        bezel_metallic: 0.44,
        face_color: Color::srgb(0.99, 0.97, 0.91),
        inner_ring_color: Color::srgb(0.94, 0.86, 0.70),
        major_tick_color: Color::srgb(0.08, 0.24, 0.42),
        minor_tick_color: Color::srgb(0.40, 0.52, 0.62),
        hour_numeral_color: Color::srgb(0.08, 0.24, 0.42),
        minute_numeral_color: Color::srgb(0.99, 0.96, 0.88),
        hour_hand_color: Color::srgb(0.08, 0.26, 0.44),
        minute_hand_color: Color::srgb(0.14, 0.46, 0.62),
        second_hand_color: Color::srgb(0.92, 0.28, 0.22),
        hour_hand_hint_color: Color::srgb(0.90, 0.32, 0.22),
        minute_hand_hint_color: Color::srgb(0.10, 0.56, 0.70),
        second_hand_hint_color: Color::srgb(0.20, 0.68, 0.42),
        center_cap_color: Color::srgb(0.98, 0.78, 0.26),
        hour_sector_color: Color::srgba(0.98, 0.74, 0.22, 0.34),
        minute_arc_color: Color::srgba(0.12, 0.64, 0.78, 0.40),
        spin_glint_color: Color::srgba(1.0, 0.94, 0.56, 0.82),
    }
}

/// Scene 5: Sunny Beach plugin with rolling surf waves, palm tree, beach umbrella,
/// coastal lighthouse, seagulls, and moon/sun water reflections.
pub struct BeachScenePlugin;

impl ClockScenePlugin for BeachScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(BEACH_SCENE_ID),
            title_i18n_key: "scene-beach-title".to_string(),
            description_i18n_key: "scene-beach-desc".to_string(),
            music_profile_id: "beach".to_string(),
            accent_rgb: [0.94, 0.56, 0.34],
        }
    }

    fn build_scene(&self, app: &mut App) {
        app.init_resource::<BeachAmbientTimer>()
            .add_systems(
                Update,
                (
                    spawn_beach_scene,
                    animate_beach_sky_and_celestials,
                    animate_beach_ocean_and_shore,
                ),
            )
            .add_systems(
                PostUpdate,
                emit_beach_particles_and_feedback.before(crate::particles::ParticleSpawnSet),
            );
    }
}

#[derive(Resource, Default)]
struct BeachAmbientTimer {
    spray_timer: f32,
    celebration_aura: f32,
}

#[derive(Component)]
struct BeachSkyBackdrop;

#[derive(Component)]
struct BeachSunDisc;

#[derive(Component)]
struct BeachSunCorona;

#[derive(Component)]
struct BeachMoonCrescent;

#[derive(Component)]
struct BeachOceanBody;

#[derive(Component)]
struct BeachWaterReflection;

#[derive(Component)]
struct BeachSurfWave {
    base_y: f32,
    phase: f32,
}

#[derive(Component)]
struct BeachSandShore;

#[derive(Component)]
struct BeachPalmFrond {
    base_angle: f32,
    sway_phase: f32,
}

#[derive(Component)]
struct BeachLighthouseBeam;

#[derive(Component)]
struct BeachLighthouseLamp;

#[derive(Component)]
struct BeachSeagull {
    base_y: f32,
    speed: f32,
    phase: f32,
}

fn spawn_beach_scene(
    mut commands: Commands,
    mut spawn_events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut theme: ResMut<ClockTheme>,
    mut ambient_timer: ResMut<BeachAmbientTimer>,
) {
    let should_spawn = spawn_events
        .read()
        .any(|ev| ev.0.as_str() == BEACH_SCENE_ID);
    if !should_spawn {
        return;
    }

    *theme = beach_clock_theme();
    *ambient_timer = BeachAmbientTimer::default();
    let layer = RenderLayers::layer(SCENE_2D_LAYER);

    // 1. WGSL diurnal sky backdrop.
    let sky_mat = sky_mats.add(DiurnalSkyMaterial::default());
    commands.spawn((
        SceneRoot,
        BeachSkyBackdrop,
        Mesh2d(meshes.add(Rectangle::new(SKY_W, SKY_H))),
        MeshMaterial2d(sky_mat),
        Transform::from_xyz(0.0, 0.0, -10.0),
        layer.clone(),
    ));

    // 2. Seaside Sun, Corona, and Crescent Moon.
    commands.spawn((
        SceneRoot,
        BeachSunCorona,
        Mesh2d(meshes.add(build_star_mesh(12, 68.0, 46.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
            1.0, 0.88, 0.36, 0.44,
        )))),
        Transform::from_xyz(0.0, 240.0, -8.5),
        layer.clone(),
    ));
    commands.spawn((
        SceneRoot,
        BeachSunDisc,
        Mesh2d(meshes.add(Circle::new(42.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.96, 0.68)))),
        Transform::from_xyz(0.0, 240.0, -8.0),
        layer.clone(),
    ));
    let moon_svg = "M 10 -34 C -16 -34 -32 -16 -32 0 C -32 16 -16 34 10 34 \
                    C -6 26 -14 14 -14 0 C -14 -14 -6 -26 10 -34 Z";
    commands.spawn((
        SceneRoot,
        BeachMoonCrescent,
        Mesh2d(meshes.add(build_svg_polygon_mesh(moon_svg, 12))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.97, 0.98, 0.88)))),
        Transform::from_xyz(0.0, -240.0, -8.0),
        layer.clone(),
    ));

    // 3. Sparkling ocean horizon + dynamic sun/moon water reflection shimmer + animated surf waves.
    commands.spawn((
        SceneRoot,
        BeachOceanBody,
        Mesh2d(meshes.add(Rectangle::new(SKY_W, 200.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.08, 0.56, 0.80)))),
        Transform::from_xyz(0.0, -170.0, -6.5),
        layer.clone(),
    ));
    commands.spawn((
        SceneRoot,
        BeachWaterReflection,
        Mesh2d(meshes.add(Ellipse::new(82.0, 24.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
            1.0, 0.94, 0.64, 0.45,
        )))),
        Transform::from_xyz(0.0, -135.0, -6.1),
        layer.clone(),
    ));

    let surf_mesh = build_horizon_ribbon_mesh(SKY_W, -90.0, 72, |u| {
        8.0 * (u * TAU * 8.0).sin() + 4.0 * (u * TAU * 15.0).cos()
    });
    commands.spawn((
        SceneRoot,
        BeachSurfWave {
            base_y: -232.0,
            phase: 0.0,
        },
        Mesh2d(meshes.add(surf_mesh)),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
            0.88, 0.97, 1.0, 0.68,
        )))),
        Transform::from_xyz(0.0, -232.0, -5.5),
        layer.clone(),
    ));

    // 4. Warm golden sandy shore.
    let sand = build_horizon_ribbon_mesh(SKY_W, -440.0, 64, |u| {
        -255.0 + 16.0 * (u * TAU * 1.4).sin() + 8.0 * (u * TAU * 3.2 + 0.6).cos()
    });
    commands.spawn((
        SceneRoot,
        BeachSandShore,
        Mesh2d(meshes.add(sand)),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.96, 0.85, 0.58)))),
        Transform::from_xyz(0.0, 0.0, -4.5),
        layer.clone(),
    ));

    // 5. Left side coastal palm tree + striped beach umbrella.
    let trunk_svg = "M -12 0 Q -26 95 -6 205 Q 4 240 16 268 L 28 262 Q 16 230 8 195 Q -8 95 6 0 Z";
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(build_svg_polygon_mesh(trunk_svg, 10))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.52, 0.34, 0.20)))),
        Transform::from_xyz(-455.0, -275.0, -3.6),
        layer.clone(),
    ));
    let frond_mesh = meshes.add(build_svg_polygon_mesh(
        "M 0 0 Q 42 26 98 10 Q 124 0 134 -18 Q 92 -12 46 -2 Q 18 2 0 0 Z",
        10,
    ));
    for (idx, angle) in [-0.35_f32, 0.15, 0.72, 2.25, 2.82, 3.35].iter().enumerate() {
        commands.spawn((
            SceneRoot,
            BeachPalmFrond {
                base_angle: *angle,
                sway_phase: idx as f32 * 0.8,
            },
            Mesh2d(frond_mesh.clone()),
            MeshMaterial2d(
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.18, 0.62, 0.28))),
            ),
            Transform::from_xyz(-432.0, -12.0, -3.2).with_rotation(Quat::from_rotation_z(*angle)),
            layer.clone(),
        ));
    }

    // Striped red & cream beach umbrella on left sand (x = -342).
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(Rectangle::new(7.0, 96.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.84, 0.74, 0.56)))),
        Transform::from_xyz(-342.0, -236.0, -3.5).with_rotation(Quat::from_rotation_z(-0.14)),
        layer.clone(),
    ));
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(build_svg_polygon_mesh(
            "M -64 0 Q -32 42 0 44 Q 32 42 64 0 Z",
            10,
        ))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.94, 0.28, 0.24)))),
        Transform::from_xyz(-335.0, -196.0, -3.3).with_rotation(Quat::from_rotation_z(-0.14)),
        layer.clone(),
    ));
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(build_svg_polygon_mesh(
            "M -22 0 Q -10 40 0 44 Q 10 40 22 0 Z",
            8,
        ))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.99, 0.96, 0.90)))),
        Transform::from_xyz(-335.0, -196.0, -3.2).with_rotation(Quat::from_rotation_z(-0.14)),
        layer.clone(),
    ));

    // 6. Right side red-and-white coastal lighthouse on rocky headland (x = 430).
    let lx = 430.0;
    let ly = -245.0;
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(Ellipse::new(78.0, 26.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.46, 0.44, 0.44)))),
        Transform::from_xyz(lx, ly - 10.0, -3.8),
        layer.clone(),
    ));
    // Alternating white/red lighthouse tower segments.
    for (i, (w, col)) in [
        (54.0, Color::srgb(0.96, 0.95, 0.92)),
        (48.0, Color::srgb(0.88, 0.24, 0.22)),
        (42.0, Color::srgb(0.96, 0.95, 0.92)),
        (36.0, Color::srgb(0.88, 0.24, 0.22)),
    ]
    .iter()
    .enumerate()
    {
        commands.spawn((
            SceneRoot,
            Mesh2d(meshes.add(Rectangle::new(*w, 42.0))),
            MeshMaterial2d(color_mats.add(ColorMaterial::from_color(*col))),
            Transform::from_xyz(lx, ly + 20.0 + i as f32 * 40.0, -3.5),
            layer.clone(),
        ));
    }
    // Lighthouse lantern glass & red dome cap.
    commands.spawn((
        SceneRoot,
        BeachLighthouseLamp,
        Mesh2d(meshes.add(Rectangle::new(28.0, 26.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.92, 0.46)))),
        Transform::from_xyz(lx, ly + 174.0, -3.3),
        layer.clone(),
    ));
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(build_svg_polygon_mesh("M -22 0 Q 0 26 22 0 Z", 8))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.82, 0.20, 0.20)))),
        Transform::from_xyz(lx, ly + 186.0, -3.2),
        layer.clone(),
    ));
    // Sweeping golden lighthouse beam visible at dusk & night.
    commands.spawn((
        SceneRoot,
        BeachLighthouseBeam,
        Mesh2d(meshes.add(build_svg_polygon_mesh("M 0 0 L -260 52 L -260 -52 Z", 2))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
            1.0, 0.92, 0.50, 0.0,
        )))),
        Transform::from_xyz(lx, ly + 174.0, -3.4),
        layer.clone(),
    ));

    // 7. Soaring white coastal seagulls.
    let gull_mesh = meshes.add(build_svg_polygon_mesh(
        "M -22 0 Q -11 12 0 2 Q 11 12 22 0 Q 11 5 0 -2 Q -11 5 -22 0 Z",
        6,
    ));
    for &(gx, gy, speed, phase) in &[
        (-360.0, 210.0, 44.0, 0.0),
        (-120.0, 250.0, 38.0, 1.8),
        (240.0, 190.0, 50.0, 3.6),
    ] {
        commands.spawn((
            SceneRoot,
            BeachSeagull {
                base_y: gy,
                speed,
                phase,
            },
            Mesh2d(gull_mesh.clone()),
            MeshMaterial2d(
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.98, 0.98, 0.98))),
            ),
            Transform::from_xyz(gx, gy, -4.0),
            layer.clone(),
        ));
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_beach_sky_and_celestials(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    ambient: Res<BeachAmbientTimer>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    sky_q: Query<&MeshMaterial2d<DiurnalSkyMaterial>, With<BeachSkyBackdrop>>,
    mut sun_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<BeachSunDisc>,
            Without<BeachSunCorona>,
            Without<BeachMoonCrescent>,
        ),
    >,
    mut corona_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<BeachSunCorona>,
            Without<BeachSunDisc>,
            Without<BeachMoonCrescent>,
        ),
    >,
    mut moon_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<BeachMoonCrescent>,
            Without<BeachSunDisc>,
            Without<BeachSunCorona>,
        ),
    >,
) {
    if active_scene.current.as_str() != BEACH_SCENE_ID {
        return;
    }

    let d = &clock.diurnal;
    let elapsed = time.elapsed_secs();

    if let Ok(mat_h) = sky_q.single()
        && let Some(mut mat) = sky_mats.get_mut(&mat_h.0)
    {
        mat.data = BEACH_SKY_PALETTE.evaluate_uniform(
            d,
            elapsed,
            ambient.celebration_aura,
            SKY_W,
            SKY_H,
            ARC_RX,
            ARC_RY,
            HORIZON_Y,
        );
    }

    let sun_pos = Vec2::new(
        d.sun.azimuth_x * ARC_RX,
        HORIZON_Y + d.sun.elevation * ARC_RY,
    );
    let sun_vis = ((d.sun.elevation + 0.14) / 0.24).clamp(0.0, 1.0);
    if let Ok((mut tr, mat_h)) = sun_q.single_mut() {
        tr.translation.x = sun_pos.x;
        tr.translation.y = sun_pos.y;
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let c = blend_phase_color(
                d.weights,
                [1.0, 0.88, 0.50],
                [1.0, 0.97, 0.72],
                [1.0, 0.56, 0.30],
                [1.0, 0.60, 0.32],
            )
            .to_srgba();
            mat.color = Color::srgba(c.red, c.green, c.blue, sun_vis);
        }
    }
    if let Ok((mut tr, mat_h)) = corona_q.single_mut() {
        tr.translation.x = sun_pos.x;
        tr.translation.y = sun_pos.y;
        tr.rotation = Quat::from_rotation_z(elapsed * 0.24);
        tr.scale =
            Vec3::splat(1.0 + 0.08 * (elapsed * 2.4).sin() + 0.20 * ambient.celebration_aura);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(
                1.0,
                0.88,
                0.38,
                sun_vis * (0.40 + 0.28 * ambient.celebration_aura),
            );
        }
    }

    let moon_pos = Vec2::new(
        d.moon.azimuth_x * ARC_RX,
        HORIZON_Y + d.moon.elevation * ARC_RY,
    );
    let moon_vis = ((d.moon.elevation + 0.14) / 0.24).clamp(0.0, 1.0);
    if let Ok((mut tr, mat_h)) = moon_q.single_mut() {
        tr.translation.x = moon_pos.x;
        tr.translation.y = moon_pos.y;
        tr.rotation = Quat::from_rotation_z(-0.24);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(0.96, 0.98, 0.88, moon_vis);
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_beach_ocean_and_shore(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    ocean_q: Query<&MeshMaterial2d<ColorMaterial>, With<BeachOceanBody>>,
    sand_q: Query<&MeshMaterial2d<ColorMaterial>, (With<BeachSandShore>, Without<BeachOceanBody>)>,
    mut refl_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<BeachWaterReflection>,
            Without<BeachSurfWave>,
            Without<BeachPalmFrond>,
            Without<BeachLighthouseBeam>,
            Without<BeachSeagull>,
        ),
    >,
    mut surf_q: Query<
        (&BeachSurfWave, &mut Transform),
        (
            Without<BeachWaterReflection>,
            Without<BeachPalmFrond>,
            Without<BeachLighthouseBeam>,
            Without<BeachSeagull>,
        ),
    >,
    mut frond_q: Query<
        (&BeachPalmFrond, &mut Transform),
        (
            Without<BeachWaterReflection>,
            Without<BeachSurfWave>,
            Without<BeachLighthouseBeam>,
            Without<BeachSeagull>,
        ),
    >,
    mut beam_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<BeachLighthouseBeam>,
            Without<BeachWaterReflection>,
            Without<BeachSurfWave>,
            Without<BeachPalmFrond>,
            Without<BeachSeagull>,
        ),
    >,
    lamp_q: Query<
        &MeshMaterial2d<ColorMaterial>,
        (
            With<BeachLighthouseLamp>,
            Without<BeachOceanBody>,
            Without<BeachSandShore>,
            Without<BeachWaterReflection>,
            Without<BeachLighthouseBeam>,
        ),
    >,
    mut gull_q: Query<
        (&BeachSeagull, &mut Transform),
        (
            Without<BeachWaterReflection>,
            Without<BeachSurfWave>,
            Without<BeachPalmFrond>,
            Without<BeachLighthouseBeam>,
        ),
    >,
) {
    if active_scene.current.as_str() != BEACH_SCENE_ID {
        return;
    }

    let d = &clock.diurnal;
    let w = d.weights;
    let dt = time.delta_secs();
    let elapsed = time.elapsed_secs();
    let night_factor = (1.0 - d.daylight_factor).clamp(0.0, 1.0);

    if let Ok(mat_h) = ocean_q.single()
        && let Some(mut mat) = color_mats.get_mut(&mat_h.0)
    {
        mat.color = blend_phase_color(
            w,
            [0.16, 0.56, 0.78],
            [0.06, 0.54, 0.82],
            [0.26, 0.30, 0.54],
            [0.05, 0.14, 0.30],
        );
    }

    if let Ok(mat_h) = sand_q.single()
        && let Some(mut mat) = color_mats.get_mut(&mat_h.0)
    {
        mat.color = blend_phase_color(
            w,
            [0.94, 0.78, 0.56],
            [0.97, 0.87, 0.60],
            [0.82, 0.54, 0.42],
            [0.32, 0.34, 0.44],
        );
    }

    // Water shimmer tracks whichever celestial body (Sun or Moon) is above the horizon.
    if let Ok((mut tr, mat_h)) = refl_q.single_mut() {
        let is_sun = d.sun.elevation >= d.moon.elevation;
        let active_x = if is_sun {
            d.sun.azimuth_x
        } else {
            d.moon.azimuth_x
        } * ARC_RX;
        let elev = if is_sun {
            d.sun.elevation
        } else {
            d.moon.elevation
        };
        let vis = ((elev + 0.10) / 0.25).clamp(0.0, 1.0);
        tr.translation.x = active_x;
        tr.scale = Vec3::new(1.0 + 0.18 * (elapsed * 3.0).sin(), 1.0, 1.0);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = if is_sun {
                Color::srgba(1.0, 0.90, 0.54, vis * 0.48)
            } else {
                Color::srgba(0.84, 0.92, 1.0, vis * 0.38)
            };
        }
    }

    for (wave, mut tr) in &mut surf_q {
        tr.translation.x = (elapsed * 1.1 + wave.phase).sin() * 24.0;
        tr.translation.y = wave.base_y + (elapsed * 1.8 + wave.phase).sin() * 7.0;
    }

    for (frond, mut tr) in &mut frond_q {
        let sway = (elapsed * 1.65 + frond.sway_phase).sin() * 0.085;
        tr.rotation = Quat::from_rotation_z(frond.base_angle + sway);
    }

    let beam_vis = ((night_factor - 0.16) / 0.50).clamp(0.0, 1.0);
    if let Ok((mut tr, mat_h)) = beam_q.single_mut() {
        tr.rotation = Quat::from_rotation_z((elapsed * 0.9).sin() * 0.28);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(1.0, 0.92, 0.50, beam_vis * 0.30);
        }
    }
    if let Ok(mat_h) = lamp_q.single()
        && let Some(mut mat) = color_mats.get_mut(&mat_h.0)
    {
        mat.color = if beam_vis > 0.2 {
            Color::srgb(1.0, 0.94, 0.50)
        } else {
            Color::srgb(0.82, 0.92, 0.96)
        };
    }

    for (gull, mut tr) in &mut gull_q {
        tr.translation.x += gull.speed * dt;
        if tr.translation.x > 660.0 {
            tr.translation.x = -660.0;
        }
        tr.translation.y = gull.base_y + (elapsed * 1.8 + gull.phase).sin() * 12.0;
        let flap = 0.72 + 0.34 * (elapsed * 5.8 + gull.phase).sin();
        tr.scale = Vec3::new(1.0, flap, 1.0);
    }
}

fn emit_beach_particles_and_feedback(
    active_scene: Res<ActiveScene>,
    loop_state: Res<GameLoopState>,
    time: Res<Time>,
    mut ambient: ResMut<BeachAmbientTimer>,
    mut answers: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    if active_scene.current.as_str() != BEACH_SCENE_ID {
        return;
    }

    let dt = time.delta_secs();
    let target_aura = if loop_state.phase == GameLoopPhase::Celebrating {
        1.0
    } else {
        0.0
    };
    ambient.celebration_aura += (target_aura - ambient.celebration_aura) * (dt * 4.0).min(1.0);

    // Subtle sea-spray sparkles drifting above the breaking waves.
    ambient.spray_timer += dt;
    if ambient.spray_timer >= 0.38 {
        ambient.spray_timer = 0.0;
        bursts.write(ParticleBurstMessage {
            origin: Vec2::new(0.0, -228.0),
            spread: Vec2::new(480.0, 12.0),
            count: 2,
            shape: ParticleShape::Circle,
            colors: vec![
                Color::srgba(0.92, 0.98, 1.0, 0.55),
                Color::srgba(1.0, 0.96, 0.78, 0.48),
            ],
            speed_min: 18.0,
            speed_max: 42.0,
            angle_min_rad: 0.3,
            angle_max_rad: PI - 0.3,
            gravity: Vec2::new(6.0, -22.0),
            lifetime_min: 1.0,
            lifetime_max: 1.8,
            start_scale: 0.42,
            end_scale: 0.10,
            z_depth: 1.6,
        });
    }

    for ev in answers.read() {
        if ev.evaluation.is_correct {
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(0.0, 0.0),
                spread: Vec2::new(40.0, 40.0),
                count: 42,
                shape: ParticleShape::Star,
                colors: vec![
                    Color::srgb(1.0, 0.86, 0.24),
                    Color::srgb(1.0, 0.52, 0.36),
                    Color::srgb(0.22, 0.86, 0.96),
                    Color::srgb(1.0, 0.98, 0.82),
                ],
                speed_min: 120.0,
                speed_max: 320.0,
                angle_min_rad: 0.0,
                angle_max_rad: TAU,
                gravity: Vec2::new(0.0, -170.0),
                lifetime_min: 1.0,
                lifetime_max: 2.0,
                start_scale: 1.25,
                end_scale: 0.2,
                z_depth: 2.5,
            });
        } else {
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(0.0, 115.0),
                spread: Vec2::new(150.0, 20.0),
                count: 14,
                shape: ParticleShape::Circle,
                colors: vec![
                    Color::srgba(0.56, 0.82, 0.96, 0.76),
                    Color::srgba(0.76, 0.90, 0.98, 0.68),
                ],
                speed_min: 42.0,
                speed_max: 86.0,
                angle_min_rad: -PI * 0.62,
                angle_max_rad: -PI * 0.38,
                gravity: Vec2::new(0.0, -105.0),
                lifetime_min: 0.9,
                lifetime_max: 1.5,
                start_scale: 0.62,
                end_scale: 0.22,
                z_depth: 2.2,
            });
        }
    }
}
