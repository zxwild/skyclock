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

use crate::desert_shaders::{DesertMoonMaterial, DesertMoonUniform};
use crate::north_pole_shaders::{
    NorthPoleAuroraMaterial, NorthPoleAuroraUniform, NorthPoleIceMaterial, NorthPoleIceUniform,
    NorthPoleSnowMaterial, NorthPoleSnowUniform, NorthPoleWaterMaterial,
};
use crate::particles::{ParticleBurstMessage, ParticleShape};
use crate::sky_shader::{DiurnalSkyMaterial, DiurnalSkyPalette, blend_phase_color};
use crate::svg_geometry::{build_star_mesh, build_svg_polygon_mesh};

pub const NORTH_POLE_SCENE_ID: &str = "north_pole";

const SKY_W: f32 = 2400.0;
const SKY_H: f32 = 1080.0;
const ARC_RX: f32 = 345.0;
const ARC_RY: f32 = 286.0;
const HORIZON_Y: f32 = 28.0;

/// Diurnal WGSL sky palette tailored for the magical Arctic North Pole world.
pub const NORTH_POLE_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.34, 0.52, 0.84],
    zenith_day: [0.16, 0.54, 0.90],
    zenith_evening: [0.22, 0.16, 0.46],
    zenith_night: [0.02, 0.05, 0.16],
    horizon_morning: [0.98, 0.78, 0.84],
    horizon_day: [0.80, 0.95, 1.00],
    horizon_evening: [0.72, 0.42, 0.70],
    horizon_night: [0.06, 0.17, 0.30],
    sun_glow_morning: [1.0, 0.84, 0.72],
    sun_glow_day: [1.0, 0.97, 0.84],
    sun_glow_evening: [0.96, 0.56, 0.70],
    star_intensity: 1.0,
    heat_shimmer: 0.0,
    cloud_density: 0.32,
};

/// Frosty arctic-sapphire & crystal-silver clock theme paired with the North Pole world.
pub fn north_pole_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.36, 0.66, 0.86),
        bezel_metallic: 0.74,
        face_color: Color::srgb(0.97, 0.99, 1.00),
        inner_ring_color: Color::srgb(0.80, 0.92, 0.99),
        major_tick_color: Color::srgb(0.10, 0.20, 0.40),
        minor_tick_color: Color::srgb(0.42, 0.58, 0.74),
        hour_numeral_color: Color::srgb(0.09, 0.18, 0.38),
        minute_numeral_color: Color::srgb(0.76, 0.20, 0.24),
        hour_hand_color: Color::srgb(0.10, 0.22, 0.44),
        minute_hand_color: Color::srgb(0.16, 0.46, 0.72),
        second_hand_color: Color::srgb(0.92, 0.22, 0.26),
        hour_hand_hint_color: Color::srgb(0.90, 0.26, 0.26),
        minute_hand_hint_color: Color::srgb(0.12, 0.56, 0.80),
        second_hand_hint_color: Color::srgb(0.16, 0.74, 0.56),
        center_cap_color: Color::srgb(0.92, 0.26, 0.28),
        hour_sector_color: Color::srgba(0.24, 0.86, 0.68, 0.30),
        minute_arc_color: Color::srgba(0.20, 0.64, 0.94, 0.38),
        spin_glint_color: Color::srgba(0.56, 1.0, 0.86, 0.84),
    }
}

/// World 7: North Pole — WGSL dancing Aurora Borealis curtains, crystalline icebergs,
/// reflective Arctic sea with friendly narwhal, sparkling snowdrifts, glowing snow-block igloo,
/// festive pine trees, polar bear cub, North Pole signpost, penguin in knit hat, and snowy owl!
pub struct NorthPoleScenePlugin;

impl ClockScenePlugin for NorthPoleScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(NORTH_POLE_SCENE_ID),
            title_i18n_key: "scene-north_pole-title".to_string(),
            description_i18n_key: "scene-north_pole-desc".to_string(),
            music_profile_id: "north_pole".to_string(),
            accent_rgb: [0.32, 0.84, 0.80],
        }
    }

    fn build_scene(&self, app: &mut App) {
        app.init_resource::<NorthPoleState>()
            .init_resource::<Assets<NorthPoleAuroraMaterial>>()
            .init_resource::<Assets<NorthPoleIceMaterial>>()
            .init_resource::<Assets<NorthPoleWaterMaterial>>()
            .init_resource::<Assets<NorthPoleSnowMaterial>>()
            .init_resource::<Assets<DesertMoonMaterial>>()
            .add_systems(
                Update,
                (
                    spawn_north_pole_scene,
                    animate_north_pole_sky_and_celestials,
                    animate_north_pole_shaders_and_lights,
                    animate_north_pole_creatures_and_life,
                ),
            )
            .add_systems(
                PostUpdate,
                emit_north_pole_particles_and_feedback.before(crate::particles::ParticleSpawnSet),
            );
    }
}

#[derive(Resource, Default)]
struct NorthPoleState {
    snow_timer: f32,
    celebration_aura: f32,
    joy_hop: f32,
    blizzard_gust: f32,
}

#[derive(Component)]
struct PolarSkyBackdrop;

#[derive(Component)]
struct PolarSunHalo;

#[derive(Component)]
struct PolarSunCorona;

#[derive(Component)]
struct PolarSunDisc;

#[derive(Component)]
struct PolarMoonDisc;

#[derive(Component)]
struct PolarAuroraSheet;

#[derive(Component)]
struct PolarWaterSheet;

#[derive(Component)]
struct PolarSnowSurface {
    drift_scale: f32,
    has_lantern_pools: bool,
}

#[derive(Component)]
struct PolarIceSurface {
    is_igloo: bool,
    detail_scale: f32,
}

#[derive(Component)]
struct IglooDoorwayGlow;

#[derive(Component)]
struct PolarLanternHalo {
    phase: f32,
    max_alpha: f32,
}

#[derive(Component)]
struct TreeFairyBulb {
    base_rgb: [f32; 3],
    phase: f32,
}

#[derive(Component)]
struct PolarBearCub {
    base_y: f32,
}

#[derive(Component)]
struct BearWavingPaw;

#[derive(Component)]
struct PolarPenguinBuddy {
    base_y: f32,
}

#[derive(Component)]
struct SnowyOwlHead;

#[derive(Component)]
struct ArcticNarwhal {
    base_x: f32,
    base_y: f32,
}

#[derive(Component)]
struct DriftIceFloe {
    base_x: f32,
    base_y: f32,
    phase: f32,
}

#[derive(Component)]
struct IglooChimneyPuff {
    base_x: f32,
    base_y: f32,
    phase: f32,
}

/// Builds a sculpted multi-faceted Arctic iceberg mesh (`y = 0` at waterline up to `height`)
/// with top-down UVs (`v = 0` at summit, `v = 1` at waterline) for `north_pole_ice.wgsl`.
pub fn build_iceberg_mesh(width: f32, height: f32, cols: usize, rows: usize, seed: f32) -> Mesh {
    let cols = cols.max(6);
    let rows = rows.max(6);
    let half_w = width * 0.5;
    let mut positions = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut normals = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut uvs = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut indices = Vec::with_capacity(cols * rows * 6);

    for r in 0..=rows {
        let v = r as f32 / rows as f32; // 0 = summit, 1 = waterline
        let t = 1.0 - v; // 1 = top, 0 = bottom
        // Sharp angular crystalline iceberg silhouette tapering linearly to a jagged peak with side ledges.
        let linear_taper = 0.03 + 0.97 * (0.72 * v + 0.28 * v * v);
        let ledge = if v > 0.35 && v < 0.78 {
            ((v - 0.35) * PI / 0.43).sin() * 0.14
        } else {
            0.0
        };
        let row_hw = half_w * (linear_taper + ledge).min(1.05);
        let y_base = t * height;
        let peak_shift = (seed * 1.7).sin() * half_w * 0.16 * t;

        for c in 0..=cols {
            let u = c as f32 / cols as f32;
            let x = (u * 2.0 - 1.0) * row_hw + peak_shift;
            // Subtle stepped glacial side-shoulders near lower-middle slopes.
            let shoulder_y = (1.0 - v) * (u * PI * 2.0 + seed).sin() * 5.0 * (1.0 - t);
            positions.push([x, (y_base + shoulder_y).max(0.0), 0.0]);
            normals.push([0.0, 0.0, 1.0]);
            uvs.push([u, v]);
        }
    }

    let stride = cols + 1;
    for r in 0..rows {
        for c in 0..cols {
            let i0 = (r * stride + c) as u32;
            let i1 = i0 + 1;
            let i2 = i0 + stride as u32;
            let i3 = i2 + 1;
            indices.extend_from_slice(&[i0, i2, i1, i1, i2, i3]);
        }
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

/// Builds a rounded hemispherical snow-block igloo dome mesh (`y = 0` base up to `height` crown)
/// with top-down UVs (`v = 0` crown, `v = 1` base) for `north_pole_ice.wgsl` (mode 1).
pub fn build_igloo_dome_mesh(width: f32, height: f32, cols: usize, rows: usize) -> Mesh {
    let cols = cols.max(8);
    let rows = rows.max(6);
    let half_w = width * 0.5;
    let mut positions = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut normals = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut uvs = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut indices = Vec::with_capacity(cols * rows * 6);

    for r in 0..=rows {
        let v = r as f32 / rows as f32; // 0 = crown, 1 = base
        let angle = v * PI * 0.5; // 0 at top, PI/2 at bottom
        let y = angle.cos() * height;
        let row_hw = half_w * angle.sin().max(0.04);
        for c in 0..=cols {
            let u = c as f32 / cols as f32;
            let x = (u * 2.0 - 1.0) * row_hw;
            positions.push([x, y, 0.0]);
            normals.push([0.0, 0.0, 1.0]);
            uvs.push([u, v]);
        }
    }

    let stride = cols + 1;
    for r in 0..rows {
        for c in 0..cols {
            let i0 = (r * stride + c) as u32;
            let i1 = i0 + 1;
            let i2 = i0 + stride as u32;
            let i3 = i2 + 1;
            indices.extend_from_slice(&[i0, i2, i1, i1, i2, i3]);
        }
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

/// Builds a smooth polar snow-shelf ribbon mesh with top-down UVs (`v = 0` along ridge crest,
/// `v = 1` at `bottom_y`) matching `north_pole_snow.wgsl`.
pub fn build_polar_shelf_mesh(
    width: f32,
    bottom_y: f32,
    segments: usize,
    height_fn: impl Fn(f32) -> f32,
) -> Mesh {
    let segs = segments.max(8);
    let half_w = width * 0.5;
    let mut positions = Vec::with_capacity((segs + 1) * 2);
    let mut normals = Vec::with_capacity((segs + 1) * 2);
    let mut uvs = Vec::with_capacity((segs + 1) * 2);
    let mut indices = Vec::with_capacity(segs * 6);

    for i in 0..=segs {
        let u = i as f32 / segs as f32;
        let x = -half_w + u * width;
        let top_y = height_fn(u);

        // Top vertex (v = 0.0)
        positions.push([x, top_y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([u, 0.0]);

        // Bottom vertex (v = 1.0)
        positions.push([x, bottom_y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([u, 1.0]);
    }

    for i in 0..segs as u32 {
        let b = i * 2;
        indices.extend_from_slice(&[b, b + 1, b + 2, b + 2, b + 1, b + 3]);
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

/// Builds a soft radial glow disc (white center alpha=1 -> rim alpha=0) for Sun, lanterns & igloo warmth.
pub fn build_polar_glow_mesh(radius: f32, segments: usize) -> Mesh {
    let segs = segments.max(12);
    let mut positions = Vec::with_capacity(segs + 2);
    let mut normals = Vec::with_capacity(segs + 2);
    let mut uvs = Vec::with_capacity(segs + 2);
    let mut colors = Vec::with_capacity(segs + 2);
    let mut indices = Vec::with_capacity(segs * 3);

    positions.push([0.0, 0.0, 0.0]);
    normals.push([0.0, 0.0, 1.0]);
    uvs.push([0.5, 0.5]);
    colors.push([1.0, 1.0, 1.0, 1.0]);

    for i in 0..=segs {
        let a = (i as f32 / segs as f32) * TAU;
        let (s, c) = a.sin_cos();
        positions.push([c * radius, s * radius, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([0.5 + 0.5 * c, 0.5 - 0.5 * s]);
        colors.push([1.0, 1.0, 1.0, 0.0]);
    }

    for i in 0..segs as u32 {
        indices.extend_from_slice(&[0, i + 1, i + 2]);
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

#[allow(clippy::too_many_arguments)]
fn spawn_north_pole_scene(
    mut commands: Commands,
    mut spawn_events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut moon_mats: ResMut<Assets<DesertMoonMaterial>>,
    mut aurora_mats: ResMut<Assets<NorthPoleAuroraMaterial>>,
    mut ice_mats: ResMut<Assets<NorthPoleIceMaterial>>,
    mut water_mats: ResMut<Assets<NorthPoleWaterMaterial>>,
    mut snow_mats: ResMut<Assets<NorthPoleSnowMaterial>>,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
    mut state: ResMut<NorthPoleState>,
) {
    let should_spawn = spawn_events
        .read()
        .any(|ev| ev.0.as_str() == NORTH_POLE_SCENE_ID);
    if !should_spawn {
        return;
    }

    *theme = north_pole_clock_theme();
    *extras = ClockVisualExtras {
        hand_style: ClockHandStyle::FrostCrystal,
        dial_style: ClockDialStyle::FrostCrystal,
        night_face_backlight: LinearRgba::rgb(0.32, 0.38, 0.42),
        ..default()
    };
    *state = NorthPoleState::default();
    let layer = RenderLayers::layer(SCENE_2D_LAYER);

    let glow_unit = meshes.add(build_polar_glow_mesh(1.0, 32));
    let pine_tier_mesh = meshes.add(build_svg_polygon_mesh(
        "M -42 0 Q -18 28 0 54 Q 18 28 42 0 Q 20 -6 0 -2 Q -20 -6 -42 0 Z",
        6,
    ));
    let pine_snow_cap_mesh = meshes.add(build_svg_polygon_mesh(
        "M -28 18 Q -12 36 0 54 Q 12 36 28 18 Q 14 26 0 22 Q -14 26 -28 18 Z",
        6,
    ));

    commands
        .spawn((
            Name::new("NorthPoleSceneRoot"),
            SceneRoot,
            Transform::default(),
            Visibility::Visible,
            layer.clone(),
        ))
        .with_children(|root| {
            // -----------------------------------------------------------------
            // 1. WGSL Diurnal Polar Sky Backdrop
            // -----------------------------------------------------------------
            let sky_mat = sky_mats.add(DiurnalSkyMaterial::default());
            root.spawn((
                PolarSkyBackdrop,
                Mesh2d(meshes.add(Rectangle::new(SKY_W, SKY_H))),
                MeshMaterial2d(sky_mat),
                Transform::from_xyz(0.0, 0.0, -10.0),
                layer.clone(),
            ));

            // -----------------------------------------------------------------
            // 2. Arctic Sun (Halo + Rotating Corona + Disc) & Crescent Moon (DesertMoonMaterial)
            // -----------------------------------------------------------------
            root.spawn((
                PolarSunHalo,
                Mesh2d(glow_unit.clone()),
                MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                    1.0, 0.94, 0.72, 0.42,
                )))),
                Transform::from_xyz(0.0, 240.0, -8.8).with_scale(Vec3::splat(134.0)),
                layer.clone(),
            ));
            root.spawn((
                PolarSunCorona,
                Mesh2d(meshes.add(build_star_mesh(12, 66.0, 44.0))),
                MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                    1.0, 0.92, 0.58, 0.44,
                )))),
                Transform::from_xyz(0.0, 240.0, -8.5),
                layer.clone(),
            ));
            root.spawn((
                PolarSunDisc,
                Mesh2d(meshes.add(Circle::new(38.0))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.98, 0.84))),
                ),
                Transform::from_xyz(0.0, 240.0, -8.2),
                layer.clone(),
            ));

            let moon_mat = moon_mats.add(DesertMoonMaterial {
                data: DesertMoonUniform {
                    base_color: LinearRgba::rgb(0.95, 0.98, 1.0),
                    halo_color: LinearRgba::rgb(0.42, 0.88, 0.94),
                    params: Vec4::new(0.0, 0.0, 1.0, 0.0),
                },
            });
            root.spawn((
                PolarMoonDisc,
                Mesh2d(meshes.add(Rectangle::new(150.0, 150.0))),
                MeshMaterial2d(moon_mat),
                Transform::from_xyz(0.0, -240.0, -8.2),
                layer.clone(),
            ));

            // -----------------------------------------------------------------
            // 3. Full-Sky Dancing WGSL Aurora Borealis Curtains
            // -----------------------------------------------------------------
            let aurora_mat = aurora_mats.add(NorthPoleAuroraMaterial {
                data: NorthPoleAuroraUniform {
                    aurora_low: LinearRgba::rgb(0.14, 0.98, 0.66),
                    aurora_mid: LinearRgba::rgb(0.18, 0.78, 0.98),
                    aurora_high: LinearRgba::rgb(0.68, 0.36, 0.98),
                    params: Vec4::new(0.0, 0.0, 0.0, 1.0),
                },
            });
            root.spawn((
                PolarAuroraSheet,
                Mesh2d(meshes.add(Rectangle::new(1680.0, 440.0))),
                MeshMaterial2d(aurora_mat),
                Transform::from_xyz(0.0, 165.0, -7.4),
                layer.clone(),
            ));

            // -----------------------------------------------------------------
            // 4. Reflective WGSL Arctic Ocean + Distant Snow-Capped Glacier Ridge
            // -----------------------------------------------------------------
            let far_snow_mat = snow_mats.add(NorthPoleSnowMaterial {
                data: NorthPoleSnowUniform {
                    style: Vec4::new(0.0, 0.0, 1.8, 0.0),
                    ..default()
                },
            });
            let far_ridge = build_polar_shelf_mesh(SKY_W, -230.0, 56, |u| {
                -142.0
                    + 34.0 * (u * TAU * 2.2 + 0.6).sin().abs()
                    + 18.0 * (u * TAU * 5.0 + 1.2).cos()
            });
            root.spawn((
                PolarSnowSurface {
                    drift_scale: 1.8,
                    has_lantern_pools: false,
                },
                Mesh2d(meshes.add(far_ridge)),
                MeshMaterial2d(far_snow_mat),
                Transform::from_xyz(0.0, 0.0, -6.9),
                layer.clone(),
            ));

            let water_mat = water_mats.add(NorthPoleWaterMaterial::default());
            root.spawn((
                PolarWaterSheet,
                Mesh2d(meshes.add(Rectangle::new(SKY_W, 175.0))),
                MeshMaterial2d(water_mat),
                Transform::from_xyz(0.0, -215.0, -6.2),
                layer.clone(),
            ));

            // -----------------------------------------------------------------
            // 5. Four Faceted Crystalline WGSL Icebergs on Outer Flanks
            // -----------------------------------------------------------------
            let iceberg_specs: [(f32, f32, f32, f32, f32, f32); 4] = [
                (-548.0, -232.0, 270.0, 255.0, -5.6, 1.2),
                (-365.0, -228.0, 168.0, 152.0, -5.5, 2.7),
                (538.0, -232.0, 280.0, 268.0, -5.6, 4.1),
                (352.0, -228.0, 172.0, 148.0, -5.5, 5.8),
            ];
            for (ix, iy, w, h, z, seed) in iceberg_specs {
                let ice_mat = ice_mats.add(NorthPoleIceMaterial {
                    data: NorthPoleIceUniform {
                        style: Vec4::new(0.0, 1.0, 0.0, 0.0),
                        ..default()
                    },
                });
                root.spawn((
                    PolarIceSurface {
                        is_igloo: false,
                        detail_scale: 1.0,
                    },
                    Mesh2d(meshes.add(build_iceberg_mesh(w, h, 10, 8, seed))),
                    MeshMaterial2d(ice_mat),
                    Transform::from_xyz(ix, iy, z),
                    layer.clone(),
                ));
            }

            // -----------------------------------------------------------------
            // 6. Friendly Arctic Narwhal & Floating Ice Floes in the Polar Sea
            // -----------------------------------------------------------------
            for &(fx, fy, fw, ph) in &[
                (268.0_f32, -214.0_f32, 68.0_f32, 0.4_f32),
                (-205.0, -172.0, 52.0, 2.6),
            ] {
                root.spawn((
                    DriftIceFloe {
                        base_x: fx,
                        base_y: fy,
                        phase: ph,
                    },
                    Mesh2d(meshes.add(build_svg_polygon_mesh(
                        "M -36 0 Q -26 8 0 9 Q 26 8 36 0 Q 22 -4 0 -5 Q -22 -4 -36 0 Z",
                        6,
                    ))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.88, 0.96, 1.0))),
                    ),
                    Transform::from_xyz(fx, fy, -5.1).with_scale(Vec3::new(fw / 72.0, 0.9, 1.0)),
                    layer.clone(),
                ));
            }

            // Friendly baby narwhal swimming cleanly in the open Arctic bay with a foamy waterline!
            root.spawn((
                ArcticNarwhal {
                    base_x: -242.0,
                    base_y: -232.0,
                },
                Transform::from_xyz(-242.0, -232.0, -5.0),
                Visibility::Visible,
                layer.clone(),
            ))
            .with_children(|n| {
                // Playful raised tail fluke splashing behind the narwhal
                n.spawn((
                    Mesh2d(meshes.add(build_svg_polygon_mesh(
                        "M -34 1 Q -42 9 -48 16 Q -37 15 -30 9 Q -28 16 -22 18 Q -24 8 -26 1 Z",
                        6,
                    ))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.30, 0.52, 0.74))),
                    ),
                    Transform::from_xyz(0.0, 0.0, -0.02),
                    layer.clone(),
                ));
                // Rounded friendly narwhal body arching out of the water
                n.spawn((
                    Mesh2d(meshes.add(build_svg_polygon_mesh(
                        "M -28 0 Q -24 21 -2 23 Q 18 22 25 11 Q 27 5 26 0 Z",
                        8,
                    ))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.34, 0.58, 0.80))),
                    ),
                    Transform::default(),
                    layer.clone(),
                ));
                // Soft pale spotted belly & cheerful cheek
                n.spawn((
                    Mesh2d(meshes.add(build_svg_polygon_mesh(
                        "M -14 0 Q -8 10 8 10 Q 20 8 23 0 Z",
                        6,
                    ))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.78, 0.90, 0.96))),
                    ),
                    Transform::from_xyz(0.0, 0.0, 0.02),
                    layer.clone(),
                ));
                // Graceful cream-gold spiral tusk
                n.spawn((
                    Mesh2d(meshes.add(build_svg_polygon_mesh("M 0 -2 L 28 11 L 1 3 Z", 2))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.98, 0.88, 0.56))),
                    ),
                    Transform::from_xyz(22.0, 11.0, 0.04),
                    layer.clone(),
                ));
                // Friendly dark eye with bright sparkle highlight & rosy cheek
                n.spawn((
                    Mesh2d(meshes.add(Circle::new(2.5))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.08, 0.12, 0.22))),
                    ),
                    Transform::from_xyz(14.0, 12.0, 0.06),
                    layer.clone(),
                ));
                n.spawn((
                    Mesh2d(meshes.add(Circle::new(0.9))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.98, 0.99, 1.0))),
                    ),
                    Transform::from_xyz(14.8, 12.8, 0.07),
                    layer.clone(),
                ));
                n.spawn((
                    Mesh2d(meshes.add(Circle::new(2.6))),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                        1.0, 0.64, 0.70, 0.55,
                    )))),
                    Transform::from_xyz(16.5, 7.5, 0.06),
                    layer.clone(),
                ));
                // Crisp foamy Arctic water-ripple crest wrapping the waterline so the narwhal sits IN the sea!
                n.spawn((
                    Mesh2d(meshes.add(build_svg_polygon_mesh(
                        "M -50 1 Q -28 5 -10 1 Q 10 5 32 1 Q 22 -4 4 -2 Q -22 -5 -50 1 Z",
                        8,
                    ))),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                        0.76, 0.92, 1.0, 0.85,
                    )))),
                    Transform::from_xyz(0.0, -0.5, 0.10),
                    layer.clone(),
                ));
            });

            // -----------------------------------------------------------------
            // 7. Sparkling Foreground Polar Snow Shelf (WGSL NorthPoleSnowMaterial)
            // -----------------------------------------------------------------
            let shelf_mat = snow_mats.add(NorthPoleSnowMaterial {
                data: NorthPoleSnowUniform {
                    style: Vec4::new(0.0, 0.0, 1.0, 0.0),
                    ..default()
                },
            });
            let shelf = build_polar_shelf_mesh(SKY_W, -440.0, 72, |u| {
                -252.0 + 18.0 * (u * TAU * 1.6 + 0.35).sin() + 8.0 * (u * TAU * 3.8).cos()
            });
            root.spawn((
                PolarSnowSurface {
                    drift_scale: 1.0,
                    has_lantern_pools: true,
                },
                Mesh2d(meshes.add(shelf)),
                MeshMaterial2d(shelf_mat),
                Transform::from_xyz(0.0, 0.0, -4.2),
                layer.clone(),
            ));

            // -----------------------------------------------------------------
            // 8. Left Camp: Snow-Laden Pine Trees with Night Fairy Lights,
            //    Glowing Snow-Block Igloo, Chimney Smoke & Polar Bear Cub!
            // -----------------------------------------------------------------
            let tree_specs: [(f32, f32, f32); 2] = [(-548.0, -258.0, 1.05), (-496.0, -254.0, 0.78)];
            let bulb_palette: [[f32; 3]; 4] = [
                [1.00, 0.86, 0.30],
                [1.00, 0.42, 0.46],
                [0.30, 0.94, 0.76],
                [0.44, 0.82, 1.00],
            ];
            for (t_idx, (tx, ty, sc)) in tree_specs.into_iter().enumerate() {
                root.spawn((
                    Transform::from_xyz(tx, ty, -3.7 + t_idx as f32 * 0.05)
                        .with_scale(Vec3::splat(sc)),
                    Visibility::Visible,
                    layer.clone(),
                ))
                .with_children(|tree| {
                    // Warm pine trunk
                    tree.spawn((
                        Mesh2d(meshes.add(Rectangle::new(14.0, 28.0))),
                        MeshMaterial2d(
                            color_mats
                                .add(ColorMaterial::from_color(Color::srgb(0.36, 0.24, 0.16))),
                        ),
                        Transform::from_xyz(0.0, 12.0, 0.0),
                        layer.clone(),
                    ));
                    for tier in 0..3 {
                        let y = 22.0 + tier as f32 * 30.0;
                        let s = 1.0 - tier as f32 * 0.20;
                        tree.spawn((
                            Mesh2d(pine_tier_mesh.clone()),
                            MeshMaterial2d(
                                color_mats
                                    .add(ColorMaterial::from_color(Color::srgb(0.12, 0.36, 0.34))),
                            ),
                            Transform::from_xyz(0.0, y, 0.04 + tier as f32 * 0.02)
                                .with_scale(Vec3::splat(s)),
                            layer.clone(),
                        ));
                        tree.spawn((
                            Mesh2d(pine_snow_cap_mesh.clone()),
                            MeshMaterial2d(
                                color_mats
                                    .add(ColorMaterial::from_color(Color::srgb(0.94, 0.98, 1.0))),
                            ),
                            Transform::from_xyz(0.0, y, 0.06 + tier as f32 * 0.02)
                                .with_scale(Vec3::splat(s)),
                            layer.clone(),
                        ));
                    }
                    // Cozy festive fairy-light bulbs glowing warmly on twilight & night!
                    for (b_i, &(bx, by)) in [
                        (-22.0_f32, 34.0_f32),
                        (18.0, 42.0),
                        (-12.0, 64.0),
                        (14.0, 76.0),
                        (0.0, 102.0),
                    ]
                    .iter()
                    .enumerate()
                    {
                        let rgb = bulb_palette[(b_i + t_idx) % bulb_palette.len()];
                        tree.spawn((
                            TreeFairyBulb {
                                base_rgb: rgb,
                                phase: (t_idx * 5 + b_i) as f32 * 1.1,
                            },
                            Mesh2d(meshes.add(Circle::new(3.6))),
                            MeshMaterial2d(color_mats.add(ColorMaterial::from_color(
                                Color::srgba(rgb[0], rgb[1], rgb[2], 0.0),
                            ))),
                            Transform::from_xyz(bx, by, 0.14),
                            layer.clone(),
                        ));
                    }
                });
            }

            // Cozy WGSL snow-block igloo (x = -414, y = -260) with glowing hearth doorway & chimney wisps!
            let igx = -414.0;
            let igy = -260.0;
            let igloo_mat = ice_mats.add(NorthPoleIceMaterial {
                data: NorthPoleIceUniform {
                    style: Vec4::new(1.0, 1.0, 0.0, 0.0),
                    ..default()
                },
            });
            let igloo_tunnel_mat = ice_mats.add(NorthPoleIceMaterial {
                data: NorthPoleIceUniform {
                    style: Vec4::new(1.0, 0.72, 0.0, 0.0),
                    ..default()
                },
            });
            root.spawn((
                PolarIceSurface {
                    is_igloo: true,
                    detail_scale: 1.0,
                },
                Mesh2d(meshes.add(build_igloo_dome_mesh(156.0, 92.0, 18, 12))),
                MeshMaterial2d(igloo_mat),
                Transform::from_xyz(igx, igy, -3.5),
                layer.clone(),
            ));
            // Igloo entrance tunnel dome
            root.spawn((
                PolarIceSurface {
                    is_igloo: true,
                    detail_scale: 0.72,
                },
                Mesh2d(meshes.add(build_igloo_dome_mesh(62.0, 48.0, 12, 8))),
                MeshMaterial2d(igloo_tunnel_mat),
                Transform::from_xyz(igx + 42.0, igy, -3.3),
                layer.clone(),
            ));
            // Warm glowing arched doorway
            root.spawn((
                IglooDoorwayGlow,
                Mesh2d(meshes.add(build_svg_polygon_mesh(
                    "M -19 0 Q -17 32 0 35 Q 17 32 19 0 Z",
                    10,
                ))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.84, 0.36))),
                ),
                Transform::from_xyz(igx + 42.0, igy, -3.15),
                layer.clone(),
            ));
            // Radial golden hearth glow radiating onto the surrounding snow at dusk/night!
            root.spawn((
                PolarLanternHalo {
                    phase: 0.5,
                    max_alpha: 0.62,
                },
                Mesh2d(glow_unit.clone()),
                MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                    1.0, 0.80, 0.30, 0.0,
                )))),
                Transform::from_xyz(igx + 42.0, igy + 20.0, -3.05).with_scale(Vec3::splat(78.0)),
                layer.clone(),
            ));
            // Cozy rising chimney smoke wisps above the igloo crown
            for i in 0..3 {
                root.spawn((
                    IglooChimneyPuff {
                        base_x: igx - 6.0,
                        base_y: igy + 92.0,
                        phase: i as f32 * 0.33,
                    },
                    Mesh2d(meshes.add(Circle::new(9.0))),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                        0.96, 0.98, 1.0, 0.32,
                    )))),
                    Transform::from_xyz(igx - 6.0, igy + 98.0, -3.2),
                    layer.clone(),
                ));
            }

            // Adorable fluffy Polar Bear Cub in a cozy turquoise scarf waving beside the igloo!
            let bear_x = -326.0;
            let bear_y = -244.0;
            root.spawn((
                PolarBearCub { base_y: bear_y },
                Transform::from_xyz(bear_x, bear_y, -2.9),
                Visibility::Visible,
                layer.clone(),
            ))
            .with_children(|b| {
                // Chubby snow-white body
                b.spawn((
                    Mesh2d(meshes.add(Ellipse::new(24.0, 26.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.96, 0.98, 1.0))),
                    ),
                    Transform::from_xyz(0.0, -4.0, 0.0),
                    layer.clone(),
                ));
                // Little feet
                for fx in [-11.0_f32, 11.0] {
                    b.spawn((
                        Mesh2d(meshes.add(Ellipse::new(9.0, 6.0))),
                        MeshMaterial2d(
                            color_mats
                                .add(ColorMaterial::from_color(Color::srgb(0.88, 0.93, 0.98))),
                        ),
                        Transform::from_xyz(fx, -26.0, 0.02),
                        layer.clone(),
                    ));
                }
                // Friendly waving right paw
                b.spawn((
                    BearWavingPaw,
                    Mesh2d(meshes.add(Ellipse::new(7.5, 13.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.94, 0.97, 1.0))),
                    ),
                    Transform::from_xyz(22.0, 4.0, 0.04)
                        .with_rotation(Quat::from_rotation_z(-0.55)),
                    layer.clone(),
                ));
                // Cozy turquoise knitted scarf + dangling tail
                b.spawn((
                    Mesh2d(meshes.add(Rectangle::new(34.0, 8.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.18, 0.78, 0.76))),
                    ),
                    Transform::from_xyz(0.0, 12.0, 0.08),
                    layer.clone(),
                ));
                b.spawn((
                    Mesh2d(meshes.add(Rectangle::new(8.0, 16.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.16, 0.72, 0.70))),
                    ),
                    Transform::from_xyz(-12.0, 3.0, 0.09)
                        .with_rotation(Quat::from_rotation_z(0.18)),
                    layer.clone(),
                ));
                // Round polar bear head + cute round ears
                b.spawn((
                    Mesh2d(meshes.add(Circle::new(18.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.98, 0.99, 1.0))),
                    ),
                    Transform::from_xyz(0.0, 28.0, 0.06),
                    layer.clone(),
                ));
                for ex in [-13.0_f32, 13.0] {
                    b.spawn((
                        Mesh2d(meshes.add(Circle::new(6.2))),
                        MeshMaterial2d(
                            color_mats.add(ColorMaterial::from_color(Color::srgb(0.94, 0.97, 1.0))),
                        ),
                        Transform::from_xyz(ex, 42.0, 0.04),
                        layer.clone(),
                    ));
                    b.spawn((
                        Mesh2d(meshes.add(Circle::new(3.2))),
                        MeshMaterial2d(
                            color_mats
                                .add(ColorMaterial::from_color(Color::srgb(0.94, 0.76, 0.80))),
                        ),
                        Transform::from_xyz(ex, 42.0, 0.05),
                        layer.clone(),
                    ));
                }
                // Snout, shiny dark nose & sweet rosy cheeks + eyes
                b.spawn((
                    Mesh2d(meshes.add(Ellipse::new(8.5, 6.2))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.92, 0.95, 0.99))),
                    ),
                    Transform::from_xyz(0.0, 23.0, 0.08),
                    layer.clone(),
                ));
                b.spawn((
                    Mesh2d(meshes.add(Ellipse::new(4.2, 3.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.12, 0.14, 0.22))),
                    ),
                    Transform::from_xyz(0.0, 25.0, 0.10),
                    layer.clone(),
                ));
                for ex in [-6.5_f32, 6.5] {
                    b.spawn((
                        Mesh2d(meshes.add(Circle::new(2.2))),
                        MeshMaterial2d(
                            color_mats
                                .add(ColorMaterial::from_color(Color::srgb(0.10, 0.12, 0.20))),
                        ),
                        Transform::from_xyz(ex, 31.0, 0.10),
                        layer.clone(),
                    ));
                    b.spawn((
                        Mesh2d(meshes.add(Circle::new(3.4))),
                        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                            1.0, 0.62, 0.68, 0.55,
                        )))),
                        Transform::from_xyz(ex * 1.55, 25.5, 0.09),
                        layer.clone(),
                    ));
                }
            });

            // -----------------------------------------------------------------
            // 9. Right Shore: Candy-Striped North Pole Signpost with Hanging Lantern,
            //    Cute Penguin in Red Knit Hat & Scarf, and Snowy Owl on Post!
            // -----------------------------------------------------------------
            let px = 442.0;
            let py = -258.0;
            for i in 0..7 {
                let stripe_col = if i % 2 == 0 {
                    Color::srgb(0.92, 0.22, 0.26)
                } else {
                    Color::srgb(0.98, 0.99, 1.0)
                };
                root.spawn((
                    Mesh2d(meshes.add(Rectangle::new(16.0, 24.0))),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(stripe_col))),
                    Transform::from_xyz(px, py + 12.0 + i as f32 * 24.0, -3.4),
                    layer.clone(),
                ));
            }
            // Golden North Pole finial globe with subtle glint
            root.spawn((
                Mesh2d(meshes.add(Circle::new(17.0))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.82, 0.26))),
                ),
                Transform::from_xyz(px, py + 178.0, -3.2),
                layer.clone(),
            ));
            // Wooden directional sign board
            root.spawn((
                Mesh2d(meshes.add(build_svg_polygon_mesh(
                    "M -56 -12 L 38 -12 L 54 0 L 38 12 L -56 12 Z",
                    2,
                ))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.96, 0.93, 0.84))),
                ),
                Transform::from_xyz(px + 2.0, py + 132.0, -3.1)
                    .with_rotation(Quat::from_rotation_z(0.07)),
                layer.clone(),
            ));
            // Hanging brass pole lantern + radial warm halo
            root.spawn((
                Mesh2d(meshes.add(Rectangle::new(28.0, 3.5))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.34, 0.26, 0.20))),
                ),
                Transform::from_xyz(px - 20.0, py + 110.0, -3.2),
                layer.clone(),
            ));
            root.spawn((
                Mesh2d(meshes.add(Circle::new(6.0))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.88, 0.44))),
                ),
                Transform::from_xyz(px - 32.0, py + 100.0, -3.1),
                layer.clone(),
            ));
            root.spawn((
                PolarLanternHalo {
                    phase: 2.2,
                    max_alpha: 0.68,
                },
                Mesh2d(glow_unit),
                MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                    1.0, 0.84, 0.36, 0.0,
                )))),
                Transform::from_xyz(px - 32.0, py + 100.0, -3.0).with_scale(Vec3::splat(64.0)),
                layer.clone(),
            ));

            // Cute Penguin Buddy in a cozy red knit hat & scarf beside the North Pole!
            let peng_x = 374.0;
            let peng_y = -242.0;
            root.spawn((
                PolarPenguinBuddy { base_y: peng_y },
                Transform::from_xyz(peng_x, peng_y, -2.9),
                Visibility::Visible,
                layer.clone(),
            ))
            .with_children(|p| {
                // Dark slate-navy body & flippers
                p.spawn((
                    Mesh2d(meshes.add(Ellipse::new(20.0, 28.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.13, 0.18, 0.28))),
                    ),
                    Transform::default(),
                    layer.clone(),
                ));
                for &(fx, rot) in &[(-19.0_f32, 0.34_f32), (19.0, -0.34)] {
                    p.spawn((
                        Mesh2d(meshes.add(Ellipse::new(6.0, 14.0))),
                        MeshMaterial2d(
                            color_mats
                                .add(ColorMaterial::from_color(Color::srgb(0.14, 0.20, 0.30))),
                        ),
                        Transform::from_xyz(fx, -2.0, -0.02)
                            .with_rotation(Quat::from_rotation_z(rot)),
                        layer.clone(),
                    ));
                }
                // Warm orange penguin feet
                for fx in [-8.0_f32, 8.0] {
                    p.spawn((
                        Mesh2d(meshes.add(Ellipse::new(7.0, 4.0))),
                        MeshMaterial2d(
                            color_mats
                                .add(ColorMaterial::from_color(Color::srgb(0.98, 0.58, 0.16))),
                        ),
                        Transform::from_xyz(fx, -27.0, 0.04),
                        layer.clone(),
                    ));
                }
                // Snow-white belly
                p.spawn((
                    Mesh2d(meshes.add(Ellipse::new(13.0, 20.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.97, 0.99, 1.0))),
                    ),
                    Transform::from_xyz(0.0, -4.0, 0.06),
                    layer.clone(),
                ));
                // Cozy red knitted scarf
                p.spawn((
                    Mesh2d(meshes.add(Rectangle::new(30.0, 7.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.92, 0.24, 0.26))),
                    ),
                    Transform::from_xyz(0.0, 11.0, 0.10),
                    layer.clone(),
                ));
                // Cute eyes, rosy cheeks & orange beak
                for ex in [-6.0_f32, 6.0] {
                    p.spawn((
                        Mesh2d(meshes.add(Circle::new(2.2))),
                        MeshMaterial2d(
                            color_mats.add(ColorMaterial::from_color(Color::srgb(0.98, 0.99, 1.0))),
                        ),
                        Transform::from_xyz(ex, 19.0, 0.10),
                        layer.clone(),
                    ));
                    p.spawn((
                        Mesh2d(meshes.add(Circle::new(1.2))),
                        MeshMaterial2d(
                            color_mats
                                .add(ColorMaterial::from_color(Color::srgb(0.08, 0.10, 0.18))),
                        ),
                        Transform::from_xyz(ex, 19.0, 0.12),
                        layer.clone(),
                    ));
                }
                p.spawn((
                    Mesh2d(meshes.add(build_svg_polygon_mesh("M -6 0 L 6 0 L 0 -9 Z", 2))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.98, 0.62, 0.16))),
                    ),
                    Transform::from_xyz(0.0, 18.0, 0.12),
                    layer.clone(),
                ));
                // Festive red knit beanie hat with fluffy white cuff & pom-pom!
                p.spawn((
                    Mesh2d(meshes.add(build_svg_polygon_mesh(
                        "M -15 0 Q -12 18 0 20 Q 12 18 15 0 Z",
                        8,
                    ))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.90, 0.22, 0.26))),
                    ),
                    Transform::from_xyz(0.0, 24.0, 0.12),
                    layer.clone(),
                ));
                p.spawn((
                    Mesh2d(meshes.add(Rectangle::new(32.0, 6.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.98, 0.99, 1.0))),
                    ),
                    Transform::from_xyz(0.0, 25.0, 0.14),
                    layer.clone(),
                ));
                p.spawn((
                    Mesh2d(meshes.add(Circle::new(5.5))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.98, 0.99, 1.0))),
                    ),
                    Transform::from_xyz(0.0, 45.0, 0.14),
                    layer.clone(),
                ));
            });

            // Friendly Snowy Owl perched on a frosted timber post on the far right (x = 530)!
            let ox = 530.0;
            let oy = -256.0;
            root.spawn((
                Mesh2d(meshes.add(Rectangle::new(14.0, 62.0))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.46, 0.34, 0.24))),
                ),
                Transform::from_xyz(ox, oy + 30.0, -3.3),
                layer.clone(),
            ));
            root.spawn((
                Transform::from_xyz(ox, oy + 76.0, -3.1),
                Visibility::Visible,
                layer.clone(),
            ))
            .with_children(|owl| {
                // Snowy speckled body
                owl.spawn((
                    Mesh2d(meshes.add(Ellipse::new(15.0, 20.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.96, 0.98, 1.0))),
                    ),
                    Transform::default(),
                    layer.clone(),
                ));
                // Rotating owl head with golden eyes & tiny beak
                owl.spawn((
                    SnowyOwlHead,
                    Transform::from_xyz(0.0, 18.0, 0.05),
                    Visibility::Visible,
                    layer.clone(),
                ))
                .with_children(|head| {
                    head.spawn((
                        Mesh2d(meshes.add(Circle::new(13.0))),
                        MeshMaterial2d(
                            color_mats.add(ColorMaterial::from_color(Color::srgb(0.98, 0.99, 1.0))),
                        ),
                        Transform::default(),
                        layer.clone(),
                    ));
                    for ex in [-4.8_f32, 4.8] {
                        head.spawn((
                            Mesh2d(meshes.add(Circle::new(3.2))),
                            MeshMaterial2d(
                                color_mats
                                    .add(ColorMaterial::from_color(Color::srgb(1.0, 0.82, 0.22))),
                            ),
                            Transform::from_xyz(ex, 2.0, 0.02),
                            layer.clone(),
                        ));
                        head.spawn((
                            Mesh2d(meshes.add(Circle::new(1.5))),
                            MeshMaterial2d(
                                color_mats
                                    .add(ColorMaterial::from_color(Color::srgb(0.08, 0.10, 0.18))),
                            ),
                            Transform::from_xyz(ex, 2.0, 0.04),
                            layer.clone(),
                        ));
                    }
                    head.spawn((
                        Mesh2d(meshes.add(build_svg_polygon_mesh("M -3 0 L 3 0 L 0 -5 Z", 2))),
                        MeshMaterial2d(
                            color_mats
                                .add(ColorMaterial::from_color(Color::srgb(0.96, 0.64, 0.18))),
                        ),
                        Transform::from_xyz(0.0, -1.5, 0.04),
                        layer.clone(),
                    ));
                });
            });
        });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_north_pole_sky_and_celestials(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    state: Res<NorthPoleState>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut moon_mats: ResMut<Assets<DesertMoonMaterial>>,
    mut aurora_mats: ResMut<Assets<NorthPoleAuroraMaterial>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    sky_q: Query<&MeshMaterial2d<DiurnalSkyMaterial>, With<PolarSkyBackdrop>>,
    aurora_q: Query<&MeshMaterial2d<NorthPoleAuroraMaterial>, With<PolarAuroraSheet>>,
    mut sun_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<PolarSunDisc>,
            Without<PolarSunCorona>,
            Without<PolarSunHalo>,
            Without<PolarMoonDisc>,
        ),
    >,
    mut corona_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<PolarSunCorona>,
            Without<PolarSunDisc>,
            Without<PolarSunHalo>,
            Without<PolarMoonDisc>,
        ),
    >,
    mut halo_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<PolarSunHalo>,
            Without<PolarSunDisc>,
            Without<PolarSunCorona>,
            Without<PolarMoonDisc>,
        ),
    >,
    mut moon_q: Query<
        (&mut Transform, &MeshMaterial2d<DesertMoonMaterial>),
        (
            With<PolarMoonDisc>,
            Without<PolarSunDisc>,
            Without<PolarSunCorona>,
            Without<PolarSunHalo>,
        ),
    >,
) {
    if active_scene.current.as_str() != NORTH_POLE_SCENE_ID {
        return;
    }

    let d = &clock.diurnal;
    let elapsed = time.elapsed_secs();
    let daylight = d.daylight_factor.clamp(0.0, 1.0);
    let night_factor = 1.0 - daylight;

    if let Ok(mat_h) = sky_q.single()
        && let Some(mut mat) = sky_mats.get_mut(&mat_h.0)
    {
        mat.data = NORTH_POLE_SKY_PALETTE.evaluate_uniform(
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

    // Aurora Borealis dances vividly at twilight & night, and blooms magically on victory!
    let aurora_vis = (((night_factor - 0.14) / 0.45).clamp(0.0, 1.0)
        + state.celebration_aura * 0.72)
        .clamp(0.0, 1.0);
    if let Ok(mat_h) = aurora_q.single()
        && let Some(mut mat) = aurora_mats.get_mut(&mat_h.0)
    {
        mat.data.params = Vec4::new(elapsed, aurora_vis, state.celebration_aura, daylight);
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
                [1.0, 0.88, 0.76],
                [1.0, 0.98, 0.88],
                [1.0, 0.66, 0.70],
                [1.0, 0.68, 0.72],
            )
            .to_srgba();
            mat.color = Color::srgba(c.red, c.green, c.blue, sun_vis);
        }
    }
    if let Ok((mut tr, mat_h)) = corona_q.single_mut() {
        tr.translation.x = sun_pos.x;
        tr.translation.y = sun_pos.y;
        tr.rotation = Quat::from_rotation_z(elapsed * 0.22);
        tr.scale = Vec3::splat(1.0 + 0.06 * (elapsed * 2.0).sin() + 0.16 * state.celebration_aura);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(
                1.0,
                0.92,
                0.68,
                sun_vis * (0.38 + 0.28 * state.celebration_aura),
            );
        }
    }
    if let Ok((mut tr, mat_h)) = halo_q.single_mut() {
        tr.translation.x = sun_pos.x;
        tr.translation.y = sun_pos.y;
        tr.scale = Vec3::splat(134.0 + 26.0 * state.celebration_aura);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(
                1.0,
                0.94,
                0.76,
                sun_vis * (0.38 + 0.24 * state.celebration_aura),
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
        if let Some(mut mat) = moon_mats.get_mut(&mat_h.0) {
            mat.data.params = Vec4::new(moon_vis, elapsed, daylight, state.celebration_aura);
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_north_pole_shaders_and_lights(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    state: Res<NorthPoleState>,
    mut ice_mats: ResMut<Assets<NorthPoleIceMaterial>>,
    mut water_mats: ResMut<Assets<NorthPoleWaterMaterial>>,
    mut snow_mats: ResMut<Assets<NorthPoleSnowMaterial>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    ice_q: Query<(&PolarIceSurface, &MeshMaterial2d<NorthPoleIceMaterial>)>,
    water_q: Query<&MeshMaterial2d<NorthPoleWaterMaterial>, With<PolarWaterSheet>>,
    snow_q: Query<(&PolarSnowSurface, &MeshMaterial2d<NorthPoleSnowMaterial>)>,
    door_q: Query<
        &MeshMaterial2d<ColorMaterial>,
        (
            With<IglooDoorwayGlow>,
            Without<PolarLanternHalo>,
            Without<TreeFairyBulb>,
        ),
    >,
    halo_q: Query<
        (&PolarLanternHalo, &MeshMaterial2d<ColorMaterial>),
        (Without<IglooDoorwayGlow>, Without<TreeFairyBulb>),
    >,
    bulb_q: Query<
        (&TreeFairyBulb, &MeshMaterial2d<ColorMaterial>),
        (Without<IglooDoorwayGlow>, Without<PolarLanternHalo>),
    >,
) {
    if active_scene.current.as_str() != NORTH_POLE_SCENE_ID {
        return;
    }

    let elapsed = time.elapsed_secs();
    let d = &clock.diurnal;
    let w = d.weights;
    let daylight = d.daylight_factor.clamp(0.0, 1.0);
    let night_factor = 1.0 - daylight;
    let active_az = if daylight > 0.35 {
        d.sun.azimuth_x
    } else {
        d.moon.azimuth_x
    };
    let aurora_level = (((night_factor - 0.14) / 0.45).clamp(0.0, 1.0)
        + state.celebration_aura * 0.55)
        .clamp(0.0, 1.0);
    let lantern_level = ((night_factor - 0.12) / 0.42).clamp(0.0, 1.0);

    // 1. Update Iceberg & Snow-Block Igloo shaders.
    let ice_lit = blend_phase_color(
        w,
        [0.94, 0.90, 0.96],
        [0.88, 0.97, 1.00],
        [0.78, 0.72, 0.92],
        [0.36, 0.56, 0.78],
    )
    .to_linear();
    let ice_shade = blend_phase_color(
        w,
        [0.52, 0.64, 0.84],
        [0.40, 0.68, 0.90],
        [0.36, 0.34, 0.62],
        [0.12, 0.24, 0.44],
    )
    .to_linear();
    for (surf, mat_h) in &ice_q {
        if let Some(mut mat) = ice_mats.get_mut(&mat_h.0) {
            mat.data.lit_ice = ice_lit;
            mat.data.shade_ice = ice_shade;
            mat.data.params = Vec4::new(active_az, daylight, elapsed, state.celebration_aura);
            mat.data.style = Vec4::new(
                if surf.is_igloo { 1.0 } else { 0.0 },
                surf.detail_scale,
                aurora_level,
                if surf.is_igloo { lantern_level } else { 0.0 },
            );
        }
    }

    // 2. Update Reflective Arctic Sea shader.
    if let Ok(mat_h) = water_q.single()
        && let Some(mut mat) = water_mats.get_mut(&mat_h.0)
    {
        mat.data.shallow_tint = blend_phase_color(
            w,
            [0.32, 0.54, 0.78],
            [0.16, 0.52, 0.82],
            [0.24, 0.28, 0.54],
            [0.05, 0.16, 0.34],
        )
        .to_linear();
        mat.data.deep_tint = blend_phase_color(
            w,
            [0.14, 0.28, 0.50],
            [0.06, 0.24, 0.48],
            [0.10, 0.12, 0.30],
            [0.02, 0.07, 0.18],
        )
        .to_linear();
        mat.data.glint_color = blend_phase_color(
            w,
            [1.0, 0.86, 0.76],
            [0.98, 0.99, 1.0],
            [1.0, 0.64, 0.74],
            [0.78, 0.92, 1.0],
        )
        .to_linear();
        mat.data.params = Vec4::new(elapsed, daylight, active_az, state.celebration_aura);
        mat.data.details = Vec4::new(aurora_level, 1.0, 0.0, 0.0);
    }

    // 3. Update Sparkling Snowdrift & Distant Ridge shaders.
    let snow_lit = blend_phase_color(
        w,
        [0.98, 0.92, 0.96],
        [0.97, 0.99, 1.00],
        [0.82, 0.74, 0.90],
        [0.44, 0.58, 0.78],
    )
    .to_linear();
    let snow_shade = blend_phase_color(
        w,
        [0.74, 0.74, 0.88],
        [0.70, 0.84, 0.96],
        [0.48, 0.44, 0.68],
        [0.18, 0.28, 0.48],
    )
    .to_linear();
    for (surf, mat_h) in &snow_q {
        if let Some(mut mat) = snow_mats.get_mut(&mat_h.0) {
            mat.data.lit_snow = snow_lit;
            mat.data.shade_snow = snow_shade;
            mat.data.params = Vec4::new(elapsed, daylight, active_az, state.celebration_aura);
            mat.data.style = Vec4::new(
                aurora_level,
                if surf.has_lantern_pools {
                    lantern_level
                } else {
                    0.0
                },
                surf.drift_scale,
                0.0,
            );
        }
    }

    // 4. Cozy Igloo Doorway Hearth, Lantern Halos & Pine Tree Fairy Lights!
    if let Ok(mat_h) = door_q.single()
        && let Some(mut mat) = color_mats.get_mut(&mat_h.0)
    {
        let flick = 0.92 + 0.08 * (elapsed * 7.5).sin();
        let warm = (0.35 + 0.65 * lantern_level).clamp(0.0, 1.0);
        mat.color = Color::srgb(
            (0.46 + 0.54 * warm) * flick,
            (0.62 + 0.22 * warm) * flick,
            0.80 - 0.48 * warm,
        );
    }

    for (halo, mat_h) in &halo_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let flick = 0.86 + 0.14 * (elapsed * 5.6 + halo.phase).sin();
            let a = (lantern_level + state.celebration_aura * 0.35).clamp(0.0, 1.0)
                * halo.max_alpha
                * flick;
            mat.color = Color::srgba(1.0, 0.82, 0.34, a);
        }
    }

    for (bulb, mat_h) in &bulb_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let twinkle = 0.55 + 0.45 * (elapsed * 3.8 + bulb.phase).sin();
            let vis = (lantern_level * 0.95 + state.celebration_aura * 0.55 + 0.22).clamp(0.0, 1.0);
            mat.color = Color::srgba(
                bulb.base_rgb[0],
                bulb.base_rgb[1],
                bulb.base_rgb[2],
                vis * twinkle,
            );
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_north_pole_creatures_and_life(
    active_scene: Res<ActiveScene>,
    loop_state: Res<GameLoopState>,
    time: Res<Time>,
    mut state: ResMut<NorthPoleState>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    mut bear_q: Query<
        (&PolarBearCub, &mut Transform),
        (
            Without<BearWavingPaw>,
            Without<PolarPenguinBuddy>,
            Without<SnowyOwlHead>,
            Without<ArcticNarwhal>,
            Without<DriftIceFloe>,
            Without<IglooChimneyPuff>,
        ),
    >,
    mut paw_q: Query<
        &mut Transform,
        (
            With<BearWavingPaw>,
            Without<PolarBearCub>,
            Without<PolarPenguinBuddy>,
            Without<SnowyOwlHead>,
            Without<ArcticNarwhal>,
            Without<DriftIceFloe>,
            Without<IglooChimneyPuff>,
        ),
    >,
    mut penguin_q: Query<
        (&PolarPenguinBuddy, &mut Transform),
        (
            Without<PolarBearCub>,
            Without<BearWavingPaw>,
            Without<SnowyOwlHead>,
            Without<ArcticNarwhal>,
            Without<DriftIceFloe>,
            Without<IglooChimneyPuff>,
        ),
    >,
    mut owl_q: Query<
        &mut Transform,
        (
            With<SnowyOwlHead>,
            Without<PolarBearCub>,
            Without<BearWavingPaw>,
            Without<PolarPenguinBuddy>,
            Without<ArcticNarwhal>,
            Without<DriftIceFloe>,
            Without<IglooChimneyPuff>,
        ),
    >,
    mut narwhal_q: Query<
        (&ArcticNarwhal, &mut Transform),
        (
            Without<PolarBearCub>,
            Without<BearWavingPaw>,
            Without<PolarPenguinBuddy>,
            Without<SnowyOwlHead>,
            Without<DriftIceFloe>,
            Without<IglooChimneyPuff>,
        ),
    >,
    mut floe_q: Query<
        (&DriftIceFloe, &mut Transform),
        (
            Without<PolarBearCub>,
            Without<BearWavingPaw>,
            Without<PolarPenguinBuddy>,
            Without<SnowyOwlHead>,
            Without<ArcticNarwhal>,
            Without<IglooChimneyPuff>,
        ),
    >,
    mut puff_q: Query<
        (
            &IglooChimneyPuff,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<PolarBearCub>,
            Without<BearWavingPaw>,
            Without<PolarPenguinBuddy>,
            Without<SnowyOwlHead>,
            Without<ArcticNarwhal>,
            Without<DriftIceFloe>,
        ),
    >,
) {
    if active_scene.current.as_str() != NORTH_POLE_SCENE_ID {
        return;
    }

    let dt = time.delta_secs();
    let elapsed = time.elapsed_secs();

    let target_hop = if loop_state.phase == GameLoopPhase::Celebrating {
        1.0
    } else {
        0.0
    };
    state.joy_hop += (target_hop - state.joy_hop) * (dt * 5.0).min(1.0);

    let target_gust = if loop_state.phase == GameLoopPhase::ShowingCorrection {
        1.0
    } else {
        0.0
    };
    state.blizzard_gust += (target_gust - state.blizzard_gust) * (dt * 4.0).min(1.0);

    // Polar bear cub sways gently and hops with joy on victory!
    for (bear, mut tr) in &mut bear_q {
        let sway = (elapsed * 2.1).sin();
        let hop = (elapsed * 8.5).sin().abs() * 16.0 * state.joy_hop;
        tr.rotation = Quat::from_rotation_z(sway * 0.045);
        tr.translation.y = bear.base_y + sway.abs() * 2.5 + hop;
    }
    for mut tr in &mut paw_q {
        let wave = (elapsed * (3.2 + 5.5 * state.joy_hop)).sin();
        tr.rotation = Quat::from_rotation_z(-0.55 + wave * (0.28 + 0.35 * state.joy_hop));
    }

    // Penguin buddy waddles happily and bounces enthusiastically on victory!
    for (peng, mut tr) in &mut penguin_q {
        let waddle = (elapsed * 3.1 + 0.8).sin();
        let hop = (elapsed * 9.2 + 0.4).sin().abs() * 18.0 * state.joy_hop;
        tr.rotation = Quat::from_rotation_z(waddle * 0.085);
        tr.translation.y = peng.base_y + waddle.abs() * 3.5 + hop;
    }

    // Snowy owl tilts its head curiously from time to time.
    for mut tr in &mut owl_q {
        let tilt = (elapsed * 1.15).sin() * 0.14;
        tr.rotation = Quat::from_rotation_z(tilt);
    }

    // Friendly Arctic narwhal glides and bobs cleanly on the open ocean surface!
    for (narwhal, mut tr) in &mut narwhal_q {
        let bob = (elapsed * 1.15).sin() * 3.5 + (elapsed * 6.5).sin().abs() * 5.0 * state.joy_hop;
        tr.translation.x = narwhal.base_x + (elapsed * 0.40).sin() * 12.0;
        tr.translation.y = narwhal.base_y + bob;
        tr.rotation = Quat::from_rotation_z((elapsed * 1.15).cos() * 0.045);
    }

    // Ice floes bob softly on the Arctic ocean.
    for (floe, mut tr) in &mut floe_q {
        tr.translation.x = floe.base_x + (elapsed * 0.42 + floe.phase).sin() * 12.0;
        tr.translation.y = floe.base_y + (elapsed * 1.2 + floe.phase).cos() * 3.0;
    }

    // Cozy chimney smoke wisps rising from the igloo roof.
    for (puff, mut tr, mat_h) in &mut puff_q {
        let life = (elapsed * 0.28 + puff.phase).fract();
        tr.translation.x = puff.base_x + (life * TAU + puff.phase).sin() * 10.0 + life * 16.0;
        tr.translation.y = puff.base_y + life * 64.0;
        tr.scale = Vec3::splat(0.65 + life * 1.15);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let fade = (life * PI).sin().clamp(0.0, 1.0);
            mat.color = Color::srgba(0.95, 0.98, 1.0, fade * 0.30);
        }
    }
}

fn emit_north_pole_particles_and_feedback(
    active_scene: Res<ActiveScene>,
    loop_state: Res<GameLoopState>,
    time: Res<Time>,
    mut state: ResMut<NorthPoleState>,
    mut answers: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    if active_scene.current.as_str() != NORTH_POLE_SCENE_ID {
        return;
    }

    let dt = time.delta_secs();
    let target_aura = if loop_state.phase == GameLoopPhase::Celebrating {
        1.0
    } else {
        0.0
    };
    state.celebration_aura += (target_aura - state.celebration_aura) * (dt * 4.0).min(1.0);

    // Gentle continuous Arctic snowfall drifting across the polar sky.
    state.snow_timer += dt;
    if state.snow_timer >= 0.18 {
        state.snow_timer = 0.0;
        let wind_x = 8.0 + 36.0 * state.blizzard_gust;
        bursts.write(ParticleBurstMessage {
            origin: Vec2::new(0.0, 365.0),
            spread: Vec2::new(590.0, 22.0),
            count: 2,
            shape: ParticleShape::Circle,
            colors: vec![
                Color::srgba(0.97, 0.99, 1.0, 0.80),
                Color::srgba(0.80, 0.94, 1.0, 0.68),
            ],
            speed_min: 26.0,
            speed_max: 58.0,
            angle_min_rad: -PI * 0.62,
            angle_max_rad: -PI * 0.38,
            gravity: Vec2::new(wind_x, -14.0),
            lifetime_min: 4.5,
            lifetime_max: 7.2,
            start_scale: 0.48,
            end_scale: 0.22,
            z_depth: 1.8,
        });
    }

    for ev in answers.read() {
        if ev.evaluation.is_correct {
            // Central Aurora-starburst + twin flanking polar fireworks (76 particles total!).
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(0.0, 12.0),
                spread: Vec2::new(56.0, 48.0),
                count: 40,
                shape: ParticleShape::Star,
                colors: vec![
                    Color::srgb(0.20, 0.98, 0.70),
                    Color::srgb(0.32, 0.84, 1.0),
                    Color::srgb(1.0, 0.88, 0.32),
                    Color::srgb(0.76, 0.50, 1.0),
                    Color::srgb(0.96, 0.99, 1.0),
                ],
                speed_min: 118.0,
                speed_max: 325.0,
                angle_min_rad: 0.0,
                angle_max_rad: TAU,
                gravity: Vec2::new(0.0, -110.0),
                lifetime_min: 1.2,
                lifetime_max: 2.3,
                start_scale: 1.25,
                end_scale: 0.24,
                z_depth: 2.5,
            });
            for shore_x in [-410.0_f32, 415.0] {
                bursts.write(ParticleBurstMessage {
                    origin: Vec2::new(shore_x, -160.0),
                    spread: Vec2::new(48.0, 32.0),
                    count: 18,
                    shape: ParticleShape::Diamond,
                    colors: vec![
                        Color::srgb(0.24, 0.98, 0.72),
                        Color::srgb(0.42, 0.88, 1.0),
                        Color::srgb(1.0, 0.90, 0.36),
                    ],
                    speed_min: 95.0,
                    speed_max: 245.0,
                    angle_min_rad: 0.55,
                    angle_max_rad: 2.55,
                    gravity: Vec2::new(0.0, -85.0),
                    lifetime_min: 1.1,
                    lifetime_max: 2.1,
                    start_scale: 1.05,
                    end_scale: 0.20,
                    z_depth: 2.4,
                });
            }
        } else {
            // Soft cozy snow-flurry swirl on wrong answer.
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(-230.0, 60.0),
                spread: Vec2::new(110.0, 120.0),
                count: 16,
                shape: ParticleShape::Circle,
                colors: vec![
                    Color::srgba(0.94, 0.98, 1.0, 0.65),
                    Color::srgba(0.76, 0.90, 1.0, 0.54),
                ],
                speed_min: 70.0,
                speed_max: 145.0,
                angle_min_rad: -0.25,
                angle_max_rad: 0.18,
                gravity: Vec2::new(22.0, -24.0),
                lifetime_min: 0.9,
                lifetime_max: 1.6,
                start_scale: 0.55,
                end_scale: 0.16,
                z_depth: 2.2,
            });
        }
    }
}
