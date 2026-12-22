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

pub const MOUNTAINS_SCENE_ID: &str = "mountains";

const SKY_W: f32 = 2400.0;
const SKY_H: f32 = 1080.0;
const ARC_RX: f32 = 345.0;
const ARC_RY: f32 = 286.0;
const HORIZON_Y: f32 = 28.0;

/// Diurnal WGSL sky palette tailored for the Alpine Mountains world.
pub const MOUNTAINS_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.34, 0.48, 0.78],
    zenith_day: [0.14, 0.46, 0.86],
    zenith_evening: [0.24, 0.16, 0.44],
    zenith_night: [0.03, 0.05, 0.16],
    horizon_morning: [0.98, 0.72, 0.64],
    horizon_day: [0.76, 0.90, 0.98],
    horizon_evening: [0.94, 0.46, 0.36],
    horizon_night: [0.09, 0.14, 0.28],
    sun_glow_morning: [1.0, 0.82, 0.56],
    sun_glow_day: [1.0, 0.95, 0.72],
    sun_glow_evening: [1.0, 0.52, 0.32],
    star_intensity: 1.0,
    heat_shimmer: 0.08,
    cloud_density: 0.52,
};

/// Alpine cedar & mountain-slate clock theme paired with the Mountains world.
pub fn mountains_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.36, 0.46, 0.60),
        bezel_metallic: 0.58,
        face_color: Color::srgb(0.98, 0.98, 0.96),
        inner_ring_color: Color::srgb(0.84, 0.88, 0.92),
        major_tick_color: Color::srgb(0.12, 0.22, 0.20),
        minor_tick_color: Color::srgb(0.44, 0.50, 0.54),
        hour_numeral_color: Color::srgb(0.12, 0.22, 0.20),
        minute_numeral_color: Color::srgb(0.96, 0.97, 0.98),
        hour_hand_color: Color::srgb(0.14, 0.26, 0.22),
        minute_hand_color: Color::srgb(0.24, 0.38, 0.48),
        second_hand_color: Color::srgb(0.88, 0.26, 0.20),
        hour_hand_hint_color: Color::srgb(0.86, 0.30, 0.20),
        minute_hand_hint_color: Color::srgb(0.14, 0.54, 0.66),
        second_hand_hint_color: Color::srgb(0.20, 0.64, 0.34),
        center_cap_color: Color::srgb(0.88, 0.68, 0.26),
        hour_sector_color: Color::srgba(0.94, 0.70, 0.22, 0.34),
        minute_arc_color: Color::srgba(0.18, 0.62, 0.76, 0.40),
        spin_glint_color: Color::srgba(0.90, 0.96, 1.0, 0.82),
    }
}

/// Scene 6: Alpine Mountains plugin with snow-capped peaks, alpenglow shading,
/// pine forest valleys, cozy mountain chalet with warm glowing windows & chimney smoke, and eagles.
pub struct MountainsScenePlugin;

impl ClockScenePlugin for MountainsScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(MOUNTAINS_SCENE_ID),
            title_i18n_key: "scene-mountains-title".to_string(),
            description_i18n_key: "scene-mountains-desc".to_string(),
            music_profile_id: "mountains".to_string(),
            accent_rgb: [0.42, 0.56, 0.74],
        }
    }

    fn build_scene(&self, app: &mut App) {
        app.init_resource::<MountainsAmbientTimer>()
            .add_systems(
                Update,
                (
                    spawn_mountains_scene,
                    animate_mountains_sky_and_celestials,
                    animate_mountains_peaks_and_valley,
                ),
            )
            .add_systems(
                PostUpdate,
                emit_mountains_particles_and_feedback.before(crate::particles::ParticleSpawnSet),
            );
    }
}

#[derive(Resource, Default)]
struct MountainsAmbientTimer {
    smoke_timer: f32,
    celebration_aura: f32,
}

#[derive(Component)]
struct MountainSkyBackdrop;

#[derive(Component)]
struct MountainSunDisc;

#[derive(Component)]
struct MountainSunCorona;

#[derive(Component)]
struct MountainMoonCrescent;

#[derive(Component)]
struct MountainFacet {
    is_left_face: bool,
    is_snow_cap: bool,
}

#[derive(Component)]
struct AlpineValleyLayer(u8);

#[derive(Component)]
struct ChaletWindowGlow;

#[derive(Component)]
struct AlpineEagle {
    base_y: f32,
    speed: f32,
    phase: f32,
}

fn spawn_mountains_scene(
    mut commands: Commands,
    mut spawn_events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut theme: ResMut<ClockTheme>,
    mut ambient_timer: ResMut<MountainsAmbientTimer>,
) {
    let should_spawn = spawn_events
        .read()
        .any(|ev| ev.0.as_str() == MOUNTAINS_SCENE_ID);
    if !should_spawn {
        return;
    }

    *theme = mountains_clock_theme();
    *ambient_timer = MountainsAmbientTimer::default();
    let layer = RenderLayers::layer(SCENE_2D_LAYER);

    // 1. WGSL diurnal sky backdrop.
    let sky_mat = sky_mats.add(DiurnalSkyMaterial::default());
    commands.spawn((
        SceneRoot,
        MountainSkyBackdrop,
        Mesh2d(meshes.add(Rectangle::new(SKY_W, SKY_H))),
        MeshMaterial2d(sky_mat),
        Transform::from_xyz(0.0, 0.0, -10.0),
        layer.clone(),
    ));

    // 2. Alpine Sun, Corona, and Crescent Moon.
    commands.spawn((
        SceneRoot,
        MountainSunCorona,
        Mesh2d(meshes.add(build_star_mesh(12, 66.0, 44.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
            1.0, 0.90, 0.44, 0.42,
        )))),
        Transform::from_xyz(0.0, 240.0, -8.5),
        layer.clone(),
    ));
    commands.spawn((
        SceneRoot,
        MountainSunDisc,
        Mesh2d(meshes.add(Circle::new(40.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.97, 0.74)))),
        Transform::from_xyz(0.0, 240.0, -8.0),
        layer.clone(),
    ));
    let moon_svg = "M 10 -34 C -16 -34 -32 -16 -32 0 C -32 16 -16 34 10 34 \
                    C -6 26 -14 14 -14 0 C -14 -14 -6 -26 10 -34 Z";
    commands.spawn((
        SceneRoot,
        MountainMoonCrescent,
        Mesh2d(meshes.add(build_svg_polygon_mesh(moon_svg, 12))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.96, 0.98, 0.92)))),
        Transform::from_xyz(0.0, -240.0, -8.0),
        layer.clone(),
    ));

    // 3. Faceted snow-capped alpine peaks flanking the clock (with dynamic left/right sun shading!).
    let peaks: [(f32, f32, f32, f32, f32); 5] = [
        (-540.0, -240.0, 220.0, 390.0, -6.4),
        (-365.0, -245.0, 195.0, 340.0, -5.8),
        (0.0, -245.0, 230.0, 210.0, -6.8), // Lower central ridge keeps clock face clear
        (375.0, -245.0, 200.0, 355.0, -5.8),
        (555.0, -240.0, 230.0, 410.0, -6.4),
    ];
    for (cx, by, half_w, height, z) in peaks {
        let neg_half_w = -half_w;
        // Left & right rock slopes.
        let left_rock = format!("M {neg_half_w} 0 L 0 {height} L 0 0 Z");
        let right_rock = format!("M 0 0 L 0 {height} L {half_w} 0 Z");
        commands.spawn((
            SceneRoot,
            MountainFacet {
                is_left_face: true,
                is_snow_cap: false,
            },
            Mesh2d(meshes.add(build_svg_polygon_mesh(&left_rock, 2))),
            MeshMaterial2d(
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.42, 0.48, 0.60))),
            ),
            Transform::from_xyz(cx, by, z),
            layer.clone(),
        ));
        commands.spawn((
            SceneRoot,
            MountainFacet {
                is_left_face: false,
                is_snow_cap: false,
            },
            Mesh2d(meshes.add(build_svg_polygon_mesh(&right_rock, 2))),
            MeshMaterial2d(
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.30, 0.36, 0.48))),
            ),
            Transform::from_xyz(cx, by, z),
            layer.clone(),
        ));

        // Crisp faceted snow cap covering the upper 38% of each peak.
        let cap_y = height * 0.62;
        let cap_w = half_w * 0.38;
        let neg_cap_w = -cap_w;
        let jag_y = cap_y - height * 0.06;
        let left_snow = format!(
            "M {neg_cap_w} {cap_y} L 0 {height} L 0 {jag_y} L {} {} Z",
            -cap_w * 0.45,
            cap_y + 10.0
        );
        let right_snow = format!(
            "M 0 {jag_y} L 0 {height} L {cap_w} {cap_y} L {} {} Z",
            cap_w * 0.45,
            cap_y + 10.0
        );
        commands.spawn((
            SceneRoot,
            MountainFacet {
                is_left_face: true,
                is_snow_cap: true,
            },
            Mesh2d(meshes.add(build_svg_polygon_mesh(&left_snow, 2))),
            MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.96, 0.98, 1.0)))),
            Transform::from_xyz(cx, by, z + 0.1),
            layer.clone(),
        ));
        commands.spawn((
            SceneRoot,
            MountainFacet {
                is_left_face: false,
                is_snow_cap: true,
            },
            Mesh2d(meshes.add(build_svg_polygon_mesh(&right_snow, 2))),
            MeshMaterial2d(
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.82, 0.88, 0.96))),
            ),
            Transform::from_xyz(cx, by, z + 0.1),
            layer.clone(),
        ));
    }

    // 4. Rolling emerald alpine meadows & pine valleys.
    let mid_valley = build_horizon_ribbon_mesh(SKY_W, -440.0, 64, |u| {
        -235.0 + 26.0 * (u * TAU * 1.8).sin() + 12.0 * (u * TAU * 3.8 + 0.5).cos()
    });
    commands.spawn((
        SceneRoot,
        AlpineValleyLayer(0),
        Mesh2d(meshes.add(mid_valley)),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.22, 0.50, 0.30)))),
        Transform::from_xyz(0.0, 0.0, -4.6),
        layer.clone(),
    ));

    let fore_valley = build_horizon_ribbon_mesh(SKY_W, -440.0, 64, |u| {
        -275.0 + 18.0 * (u * TAU * 2.2 + 1.1).sin()
    });
    commands.spawn((
        SceneRoot,
        AlpineValleyLayer(1),
        Mesh2d(meshes.add(fore_valley)),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.16, 0.42, 0.24)))),
        Transform::from_xyz(0.0, 0.0, -3.6),
        layer.clone(),
    ));

    // 5. Layered SVG evergreen pine trees framing left and right edges.
    let pine_mesh = meshes.add(build_svg_polygon_mesh(
        "M -6 0 L -6 18 L -32 18 L -14 48 L -28 48 L -10 78 L -22 78 L 0 112 \
         L 22 78 L 10 78 L 28 48 L 14 48 L 32 18 L 6 18 L 6 0 Z",
        2,
    ));
    let pines = [
        (-520.0, -278.0, 1.15, Color::srgb(0.10, 0.34, 0.20)),
        (-472.0, -285.0, 0.92, Color::srgb(0.14, 0.40, 0.24)),
        (-312.0, -296.0, 0.72, Color::srgb(0.12, 0.36, 0.22)),
        (332.0, -294.0, 0.78, Color::srgb(0.12, 0.36, 0.22)),
        (395.0, -286.0, 1.02, Color::srgb(0.10, 0.32, 0.18)),
        (458.0, -282.0, 1.18, Color::srgb(0.14, 0.40, 0.24)),
        (522.0, -276.0, 1.05, Color::srgb(0.10, 0.30, 0.18)),
    ];
    for (px, py, sc, col) in pines {
        commands.spawn((
            SceneRoot,
            Mesh2d(pine_mesh.clone()),
            MeshMaterial2d(color_mats.add(ColorMaterial::from_color(col))),
            Transform::from_xyz(px, py, -3.1).with_scale(Vec3::splat(sc)),
            layer.clone(),
        ));
    }

    // 6. Cozy wooden alpine chalet on the left meadow (x = -395, y = -268).
    let cx = -395.0;
    let cy = -268.0;
    // Chimney
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(Rectangle::new(14.0, 34.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.46, 0.38, 0.36)))),
        Transform::from_xyz(cx + 24.0, cy + 72.0, -3.0),
        layer.clone(),
    ));
    // Timber cabin walls
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(Rectangle::new(82.0, 52.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.56, 0.36, 0.22)))),
        Transform::from_xyz(cx, cy + 26.0, -2.9),
        layer.clone(),
    ));
    // Pitched snowy roof
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(build_svg_polygon_mesh(
            "M -54 0 L 0 42 L 54 0 L 44 -4 L 0 30 L -44 -4 Z",
            2,
        ))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.94, 0.96, 0.99)))),
        Transform::from_xyz(cx, cy + 50.0, -2.7),
        layer.clone(),
    ));
    // Warm chalet windows that light up golden at dusk & night!
    for wx in [cx - 20.0, cx + 20.0] {
        commands.spawn((
            SceneRoot,
            ChaletWindowGlow,
            Mesh2d(meshes.add(Rectangle::new(16.0, 16.0))),
            MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.84, 0.36)))),
            Transform::from_xyz(wx, cy + 28.0, -2.6),
            layer.clone(),
        ));
    }

    // 7. Soaring alpine eagles circling high above the peaks.
    let eagle_mesh = meshes.add(build_svg_polygon_mesh(
        "M -26 2 Q -12 14 0 3 Q 12 14 26 2 Q 12 6 0 -3 Q -12 6 -26 2 Z",
        6,
    ));
    for &(ex, ey, speed, phase) in &[(-280.0, 235.0, 34.0, 0.0), (210.0, 195.0, 40.0, 2.5)] {
        commands.spawn((
            SceneRoot,
            AlpineEagle {
                base_y: ey,
                speed,
                phase,
            },
            Mesh2d(eagle_mesh.clone()),
            MeshMaterial2d(
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.24, 0.18, 0.14))),
            ),
            Transform::from_xyz(ex, ey, -4.1),
            layer.clone(),
        ));
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_mountains_sky_and_celestials(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    ambient: Res<MountainsAmbientTimer>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    sky_q: Query<&MeshMaterial2d<DiurnalSkyMaterial>, With<MountainSkyBackdrop>>,
    mut sun_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<MountainSunDisc>,
            Without<MountainSunCorona>,
            Without<MountainMoonCrescent>,
        ),
    >,
    mut corona_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<MountainSunCorona>,
            Without<MountainSunDisc>,
            Without<MountainMoonCrescent>,
        ),
    >,
    mut moon_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<MountainMoonCrescent>,
            Without<MountainSunDisc>,
            Without<MountainSunCorona>,
        ),
    >,
) {
    if active_scene.current.as_str() != MOUNTAINS_SCENE_ID {
        return;
    }

    let d = &clock.diurnal;
    let elapsed = time.elapsed_secs();

    if let Ok(mat_h) = sky_q.single()
        && let Some(mut mat) = sky_mats.get_mut(&mat_h.0)
    {
        mat.data = MOUNTAINS_SKY_PALETTE.evaluate_uniform(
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
                [1.0, 0.88, 0.56],
                [1.0, 0.98, 0.78],
                [1.0, 0.58, 0.36],
                [1.0, 0.60, 0.36],
            )
            .to_srgba();
            mat.color = Color::srgba(c.red, c.green, c.blue, sun_vis);
        }
    }
    if let Ok((mut tr, mat_h)) = corona_q.single_mut() {
        tr.translation.x = sun_pos.x;
        tr.translation.y = sun_pos.y;
        tr.rotation = Quat::from_rotation_z(elapsed * 0.20);
        tr.scale =
            Vec3::splat(1.0 + 0.08 * (elapsed * 2.2).sin() + 0.20 * ambient.celebration_aura);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(
                1.0,
                0.90,
                0.48,
                sun_vis * (0.38 + 0.28 * ambient.celebration_aura),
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
            mat.color = Color::srgba(0.96, 0.98, 0.92, moon_vis);
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_mountains_peaks_and_valley(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    facet_q: Query<(&MountainFacet, &MeshMaterial2d<ColorMaterial>)>,
    valley_q: Query<(&AlpineValleyLayer, &MeshMaterial2d<ColorMaterial>), Without<MountainFacet>>,
    window_q: Query<
        &MeshMaterial2d<ColorMaterial>,
        (
            With<ChaletWindowGlow>,
            Without<MountainFacet>,
            Without<AlpineValleyLayer>,
        ),
    >,
    mut eagle_q: Query<(&AlpineEagle, &mut Transform)>,
) {
    if active_scene.current.as_str() != MOUNTAINS_SCENE_ID {
        return;
    }

    let d = &clock.diurnal;
    let w = d.weights;
    let dt = time.delta_secs();
    let elapsed = time.elapsed_secs();
    let sun_side = d.sun.azimuth_x;
    let night_factor = (1.0 - d.daylight_factor).clamp(0.0, 1.0);

    for (facet, mat_h) in &facet_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let lit = if facet.is_left_face {
                (-sun_side * 0.5 + 0.5).clamp(0.25, 1.0)
            } else {
                (sun_side * 0.5 + 0.5).clamp(0.25, 1.0)
            };
            let base = if facet.is_snow_cap {
                // Rosy alpenglow at dawn & dusk, crystal white by day, silver-blue by night!
                blend_phase_color(
                    w,
                    [1.0, 0.86, 0.84],
                    [0.97, 0.99, 1.0],
                    [0.98, 0.72, 0.68],
                    [0.44, 0.52, 0.70],
                )
            } else {
                blend_phase_color(
                    w,
                    [0.48, 0.44, 0.58],
                    [0.42, 0.50, 0.64],
                    [0.42, 0.30, 0.46],
                    [0.14, 0.18, 0.30],
                )
            }
            .to_srgba();
            let shade = 0.72 + 0.28 * lit;
            mat.color = Color::srgb(
                (base.red * shade).clamp(0.0, 1.0),
                (base.green * shade).clamp(0.0, 1.0),
                (base.blue * shade).clamp(0.0, 1.0),
            );
        }
    }

    for (val, mat_h) in &valley_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = if val.0 == 0 {
                blend_phase_color(
                    w,
                    [0.24, 0.48, 0.32],
                    [0.20, 0.52, 0.30],
                    [0.22, 0.28, 0.28],
                    [0.06, 0.14, 0.16],
                )
            } else {
                blend_phase_color(
                    w,
                    [0.18, 0.42, 0.26],
                    [0.15, 0.46, 0.24],
                    [0.16, 0.22, 0.22],
                    [0.04, 0.10, 0.12],
                )
            };
        }
    }

    let glow = ((night_factor - 0.12) / 0.48).clamp(0.0, 1.0);
    for mat_h in &window_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let flick = 0.94 + 0.06 * (elapsed * 7.0).sin();
            mat.color = if glow > 0.15 {
                Color::srgb(1.0 * flick, 0.84 * flick, 0.32)
            } else {
                Color::srgb(0.32, 0.48, 0.62)
            };
        }
    }

    for (eagle, mut tr) in &mut eagle_q {
        tr.translation.x += eagle.speed * dt;
        if tr.translation.x > 660.0 {
            tr.translation.x = -660.0;
        }
        tr.translation.y = eagle.base_y + (elapsed * 1.4 + eagle.phase).sin() * 14.0;
        let glide = 0.82 + 0.24 * (elapsed * 4.2 + eagle.phase).sin();
        tr.scale = Vec3::new(1.0, glide, 1.0);
    }
}

fn emit_mountains_particles_and_feedback(
    active_scene: Res<ActiveScene>,
    loop_state: Res<GameLoopState>,
    time: Res<Time>,
    mut ambient: ResMut<MountainsAmbientTimer>,
    mut answers: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    if active_scene.current.as_str() != MOUNTAINS_SCENE_ID {
        return;
    }

    let dt = time.delta_secs();
    let target_aura = if loop_state.phase == GameLoopPhase::Celebrating {
        1.0
    } else {
        0.0
    };
    ambient.celebration_aura += (target_aura - ambient.celebration_aura) * (dt * 4.0).min(1.0);

    // Gentle cozy chimney smoke puffs curling upward from the chalet.
    ambient.smoke_timer += dt;
    if ambient.smoke_timer >= 0.42 {
        ambient.smoke_timer = 0.0;
        bursts.write(ParticleBurstMessage {
            origin: Vec2::new(-371.0, -182.0),
            spread: Vec2::new(4.0, 4.0),
            count: 1,
            shape: ParticleShape::Circle,
            colors: vec![Color::srgba(0.92, 0.94, 0.98, 0.42)],
            speed_min: 18.0,
            speed_max: 34.0,
            angle_min_rad: PI * 0.38,
            angle_max_rad: PI * 0.54,
            gravity: Vec2::new(10.0, 8.0),
            lifetime_min: 1.8,
            lifetime_max: 2.8,
            start_scale: 0.45,
            end_scale: 1.35,
            z_depth: 1.5,
        });
    }

    for ev in answers.read() {
        if ev.evaluation.is_correct {
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(0.0, 0.0),
                spread: Vec2::new(42.0, 42.0),
                count: 42,
                shape: ParticleShape::Star,
                colors: vec![
                    Color::srgb(1.0, 0.88, 0.28),
                    Color::srgb(0.68, 0.92, 1.0),
                    Color::srgb(0.36, 0.86, 0.56),
                    Color::srgb(1.0, 0.98, 0.92),
                ],
                speed_min: 120.0,
                speed_max: 320.0,
                angle_min_rad: 0.0,
                angle_max_rad: TAU,
                gravity: Vec2::new(0.0, -165.0),
                lifetime_min: 1.0,
                lifetime_max: 2.0,
                start_scale: 1.25,
                end_scale: 0.2,
                z_depth: 2.5,
            });
        } else {
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(0.0, 120.0),
                spread: Vec2::new(150.0, 20.0),
                count: 14,
                shape: ParticleShape::Circle,
                colors: vec![
                    Color::srgba(0.76, 0.86, 0.98, 0.78),
                    Color::srgba(0.90, 0.94, 1.0, 0.70),
                ],
                speed_min: 38.0,
                speed_max: 80.0,
                angle_min_rad: -PI * 0.62,
                angle_max_rad: -PI * 0.38,
                gravity: Vec2::new(0.0, -90.0),
                lifetime_min: 1.0,
                lifetime_max: 1.6,
                start_scale: 0.60,
                end_scale: 0.22,
                z_depth: 2.2,
            });
        }
    }
}
