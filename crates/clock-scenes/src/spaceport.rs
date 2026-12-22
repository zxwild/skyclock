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
use crate::svg_geometry::{build_star_mesh, build_svg_polygon_mesh};

pub const SPACEPORT_SCENE_ID: &str = "spaceport";

const SKY_W: f32 = 2400.0;
const SKY_H: f32 = 1080.0;
const ARC_RX: f32 = 345.0;
const ARC_RY: f32 = 286.0;
const HORIZON_Y: f32 = 28.0;

pub const SPACEPORT_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.22, 0.44, 0.78],
    zenith_day: [0.08, 0.44, 0.88],
    zenith_evening: [0.24, 0.12, 0.48],
    zenith_night: [0.02, 0.04, 0.14],
    horizon_morning: [0.96, 0.68, 0.56],
    horizon_day: [0.68, 0.88, 1.00],
    horizon_evening: [0.94, 0.36, 0.54],
    horizon_night: [0.06, 0.14, 0.30],
    sun_glow_morning: [1.0, 0.82, 0.56],
    sun_glow_day: [1.0, 0.96, 0.80],
    sun_glow_evening: [1.0, 0.44, 0.58],
    star_intensity: 1.0,
    heat_shimmer: 0.08,
    cloud_density: 0.24,
};

/// Tech-metallic clock ring with neon accent rim and rocket/satellite hands!
pub fn spaceport_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.24, 0.30, 0.40),
        bezel_metallic: 0.86,
        face_color: Color::srgb(0.10, 0.13, 0.20),
        inner_ring_color: Color::srgb(0.18, 0.86, 0.96),
        major_tick_color: Color::srgb(0.84, 0.96, 1.0),
        minor_tick_color: Color::srgb(0.44, 0.64, 0.80),
        hour_numeral_color: Color::srgb(0.88, 0.98, 1.0),
        minute_numeral_color: Color::srgb(0.60, 0.94, 1.0),
        hour_hand_color: Color::srgb(0.98, 0.44, 0.24),
        minute_hand_color: Color::srgb(0.30, 0.90, 1.0),
        second_hand_color: Color::srgb(0.96, 0.86, 0.28),
        hour_hand_hint_color: Color::srgb(1.0, 0.46, 0.26),
        minute_hand_hint_color: Color::srgb(0.26, 0.90, 1.0),
        second_hand_hint_color: Color::srgb(0.36, 0.96, 0.62),
        center_cap_color: Color::srgb(0.26, 0.88, 0.98),
        hour_sector_color: Color::srgba(1.0, 0.48, 0.24, 0.28),
        minute_arc_color: Color::srgba(0.24, 0.88, 1.0, 0.34),
        spin_glint_color: Color::srgba(0.42, 0.96, 1.0, 0.86),
    }
}

/// World 10: Futuristic Spaceport with rocket launch celebration, neon diurnal bezel,
/// cooling vapor, delivery drones, floodlights, runway chase lights, and satellites!
pub struct SpaceportScenePlugin;

impl ClockScenePlugin for SpaceportScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(SPACEPORT_SCENE_ID),
            title_i18n_key: "scene-spaceport-title".to_string(),
            description_i18n_key: "scene-spaceport-desc".to_string(),
            music_profile_id: "spaceport".to_string(),
            accent_rgb: [0.22, 0.84, 0.96],
        }
    }

    fn build_scene(&self, app: &mut App) {
        app.init_resource::<SpaceportState>()
            .add_systems(
                Update,
                (
                    spawn_spaceport_scene,
                    animate_spaceport_sky_and_neon,
                    animate_spaceport_rocket_drones_and_lights,
                ),
            )
            .add_systems(
                PostUpdate,
                emit_spaceport_particles_and_feedback.before(crate::particles::ParticleSpawnSet),
            );
    }
}

#[derive(Resource, Default)]
struct SpaceportState {
    vapor_timer: f32,
    exhaust_timer: f32,
    celebration_aura: f32,
    rocket_y: f32,
    rocket_vel: f32,
    launching: bool,
}

#[derive(Component)]
struct SpaceSkyBackdrop;

#[derive(Component)]
struct SpaceSunDisc;

#[derive(Component)]
struct SpaceSunCorona;

#[derive(Component)]
struct SpaceMoonCrescent;

#[derive(Component)]
struct LaunchpadGround;

#[derive(Component)]
struct RocketVehicleRoot;

#[derive(Component)]
struct RocketEngineFlame;

#[derive(Component)]
struct TowerFloodlightBeam;

#[derive(Component)]
struct RunwayChaseLight {
    index: usize,
}

#[derive(Component)]
struct CautionBeaconLight;

#[derive(Component)]
struct DeliveryDrone {
    base_y: f32,
    speed: f32,
    phase: f32,
}

#[derive(Component)]
struct OrbitSatellite {
    base_y: f32,
    speed: f32,
}

#[allow(clippy::too_many_arguments)]
fn spawn_spaceport_scene(
    mut commands: Commands,
    mut spawn_events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
    mut state: ResMut<SpaceportState>,
) {
    let should_spawn = spawn_events
        .read()
        .any(|ev| ev.0.as_str() == SPACEPORT_SCENE_ID);
    if !should_spawn {
        return;
    }

    *theme = spaceport_clock_theme();
    *extras = ClockVisualExtras {
        hand_style: ClockHandStyle::Spaceport,
        bezel_emissive: LinearRgba::rgb(0.08, 0.42, 0.56),
        luminous_dial: LinearRgba::rgb(0.18, 0.50, 0.64),
        inner_ring_emissive: LinearRgba::rgb(0.14, 0.72, 0.88),
        ..default()
    };
    *state = SpaceportState {
        vapor_timer: 0.0,
        exhaust_timer: 0.0,
        celebration_aura: 0.0,
        rocket_y: -252.0,
        rocket_vel: 0.0,
        launching: false,
    };
    let layer = RenderLayers::layer(SCENE_2D_LAYER);

    // 1. WGSL diurnal sky with crisp horizon & starfield.
    let sky_mat = sky_mats.add(DiurnalSkyMaterial::default());
    commands.spawn((
        SceneRoot,
        SpaceSkyBackdrop,
        Mesh2d(meshes.add(Rectangle::new(SKY_W, SKY_H))),
        MeshMaterial2d(sky_mat),
        Transform::from_xyz(0.0, 0.0, -10.0),
        layer.clone(),
    ));

    // 2. Sun, corona, and crescent Moon.
    commands.spawn((
        SceneRoot,
        SpaceSunCorona,
        Mesh2d(meshes.add(build_star_mesh(12, 66.0, 44.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
            1.0, 0.90, 0.54, 0.42,
        )))),
        Transform::from_xyz(0.0, 240.0, -8.5),
        layer.clone(),
    ));
    commands.spawn((
        SceneRoot,
        SpaceSunDisc,
        Mesh2d(meshes.add(Circle::new(40.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.97, 0.80)))),
        Transform::from_xyz(0.0, 240.0, -8.0),
        layer.clone(),
    ));
    let moon_svg = "M 10 -34 C -16 -34 -32 -16 -32 0 C -32 16 -16 34 10 34 \
                    C -6 26 -14 14 -14 0 C -14 -14 -6 -26 10 -34 Z";
    commands.spawn((
        SceneRoot,
        SpaceMoonCrescent,
        Mesh2d(meshes.add(build_svg_polygon_mesh(moon_svg, 12))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.94, 0.98, 1.0)))),
        Transform::from_xyz(0.0, -240.0, -8.0),
        layer.clone(),
    ));

    // 3. Open concrete launchpad horizon & runway strip with running approach lights!
    commands.spawn((
        SceneRoot,
        LaunchpadGround,
        Mesh2d(meshes.add(Rectangle::new(SKY_W, 220.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.26, 0.30, 0.38)))),
        Transform::from_xyz(0.0, -350.0, -5.2),
        layer.clone(),
    ));
    // Runway centerline & running chase lights across the lower apron.
    for i in 0..12 {
        let lx = -520.0 + i as f32 * 96.0;
        commands.spawn((
            SceneRoot,
            RunwayChaseLight { index: i },
            Mesh2d(meshes.add(Circle::new(5.5))),
            MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                0.24, 0.92, 1.0, 0.8,
            )))),
            Transform::from_xyz(lx, -278.0, -4.4),
            layer.clone(),
        ));
    }

    // 4. Launch gantry tower + orbital rocket on the left pad (x = -405)!
    let pad_x = -405.0;
    let pad_y = -252.0;
    // Steel launch tower gantry
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(Rectangle::new(22.0, 235.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.44, 0.48, 0.56)))),
        Transform::from_xyz(pad_x - 46.0, pad_y + 118.0, -4.5),
        layer.clone(),
    ));
    // Umbilical swing arms
    for dy in [80.0_f32, 155.0] {
        commands.spawn((
            SceneRoot,
            Mesh2d(meshes.add(Rectangle::new(42.0, 7.0))),
            MeshMaterial2d(
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.56, 0.60, 0.68))),
            ),
            Transform::from_xyz(pad_x - 22.0, pad_y + dy, -4.4),
            layer.clone(),
        ));
    }
    // Night floodlight beams shining from the launch tower onto the rocket!
    commands.spawn((
        SceneRoot,
        TowerFloodlightBeam,
        Mesh2d(meshes.add(build_svg_polygon_mesh("M 0 0 L 140 -140 L 75 -170 Z", 2))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
            0.78, 0.94, 1.0, 0.0,
        )))),
        Transform::from_xyz(pad_x - 36.0, pad_y + 225.0, -4.2),
        layer.clone(),
    ));
    // Yellow caution beacons on left & right pads (flash brightly on mistake!)
    for bx in [pad_x - 62.0, pad_x + 56.0, 415.0] {
        commands.spawn((
            SceneRoot,
            CautionBeaconLight,
            Mesh2d(meshes.add(Circle::new(9.0))),
            MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                1.0, 0.80, 0.14, 0.25,
            )))),
            Transform::from_xyz(bx, pad_y + 10.0, -3.4),
            layer.clone(),
        ));
    }

    // Gleaming orbital rocket standing on the pad — blasts off into orbit on victory!
    commands
        .spawn((
            SceneRoot,
            RocketVehicleRoot,
            Transform::from_xyz(pad_x, pad_y, -3.8),
            Visibility::Visible,
            layer.clone(),
        ))
        .with_children(|r| {
            // Engine thruster flame (visible during launch!)
            r.spawn((
                RocketEngineFlame,
                Mesh2d(meshes.add(build_svg_polygon_mesh("M -14 0 L 0 -64 L 14 0 Z", 2))),
                MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                    1.0, 0.64, 0.16, 0.0,
                )))),
                Transform::from_xyz(0.0, 2.0, -0.1),
                layer.clone(),
            ));
            // Crimson aerodynamic tail fins
            r.spawn((
                Mesh2d(meshes.add(build_svg_polygon_mesh(
                    "M -30 0 L -14 52 L 14 52 L 30 0 L 16 10 L -16 10 Z",
                    2,
                ))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.92, 0.28, 0.22))),
                ),
                Transform::from_xyz(0.0, 4.0, 0.0),
                layer.clone(),
            ));
            // White aerospace fuselage
            r.spawn((
                Mesh2d(meshes.add(Rectangle::new(32.0, 140.0))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.94, 0.96, 0.99))),
                ),
                Transform::from_xyz(0.0, 82.0, 0.05),
                layer.clone(),
            ));
            // Pointed nosecone fairing
            r.spawn((
                Mesh2d(meshes.add(build_svg_polygon_mesh(
                    "M -16 0 Q -12 34 0 54 Q 12 34 16 0 Z",
                    6,
                ))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.92, 0.28, 0.22))),
                ),
                Transform::from_xyz(0.0, 152.0, 0.06),
                layer.clone(),
            ));
            // Glowing cockpit porthole
            r.spawn((
                Mesh2d(meshes.add(Circle::new(8.0))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.26, 0.88, 1.0))),
                ),
                Transform::from_xyz(0.0, 118.0, 0.12),
                layer.clone(),
            ));
        });

    // 5. Futuristic dome control center on the right margin (x = 435).
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(build_svg_polygon_mesh(
            "M -74 0 Q -68 68 0 72 Q 68 68 74 0 Z",
            10,
        ))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.34, 0.42, 0.56)))),
        Transform::from_xyz(435.0, pad_y, -4.2),
        layer.clone(),
    ));
    // Glowing cyan observation strip on dome
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(Rectangle::new(96.0, 10.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.28, 0.92, 1.0)))),
        Transform::from_xyz(435.0, pad_y + 26.0, -4.0),
        layer.clone(),
    ));

    // 6. Hovering delivery drones zipping across the spaceport + high-orbit night satellite!
    for &(dx, dy, spd, ph) in &[
        (-220.0_f32, 170.0_f32, 72.0_f32, 0.0_f32),
        (240.0, -150.0, -58.0, 2.3),
    ] {
        commands
            .spawn((
                SceneRoot,
                DeliveryDrone {
                    base_y: dy,
                    speed: spd,
                    phase: ph,
                },
                Transform::from_xyz(dx, dy, -3.2),
                Visibility::Visible,
                layer.clone(),
            ))
            .with_children(|d| {
                d.spawn((
                    Mesh2d(meshes.add(Rectangle::new(28.0, 10.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.84, 0.90, 0.96))),
                    ),
                    Transform::from_xyz(0.0, 0.0, 0.0),
                    layer.clone(),
                ));
                d.spawn((
                    Mesh2d(meshes.add(Circle::new(4.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.26, 0.96, 1.0))),
                    ),
                    Transform::from_xyz(0.0, -6.0, 0.05),
                    layer.clone(),
                ));
            });
    }

    commands.spawn((
        SceneRoot,
        OrbitSatellite {
            base_y: 285.0,
            speed: 36.0,
        },
        Mesh2d(meshes.add(build_svg_polygon_mesh(
            "M -22 -4 L -6 -4 L -6 -8 L 6 -8 L 6 -4 L 22 -4 L 22 4 L 6 4 L 6 8 L -6 8 L -6 4 L -22 4 Z",
            2,
        ))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
            0.86, 0.96, 1.0, 0.0,
        )))),
        Transform::from_xyz(-420.0, 285.0, -6.4),
        layer.clone(),
    ));
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_spaceport_sky_and_neon(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    state: Res<SpaceportState>,
    mut extras: ResMut<ClockVisualExtras>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    sky_q: Query<&MeshMaterial2d<DiurnalSkyMaterial>, With<SpaceSkyBackdrop>>,
    mut sun_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<SpaceSunDisc>,
            Without<SpaceSunCorona>,
            Without<SpaceMoonCrescent>,
        ),
    >,
    mut corona_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<SpaceSunCorona>,
            Without<SpaceSunDisc>,
            Without<SpaceMoonCrescent>,
        ),
    >,
    mut moon_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<SpaceMoonCrescent>,
            Without<SpaceSunDisc>,
            Without<SpaceSunCorona>,
        ),
    >,
) {
    if active_scene.current.as_str() != SPACEPORT_SCENE_ID {
        return;
    }

    let d = &clock.diurnal;
    let w = d.weights;
    let elapsed = time.elapsed_secs();

    // Neon rim color shifts dynamically with time of day (gold sunrise -> crisp cyan day -> magenta dusk -> electric neon teal night)!
    let neon = blend_phase_color(
        w,
        [1.0, 0.66, 0.24],
        [0.16, 0.84, 1.0],
        [0.98, 0.30, 0.72],
        [0.18, 1.0, 0.78],
    )
    .to_linear();
    extras.bezel_emissive = neon * 0.48;
    extras.inner_ring_emissive = neon * 1.15;

    if let Ok(mat_h) = sky_q.single()
        && let Some(mut mat) = sky_mats.get_mut(&mat_h.0)
    {
        mat.data = SPACEPORT_SKY_PALETTE.evaluate_uniform(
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
            mat.color = Color::srgba(1.0, 0.97, 0.82, sun_vis);
        }
    }
    if let Ok((mut tr, mat_h)) = corona_q.single_mut() {
        tr.translation.x = sun_pos.x;
        tr.translation.y = sun_pos.y;
        tr.rotation = Quat::from_rotation_z(elapsed * 0.24);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(
                1.0,
                0.90,
                0.54,
                sun_vis * (0.40 + 0.28 * state.celebration_aura),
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
            mat.color = Color::srgba(0.94, 0.98, 1.0, moon_vis);
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_spaceport_rocket_drones_and_lights(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    loop_state: Res<GameLoopState>,
    time: Res<Time>,
    mut state: ResMut<SpaceportState>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    ground_q: Query<&MeshMaterial2d<ColorMaterial>, With<LaunchpadGround>>,
    mut rocket_q: Query<
        &mut Transform,
        (
            With<RocketVehicleRoot>,
            Without<DeliveryDrone>,
            Without<OrbitSatellite>,
        ),
    >,
    flame_q: Query<
        &MeshMaterial2d<ColorMaterial>,
        (With<RocketEngineFlame>, Without<LaunchpadGround>),
    >,
    flood_q: Query<
        &MeshMaterial2d<ColorMaterial>,
        (
            With<TowerFloodlightBeam>,
            Without<LaunchpadGround>,
            Without<RocketEngineFlame>,
        ),
    >,
    runway_q: Query<
        (&RunwayChaseLight, &MeshMaterial2d<ColorMaterial>),
        (
            Without<LaunchpadGround>,
            Without<RocketEngineFlame>,
            Without<TowerFloodlightBeam>,
        ),
    >,
    beacon_q: Query<
        &MeshMaterial2d<ColorMaterial>,
        (
            With<CautionBeaconLight>,
            Without<LaunchpadGround>,
            Without<RocketEngineFlame>,
            Without<TowerFloodlightBeam>,
            Without<RunwayChaseLight>,
        ),
    >,
    mut drone_q: Query<
        (&DeliveryDrone, &mut Transform),
        (Without<RocketVehicleRoot>, Without<OrbitSatellite>),
    >,
    mut sat_q: Query<
        (
            &OrbitSatellite,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<RocketVehicleRoot>,
            Without<DeliveryDrone>,
            Without<LaunchpadGround>,
            Without<RocketEngineFlame>,
            Without<TowerFloodlightBeam>,
            Without<RunwayChaseLight>,
            Without<CautionBeaconLight>,
        ),
    >,
) {
    if active_scene.current.as_str() != SPACEPORT_SCENE_ID {
        return;
    }

    let dt = time.delta_secs();
    let elapsed = time.elapsed_secs();
    let w = clock.diurnal.weights;
    let night_factor = (1.0 - clock.diurnal.daylight_factor).clamp(0.0, 1.0);

    // Rocket launch physics on celebration!
    if loop_state.phase == GameLoopPhase::Celebrating {
        state.launching = true;
    } else if loop_state.phase == GameLoopPhase::Spinning {
        state.launching = false;
        state.rocket_y = -252.0;
        state.rocket_vel = 0.0;
    }
    if state.launching {
        state.rocket_vel += 340.0 * dt;
        state.rocket_y += state.rocket_vel * dt;
    }
    if let Ok(mut tr) = rocket_q.single_mut() {
        let shake = if state.launching {
            (elapsed * 45.0).sin() * 2.2
        } else {
            0.0
        };
        tr.translation.x = -405.0 + shake;
        tr.translation.y = state.rocket_y;
    }
    if let Ok(mat_h) = flame_q.single()
        && let Some(mut mat) = color_mats.get_mut(&mat_h.0)
    {
        let alpha = if state.launching { 0.95 } else { 0.0 };
        mat.color = Color::srgba(1.0, 0.62 + 0.25 * (elapsed * 30.0).sin().abs(), 0.16, alpha);
    }

    if let Ok(mat_h) = ground_q.single()
        && let Some(mut mat) = color_mats.get_mut(&mat_h.0)
    {
        mat.color = blend_phase_color(
            w,
            [0.34, 0.34, 0.44],
            [0.28, 0.34, 0.44],
            [0.26, 0.20, 0.34],
            [0.10, 0.13, 0.20],
        );
    }

    let night_lights = ((night_factor - 0.14) / 0.44).clamp(0.0, 1.0);
    if let Ok(mat_h) = flood_q.single()
        && let Some(mut mat) = color_mats.get_mut(&mat_h.0)
    {
        mat.color = Color::srgba(0.76, 0.94, 1.0, night_lights * 0.28);
    }

    // Running chase lights along the launchpad runway!
    let chase_pos = (elapsed * 7.5) % 12.0;
    for (rl, mat_h) in &runway_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let d_idx = ((rl.index as f32 - chase_pos).rem_euclid(12.0))
                .min(12.0 - (rl.index as f32 - chase_pos).rem_euclid(12.0));
            let pulse = (1.0 - d_idx / 2.2).clamp(0.18, 1.0);
            let vis = 0.25 + 0.75 * night_lights;
            mat.color = Color::srgba(0.24, 0.92, 1.0, pulse * vis);
        }
    }

    // Yellow caution beacons blink intensely on mistake!
    let warn_flash = if loop_state.phase == GameLoopPhase::ShowingCorrection {
        0.35 + 0.65 * (elapsed * 9.0).sin().abs()
    } else {
        0.20 * night_lights
    };
    for mat_h in &beacon_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(1.0, 0.82, 0.14, warn_flash);
        }
    }

    for (drone, mut tr) in &mut drone_q {
        tr.translation.x += drone.speed * dt;
        if tr.translation.x > 640.0 {
            tr.translation.x = -640.0;
        } else if tr.translation.x < -640.0 {
            tr.translation.x = 640.0;
        }
        tr.translation.y = drone.base_y + (elapsed * 2.8 + drone.phase).sin() * 10.0;
    }

    for (sat, mut tr, mat_h) in &mut sat_q {
        tr.translation.x += sat.speed * dt;
        if tr.translation.x > 660.0 {
            tr.translation.x = -660.0;
        }
        tr.translation.y = sat.base_y + (elapsed * 0.6).sin() * 6.0;
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let glint = 0.65 + 0.35 * (elapsed * 5.0).sin();
            mat.color = Color::srgba(0.86, 0.96, 1.0, night_lights * glint);
        }
    }
}

fn emit_spaceport_particles_and_feedback(
    active_scene: Res<ActiveScene>,
    loop_state: Res<GameLoopState>,
    time: Res<Time>,
    mut state: ResMut<SpaceportState>,
    mut answers: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    if active_scene.current.as_str() != SPACEPORT_SCENE_ID {
        return;
    }

    let dt = time.delta_secs();
    let target_aura = if loop_state.phase == GameLoopPhase::Celebrating {
        1.0
    } else {
        0.0
    };
    state.celebration_aura += (target_aura - state.celebration_aura) * (dt * 4.0).min(1.0);

    // Cryogenic cooling vapor drifting from rocket base while standing on the pad.
    if !state.launching {
        state.vapor_timer += dt;
        if state.vapor_timer >= 0.24 {
            state.vapor_timer = 0.0;
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(-405.0, -242.0),
                spread: Vec2::new(22.0, 6.0),
                count: 2,
                shape: ParticleShape::Circle,
                colors: vec![Color::srgba(0.84, 0.94, 1.0, 0.45)],
                speed_min: 18.0,
                speed_max: 42.0,
                angle_min_rad: -0.25,
                angle_max_rad: 0.35,
                gravity: Vec2::new(14.0, 6.0),
                lifetime_min: 1.1,
                lifetime_max: 1.9,
                start_scale: 0.65,
                end_scale: 1.8,
                z_depth: 1.6,
            });
        }
    } else if state.rocket_y < 420.0 {
        // Fiery rocket exhaust & billowing smoke trail during launch!
        state.exhaust_timer += dt;
        if state.exhaust_timer >= 0.05 {
            state.exhaust_timer = 0.0;
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(-405.0, state.rocket_y - 4.0),
                spread: Vec2::new(14.0, 6.0),
                count: 4,
                shape: ParticleShape::Circle,
                colors: vec![
                    Color::srgba(1.0, 0.62, 0.16, 0.92),
                    Color::srgba(1.0, 0.88, 0.34, 0.88),
                    Color::srgba(0.92, 0.94, 0.98, 0.74),
                ],
                speed_min: 90.0,
                speed_max: 210.0,
                angle_min_rad: -PI * 0.68,
                angle_max_rad: -PI * 0.32,
                gravity: Vec2::new(0.0, -40.0),
                lifetime_min: 0.6,
                lifetime_max: 1.3,
                start_scale: 1.0,
                end_scale: 2.4,
                z_depth: 2.2,
            });
        }
    }

    for ev in answers.read() {
        if ev.evaluation.is_correct {
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(0.0, 0.0),
                spread: Vec2::new(45.0, 45.0),
                count: 42,
                shape: ParticleShape::Star,
                colors: vec![
                    Color::srgb(0.24, 0.94, 1.0),
                    Color::srgb(1.0, 0.82, 0.24),
                    Color::srgb(1.0, 0.40, 0.72),
                    Color::srgb(0.94, 0.98, 1.0),
                ],
                speed_min: 120.0,
                speed_max: 330.0,
                angle_min_rad: 0.0,
                angle_max_rad: TAU,
                gravity: Vec2::new(0.0, -140.0),
                lifetime_min: 1.1,
                lifetime_max: 2.1,
                start_scale: 1.25,
                end_scale: 0.2,
                z_depth: 2.5,
            });
        } else {
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(-405.0, -240.0),
                spread: Vec2::new(45.0, 12.0),
                count: 10,
                shape: ParticleShape::Diamond,
                colors: vec![Color::srgba(1.0, 0.82, 0.22, 0.76)],
                speed_min: 30.0,
                speed_max: 70.0,
                angle_min_rad: PI * 0.25,
                angle_max_rad: PI * 0.75,
                gravity: Vec2::new(0.0, -60.0),
                lifetime_min: 0.8,
                lifetime_max: 1.3,
                start_scale: 0.65,
                end_scale: 0.2,
                z_depth: 2.1,
            });
        }
    }
}
