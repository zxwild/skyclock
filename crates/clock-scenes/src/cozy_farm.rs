//! Wind in the Wheat. Fixed geometry with separate pivots for sails, ears and joints.
mod horse;
mod landscape;
mod material;
use crate::art::{self, Art, band, hash, line};
use crate::desert_shaders::DesertMoonMaterial;
use crate::orbit::{MOON_RADIUS, SkyOrbit};
use material::FarmMaterial;
pub(crate) use material::FarmShaders;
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

const SKY_W: f32 = 1920.;
const SKY_H: f32 = 434.;
const SKY_CENTER_Y: f32 = 151.;
pub const COZY_FARM_SCENE_ID: &str = "cozy_farm";

pub const COZY_FARM_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.36, 0.56, 0.84],
    zenith_day: [0.12, 0.43, 0.76],
    zenith_evening: [0.32, 0.18, 0.46],
    zenith_night: [0.03, 0.06, 0.18],
    horizon_morning: [1.00, 0.78, 0.48],
    horizon_day: [0.93, 0.95, 0.98],
    horizon_evening: [0.98, 0.50, 0.28],
    horizon_night: [0.09, 0.14, 0.30],
    sun_glow_morning: [1.0, 0.86, 0.46],
    sun_glow_day: [1.0, 0.96, 0.68],
    sun_glow_evening: [1.0, 0.52, 0.24],
    star_intensity: 1.0,
    heat_shimmer: 0.16,
    cloud_density: 0.46,
};

/// Honey oak, brass grain inlays and a warm ivory dial.
pub fn cozy_farm_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.54, 0.29, 0.105),
        bezel_metallic: 0.18,
        face_color: Color::srgb(0.99, 0.96, 0.86),
        inner_ring_color: Color::srgb(0.86, 0.72, 0.42),
        major_tick_color: Color::srgb(0.32, 0.20, 0.10),
        minor_tick_color: Color::srgb(0.60, 0.46, 0.28),
        hour_numeral_color: Color::srgb(0.30, 0.18, 0.10),
        minute_numeral_color: Color::srgb(1., 0.946, 0.79),
        hour_hand_color: Color::srgb(0.24, 0.117, 0.06),
        minute_hand_color: Color::srgb(0.05, 0.27, 0.21),
        second_hand_color: Color::srgb(0.84, 0.22, 0.16),
        hour_hand_hint_color: Color::srgb(0.84, 0.26, 0.16),
        minute_hand_hint_color: Color::srgb(0.18, 0.54, 0.32),
        second_hand_hint_color: Color::srgb(0.86, 0.56, 0.12),
        center_cap_color: Color::srgb(0.66, 0.39, 0.105),
        hour_sector_color: Color::srgba(0.98, 0.78, 0.20, 0.34),
        minute_arc_color: Color::srgba(0.24, 0.64, 0.36, 0.36),
        spin_glint_color: Color::srgba(1.0, 0.92, 0.48, 0.82),
    }
}

/// World 9: Cozy Farm & Windmill.
pub struct CozyFarmScenePlugin;

impl ClockScenePlugin for CozyFarmScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(COZY_FARM_SCENE_ID),
            title_i18n_key: "scene-cozy_farm-title".to_string(),
            description_i18n_key: "scene-cozy_farm-desc".to_string(),
            music_profile_id: "cozy_farm".to_string(),
            accent_rgb: [0.94, 0.70, 0.20],
        }
    }

    fn build_scene(&self, app: &mut App) {
        crate::sampling::install(app);
        app.init_resource::<Assets<DesertMoonMaterial>>()
            .init_resource::<Assets<FarmMaterial>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<FarmState>()
            .add_systems(
                Update,
                (
                    spawn,
                    animate.after(clock_engine::viewport::sync_viewports_and_clock_scale),
                )
                    .chain()
                    .run_if(in_cozy_farm),
            )
            .add_systems(
                PostUpdate,
                feedback
                    .run_if(in_cozy_farm)
                    .before(crate::particles::ParticleSpawnSet),
            );
    }
}

fn in_cozy_farm(scene: Res<ActiveScene>) -> bool {
    scene.current.as_str() == COZY_FARM_SCENE_ID
}

fn feedback(
    state: Res<FarmState>,
    mut answers: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    for ev in answers.read() {
        if ev.evaluation.is_correct {
            bursts.write(ParticleBurstMessage {
                origin: state.chaff,
                spread: Vec2::new(45.0, 45.0),
                count: 24,
                shape: ParticleShape::Diamond,
                colors: vec![
                    Color::srgb(1., 0.78, 0.22),
                    Color::srgb(1., 0.91, 0.59),
                    Color::srgb(1.0, 0.56, 0.17),
                    Color::srgb(1., 0.85, 0.41),
                ],
                speed_min: 43.,
                speed_max: 152.,
                angle_min_rad: 0.32,
                angle_max_rad: 1.35,
                gravity: Vec2::new(0.0, -140.0),
                lifetime_min: 1.1,
                lifetime_max: 2.1,
                start_scale: 0.64,
                end_scale: 0.2,
                z_depth: -1.,
            });
        }
    }
}

#[derive(Resource, Default)]
struct FarmState {
    stage: Option<Stage>,
    chaff: Vec2,
    angle: f32,
    speed: f32,
}

#[derive(SystemParam)]
struct Paints<'w> {
    color: ResMut<'w, Assets<ColorMaterial>>,
    images: ResMut<'w, Assets<Image>>,
    materials: ResMut<'w, Assets<FarmMaterial>>,
    moon: ResMut<'w, Assets<DesertMoonMaterial>>,
}

#[derive(Clone, Copy, Component)]
enum Layer {
    Sky,
    Sun,
    Moon,
    Hills,
    Field,
    Tower,
    Rotor,
    Barn,
    Tree,
    Fence,
    Body,
    Neck,
    Head,
    Jaw,
    Ear,
    Tail,
    Lantern,
    Sheaf(usize),
    Flower(f32),
    Bee(usize),
    Moth(usize),
    Straw,
}
#[derive(Clone, Copy)]
enum Surface {
    Sky,
    Distance,
    Grain,
    Wood,
    Tower,
    Leaves,
    Coat,
}
enum Paint {
    Lit(Surface),
    Moon,
    Plain(Handle<ColorMaterial>),
}
struct Stage {
    layers: Vec<(Layer, Handle<Mesh>, Paint)>,
    materials: [Handle<FarmMaterial>; 7],
    moon: Handle<DesertMoonMaterial>,
    sun: Handle<ColorMaterial>,
    lamps: Handle<ColorMaterial>,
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

        let (sun, lamps) = (brush(), brush());
        let tile = mat.images.add(crate::weather::tile());
        let foliage = mat.images.add(crate::botany::brushes());
        let materials = std::array::from_fn(|_| {
            mat.materials.add(FarmMaterial {
                sky: DiurnalSkyMaterial::default().data,
                surface: Vec4::ZERO,
                light: Vec4::ZERO,
                wind: Vec4::ZERO,
                tile: tile.clone(),
                foliage: foliage.clone(),
            })
        });
        use Paint::Lit;
        use Surface::{Coat, Distance, Grain, Leaves, Wood};
        let (hills, hedges) = landscape::valley();
        let (tree, leaves) = landscape::apple();
        let (barn, light) = landscape::barn();
        let mut layers = vec![
            (
                Layer::Sky,
                meshes.add(canvas(SKY_W, SKY_H)),
                Lit(Surface::Sky),
            ),
            (Sun, meshes.add(art::sun()), Paint::Plain(sun.clone())),
            (
                Moon,
                meshes.add(Rectangle::from_size(Vec2::splat(4. * MOON_RADIUS))),
                Paint::Moon,
            ),
            (Hills, meshes.add(hills), Lit(Distance)),
            (Hills, meshes.add(hedges), Lit(Leaves)),
            (Field, meshes.add(canvas(SKY_W, 264.)), Lit(Grain)),
            (
                Layer::Tower,
                meshes.add(landscape::tower()),
                Lit(Surface::Tower),
            ),
            (Rotor, meshes.add(landscape::sails()), Lit(Wood)),
            (Barn, meshes.add(barn), Lit(Wood)),
            (Lantern, meshes.add(light), Paint::Plain(lamps.clone())),
            (Tree, meshes.add(tree), Lit(Wood)),
            (Tree, meshes.add(leaves), Lit(Leaves)),
            (Fence, meshes.add(landscape::fence()), Lit(Wood)),
            (Tail, meshes.add(horse::tail()), Lit(Coat)),
            (Neck, meshes.add(horse::neck()), Lit(Coat)),
            (Body, meshes.add(horse::body()), Lit(Coat)),
            (Jaw, meshes.add(horse::jaw()), Lit(Coat)),
            (Ear, meshes.add(horse::ear()), Lit(Coat)),
            (Head, meshes.add(horse::head()), Lit(Coat)),
        ];
        let stalks = [
            meshes.add(landscape::wheat(7)),
            meshes.add(landscape::wheat(29)),
        ];
        for i in 0..10 {
            layers.push((Sheaf(i), stalks[i % 2].clone(), Lit(Wood)));
        }
        let flowers = meshes.add(landscape::flowers());
        let bee = meshes.add(landscape::insect(false));
        let moth = meshes.add(landscape::insect(true));
        for (i, side) in [-1., 1.].into_iter().enumerate() {
            layers.push((Flower(side), flowers.clone(), Lit(Wood)));
            layers.push((Bee(i), bee.clone(), Lit(Wood)));
            layers.push((Moth(i), moth.clone(), Paint::Plain(lamps.clone())));
        }
        let mut straw = Art::default();
        straw.arc(
            vec2(-11., 1.),
            vec2(1., -2.),
            vec2(11., 2.),
            (1.5, 0.65),
            0xffdb79,
        );
        layers.push((Straw, meshes.add(straw.mesh()), Lit(Wood)));
        Self {
            layers,
            materials,
            moon: mat.moon.add(DesertMoonMaterial::default()),
            sun,
            lamps,
        }
    }
}

fn spawn(
    mut commands: Commands,
    mut events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mat: Paints,
    mut state: ResMut<FarmState>,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
) {
    if !events.read().any(|e| e.0.as_str() == COZY_FARM_SCENE_ID) {
        return;
    }
    *theme = cozy_farm_clock_theme();
    *extras = ClockVisualExtras {
        hand_style: ClockHandStyle::WoodFarm,
        dial_style: ClockDialStyle::Harvest,
        night_face_backlight: LinearRgba::rgb(0.32, 0.245, 0.14),
        ..default()
    };
    state.speed = 0.43;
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
            Paint::Moon => e.insert((
                MeshMaterial2d(stage.moon.clone()),
                CelestialDisc(MOON_RADIUS),
            )),
            Paint::Lit(i) => e.insert(MeshMaterial2d(stage.materials[*i as usize].clone())),
            Paint::Plain(c) => e.insert(MeshMaterial2d(c.clone())),
        };
    }
}

struct Framing {
    scale: f32,
    mill: Vec2,
    barn: Vec2,
    mare: Vec2,
    orbit: SkyOrbit,
}

impl Framing {
    fn new(half: f32, radius: f32) -> Self {
        let s = ((half - radius + 40.) / 313.).clamp(0.31, 1.12);
        // Reserve the full sweep of the blades even in a narrow corner.
        // Project the hub displacement onto the line to the corner.
        let corner = vec2(half, 242.);
        let travel = corner.normalize().dot(vec2(139., 80. + HUB));
        let s = s
            .min((corner.length() - radius - 5.) / (travel + 119.))
            .max(0.15);
        let ground = -242. + 80. * s;
        Self {
            scale: s,
            mill: vec2(-half + 139. * s, ground),
            barn: vec2(half - 179. * s, ground - 7. * s),
            mare: vec2(half - 157. * s, -306.),
            orbit: SkyOrbit::new(half, radius, 175.),
        }
    }
}

const HUB: f32 = 163.;
fn ease(u: f32) -> f32 {
    let x = u.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
fn gust(x: f32, t: f32, win: f32, calm: f32) -> f32 {
    let front = (win - 0.37 - x * 0.0017) / 0.76;
    let wave = (1. - front.abs()).max(0.) * ease(win * 3.) * ease((2.6 - win) * 3.);
    (1. - calm)
        * (0.46
            + 0.19 * (t * 1.8 - x * 0.011).sin()
            + 0.09 * (t * 3.5 - x * 0.021).sin()
            + wave * 1.1)
}

#[allow(clippy::too_many_arguments)]
fn animate(
    time: Res<Time>,
    clock: Res<GameClockState>,
    game: Res<GameLoopState>,
    layout: Res<LayoutState>,
    mut state: ResMut<FarmState>,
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
    let elapsed = game.phase_elapsed;
    let win = if game.phase == GameLoopPhase::Celebrating {
        elapsed
    } else {
        0.
    };
    let miss = if game.phase == GameLoopPhase::ShowingCorrection {
        elapsed
    } else {
        0.
    };
    let calm = ease(miss * 1.5) * ease(3.6 - miss);
    let glow = (win.min(2.6) * PI / 2.6).sin().max(0.);
    let target = gust(0., t, win, calm);
    let dt = time.delta_secs();
    state.speed += (target - state.speed) * (1. - (-2.2 * dt).exp());
    state.angle = (state.angle - state.speed * dt).rem_euclid(2. * PI);
    let rotation = state.angle;
    state.chaff = frame.mill + vec2(-22., -31.) * s;
    let Some(stage) = &state.stage else { return };
    let day = d.daylight_factor;
    let sun_alpha = SkyOrbit::opacity(d.sun);
    let moon_alpha = SkyOrbit::opacity(d.moon);
    let lamps = ease(1. - day) * (0.96 + 0.04 * (t * 5.).sin());
    for (h, a) in [(&stage.sun, sun_alpha), (&stage.lamps, lamps)] {
        let color = Color::srgba(1., 1., 1., a);
        if mat.color.get(h).is_some_and(|m| m.color != color)
            && let Some(mut m) = mat.color.get_mut(h)
        {
            m.color = color;
        }
    }
    let sky = COZY_FARM_SKY_PALETTE.evaluate_uniform(
        d,
        t,
        glow,
        SKY_W,
        SKY_H,
        orbit.radii.x,
        orbit.radii.y,
        orbit.horizon - SKY_CENTER_Y,
    );
    for (i, h) in stage.materials.iter().enumerate() {
        if let Some(mut m) = mat.materials.get_mut(h) {
            m.sky = sky;
            m.light = vec4(d.sun.azimuth_x, d.weights.morning, d.weights.evening, lamps);
            m.surface = vec4(i as f32, s, half, frame.mill.y);
            m.wind = vec4(rotation, win, calm, HUB);
        }
    }
    if moon_alpha > 0.
        && let Some(mut m) = mat.moon.get_mut(&stage.moon)
    {
        m.data.params = vec4(moon_alpha, t, day, glow);
    }
    let pose = horse::pose(t, glow);
    use Layer::*;
    for (&layer, mut tr, mut visibility) in &mut layers {
        let mut scale = Vec2::splat(s);
        let mut angle = 0.;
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
            Hills => {
                scale = Vec2::ONE;
                Vec2::ZERO
            }
            Field => {
                scale = Vec2::ONE;
                vec2(0., -232.)
            }
            Tower => frame.mill,
            Rotor => {
                angle = rotation;
                frame.mill + Vec2::Y * HUB * s
            }
            Barn | Lantern => frame.barn,
            Tree => frame.barn + vec2(137., -20.) * s,
            Fence => vec2(half - 157. * s, -295. + 26. * s),
            Body => frame.mare,
            Tail => {
                angle = pose.tail;
                frame.mare + horse::DOCK * s
            }
            Neck => {
                angle = pose.neck;
                frame.mare + horse::SHOULDER * s
            }
            Jaw => {
                angle = pose.head + 0.032 * pose.chew;
                frame.mare + pose.poll * s
            }
            Head => {
                angle = pose.head;
                frame.mare + pose.poll * s
            }
            Ear => {
                angle = pose.head + pose.flick;
                frame.mare + pose.poll * s
            }
            Sheaf(i) => {
                let side = if i < 5 { -1. } else { 1. };
                let offset = (i % 5) as f32;
                let distance = if side < 0. {
                    [23., 94., 159., 421., 503.][i] * s
                } else {
                    (34. + offset * 82.) * s
                };
                let base = half - distance;
                let x = side * base;
                show = base > 25. && (side < 0. || offset > 2. || offset == 0.);
                scale = Vec2::splat((0.34 + s * 0.66) * (1. - offset * 0.073));
                angle = -gust(x + half, t, (win - 0.32).max(0.), calm) * 0.14
                    + 0.055 * (i as f32 * 47.).sin();
                vec2(x, -370.)
            }
            Flower(side) => {
                scale = Vec2::splat(0.55 + 0.45 * s);
                scale.x *= -side;
                angle = -gust(half * (1. + side), t, win, calm) * 0.06;
                vec2(half * side, -362.)
            }
            Bee(i) => {
                let side = 2. * i as f32 - 1.;
                show = day > 0.35;
                scale *= ease((day - 0.35) * 3.);
                let u = t * 1.34 + side;
                angle = 0.41 * (u * 3.).sin();
                vec2(
                    side * (half - (94. + 36. * u.sin()) * (0.55 + 0.45 * s)),
                    -310. + 9. * (u * 2.).cos() + 2. * (u * 11.).sin(),
                )
            }
            Moth(i) => {
                show = lamps > 0.01;
                let u = t * 2. + 3. * i as f32;
                angle = u.sin();
                scale.y *= 0.24 + 0.76 * (t * 13.).cos().abs();
                frame.barn + (landscape::LAMP + vec2(u.cos() * 22., (u * 1.67).sin() * 14.)) * s
            }
            Straw => {
                show = miss > 0. && miss < 2.4;
                let q = ease(miss / 1.65);
                angle = (1. - q) * miss * 4.;
                scale *= ease((2.4 - miss) * 2.);
                frame.mill
                    + vec2(
                        19. + 37. * q + 8. * (miss * 5.).sin() * (1. - q),
                        28. - 96. * q,
                    ) * s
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
    fn farm_is_portable_wgsl() {
        use naga::valid::{Capabilities, ValidationFlags, Validator};
        let source = include_str!("cozy_farm/farm.wgsl");
        assert!(!source.contains("#import") && !source.contains("pow("));
        let module = naga::front::wgsl::parse_str(source).unwrap();
        Validator::new(ValidationFlags::all(), Capabilities::empty())
            .validate(&module)
            .unwrap();
    }

    #[test]
    fn terrain_texture_scales_avoid_axis_streaks() {
        // Long, thin samples suit timber, but turn the repeating tile into
        // stripes on slopes and fields. Allow more stretch for upright blades.
        let source = include_str!("cozy_farm/farm.wgsl");
        for name in ["fn hills(", "fn crop("] {
            let body = source
                .split_once(name)
                .unwrap()
                .1
                .split_once('}')
                .unwrap()
                .0;
            let compact: String = body.split_whitespace().collect();
            let mut scales = compact.split("*vec2f(").skip(1).peekable();
            assert!(scales.peek().is_some(), "missing texture scales in {name}");
            for scale in scales {
                let (x, y) = scale.split_once(')').unwrap().0.split_once(',').unwrap();
                let x = x.parse::<f32>().unwrap().abs();
                let y = y.parse::<f32>().unwrap().abs();
                assert!(
                    x > 0. && y > 0. && x <= 2.2 * y && y <= 1.6 * x,
                    "stretched terrain texture in {name}: {x} x {y}"
                );
            }
        }
    }

    #[test]
    fn lights_clear_the_clock_as_the_panel_opens() {
        crate::orbit::check_clearance(|half, r| Framing::new(half, r).orbit);
    }

    #[test]
    fn sails_and_mare_fit_beside_the_clock() {
        for half in [240.0_f32, 288., 345., 360., 480., 576., 860.] {
            for factor in [0.5, 1., 1.2] {
                let radius = half.min(360.) * 0.82 * factor;
                let frame = Framing::new(half, radius);
                let s = frame.scale;
                let axle = frame.mill + Vec2::Y * HUB * s;
                assert!(axle.length() > radius + 119. * s);
                assert!(axle.x.abs() + 119. * s < half);
                // Check the poll and the lower lip through a full grazing cycle.
                for i in 0..140 {
                    let pose = horse::pose(i as f32 * 0.1, 0.);
                    let lip = pose.poll + Vec2::from_angle(pose.head).rotate(vec2(-18., -39.));
                    assert!(lip.y > -4.);
                    for p in [pose.poll, lip] {
                        let point = frame.mare + p * s;
                        assert!(point.length() > radius + 14. * s);
                        assert!(point.x.abs() + 14. * s < half);
                    }
                }
            }
        }
    }

    #[test]
    fn success_gust_crosses_the_field_and_correction_calms_it() {
        for x in [0., 300., 700., 1000.] {
            let peak = 0.37 + x * 0.0017;
            assert!(gust(x, 1., peak, 0.) > gust(x, 1., 0., 0.) + 1.);
            assert_eq!(gust(x, 1., peak, 1.), 0.);
            assert_eq!(gust(x, 1., 2.6, 0.), gust(x, 1., 0., 0.));
        }
    }
}
