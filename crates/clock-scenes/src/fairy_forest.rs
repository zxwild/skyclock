//! Spring under the old oak. Recurring layers are built once, then positioned
//! from the visible width of the scene and the current clock radius.
mod doe;
mod plants;
mod spring;
mod woodland;
use crate::art::{self, Art, hash};
use crate::desert_shaders::DesertMoonMaterial;
use crate::forest_shaders::ForestMaterial;
use crate::orbit::{MOON_RADIUS, SkyOrbit};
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

pub const FAIRY_FOREST_SCENE_ID: &str = "fairy_forest";

const SKY_W: f32 = 1920.;
const SKY_H: f32 = 532.;
const SKY_CENTER_Y: f32 = 102.;

pub const FAIRY_FOREST_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.28, 0.50, 0.74],
    zenith_day: [0.25, 0.56, 0.76],
    zenith_evening: [0.26, 0.14, 0.46],
    zenith_night: [0.03, 0.05, 0.17],
    horizon_morning: [0.98, 0.80, 0.62],
    horizon_day: [0.91, 0.95, 0.73],
    horizon_evening: [0.88, 0.44, 0.54],
    horizon_night: [0.14, 0.29, 0.40],
    sun_glow_morning: [1.0, 0.86, 0.52],
    sun_glow_day: [1.0, 0.96, 0.72],
    sun_glow_evening: [0.98, 0.52, 0.56],
    star_intensity: 1.0,
    heat_shimmer: 0.04,
    cloud_density: 0.36,
};

/// Cross-section of an ancient woodland oak with warm heartwood center, rich dark-oak numerals,
/// emerald oak-leaf hour hand, warm chestnut acorn minute hand, and glowing firefly second hand.
pub fn fairy_forest_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.32, 0.17, 0.084),
        bezel_metallic: 0.06,
        face_color: Color::srgb(0.98, 0.95, 0.85),
        inner_ring_color: Color::srgb(0.78, 0.64, 0.42),
        major_tick_color: Color::srgb(0.20, 0.12, 0.06),
        minor_tick_color: Color::srgb(0.50, 0.38, 0.24),
        hour_numeral_color: Color::srgb(0.18, 0.11, 0.05),
        minute_numeral_color: Color::srgb(0.98, 0.93, 0.76),
        hour_hand_color: Color::srgb(0.078, 0.32, 0.18),
        minute_hand_color: Color::srgb(0.49, 0.21, 0.073),
        second_hand_color: Color::srgb(0.96, 0.66, 0.14),
        hour_hand_hint_color: Color::srgb(0.16, 0.60, 0.28),
        minute_hand_hint_color: Color::srgb(0.76, 0.38, 0.12),
        second_hand_hint_color: Color::srgb(0.96, 0.70, 0.16),
        center_cap_color: Color::srgb(0.76, 0.52, 0.18),
        hour_sector_color: Color::srgba(0.36, 0.86, 0.52, 0.30),
        minute_arc_color: Color::srgba(0.98, 0.76, 0.24, 0.36),
        spin_glint_color: Color::srgba(0.72, 1.0, 0.78, 0.86),
    }
}

/// World 8: Enchanted Fairy Forest & Bioluminescent Mushroom Glade.
pub struct FairyForestScenePlugin;

impl ClockScenePlugin for FairyForestScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(FAIRY_FOREST_SCENE_ID),
            title_i18n_key: "scene-fairy_forest-title".to_string(),
            description_i18n_key: "scene-fairy_forest-desc".to_string(),
            music_profile_id: "fairy_forest".to_string(),
            accent_rgb: [0.34, 0.78, 0.54],
        }
    }

    fn build_scene(&self, app: &mut App) {
        crate::sampling::install(app);
        app.init_resource::<Assets<DesertMoonMaterial>>()
            .init_resource::<Assets<ForestMaterial>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<ForestState>()
            .add_systems(
                Update,
                (
                    spawn,
                    animate.after(clock_engine::viewport::sync_viewports_and_clock_scale),
                )
                    .chain()
                    .run_if(in_forest),
            )
            .add_systems(
                PostUpdate,
                feedback
                    .run_if(in_forest)
                    .before(crate::particles::ParticleSpawnSet),
            );
    }
}

fn in_forest(scene: Res<ActiveScene>) -> bool {
    scene.current.as_str() == FAIRY_FOREST_SCENE_ID
}

#[derive(Resource, Default)]
struct ForestState {
    stage: Option<Stage>,
    spring: Vec2,
}

#[derive(SystemParam)]
struct Paints<'w> {
    color: ResMut<'w, Assets<ColorMaterial>>,
    images: ResMut<'w, Assets<Image>>,
    materials: ResMut<'w, Assets<ForestMaterial>>,
    moon: ResMut<'w, Assets<DesertMoonMaterial>>,
}

fn feedback(
    state: Res<ForestState>,
    mut answers: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    for ev in answers.read() {
        if ev.evaluation.is_correct {
            bursts.write(ParticleBurstMessage {
                origin: state.spring + Vec2::Y * 22.,
                spread: vec2(34., 12.),
                count: 20,
                shape: ParticleShape::Circle,
                colors: vec![Color::srgb(1., 0.85, 0.28), Color::srgb(0.86, 1., 0.52)],
                speed_min: 55.,
                speed_max: 103.,
                angle_min_rad: 1.14,
                angle_max_rad: 2.21,
                gravity: vec2(-5., -26.),
                lifetime_min: 1.45,
                lifetime_max: 2.42,
                start_scale: 0.39,
                end_scale: 0.08,
                z_depth: 3.,
            });
        }
    }
}

#[derive(Component, Clone, Copy)]
enum Layer {
    Sky,
    Sun,
    Moon,
    Grove,
    Floor,
    Oak,
    Birch,
    Canopy(f32),
    Spring,
    Doe,
    Neck,
    Head,
    Ear(f32),
    Bank(f32),
    Leaf,
    Fly(i32),
}

// The discriminants match the shader branches in forest.wgsl.
#[derive(Clone, Copy)]
enum Paint {
    Sky = 0,
    FarWood,
    FarLeaves,
    MidWood,
    MidLeaves,
    Floor,
    Oak,
    Birch,
    Leaves,
    Stone,
    Gills,
    Stream,
    Fur,
}
enum Surface {
    Forest(Paint),
    Moon,
    Color(Handle<ColorMaterial>),
}

struct Stage {
    layers: Vec<(Layer, Handle<Mesh>, Surface)>,
    materials: [Handle<ForestMaterial>; Paint::Fur as usize + 1],
    moon: Handle<DesertMoonMaterial>,
    sun: Handle<ColorMaterial>,
}

fn canvas(w: f32, h: f32) -> Mesh {
    Mesh::from(Rectangle::new(w, h))
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1f32; 4]; 4])
}

impl Stage {
    fn new(meshes: &mut Assets<Mesh>, mat: &mut Paints) -> Self {
        let sun = mat.color.add(ColorMaterial {
            alpha_mode: bevy::sprite_render::AlphaMode2d::Blend,
            ..default()
        });
        let tile = mat.images.add(crate::weather::tile());
        let plants = mat.images.add(plants::atlas());
        let materials = std::array::from_fn(|_| {
            mat.materials.add(ForestMaterial {
                sky: DiurnalSkyMaterial::default().data,
                scene: Vec4::ZERO,
                light: Vec4::ZERO,
                ripple: Vec4::ZERO,
                cover: Vec4::ZERO,
                tile: tile.clone(),
                plants: plants.clone(),
            })
        });
        use Surface::Forest;
        let mut layers = vec![(
            Layer::Sky,
            meshes.add(canvas(SKY_W, SKY_H)),
            Forest(Paint::Sky),
        )];
        for (near, bark, leaves) in [
            (false, Paint::FarWood, Paint::FarLeaves),
            (true, Paint::MidWood, Paint::MidLeaves),
        ] {
            let (trees, crowns) = woodland::grove(near);
            layers.push((Layer::Grove, meshes.add(trees), Forest(bark)));
            layers.push((Layer::Grove, meshes.add(crowns), Forest(leaves)));
        }
        layers.push((
            Layer::Floor,
            meshes.add(canvas(SKY_W, 280.)),
            Forest(Paint::Floor),
        ));
        layers.push((
            Layer::Grove,
            meshes.add(spring::clearing()),
            Forest(Paint::Leaves),
        ));
        for (layer, (trunk, crown), wood) in [
            (Layer::Birch, woodland::birches(), Paint::Birch),
            (Layer::Oak, woodland::oak(), Paint::Oak),
            (Layer::Canopy(-1.), woodland::canopy(false), Paint::Oak),
            (Layer::Canopy(1.), woodland::canopy(true), Paint::Oak),
        ] {
            layers.push((layer, meshes.add(trunk), Forest(wood)));
            layers.push((layer, meshes.add(crown), Forest(Paint::Leaves)));
        }
        // The clearing above the clock remains readable between the branches.
        layers.push((
            Layer::Sun,
            meshes.add(art::sun()),
            Surface::Color(sun.clone()),
        ));
        layers.push((
            Layer::Moon,
            meshes.add(Rectangle::from_size(Vec2::splat(4. * MOON_RADIUS))),
            Surface::Moon,
        ));
        let (rocks, moss) = spring::banks();
        layers.push((Layer::Spring, meshes.add(rocks), Forest(Paint::Stone)));
        layers.push((Layer::Spring, meshes.add(moss), Forest(Paint::Leaves)));
        layers.push((
            Layer::Spring,
            meshes.add(spring::cascade()),
            Forest(Paint::Stream),
        ));
        let ear = meshes.add(doe::ear());
        for (layer, mesh) in [
            (Layer::Doe, meshes.add(doe::body())),
            (Layer::Neck, meshes.add(doe::neck())),
            (Layer::Ear(-1.), ear.clone()),
            (Layer::Head, meshes.add(doe::head())),
            (Layer::Ear(1.), ear),
        ] {
            layers.push((layer, mesh, Forest(Paint::Fur)));
        }
        layers.push((
            Layer::Leaf,
            meshes.add(spring::leaf()),
            Forest(Paint::Stone),
        ));
        for side in [-1., 1.] {
            let (stones, grass, glow) = spring::foreground(side > 0.);
            for (mesh, paint) in [
                (stones, Paint::Stone),
                (grass, Paint::Leaves),
                (glow, Paint::Gills),
            ] {
                layers.push((Layer::Bank(side), meshes.add(mesh), Forest(paint)));
            }
        }
        let mut fly = Art::default();
        fly.disc(Vec2::ZERO, Vec2::splat(13.), 0xfaff63, 0.31, 0.);
        fly.disc(Vec2::ZERO, Vec2::splat(5.2), 0xdffb61, 0.86, 0.);
        fly.oval(0., 0., 1.6, 1.9, 0xfffed3);
        let fly = meshes.add(fly.mesh());
        for i in 0..13 {
            layers.push((Layer::Fly(i), fly.clone(), Forest(Paint::Gills)));
        }
        Self {
            layers,
            materials,
            moon: mat.moon.add(DesertMoonMaterial::default()),
            sun,
        }
    }
}
fn spawn(
    mut commands: Commands,
    mut events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mat: Paints,
    mut state: ResMut<ForestState>,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
) {
    if !events.read().any(|e| e.0.as_str() == FAIRY_FOREST_SCENE_ID) {
        return;
    }
    *theme = fairy_forest_clock_theme();
    *extras = ClockVisualExtras {
        hand_style: ClockHandStyle::OakLeaf,
        dial_style: ClockDialStyle::OakWoodland,
        night_face_backlight: LinearRgba::rgb(0.39, 0.31, 0.19),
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
            Surface::Forest(i) => e.insert(MeshMaterial2d(stage.materials[*i as usize].clone())),
            Surface::Color(c) => e.insert(MeshMaterial2d(c.clone())),
        };
    }
}

struct Framing {
    half: f32,
    scale: f32,
    spring: Vec2,
    doe: Vec2,
    size: f32,
    orbit: SkyOrbit,
}

impl Framing {
    fn new(half: f32, r: f32) -> Self {
        let scale = ((half - r + 166.) / 381.).clamp(0.42, 1.19);
        // Fit the upper left corner of the alert silhouette in the gap
        // between the circular rim and the bottom right of the viewport.
        let corner = vec2(half, 287.);
        let reach = vec2(217., 208.);
        let dot = corner.dot(reach);
        let gap = corner.length_squared() - (1.04 * r + 7.).powi(2);
        let size = ((dot - (dot * dot - gap * reach.length_squared()).max(0.).sqrt())
            / reach.length_squared())
        .clamp(0.24, 1.3);
        Self {
            half,
            scale,
            spring: vec2(-half + 204. * scale, -283.),
            doe: vec2(half - 112. * size, -287. + 49. * size),
            size,
            orbit: SkyOrbit::new(half, r, 133.),
        }
    }

    fn leaf(&self, age: f32) -> Vec2 {
        let u = (age / CONTACT).min(1.);
        let drift = (age - CONTACT).max(0.);
        let offset = vec2((1. - u) * (-131. + 52. * (9. * u).sin()), (1. - u) * 192.);
        self.landing() + self.scale * (offset + vec2(9. * drift, -drift))
    }

    fn landing(&self) -> Vec2 {
        self.spring + vec2(48. * self.scale, -28.)
    }
}

const CONTACT: f32 = 1.04;

#[allow(clippy::too_many_arguments)]
fn animate(
    time: Res<Time>,
    clock: Res<GameClockState>,
    game: Res<GameLoopState>,
    layout: Res<LayoutState>,
    mut state: ResMut<ForestState>,
    mut mat: Paints,
    mut layers: Query<(&Layer, &mut Transform, &mut Visibility)>,
) {
    let t = time.elapsed_secs();
    let d = &clock.diurnal;
    let view = layout.frame.scene_viewport;
    let half = WORLD_HEIGHT * 0.5 * view.width / view.height.max(1.);
    let radius = layout.clock_world_scale * BASE_CLOCK_DIAMETER * 0.5;
    let frame = Framing::new(half, radius);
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
    let glow = (win.min(2.6) * std::f32::consts::PI / 2.6).sin().max(0.);
    let landing = frame.landing();
    let pose = doe::pose(t, win);
    state.spring = frame.spring;
    let Some(stage) = &state.stage else { return };
    let day = d.daylight_factor;
    let night = (1. - day).powi(2);
    let sun_alpha = SkyOrbit::opacity(d.sun);
    let moon_alpha = SkyOrbit::opacity(d.moon);
    let sky = FAIRY_FOREST_SKY_PALETTE.evaluate_uniform(
        d,
        t,
        glow,
        SKY_W,
        SKY_H,
        orbit.radii.x,
        orbit.radii.y,
        orbit.horizon - SKY_CENTER_Y,
    );
    // Only cull the inscribed area. Allow extra room for perspective and
    // gimbal motion while spinning, celebrating and settling after a turn.
    let mask = if game.phase == GameLoopPhase::AwaitingAnswer && game.phase_elapsed > 0.32 {
        0.93
    } else {
        0.73
    };
    let gold = Vec3::ONE
        + d.weights.morning * vec3(0.48, -0.13, -0.42)
        + d.weights.evening * vec3(0.73, -0.28, -0.61);
    let tint = vec3(0.066, 0.145, 0.34).lerp(gold, day);
    let cover = tint.extend((radius * mask).powi(2));
    for (i, h) in stage.materials.iter().enumerate() {
        if let Some(mut m) = mat.materials.get_mut(h) {
            m.sky = sky;
            m.cover = cover;
            m.scene = vec4(i as f32, frame.half, frame.spring.x, s);
            m.light = vec4(d.sun.azimuth_x, d.weights.morning, d.weights.evening, night);
            m.ripple = vec4(landing.x, landing.y, miss - CONTACT, glow);
        }
    }
    let color = Color::srgba(1., 1., 1., sun_alpha);
    if mat.color.get(&stage.sun).is_some_and(|m| m.color != color)
        && let Some(mut m) = mat.color.get_mut(&stage.sun)
    {
        m.color = color;
    }
    if moon_alpha > 0.
        && let Some(mut m) = mat.moon.get_mut(&stage.moon)
    {
        m.data.params = vec4(moon_alpha, t, day, glow);
    }
    use Layer::*;
    for (&layer, mut tr, mut vis) in &mut layers {
        let mut angle = 0.;
        let mut scale = Vec2::ONE;
        let mut show = true;
        let p = match layer {
            Sky => vec2(0., SKY_CENTER_Y),
            Sun | Moon => {
                let (body, alpha) = if matches!(layer, Sun) {
                    (d.sun, sun_alpha)
                } else {
                    (d.moon, moon_alpha)
                };
                let point = orbit.position(body);
                show = alpha > 0.;
                scale *= orbit.scale(point);
                point
            }
            Grove => Vec2::ZERO,
            Floor => vec2(0., -224.),
            Oak => {
                scale.x = s;
                vec2(-half, 0.)
            }
            Birch => {
                scale.x = -s;
                vec2(half, 0.)
            }
            Canopy(side) => {
                scale = vec2(-side * s, 0.7 + 0.3 * s);
                angle = 0.014 * (0.83 * t + side).sin();
                vec2(half * side, 364.)
            }
            Spring => {
                scale *= s;
                frame.spring
            }
            Bank(side) => {
                let k = (0.26 + 0.72 * s).min(1.07);
                scale = vec2(-side * k, k);
                vec2(side * half, -360.)
            }
            Doe | Neck | Ear(_) | Head => {
                scale *= frame.size;
                let joint = match layer {
                    Doe => Vec2::ZERO,
                    Neck => {
                        angle = pose.neck;
                        doe::SHOULDER
                    }
                    Ear(side) => {
                        angle = pose.tilt * 0.37 - 0.39 * side + pose.flick * side;
                        pose.poll + Vec2::from_angle(pose.tilt).rotate(vec2(2. * side, 5.))
                    }
                    _ => {
                        angle = pose.tilt;
                        pose.poll
                    }
                };
                frame.doe + joint * frame.size
            }
            Leaf => {
                show = miss > 0. && miss < 2.6;
                let u = (miss / CONTACT).min(1.);
                angle = (1. - u) * 0.88 * (8. * u).cos();
                scale *= s * (miss * 6.).min(1.) * ((2.6 - miss) * 2.).clamp(0., 1.);
                scale.y *= 0.42 + 0.58 * (1. - u);
                frame.leaf(miss)
            }
            Fly(i) => {
                let phase = hash(i + 27) * std::f32::consts::TAU;
                let pulse = (phase + t * (1.06 + hash(i + 45))).sin() * 0.5 + 0.5;
                scale *= (0.29 + 0.71 * s) * (0.18 + 0.89 * pulse);
                show = night + glow > 0.026;
                let x = if i % 3 == 0 {
                    half - 36. * s
                } else {
                    -half + 68. * s
                };
                vec2(
                    x + if i % 3 == 0 { -1. } else { 1. }
                        * s
                        * (151. * hash(i + 314) + 19. * (0.8 * t + phase).sin()),
                    // Keep the near bank clear of lights around the doe's eyes.
                    (if i % 3 == 0 {
                        -47. + 86. * hash(i + 44)
                    } else {
                        -247. + 195. * hash(i + 44)
                    }) + 17. * (0.7 * t + phase).cos()
                        + glow * 64.,
                )
            }
        };
        vis.set_if_neq(if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if show {
            let z = tr.translation.z;
            tr.set_if_neq(Transform {
                translation: p.extend(z),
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
    fn both_lights_clear_the_dial_across_the_size_matrix() {
        crate::orbit::check_clearance(|half, r| Framing::new(half, r).orbit);
    }

    #[test]
    fn doe_keeps_her_feet_planted_and_raises_her_head() {
        let grazing = doe::pose(2., 0.);
        let alert = doe::pose(2., 1.);
        assert!(alert.poll.y > grazing.poll.y + 80.);
        for step in 0..240 {
            let pose = doe::pose(step as f32 / 12., (step % 60) as f32 / 24.);
            assert!(((pose.poll - doe::SHOULDER).length() - vec2(48., 37.).length()).abs() < 0.001);
        }
    }

    #[test]
    fn grass_bank_and_spring_clear_the_clock_in_answer_mode() {
        for half in [240.0_f32, 288., 320., 360., 384., 480., 576., 688., 860.] {
            for zoom in (50..=120).step_by(5) {
                let r = half.min(360.) * 0.82 * zoom as f32 / 100.;
                let f = Framing::new(half, r);
                let ear = f.doe + vec2(-105., 159.) * f.size;
                assert!(ear.length() > r);
                assert!(f.doe.x + 57. * f.size < half);
                assert_eq!(f.leaf(CONTACT), f.landing());
                assert!(f.landing().length() > r + 12.);
                for step in 0..78 {
                    let leaf = f.leaf(step as f32 / 30.);
                    assert!(leaf.x.abs() + 21. * f.scale < half);
                    assert!(leaf.length() > r, "{half} {zoom} {step}");
                }
                assert!(f.spring.x > -half + 40.);
                assert!(f.spring.length() > r);
            }
        }
    }
}
