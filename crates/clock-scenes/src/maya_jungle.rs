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

pub const MAYA_JUNGLE_SCENE_ID: &str = "maya_jungle";

const SKY_W: f32 = 2400.0;
const SKY_H: f32 = 1080.0;
const ARC_RX: f32 = 345.0;
const ARC_RY: f32 = 286.0;
const HORIZON_Y: f32 = 28.0;

/// Diurnal WGSL sky palette tailored for the Mayan Jungle rainforest world.
pub const MAYA_JUNGLE_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.24, 0.56, 0.68],
    zenith_day: [0.10, 0.54, 0.76],
    zenith_evening: [0.26, 0.16, 0.44],
    zenith_night: [0.03, 0.08, 0.16],
    horizon_morning: [0.96, 0.78, 0.44],
    horizon_day: [0.66, 0.90, 0.78],
    horizon_evening: [0.96, 0.44, 0.34],
    horizon_night: [0.07, 0.17, 0.24],
    sun_glow_morning: [1.0, 0.84, 0.42],
    sun_glow_day: [1.0, 0.95, 0.66],
    sun_glow_evening: [1.0, 0.48, 0.28],
    star_intensity: 0.95,
    heat_shimmer: 0.32,
    cloud_density: 0.56,
};

/// Carved jade & temple-gold clock theme paired with the Mayan Jungle world.
pub fn maya_jungle_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.16, 0.56, 0.44),
        bezel_metallic: 0.52,
        face_color: Color::srgb(0.98, 0.96, 0.89),
        inner_ring_color: Color::srgb(0.84, 0.78, 0.56),
        major_tick_color: Color::srgb(0.12, 0.24, 0.22),
        minor_tick_color: Color::srgb(0.42, 0.50, 0.44),
        hour_numeral_color: Color::srgb(0.12, 0.24, 0.22),
        minute_numeral_color: Color::srgb(0.96, 0.88, 0.62),
        hour_hand_color: Color::srgb(0.14, 0.28, 0.24),
        minute_hand_color: Color::srgb(0.24, 0.40, 0.34),
        second_hand_color: Color::srgb(0.90, 0.30, 0.18),
        hour_hand_hint_color: Color::srgb(0.86, 0.34, 0.16),
        minute_hand_hint_color: Color::srgb(0.10, 0.56, 0.50),
        second_hand_hint_color: Color::srgb(0.84, 0.62, 0.12),
        center_cap_color: Color::srgb(0.94, 0.74, 0.22),
        hour_sector_color: Color::srgba(0.96, 0.74, 0.20, 0.34),
        minute_arc_color: Color::srgba(0.14, 0.64, 0.52, 0.38),
        spin_glint_color: Color::srgba(0.98, 0.92, 0.46, 0.80),
    }
}

/// Scene 3: Mayan Jungle plugin with stepped temple pyramid, swaying vines, parrots & fireflies.
pub struct MayaJungleScenePlugin;

impl ClockScenePlugin for MayaJungleScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(MAYA_JUNGLE_SCENE_ID),
            title_i18n_key: "scene-maya_jungle-title".to_string(),
            description_i18n_key: "scene-maya_jungle-desc".to_string(),
            music_profile_id: "maya_jungle".to_string(),
            accent_rgb: [0.18, 0.62, 0.44],
        }
    }

    fn build_scene(&self, app: &mut App) {
        app.init_resource::<MayaAmbientTimer>()
            .add_systems(
                Update,
                (
                    spawn_maya_scene,
                    animate_maya_sky_and_celestials,
                    animate_maya_scenery_and_lighting,
                ),
            )
            .add_systems(
                PostUpdate,
                emit_maya_particles_and_feedback.before(crate::particles::ParticleSpawnSet),
            );
    }
}

#[derive(Resource, Default)]
struct MayaAmbientTimer {
    firefly_timer: f32,
    petal_timer: f32,
    celebration_aura: f32,
}

#[derive(Component)]
struct MayaSkyBackdrop;

#[derive(Component)]
struct MayaSunDisc;

#[derive(Component)]
struct MayaSunCorona;

#[derive(Component)]
struct MayaMoonCrescent;

#[derive(Component)]
struct MayaCanopyLayer(u8);

#[derive(Component)]
struct MayaStoneElement {
    is_accent: bool,
}

#[derive(Component)]
struct MayaSwayingFoliage {
    base_angle: f32,
    sway_phase: f32,
    sway_amp: f32,
}

#[derive(Component)]
struct MayaTempleFlame {
    phase: f32,
}

#[derive(Component)]
struct MayaTempleGlow {
    phase: f32,
}

#[derive(Component)]
struct MayaParrot {
    base_y: f32,
    speed: f32,
    phase: f32,
}

fn spawn_maya_scene(
    mut commands: Commands,
    mut spawn_events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut theme: ResMut<ClockTheme>,
    mut ambient_timer: ResMut<MayaAmbientTimer>,
) {
    let should_spawn = spawn_events
        .read()
        .any(|ev| ev.0.as_str() == MAYA_JUNGLE_SCENE_ID);
    if !should_spawn {
        return;
    }

    *theme = maya_jungle_clock_theme();
    *ambient_timer = MayaAmbientTimer::default();
    let layer = RenderLayers::layer(SCENE_2D_LAYER);

    // 1. WGSL diurnal sky backdrop.
    let sky_mat = sky_mats.add(DiurnalSkyMaterial::default());
    commands.spawn((
        SceneRoot,
        MayaSkyBackdrop,
        Mesh2d(meshes.add(Rectangle::new(SKY_W, SKY_H))),
        MeshMaterial2d(sky_mat),
        Transform::from_xyz(0.0, 0.0, -10.0),
        layer.clone(),
    ));

    // 2. Radiant Mayan Sun & Lunar Crescent.
    commands.spawn((
        SceneRoot,
        MayaSunCorona,
        Mesh2d(meshes.add(build_star_mesh(12, 66.0, 44.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
            1.0, 0.84, 0.30, 0.42,
        )))),
        Transform::from_xyz(0.0, 240.0, -8.5),
        layer.clone(),
    ));
    commands.spawn((
        SceneRoot,
        MayaSunDisc,
        Mesh2d(meshes.add(Circle::new(40.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.94, 0.62)))),
        Transform::from_xyz(0.0, 240.0, -8.0),
        layer.clone(),
    ));
    let moon_svg = "M 10 -34 C -16 -34 -32 -16 -32 0 C -32 16 -16 34 10 34 \
                    C -6 26 -14 14 -14 0 C -14 -14 -6 -26 10 -34 Z";
    commands.spawn((
        SceneRoot,
        MayaMoonCrescent,
        Mesh2d(meshes.add(build_svg_polygon_mesh(moon_svg, 12))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.96, 0.97, 0.86)))),
        Transform::from_xyz(0.0, -240.0, -8.0),
        layer.clone(),
    ));

    // 3. Layered misty rainforest canopy horizons.
    let far_jungle = build_horizon_ribbon_mesh(SKY_W, -420.0, 72, |u| {
        -150.0 + 48.0 * (u * TAU * 1.4).sin() + 26.0 * (u * TAU * 3.1 + 0.5).cos()
    });
    commands.spawn((
        SceneRoot,
        MayaCanopyLayer(0),
        Mesh2d(meshes.add(far_jungle)),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.16, 0.44, 0.36)))),
        Transform::from_xyz(0.0, 0.0, -6.5),
        layer.clone(),
    ));

    let mid_jungle = build_horizon_ribbon_mesh(SKY_W, -420.0, 72, |u| {
        -215.0 + 36.0 * (u * TAU * 2.1 + 1.1).sin() + 18.0 * (u * TAU * 4.5).cos()
    });
    commands.spawn((
        SceneRoot,
        MayaCanopyLayer(1),
        Mesh2d(meshes.add(mid_jungle)),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.12, 0.40, 0.28)))),
        Transform::from_xyz(0.0, 0.0, -5.0),
        layer.clone(),
    ));

    // 4. Stepped Mayan Pyramid on left side (x = -395, keeps center clock unobstructed).
    let px = -395.0;
    let base_y = -275.0;
    let tiers: [(f32, f32, f32); 5] = [
        (250.0, 34.0, 0.0),
        (206.0, 32.0, 34.0),
        (164.0, 30.0, 66.0),
        (124.0, 28.0, 96.0),
        (86.0, 26.0, 124.0),
    ];
    for (w, h, dy) in tiers {
        // Main limestone tier.
        commands.spawn((
            SceneRoot,
            MayaStoneElement { is_accent: false },
            Mesh2d(meshes.add(Rectangle::new(w, h))),
            MeshMaterial2d(
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.76, 0.72, 0.58))),
            ),
            Transform::from_xyz(px, base_y + dy + h * 0.5, -4.4),
            layer.clone(),
        ));
        // Carved stone shadow ledge under each tier.
        commands.spawn((
            SceneRoot,
            MayaStoneElement { is_accent: true },
            Mesh2d(meshes.add(Rectangle::new(w + 6.0, 5.0))),
            MeshMaterial2d(
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.52, 0.50, 0.40))),
            ),
            Transform::from_xyz(px, base_y + dy + h - 2.0, -4.2),
            layer.clone(),
        ));
    }
    // Top sanctuary temple room + jade roof crest.
    commands.spawn((
        SceneRoot,
        MayaStoneElement { is_accent: false },
        Mesh2d(meshes.add(Rectangle::new(56.0, 34.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.78, 0.74, 0.60)))),
        Transform::from_xyz(px, base_y + 167.0, -4.3),
        layer.clone(),
    ));
    commands.spawn((
        SceneRoot,
        MayaStoneElement { is_accent: true },
        Mesh2d(meshes.add(Rectangle::new(20.0, 22.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.16, 0.14, 0.14)))),
        Transform::from_xyz(px, base_y + 161.0, -4.1),
        layer.clone(),
    ));
    // Central stepped staircase ascending the pyramid face.
    commands.spawn((
        SceneRoot,
        MayaStoneElement { is_accent: true },
        Mesh2d(meshes.add(Rectangle::new(34.0, 152.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.60, 0.57, 0.45)))),
        Transform::from_xyz(px, base_y + 76.0, -4.0),
        layer.clone(),
    ));
    // Twin temple braziers atop the pyramid that ignite at twilight/night.
    for (idx, bx) in [(0, px - 36.0), (1, px + 36.0)] {
        let by = base_y + 160.0;
        commands.spawn((
            SceneRoot,
            MayaTempleGlow {
                phase: idx as f32 * 2.1,
            },
            Mesh2d(meshes.add(Circle::new(32.0))),
            MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                1.0, 0.62, 0.18, 0.0,
            )))),
            Transform::from_xyz(bx, by + 6.0, -3.7),
            layer.clone(),
        ));
        commands.spawn((
            SceneRoot,
            MayaTempleFlame {
                phase: idx as f32 * 2.1,
            },
            Mesh2d(meshes.add(build_svg_polygon_mesh(
                "M 0 0 Q -10 10 -4 20 Q 0 30 4 20 Q 10 10 0 0 Z",
                6,
            ))),
            MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                1.0, 0.78, 0.24, 0.0,
            )))),
            Transform::from_xyz(bx, by - 4.0, -3.5),
            layer.clone(),
        ));
    }

    // 5. Ancient carved stone monolith & jungle archway tree on right side (x = 415).
    commands.spawn((
        SceneRoot,
        MayaStoneElement { is_accent: false },
        Mesh2d(meshes.add(Rectangle::new(56.0, 175.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.68, 0.68, 0.56)))),
        Transform::from_xyz(420.0, -195.0, -4.3),
        layer.clone(),
    ));
    // Jade inlay medallion on monolith.
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(build_star_mesh(6, 18.0, 11.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.16, 0.74, 0.58)))),
        Transform::from_xyz(420.0, -155.0, -4.1),
        layer.clone(),
    ));

    // 6. Lush foreground jungle floor & swaying tropical leaves + hanging vines.
    let fore_jungle = build_horizon_ribbon_mesh(SKY_W, -440.0, 72, |u| {
        -285.0 + 22.0 * (u * TAU * 2.6 + 0.4).sin() + 10.0 * (u * TAU * 5.2).cos()
    });
    commands.spawn((
        SceneRoot,
        MayaCanopyLayer(2),
        Mesh2d(meshes.add(fore_jungle)),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.10, 0.34, 0.20)))),
        Transform::from_xyz(0.0, 0.0, -3.2),
        layer.clone(),
    ));

    let leaf_mesh = meshes.add(build_svg_polygon_mesh(
        "M 0 0 Q 28 24 85 18 Q 112 10 128 0 Q 100 -18 54 -14 Q 18 -10 0 0 Z",
        10,
    ));
    let leaf_clusters: [(f32, f32, f32, f32); 8] = [
        (-510.0, -290.0, 0.42, 0.0),
        (-475.0, -295.0, 0.88, 1.1),
        (-310.0, -305.0, 0.56, 2.2),
        (335.0, -305.0, 2.48, 0.7),
        (465.0, -295.0, 2.18, 1.6),
        (515.0, -285.0, 2.70, 2.8),
        (465.0, 295.0, -2.42, 0.4),
        (-475.0, 295.0, -0.68, 1.9),
    ];
    for (idx, &(lx, ly, angle, phase)) in leaf_clusters.iter().enumerate() {
        let leaf_col = if idx.is_multiple_of(2) {
            Color::srgb(0.14, 0.56, 0.28)
        } else {
            Color::srgb(0.20, 0.64, 0.34)
        };
        commands.spawn((
            SceneRoot,
            MayaSwayingFoliage {
                base_angle: angle,
                sway_phase: phase,
                sway_amp: 0.08,
            },
            Mesh2d(leaf_mesh.clone()),
            MeshMaterial2d(color_mats.add(ColorMaterial::from_color(leaf_col))),
            Transform::from_xyz(lx, ly, -2.4)
                .with_rotation(Quat::from_rotation_z(angle))
                .with_scale(Vec3::splat(1.15)),
            layer.clone(),
        ));
    }

    // Hanging jungle vines from the upper outer corners.
    let vine_mesh = meshes.add(build_svg_polygon_mesh(
        "M -4 0 Q 10 -60 -6 -130 Q 8 -195 -2 -250 L 5 -250 Q 15 -195 2 -130 Q 16 -60 4 0 Z",
        8,
    ));
    for &(vx, phase) in &[(-495.0, 0.2), (-420.0, 1.4), (430.0, 2.3), (505.0, 0.9)] {
        commands.spawn((
            SceneRoot,
            MayaSwayingFoliage {
                base_angle: 0.0,
                sway_phase: phase,
                sway_amp: 0.055,
            },
            Mesh2d(vine_mesh.clone()),
            MeshMaterial2d(
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.12, 0.46, 0.24))),
            ),
            Transform::from_xyz(vx, 395.0, -2.2),
            layer.clone(),
        ));
    }

    // 7. Colorful scarlet & turquoise macaw parrots gliding across the canopy.
    let parrot_mesh = meshes.add(build_svg_polygon_mesh(
        "M -22 2 Q -10 16 0 4 Q 10 16 22 2 Q 10 6 0 -2 Q -10 6 -22 2 Z",
        6,
    ));
    let parrots = [
        (-420.0, 215.0, 48.0, 0.0, Color::srgb(0.92, 0.24, 0.18)),
        (160.0, 255.0, 40.0, 2.2, Color::srgb(0.14, 0.72, 0.76)),
        (-120.0, 185.0, 52.0, 4.1, Color::srgb(0.98, 0.74, 0.16)),
    ];
    for (x, y, speed, phase, col) in parrots {
        commands.spawn((
            SceneRoot,
            MayaParrot {
                base_y: y,
                speed,
                phase,
            },
            Mesh2d(parrot_mesh.clone()),
            MeshMaterial2d(color_mats.add(ColorMaterial::from_color(col))),
            Transform::from_xyz(x, y, -3.6),
            layer.clone(),
        ));
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_maya_sky_and_celestials(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    ambient: Res<MayaAmbientTimer>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    sky_q: Query<&MeshMaterial2d<DiurnalSkyMaterial>, With<MayaSkyBackdrop>>,
    mut sun_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<MayaSunDisc>,
            Without<MayaSunCorona>,
            Without<MayaMoonCrescent>,
        ),
    >,
    mut corona_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<MayaSunCorona>,
            Without<MayaSunDisc>,
            Without<MayaMoonCrescent>,
        ),
    >,
    mut moon_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<MayaMoonCrescent>,
            Without<MayaSunDisc>,
            Without<MayaSunCorona>,
        ),
    >,
) {
    if active_scene.current.as_str() != MAYA_JUNGLE_SCENE_ID {
        return;
    }

    let d = &clock.diurnal;
    let elapsed = time.elapsed_secs();

    if let Ok(mat_h) = sky_q.single()
        && let Some(mut mat) = sky_mats.get_mut(&mat_h.0)
    {
        mat.data = MAYA_JUNGLE_SKY_PALETTE.evaluate_uniform(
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
        tr.scale = Vec3::splat(0.95 + 0.12 * (1.0 - d.sun.elevation.max(0.0)));
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let c = blend_phase_color(
                d.weights,
                [1.0, 0.86, 0.46],
                [1.0, 0.96, 0.68],
                [1.0, 0.56, 0.30],
                [1.0, 0.60, 0.30],
            )
            .to_srgba();
            mat.color = Color::srgba(c.red, c.green, c.blue, sun_vis);
        }
    }
    if let Ok((mut tr, mat_h)) = corona_q.single_mut() {
        tr.translation.x = sun_pos.x;
        tr.translation.y = sun_pos.y;
        tr.rotation = Quat::from_rotation_z(elapsed * 0.22);
        let pulse = 1.0 + 0.08 * (elapsed * 2.4).sin() + 0.20 * ambient.celebration_aura;
        tr.scale = Vec3::splat(pulse);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(
                1.0,
                0.84,
                0.32,
                sun_vis * (0.36 + 0.30 * ambient.celebration_aura),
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
            mat.color = Color::srgba(0.95, 0.97, 0.86, moon_vis);
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_maya_scenery_and_lighting(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    canopy_q: Query<(&MayaCanopyLayer, &MeshMaterial2d<ColorMaterial>)>,
    stone_q: Query<(&MayaStoneElement, &MeshMaterial2d<ColorMaterial>)>,
    mut foliage_q: Query<(&MayaSwayingFoliage, &mut Transform), Without<MayaParrot>>,
    mut parrot_q: Query<(&MayaParrot, &mut Transform), Without<MayaSwayingFoliage>>,
    mut flame_q: Query<
        (
            &MayaTempleFlame,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<MayaSwayingFoliage>,
            Without<MayaParrot>,
            Without<MayaTempleGlow>,
        ),
    >,
    mut glow_q: Query<
        (
            &MayaTempleGlow,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<MayaSwayingFoliage>,
            Without<MayaParrot>,
            Without<MayaTempleFlame>,
        ),
    >,
) {
    if active_scene.current.as_str() != MAYA_JUNGLE_SCENE_ID {
        return;
    }

    let w = clock.diurnal.weights;
    let dt = time.delta_secs();
    let elapsed = time.elapsed_secs();
    let night_factor = (1.0 - clock.diurnal.daylight_factor).clamp(0.0, 1.0);

    for (layer, mat_h) in &canopy_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = match layer.0 {
                0 => blend_phase_color(
                    w,
                    [0.22, 0.44, 0.38],
                    [0.16, 0.48, 0.36],
                    [0.24, 0.24, 0.32],
                    [0.05, 0.14, 0.16],
                ),
                1 => blend_phase_color(
                    w,
                    [0.18, 0.42, 0.28],
                    [0.12, 0.44, 0.26],
                    [0.18, 0.22, 0.22],
                    [0.04, 0.12, 0.12],
                ),
                _ => blend_phase_color(
                    w,
                    [0.14, 0.34, 0.20],
                    [0.10, 0.38, 0.20],
                    [0.14, 0.18, 0.16],
                    [0.03, 0.10, 0.09],
                ),
            };
        }
    }

    for (stone, mat_h) in &stone_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = if stone.is_accent {
                blend_phase_color(
                    w,
                    [0.54, 0.48, 0.38],
                    [0.52, 0.50, 0.40],
                    [0.46, 0.32, 0.32],
                    [0.14, 0.18, 0.22],
                )
            } else {
                blend_phase_color(
                    w,
                    [0.82, 0.72, 0.56],
                    [0.78, 0.74, 0.60],
                    [0.68, 0.46, 0.40],
                    [0.22, 0.26, 0.32],
                )
            };
        }
    }

    for (fol, mut tr) in &mut foliage_q {
        let sway = (elapsed * 1.45 + fol.sway_phase).sin() * fol.sway_amp;
        tr.rotation = Quat::from_rotation_z(fol.base_angle + sway);
    }

    for (parrot, mut tr) in &mut parrot_q {
        tr.translation.x += parrot.speed * dt;
        if tr.translation.x > 660.0 {
            tr.translation.x = -660.0;
        }
        tr.translation.y = parrot.base_y + (elapsed * 2.2 + parrot.phase).sin() * 14.0;
        let flap = 0.75 + 0.35 * (elapsed * 7.5 + parrot.phase).sin();
        tr.scale = Vec3::new(1.0, flap, 1.0);
    }

    let torch_vis = ((night_factor - 0.18) / 0.50).clamp(0.0, 1.0);
    for (flame, mut tr, mat_h) in &mut flame_q {
        let flick = 0.85 + 0.25 * (elapsed * 13.0 + flame.phase).sin();
        tr.scale = Vec3::new(0.95, flick, 1.0);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(1.0, 0.78, 0.22, torch_vis);
        }
    }
    for (glow, mut tr, mat_h) in &mut glow_q {
        let pulse = 0.92 + 0.16 * (elapsed * 9.0 + glow.phase).sin();
        tr.scale = Vec3::splat(pulse);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(1.0, 0.58, 0.18, torch_vis * 0.42);
        }
    }
}

fn emit_maya_particles_and_feedback(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    loop_state: Res<GameLoopState>,
    time: Res<Time>,
    mut ambient: ResMut<MayaAmbientTimer>,
    mut answers: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    if active_scene.current.as_str() != MAYA_JUNGLE_SCENE_ID {
        return;
    }

    let dt = time.delta_secs();
    let target_aura = if loop_state.phase == GameLoopPhase::Celebrating {
        1.0
    } else {
        0.0
    };
    ambient.celebration_aura += (target_aura - ambient.celebration_aura) * (dt * 4.0).min(1.0);

    // Ambient rainforest fireflies at dusk/night or sunlit floating petals by day.
    if clock.diurnal.daylight_factor < 0.48 {
        ambient.firefly_timer += dt;
        if ambient.firefly_timer >= 0.34 {
            ambient.firefly_timer = 0.0;
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(0.0, -140.0),
                spread: Vec2::new(480.0, 160.0),
                count: 2,
                shape: ParticleShape::Circle,
                colors: vec![
                    Color::srgba(0.68, 1.0, 0.44, 0.85),
                    Color::srgba(1.0, 0.92, 0.42, 0.80),
                ],
                speed_min: 10.0,
                speed_max: 26.0,
                angle_min_rad: 0.2,
                angle_max_rad: PI - 0.2,
                gravity: Vec2::new(0.0, 4.0),
                lifetime_min: 1.6,
                lifetime_max: 2.8,
                start_scale: 0.45,
                end_scale: 0.12,
                z_depth: 1.8,
            });
        }
    } else {
        ambient.petal_timer += dt;
        if ambient.petal_timer >= 0.48 {
            ambient.petal_timer = 0.0;
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(-460.0, 180.0),
                spread: Vec2::new(120.0, 140.0),
                count: 1,
                shape: ParticleShape::Diamond,
                colors: vec![
                    Color::srgba(0.32, 0.86, 0.48, 0.70),
                    Color::srgba(0.98, 0.82, 0.34, 0.65),
                ],
                speed_min: 22.0,
                speed_max: 44.0,
                angle_min_rad: -0.45,
                angle_max_rad: 0.10,
                gravity: Vec2::new(8.0, -14.0),
                lifetime_min: 2.2,
                lifetime_max: 3.4,
                start_scale: 0.65,
                end_scale: 0.35,
                z_depth: 1.6,
            });
        }
    }

    for ev in answers.read() {
        if ev.evaluation.is_correct {
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(0.0, 0.0),
                spread: Vec2::new(42.0, 42.0),
                count: 42,
                shape: ParticleShape::Star,
                colors: vec![
                    Color::srgb(1.0, 0.84, 0.20),
                    Color::srgb(0.18, 0.88, 0.64),
                    Color::srgb(0.98, 0.42, 0.26),
                    Color::srgb(0.98, 0.96, 0.72),
                ],
                speed_min: 120.0,
                speed_max: 320.0,
                angle_min_rad: 0.0,
                angle_max_rad: TAU,
                gravity: Vec2::new(0.0, -175.0),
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
                    Color::srgba(0.56, 0.78, 0.94, 0.78),
                    Color::srgba(0.68, 0.88, 0.86, 0.72),
                ],
                speed_min: 40.0,
                speed_max: 85.0,
                angle_min_rad: -PI * 0.62,
                angle_max_rad: -PI * 0.38,
                gravity: Vec2::new(0.0, -110.0),
                lifetime_min: 0.9,
                lifetime_max: 1.5,
                start_scale: 0.65,
                end_scale: 0.25,
                z_depth: 2.2,
            });
        }
    }
}
