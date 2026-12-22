use std::f32::consts::{FRAC_PI_2, PI, TAU};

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
use crate::particles::{ParticleBurstMessage, ParticleShape};
use crate::sky_harbor_shaders::{
    SkyBalloonMaterial, SkyBalloonUniform, SkyCloudMaterial, SkyCloudUniform, SkyIslandMaterial,
    SkyIslandUniform,
};
use crate::sky_shader::{DiurnalSkyMaterial, DiurnalSkyPalette, blend_phase_color};
use crate::svg_geometry::{build_star_mesh, build_svg_polygon_mesh};

pub const SKY_HARBOR_SCENE_ID: &str = "sky_harbor";

const SKY_W: f32 = 2400.0;
const SKY_H: f32 = 1080.0;
const ARC_RX: f32 = 345.0;
const ARC_RY: f32 = 286.0;
const HORIZON_Y: f32 = 28.0;

pub const SKY_HARBOR_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.30, 0.56, 0.90],
    zenith_day: [0.12, 0.54, 0.96],
    zenith_evening: [0.28, 0.18, 0.54],
    zenith_night: [0.03, 0.06, 0.20],
    horizon_morning: [1.00, 0.78, 0.58],
    horizon_day: [0.80, 0.94, 1.00],
    horizon_evening: [1.00, 0.52, 0.38],
    horizon_night: [0.09, 0.17, 0.38],
    sun_glow_morning: [1.0, 0.84, 0.54],
    sun_glow_day: [1.0, 0.97, 0.76],
    sun_glow_evening: [1.0, 0.54, 0.32],
    star_intensity: 1.0,
    heat_shimmer: 0.02,
    cloud_density: 0.74,
};

/// Bright, child-friendly aviator brass & sky-porcelain compass clock theme!
pub fn sky_harbor_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.84, 0.64, 0.28),
        bezel_metallic: 0.72,
        face_color: Color::srgb(0.98, 0.96, 0.91),
        inner_ring_color: Color::srgb(0.76, 0.86, 0.94),
        major_tick_color: Color::srgb(0.14, 0.26, 0.46),
        minor_tick_color: Color::srgb(0.42, 0.56, 0.72),
        hour_numeral_color: Color::srgb(0.11, 0.22, 0.42),
        minute_numeral_color: Color::srgb(0.72, 0.34, 0.14),
        hour_hand_color: Color::srgb(0.14, 0.24, 0.46),
        minute_hand_color: Color::srgb(0.16, 0.42, 0.72),
        second_hand_color: Color::srgb(0.94, 0.34, 0.22),
        hour_hand_hint_color: Color::srgb(0.92, 0.36, 0.22),
        minute_hand_hint_color: Color::srgb(0.14, 0.52, 0.88),
        second_hand_hint_color: Color::srgb(0.18, 0.68, 0.44),
        center_cap_color: Color::srgb(0.92, 0.74, 0.30),
        hour_sector_color: Color::srgba(1.0, 0.76, 0.26, 0.32),
        minute_arc_color: Color::srgba(0.20, 0.64, 0.96, 0.36),
        spin_glint_color: Color::srgba(1.0, 0.90, 0.56, 0.82),
    }
}

/// World 6: Sky Harbor & Hot-Air Balloons — floating cloud-sea islands, lighthouse pier,
/// cruising airship, silk shader hot-air balloons, windmill cottage, kite, and victory rainbow!
pub struct SkyHarborScenePlugin;

impl ClockScenePlugin for SkyHarborScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(SKY_HARBOR_SCENE_ID),
            title_i18n_key: "scene-sky_harbor-title".to_string(),
            description_i18n_key: "scene-sky_harbor-desc".to_string(),
            music_profile_id: "sky_harbor".to_string(),
            accent_rgb: [0.94, 0.52, 0.34],
        }
    }

    fn build_scene(&self, app: &mut App) {
        app.init_resource::<SkyHarborState>()
            .init_resource::<Assets<SkyBalloonMaterial>>()
            .init_resource::<Assets<SkyCloudMaterial>>()
            .init_resource::<Assets<SkyIslandMaterial>>()
            .init_resource::<Assets<DesertMoonMaterial>>()
            .add_systems(
                Update,
                (
                    spawn_sky_harbor_scene,
                    animate_sky_harbor_celestials_and_sky,
                    animate_sky_harbor_shaders_and_lights,
                    animate_sky_harbor_aircraft_and_clouds,
                    animate_sky_harbor_island_life,
                ),
            )
            .add_systems(
                PostUpdate,
                emit_sky_harbor_particles_and_feedback.before(crate::particles::ParticleSpawnSet),
            );
    }
}

#[derive(Resource, Default)]
struct SkyHarborState {
    celebration_aura: f32,
    lift_boost: f32,
    wind_sway: f32,
    rainbow_fade: f32,
    ambient_timer: f32,
}

#[derive(Component)]
struct HarborSkyBackdrop;

#[derive(Component)]
struct HarborSunHalo;

#[derive(Component)]
struct HarborSunCorona;

#[derive(Component)]
struct HarborSunDisc;

#[derive(Component)]
struct HarborMoonDisc;

#[derive(Component)]
struct HarborRainbowBand {
    base_color: [f32; 3],
    max_alpha: f32,
}

#[derive(Component)]
struct HarborCloudQuad {
    base_y: f32,
    speed: f32,
    is_sea: bool,
    seed: f32,
    opacity: f32,
}

#[derive(Component)]
struct HarborBalloonSurface {
    primary: [f32; 3],
    secondary: [f32; 3],
    accent: [f32; 3],
    pattern_mode: f32,
    stripe_count: f32,
    phase: f32,
    has_burner: bool,
}

#[derive(Component)]
struct HarborIslandSurface {
    is_timber: bool,
    detail_scale: f32,
    moss_or_rivet: f32,
    near_lantern: bool,
}

#[derive(Component)]
struct HotAirBalloon {
    base_x: f32,
    base_y: f32,
    bob_amp: f32,
    phase: f32,
}

#[derive(Component)]
struct BalloonFlame {
    phase: f32,
}

#[derive(Component)]
struct SkyAirship {
    base_y: f32,
    speed: f32,
    phase: f32,
}

#[derive(Component)]
struct AirshipPropeller;

#[derive(Component)]
struct LighthouseBeam;

#[derive(Component)]
struct WindmillBlades;

#[derive(Component)]
struct WindsockFlag {
    phase: f32,
}

#[derive(Component)]
struct SkyKite {
    base_x: f32,
    base_y: f32,
    phase: f32,
}

#[derive(Component)]
struct IslandWaterfall {
    phase: f32,
}

#[derive(Component)]
struct HarborWindowGlow {
    phase: f32,
}

#[derive(Component)]
struct HarborLanternGlow {
    phase: f32,
    max_alpha: f32,
}

#[derive(Component)]
struct WindRibbon {
    base_y: f32,
    speed: f32,
    phase: f32,
}

#[derive(Component)]
struct SkyBird {
    base_y: f32,
    speed: f32,
    phase: f32,
}

/// Builds a smooth teardrop hot-air balloon envelope mesh (`y = 0` at mouth, `y = height` at crown)
/// with top-down UVs (`v = 0` at crown, `v = 1` at mouth) matching `sky_harbor_balloon.wgsl`.
pub fn build_balloon_envelope_mesh(width: f32, height: f32, cols: usize, rows: usize) -> Mesh {
    let cols = cols.max(6);
    let rows = rows.max(6);
    let half_w = width * 0.5;
    let mut positions = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut normals = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut uvs = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut indices = Vec::with_capacity(cols * rows * 6);

    for r in 0..=rows {
        let v = r as f32 / rows as f32; // 0 = crown top, 1 = mouth bottom
        let t = 1.0 - v; // 1 = top, 0 = bottom
        // Classic graceful storybook balloon silhouette:
        // tapered lower skirt (t < 0.45), full plump upper dome (t ≈ 0.68), rounded top crown.
        let radius_factor = if t >= 0.62 {
            let u_top = ((t - 0.62) / 0.38).clamp(0.0, 1.0);
            (1.0 - u_top * u_top * 0.94).max(0.05).sqrt()
        } else {
            let u_bot = (t / 0.62).clamp(0.0, 1.0);
            let smooth = u_bot * u_bot * (3.0 - 2.0 * u_bot);
            0.22 + 0.78 * (0.42 * u_bot + 0.58 * smooth)
        };
        let y = t * height;
        let row_hw = half_w * radius_factor;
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

/// Builds a sleek, rounded storybook airship (zeppelin) hull mesh centered at `(0, 0)`
/// with top-down UVs (`u = 0..1` tail to nose, `v = 0..1` top to bottom).
pub fn build_airship_hull_mesh(length: f32, height: f32, cols: usize, rows: usize) -> Mesh {
    let cols = cols.max(8);
    let rows = rows.max(6);
    let half_l = length * 0.5;
    let half_h = height * 0.5;
    let mut positions = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut normals = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut uvs = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut indices = Vec::with_capacity(cols * rows * 6);

    for r in 0..=rows {
        let v = r as f32 / rows as f32;
        let ny = 1.0 - 2.0 * v; // +1 top, -1 bottom
        for c in 0..=cols {
            let u = c as f32 / cols as f32;
            let nx = u * 2.0 - 1.0; // -1 tail, +1 nose
            // Slightly fuller nose (+x) and tapered stern (-x).
            let taper = 1.0 - 0.12 * (-nx).max(0.0);
            let env = (1.0 - nx * nx * 0.96).max(0.04).sqrt() * taper;
            let x = nx * half_l;
            let y = ny * half_h * env;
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

/// Builds a sculpted floating sky-island rocky underside (`y = 0` top grassy lip down to `-depth`)
/// with top-down UVs (`v = 0` top rim, `v = 1` bottom floating spire).
pub fn build_floating_island_mesh(
    width: f32,
    depth: f32,
    cols: usize,
    rows: usize,
    seed: f32,
) -> Mesh {
    let cols = cols.max(6);
    let rows = rows.max(5);
    let half_w = width * 0.5;
    let mut positions = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut normals = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut uvs = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut indices = Vec::with_capacity(cols * rows * 6);

    for r in 0..=rows {
        let v = r as f32 / rows as f32; // 0 = top rim, 1 = bottom crag
        let taper = (1.0 - v).max(0.0);
        let width_scale = 0.08 + 0.92 * (0.45 * taper + 0.55 * taper.sqrt());
        let crag_wobble = (v * 9.0 + seed).sin() * 0.06 * v * (1.0 - v * 0.5);
        let row_hw = half_w * (width_scale + crag_wobble).max(0.06);
        let y_base = -v * depth;

        for c in 0..=cols {
            let u = c as f32 / cols as f32;
            let x = (u * 2.0 - 1.0) * row_hw;
            // Gentle grassy dome on top rim and stepped craggy bottom point.
            let top_arch = (1.0 - v) * (1.0 - (u * 2.0 - 1.0).powi(2)) * 8.0;
            let bot_crag = v * (u * 7.0 + seed * 1.7).sin() * 7.5;
            positions.push([x, y_base + top_arch + bot_crag, 0.0]);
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

/// Builds a soft radial gradient disc (opaque white center -> transparent outer rim) for glows.
pub fn build_radial_glow_mesh(radius: f32, segments: usize) -> Mesh {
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

/// Builds a graceful upper-sky rainbow band arc with soft faded horizon ends.
pub fn build_rainbow_arc_mesh(inner_r: f32, outer_r: f32, segments: usize) -> Mesh {
    let segs = segments.max(16);
    let mut positions = Vec::with_capacity((segs + 1) * 2);
    let mut normals = Vec::with_capacity((segs + 1) * 2);
    let mut uvs = Vec::with_capacity((segs + 1) * 2);
    let mut colors = Vec::with_capacity((segs + 1) * 2);
    let mut indices = Vec::with_capacity(segs * 6);

    for i in 0..=segs {
        let u = i as f32 / segs as f32;
        let angle = PI * (0.06 + 0.88 * u); // 10 deg to 170 deg arch
        let (s, c) = angle.sin_cos();
        // Smooth fade out toward the cloud horizon on both ends.
        let end_fade = (u * PI).sin().clamp(0.0, 1.0);
        let alpha = end_fade * end_fade;

        positions.push([c * inner_r, s * inner_r, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([u, 1.0]);
        colors.push([1.0, 1.0, 1.0, alpha * 0.85]);

        positions.push([c * outer_r, s * outer_r, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([u, 0.0]);
        colors.push([1.0, 1.0, 1.0, alpha * 0.85]);
    }

    for i in 0..segs as u32 {
        let b = i * 2;
        indices.extend_from_slice(&[b, b + 2, b + 1, b + 1, b + 2, b + 3]);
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
fn spawn_sky_harbor_scene(
    mut commands: Commands,
    mut spawn_events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut moon_mats: ResMut<Assets<DesertMoonMaterial>>,
    mut balloon_mats: ResMut<Assets<SkyBalloonMaterial>>,
    mut cloud_mats: ResMut<Assets<SkyCloudMaterial>>,
    mut island_mats: ResMut<Assets<SkyIslandMaterial>>,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
    mut state: ResMut<SkyHarborState>,
) {
    let should_spawn = spawn_events
        .read()
        .any(|ev| ev.0.as_str() == SKY_HARBOR_SCENE_ID);
    if !should_spawn {
        return;
    }

    *theme = sky_harbor_clock_theme();
    *extras = ClockVisualExtras {
        hand_style: ClockHandStyle::Aviation,
        dial_style: ClockDialStyle::SkyHarborBrass,
        night_face_backlight: LinearRgba::rgb(0.38, 0.36, 0.28),
        ..default()
    };
    *state = SkyHarborState::default();
    let layer = RenderLayers::layer(SCENE_2D_LAYER);

    // Pre-build shared procedural meshes.
    let radial_glow_1 = meshes.add(build_radial_glow_mesh(1.0, 32));
    let balloon_dome_mesh = meshes.add(build_balloon_envelope_mesh(92.0, 118.0, 18, 16));
    let airship_hull_mesh = meshes.add(build_airship_hull_mesh(190.0, 62.0, 22, 12));
    let left_island_mesh = meshes.add(build_floating_island_mesh(246.0, 162.0, 14, 10, 1.3));
    let right_island_mesh = meshes.add(build_floating_island_mesh(236.0, 154.0, 14, 10, 3.7));
    let far_left_island_mesh = meshes.add(build_floating_island_mesh(142.0, 96.0, 10, 8, 5.1));
    let far_right_island_mesh = meshes.add(build_floating_island_mesh(126.0, 86.0, 10, 8, 7.4));

    let grass_cap_mesh = meshes.add(build_svg_polygon_mesh(
        "M -126 0 Q -92 22 -42 18 Q 8 28 58 16 Q 104 20 126 0 Q 100 -14 54 -10 Q 0 -18 -58 -10 Q -104 -14 -126 0 Z",
        10,
    ));
    let bush_mesh = meshes.add(build_svg_polygon_mesh(
        "M -22 0 Q -24 18 -10 20 Q 0 30 12 20 Q 24 16 22 0 Z",
        8,
    ));
    let flame_mesh = meshes.add(build_svg_polygon_mesh(
        "M 0 0 Q 7 6 5 14 Q 2 19 0 23 Q -2 19 -5 14 Q -7 6 0 0 Z",
        6,
    ));
    let windsock_mesh = meshes.add(build_svg_polygon_mesh(
        "M 0 8 Q 22 10 48 4 L 48 -4 Q 22 -6 0 -8 Z",
        8,
    ));
    let beam_mesh = meshes.add(build_svg_polygon_mesh(
        "M 0 4 L 310 68 L 310 -68 L 0 -4 Z",
        4,
    ));
    let bird_mesh = meshes.add(build_svg_polygon_mesh(
        "M -16 0 Q -8 9 0 2 Q 8 9 16 0 Q 8 4 0 -2 Q -8 4 -16 0 Z",
        6,
    ));
    let ribbon_mesh = meshes.add(build_svg_polygon_mesh(
        "M -115 0 Q -58 16 0 0 Q 58 -16 115 0 L 115 5 Q 58 -11 0 5 Q -58 21 -115 5 Z",
        10,
    ));
    let kite_mesh = meshes.add(build_svg_polygon_mesh("M 0 26 L 18 4 L 0 -26 L -18 4 Z", 2));
    let pennant_mesh = meshes.add(build_svg_polygon_mesh("M -7 0 L 7 0 L 0 -15 Z", 2));
    let windmill_blade_mesh = meshes.add(build_svg_polygon_mesh(
        "M -2 0 L -7 40 L 0 46 L 7 40 L 2 0 Z",
        4,
    ));
    let fin_top_mesh = meshes.add(build_svg_polygon_mesh("M -32 0 Q -12 24 20 18 L 14 0 Z", 6));

    commands
        .spawn((
            Name::new("SkyHarborSceneRoot"),
            SceneRoot,
            Transform::default(),
            Visibility::Visible,
            layer.clone(),
        ))
        .with_children(|root| {
            // -----------------------------------------------------------------
            // 1. WGSL Diurnal Sky Backdrop
            // -----------------------------------------------------------------
            let sky_mat = sky_mats.add(DiurnalSkyMaterial::default());
            root.spawn((
                HarborSkyBackdrop,
                Mesh2d(meshes.add(Rectangle::new(SKY_W, SKY_H))),
                MeshMaterial2d(sky_mat),
                Transform::from_xyz(0.0, 0.0, -10.0),
                layer.clone(),
            ));

            // -----------------------------------------------------------------
            // 2. Victory Rainbow Arch (softly shimmers on dawn & blooms on victory!)
            // -----------------------------------------------------------------
            let rainbow_bands: [([f32; 3], f32, f32); 6] = [
                ([1.00, 0.36, 0.42], 446.0, 460.0),
                ([1.00, 0.64, 0.28], 432.0, 446.0),
                ([1.00, 0.90, 0.32], 418.0, 432.0),
                ([0.36, 0.88, 0.56], 404.0, 418.0),
                ([0.28, 0.72, 0.98], 390.0, 404.0),
                ([0.66, 0.46, 0.96], 376.0, 390.0),
            ];
            for (idx, (rgb, r_in, r_out)) in rainbow_bands.into_iter().enumerate() {
                root.spawn((
                    HarborRainbowBand {
                        base_color: rgb,
                        max_alpha: 0.42,
                    },
                    Mesh2d(meshes.add(build_rainbow_arc_mesh(r_in, r_out, 48))),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                        rgb[0], rgb[1], rgb[2], 0.0,
                    )))),
                    Transform::from_xyz(0.0, -95.0, -8.8 + idx as f32 * 0.01),
                    layer.clone(),
                ));
            }

            // -----------------------------------------------------------------
            // 3. Sun (Radial Halo + Rotating Star Corona + Disc) & Crescent Moon (DesertMoonMaterial)
            // -----------------------------------------------------------------
            root.spawn((
                HarborSunHalo,
                Mesh2d(radial_glow_1.clone()),
                MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                    1.0, 0.92, 0.58, 0.45,
                )))),
                Transform::from_xyz(0.0, 240.0, -8.6).with_scale(Vec3::splat(138.0)),
                layer.clone(),
            ));
            root.spawn((
                HarborSunCorona,
                Mesh2d(meshes.add(build_star_mesh(12, 68.0, 44.0))),
                MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                    1.0, 0.90, 0.46, 0.48,
                )))),
                Transform::from_xyz(0.0, 240.0, -8.4),
                layer.clone(),
            ));
            root.spawn((
                HarborSunDisc,
                Mesh2d(meshes.add(Circle::new(38.0))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.97, 0.78))),
                ),
                Transform::from_xyz(0.0, 240.0, -8.1),
                layer.clone(),
            ));

            let moon_mat = moon_mats.add(DesertMoonMaterial {
                data: DesertMoonUniform {
                    base_color: LinearRgba::rgb(0.97, 0.96, 0.88),
                    halo_color: LinearRgba::rgb(0.62, 0.80, 1.0),
                    params: Vec4::new(0.0, 0.0, 1.0, 0.0),
                },
            });
            root.spawn((
                HarborMoonDisc,
                Mesh2d(meshes.add(Rectangle::new(148.0, 148.0))),
                MeshMaterial2d(moon_mat),
                Transform::from_xyz(0.0, -240.0, -8.1),
                layer.clone(),
            ));

            // -----------------------------------------------------------------
            // 4. Distant Floating Islands with Silver Cloud-Waterfalls
            // -----------------------------------------------------------------
            for &(ix, iy, sc, far_mesh_idx) in &[
                (-548.0_f32, 96.0_f32, 0.86_f32, 0_usize),
                (558.0, 114.0, 0.82, 1),
            ] {
                let is_mat = island_mats.add(SkyIslandMaterial {
                    data: SkyIslandUniform {
                        style: Vec4::new(0.0, 1.0, 0.0, 0.72),
                        ..default()
                    },
                });
                let rock_mesh = if far_mesh_idx == 0 {
                    far_left_island_mesh.clone()
                } else {
                    far_right_island_mesh.clone()
                };
                root.spawn((
                    Transform::from_xyz(ix, iy, -7.2).with_scale(Vec3::splat(sc)),
                    Visibility::Visible,
                    layer.clone(),
                ))
                .with_children(|isl| {
                    isl.spawn((
                        HarborIslandSurface {
                            is_timber: false,
                            detail_scale: 1.0,
                            moss_or_rivet: 0.72,
                            near_lantern: false,
                        },
                        Mesh2d(rock_mesh),
                        MeshMaterial2d(is_mat),
                        Transform::from_xyz(0.0, 0.0, 0.0),
                        layer.clone(),
                    ));
                    // Grass cap + tiny distant trees
                    isl.spawn((
                        Mesh2d(grass_cap_mesh.clone()),
                        MeshMaterial2d(
                            color_mats
                                .add(ColorMaterial::from_color(Color::srgb(0.32, 0.68, 0.44))),
                        ),
                        Transform::from_xyz(0.0, 2.0, 0.1).with_scale(Vec3::new(0.56, 0.65, 1.0)),
                        layer.clone(),
                    ));
                    for &(bx, bs) in &[(-24.0_f32, 0.62_f32), (8.0, 0.78), (30.0, 0.52)] {
                        isl.spawn((
                            Mesh2d(bush_mesh.clone()),
                            MeshMaterial2d(
                                color_mats
                                    .add(ColorMaterial::from_color(Color::srgb(0.24, 0.58, 0.38))),
                            ),
                            Transform::from_xyz(bx, 10.0, 0.14).with_scale(Vec3::splat(bs)),
                            layer.clone(),
                        ));
                    }
                    // Shimmering silver waterfall cascading into the clouds below!
                    let wf_x = if far_mesh_idx == 0 { 22.0 } else { -18.0 };
                    isl.spawn((
                        IslandWaterfall {
                            phase: far_mesh_idx as f32 * 2.1,
                        },
                        Mesh2d(meshes.add(Rectangle::new(11.0, 128.0))),
                        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                            0.74, 0.92, 1.0, 0.56,
                        )))),
                        Transform::from_xyz(wf_x, -62.0, 0.18),
                        layer.clone(),
                    ));
                    isl.spawn((
                        Mesh2d(radial_glow_1.clone()),
                        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                            0.88, 0.96, 1.0, 0.48,
                        )))),
                        Transform::from_xyz(wf_x, -124.0, 0.22)
                            .with_scale(Vec3::new(26.0, 14.0, 1.0)),
                        layer.clone(),
                    ));
                });
            }

            // -----------------------------------------------------------------
            // 5. Volumetric WGSL Cumulus Clouds & Two-Layer Horizon Sea of Clouds
            // -----------------------------------------------------------------
            let cloud_quads: [(f32, f32, f32, f32, f32, f32, f32); 5] = [
                (-490.0, 225.0, 320.0, 145.0, 14.0, -6.5, 1.4),
                (440.0, 210.0, 340.0, 152.0, 12.0, -6.5, 3.2),
                (-310.0, -135.0, 380.0, 165.0, 18.0, -5.8, 5.6),
                (340.0, -125.0, 360.0, 160.0, 16.0, -5.8, 7.9),
                (15.0, -210.0, 440.0, 180.0, 11.0, -5.9, 9.4),
            ];
            for (cx, cy, cw, ch, spd, z, seed) in cloud_quads {
                let cmat = cloud_mats.add(SkyCloudMaterial {
                    data: SkyCloudUniform {
                        style: Vec4::new(0.06, 0.0, seed, 0.92),
                        ..default()
                    },
                });
                root.spawn((
                    HarborCloudQuad {
                        base_y: cy,
                        speed: spd,
                        is_sea: false,
                        seed,
                        opacity: 0.92,
                    },
                    Mesh2d(meshes.add(Rectangle::new(cw, ch))),
                    MeshMaterial2d(cmat),
                    Transform::from_xyz(cx, cy, z),
                    layer.clone(),
                ));
            }

            // Two infinite billowing cloud-sea horizons across the entire bottom of the frame.
            for &(cy, ch, z, seed, opacity, scroll) in &[
                (
                    -282.0_f32, 235.0_f32, -5.4_f32, 2.3_f32, 0.88_f32, 0.055_f32,
                ),
                (-322.0, 240.0, -2.5, 6.8, 0.95, 0.085),
            ] {
                let sea_mat = cloud_mats.add(SkyCloudMaterial {
                    data: SkyCloudUniform {
                        style: Vec4::new(scroll, 1.0, seed, opacity),
                        ..default()
                    },
                });
                root.spawn((
                    HarborCloudQuad {
                        base_y: cy,
                        speed: scroll,
                        is_sea: true,
                        seed,
                        opacity,
                    },
                    Mesh2d(meshes.add(Rectangle::new(SKY_W, ch))),
                    MeshMaterial2d(sea_mat),
                    Transform::from_xyz(0.0, cy, z),
                    layer.clone(),
                ));
            }

            // -----------------------------------------------------------------
            // 6. Cruising Storybook Airship (Zeppelin) with Spinning Propeller & Glowing Cabins
            // -----------------------------------------------------------------
            let airship_mat = balloon_mats.add(SkyBalloonMaterial {
                data: SkyBalloonUniform {
                    primary_color: LinearRgba::rgb(0.94, 0.90, 0.80),
                    secondary_color: LinearRgba::rgb(0.86, 0.28, 0.24),
                    accent_color: LinearRgba::rgb(0.92, 0.72, 0.26),
                    burner_color: LinearRgba::rgb(1.0, 0.76, 0.28),
                    params: Vec4::new(0.0, 1.0, 0.0, 0.0),
                    style: Vec4::new(3.0, 9.0, 0.0, 1.7),
                },
            });
            root.spawn((
                SkyAirship {
                    base_y: 256.0,
                    speed: 28.0,
                    phase: 0.7,
                },
                Transform::from_xyz(-420.0, 256.0, -4.5).with_scale(Vec3::splat(0.86)),
                Visibility::Visible,
                layer.clone(),
            ))
            .with_children(|ship| {
                // Tail rudder fins
                ship.spawn((
                    Mesh2d(fin_top_mesh.clone()),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.82, 0.26, 0.22))),
                    ),
                    Transform::from_xyz(-74.0, 18.0, -0.05),
                    layer.clone(),
                ));
                ship.spawn((
                    Mesh2d(fin_top_mesh),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.72, 0.22, 0.20))),
                    ),
                    Transform::from_xyz(-74.0, -18.0, -0.05).with_scale(Vec3::new(1.0, -1.0, 1.0)),
                    layer.clone(),
                ));
                // Shaded WGSL hull
                ship.spawn((
                    HarborBalloonSurface {
                        primary: [0.94, 0.90, 0.80],
                        secondary: [0.86, 0.28, 0.24],
                        accent: [0.92, 0.72, 0.26],
                        pattern_mode: 3.0,
                        stripe_count: 9.0,
                        phase: 1.7,
                        has_burner: false,
                    },
                    Mesh2d(airship_hull_mesh),
                    MeshMaterial2d(airship_mat),
                    Transform::from_xyz(0.0, 0.0, 0.0),
                    layer.clone(),
                ));
                // Suspension cables & wooden brass-trimmed gondola
                for gx in [-22.0_f32, 0.0, 22.0] {
                    ship.spawn((
                        Mesh2d(meshes.add(Rectangle::new(1.8, 18.0))),
                        MeshMaterial2d(
                            color_mats
                                .add(ColorMaterial::from_color(Color::srgb(0.36, 0.26, 0.18))),
                        ),
                        Transform::from_xyz(gx, -34.0, 0.02),
                        layer.clone(),
                    ));
                }
                ship.spawn((
                    Mesh2d(meshes.add(Rectangle::new(64.0, 18.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.46, 0.28, 0.16))),
                    ),
                    Transform::from_xyz(0.0, -45.0, 0.08),
                    layer.clone(),
                ));
                ship.spawn((
                    Mesh2d(meshes.add(Rectangle::new(68.0, 3.2))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.90, 0.72, 0.28))),
                    ),
                    Transform::from_xyz(0.0, -37.0, 0.10),
                    layer.clone(),
                ));
                // Warm glowing porthole cabin windows on the gondola
                for (i, &wx) in [-18.0_f32, -6.0, 6.0, 18.0].iter().enumerate() {
                    ship.spawn((
                        HarborWindowGlow {
                            phase: i as f32 * 0.9,
                        },
                        Mesh2d(meshes.add(Circle::new(3.6))),
                        MeshMaterial2d(
                            color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.86, 0.44))),
                        ),
                        Transform::from_xyz(wx, -45.0, 0.12),
                        layer.clone(),
                    ));
                }
                // Spinning stern brass propeller
                ship.spawn((
                    AirshipPropeller,
                    Transform::from_xyz(-36.0, -45.0, 0.14),
                    Visibility::Visible,
                    layer.clone(),
                ))
                .with_children(|prop| {
                    prop.spawn((
                        Mesh2d(meshes.add(Rectangle::new(3.6, 20.0))),
                        MeshMaterial2d(
                            color_mats
                                .add(ColorMaterial::from_color(Color::srgb(0.92, 0.74, 0.30))),
                        ),
                        Transform::default(),
                        layer.clone(),
                    ));
                    prop.spawn((
                        Mesh2d(meshes.add(Circle::new(3.4))),
                        MeshMaterial2d(
                            color_mats
                                .add(ColorMaterial::from_color(Color::srgb(0.74, 0.54, 0.20))),
                        ),
                        Transform::from_xyz(0.0, 0.0, 0.02),
                        layer.clone(),
                    ));
                });
            });

            // -----------------------------------------------------------------
            // 7. Left Main Floating Island: Sky Harbor Lighthouse & Timber Airship Pier
            // -----------------------------------------------------------------
            let left_rock_mat = island_mats.add(SkyIslandMaterial {
                data: SkyIslandUniform {
                    style: Vec4::new(0.0, 1.15, 0.0, 0.80),
                    ..default()
                },
            });
            let left_pier_mat = island_mats.add(SkyIslandMaterial {
                data: SkyIslandUniform {
                    lit_color: LinearRgba::rgb(0.68, 0.46, 0.26),
                    shade_color: LinearRgba::rgb(0.32, 0.20, 0.12),
                    accent_color: LinearRgba::rgb(0.92, 0.74, 0.30),
                    lantern_glow: LinearRgba::rgb(1.0, 0.80, 0.32),
                    params: Vec4::new(0.0, 1.0, 0.0, 0.0),
                    style: Vec4::new(1.0, 1.0, 0.0, 0.85),
                },
            });
            root.spawn((
                Transform::from_xyz(-462.0, -162.0, -3.6),
                Visibility::Visible,
                layer.clone(),
            ))
            .with_children(|isl| {
                // Sculpted rocky floating cliff underside
                isl.spawn((
                    HarborIslandSurface {
                        is_timber: false,
                        detail_scale: 1.15,
                        moss_or_rivet: 0.80,
                        near_lantern: true,
                    },
                    Mesh2d(left_island_mesh),
                    MeshMaterial2d(left_rock_mat),
                    Transform::from_xyz(0.0, 0.0, 0.0),
                    layer.clone(),
                ));
                // Lush meadow grass cap, bushes & tiny wildflowers
                isl.spawn((
                    Mesh2d(grass_cap_mesh.clone()),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.30, 0.68, 0.36))),
                    ),
                    Transform::from_xyz(0.0, 4.0, 0.08),
                    layer.clone(),
                ));
                for &(bx, by, bs, tint) in &[
                    (-94.0_f32, 10.0_f32, 0.92_f32, Color::srgb(0.22, 0.58, 0.30)),
                    (-72.0, 12.0, 0.74, Color::srgb(0.34, 0.72, 0.38)),
                    (18.0, 12.0, 0.78, Color::srgb(0.26, 0.64, 0.34)),
                ] {
                    isl.spawn((
                        Mesh2d(bush_mesh.clone()),
                        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(tint))),
                        Transform::from_xyz(bx, by, 0.12).with_scale(Vec3::splat(bs)),
                        layer.clone(),
                    ));
                }
                for &(fx, fy, fc) in &[
                    (-86.0_f32, 18.0_f32, Color::srgb(1.0, 0.88, 0.30)),
                    (-68.0, 16.0, Color::srgb(1.0, 0.46, 0.56)),
                    (12.0, 17.0, Color::srgb(1.0, 0.92, 0.42)),
                    (26.0, 15.0, Color::srgb(0.56, 0.86, 1.0)),
                ] {
                    isl.spawn((
                        Mesh2d(meshes.add(Circle::new(3.2))),
                        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(fc))),
                        Transform::from_xyz(fx, fy, 0.16),
                        layer.clone(),
                    ));
                }

                // Sky Harbor striped red-and-cream Lighthouse!
                let lh_x = -38.0;
                for (band_i, &col) in [
                    Color::srgb(0.96, 0.94, 0.88),
                    Color::srgb(0.88, 0.28, 0.24),
                    Color::srgb(0.96, 0.94, 0.88),
                    Color::srgb(0.88, 0.28, 0.24),
                    Color::srgb(0.96, 0.94, 0.88),
                ]
                .iter()
                .enumerate()
                {
                    let w = 44.0 - band_i as f32 * 3.8;
                    let y = 24.0 + band_i as f32 * 22.0;
                    isl.spawn((
                        Mesh2d(meshes.add(Rectangle::new(w, 23.0))),
                        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(col))),
                        Transform::from_xyz(lh_x, y, 0.14),
                        layer.clone(),
                    ));
                }
                // Lighthouse gallery, glass lantern room, brass dome roof & sweeping night beam!
                isl.spawn((
                    Mesh2d(meshes.add(Rectangle::new(40.0, 6.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.84, 0.64, 0.26))),
                    ),
                    Transform::from_xyz(lh_x, 126.0, 0.18),
                    layer.clone(),
                ));
                isl.spawn((
                    HarborWindowGlow { phase: 0.0 },
                    Mesh2d(meshes.add(Rectangle::new(24.0, 22.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.92, 0.56))),
                    ),
                    Transform::from_xyz(lh_x, 140.0, 0.16),
                    layer.clone(),
                ));
                isl.spawn((
                    HarborLanternGlow {
                        phase: 0.4,
                        max_alpha: 0.72,
                    },
                    Mesh2d(radial_glow_1.clone()),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                        1.0, 0.88, 0.42, 0.0,
                    )))),
                    Transform::from_xyz(lh_x, 140.0, 0.24).with_scale(Vec3::splat(62.0)),
                    layer.clone(),
                ));
                // Rotating Lighthouse Beam (shines warmly at dusk & night)
                isl.spawn((
                    LighthouseBeam,
                    Mesh2d(beam_mesh),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                        1.0, 0.92, 0.52, 0.0,
                    )))),
                    Transform::from_xyz(lh_x, 140.0, 0.15),
                    layer.clone(),
                ));
                isl.spawn((
                    Mesh2d(meshes.add(build_svg_polygon_mesh("M -18 0 Q 0 26 18 0 Z", 8))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.82, 0.24, 0.22))),
                    ),
                    Transform::from_xyz(lh_x, 151.0, 0.18),
                    layer.clone(),
                ));
                // Tiny round lighthouse window
                isl.spawn((
                    HarborWindowGlow { phase: 1.5 },
                    Mesh2d(meshes.add(Circle::new(5.5))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.86, 0.42))),
                    ),
                    Transform::from_xyz(lh_x, 70.0, 0.18),
                    layer.clone(),
                ));

                // Timber airship dock pier extending right toward the clouds!
                isl.spawn((
                    HarborIslandSurface {
                        is_timber: true,
                        detail_scale: 1.0,
                        moss_or_rivet: 0.85,
                        near_lantern: true,
                    },
                    Mesh2d(meshes.add(Rectangle::new(118.0, 16.0))),
                    MeshMaterial2d(left_pier_mat),
                    Transform::from_xyz(94.0, 12.0, 0.18),
                    layer.clone(),
                ));
                // Pier railing posts & hanging brass lantern
                for px in [52.0_f32, 82.0, 112.0, 142.0] {
                    isl.spawn((
                        Mesh2d(meshes.add(Rectangle::new(5.0, 26.0))),
                        MeshMaterial2d(
                            color_mats
                                .add(ColorMaterial::from_color(Color::srgb(0.46, 0.28, 0.16))),
                        ),
                        Transform::from_xyz(px, 28.0, 0.16),
                        layer.clone(),
                    ));
                }
                isl.spawn((
                    Mesh2d(meshes.add(Rectangle::new(96.0, 3.6))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.58, 0.38, 0.22))),
                    ),
                    Transform::from_xyz(96.0, 34.0, 0.17),
                    layer.clone(),
                ));
                // Hanging warm pier lantern at the end of the dock
                isl.spawn((
                    Mesh2d(meshes.add(Rectangle::new(4.0, 44.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.32, 0.24, 0.18))),
                    ),
                    Transform::from_xyz(144.0, 40.0, 0.18),
                    layer.clone(),
                ));
                isl.spawn((
                    HarborWindowGlow { phase: 2.3 },
                    Mesh2d(meshes.add(Circle::new(5.5))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.88, 0.44))),
                    ),
                    Transform::from_xyz(152.0, 56.0, 0.20),
                    layer.clone(),
                ));
                isl.spawn((
                    HarborLanternGlow {
                        phase: 2.3,
                        max_alpha: 0.65,
                    },
                    Mesh2d(radial_glow_1.clone()),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                        1.0, 0.82, 0.34, 0.0,
                    )))),
                    Transform::from_xyz(152.0, 56.0, 0.22).with_scale(Vec3::splat(46.0)),
                    layer.clone(),
                ));

                // Aviation red-and-white fluttering windsock near the lighthouse!
                isl.spawn((
                    Mesh2d(meshes.add(Rectangle::new(3.5, 58.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.76, 0.78, 0.82))),
                    ),
                    Transform::from_xyz(24.0, 44.0, 0.18),
                    layer.clone(),
                ));
                isl.spawn((
                    WindsockFlag { phase: 0.6 },
                    Mesh2d(windsock_mesh.clone()),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.96, 0.36, 0.22))),
                    ),
                    Transform::from_xyz(25.0, 70.0, 0.20),
                    layer.clone(),
                ));
            });

            // -----------------------------------------------------------------
            // 8. Right Main Floating Island: Aviator Cottage, Spinning Windmill & Waterfall
            // -----------------------------------------------------------------
            let right_rock_mat = island_mats.add(SkyIslandMaterial {
                data: SkyIslandUniform {
                    style: Vec4::new(0.0, 1.10, 0.0, 0.78),
                    ..default()
                },
            });
            let right_pier_mat = island_mats.add(SkyIslandMaterial {
                data: SkyIslandUniform {
                    lit_color: LinearRgba::rgb(0.68, 0.46, 0.26),
                    shade_color: LinearRgba::rgb(0.32, 0.20, 0.12),
                    accent_color: LinearRgba::rgb(0.92, 0.74, 0.30),
                    lantern_glow: LinearRgba::rgb(1.0, 0.80, 0.32),
                    params: Vec4::new(0.0, 1.0, 0.0, 0.0),
                    style: Vec4::new(1.0, 1.0, 0.0, 0.85),
                },
            });
            root.spawn((
                Transform::from_xyz(468.0, -152.0, -3.6),
                Visibility::Visible,
                layer.clone(),
            ))
            .with_children(|isl| {
                isl.spawn((
                    HarborIslandSurface {
                        is_timber: false,
                        detail_scale: 1.10,
                        moss_or_rivet: 0.78,
                        near_lantern: true,
                    },
                    Mesh2d(right_island_mesh),
                    MeshMaterial2d(right_rock_mat),
                    Transform::from_xyz(0.0, 0.0, 0.0),
                    layer.clone(),
                ));
                isl.spawn((
                    Mesh2d(grass_cap_mesh),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.32, 0.70, 0.38))),
                    ),
                    Transform::from_xyz(0.0, 4.0, 0.08).with_scale(Vec3::new(0.96, 1.0, 1.0)),
                    layer.clone(),
                ));
                // Small shimmering waterfall tumbling off the right island!
                isl.spawn((
                    IslandWaterfall { phase: 4.4 },
                    Mesh2d(meshes.add(Rectangle::new(12.0, 148.0))),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                        0.72, 0.92, 1.0, 0.58,
                    )))),
                    Transform::from_xyz(-54.0, -72.0, 0.10),
                    layer.clone(),
                ));

                // Cozy Aviator Harbor Cottage with sunlit slate roof & warm glowing windows!
                isl.spawn((
                    Mesh2d(meshes.add(Rectangle::new(66.0, 46.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.96, 0.90, 0.78))),
                    ),
                    Transform::from_xyz(24.0, 34.0, 0.14),
                    layer.clone(),
                ));
                isl.spawn((
                    Mesh2d(meshes.add(build_svg_polygon_mesh("M -44 0 L 0 34 L 44 0 Z", 4))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.22, 0.46, 0.72))),
                    ),
                    Transform::from_xyz(24.0, 56.0, 0.16),
                    layer.clone(),
                ));
                // Cozy arched timber door & 2 glowing cottage windows
                isl.spawn((
                    Mesh2d(meshes.add(Rectangle::new(14.0, 22.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.48, 0.28, 0.16))),
                    ),
                    Transform::from_xyz(12.0, 22.0, 0.16),
                    layer.clone(),
                ));
                for (i, &wx) in [34.0_f32, 46.0].iter().enumerate() {
                    isl.spawn((
                        HarborWindowGlow {
                            phase: 3.1 + i as f32,
                        },
                        Mesh2d(meshes.add(Rectangle::new(10.0, 12.0))),
                        MeshMaterial2d(
                            color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.86, 0.42))),
                        ),
                        Transform::from_xyz(wx, 38.0, 0.18),
                        layer.clone(),
                    ));
                }
                isl.spawn((
                    HarborLanternGlow {
                        phase: 3.4,
                        max_alpha: 0.48,
                    },
                    Mesh2d(radial_glow_1.clone()),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                        1.0, 0.80, 0.34, 0.0,
                    )))),
                    Transform::from_xyz(38.0, 38.0, 0.22).with_scale(Vec3::splat(48.0)),
                    layer.clone(),
                ));

                // Whimsical Windmill Tower & Spinning Pinwheel Blades!
                isl.spawn((
                    Mesh2d(
                        meshes.add(build_svg_polygon_mesh("M -15 0 L -9 72 L 9 72 L 15 0 Z", 4)),
                    ),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.72, 0.52, 0.32))),
                    ),
                    Transform::from_xyz(86.0, 12.0, 0.14),
                    layer.clone(),
                ));
                isl.spawn((
                    WindmillBlades,
                    Transform::from_xyz(86.0, 82.0, 0.20),
                    Visibility::Visible,
                    layer.clone(),
                ))
                .with_children(|hub| {
                    for i in 0..4 {
                        let ang = i as f32 * FRAC_PI_2;
                        let col = if i % 2 == 0 {
                            Color::srgb(0.98, 0.94, 0.82)
                        } else {
                            Color::srgb(0.96, 0.72, 0.28)
                        };
                        hub.spawn((
                            Mesh2d(windmill_blade_mesh.clone()),
                            MeshMaterial2d(color_mats.add(ColorMaterial::from_color(col))),
                            Transform::from_rotation(Quat::from_rotation_z(ang)),
                            layer.clone(),
                        ));
                    }
                    hub.spawn((
                        Mesh2d(meshes.add(Circle::new(6.0))),
                        MeshMaterial2d(
                            color_mats
                                .add(ColorMaterial::from_color(Color::srgb(0.88, 0.66, 0.24))),
                        ),
                        Transform::from_xyz(0.0, 0.0, 0.02),
                        layer.clone(),
                    ));
                });

                // Left-extending wooden harbor dock + festive pennant bunting + dock lantern!
                isl.spawn((
                    HarborIslandSurface {
                        is_timber: true,
                        detail_scale: 1.0,
                        moss_or_rivet: 0.85,
                        near_lantern: true,
                    },
                    Mesh2d(meshes.add(Rectangle::new(108.0, 16.0))),
                    MeshMaterial2d(right_pier_mat),
                    Transform::from_xyz(-96.0, 12.0, 0.18),
                    layer.clone(),
                ));
                isl.spawn((
                    Mesh2d(meshes.add(Rectangle::new(4.0, 44.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.32, 0.24, 0.18))),
                    ),
                    Transform::from_xyz(-142.0, 40.0, 0.18),
                    layer.clone(),
                ));
                isl.spawn((
                    HarborWindowGlow { phase: 4.7 },
                    Mesh2d(meshes.add(Circle::new(5.5))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.88, 0.44))),
                    ),
                    Transform::from_xyz(-150.0, 56.0, 0.20),
                    layer.clone(),
                ));
                isl.spawn((
                    HarborLanternGlow {
                        phase: 4.7,
                        max_alpha: 0.65,
                    },
                    Mesh2d(radial_glow_1.clone()),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                        1.0, 0.82, 0.34, 0.0,
                    )))),
                    Transform::from_xyz(-150.0, 56.0, 0.22).with_scale(Vec3::splat(46.0)),
                    layer.clone(),
                ));

                // Festive colorful pennant garland strung from dock post to cottage roof!
                let flag_colors = [
                    Color::srgb(0.96, 0.36, 0.34),
                    Color::srgb(1.0, 0.82, 0.26),
                    Color::srgb(0.28, 0.78, 0.94),
                    Color::srgb(0.36, 0.84, 0.52),
                    Color::srgb(0.86, 0.46, 0.92),
                ];
                for i in 0..6 {
                    let frac = (i as f32 + 0.5) / 6.0;
                    let fx = -136.0 + frac * 126.0;
                    let sag = (frac * PI).sin() * 14.0;
                    let fy = 58.0 + frac * 10.0 - sag;
                    isl.spawn((
                        Mesh2d(pennant_mesh.clone()),
                        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(
                            flag_colors[i % flag_colors.len()],
                        ))),
                        Transform::from_xyz(fx, fy, 0.19),
                        layer.clone(),
                    ));
                }
            });

            // -----------------------------------------------------------------
            // 9. Flotilla of 5 Multi-Part Shaded Silk Hot-Air Balloons with Night Lantern Glow!
            // -----------------------------------------------------------------
            struct BalloonSpec {
                x: f32,
                y: f32,
                z: f32,
                scale: f32,
                bob_amp: f32,
                phase: f32,
                primary: [f32; 3],
                secondary: [f32; 3],
                accent: [f32; 3],
                pattern_mode: f32,
                stripes: f32,
            }
            let balloons = [
                BalloonSpec {
                    x: -468.0,
                    y: 44.0,
                    z: -3.0,
                    scale: 1.06,
                    bob_amp: 20.0,
                    phase: 0.0,
                    primary: [0.95, 0.30, 0.28],
                    secondary: [1.00, 0.88, 0.36],
                    accent: [0.96, 0.78, 0.28],
                    pattern_mode: 0.0,
                    stripes: 6.0,
                },
                BalloonSpec {
                    x: -362.0,
                    y: 178.0,
                    z: -3.4,
                    scale: 0.72,
                    bob_amp: 15.0,
                    phase: 1.6,
                    primary: [0.22, 0.62, 0.94],
                    secondary: [0.98, 0.95, 0.88],
                    accent: [1.00, 0.78, 0.28],
                    pattern_mode: 1.0,
                    stripes: 5.0,
                },
                BalloonSpec {
                    x: 456.0,
                    y: 58.0,
                    z: -2.9,
                    scale: 1.08,
                    bob_amp: 22.0,
                    phase: 2.9,
                    primary: [0.98, 0.56, 0.18],
                    secondary: [0.20, 0.74, 0.72],
                    accent: [1.00, 0.88, 0.42],
                    pattern_mode: 2.0,
                    stripes: 6.0,
                },
                BalloonSpec {
                    x: 358.0,
                    y: -26.0,
                    z: -3.2,
                    scale: 0.70,
                    bob_amp: 16.0,
                    phase: 4.3,
                    primary: [0.76, 0.36, 0.88],
                    secondary: [1.00, 0.84, 0.46],
                    accent: [0.98, 0.76, 0.30],
                    pattern_mode: 0.0,
                    stripes: 6.0,
                },
                BalloonSpec {
                    x: 544.0,
                    y: 196.0,
                    z: -3.5,
                    scale: 0.58,
                    bob_amp: 13.0,
                    phase: 5.5,
                    primary: [0.22, 0.76, 0.52],
                    secondary: [1.00, 0.94, 0.76],
                    accent: [1.00, 0.62, 0.28],
                    pattern_mode: 1.0,
                    stripes: 5.0,
                },
            ];

            for spec in balloons {
                let b_mat = balloon_mats.add(SkyBalloonMaterial {
                    data: SkyBalloonUniform {
                        primary_color: LinearRgba::rgb(
                            spec.primary[0],
                            spec.primary[1],
                            spec.primary[2],
                        ),
                        secondary_color: LinearRgba::rgb(
                            spec.secondary[0],
                            spec.secondary[1],
                            spec.secondary[2],
                        ),
                        accent_color: LinearRgba::rgb(
                            spec.accent[0],
                            spec.accent[1],
                            spec.accent[2],
                        ),
                        burner_color: LinearRgba::rgb(1.0, 0.76, 0.24),
                        params: Vec4::new(0.0, 1.0, 0.0, 0.0),
                        style: Vec4::new(spec.pattern_mode, spec.stripes, 0.0, spec.phase),
                    },
                });
                root.spawn((
                    HotAirBalloon {
                        base_x: spec.x,
                        base_y: spec.y,
                        bob_amp: spec.bob_amp,
                        phase: spec.phase,
                    },
                    Transform::from_xyz(spec.x, spec.y, spec.z).with_scale(Vec3::splat(spec.scale)),
                    Visibility::Visible,
                    layer.clone(),
                ))
                .with_children(|b| {
                    // Silk shaded balloon dome
                    b.spawn((
                        HarborBalloonSurface {
                            primary: spec.primary,
                            secondary: spec.secondary,
                            accent: spec.accent,
                            pattern_mode: spec.pattern_mode,
                            stripe_count: spec.stripes,
                            phase: spec.phase,
                            has_burner: true,
                        },
                        Mesh2d(balloon_dome_mesh.clone()),
                        MeshMaterial2d(b_mat),
                        Transform::from_xyz(0.0, 0.0, 0.0),
                        layer.clone(),
                    ));
                    // Brass crown finial on top
                    b.spawn((
                        Mesh2d(meshes.add(Circle::new(4.5))),
                        MeshMaterial2d(
                            color_mats
                                .add(ColorMaterial::from_color(Color::srgb(0.94, 0.76, 0.30))),
                        ),
                        Transform::from_xyz(0.0, 118.0, 0.05),
                        layer.clone(),
                    ));
                    // Soft radiant night burner aura around the balloon mouth
                    b.spawn((
                        HarborLanternGlow {
                            phase: spec.phase,
                            max_alpha: 0.58,
                        },
                        Mesh2d(radial_glow_1.clone()),
                        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                            1.0, 0.74, 0.22, 0.0,
                        )))),
                        Transform::from_xyz(0.0, 12.0, 0.14).with_scale(Vec3::splat(52.0)),
                        layer.clone(),
                    ));
                    // Flickering golden gas-burner flame beneath the mouth
                    b.spawn((
                        BalloonFlame { phase: spec.phase },
                        Mesh2d(flame_mesh.clone()),
                        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                            1.0, 0.84, 0.26, 0.72,
                        )))),
                        Transform::from_xyz(0.0, -14.0, 0.12),
                        layer.clone(),
                    ));
                    // 4 angled rigging ropes
                    for &(rx, rot_z) in &[
                        (-9.0_f32, -0.10_f32),
                        (-3.5, -0.03),
                        (3.5, 0.03),
                        (9.0, 0.10),
                    ] {
                        b.spawn((
                            Mesh2d(meshes.add(Rectangle::new(1.6, 24.0))),
                            MeshMaterial2d(
                                color_mats
                                    .add(ColorMaterial::from_color(Color::srgb(0.40, 0.28, 0.18))),
                            ),
                            Transform::from_xyz(rx, -11.0, 0.06)
                                .with_rotation(Quat::from_rotation_z(rot_z)),
                            layer.clone(),
                        ));
                    }
                    // Woven wicker basket with brass rim & tiny sandbags!
                    b.spawn((
                        Mesh2d(meshes.add(Rectangle::new(26.0, 19.0))),
                        MeshMaterial2d(
                            color_mats
                                .add(ColorMaterial::from_color(Color::srgb(0.64, 0.42, 0.22))),
                        ),
                        Transform::from_xyz(0.0, -28.0, 0.10),
                        layer.clone(),
                    ));
                    b.spawn((
                        Mesh2d(meshes.add(Rectangle::new(28.0, 4.0))),
                        MeshMaterial2d(
                            color_mats
                                .add(ColorMaterial::from_color(Color::srgb(0.84, 0.62, 0.28))),
                        ),
                        Transform::from_xyz(0.0, -19.5, 0.12),
                        layer.clone(),
                    ));
                    for sx in [-14.0_f32, 14.0] {
                        b.spawn((
                            Mesh2d(meshes.add(Circle::new(3.2))),
                            MeshMaterial2d(
                                color_mats
                                    .add(ColorMaterial::from_color(Color::srgb(0.86, 0.76, 0.56))),
                            ),
                            Transform::from_xyz(sx, -24.0, 0.11),
                            layer.clone(),
                        ));
                    }
                });
            }

            // -----------------------------------------------------------------
            // 10. Playful Paper Sky Kite dancing on a breeze near the left island!
            // -----------------------------------------------------------------
            root.spawn((
                SkyKite {
                    base_x: -366.0,
                    base_y: -36.0,
                    phase: 1.2,
                },
                Transform::from_xyz(-366.0, -36.0, -2.2),
                Visibility::Visible,
                layer.clone(),
            ))
            .with_children(|k| {
                k.spawn((
                    Mesh2d(kite_mesh),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.42, 0.54))),
                    ),
                    Transform::default(),
                    layer.clone(),
                ));
                k.spawn((
                    Mesh2d(meshes.add(Rectangle::new(2.0, 48.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.92, 0.52))),
                    ),
                    Transform::from_xyz(0.0, 0.0, 0.02),
                    layer.clone(),
                ));
                k.spawn((
                    Mesh2d(meshes.add(Rectangle::new(34.0, 2.0))),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.92, 0.52))),
                    ),
                    Transform::from_xyz(0.0, 4.0, 0.02),
                    layer.clone(),
                ));
                // Tail bows fluttering beneath the kite
                for (i, &col) in [
                    Color::srgb(1.0, 0.86, 0.28),
                    Color::srgb(0.32, 0.84, 1.0),
                    Color::srgb(0.42, 0.92, 0.58),
                ]
                .iter()
                .enumerate()
                {
                    let ty = -36.0 - i as f32 * 14.0;
                    let tx = -4.0 - i as f32 * 5.0;
                    k.spawn((
                        Mesh2d(meshes.add(Circle::new(3.6))),
                        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(col))),
                        Transform::from_xyz(tx, ty, 0.02),
                        layer.clone(),
                    ));
                }
            });

            // -----------------------------------------------------------------
            // 11. Translucent Drifting Wind Ribbons & Gliding Sky Birds
            // -----------------------------------------------------------------
            for (idx, &(rx, ry, spd)) in [
                (-310.0_f32, 108.0_f32, 62.0_f32),
                (260.0, -110.0, 50.0),
                (-60.0, 248.0, 72.0),
            ]
            .iter()
            .enumerate()
            {
                root.spawn((
                    WindRibbon {
                        base_y: ry,
                        speed: spd,
                        phase: idx as f32 * 1.9,
                    },
                    Mesh2d(ribbon_mesh.clone()),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                        0.96, 0.98, 1.0, 0.22,
                    )))),
                    Transform::from_xyz(rx, ry, -4.4),
                    layer.clone(),
                ));
            }

            for &(bx, by, spd, ph) in &[
                (-410.0_f32, 222.0_f32, 46.0_f32, 0.0_f32),
                (-372.0, 238.0, 46.0, 0.6),
                (-344.0, 214.0, 46.0, 1.2),
                (290.0, 258.0, 40.0, 2.5),
            ] {
                root.spawn((
                    SkyBird {
                        base_y: by,
                        speed: spd,
                        phase: ph,
                    },
                    Mesh2d(bird_mesh.clone()),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.98, 0.98, 1.0))),
                    ),
                    Transform::from_xyz(bx, by, -4.1),
                    layer.clone(),
                ));
            }
        });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_sky_harbor_celestials_and_sky(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    loop_state: Res<GameLoopState>,
    time: Res<Time>,
    mut state: ResMut<SkyHarborState>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut moon_mats: ResMut<Assets<DesertMoonMaterial>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    sky_q: Query<&MeshMaterial2d<DiurnalSkyMaterial>, With<HarborSkyBackdrop>>,
    mut sun_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<HarborSunDisc>,
            Without<HarborSunCorona>,
            Without<HarborSunHalo>,
            Without<HarborMoonDisc>,
        ),
    >,
    mut corona_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<HarborSunCorona>,
            Without<HarborSunDisc>,
            Without<HarborSunHalo>,
            Without<HarborMoonDisc>,
        ),
    >,
    mut halo_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<HarborSunHalo>,
            Without<HarborSunDisc>,
            Without<HarborSunCorona>,
            Without<HarborMoonDisc>,
        ),
    >,
    mut moon_q: Query<
        (&mut Transform, &MeshMaterial2d<DesertMoonMaterial>),
        (
            With<HarborMoonDisc>,
            Without<HarborSunDisc>,
            Without<HarborSunCorona>,
            Without<HarborSunHalo>,
        ),
    >,
    rainbow_q: Query<(&HarborRainbowBand, &MeshMaterial2d<ColorMaterial>)>,
) {
    if active_scene.current.as_str() != SKY_HARBOR_SCENE_ID {
        return;
    }

    let dt = time.delta_secs();
    let elapsed = time.elapsed_secs();
    let d = &clock.diurnal;

    let target_rainbow = if loop_state.phase == GameLoopPhase::Celebrating {
        1.0
    } else {
        d.weights.morning * 0.28 + d.weights.day * 0.14
    };
    state.rainbow_fade += (target_rainbow - state.rainbow_fade) * (dt * 2.5).min(1.0);

    if let Ok(mat_h) = sky_q.single()
        && let Some(mut mat) = sky_mats.get_mut(&mat_h.0)
    {
        mat.data = SKY_HARBOR_SKY_PALETTE.evaluate_uniform(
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
            mat.color = Color::srgba(1.0, 0.96, 0.78, sun_vis);
        }
    }
    if let Ok((mut tr, mat_h)) = corona_q.single_mut() {
        tr.translation.x = sun_pos.x;
        tr.translation.y = sun_pos.y;
        tr.rotation = Quat::from_rotation_z(elapsed * 0.20);
        let sc = 1.0 + 0.10 * state.celebration_aura + 0.04 * (elapsed * 1.4).sin();
        tr.scale = Vec3::splat(sc);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(
                1.0,
                0.88,
                0.44,
                sun_vis * (0.42 + 0.30 * state.celebration_aura),
            );
        }
    }
    if let Ok((mut tr, mat_h)) = halo_q.single_mut() {
        tr.translation.x = sun_pos.x;
        tr.translation.y = sun_pos.y;
        tr.scale = Vec3::splat(138.0 + 28.0 * state.celebration_aura);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(
                1.0,
                0.90,
                0.52,
                sun_vis * (0.40 + 0.24 * state.celebration_aura),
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
            mat.data.params =
                Vec4::new(moon_vis, elapsed, d.daylight_factor, state.celebration_aura);
        }
    }

    for (band, mat_h) in &rainbow_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let a = band.max_alpha * state.rainbow_fade;
            mat.color = Color::srgba(
                band.base_color[0],
                band.base_color[1],
                band.base_color[2],
                a,
            );
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_sky_harbor_shaders_and_lights(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    state: Res<SkyHarborState>,
    mut balloon_mats: ResMut<Assets<SkyBalloonMaterial>>,
    mut cloud_mats: ResMut<Assets<SkyCloudMaterial>>,
    mut island_mats: ResMut<Assets<SkyIslandMaterial>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    balloon_surf_q: Query<(&HarborBalloonSurface, &MeshMaterial2d<SkyBalloonMaterial>)>,
    cloud_surf_q: Query<(&HarborCloudQuad, &MeshMaterial2d<SkyCloudMaterial>)>,
    island_surf_q: Query<(&HarborIslandSurface, &MeshMaterial2d<SkyIslandMaterial>)>,
    window_q: Query<(&HarborWindowGlow, &MeshMaterial2d<ColorMaterial>)>,
    lantern_q: Query<
        (&HarborLanternGlow, &MeshMaterial2d<ColorMaterial>),
        (Without<HarborWindowGlow>, Without<LighthouseBeam>),
    >,
    mut beam_q: Query<
        (&mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            With<LighthouseBeam>,
            Without<HarborWindowGlow>,
            Without<HarborLanternGlow>,
        ),
    >,
) {
    if active_scene.current.as_str() != SKY_HARBOR_SCENE_ID {
        return;
    }

    let elapsed = time.elapsed_secs();
    let d = &clock.diurnal;
    let w = d.weights;
    let daylight = d.daylight_factor.clamp(0.0, 1.0);
    let night_factor = (1.0 - daylight).clamp(0.0, 1.0);
    let active_az = if daylight > 0.35 {
        d.sun.azimuth_x
    } else {
        d.moon.azimuth_x
    };
    let lantern_level = ((night_factor - 0.12) / 0.42).clamp(0.0, 1.0);
    let burner_level = (lantern_level * 0.92 + state.celebration_aura * 0.55).clamp(0.0, 1.0);

    // 1. Update Silk Balloon & Airship Hull shaders.
    for (surf, mat_h) in &balloon_surf_q {
        if let Some(mut mat) = balloon_mats.get_mut(&mat_h.0) {
            mat.data.primary_color =
                LinearRgba::rgb(surf.primary[0], surf.primary[1], surf.primary[2]);
            mat.data.secondary_color =
                LinearRgba::rgb(surf.secondary[0], surf.secondary[1], surf.secondary[2]);
            mat.data.accent_color = LinearRgba::rgb(surf.accent[0], surf.accent[1], surf.accent[2]);
            mat.data.params = Vec4::new(active_az, daylight, elapsed, state.celebration_aura);
            mat.data.style = Vec4::new(
                surf.pattern_mode,
                surf.stripe_count,
                if surf.has_burner { burner_level } else { 0.0 },
                surf.phase,
            );
        }
    }

    // 2. Update Volumetric Cumulus & Cloud Sea shaders with gorgeous diurnal lighting!
    let lit_top = blend_phase_color(
        w,
        [1.00, 0.94, 0.86],
        [0.99, 0.99, 1.00],
        [0.98, 0.72, 0.64],
        [0.34, 0.44, 0.68],
    )
    .to_linear();
    let shade_mid = blend_phase_color(
        w,
        [0.88, 0.78, 0.80],
        [0.80, 0.88, 0.98],
        [0.64, 0.44, 0.64],
        [0.16, 0.22, 0.40],
    )
    .to_linear();
    let underbelly = blend_phase_color(
        w,
        [1.00, 0.72, 0.54],
        [0.82, 0.90, 0.98],
        [1.00, 0.48, 0.36],
        [0.12, 0.18, 0.34],
    )
    .to_linear();

    for (cloud, mat_h) in &cloud_surf_q {
        if let Some(mut mat) = cloud_mats.get_mut(&mat_h.0) {
            mat.data.lit_top = lit_top;
            mat.data.shade_mid = shade_mid;
            mat.data.underbelly_tint = underbelly;
            mat.data.params = Vec4::new(elapsed, daylight, active_az, state.celebration_aura);
            mat.data.style = Vec4::new(
                if cloud.is_sea { cloud.speed } else { 0.06 },
                if cloud.is_sea { 1.0 } else { 0.0 },
                cloud.seed,
                cloud.opacity,
            );
        }
    }

    // 3. Update Floating Island Cliff & Timber Pier shaders.
    let rock_lit = blend_phase_color(
        w,
        [0.84, 0.64, 0.48],
        [0.78, 0.64, 0.50],
        [0.74, 0.48, 0.42],
        [0.26, 0.30, 0.44],
    )
    .to_linear();
    let rock_shade = blend_phase_color(
        w,
        [0.44, 0.34, 0.36],
        [0.38, 0.34, 0.40],
        [0.34, 0.22, 0.32],
        [0.10, 0.13, 0.24],
    )
    .to_linear();
    let rock_moss = blend_phase_color(
        w,
        [0.34, 0.66, 0.36],
        [0.30, 0.68, 0.38],
        [0.28, 0.48, 0.32],
        [0.12, 0.28, 0.24],
    )
    .to_linear();
    let timber_lit = blend_phase_color(
        w,
        [0.74, 0.50, 0.28],
        [0.68, 0.46, 0.26],
        [0.66, 0.38, 0.24],
        [0.24, 0.18, 0.18],
    )
    .to_linear();
    let timber_shade = blend_phase_color(
        w,
        [0.38, 0.24, 0.14],
        [0.34, 0.22, 0.14],
        [0.30, 0.16, 0.14],
        [0.10, 0.08, 0.12],
    )
    .to_linear();

    for (surf, mat_h) in &island_surf_q {
        if let Some(mut mat) = island_mats.get_mut(&mat_h.0) {
            if surf.is_timber {
                mat.data.lit_color = timber_lit;
                mat.data.shade_color = timber_shade;
                mat.data.accent_color = LinearRgba::rgb(0.92, 0.74, 0.30);
            } else {
                mat.data.lit_color = rock_lit;
                mat.data.shade_color = rock_shade;
                mat.data.accent_color = rock_moss;
            }
            mat.data.params = Vec4::new(active_az, daylight, elapsed, state.celebration_aura);
            mat.data.style = Vec4::new(
                if surf.is_timber { 1.0 } else { 0.0 },
                surf.detail_scale,
                if surf.near_lantern {
                    lantern_level
                } else {
                    0.0
                },
                surf.moss_or_rivet,
            );
        }
    }

    // 4. Warm cottage, lighthouse & airship windows + radial lantern halos + rotating lighthouse beam.
    for (win, mat_h) in &window_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let pulse = 0.90 + 0.10 * (elapsed * 3.8 + win.phase).sin();
            let r = 0.78 + 0.22 * lantern_level;
            let g = 0.84 + 0.08 * lantern_level;
            let b = 0.92 - 0.50 * lantern_level;
            mat.color = Color::srgb((r * pulse).min(1.0), (g * pulse).min(1.0), b.max(0.25));
        }
    }
    for (glow, mat_h) in &lantern_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let flicker = 0.84 + 0.16 * (elapsed * 5.2 + glow.phase).sin();
            let a = (lantern_level + state.celebration_aura * 0.35).clamp(0.0, 1.0)
                * glow.max_alpha
                * flicker;
            mat.color = Color::srgba(1.0, 0.82, 0.34, a);
        }
    }
    if let Ok((mut tr, mat_h)) = beam_q.single_mut() {
        // Gentle sweeping searchlight arc across the evening/night sky!
        let sweep = (elapsed * 0.65).sin() * 0.42 + 0.12;
        tr.rotation = Quat::from_rotation_z(sweep);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let beam_a = (lantern_level * 0.30 + state.celebration_aura * 0.16).clamp(0.0, 0.42);
            mat.color = Color::srgba(1.0, 0.92, 0.56, beam_a);
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_sky_harbor_aircraft_and_clouds(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    loop_state: Res<GameLoopState>,
    time: Res<Time>,
    mut state: ResMut<SkyHarborState>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    mut cloud_q: Query<
        (&HarborCloudQuad, &mut Transform),
        (
            Without<HotAirBalloon>,
            Without<BalloonFlame>,
            Without<SkyAirship>,
            Without<AirshipPropeller>,
        ),
    >,
    mut balloon_q: Query<
        (&HotAirBalloon, &mut Transform),
        (
            Without<HarborCloudQuad>,
            Without<BalloonFlame>,
            Without<SkyAirship>,
            Without<AirshipPropeller>,
        ),
    >,
    mut flame_q: Query<
        (
            &BalloonFlame,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<HarborCloudQuad>,
            Without<HotAirBalloon>,
            Without<SkyAirship>,
            Without<AirshipPropeller>,
        ),
    >,
    mut airship_q: Query<
        (&SkyAirship, &mut Transform),
        (
            Without<HarborCloudQuad>,
            Without<HotAirBalloon>,
            Without<BalloonFlame>,
            Without<AirshipPropeller>,
        ),
    >,
    mut prop_q: Query<
        &mut Transform,
        (
            With<AirshipPropeller>,
            Without<HarborCloudQuad>,
            Without<HotAirBalloon>,
            Without<BalloonFlame>,
            Without<SkyAirship>,
        ),
    >,
) {
    if active_scene.current.as_str() != SKY_HARBOR_SCENE_ID {
        return;
    }

    let dt = time.delta_secs();
    let elapsed = time.elapsed_secs();
    let daylight = clock.diurnal.daylight_factor.clamp(0.0, 1.0);
    let night_factor = 1.0 - daylight;

    let target_lift = if loop_state.phase == GameLoopPhase::Celebrating {
        72.0
    } else {
        0.0
    };
    state.lift_boost += (target_lift - state.lift_boost) * (dt * 2.6).min(1.0);

    let target_sway = if loop_state.phase == GameLoopPhase::ShowingCorrection {
        1.0
    } else {
        0.0
    };
    state.wind_sway += (target_sway - state.wind_sway) * (dt * 3.8).min(1.0);

    for (cloud, mut tr) in &mut cloud_q {
        if !cloud.is_sea {
            tr.translation.x += cloud.speed * dt;
            if tr.translation.x > 840.0 {
                tr.translation.x = -840.0;
            }
            tr.translation.y = cloud.base_y + (elapsed * 0.45 + cloud.seed).sin() * 5.0;
        } else {
            tr.translation.y = cloud.base_y + (elapsed * 0.35 + cloud.seed).sin() * 4.0;
        }
    }

    for (b, mut tr) in &mut balloon_q {
        let bob = (elapsed * 1.08 + b.phase).sin() * b.bob_amp;
        let gust = (elapsed * 4.0 + b.phase).sin() * state.wind_sway;
        tr.translation.x = b.base_x + gust * 18.0 + (elapsed * 0.42 + b.phase).cos() * 7.0;
        tr.translation.y = b.base_y + bob + state.lift_boost;
        tr.rotation = Quat::from_rotation_z(gust * 0.14 + (elapsed * 0.72 + b.phase).cos() * 0.035);
    }

    for (flame, mut tr, mat_h) in &mut flame_q {
        let pulse = 0.76 + 0.24 * (elapsed * 9.5 + flame.phase * 2.1).sin();
        let boost = 0.55 + 0.45 * night_factor + 0.45 * state.celebration_aura;
        tr.scale = Vec3::new(
            0.85 + 0.18 * pulse,
            (0.72 + 0.46 * pulse) * boost.min(1.35),
            1.0,
        );
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(
                1.0,
                0.84,
                0.28,
                (0.45 + 0.50 * night_factor + 0.30 * state.celebration_aura).min(1.0),
            );
        }
    }

    for (ship, mut tr) in &mut airship_q {
        tr.translation.x += ship.speed * dt;
        if tr.translation.x > 780.0 {
            tr.translation.x = -780.0;
        }
        tr.translation.y =
            ship.base_y + (elapsed * 0.85 + ship.phase).sin() * 9.0 + state.lift_boost * 0.35;
        tr.rotation = Quat::from_rotation_z((elapsed * 0.85 + ship.phase).cos() * 0.025);
    }
    for mut tr in &mut prop_q {
        tr.scale.y = (elapsed * 22.0).sin().abs().max(0.18);
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_sky_harbor_island_life(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    state: Res<SkyHarborState>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    mut windmill_q: Query<
        &mut Transform,
        (
            With<WindmillBlades>,
            Without<WindsockFlag>,
            Without<SkyKite>,
            Without<WindRibbon>,
            Without<SkyBird>,
        ),
    >,
    mut windsock_q: Query<
        (&WindsockFlag, &mut Transform),
        (
            Without<WindmillBlades>,
            Without<SkyKite>,
            Without<WindRibbon>,
            Without<SkyBird>,
        ),
    >,
    mut kite_q: Query<
        (&SkyKite, &mut Transform),
        (
            Without<WindmillBlades>,
            Without<WindsockFlag>,
            Without<WindRibbon>,
            Without<SkyBird>,
        ),
    >,
    mut ribbon_q: Query<
        (&WindRibbon, &mut Transform),
        (
            Without<WindmillBlades>,
            Without<WindsockFlag>,
            Without<SkyKite>,
            Without<SkyBird>,
        ),
    >,
    mut bird_q: Query<
        (&SkyBird, &mut Transform, &MeshMaterial2d<ColorMaterial>),
        (
            Without<WindmillBlades>,
            Without<WindsockFlag>,
            Without<SkyKite>,
            Without<WindRibbon>,
            Without<IslandWaterfall>,
        ),
    >,
    waterfall_q: Query<(&IslandWaterfall, &MeshMaterial2d<ColorMaterial>), Without<SkyBird>>,
) {
    if active_scene.current.as_str() != SKY_HARBOR_SCENE_ID {
        return;
    }

    let dt = time.delta_secs();
    let elapsed = time.elapsed_secs();
    let daylight = clock.diurnal.daylight_factor.clamp(0.0, 1.0);

    let spin_rate = 1.15 + 1.45 * state.wind_sway + 0.90 * state.celebration_aura;
    for mut tr in &mut windmill_q {
        tr.rotate_z(-spin_rate * dt);
    }

    for (sock, mut tr) in &mut windsock_q {
        let flutter = (elapsed * (4.2 + 3.0 * state.wind_sway) + sock.phase).sin() * 0.12;
        tr.rotation = Quat::from_rotation_z(flutter);
        tr.scale.x = 0.92 + 0.10 * (elapsed * 5.6 + sock.phase).cos();
    }

    for (kite, mut tr) in &mut kite_q {
        let dance_x = (elapsed * 1.45 + kite.phase).sin() * 14.0 + state.wind_sway * 12.0;
        let dance_y = (elapsed * 2.1 + kite.phase).cos() * 11.0 + state.lift_boost * 0.30;
        tr.translation.x = kite.base_x + dance_x;
        tr.translation.y = kite.base_y + dance_y;
        tr.rotation = Quat::from_rotation_z(-0.18 + (elapsed * 2.3 + kite.phase).sin() * 0.16);
    }

    for (rib, mut tr) in &mut ribbon_q {
        tr.translation.x += rib.speed * dt;
        if tr.translation.x > 760.0 {
            tr.translation.x = -760.0;
        }
        tr.translation.y = rib.base_y + (elapsed * 1.7 + rib.phase).sin() * 10.0;
    }

    for (bird, mut tr, mat_h) in &mut bird_q {
        tr.translation.x += bird.speed * dt;
        if tr.translation.x > 720.0 {
            tr.translation.x = -720.0;
        }
        tr.translation.y = bird.base_y + (elapsed * 2.0 + bird.phase).sin() * 10.0;
        let flap = 0.72 + 0.34 * (elapsed * 6.5 + bird.phase).sin();
        tr.scale = Vec3::new(1.0, flap, 1.0);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let bird_vis = ((daylight - 0.08) / 0.35).clamp(0.18, 0.96);
            mat.color = Color::srgba(0.98, 0.97, 0.96, bird_vis);
        }
    }

    for (wf, mat_h) in &waterfall_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let shimmer = 0.85 + 0.15 * (elapsed * 6.0 + wf.phase).sin();
            let base = blend_phase_color(
                clock.diurnal.weights,
                [0.90, 0.92, 1.00],
                [0.74, 0.92, 1.00],
                [0.98, 0.76, 0.78],
                [0.36, 0.56, 0.84],
            );
            let s = base.to_srgba();
            mat.color = Color::srgba(
                (s.red * shimmer).min(1.0),
                (s.green * shimmer).min(1.0),
                (s.blue * shimmer).min(1.0),
                0.54 + 0.12 * shimmer,
            );
        }
    }
}

fn emit_sky_harbor_particles_and_feedback(
    active_scene: Res<ActiveScene>,
    clock: Res<GameClockState>,
    loop_state: Res<GameLoopState>,
    time: Res<Time>,
    mut state: ResMut<SkyHarborState>,
    mut answers: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    if active_scene.current.as_str() != SKY_HARBOR_SCENE_ID {
        return;
    }

    let dt = time.delta_secs();
    let target_aura = if loop_state.phase == GameLoopPhase::Celebrating {
        1.0
    } else {
        0.0
    };
    state.celebration_aura += (target_aura - state.celebration_aura) * (dt * 4.0).min(1.0);

    // Gentle continuous ambient particles: sunlit cloud sparkles by day, warm burner embers by night!
    state.ambient_timer += dt;
    if state.ambient_timer >= 0.48 {
        state.ambient_timer = 0.0;
        let is_night = clock.diurnal.daylight_factor < 0.40;
        let (origin, colors, shape) = if is_night {
            (
                Vec2::new(
                    if (time.elapsed_secs() as u32).is_multiple_of(2) {
                        -468.0
                    } else {
                        456.0
                    },
                    38.0,
                ),
                vec![
                    Color::srgba(1.0, 0.84, 0.34, 0.80),
                    Color::srgba(1.0, 0.66, 0.24, 0.72),
                ],
                ParticleShape::Star,
            )
        } else {
            (
                Vec2::new(0.0, 120.0),
                vec![
                    Color::srgba(1.0, 0.96, 0.78, 0.55),
                    Color::srgba(0.84, 0.95, 1.0, 0.52),
                ],
                ParticleShape::Circle,
            )
        };
        bursts.write(ParticleBurstMessage {
            origin,
            spread: if is_night {
                Vec2::new(26.0, 18.0)
            } else {
                Vec2::new(540.0, 200.0)
            },
            count: 2,
            shape,
            colors,
            speed_min: 14.0,
            speed_max: 36.0,
            angle_min_rad: 0.75,
            angle_max_rad: 2.35,
            gravity: Vec2::new(6.0, 12.0),
            lifetime_min: 1.4,
            lifetime_max: 2.4,
            start_scale: 0.42,
            end_scale: 0.08,
            z_depth: -2.0,
        });
    }

    for ev in answers.read() {
        if ev.evaluation.is_correct {
            // Central celebratory sky-confetti burst + twin harbor island fireworks (76 particles total!).
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(0.0, 10.0),
                spread: Vec2::new(65.0, 50.0),
                count: 40,
                shape: ParticleShape::Diamond,
                colors: vec![
                    Color::srgb(1.0, 0.86, 0.26),
                    Color::srgb(1.0, 0.42, 0.54),
                    Color::srgb(0.30, 0.84, 1.0),
                    Color::srgb(0.40, 0.94, 0.62),
                    Color::srgb(0.84, 0.52, 1.0),
                ],
                speed_min: 120.0,
                speed_max: 330.0,
                angle_min_rad: 0.0,
                angle_max_rad: TAU,
                gravity: Vec2::new(0.0, -135.0),
                lifetime_min: 1.2,
                lifetime_max: 2.3,
                start_scale: 1.25,
                end_scale: 0.24,
                z_depth: 2.5,
            });
            for island_x in [-445.0_f32, 445.0] {
                bursts.write(ParticleBurstMessage {
                    origin: Vec2::new(island_x, -20.0),
                    spread: Vec2::new(45.0, 35.0),
                    count: 18,
                    shape: ParticleShape::Star,
                    colors: vec![
                        Color::srgb(1.0, 0.92, 0.36),
                        Color::srgb(1.0, 0.58, 0.32),
                        Color::srgb(0.46, 0.90, 1.0),
                    ],
                    speed_min: 95.0,
                    speed_max: 240.0,
                    angle_min_rad: 0.5,
                    angle_max_rad: 2.6,
                    gravity: Vec2::new(0.0, -90.0),
                    lifetime_min: 1.1,
                    lifetime_max: 2.0,
                    start_scale: 1.05,
                    end_scale: 0.20,
                    z_depth: 2.4,
                });
            }
        } else {
            // Soft drifting cloud-mist puff on miss (gentle & friendly for kids).
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(-240.0, 40.0),
                spread: Vec2::new(110.0, 110.0),
                count: 14,
                shape: ParticleShape::Circle,
                colors: vec![
                    Color::srgba(0.92, 0.96, 1.0, 0.52),
                    Color::srgba(0.84, 0.90, 0.98, 0.44),
                ],
                speed_min: 65.0,
                speed_max: 125.0,
                angle_min_rad: -0.18,
                angle_max_rad: 0.18,
                gravity: Vec2::new(14.0, -10.0),
                lifetime_min: 0.9,
                lifetime_max: 1.6,
                start_scale: 0.65,
                end_scale: 0.18,
                z_depth: 2.1,
            });
        }
    }
}
