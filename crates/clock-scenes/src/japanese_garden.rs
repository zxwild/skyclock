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

pub const JAPANESE_GARDEN_SCENE_ID: &str = "japanese_garden";

const SKY_W: f32 = 2400.0;
const SKY_H: f32 = 1080.0;
const ARC_RX: f32 = 345.0;
const ARC_RY: f32 = 286.0;
const HORIZON_Y: f32 = 28.0;

pub const JAPANESE_GARDEN_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.42, 0.52, 0.78],
    zenith_day: [0.22, 0.56, 0.86],
    zenith_evening: [0.34, 0.18, 0.44],
    zenith_night: [0.04, 0.06, 0.18],
    horizon_morning: [1.00, 0.80, 0.82],
    horizon_day: [0.84, 0.94, 0.98],
    horizon_evening: [0.98, 0.52, 0.46],
    horizon_night: [0.10, 0.14, 0.30],
    sun_glow_morning: [1.0, 0.84, 0.72],
    sun_glow_day: [1.0, 0.96, 0.80],
    sun_glow_evening: [1.0, 0.50, 0.38],
    star_intensity: 0.95,
    heat_shimmer: 0.04,
    cloud_density: 0.36,
};

/// Minimalist natural wood bezel with warm rice-paper face and dark ink-brushstroke hands!
pub fn japanese_garden_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.56, 0.38, 0.24),
        bezel_metallic: 0.12,
        face_color: Color::srgb(0.98, 0.96, 0.90),
        inner_ring_color: Color::srgb(0.88, 0.83, 0.74),
        major_tick_color: Color::srgb(0.14, 0.12, 0.12),
        minor_tick_color: Color::srgb(0.52, 0.48, 0.44),
        hour_numeral_color: Color::srgb(0.14, 0.12, 0.12),
        minute_numeral_color: Color::srgb(0.96, 0.92, 0.84),
        hour_hand_color: Color::srgb(0.12, 0.10, 0.11),
        minute_hand_color: Color::srgb(0.20, 0.18, 0.20),
        second_hand_color: Color::srgb(0.84, 0.22, 0.26),
        hour_hand_hint_color: Color::srgb(0.78, 0.22, 0.26),
        minute_hand_hint_color: Color::srgb(0.16, 0.46, 0.54),
        second_hand_hint_color: Color::srgb(0.24, 0.58, 0.34),
        center_cap_color: Color::srgb(0.82, 0.26, 0.28),
        hour_sector_color: Color::srgba(0.98, 0.68, 0.74, 0.36),
        minute_arc_color: Color::srgba(0.22, 0.56, 0.64, 0.36),
        spin_glint_color: Color::srgba(1.0, 0.82, 0.88, 0.82),
    }
}

/// World 7: Japanese Garden & Koi Pond.
pub struct JapaneseGardenScenePlugin;

impl ClockScenePlugin for JapaneseGardenScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(JAPANESE_GARDEN_SCENE_ID),
            title_i18n_key: "scene-japanese_garden-title".to_string(),
            description_i18n_key: "scene-japanese_garden-desc".to_string(),
            music_profile_id: "japanese_garden".to_string(),
            accent_rgb: [0.94, 0.58, 0.70],
        }
    }

    fn build_scene(&self, app: &mut App) {
        app.init_resource::<GardenAmbientState>()
            .add_systems(
                Update,
                (
                    spawn_japanese_garden_scene,
                    animate_garden_sky_and_celestials,
                    animate_garden_pond_and_lanterns,
                ),
            )
            .add_systems(
                PostUpdate,
                emit_garden_particles_and_feedback.before(crate::particles::ParticleSpawnSet),
            );
    }
}

#[derive(Resource, Default)]
struct GardenAmbientState {
    petal_timer: f32,
    celebration_aura: f32,
}

#[derive(Component)]
struct GardenSkyBackdrop;

#[derive(Component)]
struct GardenSunDisc;

#[derive(Component)]
struct GardenSunCorona;

#[derive(Component)]
struct GardenMoonCrescent;

#[derive(Component)]
struct FujiMountain;

#[derive(Component)]
struct KoiPondWater;

#[derive(Component)]
struct KoiFish {
    base_y: f32,
    speed: f32,
    direction: f32,
    phase: f32,
}

#[derive(Component)]
struct PondRipple {
    phase: f32,
}

#[derive(Component)]
struct WillowBranch {
    base_angle: f32,
    phase: f32,
}

#[derive(Component)]
struct StoneLanternGlow {
    phase: f32,
}

#[derive(Component)]
struct LanternPondReflection {
    phase: f32,
}

#[allow(clippy::too_many_arguments)]
fn spawn_japanese_garden_scene(
    mut commands: Commands,
    mut spawn_events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
    mut state: ResMut<GardenAmbientState>,
) {
    let should_spawn = spawn_events
        .read()
        .any(|ev| ev.0.as_str() == JAPANESE_GARDEN_SCENE_ID);
    if !should_spawn {
        return;
    }

    *theme = japanese_garden_clock_theme();
    *extras = ClockVisualExtras {
        hand_style: ClockHandStyle::Brushstroke,
        ..default()
    };
    *state = GardenAmbientState::default();
    let layer = RenderLayers::layer(SCENE_2D_LAYER);

    // 1. WGSL diurnal sky.
    let sky_mat = sky_mats.add(DiurnalSkyMaterial::default());
    commands.spawn((
        SceneRoot,
        GardenSkyBackdrop,
        Mesh2d(meshes.add(Rectangle::new(SKY_W, SKY_H))),
        MeshMaterial2d(sky_mat),
        Transform::from_xyz(0.0, 0.0, -10.0),
        layer.clone(),
    ));

    // 2. Sun, corona, and crescent Moon.
    commands.spawn((
        SceneRoot,
        GardenSunCorona,
        Mesh2d(meshes.add(build_star_mesh(12, 66.0, 44.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
            1.0, 0.84, 0.64, 0.40,
        )))),
        Transform::from_xyz(0.0, 240.0, -8.5),
        layer.clone(),
    ));
    commands.spawn((
        SceneRoot,
        GardenSunDisc,
        Mesh2d(meshes.add(Circle::new(42.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.94, 0.78)))),
        Transform::from_xyz(0.0, 240.0, -8.0),
        layer.clone(),
    ));
    let moon_svg = "M 10 -34 C -16 -34 -32 -16 -32 0 C -32 16 -16 34 10 34 \
                    C -6 26 -14 14 -14 0 C -14 -14 -6 -26 10 -34 Z";
    commands.spawn((
        SceneRoot,
        GardenMoonCrescent,
        Mesh2d(meshes.add(build_svg_polygon_mesh(moon_svg, 12))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.97, 0.98, 0.92)))),
        Transform::from_xyz(0.0, -240.0, -8.0),
        layer.clone(),
    ));

    // 3. Backlit Mount Fuji silhouette on the distant left-center horizon!
    commands.spawn((
        SceneRoot,
        FujiMountain,
        Mesh2d(meshes.add(build_svg_polygon_mesh(
            "M -360 0 Q -140 85 -46 215 L 46 215 Q 140 85 360 0 Z",
            10,
        ))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.34, 0.42, 0.60)))),
        Transform::from_xyz(-280.0, -205.0, -6.6),
        layer.clone(),
    ));
    // Snow crown of Mount Fuji
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(build_svg_polygon_mesh(
            "M -92 152 L -46 215 L 46 215 L 92 152 L 48 166 L 0 148 L -48 166 Z",
            4,
        ))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.96, 0.97, 1.0)))),
        Transform::from_xyz(-280.0, -205.0, -6.4),
        layer.clone(),
    ));

    // 4. Multi-tiered Japanese Pagoda silhouette on right headland (x = 425).
    let px = 425.0;
    let py = -210.0;
    for tier in 0..4 {
        let ty = py + tier as f32 * 44.0;
        let wall_w = 64.0 - tier as f32 * 10.0;
        let roof_w = 104.0 - tier as f32 * 16.0;
        let half_r = roof_w * 0.5;
        let neg_r = -half_r;
        commands.spawn((
            SceneRoot,
            Mesh2d(meshes.add(Rectangle::new(wall_w, 28.0))),
            MeshMaterial2d(
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.76, 0.22, 0.20))),
            ),
            Transform::from_xyz(px, ty + 14.0, -5.2),
            layer.clone(),
        ));
        let roof_svg = format!(
            "M {neg_r} 0 Q 0 10 {half_r} 0 L {} 20 L {} 20 Z",
            half_r * 0.68,
            -half_r * 0.68
        );
        commands.spawn((
            SceneRoot,
            Mesh2d(meshes.add(build_svg_polygon_mesh(&roof_svg, 6))),
            MeshMaterial2d(
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.18, 0.20, 0.26))),
            ),
            Transform::from_xyz(px, ty + 26.0, -5.1),
            layer.clone(),
        ));
    }
    // Pagoda golden spire finial
    commands.spawn((
        SceneRoot,
        Mesh2d(meshes.add(Rectangle::new(5.0, 36.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.92, 0.74, 0.28)))),
        Transform::from_xyz(px, py + 196.0, -5.0),
        layer.clone(),
    ));

    // 5. Serene Koi Pond across the lower third + swimming orange-white Koi & expanding water ripples!
    commands.spawn((
        SceneRoot,
        KoiPondWater,
        Mesh2d(meshes.add(Rectangle::new(SKY_W, 240.0))),
        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgb(0.16, 0.44, 0.56)))),
        Transform::from_xyz(0.0, -320.0, -4.6),
        layer.clone(),
    ));

    let koi_mesh = meshes.add(build_svg_polygon_mesh(
        "M 24 0 Q 10 11 -10 7 L -24 14 L -18 0 L -24 -14 L -10 -7 Q 10 -11 24 0 Z",
        6,
    ));
    for &(kx, ky, spd, dir, ph, col) in &[
        (
            -280.0_f32,
            -265.0_f32,
            34.0_f32,
            1.0_f32,
            0.0_f32,
            Color::srgb(0.98, 0.42, 0.16),
        ),
        (
            190.0,
            -305.0,
            28.0,
            -1.0,
            1.8,
            Color::srgb(0.98, 0.94, 0.90),
        ),
        (-80.0, -325.0, 38.0, 1.0, 3.6, Color::srgb(0.96, 0.28, 0.18)),
    ] {
        commands.spawn((
            SceneRoot,
            KoiFish {
                base_y: ky,
                speed: spd,
                direction: dir,
                phase: ph,
            },
            Mesh2d(koi_mesh.clone()),
            MeshMaterial2d(color_mats.add(ColorMaterial::from_color(col))),
            Transform::from_xyz(kx, ky, -4.0).with_scale(Vec3::new(dir, 1.0, 1.0)),
            layer.clone(),
        ));
    }

    // Concentric expanding ripples on the koi pond surface.
    for (idx, &(rx, ry)) in [(-220.0_f32, -270.0_f32), (160.0, -302.0), (-40.0, -318.0)]
        .iter()
        .enumerate()
    {
        commands.spawn((
            SceneRoot,
            PondRipple {
                phase: idx as f32 * 2.1,
            },
            Mesh2d(meshes.add(Ellipse::new(36.0, 10.0))),
            MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                0.86, 0.96, 1.0, 0.26,
            )))),
            Transform::from_xyz(rx, ry, -4.2),
            layer.clone(),
        ));
    }

    // 6. Stone Toro garden lanterns on left & right banks with reflections in the pond!
    for (idx, lx) in [-365.0_f32, 355.0_f32].iter().enumerate() {
        let ly = -212.0;
        // Stone pedestal & lantern house
        commands.spawn((
            SceneRoot,
            Mesh2d(meshes.add(Rectangle::new(16.0, 44.0))),
            MeshMaterial2d(
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.56, 0.56, 0.54))),
            ),
            Transform::from_xyz(*lx, ly + 22.0, -3.6),
            layer.clone(),
        ));
        commands.spawn((
            SceneRoot,
            Mesh2d(meshes.add(build_svg_polygon_mesh("M -26 0 L 0 18 L 26 0 Z", 2))),
            MeshMaterial2d(
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.48, 0.48, 0.46))),
            ),
            Transform::from_xyz(*lx, ly + 56.0, -3.4),
            layer.clone(),
        ));
        // Warm glowing lantern light (activates at dusk/night)
        commands.spawn((
            SceneRoot,
            StoneLanternGlow {
                phase: idx as f32 * 1.6,
            },
            Mesh2d(meshes.add(Circle::new(28.0))),
            MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                1.0, 0.78, 0.30, 0.0,
            )))),
            Transform::from_xyz(*lx, ly + 46.0, -3.5),
            layer.clone(),
        ));
        // Shimmering reflection in the koi pond directly below the lantern!
        commands.spawn((
            SceneRoot,
            LanternPondReflection {
                phase: idx as f32 * 1.6,
            },
            Mesh2d(meshes.add(Ellipse::new(26.0, 9.0))),
            MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                1.0, 0.80, 0.34, 0.0,
            )))),
            Transform::from_xyz(*lx, -252.0, -3.9),
            layer.clone(),
        ));
    }

    // 7. Blossoming pink sakura clusters & gentle swaying willow branches framing upper corners.
    let willow_mesh = meshes.add(build_svg_polygon_mesh(
        "M -3 0 Q 8 -75 -4 -155 Q 6 -210 -2 -255 L 4 -255 Q 12 -210 2 -155 Q 14 -75 3 0 Z",
        8,
    ));
    for &(wx, ph) in &[
        (-510.0_f32, 0.2_f32),
        (-450.0, 1.5),
        (465.0, 2.4),
        (520.0, 0.9),
    ] {
        commands.spawn((
            SceneRoot,
            WillowBranch {
                base_angle: 0.0,
                phase: ph,
            },
            Mesh2d(willow_mesh.clone()),
            MeshMaterial2d(
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.28, 0.56, 0.32))),
            ),
            Transform::from_xyz(wx, 395.0, -2.8),
            layer.clone(),
        ));
    }

    // Pink cherry-blossom clouds on far left/right upper framing.
    for &(sx, sy, r, col) in &[
        (
            -485.0_f32,
            245.0_f32,
            74.0_f32,
            Color::srgba(1.0, 0.76, 0.84, 0.92),
        ),
        (-420.0, 285.0, 58.0, Color::srgba(1.0, 0.84, 0.90, 0.90)),
        (490.0, 255.0, 70.0, Color::srgba(1.0, 0.76, 0.84, 0.92)),
        (430.0, 290.0, 54.0, Color::srgba(1.0, 0.86, 0.92, 0.90)),
    ] {
        commands.spawn((
            SceneRoot,
            Mesh2d(meshes.add(Circle::new(r))),
            MeshMaterial2d(color_mats.add(ColorMaterial::from_color(col))),
            Transform::from_xyz(sx, sy, -3.0),
            layer.clone(),
        ));
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_garden_sky_and_celestials(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    state: Res<GardenAmbientState>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    sky_q: Query<&MeshMaterial2d<DiurnalSkyMaterial>, With<GardenSkyBackdrop>>,
    mut sun_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<GardenSunDisc>,
            Without<GardenSunCorona>,
            Without<GardenMoonCrescent>,
        ),
    >,
    mut corona_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<GardenSunCorona>,
            Without<GardenSunDisc>,
            Without<GardenMoonCrescent>,
        ),
    >,
    mut moon_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<GardenMoonCrescent>,
            Without<GardenSunDisc>,
            Without<GardenSunCorona>,
        ),
    >,
) {
    if active_scene.current.as_str() != JAPANESE_GARDEN_SCENE_ID {
        return;
    }

    let d = &clock.diurnal;
    let elapsed = time.elapsed_secs();

    if let Ok(mat_h) = sky_q.single()
        && let Some(mut mat) = sky_mats.get_mut(&mat_h.0)
    {
        mat.data = JAPANESE_GARDEN_SKY_PALETTE.evaluate_uniform(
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
            mat.color = Color::srgba(1.0, 0.92, 0.78, sun_vis);
        }
    }
    if let Ok((mut tr, mat_h)) = corona_q.single_mut() {
        tr.translation.x = sun_pos.x;
        tr.translation.y = sun_pos.y;
        tr.rotation = Quat::from_rotation_z(elapsed * 0.18);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(
                1.0,
                0.84,
                0.66,
                sun_vis * (0.36 + 0.28 * state.celebration_aura),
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
            mat.color = Color::srgba(0.97, 0.98, 0.92, moon_vis);
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_garden_pond_and_lanterns(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    fuji_q: Query<&MeshMaterial2d<ColorMaterial>, With<FujiMountain>>,
    pond_q: Query<&MeshMaterial2d<ColorMaterial>, (With<KoiPondWater>, Without<FujiMountain>)>,
    mut koi_q: Query<(&mut KoiFish, &mut Transform), (Without<PondRipple>, Without<WillowBranch>)>,
    mut ripple_q: Query<
        (&PondRipple, &mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            Without<KoiFish>,
            Without<WillowBranch>,
            Without<FujiMountain>,
            Without<KoiPondWater>,
        ),
    >,
    mut willow_q: Query<(&WillowBranch, &mut Transform), (Without<KoiFish>, Without<PondRipple>)>,
    lantern_q: Query<
        (&StoneLanternGlow, &MeshMaterial2d<ColorMaterial>),
        (
            Without<FujiMountain>,
            Without<KoiPondWater>,
            Without<PondRipple>,
        ),
    >,
    refl_q: Query<
        (&LanternPondReflection, &MeshMaterial2d<ColorMaterial>),
        (
            Without<FujiMountain>,
            Without<KoiPondWater>,
            Without<PondRipple>,
            Without<StoneLanternGlow>,
        ),
    >,
) {
    if active_scene.current.as_str() != JAPANESE_GARDEN_SCENE_ID {
        return;
    }

    let dt = time.delta_secs();
    let elapsed = time.elapsed_secs();
    let w = clock.diurnal.weights;
    let night_factor = (1.0 - clock.diurnal.daylight_factor).clamp(0.0, 1.0);

    if let Ok(mat_h) = fuji_q.single()
        && let Some(mut mat) = color_mats.get_mut(&mat_h.0)
    {
        mat.color = blend_phase_color(
            w,
            [0.46, 0.44, 0.62],
            [0.34, 0.46, 0.68],
            [0.32, 0.22, 0.42],
            [0.10, 0.14, 0.26],
        );
    }
    if let Ok(mat_h) = pond_q.single()
        && let Some(mut mat) = color_mats.get_mut(&mat_h.0)
    {
        mat.color = blend_phase_color(
            w,
            [0.24, 0.48, 0.60],
            [0.14, 0.46, 0.58],
            [0.28, 0.26, 0.44],
            [0.06, 0.12, 0.24],
        );
    }

    for (mut koi, mut tr) in &mut koi_q {
        tr.translation.x += koi.speed * koi.direction * dt;
        if tr.translation.x > 460.0 {
            koi.direction = -1.0;
        } else if tr.translation.x < -460.0 {
            koi.direction = 1.0;
        }
        tr.translation.y = koi.base_y + (elapsed * 1.4 + koi.phase).sin() * 8.0;
        tr.scale = Vec3::new(koi.direction, 1.0, 1.0);
    }

    for (rip, mut tr, mat_h) in &mut ripple_q {
        let cycle = ((elapsed * 0.45 + rip.phase) % 1.0).clamp(0.0, 1.0);
        tr.scale = Vec3::splat(0.45 + cycle * 1.35);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(0.88, 0.96, 1.0, (1.0 - cycle) * 0.28);
        }
    }

    for (wil, mut tr) in &mut willow_q {
        tr.rotation =
            Quat::from_rotation_z(wil.base_angle + (elapsed * 1.2 + wil.phase).sin() * 0.05);
    }

    let dusk_glow = ((night_factor - 0.14) / 0.46).clamp(0.0, 1.0);
    for (lan, mat_h) in &lantern_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let flick = 0.88 + 0.12 * (elapsed * 7.0 + lan.phase).sin();
            mat.color = Color::srgba(1.0, 0.78, 0.28, dusk_glow * 0.58 * flick);
        }
    }
    for (refl, mat_h) in &refl_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let sh = 0.82 + 0.18 * (elapsed * 4.2 + refl.phase).sin();
            mat.color = Color::srgba(1.0, 0.80, 0.34, dusk_glow * 0.40 * sh);
        }
    }
}

fn emit_garden_particles_and_feedback(
    active_scene: Res<ActiveScene>,
    loop_state: Res<GameLoopState>,
    time: Res<Time>,
    mut state: ResMut<GardenAmbientState>,
    mut answers: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    if active_scene.current.as_str() != JAPANESE_GARDEN_SCENE_ID {
        return;
    }

    let dt = time.delta_secs();
    let target_aura = if loop_state.phase == GameLoopPhase::Celebrating {
        1.0
    } else {
        0.0
    };
    state.celebration_aura += (target_aura - state.celebration_aura) * (dt * 4.0).min(1.0);

    // Gentle drifting pink sakura petals swirling across the garden.
    state.petal_timer += dt;
    if state.petal_timer >= 0.28 {
        state.petal_timer = 0.0;
        bursts.write(ParticleBurstMessage {
            origin: Vec2::new(-420.0, 310.0),
            spread: Vec2::new(260.0, 40.0),
            count: 2,
            shape: ParticleShape::Diamond,
            colors: vec![
                Color::srgba(1.0, 0.76, 0.86, 0.86),
                Color::srgba(1.0, 0.88, 0.94, 0.80),
            ],
            speed_min: 28.0,
            speed_max: 58.0,
            angle_min_rad: -0.65,
            angle_max_rad: -0.15,
            gravity: Vec2::new(14.0, -14.0),
            lifetime_min: 3.4,
            lifetime_max: 5.2,
            start_scale: 0.62,
            end_scale: 0.32,
            z_depth: 1.8,
        });
    }

    for ev in answers.read() {
        if ev.evaluation.is_correct {
            // Whirlwind of pink sakura petals + rising glowing paper lanterns!
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(0.0, 0.0),
                spread: Vec2::new(50.0, 50.0),
                count: 34,
                shape: ParticleShape::Diamond,
                colors: vec![
                    Color::srgb(1.0, 0.72, 0.84),
                    Color::srgb(1.0, 0.88, 0.94),
                    Color::srgb(1.0, 0.86, 0.42),
                ],
                speed_min: 110.0,
                speed_max: 290.0,
                angle_min_rad: 0.0,
                angle_max_rad: TAU,
                gravity: Vec2::new(18.0, -90.0),
                lifetime_min: 1.2,
                lifetime_max: 2.2,
                start_scale: 1.15,
                end_scale: 0.25,
                z_depth: 2.5,
            });
            // Rising glowing floating paper lanterns
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(0.0, -210.0),
                spread: Vec2::new(380.0, 20.0),
                count: 10,
                shape: ParticleShape::Circle,
                colors: vec![
                    Color::srgba(1.0, 0.80, 0.34, 0.92),
                    Color::srgba(1.0, 0.64, 0.28, 0.88),
                ],
                speed_min: 55.0,
                speed_max: 110.0,
                angle_min_rad: PI * 0.42,
                angle_max_rad: PI * 0.58,
                gravity: Vec2::new(0.0, 14.0),
                lifetime_min: 2.0,
                lifetime_max: 3.2,
                start_scale: 1.35,
                end_scale: 0.75,
                z_depth: 2.4,
            });
        } else {
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(0.0, 130.0),
                spread: Vec2::new(180.0, 20.0),
                count: 12,
                shape: ParticleShape::Diamond,
                colors: vec![Color::srgba(0.96, 0.76, 0.82, 0.70)],
                speed_min: 25.0,
                speed_max: 55.0,
                angle_min_rad: -PI * 0.65,
                angle_max_rad: -PI * 0.35,
                gravity: Vec2::new(8.0, -45.0),
                lifetime_min: 1.2,
                lifetime_max: 2.0,
                start_scale: 0.65,
                end_scale: 0.25,
                z_depth: 2.1,
            });
        }
    }
}
