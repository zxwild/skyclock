mod airfield;
mod apron;
mod launch;
mod material;
mod range;
use crate::art::{self, Art, band, hash, line};
use crate::desert_shaders::DesertMoonMaterial;
use crate::orbit::{MOON_RADIUS, SkyOrbit};
use material::PortMaterial;
pub(crate) use material::SpaceportShaders;
use std::f32::consts::{PI, TAU};

use bevy::camera::visibility::RenderLayers;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use clock_core::{GameLoopPhase, SceneId, SceneMetadata};
use clock_engine::clock_face::ClockRigRoot;
use clock_engine::game_loop::GameLoopState;
use clock_engine::resources::{
    AnswerEvaluatedMessage, ClockDialStyle, ClockHandStyle, ClockTheme, ClockVisualExtras,
    GameClockState, SpawnSceneMessage,
};
use clock_engine::scene_plugin::{ActiveScene, CelestialDisc, ClockScenePlugin, SceneRoot};
use clock_engine::viewport::{BASE_CLOCK_DIAMETER, LayoutState, SCENE_2D_LAYER, WORLD_HEIGHT};

use crate::particles::{ParticleBurstMessage, ParticleShape};
use crate::sky_shader::{DiurnalSkyMaterial, DiurnalSkyPalette};

pub const SPACEPORT_SCENE_ID: &str = "spaceport";
const SKY_W: f32 = 1920.;
const SKY_H: f32 = 600.;
const SKY_CENTER_Y: f32 = 68.;
pub const SPACEPORT_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.22, 0.44, 0.78],
    zenith_day: [0.065, 0.35, 0.64],
    zenith_evening: [0.24, 0.12, 0.48],
    zenith_night: [0.007, 0.023, 0.065],
    horizon_morning: [0.96, 0.68, 0.56],
    horizon_day: [0.77, 0.89, 0.98],
    horizon_evening: [0.94, 0.36, 0.54],
    horizon_night: [0.11, 0.21, 0.345],
    sun_glow_morning: [1.0, 0.82, 0.56],
    sun_glow_day: [1.0, 0.96, 0.80],
    sun_glow_evening: [1.0, 0.44, 0.58],
    star_intensity: 1.0,
    heat_shimmer: 0.08,
    cloud_density: 0.24,
};

/// Tech-metallic clock ring with neon accent rim and illuminated hands.
pub fn spaceport_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.24, 0.30, 0.40),
        bezel_metallic: 0.86,
        face_color: Color::srgb(0.045, 0.105, 0.17),
        inner_ring_color: Color::srgb(0.09, 0.23, 0.32),
        major_tick_color: Color::srgb(0.84, 0.96, 1.0),
        minor_tick_color: Color::srgb(0.44, 0.64, 0.80),
        hour_numeral_color: Color::srgb(0.88, 0.98, 1.0),
        minute_numeral_color: Color::srgb(0.60, 0.94, 1.0),
        hour_hand_color: Color::srgb(0.98, 0.44, 0.24),
        minute_hand_color: Color::srgb(0.30, 0.90, 1.0),
        second_hand_color: Color::srgb(0.96, 0.86, 0.28),
        hour_hand_hint_color: Color::srgb(1.0, 0.46, 0.26),
        minute_hand_hint_color: Color::srgb(0.26, 0.90, 1.0),
        second_hand_hint_color: Color::srgb(0.36, 0.96, 0.62),
        center_cap_color: Color::srgb(0.26, 0.53, 0.69),
        hour_sector_color: Color::srgba(1.0, 0.48, 0.24, 0.28),
        minute_arc_color: Color::srgba(0.24, 0.88, 1.0, 0.19),
        spin_glint_color: Color::srgba(0.42, 0.96, 1.0, 0.86),
    }
}

/// World 10: Futuristic Spaceport with rocket launch celebration, neon diurnal bezel,
/// cooling vapor, mission control and an orbiting satellite.
pub struct SpaceportScenePlugin;

impl ClockScenePlugin for SpaceportScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(SPACEPORT_SCENE_ID),
            title_i18n_key: "scene-spaceport-title".to_string(),
            description_i18n_key: "scene-spaceport-desc".to_string(),
            music_profile_id: "spaceport".to_string(),
            accent_rgb: [0.22, 0.84, 0.96],
        }
    }

    fn build_scene(&self, app: &mut App) {
        crate::sampling::install(app);
        app.init_resource::<Assets<DesertMoonMaterial>>()
            .init_resource::<Assets<PortMaterial>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<SpaceportState>()
            .add_systems(
                Update,
                (
                    spawn,
                    animate.after(clock_engine::viewport::sync_viewports_and_clock_scale),
                )
                    .chain()
                    .run_if(in_spaceport),
            )
            .add_systems(
                PostUpdate,
                feedback
                    .run_if(in_spaceport)
                    .before(crate::particles::ParticleSpawnSet),
            );
    }
}

fn in_spaceport(scene: Res<ActiveScene>) -> bool {
    scene.current.as_str() == SPACEPORT_SCENE_ID
}

fn feedback(
    state: Res<SpaceportState>,
    mut answers: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    for ev in answers.read() {
        if ev.evaluation.is_correct {
            bursts.write(ParticleBurstMessage {
                origin: state.pad,
                spread: Vec2::new(45.0, 45.0),
                count: 42,
                shape: ParticleShape::Star,
                colors: vec![
                    Color::srgb(0.24, 0.94, 1.0),
                    Color::srgb(1.0, 0.82, 0.24),
                    Color::srgb(1.0, 0.40, 0.72),
                    Color::srgb(0.94, 0.98, 1.0),
                ],
                speed_min: 120.0,
                speed_max: 330.0,
                angle_min_rad: 0.0,
                angle_max_rad: TAU,
                gravity: Vec2::new(0.0, -140.0),
                lifetime_min: 1.1,
                lifetime_max: 2.1,
                start_scale: 1.25,
                end_scale: 0.2,
                z_depth: 2.5,
            });
        } else {
            bursts.write(ParticleBurstMessage {
                origin: state.pad,
                spread: Vec2::new(45.0, 12.0),
                count: 10,
                shape: ParticleShape::Diamond,
                colors: vec![Color::srgba(1.0, 0.82, 0.22, 0.76)],
                speed_min: 30.0,
                speed_max: 70.0,
                angle_min_rad: PI * 0.25,
                angle_max_rad: PI * 0.75,
                gravity: Vec2::new(0.0, -60.0),
                lifetime_min: 0.8,
                lifetime_max: 1.3,
                start_scale: 0.65,
                end_scale: 0.2,
                z_depth: 2.1,
            });
        }
    }
}

#[derive(Resource, Default)]
struct SpaceportState {
    stage: Option<Stage>,
    pad: Vec2,
    flight: f32,
    warning: f32,
}

#[derive(SystemParam)]
struct Paints<'w> {
    color: ResMut<'w, Assets<ColorMaterial>>,
    images: ResMut<'w, Assets<Image>>,
    port: ResMut<'w, Assets<PortMaterial>>,
    moon: ResMut<'w, Assets<DesertMoonMaterial>>,
}

#[derive(Clone, Copy, Component)]
enum Layer {
    Sky,
    Sun,
    Moon,
    Stars,
    Satellite,
    Range,
    Ground,
    Pad,
    Service,
    Control,
    Arm(f32),
    Vehicle,
    Flame,
    Steam(usize),
}

// Indices are the surface selector in port.wgsl.
const SKY: usize = 0;
const APRON: usize = 1;
const VAPOR: usize = 2;
const LAUNCH: usize = 3;
const BUILDINGS: usize = 4;
const HILLS: usize = 5;

enum Surface {
    Port(usize),
    Moon,
    Paint(Handle<ColorMaterial>),
}

struct Stage {
    layers: Vec<(Layer, Handle<Mesh>, Surface)>,
    port: [Handle<PortMaterial>; 6],
    moon: Handle<DesertMoonMaterial>,
    sun: Handle<ColorMaterial>,
    night: Handle<ColorMaterial>,
    beacons: Handle<ColorMaterial>,
    flame: Handle<ColorMaterial>,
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
        let (sun, night, beacons, flame) = (brush(), brush(), brush(), brush());
        let weather = crate::weather::tile();
        // Cache the cloud sample above each texel in the spare sky channel.
        // The ground still needs the original independent fine-detail channel.
        let mut clouds = weather.clone();
        let stride = clouds.width() as usize * 2;
        let pixels = clouds.data.as_mut().unwrap();
        for index in (0..pixels.len()).step_by(2) {
            pixels[index + 1] = pixels[(index + pixels.len() - 7 * stride) % pixels.len()];
        }
        let clouds = mat.images.add(clouds);
        let tile = mat.images.add(weather);
        let hills = mat.images.add(range::landscape());
        let port = std::array::from_fn(|index| {
            mat.port.add(PortMaterial {
                tile: if index == SKY {
                    clouds.clone()
                } else if index == HILLS {
                    hills.clone()
                } else {
                    tile.clone()
                },
                sky: DiurnalSkyMaterial::default().data,
                surface: Vec4::ZERO,
                geometry: Vec4::ZERO,
            })
        });
        let (ground, strip) = apron::ground();
        let (building, glass, antenna) = airfield::control();
        let (tower, lights, lamps) = launch::pad();
        let lit = || Surface::Paint(night.clone());
        let blink = || Surface::Paint(beacons.clone());
        let metal = || Surface::Port(LAUNCH);
        let mut layers = vec![
            (Sky, meshes.add(canvas(SKY_W, SKY_H)), Surface::Port(SKY)),
            (Stars, meshes.add(airfield::stars()), lit()),
            (Satellite, meshes.add(airfield::satellite()), lit()),
            (Sun, meshes.add(art::sun()), Surface::Paint(sun.clone())),
            (
                Moon,
                meshes.add(Rectangle::from_size(Vec2::splat(4. * MOON_RADIUS))),
                Surface::Moon,
            ),
            (
                Range,
                meshes.add(canvas(SKY_W, range::SIZE)),
                Surface::Port(HILLS),
            ),
            (Ground, meshes.add(ground), Surface::Port(APRON)),
            (Ground, meshes.add(strip), lit()),
            (Control, meshes.add(building), Surface::Port(BUILDINGS)),
            (Control, meshes.add(glass), lit()),
            (Control, meshes.add(antenna), blink()),
            (Pad, meshes.add(tower), metal()),
            (Pad, meshes.add(lights), lit()),
            (Pad, meshes.add(lamps), blink()),
        ];
        let arm = meshes.add(launch::arm());
        for y in [85., 167., 214.] {
            layers.push((Arm(y), arm.clone(), metal()));
        }
        layers.push((
            Flame,
            meshes.add(launch::flame()),
            Surface::Paint(flame.clone()),
        ));
        layers.push((Vehicle, meshes.add(launch::vehicle()), metal()));
        let steam = meshes.add(canvas(2., 2.));
        for i in 0..8 {
            layers.push((Steam(i), steam.clone(), Surface::Port(VAPOR)));
        }
        layers.push((
            Service,
            meshes.add(launch::service()),
            Surface::Port(BUILDINGS),
        ));
        Self {
            layers,
            port,
            moon: mat.moon.add(DesertMoonMaterial::default()),
            sun,
            night,
            beacons,
            flame,
        }
    }
}

#[derive(Component)]
struct NightLights;

fn spawn(
    mut commands: Commands,
    mut events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mat: Paints,
    mut state: ResMut<SpaceportState>,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
) {
    if !events.read().any(|e| e.0.as_str() == SPACEPORT_SCENE_ID) {
        return;
    }
    *theme = spaceport_clock_theme();
    *extras = ClockVisualExtras {
        hand_style: ClockHandStyle::Spaceport,
        dial_style: ClockDialStyle::Orbital,
        night_face_backlight: LinearRgba::rgb(0.002, 0.008, 0.018),
        ..default()
    };
    *state = SpaceportState {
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
            e.insert(CelestialDisc(art::SUN_RADIUS));
        }
        if matches!(surface,Surface::Paint(h) if h==&stage.night) {
            e.insert(NightLights);
        }
        match surface {
            Surface::Moon => e.insert((
                MeshMaterial2d(stage.moon.clone()),
                CelestialDisc(MOON_RADIUS),
            )),
            Surface::Port(i) => e.insert(MeshMaterial2d(stage.port[*i].clone())),
            Surface::Paint(c) => e.insert(MeshMaterial2d(c.clone())),
        };
    }
}

struct Framing {
    pad: Vec2,
    control: Vec2,
    scale: f32,
    orbit: SkyOrbit,
    pitch_over: f32,
}
impl Framing {
    fn new(half: f32, radius: f32) -> Self {
        // In answering view, lower the launch complex into the free corners of the dial.
        let scale = ((half - radius + 58.) / 299.).clamp(0.29, 1.);
        let pad = vec2(-half + 174. * scale, -227. - (1. - scale) * 105.);
        Self {
            pad,
            // Reserve room for the boosters beside the raised rim. With no gap at
            // maximum zoom the rocket banks out of view through the left edge.
            pitch_over: (pad.x + radius * 1.03 + 42. * scale + 4.).max(0.),
            scale,
            control: vec2(half - 157. * scale, -252. - (1. - scale) * 74.),
            orbit: SkyOrbit::new(half, radius, (pad.y + 386. * scale + 42.).max(112.)),
        }
    }

    fn vehicle(&self, height: f32) -> (Vec2, f32) {
        let start = 55. * self.scale;
        let run = (-self.pad.y - 122. * self.scale - start).max(80.);
        let t = ((height - start) / run).clamp(0., 1.);
        let x = self.pitch_over * t * t * (3. - 2. * t);
        let slope = 6. * self.pitch_over * t * (1. - t) / run;
        (self.pad + vec2(-x, height), slope.atan() * 0.62)
    }
}

const RETRACT: f32 = 0.28;
fn ascent(flight: f32) -> f32 {
    165. * (flight - RETRACT).max(0.).powi(2)
}

#[allow(clippy::too_many_arguments)]
fn animate(
    time: Res<Time>,
    clock: Res<GameClockState>,
    game: Res<GameLoopState>,
    layout: Res<LayoutState>,
    mut state: ResMut<SpaceportState>,
    mut mat: Paints,
    rig: Query<&Visibility, (With<ClockRigRoot>, Without<Layer>)>,
    mut layers: Query<(&Layer, &mut Transform, &mut Visibility, Has<NightLights>)>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    let d = &clock.diurnal;

    let day = d.daylight_factor;
    let viewport = layout.frame.scene_viewport;
    let half = WORLD_HEIGHT * 0.5 * viewport.width / viewport.height.max(1.);
    let radius = layout.clock_world_scale * 0.5 * BASE_CLOCK_DIAMETER;
    let frame = Framing::new(half, radius);
    let s = frame.scale;
    let orbit = &frame.orbit;

    state.pad = frame.pad;
    match game.phase {
        GameLoopPhase::Celebrating => state.flight += dt,
        GameLoopPhase::PanelSlidingOut | GameLoopPhase::CurtainClosing if state.flight > 0. => {
            state.flight += dt
        }
        _ => state.flight = 0.,
    }
    let flight = state.flight;
    let height = ascent(flight);
    let glow = (flight * 6.).min(1.) * (1. - height / 235.).max(0.);
    state.warning = state.warning.lerp(
        f32::from(game.phase == GameLoopPhase::ShowingCorrection),
        (dt * 4.).min(1.),
    );
    let abort = state.warning;
    let Some(stage) = &state.stage else { return };
    let sun_alpha = SkyOrbit::opacity(d.sun);
    let moon_alpha = SkyOrbit::opacity(d.moon);
    let light = (1. - day).powi(2);
    let blink = 0.58 + 0.42 * (t * 4.6).cos();
    let fade = |a| Color::srgba(1., 1., 1., a);
    for (h, color) in [
        (&stage.sun, fade(sun_alpha)),
        (&stage.night, fade(light)),
        (&stage.beacons, fade((0.5 + 0.5 * blink).lerp(blink, abort))),
        (&stage.flame, fade((flight * 6.).min(1.))),
    ] {
        if mat.color.get(h).is_some_and(|m| m.color != color)
            && let Some(mut m) = mat.color.get_mut(h)
        {
            m.color = color;
        }
    }
    let sky = SPACEPORT_SKY_PALETTE.evaluate_uniform(
        d,
        t,
        glow,
        SKY_W,
        SKY_H,
        orbit.radii.x,
        orbit.radii.y,
        orbit.horizon - SKY_CENTER_Y,
    );

    // The opaque dial covers 249/288 of the rim radius. Leave ample margin
    // for the gimbal's tilt and bounce, and keep standalone scenery intact.
    let covered = if rig.iter().any(|v| *v != Visibility::Hidden) {
        (radius * 0.72).powi(2)
    } else {
        0.
    };
    for (i, h) in stage.port.iter().enumerate() {
        if let Some(mut m) = mat.port.get_mut(h) {
            m.sky = sky;
            m.geometry = match i {
                SKY => vec4(SKY_W, SKY_H, SKY_CENTER_Y, covered),
                HILLS => vec4(SKY_W, range::SIZE, range::CENTER, covered),
                APRON => vec4(frame.pad.x, frame.pad.y, frame.control.x, frame.control.y),
                _ => Vec4::ZERO,
            };
            let (light, effect) = match i {
                APRON => (glow, frame.scale),
                VAPOR | LAUNCH => (glow, abort * blink),
                _ => (0., 0.),
            };
            m.surface = vec4(i as f32, d.sun.azimuth_x, light, effect);
        }
    }
    if moon_alpha > 0.
        && let Some(mut m) = mat.moon.get_mut(&stage.moon)
    {
        m.data.params = vec4(moon_alpha, t, day, glow);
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

            Range => {
                scale = Vec2::ONE;
                vec2(0., range::CENTER)
            }
            Ground | Stars => {
                scale = Vec2::ONE;
                Vec2::ZERO
            }
            Satellite => {
                let phase = (0.21 + t / 37.).fract();
                angle = 0.38 * (1. - 2. * phase);
                scale = Vec2::splat((half / 630.).clamp(0.45, 1.));
                vec2(
                    (2. * phase - 1.) * (half + 160.),
                    204. + (PI * phase).sin() * 126.,
                )
            }
            Service => vec2(frame.pad.x, -360.),
            Pad => frame.pad,
            Control => frame.control,
            Arm(y) => {
                scale.x *= 1. - 0.97 * (flight / RETRACT).min(1.) - 0.42 * abort;
                frame.pad + s * vec2(-54., y)
            }
            Vehicle | Flame => {
                show = height < 820.;
                if matches!(layer, Flame) {
                    show &= flight > 0.;
                    scale.y *= (flight * 5.).min(1.) * (1. + 0.13 * (t * 37.).sin());
                }
                let (pos, tilt) = frame.vehicle(height);
                angle = tilt;
                pos
            }
            Steam(i) => {
                let side = if i % 2 == 0 { 1. } else { -1. };
                let age = (t * 0.35 + i as f32 * 0.261).fract();
                let plume = glow + abort;
                let spread = age * (42. + 78. * plume);
                scale *= vec2(48., 31.) * (0.36 + age + plume) * (age * PI).sin();
                frame.pad + s * vec2(side * (18. + spread), -14. + age * (32. + 54. * plume))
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
    fn port_is_portable_wgsl() {
        use naga::valid::{Capabilities, ValidationFlags, Validator};
        let source = include_str!("spaceport/port.wgsl");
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
    fn pad_and_control_stay_in_frame_and_launch_clears_the_dial() {
        for half in [240.0_f32, 288., 345., 480., 576., 860.] {
            for radius in [140., half.min(280.), half.min(345.)] {
                let f = Framing::new(half, radius);
                assert!(f.pad.x - 153. * f.scale >= -half);
                assert!(f.control.x + 151. * f.scale < half);
                assert!(f.pad.y - 33. * f.scale > -360.);
                assert_eq!(f.vehicle(0.), (f.pad, 0.));
                let (pos, tilt) = f.vehicle(-f.pad.y);
                assert_eq!(tilt, 0.);
                assert!(pos.x + 37. * f.scale < -radius * 1.03);
            }
        }
    }

    #[test]
    fn retract_before_liftoff_and_clear_sky_before_celebration_ends() {
        assert_eq!(ascent(RETRACT), 0.);
        assert!(ascent(2.5) > 720.);
    }
}
