mod landscape;
mod wildlife;
use bevy::ecs::system::SystemParam;
use std::f32::consts::{PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use clock_core::{CelestialBodyState, GameLoopPhase, SceneId, SceneMetadata};
use clock_engine::game_loop::GameLoopState;
use clock_engine::resources::{
    AnswerEvaluatedMessage, ClockDialStyle, ClockHandStyle, ClockTheme, ClockVisualExtras,
    GameClockState, SpawnSceneMessage,
};
use clock_engine::scene_plugin::{ActiveScene, CelestialDisc, ClockScenePlugin, SceneRoot};
use clock_engine::viewport::{BASE_CLOCK_DIAMETER, LayoutState, SCENE_2D_LAYER, WORLD_HEIGHT};

use crate::desert_shaders::{
    DesertDuneMaterial, DesertDuneUniform, DesertMoonMaterial, DesertPyramidMaterial,
    DesertPyramidUniform, DesertReliefMaterial, DesertReliefUniform, DesertWaterMaterial,
    DesertWaterUniform,
};
use crate::particles::{ParticleBurstMessage, ParticleShape};
use crate::sky_shader::{DiurnalSkyMaterial, DiurnalSkyPalette, blend_phase_color};
use crate::svg_geometry::build_horizon_ribbon_mesh;

pub const DESERT_SCENE_ID: &str = "desert";

const SKY_W: f32 = 1920.;
const SKY_H: f32 = 420.;
const SKY_TOP: f32 = 368.;
const SKY_CENTER_Y: f32 = SKY_TOP - SKY_H * 0.5;
const MOON_RADIUS: f32 = 35.;
const HALF: f32 = 640.;
const WATER_Y: f32 = -158.;

/// Diurnal WGSL sky palette tailored for the Golden Desert world.
pub const DESERT_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.15, 0.35, 0.55],
    zenith_day: [0.065, 0.40, 0.66],
    zenith_evening: [0.125, 0.21, 0.365],
    zenith_night: [0.009, 0.038, 0.10],
    horizon_morning: [1., 0.71, 0.45],
    horizon_day: [0.98, 0.89, 0.76],
    horizon_evening: [1., 0.59, 0.35],
    horizon_night: [0.19, 0.29, 0.47],
    sun_glow_morning: [1., 0.68, 0.35],
    sun_glow_day: [1., 0.91, 0.77],
    sun_glow_evening: [1., 0.53, 0.27],
    star_intensity: 0.78,
    heat_shimmer: 0.38,
    cloud_density: 0.85,
};

/// Stylized carved Egyptian sandstone, brushed gold, alabaster & lapis-lazuli clock theme.
pub fn desert_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.042, 0.25, 0.40),
        bezel_metallic: 0.22,
        face_color: Color::srgb(0.99, 0.96, 0.88),
        inner_ring_color: Color::srgb(0.84, 0.64, 0.24),
        major_tick_color: Color::srgb(0.11, 0.17, 0.34),
        minor_tick_color: Color::srgb(0.54, 0.40, 0.22),
        hour_numeral_color: Color::srgb(0.09, 0.15, 0.32),
        minute_numeral_color: Color::srgb(1., 0.96, 0.80),
        hour_hand_color: Color::srgb(0.82, 0.56, 0.14),
        minute_hand_color: Color::srgb(0.08, 0.30, 0.66),
        second_hand_color: Color::srgb(0.86, 0.30, 0.16),
        hour_hand_hint_color: Color::srgb(0.86, 0.44, 0.12),
        minute_hand_hint_color: Color::srgb(0.08, 0.36, 0.74),
        second_hand_hint_color: Color::srgb(0.88, 0.32, 0.18),
        center_cap_color: Color::srgb(0.95, 0.76, 0.26),
        hour_sector_color: Color::srgba(0.98, 0.74, 0.18, 0.34),
        minute_arc_color: Color::srgba(0.12, 0.48, 0.78, 0.38),
        spin_glint_color: Color::srgba(1.0, 0.90, 0.42, 0.86),
    }
}

pub struct DesertScenePlugin;

impl ClockScenePlugin for DesertScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(DESERT_SCENE_ID),
            title_i18n_key: "scene-desert-title".to_string(),
            description_i18n_key: "scene-desert-desc".to_string(),
            music_profile_id: "desert".to_string(),
            accent_rgb: [0.92, 0.66, 0.24],
        }
    }

    fn build_scene(&self, app: &mut App) {
        crate::sampling::install(app);
        app.init_resource::<Assets<DesertMoonMaterial>>()
            .init_resource::<Assets<DesertPyramidMaterial>>()
            .init_resource::<Assets<DesertDuneMaterial>>()
            .init_resource::<Assets<DesertWaterMaterial>>()
            .init_resource::<Assets<DesertReliefMaterial>>()
            .init_resource::<DesertState>()
            .add_systems(
                Update,
                (
                    spawn,
                    animate.after(clock_engine::viewport::sync_viewports_and_clock_scale),
                )
                    .chain()
                    .run_if(in_desert),
            )
            .add_systems(
                PostUpdate,
                emit_desert_particles_and_feedback
                    .run_if(in_desert)
                    .before(crate::particles::ParticleSpawnSet),
            );
    }
}

fn in_desert(scene: Res<ActiveScene>) -> bool {
    scene.current.as_str() == DESERT_SCENE_ID
}

#[derive(Resource, Default)]
struct DesertState {
    stage: Option<Stage>,
    sand_timer: f32,
    ember_timer: f32,
    moon_dust_timer: f32,
    celebration_aura: f32,
    sand_mist_veil: f32,
}

/// Builds a single pyramid triangular face with clean UV `(u: outer->ridge, v: base->apex)`
/// so limestone courses stay horizontal on both faces of the weathered ridge.
pub fn build_pyramid_face_mesh(base_outer_x: f32, ridge_x: f32, height: f32) -> Mesh {
    let is_left = base_outer_x < ridge_x;
    let positions = if is_left {
        vec![
            [base_outer_x, 0.0, 0.0],
            [ridge_x, 0.0, 0.0],
            [ridge_x - 0.15 * height, height, 0.0],
        ]
    } else {
        vec![
            [ridge_x, 0.0, 0.0],
            [base_outer_x, 0.0, 0.0],
            [ridge_x - 0.15 * height, height, 0.0],
        ]
    };
    let uvs = if is_left {
        vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]]
    } else {
        vec![[1.0, 0.0], [0.0, 0.0], [1.0, 1.0]]
    };
    let normals = vec![[0.0, 0.0, 1.0]; 3];
    let indices = vec![0_u32, 1, 2];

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

#[derive(SystemParam)]
struct Paints<'w> {
    color: ResMut<'w, Assets<ColorMaterial>>,
    relief: ResMut<'w, Assets<DesertReliefMaterial>>,
    sky: ResMut<'w, Assets<DiurnalSkyMaterial>>,
    moon: ResMut<'w, Assets<DesertMoonMaterial>>,
    stone: ResMut<'w, Assets<DesertPyramidMaterial>>,
    sand: ResMut<'w, Assets<DesertDuneMaterial>>,
    water: ResMut<'w, Assets<DesertWaterMaterial>>,
}

#[derive(Clone, Copy, Component)]
enum Layer {
    Sky,
    Sun,
    Moon,
    Panorama,
    Pyramid(usize),
    Town,
    Caravan,
    Palm { crown: bool },
    Falcon(f32),
}

enum Surface {
    Sky,
    Moon,
    Stone(usize),
    Sand(usize),
    Water,
    Relief(usize),
    Paint(Handle<ColorMaterial>),
}

/// One mesh per independently moving or illuminated layer. Handles live across scene changes.
struct Stage {
    layers: Vec<(Layer, Handle<Mesh>, Surface)>,
    sky: Handle<DiurnalSkyMaterial>,
    moon: Handle<DesertMoonMaterial>,
    stone: [Handle<DesertPyramidMaterial>; 6],
    sand: [Handle<DesertDuneMaterial>; 4],
    water: Handle<DesertWaterMaterial>,
    sun: Handle<ColorMaterial>,
    relief: [Handle<DesertReliefMaterial>; 2],
    lights: Handle<ColorMaterial>,
}

// Apex coordinates in the main pyramid's frame, with asymmetric slopes.
const PYRAMIDS: [(f32, f32, f32, f32); 3] = [
    (-112., -59., 158., 0.74),
    (158., -43., 181., 0.65),
    (0., 0., 252., 0.71),
];

impl Stage {
    fn new(meshes: &mut Assets<Mesh>, mat: &mut Paints) -> Self {
        use Layer::*;
        let mut brush = || {
            mat.color.add(ColorMaterial {
                alpha_mode: bevy::sprite_render::AlphaMode2d::Blend,
                ..default()
            })
        };
        let (sun, lights) = (brush(), brush());
        let painted = || Surface::Relief(0);
        let lit = || Surface::Paint(lights.clone());
        let mut layers = Vec::new();
        let mut push = |layer, mesh, surface| layers.push((layer, meshes.add(mesh), surface));
        push(Sky, Mesh::from(Rectangle::new(SKY_W, SKY_H)), Surface::Sky);
        push(Sun, landscape::sun(), Surface::Paint(sun.clone()));
        push(
            Moon,
            Mesh::from(Rectangle::from_size(Vec2::splat(4. * MOON_RADIUS))),
            Surface::Moon,
        );
        push(Panorama, landscape::mesas(), Surface::Relief(1));
        for (i, &(_, _, height, split)) in PYRAMIDS.iter().enumerate() {
            if i == 0 || i == 2 {
                let j = i / 2;
                push(Panorama, landscape::dune(j), Surface::Sand(j));
            }
            for face in 0..2 {
                let x = (face as f32 - split) * height * 1.89;
                push(
                    Pyramid(i),
                    build_pyramid_face_mesh(x, 0., height),
                    Surface::Stone(i * 2 + face),
                );
            }
        }
        push(Panorama, landscape::dune(2), Surface::Sand(2));
        push(Caravan, wildlife::caravan(), painted());
        let (town, windows) = landscape::village();
        push(Town, town, painted());
        push(Town, windows, lit());
        push(Town, landscape::pool(), Surface::Water);
        push(Town, landscape::shoreline(), painted());
        push(Panorama, landscape::dune(3), Surface::Sand(3));
        push(Panorama, landscape::foreground(), painted());
        push(Palm { crown: false }, landscape::trunk(), painted());
        push(Palm { crown: true }, landscape::fronds(), painted());
        let bird = meshes.add(wildlife::falcon());
        for i in 0..3 {
            layers.push((Falcon(i as f32), bird.clone(), painted()));
        }
        Self {
            layers,
            sun,
            lights,
            relief: std::array::from_fn(|_| mat.relief.add(DesertReliefMaterial::default())),
            sky: mat.sky.add(DiurnalSkyMaterial::default()),
            moon: mat.moon.add(DesertMoonMaterial::default()),
            water: mat.water.add(DesertWaterMaterial::default()),
            stone: std::array::from_fn(|_| mat.stone.add(DesertPyramidMaterial::default())),
            sand: std::array::from_fn(|_| mat.sand.add(DesertDuneMaterial::default())),
        }
    }
}

fn spawn(
    mut commands: Commands,
    mut events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mat: Paints,
    mut state: ResMut<DesertState>,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
) {
    if !events.read().any(|e| e.0.as_str() == DESERT_SCENE_ID) {
        return;
    }
    *theme = desert_clock_theme();
    *extras = ClockVisualExtras {
        hand_style: ClockHandStyle::Desert,
        dial_style: ClockDialStyle::DesertCarved,
        night_face_backlight: LinearRgba::rgb(0.32, 0.26, 0.15),
        ..default()
    };
    *state = DesertState {
        stage: state.stage.take(),
        ..default()
    };
    let stage = state
        .stage
        .get_or_insert_with(|| Stage::new(&mut meshes, &mut mat));
    for (n, (layer, mesh, surface)) in stage.layers.iter().enumerate() {
        let mut e = commands.spawn((
            SceneRoot,
            *layer,
            Mesh2d(mesh.clone()),
            Transform::from_xyz(0., 0., -12. + n as f32 * 0.25),
            RenderLayers::layer(SCENE_2D_LAYER),
        ));
        if let Layer::Sun = layer {
            e.insert(CelestialDisc(landscape::SUN_RADIUS));
        }
        match surface {
            Surface::Sky => e.insert(MeshMaterial2d(stage.sky.clone())),
            Surface::Moon => e.insert((
                MeshMaterial2d(stage.moon.clone()),
                CelestialDisc(MOON_RADIUS),
            )),
            Surface::Water => e.insert(MeshMaterial2d(stage.water.clone())),
            Surface::Sand(i) => e.insert(MeshMaterial2d(stage.sand[*i].clone())),
            Surface::Stone(i) => e.insert(MeshMaterial2d(stage.stone[*i].clone())),
            Surface::Relief(i) => e.insert(MeshMaterial2d(stage.relief[*i].clone())),
            Surface::Paint(c) => e.insert(MeshMaterial2d(c.clone())),
        };
    }
}

/// Stretch only the panoramic layers. Buildings and animals keep their proportions
/// while the panel moves. Their feet and reflections share the same shoreline.
struct Framing {
    half: f32,
    tip: Vec2,
    town: Vec2,
    near: f32,
    far: f32,
    dial_radius: f32,
}
impl Framing {
    fn new(layout: &LayoutState) -> Self {
        let view = layout.frame.scene_viewport;
        let half = WORLD_HEIGHT * 0.5 * view.width / view.height.max(1.);
        let radius = layout.clock_world_scale * 284.;
        let gap = (half - radius).max(0.);
        let near = (half / 560.).min(0.53 + gap / 480.).clamp(0.39, 1.08);
        let far = (0.43 + gap / 540.).min(half / 465.).clamp(0.34, 1.06);
        let inset = (0.15 * half + gap * 0.22).min(half * 0.29);
        let tip = vec2(-half + inset * 0.88, 85. + (1. - far) * 51.);
        // Lower the oasis into the free corner on compact displays.
        let town = vec2(half - 138. * far, WATER_Y - (42. - gap * 0.29).max(0.));
        Self {
            half,
            tip,
            town,
            near,
            far,
            dial_radius: layout.clock_world_scale * BASE_CLOCK_DIAMETER * 0.5,
        }
    }

    fn orbit(&self) -> SkyOrbit {
        // In a tight view, leave the upper left corner free for the compact profile.
        let side_gap = (self.half - self.dial_radius) * 0.5;
        let radius = (MOON_RADIUS * (self.half / 450.).clamp(0.66, 1.)).min(side_gap.max(14.));
        let rx = (self.half * 0.76).max(345.).min(self.half - radius - 9.);
        // Raise both ends together when a narrow viewport leaves little space beside the dial.
        let clearance = self.dial_radius + radius + 6.;
        let horizon = (self.tip.y + 15.).max((clearance * clearance - rx * rx).max(0.).sqrt());
        let peak = ((WORLD_HEIGHT * 0.5 + self.dial_radius) * 0.5).max(265.);
        SkyOrbit {
            radii: vec2(rx, peak - horizon),
            horizon,
            radius,
            dial_radius: self.dial_radius,
        }
    }
}

/// The sun, crescent and both shader halos share one projection of the game clock.
struct SkyOrbit {
    radii: Vec2,
    horizon: f32,
    radius: f32,
    dial_radius: f32,
}

impl SkyOrbit {
    fn opacity(body: CelestialBodyState) -> f32 {
        ((body.elevation + 0.14) / 0.24).clamp(0., 1.)
    }

    fn position(&self, body: CelestialBodyState) -> Vec2 {
        vec2(body.azimuth_x, body.elevation) * self.radii + Vec2::Y * self.horizon
    }

    fn scale(&self, position: Vec2) -> f32 {
        // At high clock zoom, fit the disc into the gap above the rim without bending its path.
        let gap = (position.length() - self.dial_radius).min(WORLD_HEIGHT * 0.5 - position.y);
        self.radius.min(0.9 * gap.max(0.)) / MOON_RADIUS
    }
}

#[allow(clippy::too_many_arguments)]
fn animate(
    time: Res<Time>,
    clock: Res<GameClockState>,
    game: Res<GameLoopState>,
    layout: Res<LayoutState>,
    mut state: ResMut<DesertState>,
    mut mat: Paints,
    mut layers: Query<(&Layer, &mut Transform, &mut Visibility)>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    let d = &clock.diurnal;
    let w = d.weights;
    let day = d.daylight_factor;
    let celebrating = f32::from(game.phase == GameLoopPhase::Celebrating);
    let correction = f32::from(game.phase == GameLoopPhase::ShowingCorrection);
    state.celebration_aura += (celebrating - state.celebration_aura) * (dt * 4.5).min(1.);
    state.sand_mist_veil += (correction - state.sand_mist_veil) * (dt * 3.8).min(1.);
    let glow = state.celebration_aura;
    let mist = state.sand_mist_veil;
    let Some(stage) = &state.stage else { return };
    let f = Framing::new(&layout);
    let linear = |a, b, c, e| blend_phase_color(w, a, b, c, e).to_linear();
    let tint = linear(
        [1., 0.80, 0.68],
        [1., 1., 1.],
        [0.86, 0.57, 0.52],
        [0.21, 0.34, 0.61],
    );
    let light = ((1. - day).powi(2) * 1.06 + glow * 0.48).min(1.);
    let fade = |a: f32| Color::srgba(1., 1., 1., a.clamp(0., 1.));
    let sun_alpha = SkyOrbit::opacity(d.sun);
    let moon_alpha = SkyOrbit::opacity(d.moon);
    for (h, color) in [
        (&stage.sun, fade(sun_alpha)),
        (&stage.lights, fade(light * (0.96 + 0.04 * (t * 6.4).sin()))),
    ] {
        if mat.color.get(h).is_some_and(|m| m.color != color)
            && let Some(mut m) = mat.color.get_mut(h)
        {
            m.color = color;
        }
    }
    let orbit = f.orbit();
    let sky = DESERT_SKY_PALETTE.evaluate_uniform(
        d,
        t,
        glow,
        SKY_W,
        SKY_H,
        orbit.radii.x,
        orbit.radii.y,
        orbit.horizon - SKY_CENTER_Y,
    );
    if let Some(mut m) = mat.sky.get_mut(&stage.sky) {
        m.data = sky;
    }
    if let Some(mut m) = mat.moon.get_mut(&stage.moon) {
        m.data.params = vec4(moon_alpha, t, day, glow);
    }
    let az = d.moon.azimuth_x.lerp(d.sun.azimuth_x, day);
    // The relief and stone have no time-dependent noise. Reuse their GPU
    // uniforms while the clock is stationary and there is no answer effect.
    for (i, h) in stage.relief.iter().enumerate() {
        let data = DesertReliefUniform {
            tint,
            haze: sky.horizon_color,
            params: vec4(i as f32, day, w.evening + w.morning, mist),
        };
        if mat.relief.get(h).is_some_and(|m| m.data != data)
            && let Some(mut m) = mat.relief.get_mut(h)
        {
            m.data = data;
        }
    }
    let lit = linear(
        [0.99, 0.76, 0.52],
        [0.96, 0.81, 0.60],
        [1., 0.63, 0.37],
        [0.41, 0.52, 0.66],
    );
    let shade = linear(
        [0.46, 0.32, 0.31],
        [0.51, 0.39, 0.34],
        [0.45, 0.24, 0.23],
        [0.07, 0.09, 0.17],
    );
    for (i, h) in stage.stone.iter().enumerate() {
        let left = i % 2 == 0;
        // The broad left face catches more overhead light than the steep right face.
        let normal = if left {
            vec2(-0.64, 0.77)
        } else {
            vec2(0.85, 0.53)
        };
        let exposure =
            |body: CelestialBodyState| normal.dot(vec2(body.azimuth_x, body.elevation)).max(0.);
        let facing = 0.06 + 0.90 * exposure(d.moon).lerp(exposure(d.sun), day);
        let data = DesertPyramidUniform {
            lit_color: lit,
            shade_color: shade,
            haze_color: sky.horizon_color,
            lighting: vec4(facing.clamp(0., 1.), f32::from(left), day, az),
            details: vec4(
                if i >= 4 { 89. } else { 62. },
                if i >= 4 { 0.09 } else { 0.34 },
                glow,
                mist,
            ),
        };
        if mat.stone.get(h).is_some_and(|m| m.data != data)
            && let Some(mut m) = mat.stone.get_mut(h)
        {
            m.data = data;
        }
    }
    let sunlit = linear(
        [1., 0.74, 0.46],
        [1., 0.82, 0.55],
        [0.94, 0.61, 0.36],
        [0.39, 0.49, 0.64],
    );
    let shadow = linear(
        [0.56, 0.33, 0.27],
        [0.69, 0.39, 0.23],
        [0.39, 0.22, 0.26],
        [0.105, 0.17, 0.265],
    );
    for (i, h) in stage.sand.iter().enumerate() {
        if let Some(mut m) = mat.sand.get_mut(h) {
            let (frequency, phase) = landscape::WAVES[i];
            m.data = DesertDuneUniform {
                sunlit_color: sunlit,
                shadow_color: shadow,
                crest_rim_color: lit,
                haze_color: sky.horizon_color,
                params: vec4(az, day, t, d.sun.elevation.abs()),
                contour: vec4(frequency, phase, [0.47, 0.27, 0.10, 0.][i], mist),
                accent: vec4(w.morning, w.evening, glow, i as f32),
            };
        }
    }
    if let Some(mut m) = mat.water.get_mut(&stage.water) {
        let deep = linear(
            [0.14, 0.35, 0.39],
            [0.095, 0.40, 0.41],
            [0.21, 0.32, 0.48],
            [0.035, 0.12, 0.21],
        );
        m.data = DesertWaterUniform {
            sky_zenith: sky.zenith_color,
            sky_horizon: sky.horizon_color,
            deep_water: deep,
            glint_color: lit,
            shore: vec4(
                0.5 + 24. / landscape::POOL_WIDTH,
                1. / landscape::POOL_WIDTH,
                w.evening + w.morning,
                light,
            ),
            params: vec4(t, day, 0.48 + az * 0.36, light),
        };
    }
    let zoom = f.half / HALF;
    for (layer, mut tr, mut vis) in &mut layers {
        use Layer::*;
        let mut s = Vec2::ONE;
        let mut angle = 0.;
        let mut show = true;
        let pos = match *layer {
            Sky => vec2(0., SKY_CENTER_Y),
            Sun | Moon => {
                let (body, alpha) = if matches!(layer, Sun) {
                    (d.sun, sun_alpha)
                } else {
                    (d.moon, moon_alpha)
                };
                let p = orbit.position(body);
                show = alpha > 0.;
                if show {
                    s *= orbit.scale(p);
                }
                p
            }
            Panorama => {
                s.x = zoom;
                Vec2::ZERO
            }
            Pyramid(i) => {
                let (x, y, h, _) = PYRAMIDS[i];
                let apex = f.tip.y + y;
                // Bury both bases below the lowest possible point of the next dune.
                let base = if i == 2 { -162. } else { -121. };
                s = vec2(0.71 + 0.29 * f.far, (apex - base) / h);
                vec2(f.tip.x + (x + 0.15 * h) * s.x, base)
            }
            Town => {
                s *= f.far;
                f.town
            }
            Caravan => {
                s *= f.far;
                vec2(-f.half + 154. * f.far, -186. - 28. * (1. - f.far))
            }
            Palm { crown } => {
                s *= f.near;
                let base = vec2(f.half - 21. * f.near, -325.);
                if crown {
                    angle = 0.022 * (t * 1.14).sin() + 0.007 * (t * 2.35).cos();
                    base + landscape::CROWN * s
                } else {
                    base
                }
            }
            Falcon(i) => {
                let a = t * 0.155 + i * 0.18;
                show = day > 0.42;
                s = vec2(1., 0.78 + 0.28 * (t * 3.2 + i).sin()) * (0.71 - i * 0.15);
                angle = 0.13 * (a * 2.).sin();
                vec2(
                    f.half * (0.62 + 0.24 * a.cos()) - i * 25.,
                    274. - i * 16. + a.sin() * 24.,
                )
            }
        };
        let tr_new = Transform::from_translation(pos.extend(tr.translation.z))
            .with_scale(s.extend(1.))
            .with_rotation(Quat::from_rotation_z(angle));
        tr.set_if_neq(tr_new);
        vis.set_if_neq(if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

fn emit_desert_particles_and_feedback(
    time: Res<Time>,
    layout: Res<LayoutState>,
    clock: Res<GameClockState>,
    mut ambient: ResMut<DesertState>,
    mut eval_reader: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    let frame = Framing::new(&layout);

    let dt = time.delta_secs();
    let daylight = clock.diurnal.daylight_factor;

    // 1. Ambient wind-swept golden sand streams drifting along dune crests by day.
    if daylight > 0.30 {
        ambient.sand_timer += dt;
        if ambient.sand_timer >= 0.36 {
            ambient.sand_timer = 0.0;
            bursts.write(ParticleBurstMessage {
                origin: vec2(-frame.half * 0.96, -91.),
                spread: Vec2::new(60.0, 68.0),
                count: 3,
                shape: ParticleShape::Circle,
                colors: vec![
                    Color::srgba(1.0, 0.88, 0.56, 0.52),
                    Color::srgba(0.96, 0.78, 0.44, 0.42),
                ],
                speed_min: 88.0,
                speed_max: 165.0,
                angle_min_rad: -0.08,
                angle_max_rad: 0.14,
                gravity: Vec2::new(14.0, -5.0),
                lifetime_min: 2.0,
                lifetime_max: 3.4,
                start_scale: 0.42,
                end_scale: 0.14,
                z_depth: -1.8,
            });
        }
    }

    // 2. Ambient nighttime glowing torch sparks & soft moonlit dust motes.
    if daylight < 0.48 {
        ambient.ember_timer += dt;
        if ambient.ember_timer >= 0.38 {
            ambient.ember_timer = 0.0;
            bursts.write(ParticleBurstMessage {
                origin: frame.town + vec2(-36., 17.) * frame.far,
                spread: Vec2::new(42.0, 8.0),
                count: 2,
                shape: ParticleShape::Diamond,
                colors: vec![
                    Color::srgba(1.0, 0.78, 0.24, 0.92),
                    Color::srgba(1.0, 0.52, 0.14, 0.82),
                ],
                speed_min: 24.0,
                speed_max: 52.0,
                angle_min_rad: PI * 0.36,
                angle_max_rad: PI * 0.64,
                gravity: Vec2::new(8.0, 12.0),
                lifetime_min: 1.2,
                lifetime_max: 2.2,
                start_scale: 0.36,
                end_scale: 0.08,
                z_depth: -1.6,
            });
        }

        ambient.moon_dust_timer += dt;
        if ambient.moon_dust_timer >= 0.65 {
            ambient.moon_dust_timer = 0.0;
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(40.0, -140.0),
                spread: Vec2::new(280.0, 160.0),
                count: 2,
                shape: ParticleShape::Circle,
                colors: vec![
                    Color::srgba(0.84, 0.92, 1.0, 0.58),
                    Color::srgba(1.0, 0.94, 0.68, 0.52),
                ],
                speed_min: 8.0,
                speed_max: 22.0,
                angle_min_rad: 0.2,
                angle_max_rad: PI - 0.2,
                gravity: Vec2::new(3.0, 4.0),
                lifetime_min: 2.2,
                lifetime_max: 3.6,
                start_scale: 0.28,
                end_scale: 0.48,
                z_depth: -1.5,
            });
        }
    }

    // 3. Thematic celebratory or gentle-sad particle bursts on answer evaluation!
    for ev in eval_reader.read() {
        if ev.evaluation.is_correct {
            // Festive vortex of golden desert stars & lapis/turquoise gems around the clock!
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(0.0, -20.0),
                spread: Vec2::new(190.0, 140.0),
                count: 42,
                shape: ParticleShape::Star,
                colors: vec![
                    Color::srgb(1.0, 0.86, 0.22),
                    Color::srgb(0.18, 0.78, 0.86),
                    Color::srgb(1.0, 0.60, 0.22),
                    Color::srgb(1.0, 0.96, 0.72),
                ],
                speed_min: 115.0,
                speed_max: 275.0,
                angle_min_rad: 0.0,
                angle_max_rad: TAU,
                gravity: Vec2::new(0.0, -135.0),
                lifetime_min: 1.3,
                lifetime_max: 2.4,
                start_scale: 1.35,
                end_scale: 0.32,
                z_depth: 5.0,
            });
            // Sparkles at the pyramid summit and the village watchtower.
            for &tip in &[frame.tip, frame.town + vec2(19., 98.) * frame.far] {
                bursts.write(ParticleBurstMessage {
                    origin: tip,
                    spread: Vec2::new(16.0, 12.0),
                    count: 14,
                    shape: ParticleShape::Diamond,
                    colors: vec![Color::srgb(1.0, 0.90, 0.32), Color::srgb(1.0, 0.98, 0.78)],
                    speed_min: 80.0,
                    speed_max: 195.0,
                    angle_min_rad: PI * 0.25,
                    angle_max_rad: PI * 0.75,
                    gravity: Vec2::new(0.0, -110.0),
                    lifetime_min: 1.1,
                    lifetime_max: 2.0,
                    start_scale: 0.95,
                    end_scale: 0.20,
                    z_depth: 4.5,
                });
            }
        } else {
            // Soft gust of warm desert sand mist settling gently downward.
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(-80.0, 120.0),
                spread: Vec2::new(260.0, 60.0),
                count: 24,
                shape: ParticleShape::Circle,
                colors: vec![
                    Color::srgba(0.84, 0.68, 0.48, 0.48),
                    Color::srgba(0.68, 0.56, 0.64, 0.42),
                ],
                speed_min: 28.0,
                speed_max: 68.0,
                angle_min_rad: -PI * 0.65,
                angle_max_rad: -PI * 0.12,
                gravity: Vec2::new(16.0, -22.0),
                lifetime_min: 1.6,
                lifetime_max: 2.8,
                start_scale: 1.15,
                end_scale: 1.65,
                z_depth: 4.0,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clock_core::{FrameLayout, GameConfig, GameTime};
    use clock_engine::viewport::{compute_clock_world_scale, compute_effective_clock_scale};

    #[test]
    fn crescent_and_sun_clear_the_dial_and_oasis_stays_local_to_the_village() {
        let config = GameConfig::default();
        let mut cfg = config.layout;
        let day: Vec<_> = (0..24)
            .flat_map(|h| (0..60).step_by(10).map(move |m| (h, m)))
            .map(|(h, m)| {
                GameTime::new(h, m, 0)
                    .unwrap()
                    .to_continuous()
                    .diurnal_state(&config.diurnal)
            })
            .collect();
        for (w, h) in [
            (800., 600.),
            (1280., 720.),
            (1280., 800.),
            (1440., 720.),
            (3440., 1440.),
        ] {
            for panel in (20..=50).step_by(5) {
                cfg.answer_panel_width_percent = panel;
                for scale in [50, 100, 120] {
                    cfg.answer_clock_scale_percent = scale;
                    let base = compute_clock_world_scale(w, h, &cfg);
                    let mut layout = LayoutState::initial(&cfg);
                    for i in 0..=10 {
                        let reveal = i as f32 * 0.1;
                        layout.frame = FrameLayout::compute(w, h, reveal, &cfg);
                        layout.clock_world_scale =
                            compute_effective_clock_scale(base, reveal, &cfg);
                        let f = Framing::new(&layout);
                        let left = f.town.x - (landscape::POOL_WIDTH * 0.5 + 24.) * f.far;
                        let right = left + landscape::POOL_WIDTH * f.far;
                        assert!(left > 0. && right < f.half);
                        let orbit = f.orbit();
                        let center = Vec2::Y * orbit.horizon;
                        let mut previous = None;
                        for d in &day {
                            let sun = orbit.position(d.sun);
                            let moon = orbit.position(d.moon);
                            assert!((sun + moon).distance(2. * center) < 0.001);
                            if let Some(prev) = previous {
                                assert!((sun - center).perp_dot(prev - center) > 0.);
                            }
                            previous = Some(sun);
                            for (body, p) in [(d.sun, sun), (d.moon, moon)] {
                                if SkyOrbit::opacity(body) == 0. {
                                    continue;
                                }
                                let r = MOON_RADIUS * orbit.scale(p);
                                assert!(r > 0.);
                                assert!(p.x.abs() + r < f.half && p.y + r < WORLD_HEIGHT * 0.5);
                                assert!(p.length() > f.dial_radius + r);
                                // Worst-case compact profile bounds at one UI unit per world unit.
                                let corner = vec2(p.x + f.half, WORLD_HEIGHT * 0.5 - p.y);
                                assert!(corner.distance(corner.min(vec2(105., 48.))) > r);
                            }
                        }
                    }
                }
            }
        }
    }
}
