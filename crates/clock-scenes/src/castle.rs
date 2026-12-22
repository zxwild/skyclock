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

use crate::castle_shaders::{
    CastleRoofMaterial, CastleRoofUniform, CastleStoneMaterial, CastleStoneUniform,
    CastleWaterMaterial, CastleWaterUniform,
};
use crate::desert_shaders::DesertMoonMaterial;
use crate::particles::{ParticleBurstMessage, ParticleShape, ParticleSpawnSet};
use crate::sky_shader::{DiurnalSkyMaterial, DiurnalSkyPalette, blend_phase_color};
use crate::svg_geometry::{build_horizon_ribbon_mesh, build_star_mesh, build_svg_polygon_mesh};

pub const CASTLE_SCENE_ID: &str = "castle";

const SKY_W: f32 = 2400.0;
const SKY_H: f32 = 1080.0;
const ARC_RX: f32 = 345.0;
const ARC_RY: f32 = 286.0;
const HORIZON_Y: f32 = 28.0;

/// Diurnal WGSL sky palette tailored for the Medieval Castle highlands.
pub const CASTLE_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.34, 0.44, 0.74],
    zenith_day: [0.18, 0.48, 0.84],
    zenith_evening: [0.24, 0.16, 0.44],
    zenith_night: [0.03, 0.05, 0.14],
    horizon_morning: [0.96, 0.76, 0.68],
    horizon_day: [0.68, 0.86, 0.98],
    horizon_evening: [0.88, 0.38, 0.36],
    horizon_night: [0.09, 0.12, 0.25],
    sun_glow_morning: [1.0, 0.80, 0.56],
    sun_glow_day: [1.0, 0.94, 0.74],
    sun_glow_evening: [0.98, 0.48, 0.34],
    star_intensity: 1.15,
    heat_shimmer: 0.0,
    cloud_density: 0.68,
};

/// Stylized wrought-pewter, royal-gold & warm-vellum clock theme paired with Medieval Castle.
pub fn castle_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.46, 0.50, 0.58),
        bezel_metallic: 0.78,
        face_color: Color::srgb(0.97, 0.95, 0.90),
        inner_ring_color: Color::srgb(0.84, 0.78, 0.66),
        major_tick_color: Color::srgb(0.14, 0.16, 0.28),
        minor_tick_color: Color::srgb(0.42, 0.45, 0.54),
        hour_numeral_color: Color::srgb(0.12, 0.15, 0.28),
        minute_numeral_color: Color::srgb(0.96, 0.97, 1.0),
        hour_hand_color: Color::srgb(0.16, 0.18, 0.28),
        minute_hand_color: Color::srgb(0.14, 0.34, 0.68),
        second_hand_color: Color::srgb(0.78, 0.16, 0.22),
        hour_hand_hint_color: Color::srgb(0.82, 0.20, 0.24),
        minute_hand_hint_color: Color::srgb(0.16, 0.44, 0.84),
        second_hand_hint_color: Color::srgb(0.18, 0.64, 0.40),
        center_cap_color: Color::srgb(0.92, 0.74, 0.30),
        hour_sector_color: Color::srgba(0.96, 0.76, 0.26, 0.32),
        minute_arc_color: Color::srgba(0.20, 0.48, 0.86, 0.38),
        spin_glint_color: Color::srgba(0.94, 0.90, 0.72, 0.82),
    }
}

/// Scene 2: Overhauled Medieval Castle plugin with layered ashlar stone masonry WGSL shader,
/// scalloped slate turret roofs, reflective moat water, cratered crescent moon, royal lanterns,
/// waving heraldic banners, flickering braziers, soaring falcons, and royal firework celebrations.
pub struct CastleScenePlugin;

impl ClockScenePlugin for CastleScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(CASTLE_SCENE_ID),
            title_i18n_key: "scene-castle-title".to_string(),
            description_i18n_key: "scene-castle-desc".to_string(),
            music_profile_id: "castle".to_string(),
            accent_rgb: [0.42, 0.48, 0.76],
        }
    }

    fn build_scene(&self, app: &mut App) {
        app.init_resource::<CastleState>()
            .init_resource::<Assets<DesertMoonMaterial>>()
            .init_resource::<Assets<CastleStoneMaterial>>()
            .init_resource::<Assets<CastleRoofMaterial>>()
            .init_resource::<Assets<CastleWaterMaterial>>()
            .add_systems(
                Update,
                (
                    spawn_castle_scene,
                    animate_castle_sky_and_celestials,
                    animate_castle_shaders,
                    animate_castle_life_and_torches,
                ),
            )
            .add_systems(
                PostUpdate,
                emit_castle_particles_and_feedback.before(ParticleSpawnSet),
            );
    }
}

#[derive(Resource, Default)]
struct CastleState {
    pollen_timer: f32,
    ember_timer: f32,
    firefly_timer: f32,
    celebration_aura: f32,
    wrong_dim: f32,
}

#[derive(Component)]
struct CastleSkyBackdrop;

#[derive(Component)]
struct CastleSunDisc;

#[derive(Component)]
struct CastleSunCorona;

#[derive(Component)]
struct CastleSunHalo;

#[derive(Component)]
struct CastleMoonCrescent;

#[derive(Component)]
struct HighlandRidge(u8);

#[derive(Component)]
struct DistantWatchtower;

#[derive(Component)]
struct CastleStoneLayer {
    depth_bias: f32,
    block_x: f32,
    block_y: f32,
    moss_height: f32,
    receives_torch: f32,
}

#[derive(Component)]
struct CastleRoofLayer {
    tile_cols: f32,
    tile_rows: f32,
    sheen: f32,
}

#[derive(Component)]
struct CastleMoatWater;

#[derive(Component)]
struct CastleWindowGlow {
    phase: f32,
    is_rose: bool,
}

#[derive(Component)]
struct CastleBanner {
    base_angle: f32,
    phase: f32,
}

#[derive(Component)]
struct CastleTorchFlame {
    phase: f32,
}

#[derive(Component)]
struct CastleTorchGlow {
    phase: f32,
}

#[derive(Component)]
struct CastleBird {
    base_y: f32,
    speed: f32,
    phase: f32,
}

#[derive(Component)]
struct CastleFoliage {
    is_foreground: bool,
    phase: f32,
}

/// Builds a smooth feathered radial glow disc mesh (zero hard circular edges).
pub fn build_radial_glow_mesh(radius: f32, segments: usize) -> Mesh {
    let seg = segments.max(16);
    let mut positions = Vec::with_capacity(seg + 1);
    let mut normals = Vec::with_capacity(seg + 1);
    let mut uvs = Vec::with_capacity(seg + 1);
    let mut colors = Vec::with_capacity(seg + 1);
    let mut indices = Vec::with_capacity(seg * 3);

    positions.push([0.0, 0.0, 0.0]);
    normals.push([0.0, 0.0, 1.0]);
    uvs.push([0.5, 0.5]);
    colors.push([1.0, 1.0, 1.0, 1.0]);

    for i in 0..seg {
        let a = (i as f32 / seg as f32) * TAU;
        let x = a.cos() * radius;
        let y = a.sin() * radius;
        positions.push([x, y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([0.5 + 0.5 * a.cos(), 0.5 + 0.5 * a.sin()]);
        colors.push([1.0, 1.0, 1.0, 0.0]);

        let next = if i + 1 == seg { 1 } else { i + 2 };
        indices.push(0);
        indices.push((i + 1) as u32);
        indices.push(next as u32);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Builds a UV-mapped tapered castle tower silhouette (narrower upward or straight) for WGSL masonry.
pub fn build_castle_tower_mesh(base_width: f32, top_width: f32, height: f32, seg_y: usize) -> Mesh {
    let rows = seg_y.max(2);
    let mut positions = Vec::with_capacity((rows + 1) * 2);
    let mut normals = Vec::with_capacity((rows + 1) * 2);
    let mut uvs = Vec::with_capacity((rows + 1) * 2);
    let mut indices = Vec::with_capacity(rows * 6);

    for r in 0..=rows {
        let t = r as f32 / rows as f32;
        let y = t * height;
        // Subtle historic batter flair near the foundation.
        let batter = (1.0 - t) * (1.0 - t) * 0.06;
        let hw = 0.5 * (base_width + (top_width - base_width) * t) * (1.0 + batter);
        // Bevy 2D UV: y=0 at top, y=1 at bottom.
        let uv_y = 1.0 - t;
        positions.push([-hw, y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([0.0, uv_y]);

        positions.push([hw, y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([1.0, uv_y]);
    }

    for r in 0..rows {
        let b = (r * 2) as u32;
        indices.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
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

/// Builds a UV-mapped slightly curved conical medieval turret roof mesh for WGSL slate shingles.
pub fn build_turret_roof_mesh(base_width: f32, height: f32, curve: f32, seg_y: usize) -> Mesh {
    let rows = seg_y.max(4);
    let mut positions = Vec::with_capacity((rows + 1) * 2);
    let mut normals = Vec::with_capacity((rows + 1) * 2);
    let mut uvs = Vec::with_capacity((rows + 1) * 2);
    let mut indices = Vec::with_capacity(rows * 6);

    for r in 0..=rows {
        let t = r as f32 / rows as f32;
        let y = t * height;
        let pinch = (1.0 - t) * (1.0 - curve * t);
        let hw = (base_width * 0.5 * pinch).max(1.2);
        let uv_y = 1.0 - t;

        positions.push([-hw, y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([0.0, uv_y]);

        positions.push([hw, y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([1.0, uv_y]);
    }

    for r in 0..rows {
        let b = (r * 2) as u32;
        indices.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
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

fn far_ridge_height(u: f32) -> f32 {
    118.0 + 44.0 * (u * TAU * 2.5 + 0.5).sin() + 18.0 * (u * TAU * 5.2 + 1.1).cos()
}

/// Flips `uv.y -> 1.0 - uv.y` on an SVG polygon mesh so it matches Bevy's top-down 2D UV convention
/// used by `castle_stone.wgsl` (`uv.y = 0` at top, `uv.y = 1` at bottom).
fn flip_mesh_uv_y(mut mesh: Mesh) -> Mesh {
    if let Some(bevy::mesh::VertexAttributeValues::Float32x2(uvs)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0)
    {
        for uv in uvs.iter_mut() {
            uv[1] = 1.0 - uv[1];
        }
    }
    mesh
}

#[allow(clippy::too_many_arguments)]
fn spawn_castle_scene(
    mut commands: Commands,
    mut spawn_events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut moon_mats: ResMut<Assets<DesertMoonMaterial>>,
    mut stone_mats: ResMut<Assets<CastleStoneMaterial>>,
    mut roof_mats: ResMut<Assets<CastleRoofMaterial>>,
    mut water_mats: ResMut<Assets<CastleWaterMaterial>>,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
    mut state: ResMut<CastleState>,
) {
    let should_spawn = spawn_events
        .read()
        .any(|ev| ev.0.as_str() == CASTLE_SCENE_ID);
    if !should_spawn {
        return;
    }

    *theme = castle_clock_theme();
    *extras = ClockVisualExtras {
        hand_style: ClockHandStyle::Royal,
        dial_style: ClockDialStyle::CastleRoyal,
        // Warm candlelight / torch bounce keeps dark-navy numerals crisp all night.
        night_face_backlight: LinearRgba::rgb(0.42, 0.36, 0.28),
        ..default()
    };
    *state = CastleState::default();

    let layer = RenderLayers::layer(SCENE_2D_LAYER);

    let sky_mat = sky_mats.add(DiurnalSkyMaterial::default());
    let sun_halo_mesh = meshes.add(build_radial_glow_mesh(112.0, 48));
    let sun_disc_mesh = meshes.add(Circle::new(40.0));
    let sun_corona_mesh = meshes.add(build_star_mesh(14, 72.0, 48.0));
    let moon_quad_mesh = meshes.add(Rectangle::new(98.0, 98.0));
    let moon_mat = moon_mats.add(DesertMoonMaterial::default());

    let ridge_far_mesh = meshes.add(build_horizon_ribbon_mesh(
        2200.0,
        -290.0,
        72,
        far_ridge_height,
    ));
    let ridge_mid_mesh = meshes.add(build_horizon_ribbon_mesh(2200.0, -250.0, 72, |u| {
        76.0 + 32.0 * (u * TAU * 3.4 + 1.8).sin() + 14.0 * (u * TAU * 6.4 + 0.4).cos()
    }));
    let hill_near_mesh = meshes.add(build_horizon_ribbon_mesh(2200.0, -220.0, 72, |u| {
        42.0 + 20.0 * (u * TAU * 2.2 + 3.1).sin() + 8.0 * (u * TAU * 4.8 + 0.9).cos()
    }));

    let keep_mesh = meshes.add(build_castle_tower_mesh(268.0, 250.0, 292.0, 6));
    let side_tower_mesh = meshes.add(build_castle_tower_mesh(128.0, 116.0, 304.0, 6));
    let side_cornice_mesh = meshes.add(build_castle_tower_mesh(134.0, 138.0, 22.0, 2));
    let outer_turret_mesh = meshes.add(build_castle_tower_mesh(96.0, 88.0, 240.0, 5));
    let outer_cornice_mesh = meshes.add(build_castle_tower_mesh(102.0, 106.0, 18.0, 2));
    let wall_mesh = meshes.add(build_castle_tower_mesh(396.0, 392.0, 152.0, 4));
    let gatehouse_mesh = meshes.add(build_castle_tower_mesh(198.0, 188.0, 194.0, 4));
    let battlement_tooth_mesh = meshes.add(Rectangle::new(22.0, 24.0));
    let pedestal_mesh = meshes.add(build_castle_tower_mesh(30.0, 22.0, 128.0, 3));
    let parapet_mesh = meshes.add(build_castle_tower_mesh(2200.0, 2200.0, 82.0, 2));

    let keep_roof_mesh = meshes.add(build_turret_roof_mesh(148.0, 152.0, 0.36, 8));
    let side_roof_mesh = meshes.add(build_turret_roof_mesh(146.0, 150.0, 0.34, 8));
    let outer_roof_mesh = meshes.add(build_turret_roof_mesh(112.0, 120.0, 0.32, 8));

    let arch_window_mesh = meshes.add(build_svg_polygon_mesh(
        "M -13 0 L -13 24 Q -13 44 0 52 Q 13 44 13 24 L 13 0 Z",
        6,
    ));
    let arch_window_frame_mesh = meshes.add(build_svg_polygon_mesh(
        "M -16 -3 L -16 25 Q -16 47 0 56 Q 16 47 16 25 L 16 -3 Z",
        6,
    ));
    let rose_window_mesh = meshes.add(Circle::new(22.0));
    let rose_frame_mesh = meshes.add(Circle::new(26.0));
    let portcullis_arch_mesh = meshes.add(build_svg_polygon_mesh(
        "M -44 0 L -44 58 Q -44 98 0 112 Q 44 98 44 58 L 44 0 Z",
        8,
    ));
    let banner_mesh = meshes.add(build_svg_polygon_mesh(
        "M 0 14 Q 32 20 82 11 L 60 0 L 82 -11 Q 32 -4 0 -14 Z",
        6,
    ));
    let banner_trim_mesh = meshes.add(build_svg_polygon_mesh(
        "M 0 4 Q 30 8 64 4 L 54 0 L 64 -4 Q 30 -1 0 -4 Z",
        4,
    ));
    let torch_bowl_mesh = meshes.add(build_svg_polygon_mesh(
        "M -16 14 L 16 14 L 11 0 L -11 0 Z",
        3,
    ));
    let torch_flame_mesh = meshes.add(build_svg_polygon_mesh(
        "M 0 0 Q 13 11 9 25 Q 4 34 0 44 Q -4 34 -9 25 Q -13 11 0 0 Z",
        6,
    ));
    let torch_core_mesh = meshes.add(build_svg_polygon_mesh(
        "M 0 3 Q 7 10 5 19 Q 2 25 0 31 Q -2 25 -5 19 Q -7 10 0 3 Z",
        5,
    ));
    let torch_halo_mesh = meshes.add(build_radial_glow_mesh(92.0, 32));
    let bush_mesh = meshes.add(build_svg_polygon_mesh(
        "M -68 0 Q -62 34 -34 38 Q -18 58 8 46 Q 30 56 48 34 Q 68 28 68 0 Z",
        5,
    ));
    let bridge_mesh = meshes.add(flip_mesh_uv_y(build_svg_polygon_mesh(
        "M -180 0 L -180 56 L 180 56 L 180 0 L 122 0 Q 94 34 62 34 Q 30 34 0 0 Q -30 34 -62 34 Q -94 34 -122 0 Z",
        7,
    )));
    let bird_mesh = meshes.add(build_svg_polygon_mesh(
        "M -18 4 Q -9 10 0 2 Q 9 10 18 4 Q 9 3 0 -4 Q -9 3 -18 4 Z",
        4,
    ));
    let distant_tower_mesh = meshes.add(build_svg_polygon_mesh(
        "M -16 0 L -14 58 L -18 58 L -18 66 L -12 66 L -12 62 L 12 62 L 12 66 L 18 66 L 18 58 L 14 58 L 16 0 Z",
        3,
    ));
    let pole_mesh = meshes.add(Rectangle::new(4.0, 56.0));
    let finial_mesh = meshes.add(Circle::new(6.0));
    let moat_mesh = meshes.add(Rectangle::new(2200.0, 175.0));

    let make_stone_mat = |mats: &mut Assets<CastleStoneMaterial>, bx: f32, by: f32, moss: f32| {
        mats.add(CastleStoneMaterial {
            data: CastleStoneUniform {
                style: Vec4::new(bx, by, 0.0, moss),
                ..default()
            },
        })
    };
    let make_roof_mat =
        |mats: &mut Assets<CastleRoofMaterial>, cols: f32, rows: f32, sheen: f32| {
            mats.add(CastleRoofMaterial {
                data: CastleRoofUniform {
                    style: Vec4::new(cols, rows, sheen, 0.0),
                    ..default()
                },
            })
        };

    commands
        .spawn((
            Name::new("CastleSceneRoot"),
            SceneRoot,
            Transform::default(),
            Visibility::Visible,
            layer.clone(),
        ))
        .with_children(|root| {
            // 1. WGSL Diurnal highland sky backdrop.
            root.spawn((
                CastleSkyBackdrop,
                Mesh2d(meshes.add(Rectangle::new(SKY_W, SKY_H))),
                MeshMaterial2d(sky_mat),
                Transform::from_xyz(0.0, 0.0, -500.0),
                layer.clone(),
            ));

            // 2. Sun (soft radial halo + rotating star corona + crisp disc) & cratered Crescent Moon.
            root.spawn((
                CastleSunHalo,
                Mesh2d(sun_halo_mesh),
                MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                    1.0, 0.92, 0.62, 0.44,
                )))),
                Transform::from_xyz(-240.0, 180.0, -476.0),
                layer.clone(),
            ));
            root.spawn((
                CastleSunCorona,
                Mesh2d(sun_corona_mesh),
                MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                    1.0, 0.88, 0.48, 0.42,
                )))),
                Transform::from_xyz(-240.0, 180.0, -473.0),
                layer.clone(),
            ));
            root.spawn((
                CastleSunDisc,
                Mesh2d(sun_disc_mesh),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.95, 0.72))),
                ),
                Transform::from_xyz(-240.0, 180.0, -470.0),
                layer.clone(),
            ));
            root.spawn((
                CastleMoonCrescent,
                Mesh2d(moon_quad_mesh),
                MeshMaterial2d(moon_mat),
                Transform::from_xyz(240.0, 180.0, -468.0),
                Visibility::Hidden,
                layer.clone(),
            ));

            // 3. Multi-plane highland ridges + distant hillside watchtower silhouette.
            root.spawn((
                HighlandRidge(0),
                Mesh2d(ridge_far_mesh),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.34, 0.44, 0.58))),
                ),
                Transform::from_xyz(0.0, -252.0, -430.0),
                layer.clone(),
            ));
            let wt_x = 385.0_f32;
            let wt_u = (wt_x / 2200.0 + 0.5).clamp(0.0, 1.0);
            let wt_base_y = -252.0 + far_ridge_height(wt_u) - 18.0;
            root.spawn((
                DistantWatchtower,
                Mesh2d(distant_tower_mesh),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.26, 0.34, 0.46))),
                ),
                Transform::from_xyz(wt_x, wt_base_y, -420.0),
                layer.clone(),
            ));
            root.spawn((
                HighlandRidge(1),
                Mesh2d(ridge_mid_mesh),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.26, 0.38, 0.34))),
                ),
                Transform::from_xyz(0.0, -264.0, -400.0),
                layer.clone(),
            ));
            root.spawn((
                HighlandRidge(2),
                Mesh2d(hill_near_mesh),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.22, 0.36, 0.24))),
                ),
                Transform::from_xyz(0.0, -276.0, -370.0),
                layer.clone(),
            ));

            // 4. Layered Medieval Castle Architecture (WGSL ashlar masonry + slate shingle roofs).
            let gold_mat = color_mats.add(ColorMaterial::from_color(Color::srgb(0.92, 0.74, 0.28)));
            let frame_mat =
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.18, 0.20, 0.26)));
            let banner_red =
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.76, 0.16, 0.22)));
            let banner_blue =
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.16, 0.34, 0.68)));
            let banner_gold =
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.96, 0.80, 0.30)));
            let gate_dark =
                color_mats.add(ColorMaterial::from_color(Color::srgb(0.08, 0.09, 0.14)));
            let iron_bar = color_mats.add(ColorMaterial::from_color(Color::srgb(0.24, 0.26, 0.32)));

            // Curtain walls spanning seamlessly from central keep/gatehouse to outer turrets.
            for side in [-1.0_f32, 1.0_f32] {
                let wx = side * 248.0;
                root.spawn((
                    CastleStoneLayer {
                        depth_bias: 0.90,
                        block_x: 11.0,
                        block_y: 6.0,
                        moss_height: 0.28,
                        receives_torch: 0.85,
                    },
                    Mesh2d(wall_mesh.clone()),
                    MeshMaterial2d(make_stone_mat(&mut stone_mats, 11.0, 6.0, 0.28)),
                    Transform::from_xyz(wx, -216.0, -325.0),
                    layer.clone(),
                ));
                // Wall battlements (merlons) resting solidly on top of the curtain wall (top y = -64).
                for k in 0..9 {
                    let bx = wx - 160.0 + k as f32 * 40.0;
                    root.spawn((
                        CastleStoneLayer {
                            depth_bias: 0.95,
                            block_x: 1.5,
                            block_y: 1.5,
                            moss_height: 0.04,
                            receives_torch: 0.45,
                        },
                        Mesh2d(battlement_tooth_mesh.clone()),
                        MeshMaterial2d(make_stone_mat(&mut stone_mats, 1.5, 1.5, 0.04)),
                        Transform::from_xyz(bx, -54.0, -323.0),
                        layer.clone(),
                    ));
                }
            }

            // Central majestic Keep + twin slate crowns (top y = -216 + 292 = +76).
            root.spawn((
                CastleStoneLayer {
                    depth_bias: 0.94,
                    block_x: 7.0,
                    block_y: 10.5,
                    moss_height: 0.16,
                    receives_torch: 0.55,
                },
                Mesh2d(keep_mesh),
                MeshMaterial2d(make_stone_mat(&mut stone_mats, 7.0, 10.5, 0.16)),
                Transform::from_xyz(0.0, -216.0, -335.0),
                layer.clone(),
            ));
            for tx in [-70.0_f32, 70.0_f32] {
                root.spawn((
                    CastleRoofLayer {
                        tile_cols: 6.0,
                        tile_rows: 9.0,
                        sheen: 0.72,
                    },
                    Mesh2d(keep_roof_mesh.clone()),
                    MeshMaterial2d(make_roof_mat(&mut roof_mats, 6.0, 9.0, 0.72)),
                    Transform::from_xyz(tx, 72.0, -332.0),
                    layer.clone(),
                ));
                root.spawn((
                    Mesh2d(pole_mesh.clone()),
                    MeshMaterial2d(iron_bar.clone()),
                    Transform::from_xyz(tx, 234.0, -331.0),
                    layer.clone(),
                ));
                root.spawn((
                    Mesh2d(finial_mesh.clone()),
                    MeshMaterial2d(gold_mat.clone()),
                    Transform::from_xyz(tx, 262.0, -330.0),
                    layer.clone(),
                ));
                root.spawn((
                    CastleBanner {
                        base_angle: 0.0,
                        phase: tx * 0.03,
                    },
                    Mesh2d(banner_mesh.clone()),
                    MeshMaterial2d(banner_blue.clone()),
                    Transform::from_xyz(tx, 246.0, -329.0),
                    layer.clone(),
                ))
                .with_children(|b| {
                    b.spawn((
                        Mesh2d(banner_trim_mesh.clone()),
                        MeshMaterial2d(banner_gold.clone()),
                        Transform::from_xyz(0.0, 0.0, 0.2),
                        layer.clone(),
                    ));
                });
            }

            // Inner framing towers (tx = +-284: clearly visible beside the 100% clock & inside 60% crop!).
            for (i, tx) in [-284.0_f32, 284.0_f32].iter().enumerate() {
                root.spawn((
                    CastleStoneLayer {
                        depth_bias: 1.0,
                        block_x: 4.5,
                        block_y: 11.5,
                        moss_height: 0.22,
                        receives_torch: 0.90,
                    },
                    Mesh2d(side_tower_mesh.clone()),
                    MeshMaterial2d(make_stone_mat(&mut stone_mats, 4.5, 11.5, 0.22)),
                    Transform::from_xyz(*tx, -216.0, -310.0),
                    layer.clone(),
                ));
                // Projecting stone machicolation cornice beneath the spire eaves (tower top y = +88).
                root.spawn((
                    CastleStoneLayer {
                        depth_bias: 1.04,
                        block_x: 5.5,
                        block_y: 1.5,
                        moss_height: 0.02,
                        receives_torch: 0.55,
                    },
                    Mesh2d(side_cornice_mesh.clone()),
                    MeshMaterial2d(make_stone_mat(&mut stone_mats, 5.5, 1.5, 0.02)),
                    Transform::from_xyz(*tx, 72.0, -308.0),
                    layer.clone(),
                ));
                root.spawn((
                    CastleRoofLayer {
                        tile_cols: 7.0,
                        tile_rows: 10.0,
                        sheen: 0.78,
                    },
                    Mesh2d(side_roof_mesh.clone()),
                    MeshMaterial2d(make_roof_mat(&mut roof_mats, 7.0, 10.0, 0.78)),
                    Transform::from_xyz(*tx, 90.0, -306.0),
                    layer.clone(),
                ));
                root.spawn((
                    Mesh2d(pole_mesh.clone()),
                    MeshMaterial2d(iron_bar.clone()),
                    Transform::from_xyz(*tx, 250.0, -305.0),
                    layer.clone(),
                ));
                root.spawn((
                    Mesh2d(finial_mesh.clone()),
                    MeshMaterial2d(gold_mat.clone()),
                    Transform::from_xyz(*tx, 278.0, -304.0),
                    layer.clone(),
                ));
                root.spawn((
                    CastleBanner {
                        base_angle: 0.0,
                        phase: i as f32 * 1.9 + 0.4,
                    },
                    Mesh2d(banner_mesh.clone()),
                    MeshMaterial2d(banner_red.clone()),
                    Transform::from_xyz(*tx, 262.0, -303.0),
                    layer.clone(),
                ))
                .with_children(|b| {
                    b.spawn((
                        Mesh2d(banner_trim_mesh.clone()),
                        MeshMaterial2d(banner_gold.clone()),
                        Transform::from_xyz(0.0, 0.0, 0.2),
                        layer.clone(),
                    ));
                });

                // Twin vertical arched windows per inner tower.
                for (wy, ph) in [(-112.0_f32, 0.2_f32), (-18.0_f32, 1.4_f32)] {
                    root.spawn((
                        Mesh2d(arch_window_frame_mesh.clone()),
                        MeshMaterial2d(frame_mat.clone()),
                        Transform::from_xyz(*tx, wy, -302.0),
                        layer.clone(),
                    ));
                    root.spawn((
                        CastleWindowGlow {
                            phase: ph + i as f32 * 2.1,
                            is_rose: false,
                        },
                        Mesh2d(arch_window_mesh.clone()),
                        MeshMaterial2d(
                            color_mats
                                .add(ColorMaterial::from_color(Color::srgb(0.44, 0.56, 0.72))),
                        ),
                        Transform::from_xyz(*tx, wy, -301.0),
                        layer.clone(),
                    ));
                }
            }

            // Outer flanking turrets enriching wide 16:9 / 21:9 screens (tower top y = +24).
            for (i, tx) in [-436.0_f32, 436.0_f32].iter().enumerate() {
                root.spawn((
                    CastleStoneLayer {
                        depth_bias: 0.88,
                        block_x: 3.5,
                        block_y: 8.5,
                        moss_height: 0.26,
                        receives_torch: 0.65,
                    },
                    Mesh2d(outer_turret_mesh.clone()),
                    MeshMaterial2d(make_stone_mat(&mut stone_mats, 3.5, 8.5, 0.26)),
                    Transform::from_xyz(*tx, -216.0, -320.0),
                    layer.clone(),
                ));
                root.spawn((
                    CastleStoneLayer {
                        depth_bias: 0.92,
                        block_x: 4.5,
                        block_y: 1.5,
                        moss_height: 0.02,
                        receives_torch: 0.45,
                    },
                    Mesh2d(outer_cornice_mesh.clone()),
                    MeshMaterial2d(make_stone_mat(&mut stone_mats, 4.5, 1.5, 0.02)),
                    Transform::from_xyz(*tx, 10.0, -318.5),
                    layer.clone(),
                ));
                root.spawn((
                    CastleRoofLayer {
                        tile_cols: 5.0,
                        tile_rows: 8.0,
                        sheen: 0.68,
                    },
                    Mesh2d(outer_roof_mesh.clone()),
                    MeshMaterial2d(make_roof_mat(&mut roof_mats, 5.0, 8.0, 0.68)),
                    Transform::from_xyz(*tx, 24.0, -317.0),
                    layer.clone(),
                ));
                root.spawn((
                    Mesh2d(finial_mesh.clone()),
                    MeshMaterial2d(gold_mat.clone()),
                    Transform::from_xyz(*tx, 145.0, -316.0),
                    layer.clone(),
                ));
                root.spawn((
                    Mesh2d(arch_window_frame_mesh.clone()),
                    MeshMaterial2d(frame_mat.clone()),
                    Transform::from_xyz(*tx, -96.0, -314.0).with_scale(Vec3::splat(0.84)),
                    layer.clone(),
                ));
                root.spawn((
                    CastleWindowGlow {
                        phase: 3.2 + i as f32 * 1.7,
                        is_rose: false,
                    },
                    Mesh2d(arch_window_mesh.clone()),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.44, 0.56, 0.72))),
                    ),
                    Transform::from_xyz(*tx, -96.0, -313.0).with_scale(Vec3::splat(0.84)),
                    layer.clone(),
                ));
            }

            // Gatehouse, arched portcullis entrance, and glowing stained-glass rose window above.
            root.spawn((
                CastleStoneLayer {
                    depth_bias: 1.04,
                    block_x: 5.5,
                    block_y: 6.5,
                    moss_height: 0.24,
                    receives_torch: 1.0,
                },
                Mesh2d(gatehouse_mesh),
                MeshMaterial2d(make_stone_mat(&mut stone_mats, 5.5, 6.5, 0.24)),
                Transform::from_xyz(0.0, -216.0, -304.0),
                layer.clone(),
            ));
            root.spawn((
                Mesh2d(portcullis_arch_mesh),
                MeshMaterial2d(gate_dark),
                Transform::from_xyz(0.0, -216.0, -299.0),
                layer.clone(),
            ));
            // Portcullis iron grille bars.
            for gx in [-30.0_f32, -15.0, 0.0, 15.0, 30.0] {
                root.spawn((
                    Mesh2d(meshes.add(Rectangle::new(3.6, 86.0))),
                    MeshMaterial2d(iron_bar.clone()),
                    Transform::from_xyz(gx, -172.0, -297.0),
                    layer.clone(),
                ));
            }
            for gy in [-196.0_f32, -170.0, -144.0] {
                root.spawn((
                    Mesh2d(meshes.add(Rectangle::new(78.0, 3.6))),
                    MeshMaterial2d(iron_bar.clone()),
                    Transform::from_xyz(0.0, gy, -297.0),
                    layer.clone(),
                ));
            }
            // Stained-glass rose window.
            root.spawn((
                Mesh2d(rose_frame_mesh),
                MeshMaterial2d(gold_mat.clone()),
                Transform::from_xyz(0.0, -72.0, -298.0),
                layer.clone(),
            ));
            root.spawn((
                CastleWindowGlow {
                    phase: 0.9,
                    is_rose: true,
                },
                Mesh2d(rose_window_mesh),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.46, 0.62, 0.84))),
                ),
                Transform::from_xyz(0.0, -72.0, -297.0),
                layer.clone(),
            ));

            // 5. Reflective WGSL castle moat & arched stone bridge.
            root.spawn((
                CastleMoatWater,
                Mesh2d(moat_mesh),
                MeshMaterial2d(water_mats.add(CastleWaterMaterial::default())),
                Transform::from_xyz(0.0, -304.0, -280.0),
                layer.clone(),
            ));
            root.spawn((
                CastleStoneLayer {
                    depth_bias: 0.96,
                    block_x: 9.0,
                    block_y: 2.5,
                    moss_height: 0.34,
                    receives_torch: 0.72,
                },
                Mesh2d(bridge_mesh),
                MeshMaterial2d(make_stone_mat(&mut stone_mats, 9.0, 2.5, 0.34)),
                Transform::from_xyz(0.0, -242.0, -276.0),
                layer.clone(),
            ));

            // 6. Foreground stone parapet, stone-pedestal iron braziers with soft radial halos, and foliage.
            root.spawn((
                CastleStoneLayer {
                    depth_bias: 0.82,
                    block_x: 24.0,
                    block_y: 2.2,
                    moss_height: 0.25,
                    receives_torch: 0.85,
                },
                Mesh2d(parapet_mesh),
                MeshMaterial2d(make_stone_mat(&mut stone_mats, 24.0, 2.2, 0.25)),
                Transform::from_xyz(0.0, -402.0, -230.0),
                layer.clone(),
            ));

            for (i, &(bx, by)) in [
                (-178.0_f32, -206.0_f32),
                (178.0_f32, -206.0_f32),
                (-338.0_f32, -212.0_f32),
                (338.0_f32, -212.0_f32),
            ]
            .iter()
            .enumerate()
            {
                let phase = i as f32 * 1.45;
                // Solid stone pedestal rising from the moat bank underneath each brazier bowl.
                root.spawn((
                    CastleStoneLayer {
                        depth_bias: 0.94,
                        block_x: 2.0,
                        block_y: 5.5,
                        moss_height: 0.36,
                        receives_torch: 1.0,
                    },
                    Mesh2d(pedestal_mesh.clone()),
                    MeshMaterial2d(make_stone_mat(&mut stone_mats, 2.0, 5.5, 0.36)),
                    Transform::from_xyz(bx, by - 132.0, -254.0),
                    layer.clone(),
                ));
                root.spawn((
                    Mesh2d(torch_bowl_mesh.clone()),
                    MeshMaterial2d(iron_bar.clone()),
                    Transform::from_xyz(bx, by - 6.0, -252.0),
                    layer.clone(),
                ));
                root.spawn((
                    CastleTorchGlow { phase },
                    Mesh2d(torch_halo_mesh.clone()),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                        1.0, 0.62, 0.20, 0.0,
                    )))),
                    Transform::from_xyz(bx, by + 18.0, -258.0),
                    layer.clone(),
                ));
                root.spawn((
                    CastleTorchFlame { phase },
                    Mesh2d(torch_flame_mesh.clone()),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                        1.0, 0.66, 0.16, 0.0,
                    )))),
                    Transform::from_xyz(bx, by + 6.0, -248.0),
                    layer.clone(),
                ));
                root.spawn((
                    CastleTorchFlame { phase: phase + 0.7 },
                    Mesh2d(torch_core_mesh.clone()),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                        1.0, 0.94, 0.56, 0.0,
                    )))),
                    Transform::from_xyz(bx, by + 8.0, -246.0),
                    layer.clone(),
                ));
            }

            // Lush framing bushes along outer corners (safe for 60% crop).
            for (i, &(fx, fy, sc, fg)) in [
                (-465.0_f32, -254.0_f32, 1.35_f32, true),
                (465.0, -254.0, 1.35, true),
                (-382.0, -220.0, 0.88, false),
                (382.0, -220.0, 0.88, false),
            ]
            .iter()
            .enumerate()
            {
                root.spawn((
                    CastleFoliage {
                        is_foreground: fg,
                        phase: i as f32 * 1.1,
                    },
                    Mesh2d(bush_mesh.clone()),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.16, 0.34, 0.20))),
                    ),
                    Transform::from_xyz(fx, fy, if fg { -222.0 } else { -268.0 })
                        .with_scale(Vec3::splat(sc)),
                    layer.clone(),
                ));
            }

            // 7. Soaring highland falcons / birds crossing the sky behind the spires.
            let bird_mat = color_mats.add(ColorMaterial::from_color(Color::srgba(
                0.14, 0.16, 0.22, 0.78,
            )));
            for i in 0..4 {
                root.spawn((
                    CastleBird {
                        base_y: 138.0 + (i as f32 * 34.0),
                        speed: 28.0 + i as f32 * 7.5,
                        phase: i as f32 * 1.6,
                    },
                    Mesh2d(bird_mesh.clone()),
                    MeshMaterial2d(bird_mat.clone()),
                    Transform::from_xyz(-420.0 + i as f32 * 260.0, 150.0, -352.0)
                        .with_scale(Vec3::splat(0.75 + (i % 2) as f32 * 0.28)),
                    layer.clone(),
                ));
            }
        });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_castle_sky_and_celestials(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    state: Res<CastleState>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut moon_mats: ResMut<Assets<DesertMoonMaterial>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    sky_q: Query<&MeshMaterial2d<DiurnalSkyMaterial>, With<CastleSkyBackdrop>>,
    mut sun_q: Query<
        (&mut Transform, &mut Visibility),
        (
            With<CastleSunDisc>,
            Without<CastleSunCorona>,
            Without<CastleSunHalo>,
            Without<CastleMoonCrescent>,
        ),
    >,
    mut corona_q: Query<
        (
            &mut Transform,
            &mut Visibility,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            With<CastleSunCorona>,
            Without<CastleSunDisc>,
            Without<CastleSunHalo>,
            Without<CastleMoonCrescent>,
        ),
    >,
    mut halo_q: Query<
        (
            &mut Transform,
            &mut Visibility,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            With<CastleSunHalo>,
            Without<CastleSunDisc>,
            Without<CastleSunCorona>,
            Without<CastleMoonCrescent>,
        ),
    >,
    mut moon_q: Query<
        (
            &mut Transform,
            &mut Visibility,
            &MeshMaterial2d<DesertMoonMaterial>,
        ),
        (
            With<CastleMoonCrescent>,
            Without<CastleSunDisc>,
            Without<CastleSunCorona>,
            Without<CastleSunHalo>,
        ),
    >,
    ridge_q: Query<(&HighlandRidge, &MeshMaterial2d<ColorMaterial>)>,
    distant_tower_q: Query<&MeshMaterial2d<ColorMaterial>, With<DistantWatchtower>>,
) {
    if active_scene.current.as_str() != CASTLE_SCENE_ID {
        return;
    }

    let d = clock.diurnal;
    let w = d.weights;
    let t = time.elapsed_secs();

    let sun_x = d.sun.azimuth_x * ARC_RX;
    let sun_y = HORIZON_Y + d.sun.elevation * ARC_RY;
    let moon_x = d.moon.azimuth_x * ARC_RX;
    let moon_y = HORIZON_Y + d.moon.elevation * ARC_RY;

    for mat_h in &sky_q {
        if let Some(mut mat) = sky_mats.get_mut(&mat_h.0) {
            mat.data = CASTLE_SKY_PALETTE.evaluate_uniform(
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
        tr.rotation = Quat::from_rotation_z(t * 0.20);
        tr.scale = Vec3::splat(1.0 + 0.05 * (t * 1.9).sin() + state.celebration_aura * 0.16);
        *vis = sun_vis;
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = blend_phase_color(
                w,
                [1.0, 0.80, 0.50],
                [1.0, 0.94, 0.66],
                [1.0, 0.50, 0.30],
                [0.8, 0.8, 0.8],
            )
            .with_alpha(0.36 * sun_alpha);
        }
    }
    for (mut tr, mut vis, mat_h) in &mut halo_q {
        tr.translation.x = sun_x;
        tr.translation.y = sun_y;
        tr.scale = Vec3::splat(1.12 + 0.07 * (t * 1.3).cos());
        *vis = sun_vis;
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = blend_phase_color(
                w,
                [1.0, 0.82, 0.56],
                [1.0, 0.95, 0.72],
                [1.0, 0.54, 0.34],
                [0.7, 0.7, 0.9],
            )
            .with_alpha(0.42 * sun_alpha);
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

    // Distant ridges & watchtower silhouette track atmospheric perspective.
    for (ridge, mat_h) in &ridge_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = match ridge.0 {
                0 => blend_phase_color(
                    w,
                    [0.54, 0.50, 0.64],
                    [0.34, 0.48, 0.64],
                    [0.42, 0.28, 0.46],
                    [0.08, 0.11, 0.22],
                ),
                1 => blend_phase_color(
                    w,
                    [0.38, 0.42, 0.44],
                    [0.24, 0.40, 0.36],
                    [0.28, 0.22, 0.30],
                    [0.05, 0.09, 0.16],
                ),
                _ => blend_phase_color(
                    w,
                    [0.30, 0.38, 0.26],
                    [0.20, 0.38, 0.24],
                    [0.22, 0.20, 0.20],
                    [0.04, 0.08, 0.11],
                ),
            };
        }
    }
    let dt_col = blend_phase_color(
        w,
        [0.40, 0.38, 0.48],
        [0.26, 0.34, 0.46],
        [0.30, 0.20, 0.32],
        [0.05, 0.07, 0.14],
    );
    for mat_h in &distant_tower_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = dt_col;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn animate_castle_shaders(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    state: Res<CastleState>,
    mut stone_mats: ResMut<Assets<CastleStoneMaterial>>,
    mut roof_mats: ResMut<Assets<CastleRoofMaterial>>,
    mut water_mats: ResMut<Assets<CastleWaterMaterial>>,
    stone_q: Query<(&CastleStoneLayer, &MeshMaterial2d<CastleStoneMaterial>)>,
    roof_q: Query<(&CastleRoofLayer, &MeshMaterial2d<CastleRoofMaterial>)>,
    water_q: Query<&MeshMaterial2d<CastleWaterMaterial>, With<CastleMoatWater>>,
) {
    if active_scene.current.as_str() != CASTLE_SCENE_ID {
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
    let night_factor = (1.0 - d.daylight_factor).clamp(0.0, 1.0);
    let torch_power = ((night_factor * 0.95 + w.evening * 0.65).clamp(0.0, 1.0)
        * (1.0 - state.wrong_dim * 0.65)
        + state.celebration_aura * 0.55)
        .clamp(0.0, 1.45);

    let lit_stone = blend_phase_color(
        w,
        [0.82, 0.72, 0.64],
        [0.72, 0.70, 0.66],
        [0.68, 0.48, 0.46],
        [0.24, 0.28, 0.42],
    )
    .to_linear();
    let shade_stone = blend_phase_color(
        w,
        [0.42, 0.38, 0.46],
        [0.36, 0.39, 0.48],
        [0.28, 0.22, 0.32],
        [0.09, 0.11, 0.20],
    )
    .to_linear();
    let moss_tint = blend_phase_color(
        w,
        [0.28, 0.40, 0.24],
        [0.22, 0.42, 0.22],
        [0.20, 0.24, 0.18],
        [0.07, 0.12, 0.10],
    )
    .to_linear();
    let torch_glow = LinearRgba::rgb(1.0, 0.66, 0.26);

    for (layer, mat_h) in &stone_q {
        if let Some(mut mat) = stone_mats.get_mut(&mat_h.0) {
            let dim = layer.depth_bias * (1.0 - state.wrong_dim * 0.18);
            mat.data = CastleStoneUniform {
                lit_stone: LinearRgba::rgb(
                    lit_stone.red * dim,
                    lit_stone.green * dim,
                    lit_stone.blue * dim,
                ),
                shade_stone: LinearRgba::rgb(
                    shade_stone.red * dim,
                    shade_stone.green * dim,
                    shade_stone.blue * dim,
                ),
                moss_tint,
                torch_glow,
                params: Vec4::new(
                    active_body.azimuth_x,
                    d.daylight_factor,
                    t,
                    state.celebration_aura,
                ),
                style: Vec4::new(
                    layer.block_x,
                    layer.block_y,
                    torch_power * layer.receives_torch,
                    layer.moss_height,
                ),
            };
        }
    }

    let lit_slate = blend_phase_color(
        w,
        [0.38, 0.38, 0.56],
        [0.26, 0.38, 0.62],
        [0.36, 0.22, 0.42],
        [0.12, 0.16, 0.32],
    )
    .to_linear();
    let shade_slate = blend_phase_color(
        w,
        [0.16, 0.18, 0.30],
        [0.12, 0.18, 0.34],
        [0.14, 0.10, 0.22],
        [0.05, 0.07, 0.16],
    )
    .to_linear();
    let roof_glint = blend_phase_color(
        w,
        [1.0, 0.84, 0.66],
        [0.86, 0.94, 1.0],
        [1.0, 0.64, 0.50],
        [0.64, 0.78, 1.0],
    )
    .to_linear();

    for (layer, mat_h) in &roof_q {
        if let Some(mut mat) = roof_mats.get_mut(&mat_h.0) {
            mat.data = CastleRoofUniform {
                lit_slate,
                shade_slate,
                glint_color: roof_glint,
                params: Vec4::new(
                    active_body.azimuth_x,
                    d.daylight_factor,
                    t,
                    state.celebration_aura,
                ),
                style: Vec4::new(layer.tile_cols, layer.tile_rows, layer.sheen, 0.0),
            };
        }
    }

    let shallow_water = blend_phase_color(
        w,
        [0.44, 0.58, 0.72],
        [0.20, 0.52, 0.74],
        [0.44, 0.30, 0.48],
        [0.06, 0.14, 0.28],
    )
    .to_linear();
    let deep_water = blend_phase_color(
        w,
        [0.18, 0.28, 0.44],
        [0.08, 0.24, 0.44],
        [0.16, 0.12, 0.28],
        [0.02, 0.06, 0.16],
    )
    .to_linear();
    for mat_h in &water_q {
        if let Some(mut mat) = water_mats.get_mut(&mat_h.0) {
            mat.data = CastleWaterUniform {
                shallow_tint: shallow_water,
                deep_tint: deep_water,
                glint_color: roof_glint,
                torch_reflect: LinearRgba::rgb(1.0, 0.74, 0.30),
                params: Vec4::new(
                    t,
                    d.daylight_factor,
                    active_body.azimuth_x,
                    state.celebration_aura,
                ),
                details: Vec4::new(torch_power, state.wrong_dim, 1.0, 0.0),
            };
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_castle_life_and_torches(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    mut state: ResMut<CastleState>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    win_q: Query<(&CastleWindowGlow, &MeshMaterial2d<ColorMaterial>)>,
    mut banner_q: Query<(&CastleBanner, &mut Transform), Without<CastleBird>>,
    mut flame_q: Query<
        (
            &CastleTorchFlame,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<CastleBanner>,
            Without<CastleTorchGlow>,
            Without<CastleBird>,
            Without<CastleFoliage>,
        ),
    >,
    mut glow_q: Query<
        (
            &CastleTorchGlow,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<CastleBanner>,
            Without<CastleTorchFlame>,
            Without<CastleBird>,
            Without<CastleFoliage>,
        ),
    >,
    mut bird_q: Query<
        (&CastleBird, &mut Transform, &mut Visibility),
        (
            Without<CastleBanner>,
            Without<CastleTorchFlame>,
            Without<CastleTorchGlow>,
            Without<CastleFoliage>,
        ),
    >,
    mut foliage_q: Query<
        (
            &CastleFoliage,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<CastleBanner>,
            Without<CastleTorchFlame>,
            Without<CastleTorchGlow>,
            Without<CastleBird>,
        ),
    >,
) {
    if active_scene.current.as_str() != CASTLE_SCENE_ID {
        return;
    }

    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    let d = clock.diurnal;
    let w = d.weights;
    let night_factor = (1.0 - d.daylight_factor).clamp(0.0, 1.0);

    state.celebration_aura = (state.celebration_aura - dt * 0.65).max(0.0);
    state.wrong_dim = (state.wrong_dim - dt * 0.45).max(0.0);

    let lamp_power = ((night_factor * 0.95 + w.evening * 0.72).clamp(0.0, 1.0)
        * (1.0 - state.wrong_dim * 0.6)
        + state.celebration_aura * 0.5)
        .clamp(0.0, 1.35);
    let speed_mult = (1.0 - state.wrong_dim * 0.55) * (1.0 + state.celebration_aura * 0.45);

    // Dynamic stained-glass & castle windows glowing warmly at dusk/night.
    for (win, mat_h) in &win_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let flicker = 0.88 + 0.12 * (t * 4.8 + win.phase * 2.1).sin();
            let day_glass = if win.is_rose {
                Color::srgb(0.42, 0.54, 0.86)
            } else {
                Color::srgb(0.32, 0.46, 0.66)
            };
            let night_glass = if win.is_rose {
                Color::srgb(0.98 * flicker, 0.62 * flicker, 0.34 * flicker)
            } else {
                Color::srgb(1.0 * flicker, 0.78 * flicker, 0.34 * flicker)
            };
            let mix_t = (lamp_power * 0.92).clamp(0.0, 1.0);
            let dl = day_glass.to_linear();
            let nl = night_glass.to_linear();
            mat.color = Color::LinearRgba(LinearRgba::rgb(
                dl.red + (nl.red - dl.red) * mix_t,
                dl.green + (nl.green - dl.green) * mix_t,
                dl.blue + (nl.blue - dl.blue) * mix_t,
            ));
        }
    }

    // Waving heraldic banners.
    for (banner, mut tr) in &mut banner_q {
        let flutter = (t * 3.1 * speed_mult + banner.phase).sin() * 0.12
            + (t * 5.7 * speed_mult + banner.phase * 1.6).sin() * 0.04;
        tr.rotation = Quat::from_rotation_z(banner.base_angle + flutter);
        tr.scale.x = 0.94 + 0.08 * (t * 3.6 * speed_mult + banner.phase).cos();
    }

    // Flickering brazier flames + soft radial amber halos.
    let flame_vis = (lamp_power * 1.05).clamp(0.18, 1.0);
    for (flame, mut tr, mat_h) in &mut flame_q {
        let f = 0.88 + 0.16 * (t * 11.2 + flame.phase).sin();
        tr.scale = Vec3::new(0.92 + 0.12 * (t * 8.4 + flame.phase).cos(), f, 1.0);
        tr.rotation = Quat::from_rotation_z(0.09 * (t * 6.5 + flame.phase).sin());
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let is_outer = tr.translation.z < -247.0;
            mat.color = if is_outer {
                Color::srgba(1.0, 0.56, 0.12, flame_vis * 0.92)
            } else {
                Color::srgba(1.0, 0.92, 0.52, flame_vis * 0.95)
            };
        }
    }
    for (glow, mut tr, mat_h) in &mut glow_q {
        let pulse = 0.92 + 0.12 * (t * 6.2 + glow.phase).sin() + state.celebration_aura * 0.25;
        tr.scale = Vec3::splat(pulse);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(1.0, 0.64, 0.22, (lamp_power * 0.42).clamp(0.0, 0.62));
        }
    }

    // Soaring highland birds during morning/day/evening.
    let birds_vis = if d.daylight_factor > 0.14 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for (bird, mut tr, mut vis) in &mut bird_q {
        *vis = birds_vis;
        if birds_vis == Visibility::Visible {
            let wrap_x = ((t * bird.speed * speed_mult + bird.phase * 190.0) % 1400.0) - 700.0;
            tr.translation.x = wrap_x;
            tr.translation.y = bird.base_y + (t * 1.4 + bird.phase).sin() * 14.0;
            tr.scale.y = 0.62 + 0.38 * (t * 4.4 * speed_mult + bird.phase).sin().abs();
        }
    }

    // Gently swaying courtyard bushes matching diurnal palette.
    let bush_col = blend_phase_color(
        w,
        [0.24, 0.38, 0.22],
        [0.16, 0.38, 0.20],
        [0.20, 0.22, 0.18],
        [0.04, 0.10, 0.08],
    );
    for (fol, mut tr, mat_h) in &mut foliage_q {
        let sway = (t * 1.55 + fol.phase).sin() * if fol.is_foreground { 0.035 } else { 0.022 };
        tr.rotation = Quat::from_rotation_z(sway);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = bush_col;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_castle_particles_and_feedback(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    game_loop: Res<GameLoopState>,
    time: Res<Time>,
    mut state: ResMut<CastleState>,
    mut answer_events: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    if active_scene.current.as_str() != CASTLE_SCENE_ID {
        return;
    }

    let dt = time.delta_secs();
    let d = clock.diurnal;

    // 1. Daytime golden meadow pollen / evening embers / nighttime moat fireflies.
    if matches!(
        game_loop.phase,
        GameLoopPhase::Spinning | GameLoopPhase::AwaitingAnswer
    ) {
        if d.daylight_factor >= 0.45 {
            state.pollen_timer += dt;
            if state.pollen_timer >= 0.42 {
                state.pollen_timer = 0.0;
                bursts.write(ParticleBurstMessage {
                    origin: Vec2::new(-320.0 + (time.elapsed_secs() * 73.0).sin() * 260.0, -160.0),
                    spread: Vec2::new(40.0, 12.0),
                    count: 1,
                    shape: ParticleShape::Circle,
                    colors: vec![
                        Color::srgba(1.0, 0.94, 0.62, 0.68),
                        Color::srgba(1.0, 0.96, 0.78, 0.56),
                    ],
                    speed_min: 12.0,
                    speed_max: 28.0,
                    angle_min_rad: PI * 0.25,
                    angle_max_rad: PI * 0.75,
                    gravity: Vec2::new(6.0, -4.0),
                    lifetime_min: 2.4,
                    lifetime_max: 4.0,
                    start_scale: 0.36,
                    end_scale: 0.14,
                    z_depth: -245.0,
                });
            }
        } else {
            state.ember_timer += dt;
            if state.ember_timer >= 0.22 {
                state.ember_timer = 0.0;
                let tx = if (time.elapsed_secs() * 11.0).sin() >= 0.0 {
                    178.0
                } else {
                    -178.0
                };
                bursts.write(ParticleBurstMessage {
                    origin: Vec2::new(tx, -182.0),
                    spread: Vec2::new(8.0, 4.0),
                    count: 2,
                    shape: ParticleShape::Diamond,
                    colors: vec![
                        Color::srgba(1.0, 0.72, 0.22, 0.92),
                        Color::srgba(1.0, 0.42, 0.12, 0.85),
                    ],
                    speed_min: 22.0,
                    speed_max: 56.0,
                    angle_min_rad: PI * 0.34,
                    angle_max_rad: PI * 0.66,
                    gravity: Vec2::new(0.0, 16.0),
                    lifetime_min: 0.9,
                    lifetime_max: 1.8,
                    start_scale: 0.42,
                    end_scale: 0.10,
                    z_depth: -244.0,
                });
            }
            state.firefly_timer += dt;
            if state.firefly_timer >= 0.45 {
                state.firefly_timer = 0.0;
                bursts.write(ParticleBurstMessage {
                    origin: Vec2::new((time.elapsed_secs() * 47.0).sin() * 340.0, -238.0),
                    spread: Vec2::new(26.0, 12.0),
                    count: 1,
                    shape: ParticleShape::Star,
                    colors: vec![
                        Color::srgba(0.92, 0.98, 0.56, 0.85),
                        Color::srgba(0.68, 0.96, 0.44, 0.75),
                    ],
                    speed_min: 8.0,
                    speed_max: 22.0,
                    angle_min_rad: 0.0,
                    angle_max_rad: TAU,
                    gravity: Vec2::new(0.0, 6.0),
                    lifetime_min: 1.8,
                    lifetime_max: 3.4,
                    start_scale: 0.42,
                    end_scale: 0.10,
                    z_depth: -242.0,
                });
            }
        }
    }

    // 2. Answer feedback: royal castle firework salvos vs cool moat mist.
    for ev in answer_events.read() {
        if ev.evaluation.is_correct {
            state.celebration_aura = 1.0;
            for (fx, fy, c1, c2) in [
                (
                    -220.0,
                    150.0,
                    Color::srgba(1.0, 0.88, 0.32, 1.0),
                    Color::srgba(1.0, 0.34, 0.24, 0.92),
                ),
                (
                    220.0,
                    168.0,
                    Color::srgba(0.46, 0.78, 1.0, 1.0),
                    Color::srgba(1.0, 0.90, 0.42, 0.95),
                ),
                (
                    0.0,
                    224.0,
                    Color::srgba(1.0, 0.52, 0.62, 1.0),
                    Color::srgba(1.0, 0.92, 0.36, 0.95),
                ),
            ] {
                bursts.write(ParticleBurstMessage {
                    origin: Vec2::new(fx, fy),
                    spread: Vec2::new(14.0, 14.0),
                    count: 26,
                    shape: ParticleShape::Star,
                    colors: vec![c1, c2],
                    speed_min: 60.0,
                    speed_max: 220.0,
                    angle_min_rad: 0.0,
                    angle_max_rad: TAU,
                    gravity: Vec2::new(0.0, -95.0),
                    lifetime_min: 1.1,
                    lifetime_max: 2.1,
                    start_scale: 0.95,
                    end_scale: 0.12,
                    z_depth: -235.0,
                });
            }
        } else {
            state.wrong_dim = 1.0;
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(0.0, -180.0),
                spread: Vec2::new(280.0, 24.0),
                count: 24,
                shape: ParticleShape::Circle,
                colors: vec![
                    Color::srgba(0.68, 0.76, 0.90, 0.52),
                    Color::srgba(0.48, 0.56, 0.72, 0.38),
                ],
                speed_min: 18.0,
                speed_max: 62.0,
                angle_min_rad: 0.0,
                angle_max_rad: PI,
                gravity: Vec2::new(0.0, -14.0),
                lifetime_min: 1.4,
                lifetime_max: 2.6,
                start_scale: 2.2,
                end_scale: 0.75,
                z_depth: -232.0,
            });
        }
    }
}
