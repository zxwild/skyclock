//! Sky Harbor, two moorings above a moving sea of clouds.
mod aircraft;
mod clouds;
mod meshes;
mod port;
use crate::art::{self, Art, band, hash, line};
use crate::orbit::{COASTAL_RADIUS, SkyOrbit};
use bevy::ecs::system::SystemParam;
pub use meshes::*;
use std::f32::consts::{PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use clock_core::{SceneId, SceneMetadata};
use clock_engine::resources::{
    AnswerEvaluatedMessage, ClockDialStyle, ClockHandStyle, ClockTheme, ClockVisualExtras,
    GameClockState, SpawnSceneMessage,
};
use clock_engine::scene_plugin::{ActiveScene, CelestialDisc, ClockScenePlugin, SceneRoot};
use clock_engine::viewport::{BASE_CLOCK_DIAMETER, LayoutState, SCENE_2D_LAYER, WORLD_HEIGHT};

use crate::desert_shaders::DesertMoonMaterial;
use crate::particles::{ParticleBurstMessage, ParticleShape};
use crate::sky_harbor_shaders::{
    SkyBalloonMaterial, SkyBalloonUniform, SkyCloudMaterial, SkyCloudUniform, SkyIslandMaterial,
    SkyIslandUniform,
};
use crate::sky_shader::{DiurnalSkyMaterial, DiurnalSkyPalette, blend_phase_color};

pub const SKY_HARBOR_SCENE_ID: &str = "sky_harbor";

const SKY_W: f32 = 1920.0;
const SKY_H: f32 = 730.0;

pub const SKY_HARBOR_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.30, 0.56, 0.90],
    zenith_day: [0.055, 0.44, 0.835],
    zenith_evening: [0.28, 0.18, 0.54],
    zenith_night: [0.03, 0.06, 0.20],
    horizon_morning: [1.00, 0.78, 0.58],
    horizon_day: [0.80, 0.94, 1.00],
    horizon_evening: [1.00, 0.52, 0.38],
    horizon_night: [0.12, 0.23, 0.46],
    sun_glow_morning: [1.0, 0.84, 0.54],
    sun_glow_day: [1.0, 0.97, 0.76],
    sun_glow_evening: [1.0, 0.54, 0.32],
    star_intensity: 1.0,
    heat_shimmer: 0.,
    cloud_density: 0.,
};

/// Porcelain dial with a brass lip and navy enamel minute track.
pub fn sky_harbor_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.068, 0.19, 0.285),
        bezel_metallic: 0.72,
        face_color: Color::srgb(0.98, 0.96, 0.91),
        inner_ring_color: Color::srgb(0.76, 0.86, 0.94),
        major_tick_color: Color::srgb(0.14, 0.26, 0.46),
        minor_tick_color: Color::srgb(0.42, 0.56, 0.72),
        hour_numeral_color: Color::srgb(0.11, 0.22, 0.42),
        minute_numeral_color: Color::srgb(1., 0.91, 0.70),
        hour_hand_color: Color::srgb(0.14, 0.24, 0.46),
        minute_hand_color: Color::srgb(0.02, 0.42, 0.48),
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

/// A pair of floating islands, a small fleet and a coastal sky.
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
        crate::sampling::install(app);
        app.init_resource::<Harbor>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<DiurnalSkyMaterial>>()
            .init_resource::<Assets<SkyCloudMaterial>>()
            .init_resource::<Assets<SkyBalloonMaterial>>()
            .init_resource::<Assets<SkyIslandMaterial>>()
            .init_resource::<Assets<DesertMoonMaterial>>()
            .add_systems(
                Update,
                (
                    spawn,
                    animate.after(clock_engine::viewport::sync_viewports_and_clock_scale),
                )
                    .chain()
                    .run_if(active),
            )
            .add_systems(
                PostUpdate,
                feedback
                    .run_if(active)
                    .before(crate::particles::ParticleSpawnSet),
            );
    }
}

fn active(scene: Res<ActiveScene>) -> bool {
    scene.current.as_str() == SKY_HARBOR_SCENE_ID
}
#[derive(Resource, Default)]
struct Harbor {
    stage: Option<Stage>,
    win: f32,
    mist: f32,
    anchor: f32,
}

#[derive(SystemParam)]
struct Paints<'w> {
    sky: ResMut<'w, Assets<DiurnalSkyMaterial>>,
    moons: ResMut<'w, Assets<DesertMoonMaterial>>,
    colors: ResMut<'w, Assets<ColorMaterial>>,
    cloth: ResMut<'w, Assets<SkyBalloonMaterial>>,
    port: ResMut<'w, Assets<SkyIslandMaterial>>,
    clouds: ResMut<'w, Assets<SkyCloudMaterial>>,
    images: ResMut<'w, Assets<Image>>,
}

// The first eight slots correspond to the material branches in sky_harbor_island.wgsl.
// Five independent flames follow the shared surfaces.
#[derive(Clone, Copy)]
enum Surface {
    Land,
    Peaks,
    Far,
    Cable,
    Lamps,
    Falls,
    Beam,
    Bow,
}
const FIRE: usize = Surface::Bow as usize + 1;
const BALLOONS: usize = 5;
#[derive(Clone, Copy)]
enum Paint {
    Sky,
    Sun,
    Moon,
    Harbor(Surface),
    Fire(usize),
    Cloud(usize),
    Silk(usize),
}
#[derive(Component, Clone, Copy)]
enum Part {
    Fixed,
    Sun,
    Moon,
    Arch,
    Cloud(usize),
    Remote(f32),
    Landing(f32),
    Mill,
    Cascade,
    Beam,
    Dock(f32),
    Ship,
    Screw,
    Balloon(usize),
    Kite,
    Flock,
}
struct Stage {
    parts: Vec<(Part, Handle<Mesh>, Paint)>,
    sky: Handle<DiurnalSkyMaterial>,
    sun: Handle<ColorMaterial>,
    moon: Handle<DesertMoonMaterial>,
    clouds: [Handle<SkyCloudMaterial>; 8],
    cloth: [Handle<SkyBalloonMaterial>; BALLOONS + 1],
    surfaces: [Handle<SkyIslandMaterial>; FIRE + BALLOONS],
}

impl Stage {
    fn new(meshes: &mut Assets<Mesh>, m: &mut Paints) -> Self {
        use Paint::Harbor as Tint;
        use Part::*;
        use Surface::{Bow, Cable, Falls, Far, Lamps, Land, Peaks};
        let mut parts = Vec::new();
        let mut add = |part, mesh, paint| parts.push((part, mesh, paint));
        add(Fixed, meshes.add(Rectangle::new(SKY_W, SKY_H)), Paint::Sky);
        add(Sun, meshes.add(art::sun()), Paint::Sun);
        add(
            Moon,
            meshes.add(Rectangle::from_length(COASTAL_RADIUS * 4.)),
            Paint::Moon,
        );
        add(
            Arch,
            meshes.add(build_rainbow_arc_mesh(0.905, 1., 96)),
            Tint(Bow),
        );
        for i in 0..3 {
            let mut a = Art::default();
            let v = i as f32 * 0.25;
            a.stamp(
                Vec2::ZERO,
                vec2(302., 87.),
                0.,
                Rect::new(0., v, 1., v + 0.25),
                0xffffff,
            );
            add(Cloud(4 + i), meshes.add(a.mesh()), Paint::Cloud(4 + i));
        }
        add(Fixed, meshes.add(clouds::peaks()), Tint(Peaks));
        let remote = meshes.add(port::distant());
        for side in [-1., 1.] {
            add(Remote(side), remote.clone(), Tint(Far));
        }
        let banks: [_; 4] = std::array::from_fn(|i| meshes.add(clouds::bank(i)));
        for (i, bank) in banks.iter().enumerate().take(2) {
            add(Cloud(i), bank.clone(), Paint::Cloud(i));
        }
        let mut birds = Art::default();
        for i in 0..6 {
            let p = vec2(i as f32 * 21., hash(i + 19) * 32.);
            for side in [-1., 1.] {
                birds.arc(
                    p,
                    p + vec2(3. * side, 6.),
                    p + vec2(9. * side, 4.),
                    (1.85, 0.38),
                    0x334455,
                );
            }
        }
        add(Flock, meshes.add(birds.mesh()), Tint(Cable));
        let veil = meshes.add(port::veil());
        add(Part::Beam, veil.clone(), Tint(Surface::Beam));
        for s in [-1., 1.] {
            let (a, g) = port::landing(s < 0.);
            add(Landing(s), meshes.add(a), Tint(Land));
            add(Landing(s), meshes.add(g), Tint(Lamps));
        }
        add(Mill, meshes.add(port::sails()), Tint(Land));
        add(Cascade, veil, Tint(Falls));
        add(Cloud(2), banks[2].clone(), Paint::Cloud(2));
        add(Cloud(7), banks[1].clone(), Paint::Cloud(7));
        let (ship, lights) = aircraft::ship();
        add(Ship, meshes.add(ship), Tint(Land));
        add(Ship, meshes.add(lights), Tint(Lamps));
        add(Screw, meshes.add(aircraft::screw()), Tint(Land));
        add(
            Ship,
            meshes.add(build_airship_hull_mesh(218., 62., 56, 8)),
            Paint::Silk(BALLOONS),
        );
        let dome = meshes.add(build_balloon_envelope_mesh(133., 154., 8, 48));
        let basket = meshes.add(aircraft::basket());
        let burner = meshes.add(aircraft::burner());
        for i in (0..BALLOONS).rev() {
            add(Balloon(i), basket.clone(), Tint(Cable));
            add(Balloon(i), dome.clone(), Paint::Silk(i));
            add(Balloon(i), burner.clone(), Paint::Fire(i));
        }
        add(Kite, meshes.add(aircraft::kite()), Tint(Land));
        add(Cloud(3), banks[3].clone(), Paint::Cloud(3));
        for side in [-1., 1.] {
            let (a, g) = port::jetty(side);
            add(Dock(side), meshes.add(a), Tint(Land));
            add(Dock(side), meshes.add(g), Tint(Lamps));
        }
        let relief = m.images.add(clouds::atlas());
        let silk = [
            (0xbe2922, 0xffe9ba, 0xe5a337, 0.),
            (0x04628b, 0xf2e6bb, 0xc64d29, 1.),
            (0x078987, 0xffb43d, 0xfff3cb, 2.),
            (0x81344e, 0xf4c163, 0xffefe1, 0.),
            (0xd47326, 0xf9f1d7, 0x178084, 1.),
            (0xf8ead3, 0x163551, 0xe2a757, 3.),
        ];
        let color =
            |hex: u32| Color::srgb_u8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8).to_linear();
        Self {
            parts,
            sky: m.sky.add(DiurnalSkyMaterial::default()),
            sun: m.colors.add(ColorMaterial {
                alpha_mode: bevy::sprite_render::AlphaMode2d::Blend,
                ..default()
            }),
            moon: m.moons.add(DesertMoonMaterial::default()),
            clouds: std::array::from_fn(|_| {
                m.clouds.add(SkyCloudMaterial {
                    relief: relief.clone(),
                    ..default()
                })
            }),
            cloth: silk.map(|(a, b, c, mode)| {
                m.cloth.add(SkyBalloonMaterial {
                    data: SkyBalloonUniform {
                        primary_color: color(a),
                        secondary_color: color(b),
                        accent_color: color(c),
                        burner_color: color(0xff993f),
                        style: vec4(mode, 10., 0., 0.),
                        ..default()
                    },
                })
            }),
            surfaces: std::array::from_fn(|_| m.port.add(SkyIslandMaterial::default())),
        }
    }
}

fn spawn(
    mut commands: Commands,
    mut events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut m: Paints,
    mut state: ResMut<Harbor>,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
) {
    if !events.read().any(|e| e.0.as_str() == SKY_HARBOR_SCENE_ID) {
        return;
    }
    *theme = sky_harbor_clock_theme();
    *extras = ClockVisualExtras {
        dial_style: ClockDialStyle::SkyHarborBrass,
        hand_style: ClockHandStyle::Aviation,
        night_face_backlight: LinearRgba::rgb(0.44, 0.39, 0.32),
        ..default()
    };
    state.win = 0.;
    state.mist = 0.;
    let stage = state
        .stage
        .get_or_insert_with(|| Stage::new(&mut meshes, &mut m));
    for (i, (part, mesh, paint)) in stage.parts.iter().enumerate() {
        let mut e = commands.spawn((
            SceneRoot,
            *part,
            Mesh2d(mesh.clone()),
            Transform::from_xyz(0., 0., -22. + i as f32 * 0.28),
            RenderLayers::layer(SCENE_2D_LAYER),
        ));
        use Paint::*;
        match *paint {
            Sky => e.insert((
                Name::new("SkyHarborSceneRoot"),
                MeshMaterial2d(stage.sky.clone()),
            )),
            Sun => e.insert((
                CelestialDisc(art::SUN_RADIUS),
                MeshMaterial2d(stage.sun.clone()),
            )),
            Moon => e.insert((
                CelestialDisc(COASTAL_RADIUS),
                MeshMaterial2d(stage.moon.clone()),
            )),
            Cloud(j) => e.insert(MeshMaterial2d(stage.clouds[j].clone())),
            Silk(j) => e.insert(MeshMaterial2d(stage.cloth[j].clone())),
            Harbor(s) => e.insert(MeshMaterial2d(stage.surfaces[s as usize].clone())),
            Fire(j) => e.insert(MeshMaterial2d(stage.surfaces[FIRE + j].clone())),
        };
    }
}
struct Frame {
    half: f32,
    radius: f32,
    scale: f32,
    orbit: SkyOrbit,
}
impl Frame {
    fn new(half: f32, radius: f32) -> Self {
        Self {
            half,
            radius,
            scale: ((half - 0.77 * radius) / 380.).clamp(0.39, 1.22),
            orbit: SkyOrbit::coastal(half, radius, 104.),
        }
    }
    fn island(&self, side: f32) -> Vec2 {
        vec2(
            side * (self.half - 144. * self.scale),
            -151. - (1. - self.scale) * 54.,
        )
    }
    fn room(&self, y: f32) -> f32 {
        self.half - ((self.radius * 1.03).powi(2) - y * y).max(0.).sqrt()
    }
    // Fit the entire envelope and basket to the free chord at the lowest
    // point of their sway. Lift small vessels into wider chords near the top.
    fn balloon(&self, i: usize, t: f32) -> (Vec2, f32) {
        let (side, margin, y, lift, size) = [
            (1., 0.42, 64., 95., 1.),
            (-1., 0.66, 41., 105., 0.76),
            (1., 0.72, 211., 21., 0.46),
            (-1., 0.17, 80., 90., 0.34),
            (1., 0.14, 246., 9., 0.32),
        ][i];
        let phase = i as f32 * 2.1 + 0.34 * t;
        let narrow = (1. - self.room(0.) / 240.).clamp(0., 1.);
        let y = y + lift * narrow + phase.sin() * 7.;
        // Bound the size at the mouth first, then reserve clearance for the
        // basket below it and the fabric on either side of the flight path.
        let upper = size * (self.room(y) / 312.).clamp(0., 1.).sqrt();
        let room = self.room(y - 39. * upper).max(1.);
        let lane = margin + 0.035 * (phase * 0.51).cos();
        let s = upper.min(room * lane.min(1. - lane) / 76.);
        let x = self.half - lane * room;
        (vec2(side * x, y), s)
    }
    fn airship(&self, t: f32) -> (Vec2, f32) {
        let room = self.room(186.);
        let pos = vec2(
            -self.half + room * (0.49 + 0.112 * (0.17 * t).sin()),
            255. + (0.38 * t).cos() * 7.,
        );
        (pos, (room / 344.).min(1.05))
    }
}
fn animate(
    time: Res<Time>,
    clock: Res<GameClockState>,
    layout: Res<LayoutState>,
    mut state: ResMut<Harbor>,
    mut m: Paints,
    mut parts: Query<(&Part, &mut Transform, &mut Visibility)>,
) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs().min(0.1);
    state.win = (state.win - dt * 0.44).max(0.);
    state.mist = (state.mist - dt * 0.68).max(0.);
    let win = (state.win * PI).sin().max(0.).sqrt();
    let mist = (state.mist * PI).sin().max(0.);
    let view = layout.frame.scene_viewport;
    let r = layout.clock_world_scale * BASE_CLOCK_DIAMETER * 0.5;
    let half = WORLD_HEIGHT * 0.5 * view.width / view.height.max(1.);
    let f = Frame::new(half, r);
    state.anchor = f.island(1.).x;
    let Some(stage) = &state.stage else {
        return;
    };
    let d = clock.diurnal;
    let day = d.daylight_factor;
    let sun = f.orbit.position(d.sun);
    let moon = f.orbit.position(d.moon);
    let sa = SkyOrbit::opacity(d.sun);
    let ma = SkyOrbit::opacity(d.moon);
    let az = d.moon.azimuth_x.lerp(d.sun.azimuth_x, day);
    if let Some(mut mat) = m.sky.get_mut(&stage.sky) {
        mat.data = SKY_HARBOR_SKY_PALETTE.evaluate_uniform(
            &d,
            t,
            win,
            SKY_W,
            SKY_H,
            f.orbit.radii.x,
            f.orbit.radii.y,
            f.orbit.horizon,
        );
    }
    if let Some(mut mat) = m.moons.get_mut(&stage.moon) {
        mat.data.params = vec4(ma, t, day, win);
    }
    let color = Color::srgba(1., 1., 1., sa);
    if m.colors.get(&stage.sun).is_some_and(|s| s.color != color)
        && let Some(mut s) = m.colors.get_mut(&stage.sun)
    {
        s.color = color;
    }
    let phase = |a, b, c, e| blend_phase_color(d.weights, a, b, c, e).to_linear();
    let light = phase(
        [1., 0.84, 0.72],
        [1., 1., 0.98],
        [1., 0.67, 0.49],
        [0.33, 0.43, 0.61],
    );
    let lit = phase(
        [1., 0.91, 0.74],
        [1., 1., 1.],
        [1., 0.75, 0.52],
        [0.53, 0.64, 0.86],
    );
    let shade = phase(
        [0.85, 0.72, 0.71],
        [0.76, 0.859, 0.992],
        [0.8, 0.48, 0.54],
        [0.21, 0.32, 0.53],
    );
    let base = phase(
        [0.52, 0.54, 0.68],
        [0.47, 0.62, 0.81],
        [0.38, 0.32, 0.52],
        [0.066, 0.1, 0.23],
    );
    for (i, h) in stage.clouds.iter().enumerate() {
        let (haze, alpha) = [
            (0.39, 0.95),
            (0.16, 0.99),
            (0.08, 1.),
            (0., 1.),
            (0.05, 0.57),
            (0.18, 0.61),
            (0., 0.43),
            (0.43, mist * 0.92),
        ][i];
        if let Some(mut mat) = m.clouds.get_mut(h) {
            mat.data = SkyCloudUniform {
                lit_top: lit,
                shade_mid: shade,
                underbelly_tint: base,
                params: vec4(t, day, az, win),
                style: vec4((r * 0.9).powi(2), haze, 0., alpha),
            };
        }
    }
    let flame = |i: usize| {
        let wave = (t * 1.16 + 2.56 * i as f32).cos().max(0.);
        (0.11 + 0.27 * (1. - day) + 0.56 * wave * wave + win).min(1.1)
    };
    let params = vec4(az, day, t, win);
    for (i, h) in stage.cloth.iter().enumerate() {
        if let Some(mut mat) = m.cloth.get_mut(h) {
            mat.data.params = params;
            mat.data.style.z = if i == BALLOONS { 1. - day } else { flame(i) };
        }
    }
    let lamp = (1.08 - day + win).min(1.);
    for (i, h) in stage.surfaces.iter().enumerate() {
        if let Some(mut mat) = m.port.get_mut(h) {
            let haze = match i {
                1 => 0.56,
                2 => 0.39,
                _ => 0.,
            };
            mat.data = SkyIslandUniform {
                lit_color: light,
                shade_color: shade,
                accent_color: base,
                lantern_glow: LinearRgba::rgb(1., 0.78, 0.36),
                params,
                style: vec4(
                    i as f32,
                    haze,
                    lamp,
                    if i >= FIRE { flame(i - FIRE) } else { 0. },
                ),
            };
        }
    }
    let (ship, ship_scale) = f.airship(t);
    let flights: [_; BALLOONS] = std::array::from_fn(|i| f.balloon(i, t));
    let s = f.scale;
    for (part, mut tr, mut vis) in &mut parts {
        use Part::*;
        let mut angle = 0.;
        let mut visible = true;
        let (pos, scale) = match *part {
            Fixed => (Vec2::ZERO, Vec2::ONE),
            Sun | Moon => {
                let (p, alpha) = if matches!(part, Sun) {
                    (sun, sa)
                } else {
                    (moon, ma)
                };
                visible = alpha > 0.001;
                (p, Vec2::splat(f.orbit.disc_radius(p) / COASTAL_RADIUS))
            }
            Arch => {
                visible = win > 0.01;
                (vec2(0., -82.), vec2((half * 0.94).max(r + 30.), 429.))
            }
            Cloud(i) => {
                visible = i != 7 || mist > 0.001;
                let (x, y) = [
                    (0., -69.),
                    (0., -131.),
                    (0., -260.),
                    (0., -328.),
                    (-half * 0.8, 134.),
                    (half * 0.8, 180.),
                    (half * 0.55, 258.),
                    (0., -238. + 145. * mist),
                ][i];
                (
                    vec2(x + 51. * (0.074 * t + i as f32 * 1.37).sin(), y),
                    Vec2::ONE,
                )
            }
            Remote(side) => (
                vec2(side * (half - 40. * s), if side < 0. { -70. } else { -9. }),
                Vec2::splat(0.28 * s),
            ),
            Landing(side) => (f.island(side), Vec2::splat(s)),
            Mill => {
                angle = -0.47 * t;
                (f.island(1.) + port::HUB * s, Vec2::splat(s))
            }
            Cascade => (f.island(1.) + vec2(-73., -92.) * s, vec2(58., 178.) * s),
            Beam => {
                let width = 318. * s * (t * 0.62).cos();
                (
                    f.island(-1.) + port::LENS * s + vec2(width * 0.5, 0.),
                    vec2(width, 75. * s),
                )
            }
            Dock(side) => (
                vec2(side * half, -360.),
                Vec2::splat((half / 624.).clamp(0.48, 1.2)),
            ),
            Ship => (ship, Vec2::splat(ship_scale)),
            Screw => (
                ship + aircraft::PROP * ship_scale,
                vec2(1., (t * 19.).cos().abs()) * ship_scale,
            ),
            Balloon(i) => {
                let (p, k) = flights[i];
                angle = 0.038 * (0.72 * t + i as f32).cos();
                (p, Vec2::splat(k))
            }
            Kite => {
                angle = -0.37 + 0.24 * (1.4 * t).sin();
                (
                    f.island(1.)
                        + vec2(-98. + 13. * (0.51 * t).cos(), 114. + 12. * (t * 0.61).sin()) * s,
                    Vec2::splat(s * 0.78),
                )
            }
            Flock => (
                vec2(
                    -half + 157. * s + 21. * (t * 0.14).sin(),
                    -23. + 11. * (t * 0.28).cos(),
                ),
                Vec2::splat(0.71 * s),
            ),
        };
        vis.set_if_neq(if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
        let z = tr.translation.z;
        tr.set_if_neq(Transform {
            translation: pos.extend(z),
            rotation: Quat::from_rotation_z(angle),
            scale: scale.extend(1.),
        });
    }
}
fn feedback(
    mut state: ResMut<Harbor>,
    mut answers: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    for e in answers.read() {
        if e.evaluation.is_correct {
            state.win = 1.;
            state.mist = 0.;
            for s in [-1., 1.] {
                bursts.write(ParticleBurstMessage {
                    origin: vec2(s * state.anchor, -123.),
                    spread: vec2(45., 14.),
                    count: 24,
                    shape: ParticleShape::Star,
                    colors: vec![
                        Color::srgba(1., 0.74, 0.22, 0.98),
                        Color::srgba(1., 1., 0.83, 0.95),
                    ],
                    speed_min: 69.,
                    speed_max: 168.,
                    angle_min_rad: PI * 0.38,
                    angle_max_rad: PI * 0.62,
                    gravity: vec2(0., -54.),
                    lifetime_min: 0.85,
                    lifetime_max: 1.92,
                    start_scale: 0.45,
                    end_scale: 0.96,
                    z_depth: 2.,
                });
            }
        } else {
            state.mist = 1.;
            state.win = 0.;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orbit_and_aircraft_clear_the_dial() {
        crate::orbit::check_clearance(|half, r| {
            let f = Frame::new(half, r);
            for j in 0..72 {
                let t = j as f32 * 0.56;
                let check = |p: Vec2, w: f32, below: f32, above: f32| {
                    assert!(p.x.abs() + w <= half && p.y + above < WORLD_HEIGHT * 0.5);
                    assert!(vec2((p.x.abs() - w).max(0.), p.y - below).length() > r);
                };
                for i in 0..BALLOONS {
                    let (p, s) = f.balloon(i, t);
                    check(p, 74. * s, 39. * s, 158. * s);
                }
                let (p, s) = f.airship(t);
                check(p, 122. * s, 59. * s, 37. * s);
            }
            f.orbit
        });
    }
}
