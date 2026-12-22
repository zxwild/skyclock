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

pub const COZY_FARM_SCENE_ID: &str = "cozy_farm";

const SKY_W: f32 = 2400.0;
const SKY_H: f32 = 1080.0;
const ARC_RX: f32 = 345.0;
const ARC_RY: f32 = 286.0;
const HORIZON_Y: f32 = 28.0;

pub const COZY_FARM_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.36, 0.56, 0.84],
    zenith_day: [0.16, 0.56, 0.92],
    zenith_evening: [0.32, 0.18, 0.46],
    zenith_night: [0.03, 0.06, 0.18],
    horizon_morning: [1.00, 0.78, 0.48],
    horizon_day: [0.84, 0.94, 0.86],
    horizon_evening: [0.98, 0.50, 0.28],
    horizon_night: [0.09, 0.14, 0.30],
    sun_glow_morning: [1.0, 0.86, 0.46],
    sun_glow_day: [1.0, 0.96, 0.68],
    sun_glow_evening: [1.0, 0.52, 0.24],
    star_intensity: 1.0,
    heat_shimmer: 0.16,
    cloud_density: 0.46,
};

/// Warm sunflower-gold & rustic wooden clock theme with chunky carved wooden hands!
pub fn cozy_farm_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.92, 0.68, 0.16),
        bezel_metallic: 0.18,
        face_color: Color::srgb(0.99, 0.96, 0.86),
        inner_ring_color: Color::srgb(0.86, 0.72, 0.42),
        major_tick_color: Color::srgb(0.32, 0.20, 0.10),
        minor_tick_color: Color::srgb(0.60, 0.46, 0.28),
        hour_numeral_color: Color::srgb(0.30, 0.18, 0.10),
        minute_numeral_color: Color::srgb(0.24, 0.14, 0.08),
        hour_hand_color: Color::srgb(0.44, 0.24, 0.12),
        minute_hand_color: Color::srgb(0.58, 0.34, 0.16),
        second_hand_color: Color::srgb(0.84, 0.22, 0.16),
        hour_hand_hint_color: Color::srgb(0.84, 0.26, 0.16),
        minute_hand_hint_color: Color::srgb(0.18, 0.54, 0.32),
        second_hand_hint_color: Color::srgb(0.86, 0.56, 0.12),
        center_cap_color: Color::srgb(0.42, 0.24, 0.12),
        hour_sector_color: Color::srgba(0.98, 0.78, 0.20, 0.34),
        minute_arc_color: Color::srgba(0.24, 0.64, 0.36, 0.36),
        spin_glint_color: Color::srgba(1.0, 0.92, 0.48, 0.82),
    }
}

/// World 9: Cozy Farm & Windmill.
pub struct CozyFarmScenePlugin;

impl ClockScenePlugin for CozyFarmScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(COZY_FARM_SCENE_ID),
            title_i18n_key: "scene-cozy_farm-title".to_string(),
            description_i18n_key: "scene-cozy_farm-desc".to_string(),
            music_profile_id: "cozy_farm".to_string(),
            accent_rgb: [0.94, 0.70, 0.20],
        }
    }

    fn build_scene(&self, app: &mut App) {
        app.init_resource::<CozyFarmState>()
            .add_systems(
                Update,
                (
                    spawn_cozy_farm_scene,
                    animate_farm_sky_and_celestials,
                    animate_farm_mill_wheat_and_critters,
                ),
            )
            .add_systems(
                PostUpdate,
                emit_farm_particles_and_feedback.before(crate::particles::ParticleSpawnSet),
            );
    }
}

#[derive(Resource, Default)]
struct CozyFarmState {
    celebration_aura: f32,
    mill_speed: f32,
    mill_angle: f32,
}

#[derive(Component)]
struct FarmSkyBackdrop;

#[derive(Component)]
struct FarmSunDisc;

#[derive(Component)]
struct FarmSunCorona;

#[derive(Component)]
struct FarmMoonCrescent;

#[derive(Component)]
struct WheatFieldLayer(u8);

#[derive(Component)]
struct WindmillBladesRoot;

#[derive(Component)]
struct BarnLanternGlow;

#[derive(Component)]
struct WheatStalk {
    base_angle: f32,
    phase: f32,
}

#[derive(Component)]
struct FarmCritter {
    base_x: f32,
    base_y: f32,
    phase: f32,
    is_nocturnal_moth: bool,
}

#[allow(clippy::too_many_arguments)]
fn spawn_cozy_farm_scene(
    mut commands: Commands,
    mut spawn_events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
    mut state: ResMut<CozyFarmState>,
) {
    let should_spawn = spawn_events
        .read()
        .any(|ev| ev.0.as_str() == COZY_FARM_SCENE_ID);
    if !should_spawn {
        return;
    }

    *theme = cozy_farm_clock_theme();
    *extras = ClockVisualExtras {
        hand_style: ClockHandStyle::WoodFarm,
        ..default()
    };
    *state = CozyFarmState {
        celebration_aura: 0.0,
        mill_speed: 0.95,
        mill_angle: 0.0,
    };
    let layer = RenderLayers::layer(SCENE_2D_LAYER);

    // 1. WGSL open farm sky.
    let sky_mat = sky_mats.add(DiurnalSkyMaterial::default());
    commands.spawn((
        SceneRoot,
        FarmSkyBackdrop,
        Mesh2d(meshes.add(Rectangle::new(SKY_W, SKY_H))),
        MeshMaterial2d(sky_mat),
        Transform::from_xyz(0.0, 0.0, -10.0),
        layer.clone(),
    ));

    // 2. Bright Sun, corona, and large luminous Moon!
    commands.spawn((
        SceneRoot,
        FarmSunCorona,
        Mesh2d(meshes.add(build_star_mesh(12, 68.0, 46.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
            1.0, 0.88, 0.36, 0.44,
        )))),
        Transform::from_xyz(0.0, 240.0, -8.5),
        layer.clone(),
    ));
    commands.spawn((
        SceneRoot,
        FarmSunDisc,
        Mesh2d(meshes.add(Circle::new(42.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.96, 0.70)))),
        Transform::from_xyz(0.0, 240.0, -8.0),
        layer.clone(),
    ));
    let moon_svg = "M 14 -42 C -20 -42 -40 -20 -40 0 C -40 20 -20 42 14 42 \
                    C -6 32 -18 16 -18 0 C -18 -16 -6 -32 14 -42 Z";
    commands.spawn((
        SceneRoot,
        FarmMoonCrescent,
        Mesh2d(meshes.add(build_svg_polygon_mesh(moon_svg, 12))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.98, 0.98, 0.86)))),
        Transform::from_xyz(0.0, -240.0, -8.0),
        layer.clone(),
    ));

    // 3. Rolling golden wheat field layers across the horizon.
    let far_field =
        build_horizon_ribbon_mesh(SKY_W, -440.0, 64, |u| -205.0 + 28.0 * (u * TAU * 1.3).sin());
    commands.spawn((
        SceneRoot,
        WheatFieldLayer(0),
        Mesh2d(meshes.add(far_field)),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.86, 0.70, 0.28)))),
        Transform::from_xyz(0.0, 0.0, -6.2),
        layer.clone(),
    ));

    let near_field = build_horizon_ribbon_mesh(SKY_W, -440.0, 64, |u| {
        -262.0 + 20.0 * (u * TAU * 2.0 + 0.7).sin()
    });
    commands.spawn((
        SceneRoot,
        WheatFieldLayer(1),
        Mesh2d(meshes.add(near_field)),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.92, 0.76, 0.30)))),
        Transform::from_xyz(0.0, 0.0, -4.6),
        layer.clone(),
    ));

    // 4. Wooden Windmill on the left hill (x = -420) with rotating 4-sail blades!
    let mx = -420.0;
    let my = -248.0;
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(build_svg_polygon_mesh(
            "M -48 0 L -32 168 L 32 168 L 48 0 Z",
            2,
        ))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.66, 0.44, 0.26)))),
        Transform::from_xyz(mx, my, -4.0),
        layer.clone(),
    ));
    // Windmill pitched roof cap
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(build_svg_polygon_mesh("M -38 0 L 0 42 L 38 0 Z", 2))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.44, 0.24, 0.16)))),
        Transform::from_xyz(mx, my + 166.0, -3.9),
        layer.clone(),
    ));
    // Rotating 4-sail blades mounted at top of windmill!
    commands
        .spawn((
            SceneRoot,
            WindmillBladesRoot,
            Transform::from_xyz(mx, my + 162.0, -3.5),
            Visibility::Visible,
            layer.clone(),
        ))
        .with_children(|hub| {
            for i in 0..4 {
                let angle = i as f32 * (PI * 0.5);
                hub.spawn((
                    Transform::from_rotation(Quat::from_rotation_z(angle)),
                    Visibility::Visible,
                    layer.clone(),
                ))
                .with_children(|arm| {
                    // Wooden spar
                    arm.spawn((
                        Mesh2d(meshes.add(Rectangle::new(6.0, 118.0))),
                        MeshMaterial2d(
                            color_mats
                                .add(ColorMaterial::from_color(Color::srgb(0.40, 0.24, 0.14))),
                        ),
                        Transform::from_xyz(0.0, 59.0, 0.0),
                        layer.clone(),
                    ));
                    // Canvas lattice sail
                    arm.spawn((
                        Mesh2d(meshes.add(Rectangle::new(26.0, 86.0))),
                        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                            0.98, 0.94, 0.82, 0.90,
                        )))),
                        Transform::from_xyz(14.0, 68.0, -0.05),
                        layer.clone(),
                    ));
                });
            }
            hub.spawn((
                Mesh2d(meshes.add(Circle::new(11.0))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.34, 0.20, 0.12))),
                ),
                Transform::from_xyz(0.0, 0.0, 0.1),
                layer.clone(),
            ));
        });

    // 5. Classic red wooden barn on right meadow (x = 425) with evening porch lantern!
    let bx = 425.0;
    let by = -252.0;
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(Rectangle::new(116.0, 78.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.78, 0.22, 0.18)))),
        Transform::from_xyz(bx, by + 39.0, -4.0),
        layer.clone(),
    ));
    // Gambrel barn roof
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(build_svg_polygon_mesh(
            "M -68 0 L -46 38 L 0 54 L 46 38 L 68 0 Z",
            2,
        ))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.38, 0.24, 0.18)))),
        Transform::from_xyz(bx, by + 76.0, -3.9),
        layer.clone(),
    ));
    // White barn door trim
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(Rectangle::new(38.0, 46.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.96, 0.94, 0.88)))),
        Transform::from_xyz(bx, by + 23.0, -3.8),
        layer.clone(),
    ));
    // Barn evening lantern glow!
    commands.spawn((
        SceneRoot,
        BarnLanternGlow,
        Mesh2d(meshes.add(Circle::new(38.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
            1.0, 0.84, 0.34, 0.0,
        )))),
        Transform::from_xyz(bx - 42.0, by + 56.0, -3.5),
        layer.clone(),
    ));

    // 6. Wave-swaying golden wheat stalks along the lower foreground.
    let stalk_mesh = meshes.add(build_svg_polygon_mesh(
        "M -3 0 L -2 48 Q -8 62 0 74 Q 8 62 2 48 L 3 0 Z",
        4,
    ));
    for i in 0..18 {
        let wx = -540.0 + i as f32 * 64.0;
        commands.spawn((
            SceneRoot,
            WheatStalk {
                base_angle: ((i % 3) as f32 - 1.0) * 0.08,
                phase: i as f32 * 0.45,
            },
            Mesh2d(stalk_mesh.clone()),
            MeshMaterial2d(
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.96, 0.80, 0.24))),
            ),
            Transform::from_xyz(wx, -305.0, -3.1),
            layer.clone(),
        ));
    }

    // 7. Daytime bees hovering over wheat & nighttime moths fluttering around the barn lantern!
    for &(cx, cy, ph, is_moth, col) in &[
        (
            -280.0_f32,
            -195.0_f32,
            0.0_f32,
            false,
            Color::srgb(1.0, 0.86, 0.16),
        ),
        (260.0, -185.0, 2.2, false, Color::srgb(1.0, 0.86, 0.16)),
        (
            bx - 42.0,
            by + 62.0,
            0.6,
            true,
            Color::srgb(0.96, 0.94, 0.82),
        ),
        (
            bx - 30.0,
            by + 50.0,
            3.1,
            true,
            Color::srgb(0.96, 0.94, 0.82),
        ),
    ] {
        commands.spawn((
            SceneRoot,
            FarmCritter {
                base_x: cx,
                base_y: cy,
                phase: ph,
                is_nocturnal_moth: is_moth,
            },
            Mesh2d(meshes.add(Ellipse::new(6.0, 4.0))),
            MeshMaterial2d(color_mats.add(ColorMaterial::from_color(col))),
            Transform::from_xyz(cx, cy, -2.6),
            layer.clone(),
        ));
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_farm_sky_and_celestials(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    state: Res<CozyFarmState>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    sky_q: Query<&MeshMaterial2d<DiurnalSkyMaterial>, With<FarmSkyBackdrop>>,
    mut sun_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<FarmSunDisc>,
            Without<FarmSunCorona>,
            Without<FarmMoonCrescent>,
        ),
    >,
    mut corona_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<FarmSunCorona>,
            Without<FarmSunDisc>,
            Without<FarmMoonCrescent>,
        ),
    >,
    mut moon_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<FarmMoonCrescent>,
            Without<FarmSunDisc>,
            Without<FarmSunCorona>,
        ),
    >,
) {
    if active_scene.current.as_str() != COZY_FARM_SCENE_ID {
        return;
    }

    let d = &clock.diurnal;
    let elapsed = time.elapsed_secs();

    if let Ok(mat_h) = sky_q.single()
        && let Some(mut mat) = sky_mats.get_mut(&mat_h.0)
    {
        mat.data = COZY_FARM_SKY_PALETTE.evaluate_uniform(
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
            mat.color = Color::srgba(1.0, 0.96, 0.70, sun_vis);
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
                0.36,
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
            mat.color = Color::srgba(0.98, 0.98, 0.86, moon_vis);
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_farm_mill_wheat_and_critters(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    loop_state: Res<GameLoopState>,
    time: Res<Time>,
    mut state: ResMut<CozyFarmState>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    field_q: Query<(&WheatFieldLayer, &MeshMaterial2d<ColorMaterial>)>,
    mut mill_q: Query<
        &mut Transform,
        (
            With<WindmillBladesRoot>,
            Without<WheatStalk>,
            Without<FarmCritter>,
        ),
    >,
    lantern_q: Query<
        &MeshMaterial2d<ColorMaterial>,
        (With<BarnLanternGlow>, Without<WheatFieldLayer>),
    >,
    mut stalk_q: Query<
        (&WheatStalk, &mut Transform),
        (Without<WindmillBladesRoot>, Without<FarmCritter>),
    >,
    mut critter_q: Query<
        (&FarmCritter, &mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            Without<WindmillBladesRoot>,
            Without<WheatStalk>,
            Without<WheatFieldLayer>,
            Without<BarnLanternGlow>,
        ),
    >,
) {
    if active_scene.current.as_str() != COZY_FARM_SCENE_ID {
        return;
    }

    let dt = time.delta_secs();
    let elapsed = time.elapsed_secs();
    let w = clock.diurnal.weights;
    let daylight = clock.diurnal.daylight_factor;
    let night_factor = (1.0 - daylight).clamp(0.0, 1.0);

    // Windmill pauses gently on wrong answer and spins merrily on celebration!
    let target_spd = match loop_state.phase {
        GameLoopPhase::ShowingCorrection => 0.0,
        GameLoopPhase::Celebrating => 2.2,
        _ => 0.95,
    };
    state.mill_speed += (target_spd - state.mill_speed) * (dt * 4.0).min(1.0);
    state.mill_angle -= state.mill_speed * dt;
    if let Ok(mut tr) = mill_q.single_mut() {
        tr.rotation = Quat::from_rotation_z(state.mill_angle);
    }

    for (f, mat_h) in &field_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = if f.0 == 0 {
                blend_phase_color(
                    w,
                    [0.88, 0.68, 0.34],
                    [0.86, 0.72, 0.28],
                    [0.74, 0.44, 0.26],
                    [0.20, 0.22, 0.26],
                )
            } else {
                blend_phase_color(
                    w,
                    [0.94, 0.74, 0.36],
                    [0.94, 0.78, 0.30],
                    [0.82, 0.48, 0.28],
                    [0.24, 0.26, 0.30],
                )
            };
        }
    }

    let lamp_vis = ((night_factor - 0.14) / 0.46).clamp(0.0, 1.0);
    if let Ok(mat_h) = lantern_q.single()
        && let Some(mut mat) = color_mats.get_mut(&mat_h.0)
    {
        let flick = 0.90 + 0.10 * (elapsed * 8.0).sin();
        mat.color = Color::srgba(1.0, 0.84, 0.32, lamp_vis * 0.56 * flick);
    }

    for (stalk, mut tr) in &mut stalk_q {
        let wave = (elapsed * 2.2 + stalk.phase).sin() * 0.16;
        tr.rotation = Quat::from_rotation_z(stalk.base_angle + wave);
    }

    for (critter, mut tr, mat_h) in &mut critter_q {
        let vis = if critter.is_nocturnal_moth {
            lamp_vis
        } else {
            ((daylight - 0.25) / 0.35).clamp(0.0, 1.0)
        };
        let r = if critter.is_nocturnal_moth {
            22.0
        } else {
            42.0
        };
        tr.translation.x = critter.base_x + (elapsed * 2.4 + critter.phase).cos() * r;
        tr.translation.y = critter.base_y + (elapsed * 3.8 + critter.phase).sin() * (r * 0.45);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let c = mat.color.to_srgba();
            mat.color = Color::srgba(c.red, c.green, c.blue, vis);
        }
    }
}

fn emit_farm_particles_and_feedback(
    active_scene: Res<ActiveScene>,
    loop_state: Res<GameLoopState>,
    time: Res<Time>,
    mut state: ResMut<CozyFarmState>,
    mut answers: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    if active_scene.current.as_str() != COZY_FARM_SCENE_ID {
        return;
    }

    let dt = time.delta_secs();
    let target_aura = if loop_state.phase == GameLoopPhase::Celebrating {
        1.0
    } else {
        0.0
    };
    state.celebration_aura += (target_aura - state.celebration_aura) * (dt * 4.0).min(1.0);

    for ev in answers.read() {
        if ev.evaluation.is_correct {
            // Fountain of golden wheat sparks and stars!
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(0.0, -40.0),
                spread: Vec2::new(50.0, 30.0),
                count: 44,
                shape: ParticleShape::Star,
                colors: vec![
                    Color::srgb(1.0, 0.86, 0.22),
                    Color::srgb(0.98, 0.68, 0.18),
                    Color::srgb(0.42, 0.86, 0.40),
                    Color::srgb(1.0, 0.98, 0.78),
                ],
                speed_min: 140.0,
                speed_max: 340.0,
                angle_min_rad: PI * 0.18,
                angle_max_rad: PI * 0.82,
                gravity: Vec2::new(0.0, -200.0),
                lifetime_min: 1.1,
                lifetime_max: 2.1,
                start_scale: 1.25,
                end_scale: 0.22,
                z_depth: 2.5,
            });
        } else {
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(0.0, 100.0),
                spread: Vec2::new(140.0, 20.0),
                count: 12,
                shape: ParticleShape::Diamond,
                colors: vec![Color::srgba(0.90, 0.78, 0.42, 0.72)],
                speed_min: 30.0,
                speed_max: 65.0,
                angle_min_rad: -PI * 0.62,
                angle_max_rad: -PI * 0.38,
                gravity: Vec2::new(10.0, -75.0),
                lifetime_min: 1.0,
                lifetime_max: 1.6,
                start_scale: 0.65,
                end_scale: 0.22,
                z_depth: 2.1,
            });
        }
    }
}
