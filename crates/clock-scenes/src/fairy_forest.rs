use std::f32::consts::{PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use clock_core::{GameLoopPhase, SceneId, SceneMetadata};
use clock_engine::game_loop::GameLoopState;
use clock_engine::resources::{
    AnswerEvaluatedMessage, ClockDialStyle, ClockHandStyle, ClockTheme, ClockVisualExtras,
    GameClockState, SpawnSceneMessage,
};
use clock_engine::scene_plugin::{ActiveScene, ClockScenePlugin, SceneRoot};
use clock_engine::viewport::SCENE_2D_LAYER;

use crate::desert_shaders::{
    DesertMoonMaterial, DesertMoonUniform, DesertWaterMaterial, DesertWaterUniform,
};
use crate::forest_shaders::{
    ForestBarkMaterial, ForestBarkUniform, ForestGladeMaterial, ForestGladeUniform,
    ForestMistMaterial, ForestMistUniform, ForestMushroomMaterial, ForestMushroomUniform,
};
use crate::particles::{ParticleBurstMessage, ParticleShape};
use crate::sky_shader::{DiurnalSkyMaterial, DiurnalSkyPalette, blend_phase_color};
use crate::svg_geometry::{build_horizon_ribbon_mesh, build_star_mesh, build_svg_polygon_mesh};

pub const FAIRY_FOREST_SCENE_ID: &str = "fairy_forest";

const SKY_W: f32 = 2400.0;
const SKY_H: f32 = 1080.0;
const ARC_RX: f32 = 345.0;
const ARC_RY: f32 = 286.0;
const HORIZON_Y: f32 = 28.0;

/// Rich storybook woodland diurnal sky palette (rosy-gold dawn, fresh teal-azure day,
/// amethyst-rose twilight, deep sapphire starry night).
pub const FAIRY_FOREST_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.28, 0.50, 0.74],
    zenith_day: [0.14, 0.52, 0.80],
    zenith_evening: [0.26, 0.14, 0.46],
    zenith_night: [0.03, 0.05, 0.17],
    horizon_morning: [0.98, 0.80, 0.62],
    horizon_day: [0.70, 0.92, 0.80],
    horizon_evening: [0.88, 0.44, 0.54],
    horizon_night: [0.08, 0.17, 0.29],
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
        bezel_color: Color::srgb(0.38, 0.24, 0.13),
        bezel_metallic: 0.06,
        face_color: Color::srgb(0.98, 0.95, 0.85),
        inner_ring_color: Color::srgb(0.78, 0.64, 0.42),
        major_tick_color: Color::srgb(0.20, 0.12, 0.06),
        minor_tick_color: Color::srgb(0.50, 0.38, 0.24),
        hour_numeral_color: Color::srgb(0.18, 0.11, 0.05),
        minute_numeral_color: Color::srgb(0.98, 0.93, 0.76),
        hour_hand_color: Color::srgb(0.14, 0.46, 0.22),
        minute_hand_color: Color::srgb(0.54, 0.28, 0.12),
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
        app.init_resource::<FairyForestState>()
            .init_resource::<Assets<DesertMoonMaterial>>()
            .init_resource::<Assets<DesertWaterMaterial>>()
            .init_resource::<Assets<ForestBarkMaterial>>()
            .init_resource::<Assets<ForestGladeMaterial>>()
            .init_resource::<Assets<ForestMistMaterial>>()
            .init_resource::<Assets<ForestMushroomMaterial>>()
            .add_systems(
                Update,
                (
                    spawn_fairy_forest_scene,
                    animate_forest_sky_celestials_and_beams,
                    animate_forest_trees_mist_and_glade,
                    animate_forest_mushrooms_water_and_foliage,
                ),
            )
            .add_systems(
                PostUpdate,
                emit_forest_particles_and_feedback.before(crate::particles::ParticleSpawnSet),
            );
    }
}

#[derive(Resource, Default)]
struct FairyForestState {
    ambient_timer: f32,
    spiral_timer: f32,
    spiral_angle: f32,
    celebration_aura: f32,
    glow_dim: f32,
}

#[derive(Component)]
struct ForestSceneEntity;

#[derive(Component)]
struct ForestSkyBackdrop;

#[derive(Component)]
struct ForestSunDisc;

#[derive(Component)]
struct ForestSunCorona;

#[derive(Component)]
struct ForestSunHalo;

#[derive(Component)]
struct ForestMoonCrescent;

#[derive(Component)]
struct ForestSunbeam {
    base_x: f32,
    phase: f32,
    intensity: f32,
}

#[derive(Component)]
struct ForestDistantRidge {
    depth_layer: u8,
}

#[derive(Component)]
struct ForestOakBark {
    side_sign: f32,
    moss_density: f32,
    has_lantern: bool,
    lantern_v: f32,
}

#[derive(Component)]
struct ForestCanopyLayer {
    is_lit: bool,
    base_x: f32,
    base_y: f32,
    phase: f32,
}

#[derive(Component)]
struct ForestHollowLanternGlow {
    phase: f32,
}

#[derive(Component)]
struct ForestHollowLanternCore {
    phase: f32,
}

#[derive(Component)]
struct ForestMistLayer {
    drift_speed: f32,
    seed: f32,
    base_opacity: f32,
}

#[derive(Component)]
struct ForestGladeLayer {
    wave_freq: f32,
    wave_phase: f32,
    distance_haze: f32,
    depth_index: u8,
}

#[derive(Component)]
struct ForestSpringWater;

#[derive(Component)]
struct ForestMushroomCap {
    day_rgb: [f32; 3],
    spot_rgb: [f32; 3],
    biolum_rgb: [f32; 3],
    gill_rgb: [f32; 3],
    spot_pattern: f32,
    phase: f32,
}

#[derive(Component)]
struct ForestMushroomStem;

#[derive(Component)]
struct ForestBiolumAura {
    phase: f32,
    rgb: [f32; 3],
    base_scale: f32,
}

#[derive(Component)]
struct ForestSwayingFoliage {
    base_angle: f32,
    sway_amp: f32,
    phase: f32,
    tint_kind: u8,
}

#[allow(clippy::too_many_arguments)]
fn spawn_fairy_forest_scene(
    mut commands: Commands,
    mut spawn_events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut moon_mats: ResMut<Assets<DesertMoonMaterial>>,
    mut water_mats: ResMut<Assets<DesertWaterMaterial>>,
    mut bark_mats: ResMut<Assets<ForestBarkMaterial>>,
    mut glade_mats: ResMut<Assets<ForestGladeMaterial>>,
    mut mist_mats: ResMut<Assets<ForestMistMaterial>>,
    mut mushroom_mats: ResMut<Assets<ForestMushroomMaterial>>,
    mut theme: ResMut<ClockTheme>,
    mut extras: ResMut<ClockVisualExtras>,
    mut state: ResMut<FairyForestState>,
) {
    let should_spawn = spawn_events
        .read()
        .any(|ev| ev.0.as_str() == FAIRY_FOREST_SCENE_ID);
    if !should_spawn {
        return;
    }

    *theme = fairy_forest_clock_theme();
    *extras = ClockVisualExtras {
        hand_style: ClockHandStyle::OakLeaf,
        dial_style: ClockDialStyle::OakWoodland,
        // Gentle warm firefly/moonlight internal glow so dark oak numerals stay crisp at night!
        night_face_backlight: LinearRgba::rgb(0.46, 0.42, 0.28),
        ..default()
    };
    *state = FairyForestState::default();
    let layer = RenderLayers::layer(SCENE_2D_LAYER);

    let sun_halo_mesh = meshes.add(build_radial_glow_mesh(96.0, 32));
    let lantern_glow_mesh = meshes.add(build_radial_glow_mesh(44.0, 28));
    let mushroom_glow_mesh = meshes.add(build_radial_glow_mesh(62.0, 32));
    let canopy_puff_mesh = meshes.add(build_svg_polygon_mesh(
        "M -85 -18 Q -98 18 -64 42 Q -34 72 6 62 Q 46 74 74 40 Q 102 14 82 -20 Q 44 -42 -4 -36 Q -52 -42 -85 -18 Z",
        8,
    ));
    let fern_frond_mesh = meshes.add(build_svg_polygon_mesh(
        "M -3 0 Q -20 26 -10 56 Q -26 70 -8 92 Q -18 110 2 134 Q 18 108 10 88 Q 24 68 10 52 Q 20 24 3 0 Z",
        6,
    ));
    let grass_blade_mesh = meshes.add(build_svg_polygon_mesh(
        "M -4.2 0 Q -2.2 28 3.6 58 Q 5.2 26 4.2 0 Z",
        6,
    ));
    let lily_pad_mesh = meshes.add(build_svg_polygon_mesh(
        "M 0 0 L 22 6 C 24 -8 10 -16 -6 -15 C -22 -14 -26 2 -14 12 C -4 18 12 16 20 10 Z",
        6,
    ));

    let trunk_outer_mesh = meshes.add(build_gnarled_trunk_mesh(96.0, 680.0, 22.0));
    let trunk_mid_mesh = meshes.add(build_gnarled_trunk_mesh(68.0, 610.0, 14.0));
    let mushroom_cap_wide = meshes.add(build_mushroom_cap_mesh(54.0, 32.0, 0.22, 24));
    let mushroom_cap_bell = meshes.add(build_mushroom_cap_mesh(38.0, 38.0, 0.34, 24));
    let mushroom_stem_mesh = meshes.add(build_shaded_stem_mesh(11.0, 34.0));

    let stem_mat = color_mats.add(ColorMaterial::from_color(Color::srgb(0.92, 0.86, 0.72)));
    let lily_mat = color_mats.add(ColorMaterial::from_color(Color::srgb(0.18, 0.56, 0.30)));
    let lotus_mat = color_mats.add(ColorMaterial::from_color(Color::srgb(0.98, 0.76, 0.84)));
    let blossom_gold_mat = color_mats.add(ColorMaterial::from_color(Color::srgb(0.98, 0.84, 0.30)));
    let blossom_lav_mat = color_mats.add(ColorMaterial::from_color(Color::srgb(0.76, 0.62, 0.98)));
    let pebble_mat = color_mats.add(ColorMaterial::from_color(Color::srgb(0.32, 0.38, 0.34)));

    commands
        .spawn((
            Name::new("FairyForestSceneRoot"),
            SceneRoot,
            ForestSceneEntity,
            Transform::default(),
            Visibility::Visible,
            layer.clone(),
        ))
        .with_children(|root| {
            // 1. WGSL Diurnal Sky Backdrop.
            let sky_mat = sky_mats.add(DiurnalSkyMaterial::default());
            root.spawn((
                ForestSkyBackdrop,
                Mesh2d(meshes.add(Rectangle::new(SKY_W, SKY_H))),
                MeshMaterial2d(sky_mat),
                Transform::from_xyz(0.0, 0.0, -50.0),
                layer.clone(),
            ));

            // 2. Layered Sun (smooth radial halo + soft corona + bright core) & WGSL Crescent Moon.
            root.spawn((
                ForestSunHalo,
                Mesh2d(sun_halo_mesh),
                MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                    1.0, 0.92, 0.58, 0.42,
                )))),
                Transform::from_xyz(0.0, 240.0, -47.0),
                layer.clone(),
            ));
            root.spawn((
                ForestSunCorona,
                Mesh2d(meshes.add(build_star_mesh(16, 62.0, 44.0))),
                MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                    1.0, 0.90, 0.52, 0.34,
                )))),
                Transform::from_xyz(0.0, 240.0, -46.5),
                layer.clone(),
            ));
            root.spawn((
                ForestSunDisc,
                Mesh2d(meshes.add(Circle::new(39.0))),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(1.0, 0.97, 0.80))),
                ),
                Transform::from_xyz(0.0, 240.0, -46.0),
                layer.clone(),
            ));

            let moon_mat = moon_mats.add(DesertMoonMaterial {
                data: DesertMoonUniform {
                    base_color: LinearRgba::rgb(0.94, 0.98, 0.94),
                    halo_color: LinearRgba::rgb(0.62, 0.88, 0.86),
                    params: Vec4::new(1.0, 0.0, 0.0, 0.0),
                },
            });
            root.spawn((
                ForestMoonCrescent,
                Mesh2d(meshes.add(Rectangle::new(112.0, 112.0))),
                MeshMaterial2d(moon_mat),
                Transform::from_xyz(0.0, -240.0, -46.0),
                layer.clone(),
            ));

            // 3. Soft Diagonal Woodland Sunbeams filtering through upper canopy during morning & day.
            let beam_mesh = meshes.add(build_sunbeam_shaft_mesh(115.0, 760.0));
            for &(bx, angle_deg, phase, intensity) in &[
                (-285.0_f32, -16.0_f32, 0.0_f32, 0.88_f32),
                (-125.0, -13.0, 1.4, 0.72),
                (110.0, -11.0, 2.7, 0.70),
                (265.0, -15.0, 4.0, 0.85),
                (445.0, -18.0, 5.2, 0.65),
            ] {
                root.spawn((
                    ForestSunbeam {
                        base_x: bx,
                        phase,
                        intensity,
                    },
                    Mesh2d(beam_mesh.clone()),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                        1.0, 0.96, 0.76, 0.14,
                    )))),
                    Transform::from_xyz(bx, 60.0, -41.0)
                        .with_rotation(Quat::from_rotation_z(angle_deg.to_radians())),
                    layer.clone(),
                ));
            }

            // 4. Distant Atmospheric Woodland Silhouettes (2 parallax depth layers).
            let far_forest = meshes.add(build_horizon_ribbon_mesh(SKY_W, -430.0, 110, |u| {
                -92.0
                    + 42.0 * (u * TAU * 4.5 + 0.4).sin().abs()
                    + 26.0 * (u * TAU * 11.0 + 1.1).sin()
                    + 12.0 * (u * TAU * 23.0).cos()
            }));
            root.spawn((
                ForestDistantRidge { depth_layer: 0 },
                Mesh2d(far_forest),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.18, 0.36, 0.34))),
                ),
                Transform::from_xyz(0.0, 0.0, -39.0),
                layer.clone(),
            ));

            let mid_grove = meshes.add(build_horizon_ribbon_mesh(SKY_W, -430.0, 120, |u| {
                -152.0
                    + 34.0 * (u * TAU * 3.2 + 1.8).sin()
                    + 22.0 * (u * TAU * 9.5 + 0.6).cos().abs()
                    + 10.0 * (u * TAU * 19.0).sin()
            }));
            root.spawn((
                ForestDistantRidge { depth_layer: 1 },
                Mesh2d(mid_grove),
                MeshMaterial2d(
                    color_mats.add(ColorMaterial::from_color(Color::srgb(0.12, 0.28, 0.24))),
                ),
                Transform::from_xyz(0.0, 0.0, -35.0),
                layer.clone(),
            ));

            // 5. Ancient Gnarled Framing Oaks with WGSL Bark Shader, Layered Canopy & Hollow Lanterns.
            // Inner pair sits right around +/-345 so they frame the scene even in 60% cropped panel mode!
            let oak_specs: [(f32, f32, f32, bool, f32, f32, bool); 4] = [
                (-535.0, -25.0, -25.0, true, -1.0, 0.72, false),
                (-348.0, -35.0, -27.5, false, -1.0, 0.80, true),
                (352.0, -35.0, -27.5, false, 1.0, 0.78, true),
                (542.0, -25.0, -25.0, true, 1.0, 0.70, false),
            ];
            for (idx, &(tx, ty, tz, is_outer, side_sign, moss_d, has_lantern)) in
                oak_specs.iter().enumerate()
            {
                let bark_mat = bark_mats.add(ForestBarkMaterial::default());
                let trunk_m = if is_outer {
                    trunk_outer_mesh.clone()
                } else {
                    trunk_mid_mesh.clone()
                };
                let scale_x = if side_sign > 0.0 { -1.0 } else { 1.0 };
                root.spawn((
                    ForestOakBark {
                        side_sign,
                        moss_density: moss_d,
                        has_lantern,
                        lantern_v: 0.34,
                    },
                    Mesh2d(trunk_m),
                    MeshMaterial2d(bark_mat),
                    Transform::from_xyz(tx, ty, tz).with_scale(Vec3::new(scale_x, 1.0, 1.0)),
                    layer.clone(),
                ));

                // Cozy warm woodland hollow-lantern nestled in the safe-zone oaks (glows at dusk/night).
                if has_lantern {
                    let lx = tx - side_sign * 4.0;
                    let ly = ty - 95.0;
                    let ph = idx as f32 * 2.1;
                    root.spawn((
                        ForestHollowLanternGlow { phase: ph },
                        Mesh2d(lantern_glow_mesh.clone()),
                        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                            1.0, 0.74, 0.26, 0.0,
                        )))),
                        Transform::from_xyz(lx, ly, tz + 0.6),
                        layer.clone(),
                    ));
                    root.spawn((
                        ForestHollowLanternCore { phase: ph },
                        Mesh2d(meshes.add(build_svg_polygon_mesh(
                            "M -8 -10 L -8 2 Q 0 13 8 2 L 8 -10 Z",
                            6,
                        ))),
                        MeshMaterial2d(
                            color_mats
                                .add(ColorMaterial::from_color(Color::srgb(0.20, 0.14, 0.08))),
                        ),
                        Transform::from_xyz(lx, ly, tz + 0.8),
                        layer.clone(),
                    ));
                }

                // Multi-layered lush overhead canopy puffs (shaded back foliage + sunlit front crown).
                let canopy_clusters: &[(f32, f32, f32, bool)] = if is_outer {
                    &[
                        (-25.0, 315.0, 1.72, false),
                        (65.0, 345.0, 1.48, false),
                        (-10.0, 305.0, 1.44, true),
                        (82.0, 332.0, 1.24, true),
                    ]
                } else {
                    &[
                        (-15.0, 325.0, 1.38, false),
                        (70.0, 352.0, 1.18, false),
                        (-4.0, 318.0, 1.15, true),
                        (78.0, 342.0, 1.02, true),
                    ]
                };
                for (ci, &(dx, cy, sc, is_lit)) in canopy_clusters.iter().enumerate() {
                    let cx = tx - side_sign * dx;
                    let cz = if is_lit { tz + 2.2 } else { tz + 1.2 };
                    let base_col = if is_lit {
                        Color::srgb(0.18, 0.50, 0.28)
                    } else {
                        Color::srgb(0.09, 0.28, 0.20)
                    };
                    root.spawn((
                        ForestCanopyLayer {
                            is_lit,
                            base_x: cx,
                            base_y: cy,
                            phase: idx as f32 * 1.7 + ci as f32 * 0.9,
                        },
                        Mesh2d(canopy_puff_mesh.clone()),
                        MeshMaterial2d(color_mats.add(ColorMaterial::from_color(base_col))),
                        Transform::from_xyz(cx, cy, cz).with_scale(Vec3::new(
                            sc * scale_x,
                            sc,
                            1.0,
                        )),
                        layer.clone(),
                    ));
                }
            }

            // 6. Back Rolling Mossy Glade Hill (WGSL mossy floor shader).
            let back_glade_mesh = meshes.add(build_horizon_ribbon_mesh(SKY_W, -430.0, 96, |u| {
                -206.0 + 26.0 * (u * TAU * 1.4 + 0.5).sin() + 12.0 * (u * TAU * 3.1 + 1.2).cos()
            }));
            root.spawn((
                ForestGladeLayer {
                    wave_freq: 1.4,
                    wave_phase: 0.5,
                    distance_haze: 0.24,
                    depth_index: 0,
                },
                Mesh2d(back_glade_mesh),
                MeshMaterial2d(glade_mats.add(ForestGladeMaterial::default())),
                Transform::from_xyz(0.0, 0.0, -22.0),
                layer.clone(),
            ));

            // 7. WGSL fBm Creeping Dawn & Twilight Woodland Mist (two soft overlapping layers).
            for &(my, mz, speed, seed, base_op) in &[
                (-175.0_f32, -20.5_f32, 0.28_f32, 0.4_f32, 0.62_f32),
                (-235.0, -15.5, -0.22, 3.7, 0.52),
            ] {
                root.spawn((
                    ForestMistLayer {
                        drift_speed: speed,
                        seed,
                        base_opacity: base_op,
                    },
                    Mesh2d(meshes.add(Rectangle::new(SKY_W, 195.0))),
                    MeshMaterial2d(mist_mats.add(ForestMistMaterial::default())),
                    Transform::from_xyz(0.0, my, mz),
                    layer.clone(),
                ));
            }

            // 8. Midground Rolling Mossy Glade & Sparkling Fairy Woodland Spring.
            let mid_glade_mesh = meshes.add(build_horizon_ribbon_mesh(SKY_W, -440.0, 96, |u| {
                -250.0 + 22.0 * (u * TAU * 1.8 + 2.1).sin() + 9.0 * (u * TAU * 4.0 + 0.3).cos()
            }));
            root.spawn((
                ForestGladeLayer {
                    wave_freq: 1.8,
                    wave_phase: 2.1,
                    distance_haze: 0.12,
                    depth_index: 1,
                },
                Mesh2d(mid_glade_mesh),
                MeshMaterial2d(glade_mats.add(ForestGladeMaterial::default())),
                Transform::from_xyz(0.0, 0.0, -17.0),
                layer.clone(),
            ));

            // Woodland fairy spring reflecting sky, moon, and bioluminescent mushrooms (safe 60% zone!).
            let spring_mesh = meshes.add(build_svg_polygon_mesh(
                "M -148 2 C -122 24 -42 30 18 26 C 88 22 146 10 142 -6 \
                 C 138 -24 64 -34 -18 -32 C -98 -30 -166 -16 -148 2 Z",
                12,
            ));
            let spring_mat = water_mats.add(DesertWaterMaterial {
                data: DesertWaterUniform {
                    sky_zenith: LinearRgba::rgb(0.14, 0.52, 0.78),
                    sky_horizon: LinearRgba::rgb(0.70, 0.92, 0.80),
                    shore: Vec4::ZERO,
                    deep_water: LinearRgba::rgb(0.05, 0.30, 0.34),
                    glint_color: LinearRgba::rgb(0.86, 1.0, 0.92),
                    params: Vec4::new(0.0, 1.0, 0.5, 0.0),
                },
            });
            root.spawn((
                ForestSpringWater,
                Mesh2d(spring_mesh),
                MeshMaterial2d(spring_mat),
                Transform::from_xyz(0.0, -288.0, -14.8),
                layer.clone(),
            ));

            // Mossy stepping pebbles & floating lily pads with pink water-lily buds.
            for &(px, py, rx, ry) in &[
                (-142.0_f32, -296.0_f32, 16.0_f32, 8.0_f32),
                (-116.0, -308.0, 12.0, 6.5),
                (128.0, -300.0, 15.0, 7.5),
                (148.0, -286.0, 11.0, 6.0),
            ] {
                root.spawn((
                    Mesh2d(meshes.add(Ellipse::new(rx, ry))),
                    MeshMaterial2d(pebble_mat.clone()),
                    Transform::from_xyz(px, py, -14.0),
                    layer.clone(),
                ));
            }
            for &(lx, ly, sc, rot, has_bud) in &[
                (-66.0_f32, -284.0_f32, 0.92_f32, 0.25_f32, true),
                (58.0, -294.0, 0.85, -0.40, true),
                (-16.0, -298.0, 0.72, 0.80, false),
            ] {
                root.spawn((
                    Mesh2d(lily_pad_mesh.clone()),
                    MeshMaterial2d(lily_mat.clone()),
                    Transform::from_xyz(lx, ly, -13.9)
                        .with_rotation(Quat::from_rotation_z(rot))
                        .with_scale(Vec3::new(sc, sc * 0.62, 1.0)),
                    layer.clone(),
                ));
                if has_bud {
                    root.spawn((
                        Mesh2d(meshes.add(build_svg_polygon_mesh(
                            "M -7 0 Q -9 10 0 13 Q 9 10 7 0 Z",
                            5,
                        ))),
                        MeshMaterial2d(lotus_mat.clone()),
                        Transform::from_xyz(lx - 2.0, ly + 4.0, -13.6).with_scale(Vec3::splat(sc)),
                        layer.clone(),
                    ));
                }
            }

            // 9. Sculpted Bioluminescent Fairytale Mushrooms (WGSL cap shader + soft radial glow halos!).
            // Carefully balanced in safe 60% zone (+/-175..285) + outer widescreen glade edges (+/-410).
            struct MushroomSpec {
                x: f32,
                y: f32,
                scale: f32,
                tilt: f32,
                is_bell: bool,
                day_rgb: [f32; 3],
                spot_rgb: [f32; 3],
                biolum_rgb: [f32; 3],
                gill_rgb: [f32; 3],
                spot_pattern: f32,
                phase: f32,
            }
            let mushrooms: [MushroomSpec; 9] = [
                MushroomSpec {
                    x: -412.0,
                    y: -286.0,
                    scale: 1.05,
                    tilt: 0.08,
                    is_bell: false,
                    day_rgb: [0.84, 0.22, 0.24],
                    spot_rgb: [0.99, 0.95, 0.86],
                    biolum_rgb: [0.24, 0.96, 0.78],
                    gill_rgb: [0.94, 0.85, 0.68],
                    spot_pattern: 1.0,
                    phase: 0.2,
                },
                MushroomSpec {
                    x: -284.0,
                    y: -278.0,
                    scale: 1.12,
                    tilt: 0.06,
                    is_bell: false,
                    day_rgb: [0.86, 0.24, 0.22],
                    spot_rgb: [1.0, 0.96, 0.86],
                    biolum_rgb: [0.22, 0.96, 0.76],
                    gill_rgb: [0.94, 0.86, 0.68],
                    spot_pattern: 1.0,
                    phase: 0.9,
                },
                MushroomSpec {
                    x: -234.0,
                    y: -292.0,
                    scale: 0.78,
                    tilt: -0.10,
                    is_bell: true,
                    day_rgb: [0.46, 0.32, 0.78],
                    spot_rgb: [0.88, 0.96, 1.0],
                    biolum_rgb: [0.44, 0.82, 1.0],
                    gill_rgb: [0.82, 0.84, 0.96],
                    spot_pattern: 0.0,
                    phase: 1.7,
                },
                MushroomSpec {
                    x: -186.0,
                    y: -282.0,
                    scale: 0.66,
                    tilt: 0.12,
                    is_bell: true,
                    day_rgb: [0.92, 0.64, 0.18],
                    spot_rgb: [1.0, 0.95, 0.76],
                    biolum_rgb: [0.98, 0.84, 0.30],
                    gill_rgb: [0.96, 0.86, 0.58],
                    spot_pattern: 0.0,
                    phase: 2.5,
                },
                MushroomSpec {
                    x: 184.0,
                    y: -284.0,
                    scale: 0.68,
                    tilt: -0.11,
                    is_bell: true,
                    day_rgb: [0.24, 0.66, 0.58],
                    spot_rgb: [0.90, 1.0, 0.94],
                    biolum_rgb: [0.28, 1.0, 0.72],
                    gill_rgb: [0.82, 0.94, 0.86],
                    spot_pattern: 0.0,
                    phase: 3.1,
                },
                MushroomSpec {
                    x: 236.0,
                    y: -290.0,
                    scale: 0.86,
                    tilt: 0.08,
                    is_bell: true,
                    day_rgb: [0.58, 0.32, 0.80],
                    spot_rgb: [0.96, 0.90, 1.0],
                    biolum_rgb: [0.76, 0.48, 1.0],
                    gill_rgb: [0.88, 0.80, 0.96],
                    spot_pattern: 0.0,
                    phase: 3.9,
                },
                MushroomSpec {
                    x: 288.0,
                    y: -276.0,
                    scale: 1.15,
                    tilt: -0.07,
                    is_bell: false,
                    day_rgb: [0.86, 0.25, 0.24],
                    spot_rgb: [1.0, 0.95, 0.86],
                    biolum_rgb: [0.30, 0.94, 0.84],
                    gill_rgb: [0.94, 0.86, 0.68],
                    spot_pattern: 1.0,
                    phase: 4.6,
                },
                MushroomSpec {
                    x: 342.0,
                    y: -294.0,
                    scale: 0.74,
                    tilt: 0.09,
                    is_bell: true,
                    day_rgb: [0.92, 0.62, 0.20],
                    spot_rgb: [1.0, 0.96, 0.78],
                    biolum_rgb: [1.0, 0.82, 0.34],
                    gill_rgb: [0.96, 0.84, 0.58],
                    spot_pattern: 0.0,
                    phase: 5.2,
                },
                MushroomSpec {
                    x: 422.0,
                    y: -284.0,
                    scale: 1.04,
                    tilt: -0.08,
                    is_bell: false,
                    day_rgb: [0.54, 0.30, 0.78],
                    spot_rgb: [0.94, 0.92, 1.0],
                    biolum_rgb: [0.68, 0.50, 1.0],
                    gill_rgb: [0.86, 0.82, 0.94],
                    spot_pattern: 1.0,
                    phase: 5.9,
                },
            ];

            for (mi, spec) in mushrooms.iter().enumerate() {
                let mz = -11.4 + (mi % 3) as f32 * 0.35;
                let cap_y = spec.y + 30.0 * spec.scale;

                // Soft radial bioluminescent halo behind the mushroom cap (smooth falloff, zero hard edges!).
                root.spawn((
                    ForestBiolumAura {
                        phase: spec.phase,
                        rgb: spec.biolum_rgb,
                        base_scale: spec.scale,
                    },
                    Mesh2d(mushroom_glow_mesh.clone()),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(Color::srgba(
                        spec.biolum_rgb[0],
                        spec.biolum_rgb[1],
                        spec.biolum_rgb[2],
                        0.0,
                    )))),
                    Transform::from_xyz(spec.x, cap_y + 6.0 * spec.scale, mz - 0.25)
                        .with_scale(Vec3::splat(spec.scale)),
                    layer.clone(),
                ));

                // Curved sculpted stem.
                root.spawn((
                    ForestMushroomStem,
                    Mesh2d(mushroom_stem_mesh.clone()),
                    MeshMaterial2d(stem_mat.clone()),
                    Transform::from_xyz(spec.x, spec.y, mz)
                        .with_rotation(Quat::from_rotation_z(spec.tilt * 0.45))
                        .with_scale(Vec3::splat(spec.scale)),
                    layer.clone(),
                ));

                // 3D-shaded WGSL mushroom cap with spots & night bioluminescence.
                let cap_mat = mushroom_mats.add(ForestMushroomMaterial::default());
                root.spawn((
                    ForestMushroomCap {
                        day_rgb: spec.day_rgb,
                        spot_rgb: spec.spot_rgb,
                        biolum_rgb: spec.biolum_rgb,
                        gill_rgb: spec.gill_rgb,
                        spot_pattern: spec.spot_pattern,
                        phase: spec.phase,
                    },
                    Mesh2d(if spec.is_bell {
                        mushroom_cap_bell.clone()
                    } else {
                        mushroom_cap_wide.clone()
                    }),
                    MeshMaterial2d(cap_mat),
                    Transform::from_xyz(spec.x, cap_y, mz + 0.15)
                        .with_rotation(Quat::from_rotation_z(spec.tilt))
                        .with_scale(Vec3::splat(spec.scale)),
                    layer.clone(),
                ));
            }

            // 10. Foreground Swaying Ferns, Woodland Grass Tufts & Tiny Blossoms.
            let fern_specs: [(f32, f32, f32, f32, u8); 8] = [
                (-540.0, -365.0, 1.25, -0.34, 0),
                (-465.0, -358.0, 1.05, 0.26, 1),
                (-332.0, -352.0, 0.86, -0.22, 0),
                (-255.0, -356.0, 0.72, 0.18, 1),
                (258.0, -356.0, 0.74, -0.20, 1),
                (338.0, -352.0, 0.88, 0.24, 0),
                (468.0, -358.0, 1.08, -0.28, 1),
                (548.0, -365.0, 1.25, 0.34, 0),
            ];
            for (fi, &(fx, fy, sc, angle, kind)) in fern_specs.iter().enumerate() {
                let col = if kind == 0 {
                    Color::srgb(0.11, 0.40, 0.22)
                } else {
                    Color::srgb(0.18, 0.54, 0.28)
                };
                root.spawn((
                    ForestSwayingFoliage {
                        base_angle: angle,
                        sway_amp: 0.065,
                        phase: fi as f32 * 0.85,
                        tint_kind: kind,
                    },
                    Mesh2d(fern_frond_mesh.clone()),
                    MeshMaterial2d(color_mats.add(ColorMaterial::from_color(col))),
                    Transform::from_xyz(fx, fy, -6.8)
                        .with_rotation(Quat::from_rotation_z(angle))
                        .with_scale(Vec3::splat(sc)),
                    layer.clone(),
                ));
            }

            // Soft rhythmic swaying grass blades across the glade rim + delicate wildflowers.
            for idx in 0..22 {
                let gx = -540.0 + idx as f32 * 51.5;
                let gy = -346.0 + ((idx as f32 * 1.4).sin() * 14.0);
                let base_angle = ((idx as f32 * 2.1).sin()) * 0.22;
                let sc = 0.72 + (idx % 3) as f32 * 0.20;
                root.spawn((
                    ForestSwayingFoliage {
                        base_angle,
                        sway_amp: 0.10,
                        phase: idx as f32 * 0.55,
                        tint_kind: 2,
                    },
                    Mesh2d(grass_blade_mesh.clone()),
                    MeshMaterial2d(
                        color_mats.add(ColorMaterial::from_color(Color::srgb(0.16, 0.50, 0.26))),
                    ),
                    Transform::from_xyz(gx, gy, -6.2)
                        .with_rotation(Quat::from_rotation_z(base_angle))
                        .with_scale(Vec3::splat(sc)),
                    layer.clone(),
                ));

                if idx % 3 == 1 && gx.abs() > 145.0 {
                    let mat = if idx % 2 == 0 {
                        blossom_gold_mat.clone()
                    } else {
                        blossom_lav_mat.clone()
                    };
                    root.spawn((
                        Mesh2d(meshes.add(Circle::new(4.2))),
                        MeshMaterial2d(mat),
                        Transform::from_xyz(gx + 3.0, gy + 36.0 * sc, -5.9),
                        layer.clone(),
                    ));
                }
            }
        });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_forest_sky_celestials_and_beams(
    active: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    mut sky_mats: ResMut<Assets<DiurnalSkyMaterial>>,
    mut moon_mats: ResMut<Assets<DesertMoonMaterial>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    sky_q: Query<&MeshMaterial2d<DiurnalSkyMaterial>, With<ForestSkyBackdrop>>,
    mut sun_q: Query<
        (&mut Transform, &mut Visibility),
        (
            With<ForestSunDisc>,
            Without<ForestSunCorona>,
            Without<ForestSunHalo>,
            Without<ForestMoonCrescent>,
            Without<ForestSunbeam>,
        ),
    >,
    mut corona_q: Query<
        (
            &mut Transform,
            &mut Visibility,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            With<ForestSunCorona>,
            Without<ForestSunDisc>,
            Without<ForestSunHalo>,
            Without<ForestMoonCrescent>,
            Without<ForestSunbeam>,
        ),
    >,
    mut halo_q: Query<
        (
            &mut Transform,
            &mut Visibility,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            With<ForestSunHalo>,
            Without<ForestSunDisc>,
            Without<ForestSunCorona>,
            Without<ForestMoonCrescent>,
            Without<ForestSunbeam>,
        ),
    >,
    mut moon_q: Query<
        (
            &mut Transform,
            &mut Visibility,
            &MeshMaterial2d<DesertMoonMaterial>,
        ),
        (
            With<ForestMoonCrescent>,
            Without<ForestSunDisc>,
            Without<ForestSunCorona>,
            Without<ForestSunHalo>,
            Without<ForestSunbeam>,
        ),
    >,
    mut beam_q: Query<
        (
            &ForestSunbeam,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<ForestSunDisc>,
            Without<ForestSunCorona>,
            Without<ForestSunHalo>,
            Without<ForestMoonCrescent>,
        ),
    >,
    state: Res<FairyForestState>,
) {
    if active.current.as_str() != FAIRY_FOREST_SCENE_ID {
        return;
    }

    let d = clock.diurnal;
    let w = d.weights;
    let t = time.elapsed_secs();

    let sun_x = d.sun.azimuth_x * ARC_RX;
    let sun_y = HORIZON_Y + d.sun.elevation * ARC_RY;

    let moon_x = d.moon.azimuth_x * ARC_RX;
    let moon_y = HORIZON_Y + d.moon.elevation * ARC_RY;

    for handle in &sky_q {
        if let Some(mut mat) = sky_mats.get_mut(&handle.0) {
            mat.data = FAIRY_FOREST_SKY_PALETTE.evaluate_uniform(
                &d,
                t,
                state.celebration_aura,
                SKY_W,
                SKY_H,
                ARC_RX,
                ARC_RY,
                HORIZON_Y,
            );
        }
    }

    let sun_vis = if d.sun.elevation > -0.18 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    let sun_alpha = ((d.sun.elevation + 0.12) / 0.35).clamp(0.0, 1.0);

    for (mut tr, mut vis) in &mut sun_q {
        tr.translation.x = sun_x;
        tr.translation.y = sun_y;
        *vis = sun_vis;
    }
    for (mut tr, mut vis, mat_h) in &mut corona_q {
        tr.translation.x = sun_x;
        tr.translation.y = sun_y;
        tr.rotation = Quat::from_rotation_z(t * 0.22);
        let pulse = 1.0 + 0.06 * (t * 2.1).sin() + state.celebration_aura * 0.16;
        tr.scale = Vec3::splat(pulse);
        *vis = sun_vis;
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = blend_phase_color(
                w,
                [1.0, 0.82, 0.44],
                [1.0, 0.94, 0.62],
                [0.98, 0.48, 0.52],
                [0.8, 0.8, 0.8],
            )
            .with_alpha(0.36 * sun_alpha);
        }
    }
    for (mut tr, mut vis, mat_h) in &mut halo_q {
        tr.translation.x = sun_x;
        tr.translation.y = sun_y;
        tr.scale = Vec3::splat(1.15 + 0.08 * (t * 1.4).cos());
        *vis = sun_vis;
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = blend_phase_color(
                w,
                [1.0, 0.84, 0.52],
                [1.0, 0.96, 0.72],
                [0.98, 0.52, 0.54],
                [0.6, 0.7, 0.8],
            )
            .with_alpha(0.46 * sun_alpha);
        }
    }

    let moon_alpha = ((d.moon.elevation + 0.10) / 0.30).clamp(0.0, 1.0);
    let moon_vis = if d.moon.elevation > -0.15 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for (mut tr, mut vis, mat_h) in &mut moon_q {
        tr.translation.x = moon_x;
        tr.translation.y = moon_y;
        *vis = moon_vis;
        if let Some(mut mat) = moon_mats.get_mut(&mat_h.0) {
            mat.data.params = Vec4::new(moon_alpha, t, d.daylight_factor, state.celebration_aura);
        }
    }

    // Golden sunbeams gently slant with the sun azimuth and glow brightly during morning & day.
    let beam_visibility = (d.daylight_factor * 0.85 + w.morning * 0.45).clamp(0.0, 1.0)
        * (1.0 - state.glow_dim * 0.65);
    let beam_col = blend_phase_color(
        w,
        [1.0, 0.90, 0.64],
        [0.98, 1.0, 0.78],
        [1.0, 0.68, 0.62],
        [0.52, 0.78, 0.92],
    );
    for (beam, mut tr, mat_h) in &mut beam_q {
        tr.translation.x = beam.base_x + (t * 0.35 + beam.phase).sin() * 12.0;
        let tilt = (-0.24 - d.sun.azimuth_x * 0.16).clamp(-0.42, 0.18);
        tr.rotation = Quat::from_rotation_z(tilt);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let shimmer = 0.76 + 0.24 * (t * 1.1 + beam.phase).sin();
            let alpha = (0.14 * beam_visibility * beam.intensity * shimmer
                + state.celebration_aura * 0.08)
                .clamp(0.0, 0.28);
            mat.color = beam_col.with_alpha(alpha);
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_forest_trees_mist_and_glade(
    active: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    state: Res<FairyForestState>,
    mut bark_mats: ResMut<Assets<ForestBarkMaterial>>,
    mut glade_mats: ResMut<Assets<ForestGladeMaterial>>,
    mut mist_mats: ResMut<Assets<ForestMistMaterial>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    ridge_q: Query<(&ForestDistantRidge, &MeshMaterial2d<ColorMaterial>)>,
    bark_q: Query<(&ForestOakBark, &MeshMaterial2d<ForestBarkMaterial>)>,
    mut canopy_q: Query<
        (
            &ForestCanopyLayer,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<ForestDistantRidge>,
            Without<ForestHollowLanternGlow>,
            Without<ForestHollowLanternCore>,
        ),
    >,
    mut lan_glow_q: Query<
        (
            &ForestHollowLanternGlow,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            Without<ForestCanopyLayer>,
            Without<ForestDistantRidge>,
            Without<ForestHollowLanternCore>,
        ),
    >,
    lan_core_q: Query<
        (&ForestHollowLanternCore, &MeshMaterial2d<ColorMaterial>),
        (
            Without<ForestCanopyLayer>,
            Without<ForestDistantRidge>,
            Without<ForestHollowLanternGlow>,
        ),
    >,
    mist_q: Query<(&ForestMistLayer, &MeshMaterial2d<ForestMistMaterial>)>,
    glade_q: Query<(&ForestGladeLayer, &MeshMaterial2d<ForestGladeMaterial>)>,
) {
    if active.current.as_str() != FAIRY_FOREST_SCENE_ID {
        return;
    }

    let d = clock.diurnal;
    let w = d.weights;
    let t = time.elapsed_secs();
    let night_factor = (1.0 - d.daylight_factor).clamp(0.0, 1.0);
    let active_body = if d.daylight_factor >= 0.35 {
        d.sun
    } else {
        d.moon
    };

    // Distant woodland silhouette ridges with aerial depth color.
    let far_col = blend_phase_color(
        w,
        [0.34, 0.44, 0.50],
        [0.24, 0.52, 0.46],
        [0.34, 0.22, 0.42],
        [0.06, 0.11, 0.22],
    );
    let mid_col = blend_phase_color(
        w,
        [0.20, 0.34, 0.32],
        [0.14, 0.38, 0.28],
        [0.22, 0.14, 0.30],
        [0.04, 0.08, 0.16],
    );
    for (ridge, mat_h) in &ridge_q {
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = if ridge.depth_layer == 0 {
                far_col
            } else {
                mid_col
            };
        }
    }

    // Ancient oak WGSL bark uniforms.
    let bark_lit = blend_phase_color(
        w,
        [0.48, 0.32, 0.22],
        [0.42, 0.28, 0.18],
        [0.42, 0.22, 0.24],
        [0.14, 0.18, 0.26],
    )
    .to_linear();
    let bark_shade = blend_phase_color(
        w,
        [0.18, 0.13, 0.14],
        [0.14, 0.10, 0.08],
        [0.14, 0.08, 0.16],
        [0.04, 0.06, 0.12],
    )
    .to_linear();
    let moss_lin = blend_phase_color(
        w,
        [0.22, 0.52, 0.28],
        [0.20, 0.58, 0.26],
        [0.20, 0.34, 0.28],
        [0.08, 0.30, 0.26],
    )
    .to_linear();
    let rim_lin = blend_phase_color(
        w,
        [1.0, 0.82, 0.54],
        [0.88, 0.96, 0.66],
        [0.98, 0.50, 0.56],
        [0.48, 0.78, 0.92],
    )
    .to_linear();
    let lantern_strength = ((night_factor * 0.95 + w.evening * 0.55).clamp(0.0, 1.0)
        * (1.0 - state.glow_dim * 0.65)
        + state.celebration_aura * 0.45)
        .clamp(0.0, 1.35);

    for (oak, mat_h) in &bark_q {
        if let Some(mut mat) = bark_mats.get_mut(&mat_h.0) {
            mat.data = ForestBarkUniform {
                bark_lit,
                bark_shade,
                moss_color: moss_lin,
                rim_color: rim_lin,
                params: Vec4::new(active_body.azimuth_x, d.daylight_factor, t, oak.side_sign),
                details: Vec4::new(
                    oak.moss_density,
                    if oak.has_lantern {
                        lantern_strength
                    } else {
                        0.0
                    },
                    oak.lantern_v,
                    state.glow_dim,
                ),
            };
        }
    }

    // Lush swaying overhead canopy layers.
    let canopy_lit = blend_phase_color(
        w,
        [0.24, 0.52, 0.30],
        [0.18, 0.54, 0.26],
        [0.24, 0.26, 0.32],
        [0.06, 0.18, 0.22],
    );
    let canopy_dark = blend_phase_color(
        w,
        [0.12, 0.30, 0.22],
        [0.09, 0.30, 0.18],
        [0.13, 0.12, 0.22],
        [0.03, 0.09, 0.14],
    );
    for (canopy, mut tr, mat_h) in &mut canopy_q {
        tr.translation.x = canopy.base_x + (t * 0.65 + canopy.phase).sin() * 4.5;
        tr.translation.y = canopy.base_y + (t * 0.52 + canopy.phase).cos() * 2.5;
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = if canopy.is_lit {
                canopy_lit
            } else {
                canopy_dark
            };
        }
    }

    // Cozy dusk/night hollow-tree lanterns.
    for (glow, mut tr, mat_h) in &mut lan_glow_q {
        let flicker = 0.84 + 0.16 * (t * 5.8 + glow.phase).sin();
        tr.scale = Vec3::splat(0.92 + 0.12 * flicker + state.celebration_aura * 0.25);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = Color::srgba(
                1.0,
                0.76,
                0.28,
                (0.58 * lantern_strength * flicker).clamp(0.0, 0.85),
            );
        }
    }
    for (core, mat_h) in &lan_core_q {
        let flicker = 0.88 + 0.12 * (t * 6.4 + core.phase).sin();
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let lit = (lantern_strength * flicker).clamp(0.0, 1.0);
            mat.color = Color::srgb(0.18 + 0.82 * lit, 0.13 + 0.77 * lit, 0.08 + 0.48 * lit);
        }
    }

    // Curling WGSL fBm woodland mist (strongest at dawn, soft at dusk/night, swells gently on wrong answer).
    let mist_strength = (w.morning * 0.82
        + w.evening * 0.34
        + w.night * 0.28
        + w.day * 0.08
        + state.glow_dim * 0.38)
        .clamp(0.0, 1.0);
    let mist_base = blend_phase_color(
        w,
        [0.98, 0.90, 0.82],
        [0.86, 0.96, 0.90],
        [0.84, 0.62, 0.74],
        [0.24, 0.44, 0.56],
    )
    .to_linear();
    let mist_accent = blend_phase_color(
        w,
        [1.0, 0.80, 0.58],
        [0.94, 1.0, 0.88],
        [0.98, 0.58, 0.64],
        [0.28, 0.78, 0.76],
    )
    .to_linear();
    for (mist, mat_h) in &mist_q {
        if let Some(mut mat) = mist_mats.get_mut(&mat_h.0) {
            mat.data = ForestMistUniform {
                mist_color: mist_base,
                accent_color: mist_accent,
                params: Vec4::new(
                    t,
                    mist.base_opacity * mist_strength,
                    mist.drift_speed,
                    mist.seed,
                ),
            };
        }
    }

    // Rolling WGSL mossy glade floors.
    let lit_moss = blend_phase_color(
        w,
        [0.26, 0.52, 0.28],
        [0.24, 0.58, 0.24],
        [0.24, 0.32, 0.30],
        [0.07, 0.22, 0.22],
    )
    .to_linear();
    let deep_moss = blend_phase_color(
        w,
        [0.10, 0.26, 0.20],
        [0.09, 0.30, 0.16],
        [0.10, 0.12, 0.22],
        [0.02, 0.08, 0.14],
    )
    .to_linear();
    let crest_rim = blend_phase_color(
        w,
        [0.84, 0.88, 0.56],
        [0.62, 0.90, 0.42],
        [0.74, 0.46, 0.58],
        [0.24, 0.58, 0.62],
    )
    .to_linear();
    let biolum_strength = ((night_factor * 0.92 + w.evening * 0.45).clamp(0.0, 1.0)
        * (1.0 - state.glow_dim * 0.65))
        .clamp(0.0, 1.0);
    let dew = (w.morning * 0.95 + w.day * 0.35).clamp(0.0, 1.0);

    for (glade, mat_h) in &glade_q {
        if let Some(mut mat) = glade_mats.get_mut(&mat_h.0) {
            let depth_dim = if glade.depth_index == 0 { 0.84 } else { 1.0 };
            mat.data = ForestGladeUniform {
                lit_moss: LinearRgba::rgb(
                    lit_moss.red * depth_dim,
                    lit_moss.green * depth_dim,
                    lit_moss.blue * depth_dim,
                ),
                deep_moss: LinearRgba::rgb(
                    deep_moss.red * depth_dim,
                    deep_moss.green * depth_dim,
                    deep_moss.blue * depth_dim,
                ),
                crest_rim,
                mist_color: mist_base,
                params: Vec4::new(active_body.azimuth_x, d.daylight_factor, t, dew),
                contour: Vec4::new(
                    glade.wave_freq,
                    glade.wave_phase,
                    glade.distance_haze,
                    if glade.depth_index == 1 {
                        biolum_strength
                    } else {
                        biolum_strength * 0.4
                    },
                ),
                accent: Vec4::new(state.celebration_aura, state.glow_dim, 0.39, 0.61),
            };
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_forest_mushrooms_water_and_foliage(
    active: Res<ActiveScene>,
    clock: Res<GameClockState>,
    time: Res<Time>,
    mut state: ResMut<FairyForestState>,
    mut mushroom_mats: ResMut<Assets<ForestMushroomMaterial>>,
    mut water_mats: ResMut<Assets<DesertWaterMaterial>>,
    mut color_mats: ResMut<Assets<ColorMaterial>>,
    cap_q: Query<(&ForestMushroomCap, &MeshMaterial2d<ForestMushroomMaterial>)>,
    mut aura_q: Query<
        (
            &ForestBiolumAura,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (Without<ForestSwayingFoliage>, Without<ForestMushroomStem>),
    >,
    stem_q: Query<
        &MeshMaterial2d<ColorMaterial>,
        (
            With<ForestMushroomStem>,
            Without<ForestBiolumAura>,
            Without<ForestSwayingFoliage>,
        ),
    >,
    water_q: Query<&MeshMaterial2d<DesertWaterMaterial>, With<ForestSpringWater>>,
    mut foliage_q: Query<
        (
            &ForestSwayingFoliage,
            &mut Transform,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (Without<ForestBiolumAura>, Without<ForestMushroomStem>),
    >,
) {
    if active.current.as_str() != FAIRY_FOREST_SCENE_ID {
        return;
    }

    let dt = time.delta_secs().min(0.05);
    let t = time.elapsed_secs();
    state.celebration_aura = (state.celebration_aura - dt * 0.60).max(0.0);
    state.glow_dim = (state.glow_dim - dt * 0.50).max(0.0);

    let d = clock.diurnal;
    let w = d.weights;
    let night_factor = (1.0 - d.daylight_factor).clamp(0.0, 1.0);
    let biolum_base =
        (night_factor * 0.95 + w.evening * 0.45 + 0.08 * d.daylight_factor).clamp(0.0, 1.0);
    let active_body = if d.daylight_factor >= 0.35 {
        d.sun
    } else {
        d.moon
    };

    // Update WGSL mushroom caps.
    for (cap, mat_h) in &cap_q {
        if let Some(mut mat) = mushroom_mats.get_mut(&mat_h.0) {
            mat.data = ForestMushroomUniform {
                day_cap_color: Color::srgb(cap.day_rgb[0], cap.day_rgb[1], cap.day_rgb[2])
                    .to_linear(),
                spot_color: Color::srgb(cap.spot_rgb[0], cap.spot_rgb[1], cap.spot_rgb[2])
                    .to_linear(),
                biolum_color: Color::srgb(cap.biolum_rgb[0], cap.biolum_rgb[1], cap.biolum_rgb[2])
                    .to_linear(),
                gill_color: Color::srgb(cap.gill_rgb[0], cap.gill_rgb[1], cap.gill_rgb[2])
                    .to_linear(),
                params: Vec4::new(d.daylight_factor, biolum_base, t, cap.phase),
                style: Vec4::new(
                    active_body.azimuth_x,
                    cap.spot_pattern,
                    state.celebration_aura,
                    state.glow_dim,
                ),
            };
        }
    }

    // Update mushroom stems diurnal tint.
    let stem_col = blend_phase_color(
        w,
        [0.94, 0.86, 0.74],
        [0.94, 0.89, 0.76],
        [0.80, 0.66, 0.72],
        [0.36, 0.48, 0.52],
    );
    if let Some(mat_h) = stem_q.iter().next()
        && let Some(mut mat) = color_mats.get_mut(&mat_h.0)
    {
        mat.color = stem_col;
    }

    // Smooth radial bioluminescent halos behind each mushroom.
    let glow_power = ((night_factor * 0.90 + w.evening * 0.42).clamp(0.0, 1.0)
        * (1.0 - state.glow_dim * 0.75)
        + state.celebration_aura * 0.62)
        .clamp(0.0, 1.35);
    for (aura, mut tr, mat_h) in &mut aura_q {
        let pulse = 0.80 + 0.20 * (t * 1.9 + aura.phase).sin();
        tr.scale =
            Vec3::splat(aura.base_scale * (0.94 + 0.16 * pulse + state.celebration_aura * 0.25));
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            let alpha = (0.52 * glow_power * pulse).clamp(0.0, 0.82);
            mat.color = Color::srgba(aura.rgb[0], aura.rgb[1], aura.rgb[2], alpha);
        }
    }

    // Woodland fairy spring water shader.
    let zenith = blend_phase_color(
        w,
        FAIRY_FOREST_SKY_PALETTE.zenith_morning,
        FAIRY_FOREST_SKY_PALETTE.zenith_day,
        FAIRY_FOREST_SKY_PALETTE.zenith_evening,
        FAIRY_FOREST_SKY_PALETTE.zenith_night,
    )
    .to_linear();
    let horizon = blend_phase_color(
        w,
        FAIRY_FOREST_SKY_PALETTE.horizon_morning,
        FAIRY_FOREST_SKY_PALETTE.horizon_day,
        FAIRY_FOREST_SKY_PALETTE.horizon_evening,
        FAIRY_FOREST_SKY_PALETTE.horizon_night,
    )
    .to_linear();
    let deep_w = blend_phase_color(
        w,
        [0.08, 0.30, 0.34],
        [0.06, 0.34, 0.34],
        [0.10, 0.14, 0.28],
        [0.02, 0.10, 0.18],
    )
    .to_linear();
    let glint = blend_phase_color(
        w,
        [1.0, 0.90, 0.62],
        [0.90, 1.0, 0.88],
        [0.98, 0.60, 0.70],
        [0.42, 0.96, 0.88],
    )
    .to_linear();
    let body_u = (active_body.azimuth_x * 0.4 + 0.5).clamp(0.1, 0.9);
    for mat_h in &water_q {
        if let Some(mut mat) = water_mats.get_mut(&mat_h.0) {
            mat.data = DesertWaterUniform {
                sky_zenith: zenith,
                sky_horizon: horizon,
                shore: Vec4::ZERO,
                deep_water: deep_w,
                glint_color: glint,
                params: Vec4::new(t, d.daylight_factor, body_u, glow_power * 0.45),
            };
        }
    }

    // Gentle swaying ferns & grass blades tinted by time of day.
    let fern_dark = blend_phase_color(
        w,
        [0.14, 0.38, 0.24],
        [0.11, 0.42, 0.22],
        [0.14, 0.18, 0.26],
        [0.04, 0.14, 0.18],
    );
    let fern_lit = blend_phase_color(
        w,
        [0.22, 0.54, 0.28],
        [0.18, 0.56, 0.28],
        [0.20, 0.26, 0.30],
        [0.06, 0.22, 0.24],
    );
    for (fol, mut tr, mat_h) in &mut foliage_q {
        let sway = (t * 1.45 + fol.phase).sin() * fol.sway_amp;
        tr.rotation = Quat::from_rotation_z(fol.base_angle + sway);
        if let Some(mut mat) = color_mats.get_mut(&mat_h.0) {
            mat.color = if fol.tint_kind == 0 {
                fern_dark
            } else {
                fern_lit
            };
        }
    }
}

fn emit_forest_particles_and_feedback(
    active: Res<ActiveScene>,
    clock: Res<GameClockState>,
    loop_state: Res<GameLoopState>,
    time: Res<Time>,
    mut state: ResMut<FairyForestState>,
    mut answers: MessageReader<AnswerEvaluatedMessage>,
    mut bursts: MessageWriter<ParticleBurstMessage>,
) {
    if active.current.as_str() != FAIRY_FOREST_SCENE_ID {
        for _ in answers.read() {}
        return;
    }

    let dt = time.delta_secs().min(0.05);
    let t = time.elapsed_secs();
    let daylight = clock.diurnal.daylight_factor;

    // Continuous celebratory spiral of golden & emerald sparks around the oak clock!
    if state.spiral_timer > 0.0 {
        state.spiral_timer = (state.spiral_timer - dt).max(0.0);
        state.spiral_angle += dt * 7.8;
        let r = 175.0 + 38.0 * (state.spiral_angle * 0.6).sin();
        let ox = state.spiral_angle.cos() * r;
        let oy = state.spiral_angle.sin() * r;
        bursts.write(ParticleBurstMessage {
            origin: Vec2::new(ox, oy),
            spread: Vec2::new(14.0, 14.0),
            count: 2,
            shape: ParticleShape::Star,
            colors: vec![
                Color::srgb(1.0, 0.90, 0.34),
                Color::srgb(0.32, 1.0, 0.72),
                Color::srgb(0.92, 0.74, 1.0),
            ],
            speed_min: 22.0,
            speed_max: 68.0,
            angle_min_rad: state.spiral_angle + 1.0,
            angle_max_rad: state.spiral_angle + 2.0,
            gravity: Vec2::new(0.0, 18.0),
            lifetime_min: 0.55,
            lifetime_max: 1.05,
            start_scale: 0.78,
            end_scale: 0.14,
            z_depth: 5.5,
        });
    }

    state.ambient_timer += dt;
    let ambient_interval = if matches!(loop_state.phase, GameLoopPhase::Spinning) {
        0.16
    } else {
        0.48
    };
    if state.ambient_timer >= ambient_interval {
        state.ambient_timer = 0.0;
        if daylight > 0.45 {
            // Drifting white dandelion puffs & golden pollen sun-motes by day.
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(-300.0 + (t * 0.35).sin() * 240.0, 110.0),
                spread: Vec2::new(180.0, 130.0),
                count: 2,
                shape: ParticleShape::Circle,
                colors: vec![
                    Color::srgba(1.0, 0.99, 0.94, 0.78),
                    Color::srgba(1.0, 0.94, 0.62, 0.68),
                ],
                speed_min: 14.0,
                speed_max: 34.0,
                angle_min_rad: -0.35,
                angle_max_rad: 0.38,
                gravity: Vec2::new(10.0, -3.5),
                lifetime_min: 2.6,
                lifetime_max: 4.4,
                start_scale: 0.46,
                end_scale: 0.24,
                z_depth: -2.0,
            });
        } else {
            // Bioluminescent rising mushroom spores & meandering golden-emerald fireflies at night!
            let side = if (t * 0.9).sin() >= 0.0 {
                245.0
            } else {
                -245.0
            };
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(side, -245.0),
                spread: Vec2::new(105.0, 45.0),
                count: 3,
                shape: ParticleShape::Diamond,
                colors: vec![
                    Color::srgb(0.30, 1.0, 0.78),
                    Color::srgb(1.0, 0.92, 0.42),
                    Color::srgb(0.76, 0.56, 1.0),
                ],
                speed_min: 18.0,
                speed_max: 46.0,
                angle_min_rad: PI * 0.25,
                angle_max_rad: PI * 0.75,
                gravity: Vec2::new((t * 1.3).sin() * 8.0, 12.0),
                lifetime_min: 2.0,
                lifetime_max: 3.6,
                start_scale: 0.58,
                end_scale: 0.14,
                z_depth: -2.0,
            });
        }
    }

    for ev in answers.read() {
        if ev.evaluation.is_correct {
            state.celebration_aura = 1.45;
            state.spiral_timer = 1.4;
            // Radiant central fairy spark burst around the oak clock.
            bursts.write(ParticleBurstMessage {
                origin: Vec2::ZERO,
                spread: Vec2::new(110.0, 110.0),
                count: 42,
                shape: ParticleShape::Star,
                colors: vec![
                    Color::srgb(1.0, 0.88, 0.28),
                    Color::srgb(0.28, 1.0, 0.74),
                    Color::srgb(0.82, 0.58, 1.0),
                    Color::srgb(1.0, 0.96, 0.78),
                ],
                speed_min: 105.0,
                speed_max: 255.0,
                angle_min_rad: 0.0,
                angle_max_rad: TAU,
                gravity: Vec2::new(0.0, -75.0),
                lifetime_min: 1.3,
                lifetime_max: 2.3,
                start_scale: 1.25,
                end_scale: 0.26,
                z_depth: 5.0,
            });
            // Twin mushroom-glade bioluminescent spore fountains!
            for &pos in &[Vec2::new(-250.0, -235.0), Vec2::new(255.0, -235.0)] {
                bursts.write(ParticleBurstMessage {
                    origin: pos,
                    spread: Vec2::new(42.0, 16.0),
                    count: 14,
                    shape: ParticleShape::Diamond,
                    colors: vec![
                        Color::srgb(0.26, 1.0, 0.78),
                        Color::srgb(1.0, 0.90, 0.36),
                        Color::srgb(0.76, 0.54, 1.0),
                    ],
                    speed_min: 68.0,
                    speed_max: 165.0,
                    angle_min_rad: PI * 0.26,
                    angle_max_rad: PI * 0.74,
                    gravity: Vec2::new(0.0, -35.0),
                    lifetime_min: 1.2,
                    lifetime_max: 2.2,
                    start_scale: 0.92,
                    end_scale: 0.18,
                    z_depth: 4.5,
                });
            }
        } else {
            state.glow_dim = 1.0;
            // Gentle downward drift of muted twilight leaves & mist motes.
            bursts.write(ParticleBurstMessage {
                origin: Vec2::new(0.0, 130.0),
                spread: Vec2::new(260.0, 60.0),
                count: 20,
                shape: ParticleShape::Circle,
                colors: vec![
                    Color::srgba(0.60, 0.74, 0.72, 0.50),
                    Color::srgba(0.76, 0.64, 0.50, 0.45),
                ],
                speed_min: 20.0,
                speed_max: 52.0,
                angle_min_rad: -PI * 0.72,
                angle_max_rad: -PI * 0.28,
                gravity: Vec2::new(8.0, -20.0),
                lifetime_min: 1.6,
                lifetime_max: 2.8,
                start_scale: 0.85,
                end_scale: 1.25,
                z_depth: 3.5,
            });
        }
    }
}

/// Builds a tapered, organically curved gnarled oak trunk with flaring root base and clean `[0..1]` UVs
/// tailored for [`ForestBarkMaterial`].
pub fn build_gnarled_trunk_mesh(base_width: f32, height: f32, curve_amp: f32) -> Mesh {
    let steps = 28_usize;
    let half_h = height * 0.5;
    let mut positions = Vec::with_capacity((steps + 1) * 2);
    let mut normals = Vec::with_capacity((steps + 1) * 2);
    let mut uvs = Vec::with_capacity((steps + 1) * 2);
    let mut indices = Vec::with_capacity(steps * 6);

    for i in 0..=steps {
        let v = i as f32 / steps as f32;
        let y = -half_h + v * height;
        // Gentle organic S-curve trunk lean.
        let cx = (v * PI * 1.15).sin() * curve_amp;
        // Wide buttress root flare at bottom, slight taper through trunk, gentle crown bough flare at top.
        let root_flare = (1.0 - v).powi(3) * 0.68;
        let crown_flare = v.powi(4) * 0.34;
        let half_w = base_width * 0.5 * (0.78 + root_flare + crown_flare);

        positions.push([cx - half_w, y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([0.0, v]);

        positions.push([cx + half_w, y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([1.0, v]);
    }

    for i in 0..steps {
        let bl = (i * 2) as u32;
        let br = bl + 1;
        let tl = bl + 2;
        let tr = bl + 3;
        indices.extend_from_slice(&[bl, br, tr, bl, tr, tl]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Builds a sculpted fairytale mushroom dome/bell cap with clean `[0..1]` UVs (`u` across cap, `v` rim->apex)
/// tailored for [`ForestMushroomMaterial`].
pub fn build_mushroom_cap_mesh(width: f32, height: f32, bell_pinch: f32, segments: usize) -> Mesh {
    let segs = segments.max(12);
    let hw = width * 0.5;

    let mut positions = Vec::with_capacity(1 + (segs + 1) * 2);
    let mut normals = Vec::with_capacity(1 + (segs + 1) * 2);
    let mut uvs = Vec::with_capacity(1 + (segs + 1) * 2);
    let mut indices = Vec::with_capacity(segs * 6);

    // Build rows from lower slightly arched rim (row 0) up to curved crown apex (row 1..=rows).
    let rows = 8_usize;
    for r in 0..=rows {
        let v = r as f32 / rows as f32;
        // Horizontal radius shrinks smoothly toward apex; bell_pinch sculpts charming conical/bell caps.
        let dome_r = (1.0 - v * v).max(0.0).sqrt();
        let pinched_r = dome_r * (1.0 - bell_pinch * (v * PI).sin());
        for s in 0..=segs {
            let u = s as f32 / segs as f32;
            let sx = (u - 0.5) * 2.0; // [-1..1]
            let x = sx * hw * pinched_r;
            // Subtle downward scalloped skirt along rim (v == 0) rising smoothly to crown height.
            let rim_curve = (1.0 - sx * sx) * height * 0.12 * (1.0 - v);
            let y = v * height + rim_curve;

            positions.push([x, y, 0.0]);
            normals.push([0.0, 0.0, 1.0]);
            uvs.push([u, v]);
        }
    }

    let stride = (segs + 1) as u32;
    for r in 0..rows as u32 {
        for s in 0..segs as u32 {
            let bl = r * stride + s;
            let br = bl + 1;
            let tl = bl + stride;
            let tr = tl + 1;
            indices.extend_from_slice(&[bl, br, tr, bl, tr, tl]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Builds a softly shaded tapered mushroom stem with gentle cylindrical lighting via vertex colors.
fn build_shaded_stem_mesh(base_width: f32, height: f32) -> Mesh {
    let steps = 8_usize;
    let mut positions = Vec::with_capacity((steps + 1) * 3);
    let mut normals = Vec::with_capacity((steps + 1) * 3);
    let mut colors = Vec::with_capacity((steps + 1) * 3);
    let mut uvs = Vec::with_capacity((steps + 1) * 3);
    let mut indices = Vec::with_capacity(steps * 12);

    for i in 0..=steps {
        let v = i as f32 / steps as f32;
        let y = v * height;
        let cx = (v * PI).sin() * 2.5;
        let hw = base_width * 0.5 * (1.12 - 0.34 * v);
        // Subtle shadow directly under the mushroom cap (near v -> 1.0).
        let cap_ao = 1.0 - 0.30 * (v * v);

        for (xi, (dx, shade)) in [(-hw, 0.72_f32), (0.0, 1.0_f32), (hw, 0.66_f32)]
            .iter()
            .enumerate()
        {
            positions.push([cx + dx, y, 0.0]);
            normals.push([0.0, 0.0, 1.0]);
            let s = shade * cap_ao;
            colors.push([s, s * 0.98, s * 0.94, 1.0]);
            uvs.push([xi as f32 * 0.5, v]);
        }
    }

    for i in 0..steps as u32 {
        let row = i * 3;
        let next = row + 3;
        indices.extend_from_slice(&[
            row,
            row + 1,
            next + 1,
            row,
            next + 1,
            next,
            row + 1,
            row + 2,
            next + 2,
            row + 1,
            next + 2,
            next + 1,
        ]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Builds a soft-feathered diagonal sunbeam shaft with vertex alpha fading smoothly at all 4 sides.
fn build_sunbeam_shaft_mesh(width: f32, height: f32) -> Mesh {
    let hw_top = width * 0.34;
    let hw_bot = width * 0.68;
    let hh = height * 0.5;

    // 3 columns (left transparent, center luminous, right transparent) x 3 rows (top fade, mid, bottom fade).
    let rows: [(f32, f32, f32); 3] = [
        (hh, hw_top, 0.0),
        (hh * 0.15, width * 0.50, 1.0),
        (-hh, hw_bot, 0.0),
    ];
    let mut positions = Vec::with_capacity(9);
    let mut normals = Vec::with_capacity(9);
    let mut colors = Vec::with_capacity(9);
    let mut uvs = Vec::with_capacity(9);

    for (ri, &(y, hw, row_a)) in rows.iter().enumerate() {
        for (ci, &(x, col_a)) in [(-hw, 0.0_f32), (0.0, 1.0_f32), (hw, 0.0_f32)]
            .iter()
            .enumerate()
        {
            positions.push([x, y, 0.0]);
            normals.push([0.0, 0.0, 1.0]);
            colors.push([1.0, 1.0, 1.0, row_a * col_a]);
            uvs.push([ci as f32 * 0.5, ri as f32 * 0.5]);
        }
    }

    let mut indices = Vec::with_capacity(24);
    for r in 0..2_u32 {
        for c in 0..2_u32 {
            let tl = r * 3 + c;
            let tr = tl + 1;
            let bl = tl + 3;
            let br = bl + 1;
            indices.extend_from_slice(&[bl, br, tr, bl, tr, tl]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Builds a smooth concentric radial-falloff disc using vertex alpha for soft sun, lantern & mushroom glows.
fn build_radial_glow_mesh(radius: f32, segments: usize) -> Mesh {
    let segs = segments.max(12);
    let rings: [(f32, f32); 3] = [(0.36, 0.52), (0.70, 0.16), (1.0, 0.0)];

    let mut positions = Vec::with_capacity(1 + rings.len() * segs);
    let mut normals = Vec::with_capacity(1 + rings.len() * segs);
    let mut colors = Vec::with_capacity(1 + rings.len() * segs);
    let mut uvs = Vec::with_capacity(1 + rings.len() * segs);
    let mut indices = Vec::with_capacity(segs * 3 + (rings.len() - 1) * segs * 6);

    positions.push([0.0, 0.0, 0.0]);
    normals.push([0.0, 0.0, 1.0]);
    colors.push([1.0, 1.0, 1.0, 1.0]);
    uvs.push([0.5, 0.5]);

    for &(frac, alpha) in &rings {
        let r = radius * frac;
        for i in 0..segs {
            let a = (i as f32 / segs as f32) * TAU;
            let (ca, sa) = (a.cos(), a.sin());
            positions.push([ca * r, sa * r, 0.0]);
            normals.push([0.0, 0.0, 1.0]);
            colors.push([1.0, 1.0, 1.0, alpha]);
            uvs.push([0.5 + ca * frac * 0.5, 0.5 + sa * frac * 0.5]);
        }
    }

    for i in 0..segs {
        let next = (i + 1) % segs;
        indices.extend_from_slice(&[0, 1 + i as u32, 1 + next as u32]);
    }

    for ring_idx in 0..(rings.len() - 1) {
        let base_in = 1 + (ring_idx * segs) as u32;
        let base_out = 1 + ((ring_idx + 1) * segs) as u32;
        for i in 0..segs {
            let next = ((i + 1) % segs) as u32;
            let i0 = base_in + i as u32;
            let i1 = base_in + next;
            let o0 = base_out + i as u32;
            let o1 = base_out + next;
            indices.extend_from_slice(&[i0, o0, o1, i0, o1, i1]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}
