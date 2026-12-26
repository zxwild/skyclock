//! The valley, train and dial have separate coordinate frames. The tracks stay level
//! while the viewport narrows, and each wheel rolls in train-local units.
mod material;
mod train;
mod valley;
mod viaduct;
use crate::art::Art;
use crate::desert_shaders::DesertMoonMaterial;
use crate::orbit::{MOON_RADIUS, SkyOrbit};
pub(crate) use material::RailwayShaders;
use material::Relief;
use std::f32::consts::{PI, TAU};

use bevy::camera::visibility::RenderLayers;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use clock_core::{GameLoopPhase, SceneId, SceneMetadata};
use clock_engine::game_loop::GameLoopState;
use clock_engine::resources::{
    AnswerEvaluatedMessage, ClockDialStyle, ClockHandStyle, ClockTheme, ClockVisualExtras,
    GameClockState, SpawnSceneMessage,
};
use clock_engine::scene_plugin::{ActiveScene, CelestialDisc, ClockScenePlugin, SceneRoot};
use clock_engine::viewport::{BASE_CLOCK_DIAMETER, LayoutState, SCENE_2D_LAYER, WORLD_HEIGHT};

use crate::particles::{ParticleBurstMessage, ParticleShape};
use crate::sky_shader::{DiurnalSkyMaterial, DiurnalSkyPalette, blend_phase_color};

pub const RAILWAY_SCENE_ID: &str = "railway";
const SKY_W: f32 = 2020.;
const SKY_H: f32 = 440.;
const SKY_CENTER_Y: f32 = 146.;
const PUFFS: usize = 8;

pub const RAILWAY_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.34, 0.50, 0.78],
    zenith_day: [0.12, 0.36, 0.57],
    zenith_evening: [0.26, 0.16, 0.44],
    zenith_night: [0.03, 0.05, 0.15],
    horizon_morning: [0.98, 0.74, 0.52],
    horizon_day: [0.94, 0.90, 0.79],
    horizon_evening: [0.96, 0.48, 0.28],
    horizon_night: [0.20, 0.30, 0.48],
    sun_glow_morning: [1.0, 0.84, 0.48],
    sun_glow_day: [1.0, 0.95, 0.70],
    sun_glow_evening: [1.0, 0.52, 0.26],
    star_intensity: 1.0,
    heat_shimmer: 0.05,
    cloud_density: 0.78,
};

/// Classic railway station clock in ornate dark cast-iron bezel with crisp high-contrast hands.
pub fn railway_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.18, 0.20, 0.24),
        bezel_metallic: 0.78,
        face_color: Color::srgb(0.99, 0.98, 0.94),
        inner_ring_color: Color::srgb(0.76, 0.74, 0.68),
        major_tick_color: Color::srgb(0.10, 0.11, 0.14),
        minor_tick_color: Color::srgb(0.38, 0.40, 0.45),
        hour_numeral_color: Color::srgb(0.10, 0.11, 0.14),
        minute_numeral_color: Color::srgb(0.96, 0.94, 0.86),
        hour_hand_color: Color::srgb(0.08, 0.09, 0.12),
        minute_hand_color: Color::srgb(0.14, 0.16, 0.20),
        second_hand_color: Color::srgb(0.88, 0.16, 0.14),
        hour_hand_hint_color: Color::srgb(0.84, 0.22, 0.16),
        minute_hand_hint_color: Color::srgb(0.12, 0.42, 0.72),
        second_hand_hint_color: Color::srgb(0.16, 0.62, 0.34),
        center_cap_color: Color::srgb(0.84, 0.66, 0.26),
        hour_sector_color: Color::srgba(0.96, 0.72, 0.22, 0.32),
        minute_arc_color: Color::srgba(0.16, 0.50, 0.84, 0.36),
        spin_glint_color: Color::srgba(1.0, 0.90, 0.52, 0.80),
    }
}

/// World 5: Railway Viaduct & Vintage Steam Train.
pub struct RailwayScenePlugin;

impl ClockScenePlugin for RailwayScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(RAILWAY_SCENE_ID),
            title_i18n_key: "scene-railway-title".to_string(),
            description_i18n_key: "scene-railway-desc".to_string(),
            music_profile_id: "railway".to_string(),
            accent_rgb: [0.76, 0.24, 0.22],
        }
    }

    fn build_scene(&self, app: &mut App) {
        crate::sampling::install(app);
        app.init_resource::<Assets<DesertMoonMaterial>>()
            .init_resource::<Assets<Relief>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<RailwayState>()
            .add_systems(
                Update,
                (
                    spawn,
                    animate.after(clock_engine::viewport::sync_viewports_and_clock_scale),
                )
                    .chain()
                    .run_if(in_railway),
            )
            .add_systems(
                PostUpdate,
                feedback
                    .run_if(in_railway)
                    .before(crate::particles::ParticleSpawnSet),
            );
    }
}

fn in_railway(scene: Res<ActiveScene>) -> bool {
    scene.current.as_str() == RAILWAY_SCENE_ID
}

fn feedback(
    state: Res<RailwayState>,
    mut answers: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    for ev in answers.read() {
        if ev.evaluation.is_correct {
            // Brass sparks from the dial.
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(0.0, 0.0),
                spread: Vec2::new(45.0, 45.0),
                count: 42,
                shape: ParticleShape::Star,
                colors: vec![
                    Color::srgb(1.0, 0.84, 0.24),
                    Color::srgb(0.98, 0.56, 0.14),
                    Color::srgb(1., 0.96, 0.78),
                ],
                speed_min: 120.0,
                speed_max: 330.0,
                angle_min_rad: 0.0,
                angle_max_rad: TAU,
                gravity: Vec2::new(0.0, -170.0),
                lifetime_min: 1.1,
                lifetime_max: 2.1,
                start_scale: 1.25,
                end_scale: 0.2,
                z_depth: 2.5,
            });
        } else {
            // Soft fading steam drift on miss.
            bursts.write(ParticleBurstMessage {
                origin: state.stack,
                spread: Vec2::new(24.0, 12.0),
                count: 10,
                shape: ParticleShape::Circle,
                colors: vec![Color::srgba(0.76, 0.80, 0.86, 0.65)],
                speed_min: 18.0,
                speed_max: 42.0,
                angle_min_rad: PI * 0.35,
                angle_max_rad: PI * 0.65,
                gravity: Vec2::new(0.0, 8.0),
                lifetime_min: 1.2,
                lifetime_max: 1.9,
                start_scale: 0.9,
                end_scale: 1.8,
                z_depth: 2.0,
            });
        }
    }
}

fn hash(i: i32) -> f32 {
    let n = (i as u32).wrapping_mul(0x9e3779b9);
    ((n ^ (n >> 16)).wrapping_mul(0x85ebca6b) >> 8) as f32 / 16777216.
}

fn band(a: &mut Art, x: f32, y: f32, w: f32, h: f32, top: u32, bottom: u32) {
    a.band(
        [vec2(x, y + h), vec2(x + w, y + h)],
        [vec2(x, y), vec2(x + w, y)],
        top,
        bottom,
    );
}

fn line(a: &mut Art, p: Vec2, q: Vec2, w: f32, c: u32) {
    let n = (q - p).normalize_or_zero().perp() * (w * 0.5);
    a.band([p + n, q + n], [p - n, q - n], c, c);
}

#[derive(Resource, Default)]
struct RailwayState {
    stage: Option<Stage>,
    progress: Option<f32>,
    travel: f32,
    stack: Vec2,
    glow: f32,
    stop: f32,
}

#[derive(SystemParam)]
struct Paints<'w> {
    color: ResMut<'w, Assets<ColorMaterial>>,
    images: ResMut<'w, Assets<Image>>,
    relief: ResMut<'w, Assets<Relief>>,
    sky: ResMut<'w, Assets<DiurnalSkyMaterial>>,
    moon: ResMut<'w, Assets<DesertMoonMaterial>>,
}

#[derive(Clone, Copy, Component)]
enum Layer {
    Sky,
    Sun,
    Moon,
    Valley,
    Farm,
    Bridge,
    Post,
    Arm,
    Lamp,
    Carriage,
    Wheel(f32, f32),
    Coupling,
    Piston,
    Steam(usize),
    Branch,
    Verge(f32),
}

enum Surface {
    Sky,
    Moon,
    Relief(usize),
    Paint(Handle<ColorMaterial>),
}

#[derive(Component)]
struct NightLights;

struct Stage {
    layers: Vec<(Layer, Handle<Mesh>, Surface)>,
    sky: Handle<DiurnalSkyMaterial>,
    moon: Handle<DesertMoonMaterial>,
    relief: [Handle<Relief>; 4],
    sun: Handle<ColorMaterial>,
    windows: Handle<ColorMaterial>,
    lamp: Handle<ColorMaterial>,
}

impl Stage {
    fn new(meshes: &mut Assets<Mesh>, mat: &mut Paints) -> Self {
        use Layer::*;
        let mut brush = || {
            mat.color.add(ColorMaterial {
                alpha_mode: bevy::sprite_render::AlphaMode2d::Blend,
                ..default()
            })
        };
        let (sun, windows, lamp) = (brush(), brush(), brush());
        let tile = mat.images.add(material::canopy());
        let relief = std::array::from_fn(|_| {
            mat.relief.add(Relief {
                tile: tile.clone(),
                tint: LinearRgba::WHITE,
                air: LinearRgba::WHITE,
                light: Vec4::ZERO,
            })
        });
        let mut beacon = Art::default();
        beacon.disc(Vec2::ZERO, Vec2::splat(17.), 0xffffff, 0.65, 0.);
        beacon.oval(0., 0., 3.6, 3.6, 0xffffff);
        let (farm, rooms) = valley::farm();
        let (post, light) = viaduct::post();
        let props = || Surface::Relief(3);
        let lit = || Surface::Paint(windows.clone());
        let mut layers = vec![
            (Sky, meshes.add(Rectangle::new(SKY_W, SKY_H)), Surface::Sky),
            (Sun, meshes.add(valley::sun()), Surface::Paint(sun.clone())),
            (
                Moon,
                meshes.add(Rectangle::from_size(Vec2::splat(4. * MOON_RADIUS))),
                Surface::Moon,
            ),
            (Valley, meshes.add(valley::hills()), Surface::Relief(0)),
            (Valley, meshes.add(valley::fields()), props()),
            (Farm, meshes.add(farm), props()),
            (Farm, meshes.add(rooms), lit()),
            (Bridge, meshes.add(viaduct::stone()), Surface::Relief(1)),
            (Post, meshes.add(post), props()),
            (Post, meshes.add(light), lit()),
            (Arm, meshes.add(viaduct::signal()), props()),
            (
                Lamp,
                meshes.add(beacon.mesh()),
                Surface::Paint(lamp.clone()),
            ),
            (Bridge, meshes.add(viaduct::track()), props()),
            (Carriage, meshes.add(train::body()), props()),
        ];
        let wheel = meshes.add(train::wheel());
        for x in [-429., -407., -296., -274., -229., -194., -23.] {
            layers.push((Wheel(x, 9.), wheel.clone(), props()));
        }
        for x in train::DRIVERS {
            layers.push((Wheel(x, train::RADIUS), wheel.clone(), props()));
        }
        layers.push((Coupling, meshes.add(train::coupling()), props()));
        layers.push((Piston, meshes.add(train::piston()), props()));
        layers.push((Carriage, meshes.add(train::lights()), lit()));
        let steam = meshes.add(valley::smoke());
        for i in 0..PUFFS {
            layers.push((Steam(i), steam.clone(), Surface::Relief(2)));
        }
        let verge = meshes.add(valley::verge());
        layers.push((Verge(1.), verge.clone(), props()));
        layers.push((Verge(-1.), verge, props()));
        layers.push((Branch, meshes.add(valley::branch()), props()));
        Self {
            layers,
            sky: mat.sky.add(DiurnalSkyMaterial::default()),
            moon: mat.moon.add(DesertMoonMaterial::default()),
            sun,
            windows,
            lamp,
            relief,
        }
    }
}

fn spawn(
    mut commands: Commands,
    mut events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mat: Paints,
    mut state: ResMut<RailwayState>,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
) {
    if !events.read().any(|e| e.0.as_str() == RAILWAY_SCENE_ID) {
        return;
    }
    *theme = railway_clock_theme();
    *extras = ClockVisualExtras {
        hand_style: ClockHandStyle::Railway,
        dial_style: ClockDialStyle::RailwayIron,
        night_face_backlight: LinearRgba::rgb(0.34, 0.23, 0.1),
        ..default()
    };
    *state = RailwayState {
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
            Transform::from_xyz(0., 0., -12. + n as f32 * 0.22),
            RenderLayers::layer(SCENE_2D_LAYER),
        ));
        if let Layer::Sun = layer {
            e.insert(CelestialDisc(valley::SUN_RADIUS));
        }
        if matches!(surface,Surface::Paint(h) if h==&stage.windows) {
            e.insert(NightLights);
        }
        match surface {
            Surface::Sky => e.insert(MeshMaterial2d(stage.sky.clone())),
            Surface::Moon => e.insert((
                MeshMaterial2d(stage.moon.clone()),
                CelestialDisc(MOON_RADIUS),
            )),
            Surface::Relief(i) => e.insert(MeshMaterial2d(stage.relief[*i].clone())),
            Surface::Paint(c) => e.insert(MeshMaterial2d(c.clone())),
        };
    }
}

struct Framing {
    half: f32,
    rail: f32,
    scale: f32,
    masonry: f32,
    orbit: SkyOrbit,
}

impl Framing {
    fn new(half: f32, radius: f32) -> Self {
        let tight = (1. - (half - radius) / 305.).clamp(0., 1.);
        Self {
            half,
            rail: -158. - 106. * tight,
            scale: (half / 552.)
                .min((half - radius * 0.8) / 252.)
                .clamp(0.43, 1.2),
            masonry: (half / 560.).clamp(0.54, 1.12),
            orbit: SkyOrbit::new(half, radius, 112.),
        }
    }

    // Leave room for the headlamp on entry and the rear buffer on exit.
    fn path(&self) -> f32 {
        2. * self.half + (train::LENGTH + 280.) * self.scale
    }
    fn front(&self, progress: f32) -> Vec2 {
        vec2(
            -self.half - 140. * self.scale + self.path() * progress,
            self.rail,
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn animate(
    time: Res<Time>,
    clock: Res<GameClockState>,
    game: Res<GameLoopState>,
    layout: Res<LayoutState>,
    mut state: ResMut<RailwayState>,
    mut mat: Paints,
    mut layers: Query<(&Layer, &mut Transform, &mut Visibility, Has<NightLights>)>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    let d = &clock.diurnal;
    let w = d.weights;
    let day = d.daylight_factor;
    let viewport = layout.frame.scene_viewport;
    let half = WORLD_HEIGHT * 0.5 * viewport.width / viewport.height.max(1.);
    let radius = layout.clock_world_scale * 0.5 * BASE_CLOCK_DIAMETER;
    let frame = Framing::new(half, radius);
    let s = frame.scale;
    let orbit = &frame.orbit;
    let ease = (dt * 4.).min(1.);
    state.glow = state
        .glow
        .lerp(f32::from(game.phase == GameLoopPhase::Celebrating), ease);
    state.stop = state.stop.lerp(
        f32::from(game.phase == GameLoopPhase::ShowingCorrection),
        ease,
    );
    let glow = state.glow;
    let distance = dt * 36. * (1. + 0.85 * glow - 0.65 * state.stop);
    // The common period of the 16 and 9 unit wheels keeps the phase precise on long runs.
    state.travel = (state.travel + distance) % (144. * TAU);
    let progress = state.progress.get_or_insert(244. * s / frame.path());
    *progress = (*progress + distance * s / frame.path()).fract();
    let front = frame.front(*progress);
    state.stack = front + s * train::STACK;
    let post = vec2(half - 92. * s, frame.rail);
    let crank = train::crank(state.travel / train::RADIUS);
    let Some(stage) = &state.stage else { return };

    let tint = blend_phase_color(
        w,
        [1., 0.82, 0.69],
        [1., 1., 1.],
        [0.97, 0.64, 0.49],
        [0.32, 0.44, 0.66],
    )
    .to_linear();
    let sun_alpha = SkyOrbit::opacity(d.sun);
    let moon_alpha = SkyOrbit::opacity(d.moon);
    let light = ((1. - day).powi(2) * 1.15 + 0.33 * glow).min(1.);
    let fade = |a| Color::srgba(1., 1., 1., a);
    let signal = Color::srgb(0.31 + 0.69 * state.stop, 0.97 - 0.47 * state.stop, 0.21);
    for (h, color) in [
        (&stage.sun, fade(sun_alpha)),
        (&stage.windows, fade(light)),
        (&stage.lamp, signal),
    ] {
        if mat.color.get(h).is_some_and(|m| m.color != color)
            && let Some(mut m) = mat.color.get_mut(h)
        {
            m.color = color;
        }
    }
    let sky = RAILWAY_SKY_PALETTE.evaluate_uniform(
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
    if moon_alpha > 0.
        && let Some(mut m) = mat.moon.get_mut(&stage.moon)
    {
        m.data.params = vec4(moon_alpha, t, day, glow);
    }
    let az = d.moon.azimuth_x.lerp(d.sun.azimuth_x, day);
    for (i, h) in stage.relief.iter().enumerate() {
        let air = sky.horizon_color;
        let light = vec4(day, az, w.morning, i as f32);
        if mat
            .relief
            .get(h)
            .is_some_and(|m| m.tint != tint || m.air != air || m.light != light)
            && let Some(mut m) = mat.relief.get_mut(h)
        {
            m.tint = tint;
            m.air = air;
            m.light = light;
        }
    }

    use Layer::*;
    for (&layer, mut tr, mut visibility, night_only) in &mut layers {
        if night_only && light == 0. {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        let mut angle = 0.;
        let mut scale = Vec2::splat(s);
        let mut show = true;
        let pos = match layer {
            Sky => {
                scale = Vec2::ONE;
                vec2(0., SKY_CENTER_Y)
            }
            Sun | Moon => {
                let (body, alpha) = if matches!(layer, Sun) {
                    (d.sun, sun_alpha)
                } else {
                    (d.moon, moon_alpha)
                };
                let p = orbit.position(body);
                scale = Vec2::splat(orbit.scale(p));
                show = alpha > 0.;
                p
            }
            Valley => {
                scale = Vec2::ONE;
                Vec2::ZERO
            }
            Farm => {
                scale = Vec2::splat(frame.masonry);
                vec2(2. * viaduct::SPAN * frame.masonry, -321.)
            }
            Bridge => {
                scale = Vec2::splat(frame.masonry);
                vec2(0., frame.rail)
            }
            Post => post,
            Arm | Lamp => {
                if matches!(layer, Arm) {
                    angle = 0.5 * (1. - state.stop);
                }
                post + vec2(-107., 101.) * s
            }
            Carriage => front,
            Wheel(x, r) => {
                angle = -state.travel / r;
                scale *= r / train::RADIUS;
                front + vec2(x, r) * s
            }
            Coupling => front + (Vec2::Y * train::RADIUS + crank) * s,
            Piston => {
                let pin = vec2(train::DRIVERS[1], train::RADIUS) + crank;
                angle = ((21. - pin.y) / 65.).asin();
                front + pin * s
            }
            Steam(i) => {
                let age = (t * 0.30 + i as f32 / PUFFS as f32).fract();
                let p = state.stack
                    + s * vec2(
                        -157. * age * age,
                        2. + 106. * age + age * 6. * (i as f32 * 2.3 + t).sin(),
                    );
                scale *= (0.26 + age * 1.72) * (1. - age * age * age);
                let bound = 46. * scale.x;
                show = p.x.abs() < half + bound && p.length() + bound > radius * 0.86;
                p
            }
            Branch => {
                scale = Vec2::splat((half / 642.).clamp(0.35, 1.));
                vec2(-half, 358.)
            }
            Verge(side) => {
                scale *= vec2(side, if side > 0. { 1. } else { 0.79 });
                vec2(-half * side, -362.)
            }
        };
        visibility.set_if_neq(if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if show {
            let z = tr.translation.z;
            tr.set_if_neq(Transform {
                translation: pos.extend(z),
                rotation: Quat::from_rotation_z(angle),
                scale: scale.extend(1.),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relief_is_portable_wgsl() {
        use naga::valid::{Capabilities, ValidationFlags, Validator};
        let source = include_str!("railway/relief.wgsl");
        assert!(!source.contains("#import") && !source.contains("pow("));
        let module = naga::front::wgsl::parse_str(source).unwrap();
        Validator::new(ValidationFlags::all(), Capabilities::empty())
            .validate(&module)
            .unwrap();
    }

    #[test]
    fn both_lights_clear_the_clock_as_the_panel_opens() {
        use clock_core::{FrameLayout, GameConfig, GameTime};
        use clock_engine::viewport::{compute_clock_world_scale, compute_effective_clock_scale};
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
        for (w, h) in [(800., 600.), (1280., 720.), (3440., 1440.)] {
            for panel in (20..=50).step_by(5) {
                cfg.answer_panel_width_percent = panel;
                for scale in [50, 100, 120] {
                    cfg.answer_clock_scale_percent = scale;
                    let base = compute_clock_world_scale(w, h, &cfg);
                    for reveal in [0., 0.5, 1.] {
                        let view = FrameLayout::compute(w, h, reveal, &cfg).scene_viewport;
                        let half = WORLD_HEIGHT * 0.5 * view.width / view.height;
                        let r = compute_effective_clock_scale(base, reveal, &cfg)
                            * BASE_CLOCK_DIAMETER
                            * 0.5;
                        let orbit = Framing::new(half, r).orbit;
                        for d in &day {
                            for body in [d.sun, d.moon] {
                                if SkyOrbit::opacity(body) == 0. {
                                    continue;
                                }
                                let p = orbit.position(body);
                                let size = orbit.scale(p) * MOON_RADIUS;
                                assert!(
                                    size > 0.
                                        && p.x.abs() + size < half
                                        && p.y + size < WORLD_HEIGHT * 0.5
                                );
                                assert!(p.length() > r + size);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn train_clears_both_edges_before_wrapping() {
        for half in [240.0_f32, 360., 480., 640., 860.] {
            for r in [140., half.min(350.)] {
                let f = Framing::new(half, r);
                assert!(f.front(0.).x + 138. * f.scale < -half);
                assert!(f.front(1.).x - train::LENGTH * f.scale > half);
                assert!(1100. * f.masonry > half);
                assert!((f.front(0.5).y - f.rail).abs() < 0.001);
                let dx = f.front(0.25 + 9. * f.scale / f.path()).x - f.front(0.25).x;
                assert!((dx / f.scale - 9.).abs() < 0.001);
            }
        }
    }
}
