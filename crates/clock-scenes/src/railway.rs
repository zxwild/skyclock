use std::f32::consts::{PI, TAU};

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use clock_core::{GameLoopPhase, SceneId, SceneMetadata};
use clock_engine::game_loop::GameLoopState;
use clock_engine::resources::{
    AnswerEvaluatedMessage, ClockHandStyle, ClockTheme, ClockVisualExtras, GameClockState,
    SpawnSceneMessage,
};
use clock_engine::scene_plugin::{ActiveScene, ClockScenePlugin, SceneRoot};
use clock_engine::viewport::SCENE_2D_LAYER;

use crate::particles::{ParticleBurstMessage, ParticleShape};
use crate::sky_shader::{DiurnalSkyMaterial, DiurnalSkyPalette, blend_phase_color};
use crate::svg_geometry::{build_horizon_ribbon_mesh, build_star_mesh, build_svg_polygon_mesh};

pub const RAILWAY_SCENE_ID: &str = "railway";

const SKY_W: f32 = 2400.0;
const SKY_H: f32 = 1080.0;
const ARC_RX: f32 = 345.0;
const ARC_RY: f32 = 286.0;
const HORIZON_Y: f32 = 28.0;

pub const RAILWAY_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.34, 0.50, 0.78],
    zenith_day: [0.16, 0.52, 0.88],
    zenith_evening: [0.26, 0.16, 0.44],
    zenith_night: [0.03, 0.05, 0.15],
    horizon_morning: [0.98, 0.74, 0.52],
    horizon_day: [0.78, 0.90, 0.98],
    horizon_evening: [0.96, 0.48, 0.28],
    horizon_night: [0.09, 0.13, 0.28],
    sun_glow_morning: [1.0, 0.84, 0.48],
    sun_glow_day: [1.0, 0.95, 0.70],
    sun_glow_evening: [1.0, 0.52, 0.26],
    star_intensity: 1.0,
    heat_shimmer: 0.05,
    cloud_density: 0.50,
};

/// Classic railway station clock in ornate dark cast-iron bezel with crisp high-contrast hands.
pub fn railway_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.18, 0.20, 0.24),
        bezel_metallic: 0.78,
        face_color: Color::srgb(0.99, 0.98, 0.94),
        inner_ring_color: Color::srgb(0.76, 0.74, 0.68),
        major_tick_color: Color::srgb(0.10, 0.11, 0.14),
        minor_tick_color: Color::srgb(0.38, 0.40, 0.45),
        hour_numeral_color: Color::srgb(0.10, 0.11, 0.14),
        minute_numeral_color: Color::srgb(0.96, 0.94, 0.86),
        hour_hand_color: Color::srgb(0.08, 0.09, 0.12),
        minute_hand_color: Color::srgb(0.14, 0.16, 0.20),
        second_hand_color: Color::srgb(0.88, 0.16, 0.14),
        hour_hand_hint_color: Color::srgb(0.84, 0.22, 0.16),
        minute_hand_hint_color: Color::srgb(0.12, 0.42, 0.72),
        second_hand_hint_color: Color::srgb(0.16, 0.62, 0.34),
        center_cap_color: Color::srgb(0.84, 0.66, 0.26),
        hour_sector_color: Color::srgba(0.96, 0.72, 0.22, 0.32),
        minute_arc_color: Color::srgba(0.16, 0.50, 0.84, 0.36),
        spin_glint_color: Color::srgba(1.0, 0.90, 0.52, 0.80),
    }
}

/// World 5: Railway Viaduct & Vintage Steam Train.
pub struct RailwayScenePlugin;

impl ClockScenePlugin for RailwayScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(RAILWAY_SCENE_ID),
            title_i18n_key: "scene-railway-title".to_string(),
            description_i18n_key: "scene-railway-desc".to_string(),
            music_profile_id: "railway".to_string(),
            accent_rgb: [0.76, 0.24, 0.22],
        }
    }

    fn build_scene(&self, app: &mut App) {
        app.init_resource::<RailwayAmbientState>()
            .add_systems(
                Update,
                (
                    spawn_railway_scene,
                    animate_railway_sky_and_celestials,
                    animate_railway_train_and_lights,
                ),
            )
            .add_systems(
                PostUpdate,
                emit_railway_particles_and_feedback.before(crate::particles::ParticleSpawnSet),
            );
    }
}

#[derive(Resource, Default)]
struct RailwayAmbientState {
    steam_timer: f32,
    celebration_aura: f32,
    train_x: f32,
    train_speed_mult: f32,
}

#[derive(Component)]
struct RailwaySkyBackdrop;

#[derive(Component)]
struct RailwaySunDisc;

#[derive(Component)]
struct RailwaySunCorona;

#[derive(Component)]
struct RailwayMoonCrescent;

#[derive(Component)]
struct RailwayValleyHill(u8);

#[derive(Component)]
struct ViaductStone;

#[derive(Component)]
struct SteamTrainRoot;

#[derive(Component)]
struct TrainHeadlampBeam;

#[derive(Component)]
struct ViaductLampGlow {
    phase: f32,
}

#[derive(Component)]
struct SemaphoreLamp {
    is_green: bool,
}

#[derive(Component)]
struct VillageWindowGlow {
    phase: f32,
}

#[allow(clippy::too_many_arguments)]
fn spawn_railway_scene(
    mut commands: Commands,
    mut spawn_events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
    mut state: ResMut<RailwayAmbientState>,
) {
    let should_spawn = spawn_events
        .read()
        .any(|ev| ev.0.as_str() == RAILWAY_SCENE_ID);
    if !should_spawn {
        return;
    }

    *theme = railway_clock_theme();
    *extras = ClockVisualExtras {
        hand_style: ClockHandStyle::Railway,
        ..default()
    };
    *state = RailwayAmbientState {
        steam_timer: 0.0,
        celebration_aura: 0.0,
        train_x: -540.0,
        train_speed_mult: 1.0,
    };

    let layer = RenderLayers::layer(SCENE_2D_LAYER);

    // 1. WGSL open diurnal sky.
    let sky_mat = sky_mats.add(DiurnalSkyMaterial::default());
    commands.spawn((
        SceneRoot,
        RailwaySkyBackdrop,
        Mesh2d(meshes.add(Rectangle::new(SKY_W, SKY_H))),
        MeshMaterial2d(sky_mat),
        Transform::from_xyz(0.0, 0.0, -10.0),
        layer.clone(),
    ));

    // 2. Sun, corona, and crescent Moon.
    commands.spawn((
        SceneRoot,
        RailwaySunCorona,
        Mesh2d(meshes.add(build_star_mesh(12, 66.0, 44.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
            1.0, 0.88, 0.42, 0.42,
        )))),
        Transform::from_xyz(0.0, 240.0, -8.5),
        layer.clone(),
    ));
    commands.spawn((
        SceneRoot,
        RailwaySunDisc,
        Mesh2d(meshes.add(Circle::new(40.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.96, 0.72)))),
        Transform::from_xyz(0.0, 240.0, -8.0),
        layer.clone(),
    ));
    let moon_svg = "M 10 -34 C -16 -34 -32 -16 -32 0 C -32 16 -16 34 10 34 \
                    C -6 26 -14 14 -14 0 C -14 -14 -6 -26 10 -34 Z";
    commands.spawn((
        SceneRoot,
        RailwayMoonCrescent,
        Mesh2d(meshes.add(build_svg_polygon_mesh(moon_svg, 12))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.96, 0.98, 0.90)))),
        Transform::from_xyz(0.0, -240.0, -8.0),
        layer.clone(),
    ));

    // 3. Distant green rolling valley hills below the viaduct.
    let far_hills = build_horizon_ribbon_mesh(SKY_W, -440.0, 72, |u| {
        -195.0 + 46.0 * (u * TAU * 1.4).sin() + 18.0 * (u * TAU * 3.2).cos()
    });
    commands.spawn((
        SceneRoot,
        RailwayValleyHill(0),
        Mesh2d(meshes.add(far_hills)),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.26, 0.48, 0.34)))),
        Transform::from_xyz(0.0, 0.0, -6.5),
        layer.clone(),
    ));

    let low_valley = build_horizon_ribbon_mesh(SKY_W, -440.0, 72, |u| {
        -290.0 + 20.0 * (u * TAU * 2.0 + 0.8).sin()
    });
    commands.spawn((
        SceneRoot,
        RailwayValleyHill(1),
        Mesh2d(meshes.add(low_valley)),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.18, 0.40, 0.26)))),
        Transform::from_xyz(0.0, 0.0, -5.8),
        layer.clone(),
    ));

    // Cozy miniature village cottages twinkling below the arches!
    for (idx, &(vx, vy)) in [
        (-455.0_f32, -315.0_f32),
        (-395.0, -322.0),
        (-210.0, -326.0),
        (225.0, -324.0),
        (395.0, -318.0),
        (465.0, -312.0),
    ]
    .iter()
    .enumerate()
    {
        commands.spawn((
            SceneRoot,
            Mesh2d(meshes.add(Rectangle::new(34.0, 22.0))),
            MeshMaterial2d(
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.76, 0.70, 0.62))),
            ),
            Transform::from_xyz(vx, vy, -5.2),
            layer.clone(),
        ));
        commands.spawn((
            SceneRoot,
            Mesh2d(meshes.add(build_svg_polygon_mesh("M -22 0 L 0 18 L 22 0 Z", 2))),
            MeshMaterial2d(
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.56, 0.24, 0.20))),
            ),
            Transform::from_xyz(vx, vy + 11.0, -5.1),
            layer.clone(),
        ));
        commands.spawn((
            SceneRoot,
            VillageWindowGlow {
                phase: idx as f32 * 1.2,
            },
            Mesh2d(meshes.add(Rectangle::new(8.0, 8.0))),
            MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                1.0, 0.84, 0.34, 0.0,
            )))),
            Transform::from_xyz(vx, vy - 1.0, -5.0),
            layer.clone(),
        ));
    }

    // 4. Grand stone arched viaduct spanning the lower foreground (y = -215..-380).
    let deck_y = -222.0;
    commands.spawn((
        SceneRoot,
        ViaductStone,
        Mesh2d(meshes.add(Rectangle::new(SKY_W, 24.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.54, 0.50, 0.46)))),
        Transform::from_xyz(0.0, deck_y, -4.4),
        layer.clone(),
    ));
    // Dark iron track rail along top of bridge deck.
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(Rectangle::new(SKY_W, 5.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.22, 0.24, 0.28)))),
        Transform::from_xyz(0.0, deck_y + 13.0, -4.2),
        layer.clone(),
    ));

    // Arched stone piers + evening viaduct pier lamps!
    let pier_xs = [
        -640.0_f32, -480.0, -320.0, -160.0, 0.0, 160.0, 320.0, 480.0, 640.0,
    ];
    let arch_spandrel = meshes.add(build_svg_polygon_mesh(
        "M -80 0 L 80 0 L 80 -64 Q 0 10 -80 -64 Z",
        10,
    ));
    for (idx, &px) in pier_xs.iter().enumerate() {
        // Tall tapered stone pier.
        commands.spawn((
            SceneRoot,
            ViaductStone,
            Mesh2d(meshes.add(Rectangle::new(34.0, 185.0))),
            MeshMaterial2d(
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.50, 0.47, 0.44))),
            ),
            Transform::from_xyz(px, deck_y - 104.0, -4.5),
            layer.clone(),
        ));
        // Arch spandrel connecting adjacent piers.
        if idx + 1 < pier_xs.len() {
            let mid_x = (px + pier_xs[idx + 1]) * 0.5;
            commands.spawn((
                SceneRoot,
                ViaductStone,
                Mesh2d(arch_spandrel.clone()),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.54, 0.50, 0.46))),
                ),
                Transform::from_xyz(mid_x, deck_y - 10.0, -4.5),
                layer.clone(),
            ));
        }

        // Vintage iron lamp post on outer piers (leaving center clock unobstructed).
        if px.abs() >= 300.0 && px.abs() <= 520.0 {
            commands.spawn((
                SceneRoot,
                Mesh2d(meshes.add(Rectangle::new(5.0, 52.0))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.18, 0.20, 0.24))),
                ),
                Transform::from_xyz(px, deck_y + 38.0, -4.0),
                layer.clone(),
            ));
            commands.spawn((
                SceneRoot,
                ViaductLampGlow {
                    phase: idx as f32 * 0.9,
                },
                Mesh2d(meshes.add(Circle::new(22.0))),
                MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                    1.0, 0.86, 0.40, 0.0,
                )))),
                Transform::from_xyz(px, deck_y + 66.0, -3.9),
                layer.clone(),
            ));
            commands.spawn((
                SceneRoot,
                Mesh2d(meshes.add(Circle::new(6.0))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.94, 0.68))),
                ),
                Transform::from_xyz(px, deck_y + 66.0, -3.8),
                layer.clone(),
            ));
        }
    }

    // Classic railway semaphore signal mast on the right approach (x = 415).
    let sx = 415.0;
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(Rectangle::new(7.0, 128.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.22, 0.24, 0.28)))),
        Transform::from_xyz(sx, deck_y + 76.0, -4.1),
        layer.clone(),
    ));
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(Rectangle::new(42.0, 10.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.90, 0.22, 0.20)))),
        Transform::from_xyz(sx - 18.0, deck_y + 124.0, -4.0)
            .with_rotation(Quat::from_rotation_z(-0.28)),
        layer.clone(),
    ));
    commands.spawn((
        SceneRoot,
        SemaphoreLamp { is_green: true },
        Mesh2d(meshes.add(Circle::new(7.5))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.22, 0.96, 0.44)))),
        Transform::from_xyz(sx - 4.0, deck_y + 124.0, -3.9),
        layer.clone(),
    ));

    // 5. Stylized vintage steam locomotive + tender + passenger coach crossing the viaduct!
    commands
        .spawn((
            SceneRoot,
            SteamTrainRoot,
            Transform::from_xyz(-540.0, deck_y + 16.0, -3.2),
            Visibility::Visible,
            layer.clone(),
        ))
        .with_children(|train| {
            // Headlamp cone projecting forward to the right at twilight/night.
            train.spawn((
                TrainHeadlampBeam,
                Mesh2d(meshes.add(build_svg_polygon_mesh("M 0 0 L 210 38 L 210 -24 Z", 2))),
                MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                    1.0, 0.94, 0.62, 0.0,
                )))),
                Transform::from_xyz(72.0, 26.0, -0.2),
                layer.clone(),
            ));
            // Locomotive boiler (deep emerald & brass)
            train.spawn((
                Mesh2d(meshes.add(Rectangle::new(82.0, 32.0))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.14, 0.40, 0.30))),
                ),
                Transform::from_xyz(24.0, 26.0, 0.0),
                layer.clone(),
            ));
            // Crimson cowcatcher & frame
            train.spawn((
                Mesh2d(meshes.add(Rectangle::new(98.0, 10.0))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.78, 0.18, 0.18))),
                ),
                Transform::from_xyz(20.0, 10.0, 0.1),
                layer.clone(),
            ));
            // Brass smokestack funnel
            train.spawn((
                Mesh2d(meshes.add(build_svg_polygon_mesh("M -6 0 L -10 24 L 10 24 L 6 0 Z", 2))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.18, 0.20, 0.24))),
                ),
                Transform::from_xyz(52.0, 40.0, 0.1),
                layer.clone(),
            ));
            // Engineer cab
            train.spawn((
                Mesh2d(meshes.add(Rectangle::new(36.0, 44.0))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.74, 0.20, 0.18))),
                ),
                Transform::from_xyz(-26.0, 32.0, 0.05),
                layer.clone(),
            ));
            train.spawn((
                Mesh2d(meshes.add(Rectangle::new(14.0, 14.0))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.90, 0.48))),
                ),
                Transform::from_xyz(-24.0, 38.0, 0.15),
                layer.clone(),
            ));
            // Passenger coach behind locomotive
            train.spawn((
                Mesh2d(meshes.add(Rectangle::new(108.0, 38.0))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.22, 0.34, 0.56))),
                ),
                Transform::from_xyz(-108.0, 29.0, 0.0),
                layer.clone(),
            ));
            for wx in [-142.0_f32, -118.0, -94.0, -70.0] {
                train.spawn((
                    Mesh2d(meshes.add(Rectangle::new(15.0, 14.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.90, 0.52))),
                    ),
                    Transform::from_xyz(wx, 34.0, 0.12),
                    layer.clone(),
                ));
            }
            // Classic iron wheels
            for wx in [-144.0_f32, -124.0, -88.0, -68.0, -24.0, 6.0, 32.0, 56.0] {
                train.spawn((
                    Mesh2d(meshes.add(Circle::new(8.5))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.16, 0.18, 0.22))),
                    ),
                    Transform::from_xyz(wx, 6.0, 0.2),
                    layer.clone(),
                ));
            }
        });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_railway_sky_and_celestials(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    state: Res<RailwayAmbientState>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    sky_q: Query<&MeshMaterial2d<DiurnalSkyMaterial>, With<RailwaySkyBackdrop>>,
    mut sun_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<RailwaySunDisc>,
            Without<RailwaySunCorona>,
            Without<RailwayMoonCrescent>,
        ),
    >,
    mut corona_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<RailwaySunCorona>,
            Without<RailwaySunDisc>,
            Without<RailwayMoonCrescent>,
        ),
    >,
    mut moon_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<RailwayMoonCrescent>,
            Without<RailwaySunDisc>,
            Without<RailwaySunCorona>,
        ),
    >,
) {
    if active_scene.current.as_str() != RAILWAY_SCENE_ID {
        return;
    }

    let d = &clock.diurnal;
    let elapsed = time.elapsed_secs();

    if let Ok(mat_h) = sky_q.single()
        && let Some(mut mat) = sky_mats.get_mut(&mat_h.0)
    {
        mat.data = RAILWAY_SKY_PALETTE.evaluate_uniform(
            d,
            elapsed,
            state.celebration_aura,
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
            mat.color = Color::srgba(1.0, 0.95, 0.72, sun_vis);
        }
    }
    if let Ok((mut tr, mat_h)) = corona_q.single_mut() {
        tr.translation.x = sun_pos.x;
        tr.translation.y = sun_pos.y;
        tr.rotation = Quat::from_rotation_z(elapsed * 0.22);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(
                1.0,
                0.88,
                0.40,
                sun_vis * (0.38 + 0.28 * state.celebration_aura),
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
            mat.color = Color::srgba(0.96, 0.98, 0.90, moon_vis);
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_railway_train_and_lights(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    loop_state: Res<GameLoopState>,
    time: Res<Time>,
    mut state: ResMut<RailwayAmbientState>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    mut train_q: Query<&mut Transform, With<SteamTrainRoot>>,
    hill_q: Query<(&RailwayValleyHill, &MeshMaterial2d<ColorMaterial>)>,
    stone_q: Query<
        &MeshMaterial2d<ColorMaterial>,
        (With<ViaductStone>, Without<RailwayValleyHill>),
    >,
    beam_q: Query<
        &MeshMaterial2d<ColorMaterial>,
        (
            With<TrainHeadlampBeam>,
            Without<RailwayValleyHill>,
            Without<ViaductStone>,
        ),
    >,
    lamp_q: Query<
        (&ViaductLampGlow, &MeshMaterial2d<ColorMaterial>),
        (
            Without<RailwayValleyHill>,
            Without<ViaductStone>,
            Without<TrainHeadlampBeam>,
        ),
    >,
    win_q: Query<
        (&VillageWindowGlow, &MeshMaterial2d<ColorMaterial>),
        (
            Without<RailwayValleyHill>,
            Without<ViaductStone>,
            Without<TrainHeadlampBeam>,
            Without<ViaductLampGlow>,
        ),
    >,
    sem_q: Query<
        (&SemaphoreLamp, &MeshMaterial2d<ColorMaterial>),
        (
            Without<RailwayValleyHill>,
            Without<ViaductStone>,
            Without<TrainHeadlampBeam>,
            Without<ViaductLampGlow>,
            Without<VillageWindowGlow>,
        ),
    >,
) {
    if active_scene.current.as_str() != RAILWAY_SCENE_ID {
        return;
    }

    let dt = time.delta_secs();
    let elapsed = time.elapsed_secs();
    let w = clock.diurnal.weights;
    let night_factor = (1.0 - clock.diurnal.daylight_factor).clamp(0.0, 1.0);

    // Locomotive speeds up joyfully on victory and slows down gently on mistake.
    let target_speed = match loop_state.phase {
        GameLoopPhase::Celebrating => 1.75,
        GameLoopPhase::ShowingCorrection => 0.28,
        _ => 1.0,
    };
    state.train_speed_mult += (target_speed - state.train_speed_mult) * (dt * 3.5).min(1.0);
    state.train_x += 78.0 * state.train_speed_mult * dt;
    if state.train_x > 760.0 {
        state.train_x = -760.0;
    }
    if let Ok(mut tr) = train_q.single_mut() {
        tr.translation.x = state.train_x;
        tr.translation.y = -206.0 + (elapsed * 14.0 * state.train_speed_mult).sin().abs() * 1.4;
    }

    for (hill, mat_h) in &hill_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = if hill.0 == 0 {
                blend_phase_color(
                    w,
                    [0.30, 0.48, 0.36],
                    [0.24, 0.52, 0.34],
                    [0.28, 0.28, 0.34],
                    [0.06, 0.14, 0.16],
                )
            } else {
                blend_phase_color(
                    w,
                    [0.22, 0.40, 0.28],
                    [0.18, 0.44, 0.26],
                    [0.20, 0.22, 0.24],
                    [0.04, 0.10, 0.12],
                )
            };
        }
    }

    for mat_h in &stone_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = blend_phase_color(
                w,
                [0.64, 0.56, 0.50],
                [0.56, 0.52, 0.48],
                [0.54, 0.38, 0.38],
                [0.20, 0.22, 0.28],
            );
        }
    }

    let night_lights = ((night_factor - 0.18) / 0.48).clamp(0.0, 1.0);
    if let Ok(mat_h) = beam_q.single()
        && let Some(mut mat) = color_mats.get_mut(&mat_h.0)
    {
        mat.color = Color::srgba(1.0, 0.94, 0.56, night_lights * 0.36);
    }
    for (lamp, mat_h) in &lamp_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let flick = 0.90 + 0.10 * (elapsed * 6.0 + lamp.phase).sin();
            mat.color = Color::srgba(1.0, 0.86, 0.38, night_lights * 0.45 * flick);
        }
    }
    for (win, mat_h) in &win_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let twinkle = 0.85 + 0.15 * (elapsed * 2.5 + win.phase).sin();
            mat.color = Color::srgba(1.0, 0.84, 0.34, night_lights * twinkle);
        }
    }
    for (sem, mat_h) in &sem_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = if loop_state.phase == GameLoopPhase::ShowingCorrection {
                Color::srgb(1.0, 0.62, 0.14)
            } else if sem.is_green {
                Color::srgb(0.22, 0.96, 0.46)
            } else {
                Color::srgb(0.96, 0.26, 0.22)
            };
        }
    }
}

fn emit_railway_particles_and_feedback(
    active_scene: Res<ActiveScene>,
    loop_state: Res<GameLoopState>,
    time: Res<Time>,
    mut state: ResMut<RailwayAmbientState>,
    mut answers: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    if active_scene.current.as_str() != RAILWAY_SCENE_ID {
        return;
    }

    let dt = time.delta_secs();
    let target_aura = if loop_state.phase == GameLoopPhase::Celebrating {
        1.0
    } else {
        0.0
    };
    state.celebration_aura += (target_aura - state.celebration_aura) * (dt * 4.0).min(1.0);

    // Continuous locomotive steam puffs rising from the chimney funnel!
    state.steam_timer += dt;
    let puff_interval = if loop_state.phase == GameLoopPhase::ShowingCorrection {
        0.38
    } else {
        0.16
    };
    if state.steam_timer >= puff_interval && state.train_x.abs() < 640.0 {
        state.steam_timer = 0.0;
        let funnel_pos = Vec2::new(state.train_x + 52.0, -142.0);
        let steam_colors = if loop_state.phase == GameLoopPhase::Celebrating {
            vec![
                Color::srgba(1.0, 0.56, 0.72, 0.82),
                Color::srgba(0.46, 0.90, 1.0, 0.82),
                Color::srgba(1.0, 0.88, 0.36, 0.82),
            ]
        } else {
            vec![Color::srgba(0.96, 0.97, 0.99, 0.62)]
        };
        bursts.write(ParticleBurstMessage {
            origin: funnel_pos,
            spread: Vec2::new(6.0, 4.0),
            count: 2,
            shape: ParticleShape::Circle,
            colors: steam_colors,
            speed_min: 28.0,
            speed_max: 58.0,
            angle_min_rad: PI * 0.46,
            angle_max_rad: PI * 0.72,
            gravity: Vec2::new(-24.0, 16.0),
            lifetime_min: 1.2,
            lifetime_max: 2.1,
            start_scale: 0.72,
            end_scale: 2.1,
            z_depth: 1.8,
        });
    }

    for ev in answers.read() {
        if ev.evaluation.is_correct {
            // Festive volley of rainbow steam & serpentine stars from train + clock!
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(0.0, 0.0),
                spread: Vec2::new(45.0, 45.0),
                count: 42,
                shape: ParticleShape::Star,
                colors: vec![
                    Color::srgb(1.0, 0.84, 0.24),
                    Color::srgb(0.98, 0.36, 0.34),
                    Color::srgb(0.26, 0.84, 0.96),
                    Color::srgb(0.32, 0.90, 0.52),
                ],
                speed_min: 120.0,
                speed_max: 330.0,
                angle_min_rad: 0.0,
                angle_max_rad: TAU,
                gravity: Vec2::new(0.0, -170.0),
                lifetime_min: 1.1,
                lifetime_max: 2.1,
                start_scale: 1.25,
                end_scale: 0.2,
                z_depth: 2.5,
            });
        } else {
            // Soft fading steam drift on miss.
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(state.train_x.clamp(-360.0, 360.0) + 52.0, -138.0),
                spread: Vec2::new(24.0, 12.0),
                count: 10,
                shape: ParticleShape::Circle,
                colors: vec![Color::srgba(0.76, 0.80, 0.86, 0.65)],
                speed_min: 18.0,
                speed_max: 42.0,
                angle_min_rad: PI * 0.35,
                angle_max_rad: PI * 0.65,
                gravity: Vec2::new(0.0, 8.0),
                lifetime_min: 1.2,
                lifetime_max: 1.9,
                start_scale: 0.9,
                end_scale: 1.8,
                z_depth: 2.0,
            });
        }
    }
}
