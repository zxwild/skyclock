use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use clock_core::{PhaseWeights, SceneId, SceneMetadata};

use crate::resources::{ClockTheme, GameClockState, SpawnSceneMessage};
use crate::scene_plugin::{ClockScenePlugin, SceneRoot};
use crate::viewport::{SCENE_2D_LAYER, WORLD_HEIGHT};

pub const BASE_SKY_SCENE_ID: &str = "base_sky";

/// Built-in procedural diurnal sky scene used in Stage 2 before themed worlds (Desert, Castle)
/// are plugged in. Demonstrates full diurnal palette sync, Sun/Moon motion, stars, and hills.
pub struct BaseDiurnalScenePlugin;

impl ClockScenePlugin for BaseDiurnalScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(BASE_SKY_SCENE_ID),
            title_i18n_key: "app-title".to_string(),
            description_i18n_key: "scene-select-title".to_string(),
            music_profile_id: "default".to_string(),
            accent_rgb: [0.32, 0.62, 0.90],
        }
    }

    fn build_scene(&self, app: &mut App) {
        app.add_systems(Update, (spawn_base_sky_scene, animate_base_sky_scene));
    }
}

#[derive(Component)]
struct SkyUpperBand;

#[derive(Component)]
struct SkyHorizonBand;

#[derive(Component)]
struct SunBody;

#[derive(Component)]
struct SunHalo;

#[derive(Component)]
struct MoonBody;

#[derive(Component)]
struct MoonShadow;

#[derive(Component)]
struct StarSprite {
    phase: f32,
}

#[derive(Component)]
struct FarHill;

#[derive(Component)]
struct NearHill;

fn spawn_base_sky_scene(
    mut commands: Commands,
    mut spawn_events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut theme: ResMut<ClockTheme>,
) {
    let should_spawn = spawn_events
        .read()
        .any(|ev| ev.0.as_str() == BASE_SKY_SCENE_ID);
    if !should_spawn {
        return;
    }

    *theme = ClockTheme::default();

    let layer = RenderLayers::layer(SCENE_2D_LAYER);
    let sky_w = 2400.0;

    let sky_upper_mat = materials.add(ColorMaterial::from_color(Color::srgb(0.24, 0.56, 0.88)));
    let sky_horizon_mat = materials.add(ColorMaterial::from_color(Color::srgb(0.62, 0.82, 0.96)));
    let sun_mat = materials.add(ColorMaterial::from_color(Color::srgb(1.0, 0.92, 0.42)));
    let sun_halo_mat = materials.add(ColorMaterial::from_color(Color::srgba(
        1.0, 0.84, 0.34, 0.30,
    )));
    let moon_mat = materials.add(ColorMaterial::from_color(Color::srgb(0.92, 0.95, 1.0)));
    let moon_shadow_mat = materials.add(ColorMaterial::from_color(Color::srgba(
        0.10, 0.14, 0.30, 0.92,
    )));
    let far_hill_mat = materials.add(ColorMaterial::from_color(Color::srgb(0.26, 0.58, 0.42)));
    let near_hill_mat = materials.add(ColorMaterial::from_color(Color::srgb(0.18, 0.46, 0.30)));

    commands
        .spawn((
            Name::new("BaseDiurnalSceneRoot"),
            SceneRoot,
            Transform::default(),
            Visibility::Visible,
            layer.clone(),
        ))
        .with_children(|root| {
            // Upper sky canvas.
            root.spawn((
                SkyUpperBand,
                Mesh2d(meshes.add(Rectangle::new(sky_w, WORLD_HEIGHT * 1.4))),
                MeshMaterial2d(sky_upper_mat),
                Transform::from_xyz(0.0, 80.0, -50.0),
                layer.clone(),
            ));

            // Lower horizon atmospheric glow band.
            root.spawn((
                SkyHorizonBand,
                Mesh2d(meshes.add(Rectangle::new(sky_w, WORLD_HEIGHT * 0.65))),
                MeshMaterial2d(sky_horizon_mat),
                Transform::from_xyz(0.0, -160.0, -45.0),
                layer.clone(),
            ));

            // Procedural stars (visible at night and twilight).
            let star_mesh = meshes.add(Circle::new(2.8));
            for i in 0..32_u32 {
                let fx = ((i * 73 + 19) % 100) as f32 / 100.0;
                let fy = ((i * 41 + 11) % 100) as f32 / 100.0;
                let x = (fx - 0.5) * 1450.0;
                let y = 40.0 + fy * 300.0;
                let star_mat = materials.add(ColorMaterial::from_color(Color::srgba(
                    1.0, 0.98, 0.88, 0.0,
                )));
                root.spawn((
                    StarSprite {
                        phase: i as f32 * 0.73,
                    },
                    Mesh2d(star_mesh.clone()),
                    MeshMaterial2d(star_mat),
                    Transform::from_xyz(x, y, -40.0),
                    layer.clone(),
                ));
            }

            // Sun halo + disc.
            root.spawn((
                SunHalo,
                Mesh2d(meshes.add(Circle::new(72.0))),
                MeshMaterial2d(sun_halo_mat),
                Transform::from_xyz(0.0, 240.0, -32.0),
                layer.clone(),
            ));
            root.spawn((
                SunBody,
                Mesh2d(meshes.add(Circle::new(42.0))),
                MeshMaterial2d(sun_mat),
                Transform::from_xyz(0.0, 240.0, -30.0),
                layer.clone(),
            ));

            // Moon disc + crescent shadow.
            root.spawn((
                MoonBody,
                Mesh2d(meshes.add(Circle::new(34.0))),
                MeshMaterial2d(moon_mat),
                Transform::from_xyz(0.0, -240.0, -30.0),
                layer.clone(),
            ));
            root.spawn((
                MoonShadow,
                Mesh2d(meshes.add(Circle::new(30.0))),
                MeshMaterial2d(moon_shadow_mat),
                Transform::from_xyz(12.0, -234.0, -29.0),
                layer.clone(),
            ));

            // Layered stylized rolling horizon hills.
            root.spawn((
                FarHill,
                Mesh2d(meshes.add(Ellipse::new(820.0, 210.0))),
                MeshMaterial2d(far_hill_mat),
                Transform::from_xyz(-260.0, -355.0, -20.0),
                layer.clone(),
            ));
            root.spawn((
                NearHill,
                Mesh2d(meshes.add(Ellipse::new(880.0, 200.0))),
                MeshMaterial2d(near_hill_mat),
                Transform::from_xyz(290.0, -385.0, -15.0),
                layer.clone(),
            ));
        });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn animate_base_sky_scene(
    clock: Res<GameClockState>,
    time: Res<Time>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    upper_q: Query<&MeshMaterial2d<ColorMaterial>, With<SkyUpperBand>>,
    horizon_q: Query<&MeshMaterial2d<ColorMaterial>, With<SkyHorizonBand>>,
    far_hill_q: Query<&MeshMaterial2d<ColorMaterial>, With<FarHill>>,
    near_hill_q: Query<&MeshMaterial2d<ColorMaterial>, With<NearHill>>,
    mut sun_q: Query<
        (&mut Transform, &mut Visibility),
        (
            With<SunBody>,
            Without<SunHalo>,
            Without<MoonBody>,
            Without<MoonShadow>,
        ),
    >,
    mut halo_q: Query<
        (&mut Transform, &mut Visibility),
        (
            With<SunHalo>,
            Without<SunBody>,
            Without<MoonBody>,
            Without<MoonShadow>,
        ),
    >,
    mut moon_q: Query<
        (&mut Transform, &mut Visibility),
        (
            With<MoonBody>,
            Without<SunBody>,
            Without<SunHalo>,
            Without<MoonShadow>,
        ),
    >,
    mut moon_shadow_q: Query<
        (
            &mut Transform,
            &mut Visibility,
            &MeshMaterial2d<ColorMaterial>,
        ),
        (
            With<MoonShadow>,
            Without<SunBody>,
            Without<SunHalo>,
            Without<MoonBody>,
        ),
    >,
    stars_q: Query<(&StarSprite, &MeshMaterial2d<ColorMaterial>)>,
) {
    let w = clock.diurnal.weights;

    let sky_top = blend_rgb(
        w,
        [0.44, 0.56, 0.84], // Morning
        [0.20, 0.56, 0.90], // Day
        [0.32, 0.24, 0.56], // Evening
        [0.05, 0.07, 0.18], // Night
    );
    let sky_bot = blend_rgb(
        w,
        [0.98, 0.72, 0.52], // Morning peach
        [0.64, 0.86, 0.98], // Day horizon
        [0.96, 0.46, 0.34], // Evening sunset
        [0.10, 0.14, 0.30], // Night horizon
    );
    let far_hill_col = blend_rgb(
        w,
        [0.38, 0.56, 0.44],
        [0.30, 0.64, 0.44],
        [0.36, 0.28, 0.38],
        [0.08, 0.15, 0.24],
    );
    let near_hill_col = blend_rgb(
        w,
        [0.28, 0.46, 0.34],
        [0.20, 0.52, 0.32],
        [0.24, 0.18, 0.26],
        [0.05, 0.10, 0.17],
    );

    set_material_color(&mut materials, upper_q.iter(), sky_top);
    set_material_color(&mut materials, horizon_q.iter(), sky_bot);
    set_material_color(&mut materials, far_hill_q.iter(), far_hill_col);
    set_material_color(&mut materials, near_hill_q.iter(), near_hill_col);

    // Orbital arc parameters visible comfortably inside even a 4:3 cropped 60% viewport.
    let arc_rx = 340.0;
    let arc_ry = 265.0;
    let horizon_y = -10.0;

    let sun_pos = Vec3::new(
        clock.diurnal.sun.azimuth_x * arc_rx,
        horizon_y + clock.diurnal.sun.elevation * arc_ry,
        -30.0,
    );
    let sun_vis = if clock.diurnal.sun.elevation > -0.25 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };

    for (mut tr, mut vis) in &mut sun_q {
        tr.translation = sun_pos;
        *vis = sun_vis;
    }
    for (mut tr, mut vis) in &mut halo_q {
        tr.translation = Vec3::new(sun_pos.x, sun_pos.y, -32.0);
        let pulse = 1.0 + 0.05 * (time.elapsed_secs() * 2.2).sin();
        tr.scale = Vec3::splat(pulse);
        *vis = sun_vis;
    }

    let moon_pos = Vec3::new(
        clock.diurnal.moon.azimuth_x * arc_rx,
        horizon_y + clock.diurnal.moon.elevation * arc_ry,
        -30.0,
    );
    let moon_vis = if clock.diurnal.moon.elevation > -0.25 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };

    for (mut tr, mut vis) in &mut moon_q {
        tr.translation = moon_pos;
        *vis = moon_vis;
    }
    for (mut tr, mut vis, mat_h) in &mut moon_shadow_q {
        tr.translation = Vec3::new(moon_pos.x + 12.0, moon_pos.y + 6.0, -29.0);
        *vis = moon_vis;
        if let Some(mut mat) = materials.get_mut(&mat_h.0) {
            mat.color = sky_top;
        }
    }

    // Twinkling stars appear smoothly as daylight fades.
    let night_vis = (1.0 - clock.diurnal.daylight_factor).powf(1.4);
    let elapsed = time.elapsed_secs();
    for (star, mat_h) in &stars_q {
        if let Some(mut mat) = materials.get_mut(&mat_h.0) {
            let twinkle = 0.65 + 0.35 * (elapsed * 2.8 + star.phase).sin();
            mat.color = Color::srgba(1.0, 0.97, 0.86, night_vis * twinkle);
        }
    }
}

fn set_material_color<'a>(
    materials: &mut Assets<ColorMaterial>,
    handles: impl Iterator<Item = &'a MeshMaterial2d<ColorMaterial>>,
    color: Color,
) {
    for h in handles {
        if let Some(mut mat) = materials.get_mut(&h.0) {
            mat.color = color;
        }
    }
}

fn blend_rgb(w: PhaseWeights, m: [f32; 3], d: [f32; 3], e: [f32; 3], n: [f32; 3]) -> Color {
    let r = w.morning * m[0] + w.day * d[0] + w.evening * e[0] + w.night * n[0];
    let g = w.morning * m[1] + w.day * d[1] + w.evening * e[1] + w.night * n[1];
    let b = w.morning * m[2] + w.day * d[2] + w.evening * e[2] + w.night * n[2];
    Color::srgb(r, g, b)
}
