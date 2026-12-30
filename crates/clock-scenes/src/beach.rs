//! Scene 5: Azure Coast (Côte d'Azur) Mediterranean beach world.
//! Stratified limestone calanque cliffs, perched Riviera village & lighthouse,
//! transparent depth-graded azure water with sunlit caustics, arching coastal palms,
//! moored sailboat, gliding seagulls, leaping dolphins, and a Riviera glazed-ceramic clock.
mod landscape;
pub mod materials;
mod shore;
mod village;
mod wildlife;

use bevy::camera::visibility::RenderLayers;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use std::f32::consts::PI;

use clock_core::{SceneId, SceneMetadata};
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
use crate::orbit::{COASTAL_RADIUS as MOON_RADIUS, SkyOrbit};
use crate::particles::{ParticleBurstMessage, ParticleShape};
use crate::sky_shader::{DiurnalSkyMaterial, DiurnalSkyPalette, blend_phase_color};

pub const BEACH_SCENE_ID: &str = "beach";

const SKY_W: f32 = 1920.0;
const SKY_H: f32 = 420.0;
const SKY_TOP: f32 = 368.0;
const SKY_CENTER_Y: f32 = SKY_TOP - SKY_H * 0.5;

/// Diurnal WGSL sky palette tailored for the Mediterranean Azure Coast world.
pub const BEACH_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.16, 0.44, 0.72],
    zenith_day: [0.075, 0.47, 0.83],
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
    heat_shimmer: 0.0,
    cloud_density: 0.0,
};

/// Mediterranean glazed-azure ceramic, warm brushed brass & sunlit limestone clock theme.
pub fn beach_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.035, 0.30, 0.47),
        bezel_metallic: 0.20,
        face_color: Color::srgb(0.99, 0.98, 0.93),
        inner_ring_color: Color::srgb(0.81, 0.62, 0.29),
        major_tick_color: Color::srgb(0.08, 0.22, 0.38),
        minor_tick_color: Color::srgb(0.42, 0.54, 0.62),
        hour_numeral_color: Color::srgb(0.035, 0.16, 0.27),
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
        app.init_resource::<Assets<Image>>()
            .init_resource::<Assets<DesertMoonMaterial>>()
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
    correction: f32,
    leap_time: f32,
    celebration_aura: f32,
}

#[derive(SystemParam)]
struct BeachPaints<'w> {
    images: ResMut<'w, Assets<Image>>,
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
    Clouds,
    FarHeadland,
    Water,
    Sand,
    LeftCliff,
    LeftVillage,
    LeftVillageWindows,
    LighthouseBeam,
    LeftTrees,
    RightCliff,
    EasternGrove,
    RightPalmTrunks,
    RightPalmCrown { idx: usize },
    Waterline,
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
    Foliage(usize), // 0 = trees and grasses, 1 = feathered palm fronds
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
    clouds: Handle<ColorMaterial>,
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
    let water = paints.water.add(BeachWaterMaterial {
        flow: paints.images.add(crate::ocean::flow_map()),
        ..default()
    });
    let (houses, lit_windows) = village::houses();
    let sand = paints.sand.add(BeachSandMaterial::default());
    let foliage = std::array::from_fn(|_| paints.foliage.add(BeachFoliageMaterial::default()));

    let mut blend = |color| {
        paints.color.add(ColorMaterial {
            color,
            alpha_mode: bevy::sprite_render::AlphaMode2d::Blend,
            ..default()
        })
    };
    let sun = blend(Color::WHITE);
    let clouds = blend(Color::WHITE);
    let village = blend(Color::WHITE);
    let windows = blend(Color::srgba(1.0, 0.85, 0.45, 0.0));
    let beam = blend(Color::srgba(1.0, 0.94, 0.72, 0.0));
    let palm_trunks = blend(Color::WHITE);
    let boat = blend(Color::WHITE);
    let boat_foam = blend(Color::srgba(1.0, 1.0, 1.0, 0.85));
    let boat_lantern = blend(Color::srgba(1.0, 0.86, 0.50, 0.0));
    let dolphin = blend(Color::WHITE);
    let splash = blend(Color::srgba(1.0, 1.0, 1.0, 0.0));
    let gull = blend(Color::WHITE);
    let props = blend(Color::WHITE);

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
                MOON_RADIUS * 4.0,
                MOON_RADIUS * 4.0,
            )),
            SurfacePaint::Moon,
            -21.5,
        ),
        (
            BeachLayer::Clouds,
            meshes.add(landscape::clouds()),
            SurfacePaint::Color(clouds.clone()),
            -21.2,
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
            meshes.add(houses),
            SurfacePaint::Color(village.clone()),
            -10.2,
        ),
        (
            BeachLayer::LeftVillageWindows,
            meshes.add(lit_windows),
            SurfacePaint::Color(windows.clone()),
            -9.8,
        ),
        (
            BeachLayer::LighthouseBeam,
            meshes.add(village::beam()),
            SurfacePaint::Color(beam.clone()),
            -9.5,
        ),
        (
            BeachLayer::LeftTrees,
            meshes.add(village::trees()),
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
            BeachLayer::EasternGrove,
            meshes.add(landscape::eastern_grove()),
            SurfacePaint::Foliage(0),
            -8.6,
        ),
        (
            BeachLayer::RightPalmTrunks,
            meshes.add(shore::trunks()),
            SurfacePaint::Color(palm_trunks.clone()),
            -8.2,
        ),
        // Reuse the water pass to mask the submerged part of each dolphin.
        (
            BeachLayer::Waterline,
            meshes.add(landscape::top_down_quad(260., 68.)),
            SurfacePaint::Water,
            -11.1,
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
            meshes.add(shore::props(true)),
            SurfacePaint::Color(props.clone()),
            -6.4,
        ),
        (
            BeachLayer::ForegroundProps { is_left: false },
            meshes.add(shore::props(false)),
            SurfacePaint::Color(props.clone()),
            -6.4,
        ),
        (
            BeachLayer::ForegroundGrass { is_left: true },
            meshes.add(shore::grass(true)),
            SurfacePaint::Foliage(0),
            -6.0,
        ),
        (
            BeachLayer::ForegroundGrass { is_left: false },
            meshes.add(shore::grass(false)),
            SurfacePaint::Foliage(0),
            -6.0,
        ),
    ];

    for idx in 0..shore::CROWNS.len() {
        layers.push((
            BeachLayer::RightPalmCrown { idx },
            meshes.add(shore::crown(11 + idx as i32 * 18)),
            SurfacePaint::Foliage(1),
            -7.8 + idx as f32 * 0.05,
        ));
    }

    for idx in 0..2 {
        layers.push((
            BeachLayer::DolphinSplash { idx },
            splash_mesh.clone(),
            SurfacePaint::Color(splash.clone()),
            -11.0,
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
        clouds,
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

    state.leap_time = 0.;
    state.correction = 0.;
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

struct Bay {
    half: f32,
    radius: f32,
    cape: f32,
    foreground: f32,
    palms: f32,
    lane: f32,
    jump_scale: f32,
}

const WATERLINE: f32 = -137.;
impl Bay {
    fn new(layout: &LayoutState) -> Self {
        let vp = layout.frame.scene_viewport;
        Self::project(
            WORLD_HEIGHT * 0.5 * vp.width / vp.height.max(1.),
            layout.clock_world_scale * clock_engine::viewport::BASE_CLOCK_DIAMETER * 0.5,
        )
    }
    fn project(half: f32, radius: f32) -> Self {
        let gap = (half - radius).max(0.);
        let palms = ((gap + 50.) / 353.).clamp(0.48, 1.08);
        // The dolphin lane lies below the widest part of the dial. Include
        // the height of the leap in the clearance and leave room for spray.
        let below = |y: f32| (radius * radius - y * y).max(0.).sqrt();
        let mut scale = ((half - below(100.)) / 227.).clamp(0.1, 1.16);
        let room = half - below(WATERLINE + 79. * scale);
        scale = scale.min(room / 246.);
        Self {
            half,
            radius,
            cape: ((gap + 0.19 * radius) / 367.).clamp(0.43, 1.24),
            foreground: ((half - 0.52 * radius) / 433.).clamp(0.47, 1.17),
            palms,
            lane: -half + 0.51 * room,
            jump_scale: scale,
        }
    }
    fn boat(&self) -> (f32, f32) {
        let gap = self.half - self.radius;
        let scale = (gap / 258.).clamp(0.14, 1.38);
        let inside = (self.radius * self.radius - (126. - 100. * scale).max(0.).powi(2))
            .max(0.)
            .sqrt();
        let room = self.half - inside;
        (inside + 0.38 * room, scale.min(room / 141.))
    }
}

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
    state.correction = (state.correction - 0.64 * dt).max(0.);
    state.leap_time = (state.leap_time + time.delta_secs()).rem_euclid(12.);
    let jump = state.leap_time;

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

    let frame = Bay::new(&layout);
    let half_w = frame.half;
    let orbit = SkyOrbit::coastal(half_w, frame.radius, 104.);
    let cover = (frame.radius * 0.9).powi(2);
    let (boat_x, boat_scale) = frame.boat();
    let boat_y = -126. + (elapsed * 1.45).sin() * 2.1;
    let lamp_x = -half_w + village::LANTERN.x * frame.cape;
    let sun_alpha = SkyOrbit::opacity(d.sun);
    let moon_alpha = SkyOrbit::opacity(d.moon);
    let sun_pos = orbit.position(d.sun);
    let moon_pos = orbit.position(d.moon);
    let sun_visible = sun_alpha > 0.01;
    let moon_visible = moon_alpha > 0.01;

    let light_x = if sun_visible { sun_pos.x } else { moon_pos.x };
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
    for (idx, haze_strength) in [0.31, 0.046, 0.009].into_iter().enumerate() {
        if let Some(mut mat) = paints.cliff.get_mut(&stage.cliffs[idx]) {
            mat.data = BeachCliffUniform {
                tint: rock_tint,
                haze: sky_horizon,
                warm_rim,
                params: Vec4::new(idx as f32, day, sun_dir, twilight),
                extra: Vec4::new(celeb, haze_strength, 0., elapsed),
            };
        }
    }

    // 4. Crystal-clear Mediterranean azure water WGSL material.
    let deep_water = linear(
        [0.06, 0.30, 0.56],
        [0.013, 0.28, 0.51],
        [0.08, 0.20, 0.44],
        [0.014, 0.055, 0.145],
    );
    let shallow_water = linear(
        [0.12, 0.56, 0.68],
        [0.018, 0.71, 0.74],
        [0.18, 0.38, 0.52],
        [0.028, 0.14, 0.26],
    );
    let seabed_color = linear(
        [0.64, 0.78, 0.68],
        [0.68, 0.87, 0.77],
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
            params: vec4(elapsed, day, light_x, boat_y),
            extra: vec4(half_w, village_glow, celeb, state.correction),
            coast: vec4(lamp_x, boat_x, boat_scale, cover),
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
            params: Vec4::new(elapsed, day, light_x, half_w),
            extra: Vec4::new(twilight, celeb, cover, 0.0),
        };
    }

    // 6. Palms & coastal foliage WGSL materials.
    let foliage_tint = linear(
        [0.92, 0.84, 0.72],
        [1.0, 1.0, 0.96],
        [0.88, 0.64, 0.54],
        [0.20, 0.30, 0.46],
    );
    for (idx, handle) in stage.foliage.iter().enumerate() {
        if let Some(mut mat) = paints.foliage.get_mut(handle) {
            mat.data = BeachFoliageUniform {
                tint: foliage_tint,
                sunlit_rim: warm_rim,
                params: Vec4::new(elapsed, day, idx as f32, celeb),
            };
        }
    }

    // 7. ColorMaterials for village, windows, lighthouse beam, sailboat, palms, wildlife.
    let prop_tint = Color::LinearRgba(rock_tint);
    if let Some(mut mat) = paints.color.get_mut(&stage.sun) {
        mat.color = Color::srgba(1.0, 0.98, 0.92, sun_alpha);
    }
    if let Some(mut mat) = paints.color.get_mut(&stage.clouds) {
        mat.color = Color::LinearRgba(rock_tint.with_alpha(0.19 + 0.47 * day));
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

    let boat_roll = (elapsed * 1.15 + 0.6).cos() * 0.04;
    let mut splash_alpha = 0_f32;
    let lane = vec2(frame.lane, WATERLINE);
    let jump_scale = frame.jump_scale;
    let land = vec2(-half_w, 16. - 55. * frame.cape);
    let palms = vec2(half_w + 43. * (1. - frame.palms).max(0.), -255.);
    let trunk_scale = vec2(-frame.palms, 0.64 + 0.36 * frame.palms);
    for (layer, mut tr, mut vis) in &mut layers {
        use BeachLayer::*;
        let mut angle = 0.;
        let mut visible = true;
        let (p, scale) = match *layer {
            Sky => (vec2(0., SKY_CENTER_Y), Vec2::ONE),
            Sun | Moon => {
                let (pos, lit) = if matches!(layer, Sun) {
                    (sun_pos, sun_visible)
                } else {
                    (moon_pos, moon_visible)
                };
                visible = lit;
                (pos, Vec2::splat(orbit.disc_radius(pos) / MOON_RADIUS))
            }
            Clouds => (vec2((elapsed * 0.027).sin() * 78., 0.), Vec2::ONE),
            FarHeadland | Sand => (Vec2::ZERO, Vec2::ONE),
            Water => (vec2(0., landscape::WATER_CENTER_Y), Vec2::ONE),
            LeftCliff | LeftVillage | LeftVillageWindows | LeftTrees => {
                (land, Vec2::splat(frame.cape))
            }
            LighthouseBeam => {
                visible = village_glow > 0.02;
                angle = -0.14 + (elapsed * 0.55).sin() * 0.19;
                (
                    land + frame.cape * village::LANTERN,
                    Vec2::splat(frame.cape),
                )
            }
            RightCliff | EasternGrove => (vec2(half_w, -6.), vec2(-1., 1.) * frame.cape),
            RightPalmTrunks => (palms, trunk_scale),
            RightPalmCrown { idx } => {
                angle = 0.031 * (1.14 * elapsed + idx as f32).sin();
                let s = vec2(-1., 1.) * frame.palms;
                (palms + shore::CROWNS[idx] * trunk_scale, s)
            }
            Sailboat | SailboatFoam | SailboatLantern => {
                angle = boat_roll;
                (vec2(boat_x, boat_y), Vec2::splat(boat_scale))
            }
            Waterline => {
                visible = jump < 2.2;
                (lane - Vec2::Y * 34. * jump_scale, Vec2::splat(jump_scale))
            }
            Dolphin { idx } | DolphinSplash { idx } => {
                let local = jump - idx as f32 * 0.68;
                let u = (local / 1.45).clamp(0., 1.);
                let factor = if idx == 0 { 1. } else { 0.74 };
                let base = lane + Vec2::X * (10. - idx as f32 * 25.) * jump_scale;
                if matches!(layer, Dolphin { .. }) {
                    visible = (0.0..1.45).contains(&local);
                    let y = 4. * u * (1. - u);
                    let arc = vec2(145. * (u - 0.5), factor * (84. * y - 34.));
                    angle = (factor * 336. * (1. - 2. * u)).atan2(145.);
                    (base + arc * jump_scale, Vec2::splat(jump_scale * factor))
                } else {
                    let (age, x) = if local < 0.8 {
                        (local, -52.)
                    } else {
                        (local - 1.15, 52.)
                    };
                    visible = (0.0..0.68).contains(&age);
                    if visible {
                        splash_alpha = splash_alpha.max((1. - age / 0.68) * 0.95);
                    }
                    let phase = (age / 0.68).clamp(0., 1.);
                    (
                        base + Vec2::X * x * jump_scale,
                        vec2(0.37 + phase, 1. - phase * 0.75) * jump_scale * factor,
                    )
                }
            }
            Seagull { idx } | SeagullWing { idx, .. } => {
                let (pos, size, facing) = gull_kinematics(idx, elapsed, half_w);
                if let SeagullWing { side, .. } = *layer {
                    angle = side
                        * facing
                        * (elapsed * (4.2 + idx as f32 * 0.45) + idx as f32 * 1.7).sin()
                        * 0.42;
                }
                visible = day > 0.12 || twilight > 0.12;
                (pos, vec2(facing, 1.) * size)
            }
            ForegroundBoulders { is_left }
            | ForegroundProps { is_left }
            | ForegroundGrass { is_left } => {
                let side = if is_left { -1. } else { 1. };
                (
                    vec2(half_w * side, -360.),
                    vec2(-side, 1.) * frame.foreground,
                )
            }
        };
        vis.set_if_neq(if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
        let z = tr.translation.z;
        tr.set_if_neq(Transform {
            translation: p.extend(z),
            rotation: Quat::from_rotation_z(angle),
            scale: scale.extend(1.),
        });
    }
    if let Some(mut mat) = paints.color.get_mut(&stage.splash) {
        mat.color = Color::LinearRgba(foam_color.with_alpha(splash_alpha));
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

fn emit_beach_particles_and_feedback(
    layout: Res<LayoutState>,
    mut state: ResMut<BeachState>,
    mut eval_reader: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    for ev in eval_reader.read() {
        if ev.evaluation.is_correct {
            state.celebration_aura = 1.;
            state.leap_time = 0.;
            let bay = Bay::new(&layout);
            bursts.write(ParticleBurstMessage {
                origin: vec2(bay.lane - 42. * bay.jump_scale, WATERLINE),
                spread: vec2(16., 3.) * bay.jump_scale,
                count: 30,
                shape: ParticleShape::Circle,
                colors: vec![
                    Color::srgba(0.94, 1., 1., 0.86),
                    Color::srgba(0.55, 0.91, 0.97, 0.7),
                ],
                speed_min: 47. * bay.jump_scale,
                speed_max: 130. * bay.jump_scale,
                angle_min_rad: 0.17 * PI,
                angle_max_rad: 0.79 * PI,
                gravity: vec2(0., -211.) * bay.jump_scale,
                lifetime_min: 0.44,
                lifetime_max: 0.94,
                start_scale: 0.56 * bay.jump_scale,
                end_scale: 0.09,
                z_depth: -9.,
            });
        } else {
            state.correction = 1.;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coastal_orbit_sailboat_and_dolphin_lane_clear_the_dial() {
        crate::orbit::check_clearance(|half, radius| {
            let bay = Bay::project(half, radius);
            // Include hull overhang, masthead and roll at the top of a swell.
            let (x, s) = bay.boat();
            assert!(s > 0. && x + 44. * s < half);
            let nearest = vec2(x - 44. * s, (123. - 99. * s).max(0.));
            assert!(nearest.length() > radius, "boat at {half} / {radius}");

            // Both arcs and the tails fit between the left edge and the clock.
            let scale = bay.jump_scale;
            assert!(scale > 0. && bay.lane - 119. * scale > -half);
            let nearest = vec2(bay.lane + 119. * scale, WATERLINE + 79. * scale);
            assert!(nearest.length() > radius, "dolphins at {half} / {radius}");
            SkyOrbit::coastal(half, radius, 104.)
        });
    }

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
            use naga::valid::{Capabilities, ValidationFlags, Validator};
            let module = naga::front::wgsl::parse_str(src)
                .unwrap_or_else(|error| panic!("{name}: {}", error.emit_to_string(src)));
            Validator::new(ValidationFlags::all(), Capabilities::empty())
                .validate(&module)
                .unwrap();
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

        let (houses, lit_windows) = village::houses();
        let meshes = [
            landscape::sun(),
            landscape::clouds(),
            landscape::eastern_grove(),
            landscape::far_headland(),
            landscape::left_calanque_cliff(),
            landscape::right_headland_cliff(),
            houses,
            lit_windows,
            village::beam(),
            village::trees(),
            shore::trunks(),
            shore::crown(11),
            landscape::foreground_sand_ribbon(),
            landscape::foreground_boulders(true),
            shore::props(true),
            shore::grass(true),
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
