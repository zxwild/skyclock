mod animals;
mod art;
mod landscape;

use std::f32::consts::{PI, TAU};

use crate::maya_shaders::*;
use art::Art;
use bevy::anti_alias::fxaa::Fxaa;
use bevy::camera::visibility::RenderLayers;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::sprite_render::AlphaMode2d;
use clock_core::{GameLoopPhase, SceneId, SceneMetadata};
use clock_engine::game_loop::GameLoopState;
use clock_engine::resources::{
    AnswerEvaluatedMessage, ClockDialStyle, ClockHandStyle, ClockTheme, ClockVisualExtras,
    GameClockState, SpawnSceneMessage,
};
use clock_engine::scene_plugin::{ActiveScene, ClockScenePlugin, SceneRoot};
use clock_engine::viewport::{
    Clock3dCamera, LayoutState, SCENE_2D_LAYER, Scene2dCamera, UiOverlayCamera, WORLD_HEIGHT,
};

use crate::particles::{ParticleBurstMessage, ParticleShape};
use crate::sky_shader::{DiurnalSkyMaterial, DiurnalSkyPalette, blend_phase_color};
use crate::svg_geometry::build_horizon_ribbon_mesh;

pub const MAYA_JUNGLE_SCENE_ID: &str = "maya_jungle";

const SKY_W: f32 = 2400.0;
const SKY_H: f32 = 1080.0;
const ARC_RX: f32 = 345.0;
const ARC_RY: f32 = 286.0;
const HORIZON_Y: f32 = 28.0;

/// Diurnal WGSL sky palette tailored for the Mayan Jungle rainforest world.
pub const MAYA_JUNGLE_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.24, 0.56, 0.68],
    zenith_day: [0.10, 0.54, 0.76],
    zenith_evening: [0.26, 0.16, 0.44],
    zenith_night: [0.03, 0.08, 0.16],
    horizon_morning: [0.96, 0.78, 0.44],
    horizon_day: [0.66, 0.90, 0.78],
    horizon_evening: [0.96, 0.44, 0.34],
    horizon_night: [0.07, 0.17, 0.24],
    sun_glow_morning: [1.0, 0.84, 0.42],
    sun_glow_day: [1.0, 0.95, 0.66],
    sun_glow_evening: [1.0, 0.48, 0.28],
    star_intensity: 0.95,
    heat_shimmer: 0.0,
    // Local drifting mist supplies the haze, avoiding two full-screen cloud noise passes.
    cloud_density: 0.0,
};

/// Carved jade & temple-gold clock theme paired with the Mayan Jungle world.
pub fn maya_jungle_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.05, 0.41, 0.33),
        bezel_metallic: 0.28,
        face_color: Color::srgb(0.98, 0.96, 0.89),
        inner_ring_color: Color::srgb(0.84, 0.78, 0.56),
        major_tick_color: Color::srgb(0.12, 0.24, 0.22),
        minor_tick_color: Color::srgb(0.42, 0.50, 0.44),
        hour_numeral_color: Color::srgb(0.12, 0.24, 0.22),
        minute_numeral_color: Color::srgb(1.0, 0.97, 0.75),
        hour_hand_color: Color::srgb(0.025, 0.30, 0.19),
        minute_hand_color: Color::srgb(0.0, 0.49, 0.55),
        second_hand_color: Color::srgb(0.90, 0.30, 0.18),
        hour_hand_hint_color: Color::srgb(0.86, 0.34, 0.16),
        minute_hand_hint_color: Color::srgb(0.10, 0.56, 0.50),
        second_hand_hint_color: Color::srgb(0.84, 0.62, 0.12),
        center_cap_color: Color::srgb(0.94, 0.74, 0.22),
        hour_sector_color: Color::srgba(0.96, 0.74, 0.20, 0.34),
        minute_arc_color: Color::srgba(0.14, 0.64, 0.52, 0.38),
        spin_glint_color: Color::srgba(0.98, 0.92, 0.46, 0.80),
    }
}

/// Scene 3: Mayan Jungle plugin with stepped temple pyramid, swaying vines, parrots & fireflies.
pub struct MayaJungleScenePlugin;

impl ClockScenePlugin for MayaJungleScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(MAYA_JUNGLE_SCENE_ID),
            title_i18n_key: "scene-maya_jungle-title".to_string(),
            description_i18n_key: "scene-maya_jungle-desc".to_string(),
            music_profile_id: "maya_jungle".to_string(),
            accent_rgb: [0.18, 0.62, 0.44],
        }
    }

    fn build_scene(&self, app: &mut App) {
        app.init_resource::<Assets<MayaTempleMaterial>>()
            .init_resource::<Assets<MayaWaterMaterial>>()
            .init_resource::<Assets<MayaWaterfallMaterial>>()
            .init_resource::<Assets<MayaMistMaterial>>()
            .init_resource::<Assets<MayaFoliageMaterial>>()
            .init_resource::<MayaState>()
            .add_systems(
                Update,
                (spawn_maya_scene, animate_maya).chain().run_if(in_jungle),
            )
            .add_systems(
                PostUpdate,
                update_jungle_sampling.run_if(on_message::<SpawnSceneMessage>),
            )
            .add_systems(
                PostUpdate,
                emit_feedback
                    .run_if(in_jungle)
                    .before(crate::particles::ParticleSpawnSet),
            );
    }
}

fn in_jungle(active: Res<ActiveScene>) -> bool {
    active.current.as_str() == MAYA_JUNGLE_SCENE_ID
}

#[derive(Component)]
struct JungleSampling {
    previous: Msaa,
    added_fxaa: bool,
}

type GameCamera = Or<(
    With<Scene2dCamera>,
    With<Clock3dCamera>,
    With<UiOverlayCamera>,
)>;

/// The three game cameras share the target and must agree on the sample count.
/// Filter the composed scenery and dial once, before drawing the sharp UI.
/// Restore the original settings under the curtain when leaving the jungle.
fn update_jungle_sampling(
    mut commands: Commands,
    active: Res<ActiveScene>,
    mut cameras: Query<
        (
            Entity,
            &mut Msaa,
            Has<Clock3dCamera>,
            Has<Fxaa>,
            Option<&JungleSampling>,
        ),
        GameCamera,
    >,
) {
    let jungle = in_jungle(active);
    for (entity, mut msaa, dial, fxaa, saved) in &mut cameras {
        if jungle && saved.is_none() {
            let added_fxaa = dial && !fxaa;
            commands.entity(entity).insert(JungleSampling {
                previous: *msaa,
                added_fxaa,
            });
            *msaa = Msaa::Off;
            if added_fxaa {
                commands.entity(entity).insert(Fxaa::default());
            }
        } else if !jungle && let Some(saved) = saved {
            *msaa = saved.previous;
            commands.entity(entity).remove::<JungleSampling>();
            if saved.added_fxaa {
                commands.entity(entity).remove::<Fxaa>();
            }
        }
    }
}

#[derive(SystemParam)]
struct Materials<'w> {
    sky: ResMut<'w, Assets<DiurnalSkyMaterial>>,
    color: ResMut<'w, Assets<ColorMaterial>>,
    temple: ResMut<'w, Assets<MayaTempleMaterial>>,
    lagoon: ResMut<'w, Assets<MayaWaterMaterial>>,
    falls: ResMut<'w, Assets<MayaWaterfallMaterial>>,
    mist: ResMut<'w, Assets<MayaMistMaterial>>,
    leaves: ResMut<'w, Assets<MayaFoliageMaterial>>,
}

#[derive(Resource, Default)]
struct MayaState {
    cache: Option<Stage>,
    celebration: f32,
    fireflies: f32,
    petals: f32,
}

#[derive(Clone, Copy)]
enum Motion {
    Still,
    Temple,
    Sun,
    Moon,
    Rays,
    Flame(f32),
    Halo,
    Vine,
    Branch,
    Leaves,
    Monkey,
    Toucan,
    Frog,
    Macaw { bird: usize, wing: bool },
    Morpho(f32),
}

#[derive(Component, Clone, Copy)]
struct Piece {
    origin: Vec3,
    bank: f32,
    motion: Motion,
}

enum Surface {
    Sky,
    Temple,
    Mist,
    Lagoon,
    Falls,
    Leaves,
    Color(Handle<ColorMaterial>),
}

/// Holds strong handles across scene changes. Only the small list of render entities
/// is respawned when the curtain closes, never the procedural geometry or materials.
struct Stage {
    parts: Vec<(Piece, Handle<Mesh>, Surface)>,
    sky: Handle<DiurnalSkyMaterial>,
    temple: Handle<MayaTempleMaterial>,
    lagoon: Handle<MayaWaterMaterial>,
    falls: Handle<MayaWaterfallMaterial>,
    mist: Handle<MayaMistMaterial>,
    leaves: Handle<MayaFoliageMaterial>,
    tint: Handle<ColorMaterial>,
    spray: Handle<ColorMaterial>,
    sun: Handle<ColorMaterial>,
    moon: Handle<ColorMaterial>,
    rays: Handle<ColorMaterial>,
    fire: Handle<ColorMaterial>,
    halo: Handle<ColorMaterial>,
    birds: Handle<ColorMaterial>,
}

fn sun() -> Mesh {
    let mut a = Art::default();
    a.disc(Vec2::ZERO, Vec2::splat(92.), 0xffcf57, 0.82, 0.);
    for j in 0..12 {
        let d = Vec2::from_angle(j as f32 * TAU / 12.);
        let p = d * 41.;
        a.poly(
            &[
                (p - d.perp() * 7.).into(),
                (d * 56.).into(),
                (p + d.perp() * 7.).into(),
            ],
            0xffd062,
        );
    }
    a.oval(0., 0., 39., 39., 0xffe480);
    a.oval(0., 0., 34., 34., 0xfff6c5);
    a.mesh()
}

fn moon() -> Mesh {
    let mut a = Art::default();
    a.disc(Vec2::ZERO, Vec2::splat(71.), 0x9de6ff, 0.55, 0.);
    for i in 0..24 {
        let points = |j: i32| {
            let t = j as f32 / 24.;
            let angle = (t - 0.5) * 3.84;
            let outer = vec2(-angle.cos(), angle.sin()) * 36.;
            let inner = vec2(12. - 23. * (4. * t * (1. - t)), outer.y);
            (outer, inner)
        };
        let (p, q) = points(i);
        let (r, s) = points(i + 1);
        a.poly(&[p.into(), q.into(), s.into(), r.into()], 0xffffe0);
    }
    a.mesh()
}

impl Stage {
    fn new(meshes: &mut Assets<Mesh>, mats: &mut Materials) -> Self {
        use Motion::*;
        let mut paint = || {
            mats.color.add(ColorMaterial {
                alpha_mode: AlphaMode2d::Blend,
                ..default()
            })
        };
        let spray = paint();
        let sun_mat = paint();
        let moon_mat = paint();
        let rays = paint();
        let fire = paint();
        let halo = paint();
        let birds = paint();
        // Opaque batches write depth, so the renderer can reject hidden scenery
        // before running the fragment shader. Only the soft effects need blending.
        let tint = mats.color.add(ColorMaterial::from_color(Color::WHITE));
        let mut parts = Vec::with_capacity(48);
        let mut add = |mesh: Mesh, origin: Vec3, bank: f32, motion: Motion, surface: Surface| {
            parts.push((
                Piece {
                    origin,
                    bank,
                    motion,
                },
                meshes.add(mesh),
                surface,
            ));
        };
        let lit = || Surface::Color(tint.clone());
        let rect = |w, h| Mesh::from(Rectangle::new(w, h));
        // The first ridge covers everything below y = -40. Keep the original
        // sky UVs so the sun, stars and horizon stay on their celestial paths.
        let height = SKY_H * 0.5 + 60.;
        let mut sky = rect(SKY_W, height);
        if let Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) =
            sky.attribute_mut(Mesh::ATTRIBUTE_UV_0)
        {
            for [_, v] in uv {
                *v *= height / SKY_H;
            }
        }
        add(
            sky,
            vec3(0., (SKY_H - height) * 0.5, -10.),
            0.,
            Still,
            Surface::Sky,
        );
        add(
            sun(),
            vec3(0., 0., -9.),
            0.,
            Sun,
            Surface::Color(sun_mat.clone()),
        );
        add(
            moon(),
            vec3(0., 0., -8.9),
            0.,
            Moon,
            Surface::Color(moon_mat.clone()),
        );
        add(landscape::hills(), vec3(0., 0., -8.), 0., Still, lit());
        add(
            rect(1920., 209.),
            vec3(0., -23., -7.8),
            0.,
            Still,
            Surface::Mist,
        );
        for s in [-1., 1.] {
            add(landscape::ceiba(s), vec3(0., 0., -7.4), s, Still, lit());
            let mut a = Art::default();
            for (x, w) in [(-74., 87.), (-12., 22.), (13., 44.)] {
                a.shaft(vec2(x, 382.), vec2(x + s * 207., -185.), w);
            }
            add(
                a.mesh(),
                vec3(0., 0., -7.2),
                s,
                Rays,
                Surface::Color(rays.clone()),
            );
        }
        add(
            landscape::temple(),
            vec3(0., -248., -6.9),
            -1.,
            Temple,
            Surface::Temple,
        );
        add(landscape::ruins(), vec3(0., -244., -6.8), 1., Still, lit());
        let water = build_horizon_ribbon_mesh(816., -395., 56, |u| {
            -237. + 9. * (u * 18.).sin() + 4. * (u * 38.).cos()
        });
        add(water, vec3(-220., 0., -6.5), 1., Still, Surface::Lagoon);
        add(
            rect(103., 161.),
            vec3(0., -183.5, -6.3),
            1.,
            Still,
            Surface::Falls,
        );
        let mut foam = Art::default();
        for i in 0..19 {
            let x = i as f32 * 5. - 45.;
            let y = (i as f32 * 2.3).sin() * 4.;
            foam.disc(vec2(x, y), vec2(15., 9. + y), 0xe0fff7, 0.96, 0.);
            foam.oval(x, 9. + (i as f32 * 4.14).sin() * 8., 1.4, 2.1, 0xd8ffff);
        }
        add(
            foam.mesh(),
            vec3(0., -262., -6.2),
            1.,
            Still,
            Surface::Color(spray.clone()),
        );
        add(
            rect(186., 68.),
            vec3(0., -251., -6.1),
            1.,
            Still,
            Surface::Mist,
        );

        for s in [-1., 1.] {
            let mut a = Art::default();
            a.disc(vec2(0., 11.), vec2(39., 43.), 0xff9919, 0.91, 0.);
            a.arc(
                Vec2::ZERO,
                vec2(-9., 7.),
                vec2(3., 24.),
                (13., 0.3),
                0xff7719,
            );
            a.arc(
                Vec2::ZERO,
                vec2(6., 7.),
                vec2(0., 16.),
                (10., 0.4),
                0xfff5a0,
            );
            add(
                a.mesh(),
                vec3(s * 49., -33., -6.),
                -1.,
                Flame(s),
                Surface::Color(fire.clone()),
            );
            add(landscape::bank(s), vec3(0., 0., -5.8), s, Still, lit());
            add(landscape::vine(s), vec3(0., 383., -5.7), s, Vine, lit());
            add(
                landscape::grove(s),
                vec3(0., 373., -3.5),
                s,
                Branch,
                Surface::Leaves,
            );
            add(
                landscape::leaves(s),
                vec3(0., -362., -3.2),
                s,
                Leaves,
                Surface::Leaves,
            );
            add(
                landscape::flowers(s),
                vec3(0., -344., -3.1),
                s,
                Leaves,
                lit(),
            );
        }
        let mut glow = Art::default();
        glow.disc(Vec2::ZERO, Vec2::splat(104.), 0xffce3d, 0.9, 0.);
        add(
            glow.mesh(),
            vec3(0., 9., -5.9),
            -1.,
            Halo,
            Surface::Color(halo.clone()),
        );

        add(
            animals::toucan(false),
            vec3(-25., 202., -5.2),
            1.,
            Still,
            lit(),
        );
        add(
            animals::toucan(true),
            vec3(-25., 202., -5.1),
            1.,
            Toucan,
            lit(),
        );
        add(animals::monkey(), vec3(39., 343., -5.), -1., Monkey, lit());
        add(animals::frog(), vec3(-145., -277., -3.05), 1., Frog, lit());
        add(animals::frog(), vec3(58., -271., -3.04), 1., Frog, lit());
        for bird in 0..2 {
            for wing in [false, true] {
                let z = if wing { -4.1 } else { -4.2 };
                add(
                    animals::macaw(wing, bird == 0),
                    vec3(0., 0., z),
                    0.,
                    Macaw { bird, wing },
                    Surface::Color(birds.clone()),
                );
            }
        }
        for (i, x) in [-56., 69., -78.].into_iter().enumerate() {
            let s = if i == 0 { -1. } else { 1. };
            add(
                animals::morpho(),
                vec3(x, -159. + i as f32 * 84., -2.9),
                s,
                Morpho(i as f32 * 2.3),
                Surface::Color(birds.clone()),
            );
        }
        Self {
            parts,
            tint,
            spray,
            sun: sun_mat,
            moon: moon_mat,
            rays,
            fire,
            halo,
            birds,
            sky: mats.sky.add(DiurnalSkyMaterial::default()),
            temple: mats.temple.add(MayaTempleMaterial::default()),
            lagoon: mats.lagoon.add(MayaWaterMaterial::default()),
            falls: mats.falls.add(MayaWaterfallMaterial::default()),
            mist: mats.mist.add(MayaMistMaterial::default()),
            leaves: mats.leaves.add(MayaFoliageMaterial::default()),
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_maya_scene(
    mut commands: Commands,
    mut events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: Materials,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
    mut state: ResMut<MayaState>,
) {
    if !events
        .read()
        .any(|ev| ev.0.as_str() == MAYA_JUNGLE_SCENE_ID)
    {
        return;
    }
    *theme = maya_jungle_clock_theme();
    *extras = ClockVisualExtras {
        hand_style: ClockHandStyle::Maya,
        dial_style: ClockDialStyle::MayaJade,
        night_face_backlight: LinearRgba::rgb(0.30, 0.33, 0.24),
        ..default()
    };
    state.celebration = 0.;
    state.petals = 0.;
    state.fireflies = 0.;
    let stage = state
        .cache
        .get_or_insert_with(|| Stage::new(&mut meshes, &mut mats));
    for (piece, mesh, surface) in &stage.parts {
        let mut entity = commands.spawn((
            SceneRoot,
            *piece,
            Mesh2d(mesh.clone()),
            Visibility::Inherited,
            Transform::from_translation(piece.origin),
            RenderLayers::layer(SCENE_2D_LAYER),
        ));
        match surface {
            Surface::Sky => entity.insert(MeshMaterial2d(stage.sky.clone())),
            Surface::Temple => entity.insert(MeshMaterial2d(stage.temple.clone())),
            Surface::Lagoon => entity.insert(MeshMaterial2d(stage.lagoon.clone())),
            Surface::Falls => entity.insert(MeshMaterial2d(stage.falls.clone())),
            Surface::Mist => entity.insert(MeshMaterial2d(stage.mist.clone())),
            Surface::Leaves => entity.insert(MeshMaterial2d(stage.leaves.clone())),
            Surface::Color(handle) => entity.insert(MeshMaterial2d(handle.clone())),
        };
    }
}

/// Track both edges as the answer panel narrows the camera. All art on one
/// bank moves together, including the foot of the falls and the two braziers.
fn bank_distance(layout: &LayoutState) -> f32 {
    let viewport = layout.frame.scene_viewport;
    let half = 0.5 * WORLD_HEIGHT * viewport.width / viewport.height.max(1.);
    (half - 54.)
        .min(409. + (half - 640.) * 0.18)
        .clamp(232., 466.)
}

/// Scale around the foot of the staircase, keeping both fires on the parapet.
/// The top of the shrine otherwise disappears behind the dial on a 4:3 display.
fn temple_placement(layout: &LayoutState) -> (f32, f32) {
    let viewport = layout.frame.scene_viewport;
    let half = 0.5 * WORLD_HEIGHT * viewport.width / viewport.height.max(1.);
    let clearance = half - layout.clock_world_scale * 289.;
    let scale = (0.46 + clearance * 0.0029).clamp(0.54, 1.);
    (bank_distance(layout) + (1. - scale) * 54., scale)
}

fn animate_maya(
    clock: Res<GameClockState>,
    time: Res<Time>,
    layout: Res<LayoutState>,
    phase: Res<GameLoopState>,
    mut state: ResMut<MayaState>,
    mut mats: Materials,
    mut pieces: Query<(&Piece, &mut Transform, &mut Visibility)>,
) {
    let target = if phase.phase == GameLoopPhase::Celebrating {
        1.
    } else {
        0.
    };
    state.celebration += (target - state.celebration) * (time.delta_secs() * 2.7).min(1.);
    let glow = state.celebration;
    let Some(stage) = &state.cache else {
        return;
    };
    let t = time.elapsed_secs();
    let d = &clock.diurnal;
    let w = d.weights;
    let day = d.daylight_factor;
    let tint = blend_phase_color(
        w,
        [1., 0.88, 0.76],
        [1., 1., 1.],
        [1., 0.68, 0.63],
        [0.29, 0.44, 0.65],
    );
    let sky = MAYA_JUNGLE_SKY_PALETTE
        .evaluate_uniform(d, t, glow, SKY_W, SKY_H, ARC_RX, ARC_RY, HORIZON_Y);
    let lighting = MayaLight {
        tint: tint.to_linear(),
        horizon: sky.horizon_color,
        sun: vec4(t, day, d.sun.azimuth_x, glow),
        air: vec4(
            d.moon.azimuth_x,
            0.18 + 0.34 * w.morning + 0.13 * w.evening,
            w.morning,
            w.evening,
        ),
    };
    if let Some(mut m) = mats.sky.get_mut(&stage.sky) {
        m.data = sky;
    }
    if let Some(mut m) = mats.temple.get_mut(&stage.temple) {
        m.light = lighting;
    }
    if let Some(mut m) = mats.lagoon.get_mut(&stage.lagoon) {
        m.light = lighting;
    }
    if let Some(mut m) = mats.falls.get_mut(&stage.falls) {
        m.light = lighting;
    }
    if let Some(mut m) = mats.mist.get_mut(&stage.mist) {
        m.light = lighting;
    }
    if let Some(mut m) = mats.leaves.get_mut(&stage.leaves) {
        m.light = lighting;
    }
    let mut paint = |handle: &Handle<ColorMaterial>, color: Color| {
        if mats.color.get(handle).is_some_and(|m| m.color != color)
            && let Some(mut m) = mats.color.get_mut(handle)
        {
            m.color = color;
        }
    };
    let fade = |alpha: f32| Color::srgba(1., 1., 1., alpha.clamp(0., 1.));
    paint(&stage.tint, tint);
    paint(&stage.spray, tint);
    paint(&stage.sun, fade((d.sun.elevation + 0.14) / 0.24));
    paint(&stage.moon, fade((d.moon.elevation + 0.14) / 0.24));
    paint(
        &stage.rays,
        fade(day * 0.78 + w.morning * 0.36 + glow * 0.6),
    );
    paint(&stage.fire, fade((0.78 - day) * 1.7 + glow));
    paint(&stage.halo, fade(glow * 0.86));
    paint(&stage.birds, fade(day * 1.5 + glow));

    let anchor = bank_distance(&layout);
    let (temple_x, temple_scale) = temple_placement(&layout);
    for (piece, mut tr, mut visibility) in &mut pieces {
        let hidden = match piece.motion {
            Motion::Moon => d.moon.elevation <= -0.14,
            Motion::Sun => d.sun.elevation <= -0.14,
            Motion::Halo => glow < 0.001,
            Motion::Flame(_) => day >= 0.78 && glow < 0.001,
            Motion::Rays => day + w.morning + glow < 0.001,
            Motion::Macaw { .. } | Motion::Morpho(_) => day + glow < 0.001,
            _ => false,
        };
        visibility.set_if_neq(if hidden {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        if hidden {
            continue;
        }
        let s = piece.bank;
        let mut p = piece.origin;
        p.x += s * anchor;
        let mut rotation = 0.;
        let mut scale = Vec3::ONE;
        match piece.motion {
            Motion::Still | Motion::Temple => {}
            Motion::Sun | Motion::Moon => {
                let moon = matches!(piece.motion, Motion::Moon);
                let body = if moon { d.moon } else { d.sun };
                p.x = body.azimuth_x * ARC_RX;
                p.y = HORIZON_Y + body.elevation * ARC_RY;
                rotation = if moon { -0.31 } else { t * 0.065 };
            }
            Motion::Flame(seed) => {
                scale.y =
                    0.94 + 0.14 * (t * 11. + seed).sin() + 0.1 * (t * 17.).cos() + glow * 0.55;
                rotation = 0.13 * (t * 7. + seed).cos();
            }
            Motion::Halo => scale = Vec3::splat(0.95 + 0.09 * (t * 6.).sin()),
            Motion::Rays => rotation = 0.055 * (t * 0.47 + s).sin() + 0.17 * d.sun.azimuth_x,
            Motion::Vine => rotation = 0.058 * (t * 1.35 + s).sin(),
            Motion::Branch => rotation = 0.027 * (t * 0.91 + s).cos(),
            Motion::Leaves => rotation = 0.035 * (t * 1.5 + s * 2.).sin(),
            Motion::Monkey => rotation = 0.24 * (t * 1.46).sin() + 0.07 * (t * 2.9).sin(),
            Motion::Toucan => rotation = 0.22 * (t * 1.46).sin().powi(9) + 0.056 * (t * 3.4).cos(),
            Motion::Frog => {
                let leap = (t * 1.1 + piece.origin.x).sin().max(0.).powi(34);
                p.y += leap * 16.;
                scale.y = 1. + 0.065 * (t * 4. + p.x).sin() + 0.15 * leap;
            }
            Motion::Macaw { bird, wing } => {
                let offset = bird as f32;
                let speed = 68. + offset * 10.;
                let u = (t * speed + 653. + offset * 505.).rem_euclid(1890.);
                p.x = u - 945.;
                let crest = (1. - (p.x / 385.).powi(2)).max(0.);
                p.y = 253. + offset * 9. + (u * 0.009).sin() * 11. + 64. * crest + glow * 44.;
                rotation = 0.13 * (u * 0.009).cos() + 0.25 * glow;
                if wing {
                    let beat = (t * 10. + offset * 1.8).sin();
                    scale.y = 0.29 + 0.77 * beat;
                    rotation += 0.15 * beat;
                }
            }
            Motion::Morpho(seed) => {
                p.x += 42. * (t * 0.92 + seed).sin();
                p.y += 31. * (t * 1.13 + seed).cos() + 10. * (t * 2.65 + seed).sin();
                scale.x = 0.6 + 0.39 * (t * 11. + seed).sin();
                rotation = 0.42 * (t * 1.9 + seed).cos();
            }
        }
        if matches!(
            piece.motion,
            Motion::Temple | Motion::Flame(_) | Motion::Halo
        ) {
            p.x = -temple_x + piece.origin.x * temple_scale;
            p.y = -248. + (piece.origin.y + 248.) * temple_scale;
            scale.x *= temple_scale;
            scale.y *= temple_scale;
        }
        tr.set_if_neq(
            Transform::from_translation(p)
                .with_rotation(Quat::from_rotation_z(rotation))
                .with_scale(scale),
        );
    }
}

fn emit_feedback(
    time: Res<Time>,
    clock: Res<GameClockState>,
    layout: Res<LayoutState>,
    mut state: ResMut<MayaState>,
    mut answers: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    let anchor = bank_distance(&layout);
    let (temple_x, temple_scale) = temple_placement(&layout);
    let night = clock.diurnal.daylight_factor < 0.48;
    let timer = if night {
        &mut state.fireflies
    } else {
        &mut state.petals
    };
    *timer += time.delta_secs();
    if *timer >= if night { 0.48 } else { 0.83 } {
        *timer = 0.;
        let side = if (time.elapsed_secs() * 3.).sin() > 0. {
            1.
        } else {
            -1.
        };
        bursts.write(ParticleBurstMessage {
            origin: vec2(side * anchor, if night { -163. } else { 228. }),
            spread: vec2(119., 95.),
            count: if night { 2 } else { 1 },
            shape: if night {
                ParticleShape::Circle
            } else {
                ParticleShape::Diamond
            },
            colors: if night {
                vec![Color::srgb(0.82, 1., 0.28), Color::srgb(0.35, 1., 0.88)]
            } else {
                vec![Color::srgb(1., 0.73, 0.17), Color::srgb(1., 0.54, 0.58)]
            },
            speed_min: 9.,
            speed_max: 26.,
            angle_min_rad: 0.2,
            angle_max_rad: PI - 0.2,
            gravity: vec2(4., if night { 5. } else { -36. }),
            lifetime_min: 1.6,
            lifetime_max: 2.9,
            start_scale: 0.51,
            end_scale: 0.1,
            z_depth: 1.8,
        });
    }
    for ev in answers.read() {
        let success = ev.evaluation.is_correct;
        for s in [-1., 1.] {
            let stars = success && s < 0.;
            let angle = if success {
                PI * 0.5 + s * 0.29
            } else {
                -PI * 0.5
            };
            bursts.write(ParticleBurstMessage {
                origin: if stars {
                    vec2(-temple_x, -248. + 257. * temple_scale)
                } else {
                    vec2(s * anchor, if success { -180. } else { 187. })
                },
                spread: vec2(if success { 28. } else { 81. }, 21.),
                count: if success { 18 } else { 6 },
                shape: if stars {
                    ParticleShape::Star
                } else if !success && s > 0. {
                    ParticleShape::Circle
                } else {
                    ParticleShape::Diamond
                },
                colors: if stars {
                    vec![Color::srgb(1., 0.83, 0.21), Color::srgb(1., 0.96, 0.68)]
                } else if success {
                    vec![Color::srgb(0.1, 0.92, 0.68), Color::srgb(1., 0.36, 0.21)]
                } else if s > 0. {
                    vec![Color::srgba(0.58, 0.89, 0.99, 0.8)]
                } else {
                    vec![Color::srgba(0.54, 0.84, 0.29, 0.8)]
                },
                speed_min: if success { 115. } else { 24. },
                speed_max: if success { 286. } else { 52. },
                angle_min_rad: angle - 0.94,
                angle_max_rad: angle + 0.94,
                gravity: vec2(0., if success { -218. } else { -64. }),
                lifetime_min: 1.1,
                lifetime_max: 2.,
                start_scale: if success { 1.16 } else { 0.64 },
                end_scale: 0.17,
                z_depth: 2.5,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clock_core::{FrameLayout, GameConfig};

    #[test]
    fn bank_anchors_follow_the_viewport() {
        let cfg = GameConfig::default().layout;
        let mut layout = LayoutState::initial(&cfg);
        for width in [960., 1280., 1680.] {
            let mut previous = f32::MAX;
            for step in 0..=10 {
                layout.frame = FrameLayout::compute(width, 720., step as f32 / 10., &cfg);
                let anchor = bank_distance(&layout);
                assert!(anchor <= previous);
                assert!(anchor + 49. < layout.frame.scene_viewport.width * 0.5);
                layout.clock_world_scale =
                    clock_engine::viewport::compute_clock_world_scale(width, 720., &cfg);
                let (x, scale) = temple_placement(&layout);
                assert!(x + 49. * scale < layout.frame.scene_viewport.width * 0.5);
                let crest = vec2(x, -248. + 257. * scale);
                assert!(crest.length() > layout.clock_world_scale * 289.);
                previous = anchor;
            }
        }
    }

    #[test]
    fn jungle_shaders_validate() {
        use naga::valid::{Capabilities, ValidationFlags, Validator};
        for source in [
            include_str!("maya_temple.wgsl"),
            include_str!("maya_foliage.wgsl"),
            include_str!("maya_mist.wgsl"),
            include_str!("maya_waterfall.wgsl"),
            include_str!("maya_water.wgsl"),
        ] {
            let module = naga::front::wgsl::parse_str(source).expect("valid WGSL");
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
}
