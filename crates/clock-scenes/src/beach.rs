//! Scene 5: Azure Coast (Côte d'Azur) Mediterranean beach world.
//! Stratified limestone calanque cliffs, perched Riviera village & lighthouse,
//! transparent depth-graded azure water with sunlit caustics, arching coastal palms,
//! moored sailboat, gliding seagulls, leaping dolphins, and a Riviera glazed-ceramic clock.
mod landscape;
pub mod materials;
mod wildlife;

use bevy::camera::visibility::RenderLayers;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

use clock_core::{CelestialBodyState, GameLoopPhase, SceneId, SceneMetadata};
use clock_engine::game_loop::GameLoopState;
use clock_engine::resources::{
    AnswerEvaluatedMessage, ClockDialStyle, ClockHandStyle, ClockTheme, ClockVisualExtras,
    GameClockState, SpawnSceneMessage,
};
use clock_engine::scene_plugin::{ActiveScene, CelestialDisc, ClockScenePlugin, SceneRoot};
use clock_engine::viewport::{LayoutState, SCENE_2D_LAYER, WORLD_HEIGHT};

pub(crate) use materials::BeachShaders;
use materials::{
    BeachCliffMaterial, BeachCliffUniform, BeachFoliageMaterial, BeachFoliageUniform,
    BeachSandMaterial, BeachSandUniform, BeachWaterMaterial, BeachWaterUniform,
};

use crate::desert_shaders::{DesertMoonMaterial, DesertMoonUniform};
use crate::particles::{ParticleBurstMessage, ParticleShape};
use crate::sky_shader::{DiurnalSkyMaterial, DiurnalSkyPalette, blend_phase_color};

pub const BEACH_SCENE_ID: &str = "beach";

const SKY_W: f32 = 1920.0;
const SKY_H: f32 = 420.0;
const SKY_TOP: f32 = 368.0;
const SKY_CENTER_Y: f32 = SKY_TOP - SKY_H * 0.5;
const MOON_RADIUS: f32 = 34.0;

/// Diurnal WGSL sky palette tailored for the Mediterranean Azure Coast world.
pub const BEACH_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.16, 0.44, 0.72],
    zenith_day: [0.055, 0.44, 0.78],
    zenith_evening: [0.15, 0.24, 0.46],
    zenith_night: [0.012, 0.042, 0.115],
    horizon_morning: [1.0, 0.76, 0.54],
    horizon_day: [0.68, 0.91, 0.98],
    horizon_evening: [1.0, 0.56, 0.36],
    horizon_night: [0.13, 0.24, 0.42],
    sun_glow_morning: [1.0, 0.74, 0.42],
    sun_glow_day: [1.0, 0.96, 0.80],
    sun_glow_evening: [1.0, 0.52, 0.28],
    star_intensity: 0.84,
    heat_shimmer: 0.08,
    cloud_density: 0.52,
};

/// Mediterranean glazed-azure ceramic, warm brushed brass & sunlit limestone clock theme.
pub fn beach_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.055, 0.36, 0.58),
        bezel_metallic: 0.20,
        face_color: Color::srgb(0.99, 0.97, 0.91),
        inner_ring_color: Color::srgb(0.84, 0.66, 0.28),
        major_tick_color: Color::srgb(0.08, 0.22, 0.38),
        minor_tick_color: Color::srgb(0.42, 0.54, 0.62),
        hour_numeral_color: Color::srgb(0.07, 0.20, 0.36),
        minute_numeral_color: Color::srgb(0.98, 0.97, 0.90),
        hour_hand_color: Color::srgb(0.82, 0.58, 0.18),
        minute_hand_color: Color::srgb(0.06, 0.36, 0.64),
        second_hand_color: Color::srgb(0.88, 0.36, 0.24),
        hour_hand_hint_color: Color::srgb(0.86, 0.48, 0.14),
        minute_hand_hint_color: Color::srgb(0.07, 0.46, 0.72),
        second_hand_hint_color: Color::srgb(0.90, 0.38, 0.24),
        center_cap_color: Color::srgb(0.92, 0.74, 0.30),
        hour_sector_color: Color::srgba(0.96, 0.76, 0.26, 0.32),
        minute_arc_color: Color::srgba(0.10, 0.58, 0.78, 0.38),
        spin_glint_color: Color::srgba(0.76, 0.95, 1.0, 0.86),
    }
}

/// Scene 5: Azure Coast (Côte d'Azur) plugin.
pub struct BeachScenePlugin;

impl ClockScenePlugin for BeachScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(BEACH_SCENE_ID),
            title_i18n_key: "scene-beach-title".to_string(),
            description_i18n_key: "scene-beach-desc".to_string(),
            music_profile_id: "beach".to_string(),
            accent_rgb: [0.12, 0.62, 0.78],
        }
    }

    fn build_scene(&self, app: &mut App) {
        crate::sampling::install(app);
        app.init_resource::<Assets<DesertMoonMaterial>>()
            .init_resource::<Assets<BeachCliffMaterial>>()
            .init_resource::<Assets<BeachWaterMaterial>>()
            .init_resource::<Assets<BeachSandMaterial>>()
            .init_resource::<Assets<BeachFoliageMaterial>>()
            .init_resource::<BeachState>()
            .add_systems(
                Update,
                (
                    spawn_beach,
                    animate_beach.after(clock_engine::viewport::sync_viewports_and_clock_scale),
                )
                    .chain()
                    .run_if(in_beach),
            )
            .add_systems(
                PostUpdate,
                emit_beach_particles_and_feedback
                    .run_if(in_beach)
                    .before(crate::particles::ParticleSpawnSet),
            );
    }
}

fn in_beach(scene: Res<ActiveScene>) -> bool {
    scene.current.as_str() == BEACH_SCENE_ID
}

#[derive(Resource, Default)]
struct BeachState {
    stage: Option<Stage>,
    spray_timer: f32,
    glint_timer: f32,
    celebration_aura: f32,
}

#[derive(SystemParam)]
struct BeachPaints<'w> {
    color: ResMut<'w, Assets<ColorMaterial>>,
    sky: ResMut<'w, Assets<DiurnalSkyMaterial>>,
    moon: ResMut<'w, Assets<DesertMoonMaterial>>,
    cliff: ResMut<'w, Assets<BeachCliffMaterial>>,
    water: ResMut<'w, Assets<BeachWaterMaterial>>,
    sand: ResMut<'w, Assets<BeachSandMaterial>>,
    foliage: ResMut<'w, Assets<BeachFoliageMaterial>>,
}

#[derive(Clone, Copy, Component)]
enum BeachLayer {
    Sky,
    Sun,
    Moon,
    FarHeadland,
    Water,
    Sand,
    LeftCliff,
    LeftVillage,
    LeftVillageWindows,
    LighthouseBeam,
    LeftTrees,
    RightCliff,
    RightPalmTrunks,
    RightPalmCrown { idx: usize },
    LeftPalmTrunk,
    LeftPalmCrown,
    Sailboat,
    SailboatFoam,
    SailboatLantern,
    Dolphin { idx: usize },
    DolphinSplash { idx: usize },
    Seagull { idx: usize },
    SeagullWing { idx: usize, side: f32 },
    ForegroundBoulders { is_left: bool },
    ForegroundProps { is_left: bool },
    ForegroundGrass { is_left: bool },
}

#[derive(Clone)]
enum SurfacePaint {
    Sky,
    Moon,
    Cliff(usize), // 0 = far cliff, 1 = midground cliffs, 2 = foreground boulders
    Water,
    Sand,
    Foliage(usize), // 0 = hillside cypress/pines, 1 = palms & foreground grass
    Color(Handle<ColorMaterial>),
}

struct Stage {
    layers: Vec<(BeachLayer, Handle<Mesh>, SurfacePaint, f32)>,
    sky: Handle<DiurnalSkyMaterial>,
    moon: Handle<DesertMoonMaterial>,
    cliffs: [Handle<BeachCliffMaterial>; 3],
    water: Handle<BeachWaterMaterial>,
    sand: Handle<BeachSandMaterial>,
    foliage: [Handle<BeachFoliageMaterial>; 2],
    sun: Handle<ColorMaterial>,
    village: Handle<ColorMaterial>,
    windows: Handle<ColorMaterial>,
    beam: Handle<ColorMaterial>,
    palm_trunks: Handle<ColorMaterial>,
    boat: Handle<ColorMaterial>,
    boat_foam: Handle<ColorMaterial>,
    boat_lantern: Handle<ColorMaterial>,
    dolphin: Handle<ColorMaterial>,
    splash: Handle<ColorMaterial>,
    gull: Handle<ColorMaterial>,
    props: Handle<ColorMaterial>,
}

fn build_stage(meshes: &mut Assets<Mesh>, paints: &mut BeachPaints) -> Stage {
    let sky = paints.sky.add(DiurnalSkyMaterial::default());
    let moon = paints.moon.add(DesertMoonMaterial::default());
    let cliffs = std::array::from_fn(|_| paints.cliff.add(BeachCliffMaterial::default()));
    let water = paints.water.add(BeachWaterMaterial::default());
    let sand = paints.sand.add(BeachSandMaterial::default());
    let foliage = std::array::from_fn(|_| paints.foliage.add(BeachFoliageMaterial::default()));

    let sun = paints.color.add(ColorMaterial::from(Color::WHITE));
    let village = paints.color.add(ColorMaterial::from(Color::WHITE));
    let windows = paints
        .color
        .add(ColorMaterial::from(Color::srgba(1.0, 0.85, 0.45, 0.0)));
    let beam = paints
        .color
        .add(ColorMaterial::from(Color::srgba(1.0, 0.94, 0.72, 0.0)));
    let palm_trunks = paints.color.add(ColorMaterial::from(Color::WHITE));
    let boat = paints.color.add(ColorMaterial::from(Color::WHITE));
    let boat_foam = paints
        .color
        .add(ColorMaterial::from(Color::srgba(1.0, 1.0, 1.0, 0.85)));
    let boat_lantern = paints
        .color
        .add(ColorMaterial::from(Color::srgba(1.0, 0.86, 0.50, 0.0)));
    let dolphin = paints.color.add(ColorMaterial::from(Color::WHITE));
    let splash = paints
        .color
        .add(ColorMaterial::from(Color::srgba(1.0, 1.0, 1.0, 0.0)));
    let gull = paints.color.add(ColorMaterial::from(Color::WHITE));
    let props = paints.color.add(ColorMaterial::from(Color::WHITE));

    let gull_body_mesh = meshes.add(wildlife::seagull_body());
    let gull_wing_l = meshes.add(wildlife::seagull_wing(-1.0));
    let gull_wing_r = meshes.add(wildlife::seagull_wing(1.0));
    let dolphin_mesh = meshes.add(wildlife::dolphin());
    let splash_mesh = meshes.add(wildlife::splash_ring());

    let mut layers = vec![
        (
            BeachLayer::Sky,
            meshes.add(landscape::top_down_quad(SKY_W, SKY_H)),
            SurfacePaint::Sky,
            -25.0,
        ),
        (
            BeachLayer::Sun,
            meshes.add(landscape::sun()),
            SurfacePaint::Color(sun.clone()),
            -22.0,
        ),
        (
            BeachLayer::Moon,
            meshes.add(landscape::top_down_quad(
                MOON_RADIUS * 2.6,
                MOON_RADIUS * 2.6,
            )),
            SurfacePaint::Moon,
            -21.5,
        ),
        (
            BeachLayer::FarHeadland,
            meshes.add(landscape::far_headland()),
            SurfacePaint::Cliff(0),
            -18.0,
        ),
        (
            BeachLayer::Sand,
            meshes.add(landscape::foreground_sand_ribbon()),
            SurfacePaint::Sand,
            -15.5,
        ),
        (
            BeachLayer::Water,
            meshes.add(landscape::top_down_quad(
                landscape::WATER_W,
                landscape::WATER_H,
            )),
            SurfacePaint::Water,
            -14.0,
        ),
        (
            BeachLayer::LeftCliff,
            meshes.add(landscape::left_calanque_cliff()),
            SurfacePaint::Cliff(1),
            -11.0,
        ),
        (
            BeachLayer::LeftVillage,
            meshes.add(landscape::riviera_village()),
            SurfacePaint::Color(village.clone()),
            -10.2,
        ),
        (
            BeachLayer::LeftVillageWindows,
            meshes.add(landscape::riviera_village_windows()),
            SurfacePaint::Color(windows.clone()),
            -9.8,
        ),
        (
            BeachLayer::LighthouseBeam,
            meshes.add(landscape::lighthouse_beam()),
            SurfacePaint::Color(beam.clone()),
            -9.5,
        ),
        (
            BeachLayer::LeftTrees,
            meshes.add(landscape::hillside_trees()),
            SurfacePaint::Foliage(0),
            -9.2,
        ),
        (
            BeachLayer::SailboatFoam,
            meshes.add(wildlife::sailboat_foam()),
            SurfacePaint::Color(boat_foam.clone()),
            -10.6,
        ),
        (
            BeachLayer::Sailboat,
            meshes.add(wildlife::sailboat()),
            SurfacePaint::Color(boat.clone()),
            -10.4,
        ),
        (
            BeachLayer::SailboatLantern,
            meshes.add(wildlife::sailboat_lantern()),
            SurfacePaint::Color(boat_lantern.clone()),
            -10.2,
        ),
        (
            BeachLayer::RightCliff,
            meshes.add(landscape::right_headland_cliff()),
            SurfacePaint::Cliff(1),
            -8.8,
        ),
        (
            BeachLayer::RightPalmTrunks,
            meshes.add(landscape::palm_trunks(&landscape::RIGHT_PALMS)),
            SurfacePaint::Color(palm_trunks.clone()),
            -8.2,
        ),
        (
            BeachLayer::LeftPalmTrunk,
            meshes.add(landscape::palm_trunks(&[landscape::LEFT_PALM])),
            SurfacePaint::Color(palm_trunks.clone()),
            -8.0,
        ),
        (
            BeachLayer::LeftPalmCrown,
            meshes.add(landscape::palm_crown(
                landscape::LEFT_PALM.frond_scale,
                landscape::LEFT_PALM.seed,
            )),
            SurfacePaint::Foliage(1),
            -7.7,
        ),
        (
            BeachLayer::ForegroundBoulders { is_left: true },
            meshes.add(landscape::foreground_boulders(true)),
            SurfacePaint::Cliff(2),
            -6.8,
        ),
        (
            BeachLayer::ForegroundBoulders { is_left: false },
            meshes.add(landscape::foreground_boulders(false)),
            SurfacePaint::Cliff(2),
            -6.8,
        ),
        (
            BeachLayer::ForegroundProps { is_left: true },
            meshes.add(landscape::foreground_coastal_props(true)),
            SurfacePaint::Color(props.clone()),
            -6.4,
        ),
        (
            BeachLayer::ForegroundProps { is_left: false },
            meshes.add(landscape::foreground_coastal_props(false)),
            SurfacePaint::Color(props.clone()),
            -6.4,
        ),
        (
            BeachLayer::ForegroundGrass { is_left: true },
            meshes.add(landscape::sea_grass_tufts(true)),
            SurfacePaint::Foliage(1),
            -6.0,
        ),
        (
            BeachLayer::ForegroundGrass { is_left: false },
            meshes.add(landscape::sea_grass_tufts(false)),
            SurfacePaint::Foliage(1),
            -6.0,
        ),
    ];

    for (idx, palm) in landscape::RIGHT_PALMS.iter().enumerate() {
        layers.push((
            BeachLayer::RightPalmCrown { idx },
            meshes.add(landscape::palm_crown(palm.frond_scale, palm.seed)),
            SurfacePaint::Foliage(1),
            -7.8 + idx as f32 * 0.05,
        ));
    }

    for idx in 0..2 {
        layers.push((
            BeachLayer::DolphinSplash { idx },
            splash_mesh.clone(),
            SurfacePaint::Color(splash.clone()),
            -11.5,
        ));
        layers.push((
            BeachLayer::Dolphin { idx },
            dolphin_mesh.clone(),
            SurfacePaint::Color(dolphin.clone()),
            -11.3 + idx as f32 * 0.05,
        ));
    }

    for idx in 0..5 {
        let z = if idx < 2 { -17.0 } else { -12.2 };
        layers.push((
            BeachLayer::Seagull { idx },
            gull_body_mesh.clone(),
            SurfacePaint::Color(gull.clone()),
            z,
        ));
        layers.push((
            BeachLayer::SeagullWing { idx, side: -1.0 },
            gull_wing_l.clone(),
            SurfacePaint::Color(gull.clone()),
            z + 0.02,
        ));
        layers.push((
            BeachLayer::SeagullWing { idx, side: 1.0 },
            gull_wing_r.clone(),
            SurfacePaint::Color(gull.clone()),
            z + 0.02,
        ));
    }

    Stage {
        layers,
        sky,
        moon,
        cliffs,
        water,
        sand,
        foliage,
        sun,
        village,
        windows,
        beam,
        palm_trunks,
        boat,
        boat_foam,
        boat_lantern,
        dolphin,
        splash,
        gull,
        props,
    }
}

fn spawn_beach(
    mut commands: Commands,
    mut events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: BeachPaints,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
    mut state: ResMut<BeachState>,
) {
    if !events.read().any(|ev| ev.0.as_str() == BEACH_SCENE_ID) {
        return;
    }

    *theme = beach_clock_theme();
    *extras = ClockVisualExtras {
        hand_style: ClockHandStyle::Nautical,
        dial_style: ClockDialStyle::RivieraAzure,
        bezel_emissive: LinearRgba::BLACK,
        luminous_dial: LinearRgba::BLACK,
        inner_ring_emissive: LinearRgba::BLACK,
        night_face_backlight: LinearRgba::rgb(0.20, 0.19, 0.16),
    };

    state.spray_timer = 0.0;
    state.glint_timer = 0.0;
    state.celebration_aura = 0.0;

    let stage = state
        .stage
        .get_or_insert_with(|| build_stage(&mut meshes, &mut paints));
    let rl = RenderLayers::layer(SCENE_2D_LAYER);

    for (layer_tag, mesh, paint, z) in &stage.layers {
        let mut entity = commands.spawn((
            SceneRoot,
            *layer_tag,
            Mesh2d(mesh.clone()),
            Transform::from_xyz(0.0, 0.0, *z),
            rl.clone(),
        ));
        match paint {
            SurfacePaint::Sky => {
                entity.insert(MeshMaterial2d(stage.sky.clone()));
            }
            SurfacePaint::Moon => {
                entity.insert((
                    MeshMaterial2d(stage.moon.clone()),
                    CelestialDisc(MOON_RADIUS),
                ));
            }
            SurfacePaint::Cliff(idx) => {
                entity.insert(MeshMaterial2d(stage.cliffs[*idx].clone()));
            }
            SurfacePaint::Water => {
                entity.insert(MeshMaterial2d(stage.water.clone()));
            }
            SurfacePaint::Sand => {
                entity.insert(MeshMaterial2d(stage.sand.clone()));
            }
            SurfacePaint::Foliage(idx) => {
                entity.insert(MeshMaterial2d(stage.foliage[*idx].clone()));
            }
            SurfacePaint::Color(mat) => {
                entity.insert(MeshMaterial2d(mat.clone()));
                if matches!(layer_tag, BeachLayer::Sun) {
                    entity.insert(CelestialDisc(landscape::SUN_RADIUS));
                }
            }
        }
    }
}

fn scene_half_width(layout: &LayoutState) -> f32 {
    let vp = layout.frame.scene_viewport;
    let aspect = (vp.width / vp.height.max(1.0)).clamp(0.75, 2.6);
    (aspect * WORLD_HEIGHT * 0.5).clamp(360.0, 960.0)
}

struct SkyOrbit {
    radii: Vec2,
    horizon: f32,
    radius: f32,
    dial_radius: f32,
}

impl SkyOrbit {
    fn from_layout(layout: &LayoutState, half_w: f32) -> Self {
        let dial_radius =
            layout.clock_world_scale * clock_engine::viewport::BASE_CLOCK_DIAMETER * 0.5;
        let side_gap = (half_w - dial_radius) * 0.5;
        let radius = (MOON_RADIUS * (half_w / 450.0).clamp(0.66, 1.0)).min(side_gap.max(14.0));
        let rx = (half_w * 0.74)
            .max(320.0)
            .min((half_w - radius - 9.0).max(200.0));
        let clearance = dial_radius + radius + 6.0;
        let horizon = 104.0_f32.max((clearance * clearance - rx * rx).max(0.0).sqrt());
        let peak = ((WORLD_HEIGHT * 0.5 + dial_radius) * 0.5).max(268.0);
        Self {
            radii: vec2(rx, (peak - horizon).max(40.0)),
            horizon,
            radius,
            dial_radius,
        }
    }

    fn opacity(body: CelestialBodyState) -> f32 {
        ((body.elevation + 0.14) / 0.24).clamp(0.0, 1.0)
    }

    fn position(&self, body: CelestialBodyState) -> Vec2 {
        vec2(body.azimuth_x, body.elevation) * self.radii + Vec2::Y * self.horizon
    }

    fn scale(&self, position: Vec2) -> f32 {
        let gap = (position.length() - self.dial_radius).min(WORLD_HEIGHT * 0.5 - position.y);
        (self.radius.min(0.9 * gap.max(0.0)) / MOON_RADIUS).clamp(0.35, 1.0)
    }
}

#[allow(clippy::too_many_arguments)]
fn animate_beach(
    time: Res<Time>,
    clock: Res<GameClockState>,
    layout: Res<LayoutState>,
    mut state: ResMut<BeachState>,
    mut paints: BeachPaints,
    mut layers: Query<(&BeachLayer, &mut Transform, &mut Visibility)>,
) {
    let dt = time.delta_secs().min(0.1);
    let elapsed = time.elapsed_secs();
    state.celebration_aura = (state.celebration_aura - dt * 0.75).max(0.0);
    let celeb = state.celebration_aura;

    let Some(stage) = &state.stage else {
        return;
    };

    let d = &clock.diurnal;
    let w = d.weights;
    let day = d.daylight_factor.clamp(0.0, 1.0);
    let morning = w.morning.clamp(0.0, 1.0);
    let evening = w.evening.clamp(0.0, 1.0);
    let night = (1.0 - day).clamp(0.0, 1.0);
    let twilight = (morning + evening).clamp(0.0, 1.0);

    let half_w = scene_half_width(&layout);
    let orbit = SkyOrbit::from_layout(&layout, half_w);
    let sun_alpha = SkyOrbit::opacity(d.sun);
    let moon_alpha = SkyOrbit::opacity(d.moon);
    let sun_pos = orbit.position(d.sun);
    let moon_pos = orbit.position(d.moon);
    let sun_visible = sun_alpha > 0.01;
    let moon_visible = moon_alpha > 0.01;

    let sun_u = (sun_pos.x / SKY_W + 0.5).clamp(0.05, 0.95);
    let moon_u = (moon_pos.x / SKY_W + 0.5).clamp(0.05, 0.95);
    let active_cel_u = if sun_visible { sun_u } else { moon_u };
    let sun_dir = d.moon.azimuth_x.lerp(d.sun.azimuth_x, day);

    // 1. Diurnal Mediterranean Sky shader.
    let sky_uniform = BEACH_SKY_PALETTE.evaluate_uniform(
        d,
        elapsed,
        celeb,
        SKY_W,
        SKY_H,
        orbit.radii.x,
        orbit.radii.y,
        orbit.horizon - SKY_CENTER_Y,
    );
    if let Some(mut mat) = paints.sky.get_mut(&stage.sky) {
        mat.data = sky_uniform;
    }

    // 2. Cratered crescent Moon (`DesertMoonMaterial`).
    if let Some(mut mat) = paints.moon.get_mut(&stage.moon) {
        mat.data = DesertMoonUniform {
            base_color: LinearRgba::rgb(0.96, 0.96, 0.90),
            halo_color: LinearRgba::rgb(0.62, 0.80, 1.0),
            params: Vec4::new(moon_alpha, elapsed, day, celeb),
        };
    }

    // Shared diurnal palette anchors for cliffs, water, sand, and foliage.
    let linear = |m, da, ev, ni| blend_phase_color(w, m, da, ev, ni).to_linear();
    let sky_zenith = sky_uniform.zenith_color;
    let sky_horizon = sky_uniform.horizon_color;
    let rock_tint = linear(
        [0.98, 0.82, 0.72],
        [1.0, 0.99, 0.96],
        [0.95, 0.66, 0.54],
        [0.24, 0.34, 0.52],
    );
    let warm_rim = linear(
        [1.0, 0.72, 0.42],
        [0.98, 0.94, 0.82],
        [1.0, 0.52, 0.28],
        [0.36, 0.54, 0.82],
    );
    let village_glow = smoothstep_cpu(0.32, 0.76, night + evening * 0.45);

    // 3. Limestone cliff & foreground boulder WGSL materials.
    for (idx, (is_cliff, haze_strength, wet_line_y)) in [
        (1.0_f32, 0.56_f32, -260.0_f32), // far cape
        (1.0, 0.26, -240.0),             // left/right calanque cliffs
        (0.0, 0.08, -288.0),             // foreground shoreline boulders
    ]
    .into_iter()
    .enumerate()
    {
        if let Some(mut mat) = paints.cliff.get_mut(&stage.cliffs[idx]) {
            mat.data = BeachCliffUniform {
                tint: rock_tint,
                haze: sky_horizon,
                warm_rim,
                params: Vec4::new(is_cliff, day, sun_dir, twilight),
                extra: Vec4::new(celeb, haze_strength, wet_line_y, 0.0),
            };
        }
    }

    // 4. Crystal-clear Mediterranean azure water WGSL material.
    let deep_water = linear(
        [0.06, 0.30, 0.56],
        [0.025, 0.34, 0.66],
        [0.08, 0.20, 0.44],
        [0.014, 0.055, 0.145],
    );
    let shallow_water = linear(
        [0.18, 0.66, 0.74],
        [0.06, 0.76, 0.84],
        [0.24, 0.46, 0.58],
        [0.035, 0.16, 0.28],
    );
    let seabed_color = linear(
        [0.64, 0.78, 0.68],
        [0.66, 0.86, 0.78],
        [0.54, 0.54, 0.52],
        [0.08, 0.18, 0.26],
    );
    let glint_color = linear(
        [1.0, 0.84, 0.58],
        [1.0, 0.98, 0.88],
        [1.0, 0.66, 0.38],
        [0.72, 0.86, 1.0],
    );
    let foam_color = linear(
        [1.0, 0.93, 0.86],
        [0.98, 0.99, 1.0],
        [1.0, 0.84, 0.76],
        [0.44, 0.58, 0.76],
    );
    if let Some(mut mat) = paints.water.get_mut(&stage.water) {
        mat.data = BeachWaterUniform {
            sky_zenith,
            sky_horizon,
            deep_water,
            shallow_water,
            seabed_color,
            glint_color,
            foam_color,
            params: Vec4::new(elapsed, day, active_cel_u, twilight),
            extra: Vec4::new(
                landscape::WATER_W / landscape::WATER_H,
                village_glow,
                celeb,
                d.sun.elevation.max(0.0),
            ),
        };
    }

    // 5. Golden-cream sand & wet reflective swash WGSL material.
    let dry_sand = linear(
        [0.94, 0.78, 0.60],
        [0.96, 0.88, 0.70],
        [0.86, 0.62, 0.48],
        [0.20, 0.28, 0.42],
    );
    let wet_sand = linear(
        [0.66, 0.54, 0.44],
        [0.68, 0.62, 0.48],
        [0.58, 0.42, 0.36],
        [0.10, 0.16, 0.28],
    );
    let shadow_tint = linear(
        [0.68, 0.62, 0.74],
        [0.72, 0.76, 0.82],
        [0.56, 0.48, 0.64],
        [0.42, 0.50, 0.68],
    );
    if let Some(mut mat) = paints.sand.get_mut(&stage.sand) {
        mat.data = BeachSandUniform {
            dry_sand,
            wet_sand,
            sky_reflect: sky_horizon,
            shadow_tint,
            params: Vec4::new(elapsed, day, active_cel_u, landscape::WATER_W / 240.0),
            extra: Vec4::new(twilight, celeb, 0.0, 0.0),
        };
    }

    // 6. Palms & coastal foliage WGSL materials.
    let foliage_tint = linear(
        [0.92, 0.84, 0.72],
        [1.0, 1.0, 0.96],
        [0.88, 0.64, 0.54],
        [0.20, 0.30, 0.46],
    );
    for handle in &stage.foliage {
        if let Some(mut mat) = paints.foliage.get_mut(handle) {
            mat.data = BeachFoliageUniform {
                tint: foliage_tint,
                sunlit_rim: warm_rim,
                params: Vec4::new(elapsed, day, twilight, celeb),
            };
        }
    }

    // 7. ColorMaterials for village, windows, lighthouse beam, sailboat, palms, wildlife.
    let prop_tint = Color::LinearRgba(rock_tint);
    if let Some(mut mat) = paints.color.get_mut(&stage.sun) {
        mat.color = Color::srgba(1.0, 0.98, 0.92, sun_alpha);
    }
    if let Some(mut mat) = paints.color.get_mut(&stage.village) {
        mat.color = prop_tint;
    }
    if let Some(mut mat) = paints.color.get_mut(&stage.windows) {
        let flicker = 0.92 + 0.08 * (elapsed * 3.1).sin();
        mat.color = Color::srgba(1.0, 0.92, 0.72, village_glow * flicker);
    }
    if let Some(mut mat) = paints.color.get_mut(&stage.beam) {
        let sweep_pulse = 0.65 + 0.35 * (elapsed * 0.85).cos().abs();
        mat.color = Color::srgba(1.0, 0.95, 0.78, village_glow * 0.82 * sweep_pulse);
    }
    if let Some(mut mat) = paints.color.get_mut(&stage.palm_trunks) {
        mat.color = prop_tint;
    }
    if let Some(mut mat) = paints.color.get_mut(&stage.boat) {
        mat.color = prop_tint;
    }
    if let Some(mut mat) = paints.color.get_mut(&stage.boat_foam) {
        mat.color = Color::LinearRgba(LinearRgba::new(
            foam_color.red,
            foam_color.green,
            foam_color.blue,
            0.78,
        ));
    }
    if let Some(mut mat) = paints.color.get_mut(&stage.boat_lantern) {
        let flicker = 0.90 + 0.10 * (elapsed * 4.2 + 1.1).sin();
        mat.color = Color::srgba(1.0, 0.90, 0.62, village_glow * flicker);
    }
    if let Some(mut mat) = paints.color.get_mut(&stage.dolphin) {
        mat.color = prop_tint;
    }
    if let Some(mut mat) = paints.color.get_mut(&stage.gull) {
        mat.color = prop_tint;
    }
    if let Some(mut mat) = paints.color.get_mut(&stage.props) {
        mat.color = prop_tint;
    }

    // Responsive flank anchors so cliffs, village, palms, and sailboat stay beautifully framed
    // in both 100% spin mode and 50%–60% answer mode.
    let left_x = -(half_w * 0.78).clamp(320.0, 520.0);
    let right_x = (half_w * 0.78).clamp(325.0, 525.0);
    let cliff_y = -62.0;
    let boat_x = (half_w * 0.44).clamp(198.0, 305.0);
    let boat_y = -112.0 + (elapsed * 1.45).sin() * 2.8;
    let boat_roll = (elapsed * 1.15 + 0.6).cos() * 0.045;
    let fg_left_x = -(half_w * 0.74).clamp(295.0, 505.0);
    let fg_right_x = (half_w * 0.74).clamp(295.0, 505.0);
    let fg_y = -296.0;

    // Periodic dolphin leap cycle in open turquoise water (left-center bay, away from rocks/boat).
    let dolphin_base_x = -(half_w * 0.35).clamp(148.0, 248.0);
    let dolphin_water_y = -150.0;
    let mut max_splash_alpha = 0.0_f32;

    for (layer, mut tr, mut vis) in &mut layers {
        match *layer {
            BeachLayer::Sky => {
                tr.translation.x = 0.0;
                tr.translation.y = SKY_CENTER_Y;
            }
            BeachLayer::Sun => {
                tr.translation.x = sun_pos.x;
                tr.translation.y = sun_pos.y;
                tr.scale = Vec3::splat(orbit.scale(sun_pos));
                *vis = if sun_visible {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
            }
            BeachLayer::Moon => {
                tr.translation.x = moon_pos.x;
                tr.translation.y = moon_pos.y;
                tr.scale = Vec3::splat(orbit.scale(moon_pos));
                *vis = if moon_visible {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
            }
            BeachLayer::FarHeadland => {
                tr.translation.x = 0.0;
                tr.translation.y = 0.0;
            }
            BeachLayer::Water => {
                tr.translation.x = 0.0;
                tr.translation.y = landscape::WATER_CENTER_Y;
            }
            BeachLayer::Sand => {
                tr.translation.x = 0.0;
                tr.translation.y = 0.0;
            }
            BeachLayer::LeftCliff
            | BeachLayer::LeftVillage
            | BeachLayer::LeftVillageWindows
            | BeachLayer::LeftTrees => {
                tr.translation.x = left_x;
                tr.translation.y = cliff_y;
            }
            BeachLayer::LighthouseBeam => {
                tr.translation.x = left_x + 58.0;
                tr.translation.y = cliff_y + 170.0;
                let sweep = -0.14 + (elapsed * 0.55).sin() * 0.20;
                tr.rotation = Quat::from_rotation_z(sweep);
                *vis = if village_glow > 0.02 {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
            }
            BeachLayer::RightCliff | BeachLayer::RightPalmTrunks => {
                tr.translation.x = right_x;
                tr.translation.y = cliff_y;
            }
            BeachLayer::RightPalmCrown { idx } => {
                let p = landscape::RIGHT_PALMS[idx];
                tr.translation.x = right_x + p.crown.x;
                tr.translation.y = cliff_y + p.crown.y;
                let sway = (elapsed * (1.25 + idx as f32 * 0.22) + idx as f32 * 1.4).sin() * 0.042;
                tr.rotation = Quat::from_rotation_z(sway);
            }
            BeachLayer::LeftPalmTrunk => {
                tr.translation.x = left_x;
                tr.translation.y = cliff_y;
            }
            BeachLayer::LeftPalmCrown => {
                let p = landscape::LEFT_PALM;
                tr.translation.x = left_x + p.crown.x;
                tr.translation.y = cliff_y + p.crown.y;
                tr.rotation = Quat::from_rotation_z((elapsed * 1.35 + 2.1).sin() * 0.048);
            }
            BeachLayer::Sailboat | BeachLayer::SailboatLantern => {
                tr.translation.x = boat_x;
                tr.translation.y = boat_y;
                tr.rotation = Quat::from_rotation_z(boat_roll);
            }
            BeachLayer::SailboatFoam => {
                tr.translation.x = boat_x;
                tr.translation.y = boat_y;
                let pulse = 0.94 + 0.08 * (elapsed * 1.9).sin();
                tr.scale = Vec3::new(pulse, 1.0, 1.0);
            }
            BeachLayer::Dolphin { idx } => {
                let period = 11.0;
                let local_t = (elapsed + idx as f32 * 0.55).rem_euclid(period);
                let leap_dur = 1.65;
                if local_t < leap_dur {
                    let u = local_t / leap_dur;
                    let arc_x = (u - 0.5) * 92.0 + idx as f32 * 24.0;
                    let arc_y = (u * PI).sin() * 44.0 - 8.0;
                    let pitch = ((0.5 - u) * PI * 0.65).clamp(-0.95, 0.95);
                    tr.translation.x = dolphin_base_x + arc_x;
                    tr.translation.y = dolphin_water_y + arc_y;
                    tr.rotation = Quat::from_rotation_z(pitch);
                    tr.scale = Vec3::splat(if idx == 0 { 0.86 } else { 0.70 });
                    *vis = Visibility::Visible;
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            BeachLayer::DolphinSplash { idx } => {
                let period = 11.0;
                let local_t = (elapsed + idx as f32 * 0.55).rem_euclid(period);
                let leap_dur = 1.65;
                let (active, ring_u, side) = if local_t < 0.55 {
                    (true, local_t / 0.55, -1.0_f32)
                } else if local_t >= leap_dur - 0.15 && local_t < leap_dur + 0.55 {
                    (true, (local_t - (leap_dur - 0.15)) / 0.70, 1.0_f32)
                } else {
                    (false, 0.0, 0.0)
                };
                if active {
                    tr.translation.x = dolphin_base_x + side * 44.0 + idx as f32 * 24.0;
                    tr.translation.y = dolphin_water_y - 4.0;
                    tr.scale = Vec3::new(0.55 + ring_u * 0.95, 0.65 + ring_u * 0.45, 1.0);
                    max_splash_alpha = max_splash_alpha.max((1.0 - ring_u) * 0.75);
                    *vis = Visibility::Visible;
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            BeachLayer::Seagull { idx } => {
                let (pos, scale, facing) = gull_kinematics(idx, elapsed, half_w);
                tr.translation.x = pos.x;
                tr.translation.y = pos.y;
                tr.scale = Vec3::new(scale * facing, scale, 1.0);
                *vis = if day > 0.12 || twilight > 0.12 {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
            }
            BeachLayer::SeagullWing { idx, side } => {
                let (pos, scale, facing) = gull_kinematics(idx, elapsed, half_w);
                let flap = (elapsed * (4.2 + idx as f32 * 0.45) + idx as f32 * 1.7).sin() * 0.42;
                tr.translation.x = pos.x;
                tr.translation.y = pos.y;
                tr.rotation = Quat::from_rotation_z(side * flap);
                tr.scale = Vec3::new(scale * facing, scale, 1.0);
                *vis = if day > 0.12 || twilight > 0.12 {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
            }
            BeachLayer::ForegroundBoulders { is_left }
            | BeachLayer::ForegroundProps { is_left } => {
                tr.translation.x = if is_left { fg_left_x } else { fg_right_x };
                tr.translation.y = fg_y;
            }
            BeachLayer::ForegroundGrass { is_left } => {
                tr.translation.x = if is_left { fg_left_x } else { fg_right_x };
                tr.translation.y = fg_y;
                let sway = (elapsed * 1.9 + if is_left { 0.0 } else { 1.3 }).sin() * 0.04;
                tr.rotation = Quat::from_rotation_z(sway);
            }
        }
    }

    if let Some(mut mat) = paints.color.get_mut(&stage.splash) {
        mat.color = Color::LinearRgba(LinearRgba::new(
            foam_color.red,
            foam_color.green,
            foam_color.blue,
            max_splash_alpha,
        ));
    }
}

fn gull_kinematics(idx: usize, elapsed: f32, half_w: f32) -> (Vec2, f32, f32) {
    let span = half_w * 2.35;
    let dir = if idx.is_multiple_of(2) { 1.0_f32 } else { -1.0 };
    let speed = 26.0 + idx as f32 * 6.5;
    let phase = idx as f32 * 230.0;
    let raw = (elapsed * speed + phase).rem_euclid(span) - span * 0.5;
    let x = raw * dir;
    let base_y = [268.0, 232.0, 294.0, 214.0, 250.0][idx % 5];
    let bob = (elapsed * (1.2 + idx as f32 * 0.2) + idx as f32).sin() * 11.0;
    let scale = if idx < 2 { 0.56 } else { 0.84 };
    (vec2(x, base_y + bob), scale, dir)
}

fn smoothstep_cpu(lo: f32, hi: f32, x: f32) -> f32 {
    let t = ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[allow(clippy::too_many_arguments)]
fn emit_beach_particles_and_feedback(
    time: Res<Time>,
    clock: Res<GameClockState>,
    loop_state: Res<GameLoopState>,
    layout: Res<LayoutState>,
    mut state: ResMut<BeachState>,
    mut eval_reader: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    let dt = time.delta_secs();
    let day = clock.diurnal.daylight_factor;
    let half_w = scene_half_width(&layout);

    // Subtle sunlit sea-spray mist drifting off the surf along the curved cove.
    state.spray_timer += dt;
    if state.spray_timer >= 0.45 {
        state.spray_timer = 0.0;
        let x = (time.elapsed_secs() * 197.0).sin() * (half_w * 0.72);
        bursts.write(ParticleBurstMessage {
            origin: vec2(x, -214.0),
            spread: vec2(32.0, 8.0),
            count: 2,
            shape: ParticleShape::Circle,
            colors: vec![if day > 0.35 {
                Color::srgba(0.92, 0.99, 1.0, 0.52)
            } else {
                Color::srgba(0.68, 0.84, 1.0, 0.42)
            }],
            speed_min: 10.0,
            speed_max: 24.0,
            angle_min_rad: 0.45,
            angle_max_rad: 2.65,
            gravity: vec2(0.0, -4.0),
            lifetime_min: 1.2,
            lifetime_max: 2.1,
            start_scale: 0.36,
            end_scale: 0.62,
            z_depth: -5.5,
        });
    }

    // Warm coastal fireflies near the palms at dusk/night.
    state.glint_timer += dt;
    if day < 0.38 && state.glint_timer >= 0.55 {
        state.glint_timer = 0.0;
        let side = if (time.elapsed_secs() as i32) % 2 == 0 {
            1.0
        } else {
            -1.0
        };
        bursts.write(ParticleBurstMessage {
            origin: vec2(side * (half_w * 0.68).clamp(260.0, 440.0), -110.0),
            spread: vec2(46.0, 36.0),
            count: 2,
            shape: ParticleShape::Diamond,
            colors: vec![
                Color::srgba(1.0, 0.90, 0.50, 0.74),
                Color::srgba(1.0, 0.96, 0.74, 0.62),
            ],
            speed_min: 8.0,
            speed_max: 20.0,
            angle_min_rad: 0.2,
            angle_max_rad: PI - 0.2,
            gravity: vec2(2.0, 4.0),
            lifetime_min: 1.8,
            lifetime_max: 3.0,
            start_scale: 0.34,
            end_scale: 0.52,
            z_depth: -5.0,
        });
    }

    for ev in eval_reader.read() {
        if ev.evaluation.is_correct {
            state.celebration_aura = 1.0;
            for (ox, oy, col) in [
                (-half_w * 0.48, 40.0, Color::srgba(1.0, 0.92, 0.52, 0.95)),
                (half_w * 0.48, 40.0, Color::srgba(0.32, 0.94, 0.96, 0.95)),
                (0.0, -190.0, Color::srgba(1.0, 0.72, 0.48, 0.92)),
            ] {
                bursts.write(ParticleBurstMessage {
                    origin: vec2(ox, oy),
                    spread: vec2(38.0, 26.0),
                    count: 16,
                    shape: ParticleShape::Star,
                    colors: vec![col, Color::srgba(1.0, 0.98, 0.84, 0.94)],
                    speed_min: 65.0,
                    speed_max: 165.0,
                    angle_min_rad: 0.0,
                    angle_max_rad: TAU,
                    gravity: vec2(0.0, -68.0),
                    lifetime_min: 1.0,
                    lifetime_max: 1.8,
                    start_scale: 1.15,
                    end_scale: 0.28,
                    z_depth: 4.5,
                });
            }
        } else {
            // Soft misty sea breeze settling gently across the bay on correction.
            bursts.write(ParticleBurstMessage {
                origin: vec2(0.0, 90.0),
                spread: vec2(220.0, 50.0),
                count: 18,
                shape: ParticleShape::Circle,
                colors: vec![
                    Color::srgba(0.68, 0.86, 0.96, 0.45),
                    Color::srgba(0.92, 0.96, 1.0, 0.38),
                ],
                speed_min: 22.0,
                speed_max: 54.0,
                angle_min_rad: -PI * 0.7,
                angle_max_rad: -PI * 0.2,
                gravity: vec2(12.0, -18.0),
                lifetime_min: 1.4,
                lifetime_max: 2.4,
                start_scale: 0.95,
                end_scale: 1.45,
                z_depth: 4.0,
            });
        }
    }

    if loop_state.phase == GameLoopPhase::Celebrating
        && state.celebration_aura > 0.2
        && (time.elapsed_secs() * 10.0).fract() < dt * 10.0
    {
        bursts.write(ParticleBurstMessage {
            origin: vec2((time.elapsed_secs() * 97.0).sin() * (half_w * 0.55), -170.0),
            spread: vec2(24.0, 14.0),
            count: 2,
            shape: ParticleShape::Diamond,
            colors: vec![
                Color::srgba(1.0, 0.95, 0.68, 0.88),
                Color::srgba(0.42, 0.96, 1.0, 0.85),
            ],
            speed_min: 18.0,
            speed_max: 44.0,
            angle_min_rad: 0.8,
            angle_max_rad: 2.3,
            gravity: vec2(0.0, -16.0),
            lifetime_min: 0.8,
            lifetime_max: 1.4,
            start_scale: 0.72,
            end_scale: 0.22,
            z_depth: 4.0,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beach_shaders_follow_metal_and_webgpu_wgsl_rules() {
        let shaders = [
            ("beach_cliff.wgsl", include_str!("beach/beach_cliff.wgsl")),
            ("beach_water.wgsl", include_str!("beach/beach_water.wgsl")),
            ("beach_sand.wgsl", include_str!("beach/beach_sand.wgsl")),
            (
                "beach_foliage.wgsl",
                include_str!("beach/beach_foliage.wgsl"),
            ),
        ];
        for (name, src) in shaders {
            assert!(
                !src.contains("#import"),
                "{name} must not use #import directives"
            );
            assert!(
                src.contains("struct VertexOutput"),
                "{name} must declare an explicit VertexOutput struct"
            );
            assert!(!src.contains("pow("), "{name} must not call pow() in WGSL");
            // Verify every literal smoothstep(lo, hi, ...) has lo < hi.
            for part in src.split("smoothstep(").skip(1) {
                let args: Vec<&str> = part.split(',').take(2).collect();
                if args.len() == 2
                    && let (Ok(lo), Ok(hi)) =
                        (args[0].trim().parse::<f32>(), args[1].trim().parse::<f32>())
                {
                    assert!(
                        lo < hi,
                        "{name} has inverted smoothstep({lo}, {hi}, ...): lo must be < hi"
                    );
                }
            }
        }
    }

    #[test]
    fn beach_procedural_meshes_are_valid_and_top_down_uv() {
        let quad = landscape::top_down_quad(landscape::WATER_W, landscape::WATER_H);
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)) =
            quad.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("missing positions");
        };
        let Some(bevy::mesh::VertexAttributeValues::Float32x2(uvs)) =
            quad.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("missing uvs");
        };
        for (p, uv) in pos.iter().zip(uvs.iter()) {
            if p[1] > 0.0 {
                assert_eq!(uv[1], 0.0, "top vertices must have v = 0");
            } else {
                assert_eq!(uv[1], 1.0, "bottom vertices must have v = 1");
            }
        }

        let meshes = [
            landscape::sun(),
            landscape::far_headland(),
            landscape::left_calanque_cliff(),
            landscape::right_headland_cliff(),
            landscape::riviera_village(),
            landscape::riviera_village_windows(),
            landscape::lighthouse_beam(),
            landscape::hillside_trees(),
            landscape::palm_trunks(&landscape::RIGHT_PALMS),
            landscape::palm_crown(1.0, 11),
            landscape::foreground_sand_ribbon(),
            landscape::foreground_boulders(true),
            landscape::foreground_coastal_props(true),
            landscape::sea_grass_tufts(true),
            wildlife::sailboat(),
            wildlife::sailboat_foam(),
            wildlife::sailboat_lantern(),
            wildlife::seagull_body(),
            wildlife::seagull_wing(-1.0),
            wildlife::dolphin(),
            wildlife::splash_ring(),
        ];
        for mesh in meshes {
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(pts)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("mesh missing positions");
            };
            assert!(!pts.is_empty());
            assert!(pts.iter().all(|p| p[0].is_finite() && p[1].is_finite()));
        }
    }
}
