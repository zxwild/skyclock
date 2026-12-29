//! A river fortress. The two banks frame the clock independently of the bridge.
mod fortress;
mod valley;
use crate::art::{self, Art, band, hash, line};
use crate::orbit::{COASTAL_RADIUS, SkyOrbit};
use bevy::ecs::system::SystemParam;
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

use crate::castle_shaders::{CastleRoofMaterial, CastleStoneMaterial, CastleWaterMaterial, Detail};
use crate::desert_shaders::DesertMoonMaterial;
use crate::particles::{ParticleBurstMessage, ParticleShape, ParticleSpawnSet};
use crate::sky_shader::{DiurnalSkyMaterial, DiurnalSkyPalette, blend_phase_color};

pub const CASTLE_SCENE_ID: &str = "castle";

const SKY_W: f32 = 2000.;
const SKY_H: f32 = 468.;
const SKY_Y: f32 = 130.;
const RIVER: f32 = -206.;
const SPAN: f32 = 146.;

/// Diurnal WGSL sky palette tailored for the Medieval Castle highlands.
pub const CASTLE_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.34, 0.44, 0.74],
    zenith_day: [0.14, 0.39, 0.65],
    zenith_evening: [0.24, 0.16, 0.44],
    zenith_night: [0.03, 0.05, 0.14],
    horizon_morning: [0.96, 0.76, 0.68],
    horizon_day: [0.85, 0.91, 0.97],
    horizon_evening: [1.0, 0.52, 0.28],
    horizon_night: [0.18, 0.27, 0.44],
    sun_glow_morning: [1.0, 0.80, 0.56],
    sun_glow_day: [1.0, 0.94, 0.74],
    sun_glow_evening: [0.98, 0.48, 0.34],
    star_intensity: 1.15,
    heat_shimmer: 0.0,
    cloud_density: 0.42,
};

/// Forged iron, aged brass and warm vellum clock theme paired with Medieval Castle.
pub fn castle_clock_theme() -> ClockTheme {
    ClockTheme {
        bezel_color: Color::srgb(0.165, 0.189, 0.217),
        bezel_metallic: 0.53,
        face_color: Color::srgb(0.98, 0.934, 0.838),
        inner_ring_color: Color::srgb(0.75, 0.59, 0.37),
        major_tick_color: Color::srgb(0.14, 0.16, 0.28),
        minor_tick_color: Color::srgb(0.42, 0.45, 0.54),
        hour_numeral_color: Color::srgb(0.12, 0.15, 0.28),
        minute_numeral_color: Color::srgb(0.96, 0.97, 1.0),
        hour_hand_color: Color::srgb(0.16, 0.18, 0.28),
        minute_hand_color: Color::srgb(0.14, 0.34, 0.68),
        second_hand_color: Color::srgb(0.78, 0.16, 0.22),
        hour_hand_hint_color: Color::srgb(0.82, 0.20, 0.24),
        minute_hand_hint_color: Color::srgb(0.16, 0.44, 0.84),
        second_hand_hint_color: Color::srgb(0.18, 0.64, 0.40),
        center_cap_color: Color::srgb(0.88, 0.66, 0.32),
        hour_sector_color: Color::srgba(0.96, 0.76, 0.26, 0.32),
        minute_arc_color: Color::srgba(0.20, 0.48, 0.86, 0.38),
        spin_glint_color: Color::srgba(0.94, 0.90, 0.72, 0.82),
    }
}

pub struct CastleScenePlugin;

impl ClockScenePlugin for CastleScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(CASTLE_SCENE_ID),
            title_i18n_key: "scene-castle-title".to_string(),
            description_i18n_key: "scene-castle-desc".to_string(),
            music_profile_id: "castle".to_string(),
            accent_rgb: [0.42, 0.48, 0.76],
        }
    }

    fn build_scene(&self, app: &mut App) {
        crate::sampling::install(app);
        app.init_resource::<CastleState>()
            .init_resource::<Assets<DesertMoonMaterial>>()
            .init_resource::<Assets<CastleStoneMaterial>>()
            .init_resource::<Assets<CastleRoofMaterial>>()
            .init_resource::<Assets<CastleWaterMaterial>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<Detail>>()
            .add_systems(
                Update,
                (
                    spawn,
                    animate.after(clock_engine::viewport::sync_viewports_and_clock_scale),
                )
                    .chain()
                    .run_if(in_castle),
            )
            .add_systems(
                PostUpdate,
                feedback.run_if(in_castle).before(ParticleSpawnSet),
            );
    }
}

fn in_castle(scene: Res<ActiveScene>) -> bool {
    scene.current.as_str() == CASTLE_SCENE_ID
}

mod meshes;
pub use meshes::{build_castle_tower_mesh, build_radial_glow_mesh, build_turret_roof_mesh};

#[derive(Resource, Default)]
struct CastleState {
    stage: Option<Stage>,
    glow: f32,
    mist: f32,
    anchor: f32,
}

#[derive(SystemParam)]
struct Paints<'w> {
    moon: ResMut<'w, Assets<DesertMoonMaterial>>,
    colors: ResMut<'w, Assets<ColorMaterial>>,
    images: ResMut<'w, Assets<Image>>,
    stone: ResMut<'w, Assets<CastleStoneMaterial>>,
    slate: ResMut<'w, Assets<CastleRoofMaterial>>,
    water: ResMut<'w, Assets<CastleWaterMaterial>>,
    detail: ResMut<'w, Assets<Detail>>,
}

#[derive(Clone, Copy)]
enum Anchor {
    Fixed,
    Sun,
    Moon,
    Keep,
    Gate,
    Bank(f32),
    Hawk(f32),
}
#[derive(Component, Clone, Copy)]
struct Part {
    anchor: Anchor,
    offset: Vec2,
}

#[derive(Clone)]
enum Finish {
    Sky,
    Moon,
    Sun,
    Stone(Handle<CastleStoneMaterial>),
    Slate(Handle<CastleRoofMaterial>),
    Solid,
    Hills,
    Trees,
    Lit,
    Fire,
    River,
    Cloth,
}

struct Stage {
    parts: Vec<(Part, Handle<Mesh>, Finish)>,
    moon: Handle<DesertMoonMaterial>,
    sun: Handle<ColorMaterial>,
    lights: Handle<ColorMaterial>,
    fire: Handle<ColorMaterial>,
    detail: [Handle<Detail>; 5],
    water: Handle<CastleWaterMaterial>,
}

impl Stage {
    fn new(meshes: &mut Assets<Mesh>, mat: &mut Paints) -> Self {
        let tile = mat.images.add(crate::weather::tile());
        let leaves = mat.images.add(crate::botany::brushes());
        let mut paint = || {
            mat.colors.add(ColorMaterial {
                alpha_mode: bevy::sprite_render::AlphaMode2d::Blend,
                ..default()
            })
        };
        let mut stage = Self {
            parts: Vec::new(),
            moon: mat.moon.add(DesertMoonMaterial::default()),
            sun: paint(),
            lights: paint(),
            fire: paint(),
            detail: std::array::from_fn(|i| {
                mat.detail.add(Detail {
                    sky: DiurnalSkyMaterial::default().data,
                    tint: LinearRgba::WHITE,
                    haze: LinearRgba::WHITE,
                    light: vec4(i as f32, 0., 1., 0.),
                    tile: tile.clone(),
                    leaves: leaves.clone(),
                })
            }),
            water: mat.water.add(CastleWaterMaterial {
                tile: tile.clone(),
                ..default()
            }),
        };
        let mut b = Builder {
            stage: &mut stage,
            meshes,
            mat,
            tile,
        };
        use Anchor::*;
        use Finish::*;
        b.add(
            Fixed,
            vec2(0., SKY_Y),
            Mesh::from(Rectangle::new(SKY_W, SKY_H))
                .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1_f32; 4]; 4]),
            Sky,
        );
        b.add(Anchor::Sun, Vec2::ZERO, art::sun(), Finish::Sun);
        b.add(
            Anchor::Moon,
            Vec2::ZERO,
            Rectangle::new(COASTAL_RADIUS * 4., COASTAL_RADIUS * 4.).into(),
            Finish::Moon,
        );
        let (hills, firs, hamlet, rooms) = valley::distance();
        b.layer(Fixed, hills, Hills);
        b.layer(Fixed, firs, Trees);
        b.layer(Fixed, hamlet, Solid);
        b.layer(Fixed, rooms, Lit);
        b.add(
            Fixed,
            vec2(0., -254.),
            Rectangle::new(2000., 216.).into(),
            River,
        );
        let (bridge, lamps) = fortress::bridge();
        // Reuse a three-arch section across the valley, drawing lanterns last.
        for (part, finish) in [(bridge, Solid), (lamps, Fire)] {
            let mesh = b.meshes.add(part.mesh());
            for i in -2..=2 {
                b.stage.parts.push((
                    Part {
                        anchor: Fixed,
                        offset: vec2(i as f32 * SPAN * 3., 0.),
                    },
                    mesh.clone(),
                    finish.clone(),
                ));
            }
        }
        fortress::build(&mut b);
        for side in [-1., 1.] {
            let (bank, leaves) = valley::foreground(side);
            b.layer(Bank(side), bank, Solid);
            b.layer(Bank(side), leaves, Trees);
        }
        let hawk = b.meshes.add(valley::hawk().mesh());
        for phase in [0., 2.3] {
            b.stage.parts.push((
                Part {
                    anchor: Hawk(phase),
                    offset: Vec2::ZERO,
                },
                hawk.clone(),
                Solid,
            ));
        }
        stage
    }
}

struct Builder<'a, 'w> {
    stage: &'a mut Stage,
    meshes: &'a mut Assets<Mesh>,
    mat: &'a mut Paints<'w>,
    tile: Handle<Image>,
}
impl Builder<'_, '_> {
    fn add(&mut self, anchor: Anchor, offset: Vec2, mesh: Mesh, finish: Finish) {
        self.stage
            .parts
            .push((Part { anchor, offset }, self.meshes.add(mesh), finish));
    }
    fn layer(&mut self, anchor: Anchor, art: Art, finish: Finish) {
        self.add(anchor, Vec2::ZERO, art.mesh(), finish);
    }
}

fn spawn(
    mut commands: Commands,
    mut events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mat: Paints,
    mut state: ResMut<CastleState>,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
) {
    if !events.read().any(|e| e.0.as_str() == CASTLE_SCENE_ID) {
        return;
    }
    *theme = castle_clock_theme();
    *extras = ClockVisualExtras {
        hand_style: ClockHandStyle::Royal,
        dial_style: ClockDialStyle::CastleRoyal,
        night_face_backlight: LinearRgba::rgb(0.42, 0.36, 0.28),
        ..default()
    };
    *state = CastleState {
        stage: state.stage.take(),
        ..default()
    };
    let stage = state
        .stage
        .get_or_insert_with(|| Stage::new(&mut meshes, &mut mat));
    for (i, (part, mesh, finish)) in stage.parts.iter().enumerate() {
        let mut e = commands.spawn((
            SceneRoot,
            *part,
            Mesh2d(mesh.clone()),
            Transform::from_xyz(0., 0., -22. + i as f32 * 0.2),
            RenderLayers::layer(SCENE_2D_LAYER),
        ));
        use Finish::*;
        match finish {
            Sky => e.insert((
                Name::new("CastleSceneRoot"),
                MeshMaterial2d(stage.detail[4].clone()),
            )),
            Sun => e.insert((
                CelestialDisc(art::SUN_RADIUS),
                MeshMaterial2d(stage.sun.clone()),
            )),
            Moon => e.insert((
                CelestialDisc(COASTAL_RADIUS),
                MeshMaterial2d(stage.moon.clone()),
            )),
            Stone(h) => e.insert(MeshMaterial2d(h.clone())),
            Slate(h) => e.insert(MeshMaterial2d(h.clone())),
            River => e.insert(MeshMaterial2d(stage.water.clone())),
            Lit => e.insert(MeshMaterial2d(stage.lights.clone())),
            Fire => e.insert(MeshMaterial2d(stage.fire.clone())),
            Solid => e.insert(MeshMaterial2d(stage.detail[0].clone())),
            Hills => e.insert(MeshMaterial2d(stage.detail[1].clone())),
            Trees => e.insert(MeshMaterial2d(stage.detail[2].clone())),
            Cloth => e.insert(MeshMaterial2d(stage.detail[3].clone())),
        };
    }
}

struct Frame {
    scale: f32,
    anchor: f32,
    orbit: SkyOrbit,
}
impl Frame {
    fn new(half: f32, r: f32) -> Self {
        let scale = ((half - 0.74 * r) / 408.).clamp(0.46, 0.81);
        // Keep the horizon above the keep’s pennant and distant ridges.
        let skyline = (RIVER + 465. * scale).max(127.);
        Self {
            scale,
            anchor: (half - 174. * scale).max(half * 0.715),
            orbit: SkyOrbit::coastal(half, r, skyline + 54.),
        }
    }
}

fn animate(
    time: Res<Time>,
    clock: Res<GameClockState>,
    layout: Res<LayoutState>,
    mut state: ResMut<CastleState>,
    mut mat: Paints,
    mut layers: Query<(&Part, &mut Transform, &mut Visibility)>,
) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs().min(0.1);
    state.glow = (state.glow - dt * 0.55).max(0.);
    state.mist = (state.mist - dt * 0.48).max(0.);
    let (glow, mist) = (state.glow, state.mist);
    let d = clock.diurnal;
    let day = d.daylight_factor;
    let w = d.weights;
    let view = layout.frame.scene_viewport;
    let half = 0.5 * WORLD_HEIGHT * view.width / view.height.max(1.);
    let r = layout.clock_world_scale * 0.5 * BASE_CLOCK_DIAMETER;
    let frame = Frame::new(half, r);
    state.anchor = frame.anchor;
    let Some(stage) = &state.stage else {
        return;
    };
    let orbit = &frame.orbit;
    let sun = orbit.position(d.sun);
    let moon = orbit.position(d.moon);
    let sa = SkyOrbit::opacity(d.sun);
    let ma = SkyOrbit::opacity(d.moon);
    let az = d.moon.azimuth_x.lerp(d.sun.azimuth_x, day);
    let lamps = ((1. - day).powi(2) * 1.12 + glow * 0.55).min(1.);
    let flame = (0.16 + lamps * 0.84) * (0.91 + 0.06 * (t * 6.1).sin() + 0.03 * (t * 14.).sin());
    let sky = CASTLE_SKY_PALETTE.evaluate_uniform(
        &d,
        t,
        glow,
        SKY_W,
        SKY_H,
        orbit.radii.x,
        orbit.radii.y,
        orbit.horizon - SKY_Y,
    );
    if ma > 0.
        && let Some(mut m) = mat.moon.get_mut(&stage.moon)
    {
        m.data.params = vec4(ma, t, day, glow);
    }
    for (h, a) in [
        (&stage.sun, sa),
        (&stage.lights, lamps),
        (&stage.fire, flame),
    ] {
        let color = Color::srgba(1., 1., 1., a);
        if mat.colors.get(h).is_some_and(|m| m.color != color)
            && let Some(mut m) = mat.colors.get_mut(h)
        {
            m.color = color;
        }
    }
    let tint = blend_phase_color(
        w,
        [1., 0.83, 0.66],
        [1., 1., 1.],
        [1., 0.67, 0.46],
        [0.33, 0.46, 0.7],
    )
    .to_linear();
    for (i, h) in stage.detail.iter().enumerate() {
        if let Some(mut m) = mat.detail.get_mut(h) {
            if i == 4 {
                m.sky = sky;
            }
            m.tint = tint;
            m.haze = sky.horizon_color;
            m.light = vec4(
                i as f32,
                if i == 3 { t } else { az },
                day,
                (r * 0.91).powi(2),
            );
        }
    }
    let lit = blend_phase_color(
        w,
        [0.99, 0.78, 0.54],
        [0.91, 0.84, 0.7],
        [1., 0.63, 0.37],
        [0.34, 0.425, 0.57],
    )
    .to_linear();
    let shade = blend_phase_color(
        w,
        [0.43, 0.36, 0.35],
        [0.4, 0.4, 0.4],
        [0.4, 0.28, 0.28],
        [0.09, 0.12, 0.21],
    )
    .to_linear();
    let moss = blend_phase_color(
        w,
        [0.39, 0.39, 0.19],
        [0.31, 0.38, 0.19],
        [0.39, 0.26, 0.14],
        [0.08, 0.14, 0.17],
    )
    .to_linear();
    for (_, _, finish) in &stage.parts {
        match finish {
            Finish::Stone(h) => {
                if let Some(mut m) = mat.stone.get_mut(h) {
                    m.data.lit_stone = lit;
                    m.data.shade_stone = shade;
                    m.data.moss_tint = moss;
                    m.data.torch_glow = LinearRgba::rgb(1., 0.39, 0.07);
                    m.data.params = vec4(az, day, t, glow);
                    m.data.style.z = flame;
                }
            }
            Finish::Slate(h) => {
                if let Some(mut m) = mat.slate.get_mut(h) {
                    m.data.lit_slate =
                        LinearRgba::rgb(0.17 * tint.red, 0.24 * tint.green, 0.28 * tint.blue);
                    m.data.shade_slate =
                        LinearRgba::rgb(0.015 * tint.red, 0.023 * tint.green, 0.037 * tint.blue);
                    m.data.glint_color = sky.horizon_color;
                    m.data.params = vec4(az, day, t, glow);
                }
            }
            _ => {}
        }
    }
    if let Some(mut m) = mat.water.get_mut(&stage.water) {
        m.data.shallow_tint = blend_phase_color(
            w,
            [0.65, 0.57, 0.48],
            [0.49, 0.68, 0.69],
            [0.7, 0.38, 0.29],
            [0.13, 0.21, 0.36],
        )
        .to_linear();
        m.data.deep_tint = blend_phase_color(
            w,
            [0.19, 0.29, 0.31],
            [0.11, 0.32, 0.33],
            [0.22, 0.19, 0.23],
            [0.035, 0.09, 0.15],
        )
        .to_linear();
        m.data.glint_color = sky.sun_glow_color;
        m.data.params = vec4(t, day, if sa > ma { sun.x } else { moon.x }, glow);
        m.data.details = vec4(lamps, mist, frame.anchor, SPAN);
    }
    for (part, mut tr, mut visible) in &mut layers {
        use Anchor::*;
        let (origin, scale) = match part.anchor {
            Fixed => (Vec2::ZERO, 1.),
            Sun | Moon => {
                let (p, alpha) = if matches!(part.anchor, Sun) {
                    (sun, sa)
                } else {
                    (moon, ma)
                };
                *visible = if alpha > 0.01 {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
                (p, orbit.disc_radius(p) / COASTAL_RADIUS)
            }
            Keep | Gate => {
                let side = if matches!(part.anchor, Keep) { -1. } else { 1. };
                (vec2(side * frame.anchor, RIVER), frame.scale)
            }
            Bank(sign) => (vec2(sign * half, -360.), (half / 610.).clamp(0.63, 1.14)),
            Hawk(phase) => {
                let u = t * 0.13 + phase;
                tr.rotation = Quat::from_rotation_z(0.24 * (u * 2.).cos());
                (
                    vec2((half - 50.) * u.sin(), 232. + 46. * (u * 2.1).cos()),
                    0.78 + 0.24 * u.cos(),
                )
            }
        };
        tr.translation = (origin + scale * part.offset).extend(tr.translation.z);
        tr.scale = Vec3::splat(scale);
    }
}

fn feedback(
    mut state: ResMut<CastleState>,
    mut answers: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    for event in answers.read() {
        if event.evaluation.is_correct {
            state.glow = 1.;
            for sign in [-1., 1.] {
                bursts.write(ParticleBurstMessage {
                    origin: vec2(sign * state.anchor, 188. + sign * 26.),
                    spread: Vec2::splat(5.),
                    count: 22,
                    shape: ParticleShape::Star,
                    colors: vec![Color::srgb(1., 0.78, 0.32), Color::srgb(1., 0.98, 0.8)],
                    speed_min: 46.,
                    speed_max: 130.,
                    angle_min_rad: 0.,
                    angle_max_rad: TAU,
                    gravity: vec2(0., -92.),
                    lifetime_min: 0.68,
                    lifetime_max: 1.62,
                    start_scale: 0.72,
                    end_scale: 0.08,
                    z_depth: 2.,
                });
            }
        } else {
            state.mist = 1.;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn castle_orbit_clears_the_dial_at_every_panel_width() {
        crate::orbit::check_clearance(|half, r| {
            let frame = Frame::new(half, r);
            // At the start of the fade the lower limb must clear both the
            // tallest finial and the distant ridge, even at full lunar radius.
            let low = frame.orbit.horizon - 0.14 * frame.orbit.radii.y - COASTAL_RADIUS;
            assert!(low > RIVER + 459. * frame.scale && low > 110.);
            frame.orbit
        });
    }
}
