mod landscape;
mod material;
use crate::art::{self, Art, band, hash, line};
use crate::desert_shaders::DesertMoonMaterial;
use crate::orbit::{MOON_RADIUS, SkyOrbit};
use material::GardenMaterial;
pub(crate) use material::GardenShaders;
use std::f32::consts::PI;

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
use crate::sky_shader::{DiurnalSkyMaterial, DiurnalSkyPalette};

pub const JAPANESE_GARDEN_SCENE_ID: &str = "japanese_garden";
const SKY_W: f32 = 1920.;
// Stop two units below the waterline instead of shading under the pond.
const SKY_H: f32 = 520.;
const SKY_CENTER_Y: f32 = 108.;
pub const JAPANESE_GARDEN_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.42, 0.52, 0.78],
    zenith_day: [0.14, 0.48, 0.79],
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

/// Warm washi paper surrounded by polished lacquer and brass.
pub fn japanese_garden_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.29, 0.123, 0.064),
        bezel_metallic: 0.12,
        face_color: Color::srgb(0.98, 0.96, 0.90),
        inner_ring_color: Color::srgb(0.88, 0.83, 0.74),
        major_tick_color: Color::srgb(0.14, 0.12, 0.12),
        minor_tick_color: Color::srgb(0.52, 0.48, 0.44),
        hour_numeral_color: Color::srgb(0.14, 0.12, 0.12),
        minute_numeral_color: Color::srgb(0.96, 0.92, 0.84),
        hour_hand_color: Color::srgb(0.12, 0.10, 0.11),
        minute_hand_color: Color::srgb(0.05, 0.17, 0.25),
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
            accent_rgb: [0.47, 0.82, 0.72],
        }
    }

    fn build_scene(&self, app: &mut App) {
        crate::sampling::install(app);
        app.init_resource::<Assets<DesertMoonMaterial>>()
            .init_resource::<Assets<GardenMaterial>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<GardenState>()
            .add_systems(
                Update,
                (
                    spawn,
                    animate.after(clock_engine::viewport::sync_viewports_and_clock_scale),
                )
                    .chain()
                    .run_if(in_japanese_garden),
            )
            .add_systems(
                PostUpdate,
                feedback
                    .run_if(in_japanese_garden)
                    .before(crate::particles::ParticleSpawnSet),
            );
    }
}

fn in_japanese_garden(scene: Res<ActiveScene>) -> bool {
    scene.current.as_str() == JAPANESE_GARDEN_SCENE_ID
}

fn feedback(
    state: Res<GardenState>,
    mut answers: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    for ev in answers.read() {
        if ev.evaluation.is_correct {
            bursts.write(ParticleBurstMessage {
                origin: state.tree,
                spread: Vec2::new(45.0, 45.0),
                count: 24,
                shape: ParticleShape::Diamond,
                colors: vec![
                    Color::srgb(1., 0.64, 0.73),
                    Color::srgb(1., 0.91, 0.87),
                    Color::srgb(1.0, 0.40, 0.72),
                    Color::srgb(0.94, 0.98, 1.0),
                ],
                speed_min: 43.,
                speed_max: 152.,
                angle_min_rad: -0.56,
                angle_max_rad: 0.76,
                gravity: Vec2::new(0.0, -140.0),
                lifetime_min: 1.1,
                lifetime_max: 2.1,
                start_scale: 1.25,
                end_scale: 0.2,
                z_depth: 2.5,
            });
        }
    }
}

#[derive(Resource, Default)]
struct GardenState {
    stage: Option<Stage>,
    tree: Vec2,
}

#[derive(SystemParam)]
struct Paints<'w> {
    color: ResMut<'w, Assets<ColorMaterial>>,
    images: ResMut<'w, Assets<Image>>,
    materials: ResMut<'w, Assets<GardenMaterial>>,
    moon: ResMut<'w, Assets<DesertMoonMaterial>>,
}

#[derive(Clone, Copy, Component)]
enum Layer {
    Sky,
    Sun,
    Moon,
    Fuji,
    Hills,
    Pond,
    Pagoda,
    Bridge,
    Cherry,
    Canopy,
    Pine,
    Lantern,
    Shore(f32),
    Fish(usize),
    Petal(usize),
    Splash,
    Fireflies,
}
enum Surface {
    Garden(usize),
    Moon,
    Paint(Handle<ColorMaterial>),
}

struct Stage {
    layers: Vec<(Layer, Handle<Mesh>, Surface)>,
    materials: [Handle<GardenMaterial>; 9],
    moon: Handle<DesertMoonMaterial>,
    sun: Handle<ColorMaterial>,
    lamps: Handle<ColorMaterial>,
    flies: Handle<ColorMaterial>,
    drops: Handle<ColorMaterial>,
}

fn petal() -> Mesh {
    let mut a = Art::default();
    a.poly(
        &[
            (-4., 0.),
            (-2., -2.),
            (2., -2.6),
            (4., -1.1),
            (3.1, 0.),
            (1., 0.7),
        ],
        0xffbaca,
    );
    a.poly(
        &[
            (-4., 0.),
            (0., 0.),
            (3., -0.3),
            (4., 1.6),
            (1., 2.6),
            (-2., 1.7),
        ],
        0xffefea,
    );
    a.mesh()
}

fn droplets() -> Mesh {
    let mut a = Art::default();
    for i in 0..28 {
        let d = vec2(hash(i + 2) * 2. - 1., hash(i + 79));
        a.disc(
            d * vec2(55., 51.),
            vec2(2.2, 3.5) * (0.43 + hash(i + 91)),
            0xe5ffff,
            1.,
            0.,
        );
    }
    a.mesh()
}

fn fireflies() -> Mesh {
    let mut a = Art::default();
    for p in [vec2(-31., 9.), vec2(0., -18.), vec2(26., -23.)] {
        a.disc(p, Vec2::splat(10.), 0xd1f570, 0.3, 0.);
        a.oval(p.x, p.y, 1.35, 1.35, 0xfcffaf);
    }
    a.mesh()
}

fn canvas(w: f32, h: f32) -> Mesh {
    Mesh::from(Rectangle::new(w, h))
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1f32; 4]; 4])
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

        let (sun, lamps, flies, drops) = (brush(), brush(), brush(), brush());
        let tile = mat.images.add(crate::weather::tile());
        let foliage = mat.images.add(crate::botany::brushes());
        let materials = std::array::from_fn(|_| {
            mat.materials.add(GardenMaterial {
                sky: DiurnalSkyMaterial::default().data,
                surface: Vec4::ZERO,
                light: Vec4::ZERO,
                banks: Vec4::ZERO,
                ripple: Vec4::ZERO,
                tile: tile.clone(),
                foliage: foliage.clone(),
            })
        });
        use Surface::Garden;
        let (hills, forest) = landscape::hills();
        let (pagoda, cedars, windows) = landscape::pagoda();
        let (lantern, moss, flame) = landscape::lantern();
        let (shore, grass) = landscape::shore();
        let shore = meshes.add(shore);
        let grass = meshes.add(grass);
        let mut layers = vec![
            (Sky, meshes.add(canvas(SKY_W, SKY_H)), Garden(0)),
            (Sun, meshes.add(art::sun()), Surface::Paint(sun.clone())),
            (
                Moon,
                meshes.add(Rectangle::from_size(Vec2::splat(4. * MOON_RADIUS))),
                Surface::Moon,
            ),
            (Fuji, meshes.add(canvas(708., 276.)), Garden(1)),
            (Hills, meshes.add(hills), Garden(2)),
            (Hills, meshes.add(forest), Garden(4)),
            (Pond, meshes.add(canvas(1920., 220.)), Garden(5)),
            (Pagoda, meshes.add(pagoda), Garden(3)),
            (Pagoda, meshes.add(cedars), Garden(4)),
            (Pagoda, meshes.add(windows), Surface::Paint(lamps.clone())),
        ];
        for (layer, (wood, leaves)) in [
            (Bridge, landscape::bridge()),
            (Pine, landscape::pine()),
            (Cherry, landscape::cherry()),
            (Canopy, landscape::canopy()),
        ] {
            layers.push((layer, meshes.add(wood), Garden(3)));
            layers.push((layer, meshes.add(leaves), Garden(4)));
        }
        layers.push((Lantern, meshes.add(lantern), Garden(3)));
        layers.push((Lantern, meshes.add(moss), Garden(4)));
        layers.push((Lantern, meshes.add(flame), Surface::Paint(lamps.clone())));
        let fish = meshes.add(canvas(96., 61.));
        for i in 0..3 {
            layers.push((Fish(i), fish.clone(), Garden(6 + i)));
        }
        layers.push((
            Splash,
            meshes.add(droplets()),
            Surface::Paint(drops.clone()),
        ));
        for side in [-1., 1.] {
            layers.push((Shore(side), shore.clone(), Garden(3)));
            layers.push((Shore(side), grass.clone(), Garden(4)));
        }
        let petal = meshes.add(petal());
        for i in 0..=PETALS {
            layers.push((Petal(i), petal.clone(), Garden(3)));
        }
        layers.push((
            Fireflies,
            meshes.add(fireflies()),
            Surface::Paint(flies.clone()),
        ));
        Self {
            layers,
            materials,
            moon: mat.moon.add(DesertMoonMaterial::default()),
            sun,
            lamps,
            flies,
            drops,
        }
    }
}

fn spawn(
    mut commands: Commands,
    mut events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mat: Paints,
    mut state: ResMut<GardenState>,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
) {
    if !events
        .read()
        .any(|e| e.0.as_str() == JAPANESE_GARDEN_SCENE_ID)
    {
        return;
    }
    *theme = japanese_garden_clock_theme();
    *extras = ClockVisualExtras {
        hand_style: ClockHandStyle::Brushstroke,
        dial_style: ClockDialStyle::Sakura,
        night_face_backlight: LinearRgba::rgb(0.32, 0.245, 0.14),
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
            e.insert(CelestialDisc(art::SUN_RADIUS));
        }
        match surface {
            Surface::Moon => e.insert((
                MeshMaterial2d(stage.moon.clone()),
                CelestialDisc(MOON_RADIUS),
            )),
            Surface::Garden(i) => e.insert(MeshMaterial2d(stage.materials[*i].clone())),
            Surface::Paint(c) => e.insert(MeshMaterial2d(c.clone())),
        };
    }
}

struct Framing {
    half: f32,
    scale: f32,
    bridge: Vec2,
    pagoda: Vec2,
    lantern: Vec2,
    orbit: SkyOrbit,
}

impl Framing {
    fn new(half: f32, radius: f32) -> Self {
        let s = ((half - radius + 53.) / 335.).clamp(0.32, 1.13);
        Self {
            half,
            scale: s,
            bridge: vec2(-half + 172. * s, -251. + 55. * s),
            pagoda: vec2(half - 200. * s, -151.),
            lantern: vec2(half - 77. * s, -285. + 36. * s),
            orbit: SkyOrbit::new(half, radius, 198.),
        }
    }

    fn koi(&self, i: usize, t: f32, win: f32, miss: f32) -> FishPose {
        // Independent lanes leave the foreground rocks and the lantern base clear.
        let s = self.scale;
        let size = 0.46 + s * 0.54;
        // Ease through one extra circuit so a surface turn rejoins the
        // original swim path with exactly the same position and velocity.
        let turn = match i {
            0 => (win / 2.6).clamp(0., 1.),
            1 => (miss / 2.4).clamp(0., 1.),
            _ => 0.,
        };
        let a = [0.32, 0.26, 0.19][i] * t
            + [2., 4.4, 0.8][i]
            + 2. * PI * turn * turn * (3. - 2. * turn);
        let (sn, cs) = a.sin_cos();
        let (x, y, reach, depth) = match i {
            0 => (self.half - 228. * s, -305. + 37. * s, 49. * s, 13. * size),
            1 => (-self.half + 194. * s, -289. + 30. * s, 60. * s, 13. * size),
            _ => (
                0.,
                -332.,
                (self.half * 0.56).min(self.half - 163. * s),
                6. * size,
            ),
        };
        let mut pos = vec2(x + reach * cs, y + depth * sn);
        let tangent = vec2(-reach * sn, depth * cs / 0.63);
        let mut dir = tangent.normalize();
        let mut opacity = 0.82 + 0.13 * (a * 2.).sin();
        let mut length = size;
        if i == 0 && win > 0. {
            let u = ((win - TAKEOFF) / (CONTACT - TAKEOFF)).clamp(0., 1.);
            let jump = 4. * u * (1. - u);
            let clearance = ((s - 0.38) * 3.).clamp(0., 1.);
            pos.y += jump * clearance * 66. * s;
            let tilt = jump * (1. - 2. * u) * clearance * 1.9;
            dir = Vec2::from_angle(tilt * dir.x).rotate(dir);
            opacity += (1. - opacity) * jump;
            length *= 1. + jump * 0.15;
        }
        if i == 1 {
            let dip = (turn * PI).sin().max(0.);
            opacity *= 1. - 0.76 * dip;
            length *= 1. - 0.16 * dip;
        }
        FishPose {
            pos,
            dir,
            opacity,
            length,
        }
    }
}

struct FishPose {
    pos: Vec2,
    dir: Vec2,
    opacity: f32,
    length: f32,
}

const PETALS: usize = 6;
const PETAL_INTERVAL: f32 = 1.35;
const TAKEOFF: f32 = 0.28;
const CONTACT: f32 = 1.38;

#[allow(clippy::too_many_arguments)]
fn animate(
    time: Res<Time>,
    clock: Res<GameClockState>,
    game: Res<GameLoopState>,
    layout: Res<LayoutState>,
    mut state: ResMut<GardenState>,
    mut mat: Paints,
    mut layers: Query<(&Layer, &mut Transform, &mut Visibility)>,
) {
    let t = time.elapsed_secs();
    let d = &clock.diurnal;
    let view = layout.frame.scene_viewport;
    let half = WORLD_HEIGHT * 0.5 * view.width / view.height.max(1.);
    let frame = Framing::new(half, layout.clock_world_scale * BASE_CLOCK_DIAMETER * 0.5);
    let s = frame.scale;
    let orbit = &frame.orbit;
    let win = if game.phase == GameLoopPhase::Celebrating {
        game.phase_elapsed
    } else {
        0.
    };
    let miss = if game.phase == GameLoopPhase::ShowingCorrection {
        game.phase_elapsed
    } else {
        0.
    };

    let glow = (win.min(2.6) * PI / 2.6).sin().max(0.);
    let splash = (win - CONTACT).max(0.);
    let landing = frame.koi(0, t - splash, CONTACT, 0.).pos;
    let fish: [FishPose; 3] = std::array::from_fn(|i| frame.koi(i, t, win, miss));
    let tree = frame.bridge + vec2(-123., 211.) * s;
    // Reserve one petal for the correction. All rings originate at a fixed
    // point in the pond even when the fish swims on.
    let touch = |i: usize| frame.bridge + vec2(66. * hash(i as i32 + 14) - 32., -57.) * s;
    let cycle = PETAL_INTERVAL * PETALS as f32;
    let recent = (t / PETAL_INTERVAL).floor() as usize % PETALS;
    state.tree = tree;
    let Some(stage) = &state.stage else { return };
    let day = d.daylight_factor;
    let night = (1. - day).powi(2);
    let sun_alpha = SkyOrbit::opacity(d.sun);
    let moon_alpha = SkyOrbit::opacity(d.moon);
    let lamps = (night + glow * 0.56).min(1.);
    let fade = |a| Color::srgba(1., 1., 1., a);
    for (h, color) in [
        (&stage.sun, fade(sun_alpha)),
        (&stage.lamps, fade(lamps)),
        (&stage.flies, fade(night * (0.58 + 0.42 * (t * 1.7).cos()))),
        (&stage.drops, fade((1. - splash / 0.58).max(0.))),
    ] {
        if mat.color.get(h).is_some_and(|m| m.color != color)
            && let Some(mut m) = mat.color.get_mut(h)
        {
            m.color = color;
        }
    }
    let sky = JAPANESE_GARDEN_SKY_PALETTE.evaluate_uniform(
        d,
        t,
        glow,
        SKY_W,
        SKY_H,
        orbit.radii.x,
        orbit.radii.y,
        orbit.horizon - SKY_CENTER_Y,
    );
    let wave = |point: Vec2, age: f32, speed: f32, level: f32| {
        vec4(
            point.x,
            point.y,
            age * speed,
            level * (1. - age / 1.65).max(0.) * (age * 12.).min(1.),
        )
    };
    let ripple = if splash > 0. {
        wave(landing, splash, 88., 1.)
    } else if miss > 0. {
        wave(touch(PETALS), (miss - 0.9).max(0.), 54., 0.57)
    } else {
        let age = t % PETAL_INTERVAL;
        wave(touch(recent), age, 25., 0.36 * (1. - age / PETAL_INTERVAL))
    };

    for (i, h) in stage.materials.iter().enumerate() {
        if let Some(mut m) = mat.materials.get_mut(h) {
            m.sky = sky;
            m.light = vec4(d.sun.azimuth_x, d.weights.morning, d.weights.evening, lamps);
            m.banks = vec4(
                frame.bridge.x,
                frame.bridge.y,
                frame.lantern.x,
                frame.lantern.y,
            );
            m.ripple = ripple;
            m.surface = if i >= 6 {
                let f = &fish[i - 6];
                vec4(i as f32, f.dir.x, f.dir.y, f.opacity)
            } else if i == 0 {
                vec4(0., SKY_W / SKY_H, 0., 0.)
            } else {
                vec4(i as f32, s, half, frame.pagoda.x)
            };
        }
    }
    if moon_alpha > 0.
        && let Some(mut m) = mat.moon.get_mut(&stage.moon)
    {
        m.data.params = vec4(moon_alpha, t, day, glow);
    }
    use Layer::*;
    for (&layer, mut tr, mut visibility) in &mut layers {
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
            Fuji => {
                scale = Vec2::splat(0.56 + 0.44 * s);
                vec2(-half + 190. * s, -143. + 138. * scale.y)
            }
            Hills => {
                scale = Vec2::ONE;
                Vec2::ZERO
            }
            Pond => {
                scale = Vec2::ONE;
                vec2(0., -260.)
            }
            Pagoda => frame.pagoda,
            Bridge => frame.bridge,
            Lantern => frame.lantern,
            Pine => {
                scale *= 0.78;
                vec2(half, -187.)
            }
            Cherry => vec2(-half, frame.bridge.y - 16.),
            Canopy => {
                angle = 0.016 * (t * 0.84).sin() + 0.048 * glow;
                vec2(-half, 325.)
            }
            Shore(side) => {
                scale.x *= -side;
                vec2(half * side, -360.)
            }
            Fish(i) => {
                scale = Vec2::splat(fish[i].length);
                fish[i].pos
            }
            Splash => {
                show = splash > 0. && splash < 0.58;
                let u = splash / 0.58;
                scale = vec2(u * 1.5, 4. * u * (1. - u)) * (0.5 + 0.5 * s);
                landing
            }
            Petal(i) => {
                let seed = i as f32;
                let age = if i == PETALS {
                    show = miss > 0. && miss < 2.4;
                    miss - 0.9
                } else {
                    (t - seed * PETAL_INTERVAL - 2.).rem_euclid(cycle) - (cycle - 2.)
                };
                let fall = if i == PETALS { 0.9 } else { cycle - 2. };
                let u = (1. + age / fall).min(1.);
                let drift = vec2(19. * (t * 1.9 + seed).sin(), 0.) * (u * PI).sin();
                let start = tree + s * vec2(hash(i as i32 + 39) * 112., 0.);
                angle = (t * 1.89 + seed).sin() * if age < 0. { 1. } else { 0.1 };
                let float = age.max(0.);
                scale *= ((1. - float / if i == PETALS { 1.5 } else { 2. }) * 2.).clamp(0., 1.);
                scale.y *= 0.31 + 0.69 * angle.abs();
                start.lerp(touch(i), u) + s * (drift + vec2(10., -2.) * float)
            }
            Fireflies => {
                show = night > 0.01;
                frame.lantern + s * vec2(-37. + 12. * t.sin(), 151. + 23. * (t * 0.89).sin())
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
    fn garden_is_portable_wgsl() {
        use naga::valid::{Capabilities, ValidationFlags, Validator};
        let source = include_str!("japanese_garden/garden.wgsl");
        assert!(!source.contains("#import") && !source.contains("pow("));
        let module = naga::front::wgsl::parse_str(source).unwrap();
        Validator::new(ValidationFlags::all(), Capabilities::empty())
            .validate(&module)
            .unwrap();
    }

    #[test]
    fn lights_clear_the_clock_as_the_panel_opens() {
        crate::orbit::check_clearance(|half, r| Framing::new(half, r).orbit);
    }

    #[test]
    fn pond_and_koi_fit_the_view_through_both_reactions() {
        for half in [240.0_f32, 288., 345., 480., 576., 860.] {
            for radius in [120., half.min(280.), half.min(345.)] {
                let frame = Framing::new(half, radius);
                assert!(frame.bridge.x - frame.scale * 124. > -half);
                assert!(frame.lantern.x + frame.scale * 47. < half);
                for step in 0..1200 {
                    let t = step as f32 / 30.;
                    for index in 0..3 {
                        let f = frame.koi(index, t, t % 2.6, t % 2.4);
                        assert!(f.pos.x.abs() + 44. * f.length < half);
                        assert!(f.pos.y > -345. && f.pos.y < -150.);
                        assert!(f.dir.is_normalized());
                        assert!((0.0..=1.).contains(&f.opacity));
                        if index != 2 {
                            assert!(f.pos.length() > radius + 30. * f.length);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn jump_becomes_a_surface_turn_in_a_tight_corner() {
        let wide = Framing::new(576., 280.);
        let tight = Framing::new(240., 240.);
        let apex = (TAKEOFF + CONTACT) * 0.5;
        let height = |f: &Framing| f.koi(0, 0., apex, 0.).pos.y - f.koi(0, 0., 0., 0.).pos.y;
        assert!(height(&wide) > 40.);
        assert!(height(&tight).abs() < 20.);
        assert!(wide.koi(1, 0., 0., 1.2).opacity < 0.25);
        for i in [0, 1] {
            let swim = wide.koi(i, 5., 0., 0.);
            let after = wide.koi(i, 5., 2.6, 2.4);
            assert!(swim.pos.distance(after.pos) < 0.001);
            assert!(swim.dir.distance(after.dir) < 0.001);
        }
    }
}
