//! A split-level view across the shallows of a tropical reef.
mod life;
mod reef;
mod water;
pub use reef::{build_coral_branch_mesh, build_kelp_ribbon_mesh};

use crate::art::{self, Art, hash};
use crate::orbit::{COASTAL_RADIUS, SkyOrbit};
use bevy::ecs::system::SystemParam;
use std::f32::consts::{PI, TAU};

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use clock_core::{SceneId, SceneMetadata};
use clock_engine::resources::{
    AnswerEvaluatedMessage, ClockDialStyle, ClockHandStyle, ClockTheme, ClockVisualExtras,
    GameClockState, SpawnSceneMessage,
};
use clock_engine::scene_plugin::{ActiveScene, CelestialDisc, ClockScenePlugin, SceneRoot};
use clock_engine::viewport::{BASE_CLOCK_DIAMETER, LayoutState, SCENE_2D_LAYER, WORLD_HEIGHT};

use crate::aquarium_shaders::{
    AquariumCoralMaterial, AquariumCoralUniform, AquariumSandMaterial, AquariumSandUniform,
    AquariumWaterMaterial, AquariumWaterUniform,
};
use crate::desert_shaders::DesertMoonMaterial;
use crate::particles::{ParticleBurstMessage, ParticleShape};
use crate::sky_shader::{DiurnalSkyPalette, blend_phase_color};

pub const AQUARIUM_SCENE_ID: &str = "aquarium";

/// The sky above the reef also colors the reflections along the waterline.
pub const AQUARIUM_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.34, 0.62, 0.88],
    zenith_day: [0.16, 0.60, 0.94],
    zenith_evening: [0.30, 0.22, 0.54],
    zenith_night: [0.04, 0.09, 0.24],
    horizon_morning: [0.99, 0.78, 0.58],
    horizon_day: [0.76, 0.94, 1.00],
    horizon_evening: [0.98, 0.52, 0.38],
    horizon_night: [0.10, 0.20, 0.40],
    sun_glow_morning: [1.0, 0.86, 0.52],
    sun_glow_day: [1.0, 0.96, 0.70],
    sun_glow_evening: [1.0, 0.56, 0.34],
    star_intensity: 1.0,
    heat_shimmer: 0.0,
    cloud_density: 0.40,
};

/// Mother-of-pearl & sea-glass turquoise porthole clock theme paired with Aquarium View.
pub fn aquarium_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.065, 0.27, 0.34),
        bezel_metallic: 0.54,
        face_color: Color::srgb(0.97, 0.987, 0.96),
        inner_ring_color: Color::srgb(0.69, 0.84, 0.83),
        major_tick_color: Color::srgb(0.06, 0.20, 0.36),
        minor_tick_color: Color::srgb(0.32, 0.52, 0.64),
        hour_numeral_color: Color::srgb(0.06, 0.19, 0.34),
        minute_numeral_color: Color::srgb(0.96, 0.98, 1.0),
        hour_hand_color: Color::srgb(0.07, 0.22, 0.42),
        minute_hand_color: Color::srgb(0.025, 0.49, 0.56),
        second_hand_color: Color::srgb(0.96, 0.38, 0.24),
        hour_hand_hint_color: Color::srgb(0.92, 0.36, 0.24),
        minute_hand_hint_color: Color::srgb(0.08, 0.64, 0.78),
        second_hand_hint_color: Color::srgb(0.18, 0.74, 0.50),
        center_cap_color: Color::srgb(0.96, 0.80, 0.32),
        hour_sector_color: Color::srgba(0.98, 0.66, 0.28, 0.32),
        minute_arc_color: Color::srgba(0.14, 0.72, 0.86, 0.38),
        spin_glint_color: Color::srgba(0.76, 0.98, 1.0, 0.86),
    }
}

pub struct AquariumScenePlugin;

impl ClockScenePlugin for AquariumScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(AQUARIUM_SCENE_ID),
            title_i18n_key: "scene-aquarium-title".to_string(),
            description_i18n_key: "scene-aquarium-desc".to_string(),
            music_profile_id: "aquarium".to_string(),
            accent_rgb: [0.18, 0.70, 0.82],
        }
    }

    fn build_scene(&self, app: &mut App) {
        crate::sampling::install(app);
        app.init_resource::<AquariumState>()
            .init_resource::<Assets<DesertMoonMaterial>>()
            .init_resource::<Assets<AquariumWaterMaterial>>()
            .init_resource::<Assets<AquariumSandMaterial>>()
            .init_resource::<Assets<AquariumCoralMaterial>>()
            .init_resource::<Assets<Image>>()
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
    scene.current.as_str() == AQUARIUM_SCENE_ID
}

#[derive(SystemParam)]
struct Paints<'w> {
    water: ResMut<'w, Assets<AquariumWaterMaterial>>,
    sand: ResMut<'w, Assets<AquariumSandMaterial>>,
    coral: ResMut<'w, Assets<AquariumCoralMaterial>>,
    colors: ResMut<'w, Assets<ColorMaterial>>,
    moons: ResMut<'w, Assets<DesertMoonMaterial>>,
    images: ResMut<'w, Assets<Image>>,
}

#[derive(Resource, Default)]
struct AquariumState {
    stage: Option<Stage>,
    burst: f32,
    ripple: f32,
    anchor: f32,
}

#[derive(Clone, Copy)]
enum Motion {
    Fixed,
    Sun,
    Moon,
    Island(f32),
    Bank(f32),
    Frond(f32, f32),
    Shoal(f32),
    Fish(usize, bool),
    Jelly(f32),
    Bubbles(f32, f32),
}

// The indices select shading in aquarium_coral.wgsl.
#[derive(Clone, Copy)]
enum Surface {
    Coast,
    Far,
    Rock,
    Grass,
    Coral,
    Bell,
    Air,
    Silver,
    Clown,
    Tang,
    Butterfly,
}

#[derive(Clone, Copy)]
enum Paint {
    Sky,
    Sun,
    Moon,
    Sea,
    Sand(usize),
    Reef(Surface),
}

#[derive(Component, Clone, Copy)]
struct Part {
    motion: Motion,
    offset: Vec2,
}
struct Stage {
    parts: Vec<(Part, Handle<Mesh>, Paint)>,
    water: [Handle<AquariumWaterMaterial>; 2],
    sand: [Handle<AquariumSandMaterial>; 2],
    coral: [Handle<AquariumCoralMaterial>; Surface::Butterfly as usize + 1],
    moon: Handle<DesertMoonMaterial>,
    sun: Handle<ColorMaterial>,
}
const WIDTH: f32 = 2000.;
const SKY_Y: f32 = 251.;
const SKY_H: f32 = 226.;
const SURFACE: f32 = 170.;

impl Stage {
    fn new(meshes: &mut Assets<Mesh>, m: &mut Paints) -> Self {
        let flow = m.images.add(crate::ocean::flow_map());
        let mut parts = Vec::new();
        let mut add =
            |motion, offset, mesh, paint| parts.push((Part { motion, offset }, mesh, paint));
        use Motion::*;
        use Paint::Reef;
        use Surface::*;
        let zero = Vec2::ZERO;
        add(
            Fixed,
            vec2(0., SKY_Y),
            meshes.add(Rectangle::new(WIDTH, SKY_H)),
            Paint::Sky,
        );
        add(Sun, zero, meshes.add(art::sun()), Paint::Sun);
        add(
            Moon,
            zero,
            meshes.add(Rectangle::from_length(COASTAL_RADIUS * 4.)),
            Paint::Moon,
        );
        for side in [-1., 1.] {
            add(
                Island(side),
                zero,
                meshes.add(reef::island(side)),
                Reef(Coast),
            );
        }
        add(
            Fixed,
            vec2(0., -40.),
            meshes.add(Rectangle::new(WIDTH, 480.)),
            Paint::Sea,
        );
        add(Fixed, zero, meshes.add(reef::distance()), Reef(Far));
        for i in 0..2 {
            add(Fixed, zero, meshes.add(water::bank(i)), Paint::Sand(i));
        }
        let shoal = meshes.add(life::shoal());
        let bell = meshes.add(life::medusa());
        for side in [-1., 1.] {
            add(Shoal(side), zero, shoal.clone(), Reef(Silver));
            add(Jelly(side), zero, bell.clone(), Reef(Bell));
        }
        let bubbles = meshes.add(life::bubbles());
        let grass = meshes.add(build_kelp_ribbon_mesh(14., 124., 11., 14));
        for side in [-1., 1.] {
            for i in 0..3 {
                add(
                    Frond(side, i as f32),
                    vec2(26. + i as f32 * 15., 71.),
                    grass.clone(),
                    Reef(Grass),
                );
            }
            let (base, fan, front) = reef::garden(side);
            add(Bank(side), zero, meshes.add(base), Reef(Rock));
            add(Bank(side), zero, meshes.add(fan), Reef(Coral));
            add(Bank(side), zero, meshes.add(front), Reef(Rock));
            for i in [0., 0.5] {
                add(Bubbles(side, i), zero, bubbles.clone(), Reef(Air));
            }
        }
        for (i, kind) in [Clown, Tang, Butterfly].into_iter().enumerate() {
            add(Fish(i, true), zero, meshes.add(life::tail(i)), Reef(Silver));
            add(Fish(i, false), zero, meshes.add(life::fish(i)), Reef(kind));
        }
        Self {
            parts,
            water: std::array::from_fn(|_| {
                m.water.add(AquariumWaterMaterial {
                    flow: flow.clone(),
                    ..default()
                })
            }),
            sand: std::array::from_fn(|_| {
                m.sand.add(AquariumSandMaterial {
                    flow: flow.clone(),
                    ..default()
                })
            }),
            coral: std::array::from_fn(|_| {
                m.coral.add(AquariumCoralMaterial {
                    flow: flow.clone(),
                    ..default()
                })
            }),
            moon: m.moons.add(DesertMoonMaterial::default()),
            sun: m.colors.add(ColorMaterial {
                alpha_mode: bevy::sprite_render::AlphaMode2d::Blend,
                ..default()
            }),
        }
    }
}

fn spawn(
    mut commands: Commands,
    mut events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut m: Paints,
    mut state: ResMut<AquariumState>,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
) {
    if !events.read().any(|e| e.0.as_str() == AQUARIUM_SCENE_ID) {
        return;
    }
    *theme = aquarium_clock_theme();
    *extras = ClockVisualExtras {
        dial_style: ClockDialStyle::AquariumPearl,
        hand_style: ClockHandStyle::Nautical,
        night_face_backlight: LinearRgba::rgb(0.31, 0.4, 0.48),
        ..default()
    };
    state.burst = 0.;
    state.ripple = 0.;
    let stage = state
        .stage
        .get_or_insert_with(|| Stage::new(&mut meshes, &mut m));
    for (i, (part, mesh, paint)) in stage.parts.iter().enumerate() {
        let mut e = commands.spawn((
            SceneRoot,
            *part,
            Mesh2d(mesh.clone()),
            Transform::from_xyz(0., 0., -20. + 0.2 * i as f32),
            RenderLayers::layer(SCENE_2D_LAYER),
        ));
        use Paint::*;
        match *paint {
            Sky => e.insert((
                Name::new("AquariumSceneRoot"),
                MeshMaterial2d(stage.water[0].clone()),
            )),
            Sea => e.insert(MeshMaterial2d(stage.water[1].clone())),
            Moon => e.insert((
                CelestialDisc(COASTAL_RADIUS),
                MeshMaterial2d(stage.moon.clone()),
            )),
            Sun => e.insert((
                CelestialDisc(art::SUN_RADIUS),
                MeshMaterial2d(stage.sun.clone()),
            )),
            Reef(surface) => e.insert(MeshMaterial2d(stage.coral[surface as usize].clone())),
            Sand(i) => e.insert(MeshMaterial2d(stage.sand[i].clone())),
        };
    }
}

struct Frame {
    half: f32,
    bank: f32,
    gap: f32,
    orbit: SkyOrbit,
}
impl Frame {
    fn new(half: f32, r: f32) -> Self {
        let gap = (half - r).max(0.);
        Self {
            half,
            bank: ((half - r * 0.57) / 410.).clamp(0.54, 1.16),
            gap,
            orbit: SkyOrbit::coastal(half, r, SURFACE + 4.),
        }
    }
    fn fish(&self, i: usize, t: f32) -> (Vec2, f32, f32) {
        let (side, y, size, phase) = [
            (-1., 29., 1., 0.),
            (1., 52., 1.14, 3.2),
            (-1., -74., 0.66, 1.2),
        ][i];
        let u = t * (0.46 + 0.05 * i as f32) + phase;
        // Use the opening above or below the rim in a narrow viewport.
        let lift = (1. - self.gap / 155.).clamp(0., 1.);
        let y = y
            + (if i == 2 { -140. } else { 132. } - y) * lift
            + (13. * (u * 1.6).sin() + 3. * (u * 4.).sin()) * (1. - 0.85 * lift);
        let dial = (self.half - self.gap) * 1.04;
        let scale = size * (self.gap / 213.).clamp(0.145, 1.12);
        let low = (y.abs() - 44. * scale).max(0.);
        let inside = (dial * dial - low * low).max(0.).sqrt();
        let room = (self.half - inside).max(1.);
        let scale = scale.min(room / 143.);
        let left = inside + 56. * scale;
        let right = self.half - 76. * scale;
        let x = left.lerp(
            right,
            if i == 2 {
                0.37 + 0.31 * u.sin()
            } else {
                0.57 - 0.36 * u.sin()
            },
        );
        let p = vec2(side * x, y);
        (p, -side * scale, 0.11 * (u * 1.6).cos())
    }
}

fn animate(
    time: Res<Time>,
    clock: Res<GameClockState>,
    layout: Res<LayoutState>,
    mut state: ResMut<AquariumState>,
    mut m: Paints,
    mut parts: Query<(&Part, &mut Transform, &mut Visibility)>,
) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs().min(0.1);
    state.burst = (state.burst - dt * 0.49).max(0.);
    state.ripple = (state.ripple - dt * 0.63).max(0.);
    let (burst, ripple) = (state.burst, state.ripple);
    let view = layout.frame.scene_viewport;
    let r = layout.clock_world_scale * BASE_CLOCK_DIAMETER * 0.5;
    let f = Frame::new(WORLD_HEIGHT * 0.5 * view.width / view.height.max(1.), r);
    state.anchor = f.half - 112. * f.bank;
    let Some(stage) = &state.stage else { return };
    let d = clock.diurnal;
    let day = d.daylight_factor;
    let w = d.weights;
    let sun = f.orbit.position(d.sun);
    let moon = f.orbit.position(d.moon);
    let sa = SkyOrbit::opacity(d.sun);
    let ma = SkyOrbit::opacity(d.moon);
    let az = d.moon.azimuth_x.lerp(d.sun.azimuth_x, day);
    let cover = (r * 0.90).powi(2);
    let sky = AQUARIUM_SKY_PALETTE.evaluate_uniform(
        &d,
        t,
        burst,
        WIDTH,
        SKY_H,
        f.orbit.radii.x,
        f.orbit.radii.y,
        f.orbit.horizon - SKY_Y,
    );
    if let Some(mut mat) = m.moons.get_mut(&stage.moon) {
        mat.data.params = vec4(ma, t, day, burst);
    }
    let color = Color::srgba(1., 1., 1., sa);
    if m.colors.get(&stage.sun).is_some_and(|s| s.color != color)
        && let Some(mut s) = m.colors.get_mut(&stage.sun)
    {
        s.color = color;
    }
    let phase = |a, b, c, e| blend_phase_color(w, a, b, c, e).to_linear();
    let shallow = phase(
        [0.25, 0.76, 0.81],
        [0.12, 0.84, 0.88],
        [0.37, 0.58, 0.69],
        [0.035, 0.24, 0.38],
    );
    let deep = phase(
        [0.02, 0.27, 0.41],
        [0.025, 0.34, 0.49],
        [0.03, 0.18, 0.34],
        [0.008, 0.044, 0.13],
    );
    let tint = phase(
        [0.98, 0.83, 0.72],
        [1., 1., 1.],
        [1., 0.69, 0.53],
        [0.24, 0.43, 0.65],
    );
    for (i, h) in stage.water.iter().enumerate() {
        if let Some(mut a) = m.water.get_mut(h) {
            a.sky = sky;
            a.data = AquariumWaterUniform {
                shallow_tint: shallow,
                deep_tint: deep,
                caustic_color: sky.sun_glow_color,
                surface_color: sky.horizon_color,
                params: vec4(t, day, az, burst),
                details: vec4(
                    ripple,
                    moon.x.lerp(sun.x, day),
                    if i == 0 { 1. } else { 0. },
                    cover,
                ),
            };
        }
    }
    for (i, h) in stage.sand.iter().enumerate() {
        if let Some(mut a) = m.sand.get_mut(h) {
            a.data = AquariumSandUniform {
                lit_sand: phase(
                    [0.91, 0.76, 0.58],
                    [0.97, 0.87, 0.68],
                    [0.89, 0.57, 0.44],
                    [0.18, 0.29, 0.46],
                ),
                shade_sand: phase(
                    [0.34, 0.49, 0.51],
                    [0.37, 0.62, 0.62],
                    [0.34, 0.35, 0.45],
                    [0.042, 0.11, 0.23],
                ),
                caustic_color: sky.sun_glow_color,
                haze_color: deep,
                params: vec4(az, day, t, burst),
                contour: vec4(i as f32, ripple, if i == 0 { 0.33 } else { 0.04 }, cover),
            };
        }
    }
    for (i, h) in stage.coral.iter().enumerate() {
        if let Some(mut a) = m.coral.get_mut(h) {
            a.data = AquariumCoralUniform {
                tint,
                haze: deep,
                params: vec4(i as f32, day, t, az),
                style: vec4(burst, ripple, cover, w.night),
            };
        }
    }
    for (part, mut tr, mut vis) in &mut parts {
        use Motion::*;
        let mut angle = 0.;
        let (pos, scale) = match part.motion {
            Fixed => (Vec2::ZERO, Vec2::ONE),
            Sun | Moon => {
                let (p, a) = if matches!(part.motion, Sun) {
                    (sun, sa)
                } else {
                    (moon, ma)
                };
                *vis = if a > 0.001 {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
                (p, Vec2::splat(f.orbit.disc_radius(p) / COASTAL_RADIUS))
            }
            Island(s) => (
                vec2(s * f.half, SURFACE),
                vec2(-s, 1.) * (f.half / 600.).clamp(0.65, 1.24),
            ),
            Bank(s) => (vec2(s * f.half, -360.), vec2(-s, 1.) * f.bank),
            Frond(s, k) => {
                angle = s * (0.31 - 0.25 * k + 0.09 * (t * 1.3 + k + s).sin());
                (
                    vec2(s * f.half, -360.),
                    vec2(-s, 1.) * (f.bank * (1.23 - k * 0.16)),
                )
            }
            Shoal(s) => {
                let u = t * 0.165 + s;
                (
                    vec2(
                        s * (f.half * 0.68 + f.half * 0.13 * u.sin()),
                        109. + 12. * (u * 1.8).sin(),
                    ),
                    vec2(-s, 1.) * f.bank,
                )
            }
            Fish(i, tail) => {
                let (mut p, s, pitch) = f.fish(i, t);
                angle = pitch * s.signum();
                let mut width = s;
                if tail {
                    p += Vec2::from_angle(angle) * (-43. * s);
                    let stroke = (t * (5.4 + 0.68 * i as f32) + i as f32).sin();
                    angle += stroke * 0.16;
                    width *= 1. - 0.29 * stroke * stroke;
                }
                (p, vec2(width, s.abs()))
            }
            Jelly(s) => {
                let u = t * 1.7 + s;
                let pulse = u.sin();
                let x = f.half - (55. + 12. * (0.42 * u).cos()) * f.bank;
                let y = (if s < 0. { 98. } else { -45. }) + 12. * (0.39 * u).sin() - 4. * pulse;
                angle = 0.09 * (u * 0.63).sin();
                (
                    vec2(s * x, y),
                    vec2(1. + pulse * 0.09, 1. - pulse * 0.06)
                        * f.bank
                        * if s < 0. { 0.74 } else { 0.84 },
                )
            }
            Bubbles(s, k) => {
                let v = (0.16 * t + k + 0.11 * s).rem_euclid(1.);
                let fade = (v.min(1. - v) * 9.).clamp(0., 1.);
                (
                    vec2(
                        s * (f.half - (120. + 21. * (v * 9. + s).sin()) * f.bank),
                        -269. + 379. * v,
                    ),
                    Vec2::splat(f.bank * fade * (0.61 + 0.54 * v)),
                )
            }
        };
        let xy = pos + part.offset * scale;
        let next = Transform {
            translation: xy.extend(tr.translation.z),
            rotation: Quat::from_rotation_z(angle),
            scale: scale.extend(1.),
        };
        tr.set_if_neq(next);
    }
}

fn feedback(
    mut state: ResMut<AquariumState>,
    mut answers: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    for e in answers.read() {
        if e.evaluation.is_correct {
            state.burst = 1.;
            for s in [-1., 1.] {
                bursts.write(ParticleBurstMessage {
                    origin: vec2(s * state.anchor, -235.),
                    spread: vec2(45., 14.),
                    count: 24,
                    shape: ParticleShape::Circle,
                    colors: vec![
                        Color::srgba(0.53, 0.93, 1., 0.73),
                        Color::srgba(0.97, 1., 1., 0.58),
                    ],
                    speed_min: 69.,
                    speed_max: 168.,
                    angle_min_rad: PI * 0.38,
                    angle_max_rad: PI * 0.62,
                    gravity: vec2(0., 54.),
                    lifetime_min: 0.85,
                    lifetime_max: 1.92,
                    start_scale: 0.45,
                    end_scale: 0.96,
                    z_depth: 2.,
                });
            }
        } else {
            state.ripple = 1.;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aquarium_orbit_and_fish_clear_the_clock() {
        crate::orbit::check_clearance(|half, r| {
            let frame = Frame::new(half, r);
            for i in 0..3 {
                for step in 0..100 {
                    let (p, scale, _) = frame.fish(i, step as f32 * 0.45);
                    let s = scale.abs();
                    // Include the full tail stroke and the dorsal fin at maximum pitch.
                    assert!(s > 0. && p.x.abs() + 76. * s <= half && p.y + 44. * s < SURFACE);
                    let closest = vec2(p.x.abs() - 56. * s, (p.y.abs() - 44. * s).max(0.));
                    assert!(closest.length() > r);
                }
            }
            frame.orbit
        });
    }
}
