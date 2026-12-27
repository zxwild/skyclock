//! An Arctic lead at the edge of the pack. Painted layers are built once per session.
mod camp;
mod pack;
mod wildlife;

use crate::art::{self, Art, band, hash, line};
use crate::desert_shaders::DesertMoonMaterial;
use crate::north_pole_shaders::{self, PolarMaterial};
use crate::orbit::{MOON_RADIUS, SkyOrbit};
use crate::particles::{ParticleBurstMessage, ParticleShape};
use crate::sky_shader::{DiurnalSkyPalette, blend_phase_color};
use bevy::{camera::visibility::RenderLayers, ecs::system::SystemParam, prelude::*};
use clock_core::{GameLoopPhase, SceneId, SceneMetadata};
use clock_engine::game_loop::GameLoopState;
use clock_engine::resources::{
    AnswerEvaluatedMessage, ClockDialStyle, ClockHandStyle, ClockTheme, ClockVisualExtras,
    GameClockState, SpawnSceneMessage,
};
use clock_engine::scene_plugin::{ActiveScene, CelestialDisc, ClockScenePlugin, SceneRoot};
use clock_engine::viewport::{BASE_CLOCK_DIAMETER, LayoutState, SCENE_2D_LAYER, WORLD_HEIGHT};

pub const NORTH_POLE_SCENE_ID: &str = "north_pole";

pub const NORTH_POLE_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.34, 0.52, 0.84],
    zenith_day: [0.16, 0.54, 0.90],
    zenith_evening: [0.19, 0.22, 0.46],
    zenith_night: [0.015, 0.04, 0.115],
    horizon_morning: [0.98, 0.78, 0.84],
    horizon_day: [0.80, 0.95, 1.00],
    horizon_evening: [1.0, 0.54, 0.34],
    horizon_night: [0.10, 0.245, 0.37],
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
        bezel_color: Color::srgb(0.69, 0.76, 0.79),
        bezel_metallic: 0.74,
        face_color: Color::srgb(0.97, 0.99, 1.00),
        inner_ring_color: Color::srgb(0.80, 0.92, 0.99),
        major_tick_color: Color::srgb(0.10, 0.20, 0.40),
        minor_tick_color: Color::srgb(0.42, 0.58, 0.74),
        hour_numeral_color: Color::srgb(0.09, 0.18, 0.38),
        minute_numeral_color: Color::srgb(0.08, 0.21, 0.29),
        hour_hand_color: Color::srgb(0.10, 0.22, 0.44),
        minute_hand_color: Color::srgb(0.02, 0.46, 0.51),
        second_hand_color: Color::srgb(0.92, 0.22, 0.26),
        hour_hand_hint_color: Color::srgb(0.08, 0.22, 0.43),
        minute_hand_hint_color: Color::srgb(0.02, 0.48, 0.51),
        second_hand_hint_color: Color::srgb(0.81, 0.23, 0.14),
        center_cap_color: Color::srgb(0.92, 0.26, 0.28),
        hour_sector_color: Color::srgba(0.18, 0.40, 0.75, 0.25),
        minute_arc_color: Color::srgba(0.12, 0.65, 0.62, 0.38),
        spin_glint_color: Color::srgba(0.56, 1.0, 0.86, 0.84),
    }
}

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
        crate::sampling::install(app);
        app.init_resource::<Assets<DesertMoonMaterial>>()
            .init_resource::<Assets<PolarMaterial>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<PolarState>()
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
    scene.current.as_str() == NORTH_POLE_SCENE_ID
}

#[derive(SystemParam)]
struct Paints<'w> {
    images: ResMut<'w, Assets<Image>>,
    moon: ResMut<'w, Assets<DesertMoonMaterial>>,
    color: ResMut<'w, Assets<ColorMaterial>>,
    polar: ResMut<'w, Assets<PolarMaterial>>,
}

#[derive(Resource, Default)]
struct PolarState {
    stage: Option<Stage>,
    time: f32,
    ice: Vec2,
}

#[derive(Component, Clone, Copy)]
enum Layer {
    Sky,
    Stars,
    Curtain,
    Sun,
    Moon,
    Ridge,
    Water,
    Berg(f32),
    Floes,
    Whale,
    Foam,
    Breath,
    Shelf,
    Shelter,
    Hearth,
    Flag,
    Sled,
    Tracks,
    Shadow(bool),
    Body(bool),
    Head(bool),
    Drift,
}

#[derive(Clone, Copy)]
enum Surface {
    Sky,
    Curtain,
    Sea,
    Snow,
    Paint,
    Fur,
    Diving,
}
enum Finish {
    Polar(Surface),
    Moon,
    Color(Handle<ColorMaterial>),
}

struct Stage {
    layers: Vec<(Layer, Handle<Mesh>, Finish)>,
    moon: Handle<DesertMoonMaterial>,
    paint: [Handle<PolarMaterial>; 7],
    stars: Handle<ColorMaterial>,
    sun: Handle<ColorMaterial>,
    glow: Handle<ColorMaterial>,
    foam: Handle<ColorMaterial>,
    breath: Handle<ColorMaterial>,
    drift: Handle<ColorMaterial>,
}

impl Stage {
    fn new(meshes: &mut Assets<Mesh>, mat: &mut Paints) -> Self {
        use Finish::{Color, Polar};
        use Layer::*;
        let mut alpha = || {
            mat.color.add(ColorMaterial {
                alpha_mode: bevy::sprite_render::AlphaMode2d::Blend,
                ..default()
            })
        };
        let (stars, sun, glow, foam, breath, drift) =
            (alpha(), alpha(), alpha(), alpha(), alpha(), alpha());
        let tile = mat.images.add(north_pole_shaders::frost());
        let paint = std::array::from_fn(|_| {
            mat.polar.add(PolarMaterial {
                tint: LinearRgba::WHITE,
                air: LinearRgba::WHITE,
                sky: LinearRgba::WHITE,
                light: Vec4::ZERO,
                wave: Vec4::ZERO,
                tile: tile.clone(),
            })
        });
        let props = || Polar(Surface::Paint);
        let mut layers = vec![
            (Sky, meshes.add(pack::sky()), Polar(Surface::Sky)),
            (Stars, meshes.add(pack::stars()), Color(stars.clone())),
            (
                Curtain,
                meshes.add(pack::curtain()),
                Polar(Surface::Curtain),
            ),
            (Sun, meshes.add(art::sun()), Color(sun.clone())),
            (
                Moon,
                meshes.add(Rectangle::from_size(Vec2::splat(4. * MOON_RADIUS))),
                Finish::Moon,
            ),
            (Ridge, meshes.add(pack::horizon()), props()),
            (Water, meshes.add(pack::sea()), Polar(Surface::Sea)),
            (Berg(-1.), meshes.add(pack::berg(false)), props()),
            (Berg(1.), meshes.add(pack::berg(true)), props()),
            (Floes, meshes.add(pack::floes()), props()),
            (
                Whale,
                meshes.add(wildlife::narwhal()),
                Polar(Surface::Diving),
            ),
            (Foam, meshes.add(wildlife::foam()), Color(foam.clone())),
            (
                Breath,
                meshes.add(wildlife::breath()),
                Color(breath.clone()),
            ),
            (Shelf, meshes.add(pack::shelf()), Polar(Surface::Snow)),
            (Shelter, meshes.add(camp::shelter()), props()),
            (Hearth, meshes.add(camp::glow()), Color(glow.clone())),
            (Flag, meshes.add(camp::flag()), props()),
            (Sled, meshes.add(camp::sled()), props()),
            (Tracks, meshes.add(wildlife::tracks()), props()),
        ];
        let shadow = meshes.add(wildlife::shadow());
        let body = meshes.add(wildlife::body());
        for cub in [false, true] {
            layers.push((Shadow(cub), shadow.clone(), props()));
            layers.push((Body(cub), body.clone(), Polar(Surface::Fur)));
            layers.push((
                Head(cub),
                meshes.add(wildlife::head(cub)),
                Polar(Surface::Fur),
            ));
        }
        layers.push((Drift, meshes.add(pack::spindrift()), Color(drift.clone())));
        Self {
            layers,
            moon: mat.moon.add(DesertMoonMaterial::default()),
            paint,
            stars,
            sun,
            glow,
            foam,
            breath,
            drift,
        }
    }
}

fn spawn(
    mut commands: Commands,
    mut events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mat: Paints,
    mut state: ResMut<PolarState>,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
) {
    if !events.read().any(|e| e.0.as_str() == NORTH_POLE_SCENE_ID) {
        return;
    }
    *theme = north_pole_clock_theme();
    *extras = ClockVisualExtras {
        hand_style: ClockHandStyle::FrostCrystal,
        dial_style: ClockDialStyle::FrostCrystal,
        night_face_backlight: LinearRgba::rgb(0.36, 0.41, 0.48),
        ..default()
    };
    state.time = 0.;
    let stage = state
        .stage
        .get_or_insert_with(|| Stage::new(&mut meshes, &mut mat));
    for (i, (layer, mesh, finish)) in stage.layers.iter().enumerate() {
        let mut e = commands.spawn((
            SceneRoot,
            *layer,
            Mesh2d(mesh.clone()),
            Transform::from_xyz(0., 0., -12. + 0.26 * i as f32),
            RenderLayers::layer(SCENE_2D_LAYER),
        ));
        match layer {
            Layer::Sky => {
                e.insert(Name::new("NorthPoleSceneRoot"));
            }
            Layer::Sun => {
                e.insert(CelestialDisc(art::SUN_RADIUS));
            }
            Layer::Moon => {
                e.insert(CelestialDisc(MOON_RADIUS));
            }
            _ => (),
        }
        match finish {
            Finish::Moon => e.insert(MeshMaterial2d(stage.moon.clone())),
            Finish::Color(handle) => e.insert(MeshMaterial2d(handle.clone())),
            Finish::Polar(surface) => {
                e.insert(MeshMaterial2d(stage.paint[*surface as usize].clone()))
            }
        };
    }
}

struct Frame {
    orbit: SkyOrbit,
    half: f32,
    scale: f32,
    camp: Vec2,
    family: Vec2,
    swims: bool,
}

impl Frame {
    fn new(half: f32, r: f32) -> Self {
        let side = (half - r).max(0.);
        let s = (0.48 + side / 595.).min(1.17).min(half / 380.);
        let y = -306. + (side * 0.16).min(48.);
        let left = (half - 169. * s).min(518.);
        let right = (half - 122. * s).min(531.);
        Self {
            orbit: SkyOrbit::new(half, r, 78.),
            half,
            scale: s,
            camp: vec2(-left, y),
            family: vec2(right, y - 3.),
            swims: side > 202.,
        }
    }
}

fn animate(
    time: Res<Time>,
    clock: Res<GameClockState>,
    game: Res<GameLoopState>,
    layout: Res<LayoutState>,
    mut state: ResMut<PolarState>,
    mut mat: Paints,
    mut layers: Query<(&Layer, &mut Transform, &mut Visibility)>,
) {
    state.time += time.delta_secs();
    let t = state.time;
    let d = &clock.diurnal;
    let day = d.daylight_factor;
    let w = d.weights;
    let view = layout.frame.scene_viewport;
    let half = WORLD_HEIGHT * 0.5 * view.width / view.height.max(1.);
    let r = layout.clock_world_scale * BASE_CLOCK_DIAMETER * 0.5;
    let f = Frame::new(half, r);
    let s = f.scale;
    let sun = f.orbit.position(d.sun);
    let moon = f.orbit.position(d.moon);
    let sun_vis = SkyOrbit::opacity(d.sun);
    let moon_vis = SkyOrbit::opacity(d.moon);
    // Crossfade at the horizon without sweeping a false glint across the sea.
    let (source, strength) = if d.sun.elevation > 0. {
        (sun, d.sun.elevation)
    } else {
        (moon, d.moon.elevation)
    };
    let strength = (strength * 8.).min(1.);
    let age = game.phase_elapsed;
    let correct = game.phase == GameLoopPhase::Celebrating;
    let win = if correct {
        (age / 0.35).min(1.) * ((2.55 - age) / 0.72).clamp(0., 1.)
    } else {
        0.
    };
    let gust = if game.phase == GameLoopPhase::ShowingCorrection {
        (age / 1.8).min(1.)
    } else {
        (t / 11.).fract()
    };
    let wind = (std::f32::consts::PI * gust).sin().powi(6);
    let night = ((0.69 - day) / 0.62).clamp(0., 1.);
    let az = d.moon.azimuth_x.lerp(d.sun.azimuth_x, day);
    let cycle = (t + 1.6) % 14.;
    let surfacing = (cycle * 1.6).min(1.) * ((5.3 - cycle) * 1.25).clamp(0., 1.);
    let blow = ((cycle - 1.55) / 1.6).clamp(0., 1.);
    let breathing = (t * 1.82).sin();
    let swim = vec2(f.family.x + (2.6 - cycle) * 13., -149.);
    let depth = 20. * (1. - surfacing) + 0.55 * (1. + (cycle * 3.).cos());
    state.ice = vec2(-f.half + 69. * s, -192.);
    let Some(stage) = &state.stage else { return };
    let tint = blend_phase_color(
        w,
        [1., 0.79, 0.74],
        [1., 1., 1.],
        [0.97, 0.68, 0.63],
        [0.31, 0.48, 0.66],
    )
    .to_linear();
    let palette = NORTH_POLE_SKY_PALETTE.evaluate_uniform(
        d,
        t,
        0.,
        2048.,
        450.,
        f.orbit.radii.x,
        f.orbit.radii.y,
        f.orbit.horizon,
    );
    for (i, h) in stage.paint.iter().enumerate() {
        if i == Surface::Curtain as usize && night == 0. {
            continue;
        }
        // Moonlit fur catches more light than the surrounding snow.
        let tint = if i == Surface::Fur as usize {
            tint.mix(&LinearRgba::rgb(0.35, 0.53, 0.69), night * 0.62)
        } else {
            tint
        };
        let light = vec4(
            day,
            if i == Surface::Sky as usize {
                source.y
            } else {
                az
            },
            match i {
                v if v == Surface::Diving as usize => depth,
                v if v >= Surface::Snow as usize => 0.,
                _ => t,
            },
            i as f32,
        );
        let wave = if i >= Surface::Paint as usize {
            Vec4::ZERO
        } else {
            vec4(
                night,
                if correct { (age - 1.22) * half } else { 0. },
                win,
                source.x,
            )
        };
        let mut sky = palette.zenith_color;
        sky.alpha = strength;
        if mat.polar.get(h).is_some_and(|m| {
            m.light != light
                || m.wave != wave
                || m.tint != tint
                || m.air != palette.horizon_color
                || m.sky != sky
        }) && let Some(mut m) = mat.polar.get_mut(h)
        {
            m.light = light;
            m.wave = wave;
            m.tint = tint;
            m.sky = sky;
            m.air = palette.horizon_color;
        }
    }
    if moon_vis > 0.
        && let Some(mut m) = mat.moon.get_mut(&stage.moon)
    {
        m.data.params = vec4(moon_vis, t, day, 0.);
    }
    let vapor = (std::f32::consts::PI * blow).sin().max(0.);
    for (h, alpha) in [
        (&stage.stars, night),
        (&stage.glow, (0.13 + night).min(1.)),
        (&stage.sun, sun_vis),
        (&stage.drift, wind * (0.37 + 0.5 * day)),
        (&stage.foam, surfacing * (0.49 + day * 0.45)),
        (&stage.breath, vapor * 0.75),
    ] {
        let color = Color::srgba(1., 1., 1., alpha);
        if mat.color.get(h).is_some_and(|m| m.color != color)
            && let Some(mut m) = mat.color.get_mut(h)
        {
            m.color = color;
        }
    }
    use Layer::*;
    for (&layer, mut tr, mut visibility) in &mut layers {
        let mut scale = Vec2::ONE;
        let mut angle = 0.;
        let mut show = true;
        let pos = match layer {
            Sky | Ridge | Shelf | Water => Vec2::ZERO,
            Stars | Curtain => {
                show = night > 0.;
                Vec2::ZERO
            }
            Sun | Moon => {
                let (p, alpha) = if matches!(layer, Sun) {
                    (sun, sun_vis)
                } else {
                    (moon, moon_vis)
                };
                show = alpha > 0.;
                scale = Vec2::splat(f.orbit.scale(p));
                p
            }
            Berg(side) => {
                scale = Vec2::splat((half / 645.).clamp(0.59, 1.35));
                vec2(
                    half * if side < 0. { -0.72 } else { 0.79 },
                    if side < 0. { -103. } else { -92. },
                )
            }
            Floes => vec2(3. * (t * 0.37).sin(), 0.75 * (t * 1.1).cos()),
            Whale | Foam | Breath => {
                show = f.swims && surfacing > 0.01;
                match layer {
                    Whale => {
                        scale = Vec2::splat(s);
                        swim - Vec2::Y * (depth * s)
                    }
                    Foam => {
                        scale = vec2(s * (1. + 0.07 * cycle), s);
                        swim
                    }
                    _ => {
                        show &= vapor > 0.01;
                        scale = Vec2::splat(s * (0.5 + blow));
                        swim + s * vec2(-33. + 12. * blow, 15. + 26. * blow)
                    }
                }
            }
            Shelter | Hearth | Sled | Flag => {
                scale = Vec2::splat(s);
                match layer {
                    Flag => {
                        angle = -0.18 + 0.10 * (t * 3.).sin() + 0.14 * wind;
                        f.camp + s * vec2(-113., 117.)
                    }
                    Sled => {
                        scale *= 0.85;
                        let room = ((half - 320.) / 125.).clamp(0., 1.);
                        f.camp + s * vec2(72. - 167. * room, -41. + 7. * room)
                    }
                    _ => f.camp,
                }
            }
            Tracks => {
                scale = Vec2::splat(s);
                f.family
            }
            Body(cub) | Shadow(cub) | Head(cub) => {
                let foot = if cub {
                    f.family + s * vec2(73., -35.)
                } else {
                    f.family - s * vec2(21., 0.)
                };
                let k = if cub { 0.58 * s } else { s };
                let chest = 1. + 0.013 * if cub { (t * 2.3).cos() } else { breathing };
                scale = Vec2::splat(k);
                match layer {
                    Body(_) => {
                        scale.y *= chest;
                        foot
                    }
                    Shadow(_) => {
                        scale.x *= 1.15;
                        foot - Vec2::X * az * k * 12.
                    }
                    _ => {
                        let sniff = (0.5 + 0.5 * (t * 0.96).cos()).powi(5);
                        angle = if cub {
                            0.13 + 0.43 * sniff - 0.49 * win + wind * 0.38
                        } else {
                            0.06 + 0.047 * (t * 0.74).sin()
                        };
                        if cub {
                            scale *= vec2(0.90, 1.16);
                        }
                        foot + k * vec2(-45., 59. * chest)
                    }
                }
            }
            Drift => {
                scale = Vec2::splat(s);
                show = wind > 0.005;
                f.camp + vec2((gust - 0.6) * 270., -49.) * s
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

// Only an answer emits particles. Never allocate snowflakes during ordinary play.
fn feedback(
    state: Res<PolarState>,
    mut answers: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    for ev in answers.read() {
        if ev.evaluation.is_correct {
            bursts.write(ParticleBurstMessage {
                origin: state.ice,
                spread: vec2(36., 5.),
                count: 20,
                shape: ParticleShape::Diamond,
                colors: vec![Color::srgb(0.83, 0.98, 1.), Color::srgb(1., 0.92, 0.69)],
                speed_min: 26.,
                speed_max: 77.,
                angle_min_rad: 0.5,
                angle_max_rad: 1.94,
                gravity: vec2(10., -106.),
                lifetime_min: 0.48,
                lifetime_max: 1.25,
                start_scale: 0.46,
                end_scale: 0.06,
                z_depth: 1.8,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    #[test]
    fn polar_material_is_portable() {
        use naga::valid::{Capabilities, ValidationFlags, Validator};
        let source = include_str!("north_pole.wgsl");
        assert!(!source.contains("#import") && !source.contains("pow("));
        let module = naga::front::wgsl::parse_str(source).unwrap();
        Validator::new(ValidationFlags::all(), Capabilities::empty())
            .validate(&module)
            .unwrap();
        for call in source.split("smoothstep(").skip(1) {
            let mut args = call
                .split(',')
                .take(2)
                .map(|s| s.trim().parse::<f32>().unwrap());
            assert!(args.next().unwrap() < args.next().unwrap());
        }
    }

    #[test]
    fn polar_layers_have_finite_indexed_geometry() {
        for mesh in [
            pack::sky(),
            pack::curtain(),
            pack::horizon(),
            pack::berg(false),
            pack::berg(true),
            pack::shelf(),
            pack::floes(),
            camp::shelter(),
            camp::sled(),
            wildlife::body(),
            wildlife::head(false),
            wildlife::head(true),
            wildlife::narwhal(),
        ] {
            let n = mesh.count_vertices();
            let ix = mesh.indices().unwrap();
            assert!(n > 2 && ix.len().is_multiple_of(3) && ix.iter().all(|i| i < n));
            let Some(VertexAttributeValues::Float32x3(vertices)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("missing positions")
            };
            assert!(vertices.iter().flatten().all(|n| n.is_finite()));
        }
    }

    #[test]
    fn polar_lights_and_silhouettes_clear_the_dial() {
        crate::orbit::check_clearance(|h, r| Frame::new(h, r).orbit);
        for h in (240..=860).step_by(4) {
            let half = h as f32;
            for scale in [0.5, 1., 1.2] {
                let r = half.min(360.) * 0.82 * scale;
                let f = Frame::new(half, r);
                for p in [
                    f.camp + f.scale * vec2(102., 34.),
                    f.camp + f.scale * vec2(53., 72.),
                    f.family + f.scale * vec2(-137., 64.),
                    f.family + f.scale * vec2(-96., 83.),
                    f.family + f.scale * vec2(112., -35.),
                ] {
                    assert!(
                        p.length() > r && p.x.abs() < half && p.y.abs() < 360.,
                        "{half} {r} {p:?}"
                    );
                }
            }
        }
    }
}
