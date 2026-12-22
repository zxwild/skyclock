mod materials;
mod scenery;
mod wildlife;
use bevy::ecs::system::SystemParam;
pub(crate) use materials::AlpineShaders;
use materials::*;
use std::f32::consts::PI;

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use clock_core::{GameLoopPhase, SceneId, SceneMetadata};
use clock_engine::game_loop::GameLoopState;
use clock_engine::resources::{
    AnswerEvaluatedMessage, ClockDialStyle, ClockHandStyle, ClockTheme, ClockVisualExtras,
    GameClockState, SpawnSceneMessage,
};
use clock_engine::scene_plugin::{ActiveScene, ClockScenePlugin, SceneRoot};
use clock_engine::viewport::{LayoutState, SCENE_2D_LAYER, WORLD_HEIGHT};

use crate::art::Art;
use crate::particles::{ParticleBurstMessage, ParticleShape};
use crate::sky_shader::{DiurnalSkyMaterial, DiurnalSkyPalette, blend_phase_color};

pub const MOUNTAINS_SCENE_ID: &str = "mountains";

const SKY_W: f32 = 2400.0;
const SKY_H: f32 = 1080.0;
const ARC_RX: f32 = 345.0;
const ARC_RY: f32 = 286.0;
const HORIZON_Y: f32 = 28.0;

/// Diurnal WGSL sky palette tailored for the Alpine Mountains world.
pub const MOUNTAINS_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.34, 0.48, 0.78],
    zenith_day: [0.095, 0.45, 0.79],
    zenith_evening: [0.24, 0.16, 0.44],
    zenith_night: [0.03, 0.05, 0.16],
    horizon_morning: [0.98, 0.72, 0.64],
    horizon_day: [0.76, 0.90, 0.98],
    horizon_evening: [0.94, 0.46, 0.36],
    horizon_night: [0.09, 0.14, 0.28],
    sun_glow_morning: [1.0, 0.82, 0.56],
    sun_glow_day: [1.0, 0.95, 0.72],
    sun_glow_evening: [1.0, 0.52, 0.32],
    star_intensity: 1.0,
    heat_shimmer: 0.0,
    cloud_density: 0.0,
};

/// Alpine walnut and brass clock theme paired with the Mountains world.
pub fn mountains_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.38, 0.18, 0.088),
        bezel_metallic: 0.08,
        face_color: Color::srgb(1., 0.963, 0.859),
        inner_ring_color: Color::srgb(0.84, 0.61, 0.28),
        major_tick_color: Color::srgb(0.12, 0.22, 0.20),
        minor_tick_color: Color::srgb(0.44, 0.50, 0.54),
        hour_numeral_color: Color::srgb(0.12, 0.22, 0.20),
        minute_numeral_color: Color::srgb(0.96, 0.97, 0.98),
        hour_hand_color: Color::srgb(0.03, 0.29, 0.20),
        minute_hand_color: Color::srgb(0.06, 0.22, 0.48),
        second_hand_color: Color::srgb(0.88, 0.26, 0.20),
        hour_hand_hint_color: Color::srgb(0.86, 0.30, 0.20),
        minute_hand_hint_color: Color::srgb(0.14, 0.54, 0.66),
        second_hand_hint_color: Color::srgb(0.20, 0.64, 0.34),
        center_cap_color: Color::srgb(0.88, 0.68, 0.26),
        hour_sector_color: Color::srgba(0.94, 0.70, 0.22, 0.34),
        minute_arc_color: Color::srgba(0.18, 0.62, 0.76, 0.40),
        spin_glint_color: Color::srgba(0.90, 0.96, 1.0, 0.82),
    }
}

pub struct MountainsScenePlugin;

impl ClockScenePlugin for MountainsScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(MOUNTAINS_SCENE_ID),
            title_i18n_key: "scene-mountains-title".into(),
            description_i18n_key: "scene-mountains-desc".into(),
            music_profile_id: MOUNTAINS_SCENE_ID.into(),
            accent_rgb: [0.19, 0.57, 0.65],
        }
    }
    fn build_scene(&self, app: &mut App) {
        crate::sampling::install(app);
        app.init_resource::<AlpineState>()
            .init_resource::<Assets<AlpineMaterial>>()
            .add_systems(Update, (spawn, animate).chain().run_if(in_alps))
            .add_systems(
                PostUpdate,
                feedback
                    .run_if(in_alps)
                    .before(crate::particles::ParticleSpawnSet),
            );
    }
}

fn in_alps(scene: Res<ActiveScene>) -> bool {
    scene.current.as_str() == MOUNTAINS_SCENE_ID
}

#[derive(Default, Resource)]
struct AlpineState {
    stage: Option<Stage>,
    glow: f32,
}

#[derive(SystemParam)]
struct Materials<'w> {
    colors: ResMut<'w, Assets<ColorMaterial>>,
    alpine: ResMut<'w, Assets<AlpineMaterial>>,
    sky: ResMut<'w, Assets<DiurnalSkyMaterial>>,
}

#[derive(Component, Clone, Copy)]
struct Piece {
    origin: Vec3,
    motion: Motion,
}

#[derive(Clone, Copy)]
enum Motion {
    Fixed,
    Sun,
    Moon,
    Cloud,
    Panorama,
    Chalet,
    Cliff,
    Tree,
    Water,
    Foam,
    Cable,
    Car,
    Eagle { bird: u8, wing: bool },
    Butterfly,
    Goat(u8),
    Smoke,
    Droplets,
    Marmot,
    Rock,
    Flowers,
}
enum Paint {
    Sky,
    Alpine(Surface),
    Color(Handle<ColorMaterial>),
}
struct Stage {
    pieces: Vec<(Piece, Handle<Mesh>, Paint)>,
    sky: Handle<DiurnalSkyMaterial>,
    alpine: [Handle<AlpineMaterial>; 5],
    ground: Handle<ColorMaterial>,
    lamps: Handle<ColorMaterial>,
    sun: Handle<ColorMaterial>,
    moon: Handle<ColorMaterial>,
    haze: Handle<ColorMaterial>,
    foam: Handle<ColorMaterial>,
}

fn panel(x: f32, y: f32, w: f32, h: f32) -> Mesh {
    let mut a = Art::default();
    a.rect(x, y, w, h, 0xffffff);
    a.mesh()
}

impl Stage {
    fn new(meshes: &mut Assets<Mesh>, mat: &mut Materials) -> Self {
        use Motion::*;
        use Paint::{Alpine, Sky};
        let sky = mat.sky.add(DiurnalSkyMaterial::default());
        let alpine = SURFACES.map(|surface| {
            mat.alpine.add(AlpineMaterial {
                light: default(),
                surface,
            })
        });
        let ground = mat.colors.add(ColorMaterial::from_color(Color::WHITE));
        let mut soft = || {
            mat.colors.add(ColorMaterial {
                alpha_mode: bevy::sprite_render::AlphaMode2d::Blend,
                ..default()
            })
        };
        let (lamps, sun, moon, haze, foam) = (soft(), soft(), soft(), soft(), soft());
        let tint = || Paint::Color(ground.clone());
        let mut pieces = Vec::with_capacity(49);
        let mut push = |mesh: Handle<Mesh>, x, y, z, motion, paint| {
            pieces.push((
                Piece {
                    origin: vec3(x, y, z),
                    motion,
                },
                mesh,
                paint,
            ))
        };
        let mut add = |m| meshes.add(m);
        // Clip the sky below the distant foothills, retaining its original UVs.
        let h = SKY_H / 2. + 40.;
        let mut backdrop = Mesh::from(Rectangle::new(SKY_W, h));
        if let Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) =
            backdrop.attribute_mut(Mesh::ATTRIBUTE_UV_0)
        {
            for v in uv {
                v[1] *= h / SKY_H;
            }
        }
        push(add(backdrop), 0., SKY_H / 2. - h / 2., -10., Fixed, Sky);
        push(
            add(scenery::sky_disc(false)),
            0.,
            0.,
            -9.9,
            Sun,
            Paint::Color(sun.clone()),
        );
        push(
            add(scenery::sky_disc(true)),
            0.,
            0.,
            -9.8,
            Moon,
            Paint::Color(moon.clone()),
        );
        let cloud = add(scenery::cloud());
        for (x, y) in [(-591., 189.), (-293., 264.), (285., 161.), (653., 246.)] {
            push(cloud.clone(), x, y, -9.5, Cloud, Paint::Color(haze.clone()));
        }
        push(
            add(scenery::peaks()),
            0.,
            0.,
            -9.,
            Panorama,
            Alpine(Surface::Rock),
        );
        push(
            add(panel(-1180., -42., 2360., 84.)),
            0.,
            4.,
            -8.95,
            Fixed,
            Alpine(Surface::Mist),
        );
        push(
            add(scenery::forest()),
            0.,
            0.,
            -8.8,
            Panorama,
            Alpine(Surface::Forest),
        );
        push(
            add(panel(-1180., -400., 2360., 270.)),
            0.,
            0.,
            -8.5,
            Panorama,
            Alpine(Surface::Lake),
        );
        push(
            add(panel(-1180., -42., 2360., 84.)),
            0.,
            -131.,
            -8.4,
            Fixed,
            Alpine(Surface::Mist),
        );
        push(add(scenery::ledge(false)), 0., 0., -8., Cliff, tint());
        push(
            add(scenery::ledge(true)),
            0.,
            0.,
            -7.9,
            Cliff,
            Paint::Color(lamps.clone()),
        );
        push(
            add(panel(-27., 0., 54., 157.)),
            0.,
            0.,
            -7.6,
            Water,
            Alpine(Surface::Falls),
        );
        push(
            add(scenery::foam()),
            0.,
            0.,
            -7.4,
            Foam,
            Paint::Color(foam.clone()),
        );
        push(
            add(scenery::meadow()),
            0.,
            0.,
            -7.,
            Panorama,
            Alpine(Surface::Forest),
        );
        let trees = add(scenery::grove());
        for (x, y) in [(-1., -248.), (1., -263.)] {
            push(trees.clone(), x, y, -6.8, Tree, Alpine(Surface::Forest));
        }
        push(add(scenery::chalet(false)), 0., 0., -6.4, Chalet, tint());
        push(
            add(scenery::chalet(true)),
            0.,
            0.,
            -6.3,
            Chalet,
            Paint::Color(lamps.clone()),
        );
        let flowers = add(scenery::wildflowers());
        for s in [-1., 1.] {
            push(flowers.clone(), s, -351., -1.8, Flowers, tint());
        }
        push(add(wildlife::cable()), 0., 0., -5., Cable, tint());
        push(add(wildlife::gondola()), 0., 0., -4.9, Car, tint());
        for wing in [false, true] {
            let eagle = add(wildlife::eagle(wing));
            for bird in [0, 1] {
                push(
                    eagle.clone(),
                    0.,
                    0.,
                    if wing { -4.3 } else { -4.4 },
                    Eagle { bird, wing },
                    tint(),
                );
            }
        }
        let fly = add(wildlife::butterfly());
        for seed in [1., 3., 6., 9.] {
            push(fly.clone(), seed, 0., -1., Butterfly, tint());
        }
        // Recycle the same soft puffs and splashes. Only feedback emits particles.
        let mut puff = Art::default();
        puff.disc(Vec2::ZERO, vec2(14., 11.), 0xfff3e3, 0.48, 0.);
        let puff = add(puff.mesh());
        let mut drops = Art::default();
        for j in 0..9 {
            let x = j as f32 - 4.;
            drops.oval(x * 5., -(x * x) * 0.92, 1.4, 1.8, 0xd9ffff);
        }
        let drops = add(drops.mesh());
        for i in 0..5 {
            push(
                puff.clone(),
                i as f32 * 0.2,
                0.,
                -6.1,
                Smoke,
                Paint::Color(haze.clone()),
            );
            if i < 3 {
                push(
                    drops.clone(),
                    i as f32 / 3.,
                    0.,
                    -7.2,
                    Droplets,
                    Paint::Color(foam.clone()),
                );
            }
        }
        let leg = add(wildlife::chamois(2));
        for index in 0..4 {
            push(leg.clone(), 0., 0., -3.5, Goat(2 + index), tint());
        }
        for part in [0, 1] {
            push(
                add(wildlife::chamois(part)),
                0.,
                0.,
                -3.4 + 0.05 * part as f32,
                Goat(part),
                tint(),
            );
        }
        push(add(wildlife::marmot(false)), 0., 0., -2.5, Marmot, tint());
        push(add(wildlife::marmot(true)), 0., 0., -2.4, Rock, tint());
        Self {
            pieces,
            sky,
            alpine,
            ground,
            lamps,
            sun,
            moon,
            haze,
            foam,
        }
    }
}

fn spawn(
    mut commands: Commands,
    mut events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mat: Materials,
    mut state: ResMut<AlpineState>,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
) {
    if !events.read().any(|e| e.0.as_str() == MOUNTAINS_SCENE_ID) {
        return;
    }
    *theme = mountains_clock_theme();
    *extras = ClockVisualExtras {
        hand_style: ClockHandStyle::Alpine,
        dial_style: ClockDialStyle::AlpineWalnut,
        night_face_backlight: LinearRgba::rgb(0.33, 0.29, 0.21),
        ..default()
    };
    state.glow = 0.;
    let stage = state
        .stage
        .get_or_insert_with(|| Stage::new(&mut meshes, &mut mat));
    for (piece, mesh, paint) in &stage.pieces {
        let mut e = commands.spawn((
            SceneRoot,
            *piece,
            Mesh2d(mesh.clone()),
            Transform::from_translation(piece.origin),
            RenderLayers::layer(SCENE_2D_LAYER),
        ));
        match paint {
            Paint::Sky => e.insert(MeshMaterial2d(stage.sky.clone())),
            Paint::Alpine(surface) => {
                e.insert(MeshMaterial2d(stage.alpine[*surface as usize].clone()))
            }
            Paint::Color(c) => e.insert(MeshMaterial2d(c.clone())),
        };
    }
}

/// World-space anchors shared by the architecture, wildlife and particle emitters.
struct Framing {
    half: f32,
    zoom: f32,
    scale: f32,
    house: Vec2,
    cliff: Vec2,
    water: Vec2,
    cable_lift: f32,
}
impl Framing {
    fn new(layout: &LayoutState) -> Self {
        let v = layout.frame.scene_viewport;
        let half = WORLD_HEIGHT * 0.5 * v.width / v.height.max(1.);
        let radius = layout.clock_world_scale * 289.;
        // The inner eave travels (109 + 85, 63 + 75) from the corner
        // anchor. Bound that distance even at the 120% clock setting.
        let eave_limit = (vec2(half, 282.).length() - radius - 4.) / 239.;
        let scale = (0.48 + (half - radius) * 0.00185)
            .min(eave_limit)
            .min(half / 480.)
            .clamp(0.35, 1.);
        let x = (half - 109. * scale).min(502. + (half - 640.).max(0.) * 0.25);
        let house = vec2(-x, -219. - 63. * (1. - scale));
        let cliff = vec2(x, -151.);
        Self {
            half,
            zoom: (half / 640.).clamp(0.375, 1.35),
            scale,
            house,
            cliff,
            water: cliff + vec2(45. * scale, 0.),
            cable_lift: (1. - scale) * 83. + (radius - 305.).max(0.) * 0.55,
        }
    }
    fn car(&self, t: f32) -> Vec2 {
        // Shorten the uphill run as the cable approaches the top edge.
        let start = 0.436 + (self.cable_lift - 46.).max(0.) * 0.007;
        let u = start + (0.902 - start) * (0.5 + 0.5 * (t * 0.185).sin());
        vec2(self.half * u, wildlife::cable_y(u) + self.cable_lift)
    }
}

fn animate(
    clock: Res<GameClockState>,
    layout: Res<LayoutState>,
    time: Res<Time>,
    state: Res<AlpineState>,
    mut mat: Materials,
    mut pieces: Query<(&Piece, &mut Transform, &mut Visibility)>,
) {
    let Some(stage) = &state.stage else { return };
    let t = time.elapsed_secs();
    let d = &clock.diurnal;
    let w = d.weights;
    let day = d.daylight_factor;
    let glow = state.glow;
    let tint = blend_phase_color(
        w,
        [1., 0.87, 0.79],
        [1., 1., 1.],
        [1., 0.70, 0.65],
        [0.32, 0.48, 0.73],
    );
    let sky =
        MOUNTAINS_SKY_PALETTE.evaluate_uniform(d, t, glow, SKY_W, SKY_H, ARC_RX, ARC_RY, HORIZON_Y);
    if let Some(mut m) = mat.sky.get_mut(&stage.sky) {
        m.data = sky;
    }
    for handle in &stage.alpine {
        if let Some(mut m) = mat.alpine.get_mut(handle) {
            m.light = Light {
                tint: tint.to_linear(),
                sky: sky.horizon_color,
                sun: vec4(t, day, d.sun.azimuth_x, glow),
                air: vec4(
                    d.moon.azimuth_x,
                    w.morning,
                    w.evening,
                    m.surface as usize as f32,
                ),
            };
        }
    }
    let fade = |v: f32| Color::srgba(1., 1., 1., v.clamp(0., 1.));
    for (handle, c) in [
        (&stage.ground, tint),
        (&stage.sun, fade((d.sun.elevation + 0.14) / 0.24)),
        (&stage.moon, fade((d.moon.elevation + 0.14) / 0.24)),
        (&stage.haze, tint.with_alpha(0.87)),
        (&stage.foam, tint.with_alpha(0.92)),
        (&stage.lamps, fade((1. - day) * 1.26 + glow * 0.53)),
    ] {
        if mat.colors.get(handle).is_some_and(|m| m.color != c)
            && let Some(mut m) = mat.colors.get_mut(handle)
        {
            m.color = c;
        }
    }
    let frame = Framing::new(&layout);
    let s = frame.scale;
    let half = frame.half;
    for (piece, mut tr, mut visibility) in &mut pieces {
        use Motion::*;
        let mut p = piece.origin.truncate();
        let mut scale = Vec2::ONE;
        let mut angle = 0.;
        let mut show = true;
        match piece.motion {
            Fixed => {}
            Sun | Moon => {
                let body = if matches!(piece.motion, Sun) {
                    d.sun
                } else {
                    d.moon
                };
                p = vec2(body.azimuth_x * ARC_RX, HORIZON_Y + body.elevation * ARC_RY);
                show = body.elevation > -0.14;
            }
            Cloud => {
                p.x = p.x * frame.zoom + 56. * (t * 0.093 + p.y).sin();
                scale = vec2(0.93, 0.83);
            }
            Panorama => scale.x = frame.zoom,
            Chalet => {
                p = frame.house;
                scale = Vec2::splat(s);
            }
            Cliff => {
                p = frame.cliff;
                scale = Vec2::splat(s);
            }
            Water | Foam => {
                p = frame.water;
                scale = Vec2::splat(s);
                if matches!(piece.motion, Foam) {
                    scale.y *= 1. + 0.13 * (t * 5.).sin();
                }
            }
            Tree => {
                p.x *= half - 27. * s;
                scale = Vec2::splat(s);
                angle = 0.026 * (t * 1.3 + p.x.signum()).sin();
            }
            Flowers => {
                scale = vec2(-p.x * (0.34 + 0.66 * s), 0.48 + 0.52 * s);
                p.x *= half;
                angle = 0.011 * (t * 2.).sin();
            }
            Cable => {
                p.y += frame.cable_lift;
                scale.x = half / 640.;
            }
            Car => {
                p = frame.car(t);
                scale = Vec2::splat(0.46 + 0.54 * s);
                angle = 0.042 * (t * 1.05).sin();
            }
            Eagle { bird, wing } => {
                let u = t * 0.238 + bird as f32 * 3.1;
                let turn = u.cos();
                p = if bird == 0 {
                    vec2(-half * (0.67 + 0.21 * u.sin()), 253. + turn * 33.)
                } else {
                    // Follow the upper edge of the cable corridor on narrow screens.
                    vec2(
                        half * (0.82 + 0.08 * u.sin()),
                        293. + turn * 12. + 0.45 * frame.cable_lift,
                    )
                };
                p.y += glow * 19. * (t * 3.).sin();
                let size = (0.71 + 0.21 * turn) * (0.58 + 0.42 * s);
                scale = vec2(size, size);
                if wing {
                    scale.y *= 0.82 + 0.31 * (t * 7.).sin() * turn.max(0.).powi(4);
                }
                angle = 0.21 * u.sin() + 0.39 * glow * (t * 3.).cos();
                show = day > 0.12 || glow > 0.05;
            }
            Butterfly => {
                let b = p.x;
                p = vec2(
                    b.cos().signum() * (half - s * (118. + 83. * (b + t * 0.60).sin())),
                    -300. + 17. * (b * 2. + t * 1.4).sin(),
                );
                scale = vec2(s * (0.29 + 0.71 * (b + 9. * t).cos().abs()), s);
                angle = 0.29 * (t * 3. + b).cos();
                show = day > 0.29;
            }
            Smoke => {
                let u = (t * 0.34 + p.x).fract();
                p = frame.house
                    + (scenery::CHIMNEY
                        + vec2(30. * u + 7. * u * (t * 2. + u * 5.).sin(), 69. * u))
                        * s;
                scale = Vec2::splat(s * (0.22 + u * 1.6) * (1. - u.powi(5)));
            }
            Droplets => {
                let u = (t * 1.6 + p.x).fract();
                p = frame.water + vec2(3. * u, 5. + u * (1. - u) * 86.) * s;
                scale = vec2(0.33 + u, 1. - u) * s;
            }
            Goat(part) => {
                let u = 0.37 * t;
                let walk = u.cos();
                let dir = if walk >= 0. { 1. } else { -1. };
                let gait = (t * 4.5).sin() * walk.abs();
                let size = 0.68 + s * 0.54;
                p = vec2(
                    frame.cliff.x + s * (-39. + 81. * u.sin()),
                    -273. + gait.abs() * 2.,
                );
                scale = vec2(dir * size, size);
                if part == 1 {
                    p += scale * vec2(16., 12.);
                    angle = dir * (0.1 - 0.85 * u.sin().powi(12));
                } else if part >= 2 {
                    let front = part < 4;
                    let phase = if part == 2 || part == 5 { 1. } else { -1. };
                    p += scale * vec2(if front { 10. } else { -11. }, -3.);
                    p.x += phase * 2.;
                    angle = phase * gait * 0.54;
                }
            }
            Rock | Marmot => {
                p = vec2(frame.house.x + 49. * s, -312.);
                if matches!(piece.motion, Marmot) {
                    p.y -= 25. * (0.6 * t).sin().max(0.).powi(3).max((1. - day * 5.).max(0.));
                    angle = 0.08 * (t * 1.96).sin();
                }
            }
        }
        visibility.set_if_neq(if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        tr.set_if_neq(
            Transform::from_translation(p.extend(piece.origin.z))
                .with_scale(scale.extend(1.))
                .with_rotation(Quat::from_rotation_z(angle)),
        );
    }
}

fn feedback(
    phase: Res<GameLoopState>,
    layout: Res<LayoutState>,
    time: Res<Time>,
    mut state: ResMut<AlpineState>,
    mut answers: MessageReader<AnswerEvaluatedMessage>,
    mut particles: MessageWriter<ParticleBurstMessage>,
) {
    let target = if phase.phase == GameLoopPhase::Celebrating {
        1.
    } else {
        0.
    };
    state.glow += (target - state.glow) * (time.delta_secs() * 4.).min(1.);
    let frame = Framing::new(&layout);
    for answer in answers.read() {
        let win = answer.evaluation.is_correct;
        for side in [-1., 1.] {
            particles.write(ParticleBurstMessage {
                origin: vec2(side * frame.half * 0.72, if win { -188. } else { 221. }),
                spread: vec2(60., 23.),
                count: if win { 21 } else { 6 },
                shape: if win && side < 0. {
                    ParticleShape::Diamond
                } else {
                    ParticleShape::Star
                },
                colors: if win {
                    vec![
                        Color::WHITE,
                        Color::srgb(1., 0.85, 0.31),
                        Color::srgb(0.78, 0.93, 1.),
                    ]
                } else {
                    vec![Color::srgba(0.91, 0.97, 1., 0.83)]
                },
                speed_min: if win { 105. } else { 19. },
                speed_max: if win { 310. } else { 54. },
                angle_min_rad: if win { PI * 0.23 } else { -PI * 0.67 },
                angle_max_rad: if win { PI * 0.77 } else { -PI * 0.33 },
                gravity: if win { vec2(0., -155.) } else { vec2(6., -28.) },
                lifetime_min: 1.1,
                lifetime_max: 1.9,
                start_scale: 0.85,
                end_scale: 0.16,
                z_depth: 1.5,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clock_core::{FrameLayout, GameConfig};
    use clock_engine::viewport::{compute_clock_world_scale, compute_effective_clock_scale};

    #[test]
    fn chalet_falls_and_cabin_stay_in_the_viewport_during_slides() {
        let mut cfg = GameConfig::default().layout;
        for (width, height, dpi) in [
            (800., 600., 1.),
            (1280., 720., 1.),
            (2880., 1620., 2.),
            (1920., 1080., 1.),
            (3440., 1440., 1.),
        ] {
            let (w, h) = (width / dpi, height / dpi);
            for panel in (20..=50).step_by(5) {
                cfg.answer_panel_width_percent = panel;
                for pct in [50, 100, 120] {
                    cfg.answer_clock_scale_percent = pct;
                    let base = compute_clock_world_scale(w, h, &cfg);
                    let mut layout = LayoutState::initial(&cfg);
                    for step in 0..=20 {
                        let reveal = step as f32 / 20.;
                        layout.frame = FrameLayout::compute(w, h, reveal, &cfg);
                        layout.clock_world_scale =
                            compute_effective_clock_scale(base, reveal, &cfg);
                        let f = Framing::new(&layout);
                        let radius = layout.clock_world_scale * 289.;
                        assert!(f.house.x.abs() + 85. * f.scale < f.half);
                        assert!(f.water.x + 27. * f.scale < f.half);
                        for point in [vec2(85., 75.), vec2(0., 124.)] {
                            assert!((f.house + point * f.scale).length() > radius);
                        }
                        let size = 0.46 + 0.54 * f.scale;
                        for i in 0..=48 {
                            let p = f.car((i as f32 / 48. - 0.5) * PI / 0.185);
                            assert!(p.x + 27. * size < f.half && p.y + 6. < WORLD_HEIGHT * 0.5);
                            assert!((p - vec2(27., 54.) * size).length() > radius);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn alpine_surfaces_validate() {
        use naga::valid::{Capabilities, ValidationFlags, Validator};
        let module = naga::front::wgsl::parse_str(include_str!("mountains/alpine.wgsl")).unwrap();
        Validator::new(ValidationFlags::all(), Capabilities::empty())
            .validate(&module)
            .unwrap();
        assert!(
            module
                .entry_points
                .iter()
                .any(|e| e.name == "fragment" && e.stage == naga::ShaderStage::Fragment)
        );
    }
}
