use std::time::Duration;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use bevy::window::{PrimaryWindow, WindowResolution};
use clock_core::{
    DiurnalConfig, GameConfig, GameLoopPhase, GameTime, LocalizationManager, PlayerAnswer, SceneId,
};
use clock_engine::ClockEnginePlugin;
use clock_engine::game_loop::GameLoopState;
use clock_engine::resources::{
    ClockDialStyle, ClockHandStyle, ClockTheme, ClockVisualExtras, GameClockState,
    SubmitAnswerRequest,
};
use clock_engine::scene_plugin::{
    AppClockSceneExt, CelestialDisc, SceneRegistryResource, SceneRoot,
};
use clock_scenes::desert::{
    DESERT_SCENE_ID, DESERT_SKY_PALETTE, DesertScenePlugin, build_pyramid_face_mesh,
    desert_clock_theme,
};
use clock_scenes::desert_shaders::{
    DesertDuneMaterial, DesertMoonMaterial, DesertPyramidMaterial, DesertWaterMaterial,
};
use clock_scenes::particles::{SceneParticle, SceneParticlesPlugin};
use clock_scenes::sky_shader::DiurnalSkyMaterial;
use clock_scenes::svg_geometry::{
    build_horizon_ribbon_mesh, build_star_mesh, build_svg_polygon_mesh, parse_svg_path_points,
};

fn fast_config() -> GameConfig {
    let mut cfg = GameConfig::default();
    cfg.game_loop.curtain_close_seconds = 0.1;
    cfg.game_loop.curtain_open_seconds = 0.1;
    cfg.game_loop.spin_duration_seconds = 0.2;
    cfg.game_loop.post_stop_pause_seconds = 0.1;
    cfg.game_loop.panel_slide_in_seconds = 0.1;
    cfg.game_loop.panel_slide_out_seconds = 0.1;
    cfg.game_loop.celebration_seconds = 0.3;
    cfg.game_loop.correction_display_seconds = 0.3;
    cfg
}

#[test]
fn svg_path_tessellation_and_procedural_meshes_are_valid() {
    let crescent_svg = "M 18 34 C -8 34 -26 16 -26 0 C -26 -16 -8 -34 18 -34 C 2 -24 -4 -12 -4 0 C -4 12 2 24 18 34 Z";
    let pts = parse_svg_path_points(crescent_svg, 8);
    assert!(pts.len() >= 16);

    for (name, mesh) in [
        ("crescent", build_svg_polygon_mesh(crescent_svg, 8)),
        (
            "palm_frond",
            build_svg_polygon_mesh("M 0 0 Q 46 28 96 4 Q 52 8 0 -8 Z", 8),
        ),
        (
            "bird",
            build_svg_polygon_mesh(
                "M -22 6 Q -10 16 0 2 Q 10 16 22 6 Q 10 8 0 -4 Q -10 8 -22 6 Z",
                6,
            ),
        ),
        (
            "dune_ribbon",
            build_horizon_ribbon_mesh(2400.0, -400.0, 32, |u| {
                -150.0 + 30.0 * (u * std::f32::consts::TAU).sin()
            }),
        ),
        ("sun_corona", build_star_mesh(12, 68.0, 46.0)),
        ("pyramid_left", build_pyramid_face_mesh(-100.0, 20.0, 150.0)),
        ("pyramid_right", build_pyramid_face_mesh(100.0, 20.0, 150.0)),
    ] {
        let vcount = mesh.count_vertices();
        assert!(vcount >= 3, "{name} must have vertices");
        let indices = mesh.indices().expect("mesh must be indexed");
        assert!(
            indices.len() >= 3 && indices.len() % 3 == 0,
            "{name} triangles"
        );
        for idx in indices.iter() {
            assert!(idx < vcount, "{name} index out of bounds");
        }
    }
}

#[test]
fn desert_wgsl_sky_palette_tracks_diurnal_day_and_night() {
    let diurnal_cfg = DiurnalConfig::default();

    let noon = GameTime::new(12, 0, 0)
        .unwrap()
        .to_continuous()
        .diurnal_state(&diurnal_cfg);
    let midnight = GameTime::new(0, 0, 0)
        .unwrap()
        .to_continuous()
        .diurnal_state(&diurnal_cfg);

    let u_noon =
        DESERT_SKY_PALETTE.evaluate_uniform(&noon, 1.0, 0.0, 2400.0, 1080.0, 345.0, 270.0, -18.0);
    let u_night = DESERT_SKY_PALETTE
        .evaluate_uniform(&midnight, 1.0, 0.75, 2400.0, 1080.0, 345.0, 270.0, -18.0);

    // Daytime sky is significantly brighter than night sky.
    assert!(u_noon.zenith_color.blue > u_night.zenith_color.blue * 4.0);
    assert!((u_noon.sun_params.w - 1.0).abs() < 1e-4);
    assert!(u_night.sun_params.w < 1e-4);
    assert!((u_night.atmosphere.w - 0.75).abs() < 1e-4);

    // All embedded WGSL shaders have valid bind group 2 and fragment entry points.
    for (name, wgsl, struct_name) in [
        (
            "diurnal_sky.wgsl",
            include_str!("../src/diurnal_sky.wgsl"),
            "DiurnalSkyUniform",
        ),
        (
            "desert_moon.wgsl",
            include_str!("../src/desert_moon.wgsl"),
            "DesertMoonUniform",
        ),
        (
            "desert_pyramid.wgsl",
            include_str!("../src/desert_pyramid.wgsl"),
            "DesertPyramidUniform",
        ),
        (
            "desert_dune.wgsl",
            include_str!("../src/desert_dune.wgsl"),
            "DesertDuneUniform",
        ),
        (
            "desert_relief.wgsl",
            include_str!("../src/desert_relief.wgsl"),
            "DesertReliefUniform",
        ),
        (
            "desert_water.wgsl",
            include_str!("../src/desert_water.wgsl"),
            "DesertWaterUniform",
        ),
    ] {
        assert!(wgsl.contains("@group(2) @binding(0)"), "{name} bind group");
        assert!(wgsl.contains("@fragment"), "{name} fragment entry");
        assert!(wgsl.contains(struct_name), "{name} uniform struct");
        use naga::valid::{Capabilities, ValidationFlags, Validator};
        let module =
            naga::front::wgsl::parse_str(wgsl).unwrap_or_else(|err| panic!("{name}: {err}"));
        Validator::new(ValidationFlags::all(), Capabilities::empty())
            .validate(&module)
            .unwrap_or_else(|err| panic!("{name}: {err}"));
    }
}

#[test]
fn desert_scene_plugin_spawns_applies_theme_and_bursts_celebration_particles() {
    let cfg = fast_config();
    let i18n = LocalizationManager::from_entries(
        &[(
            "en",
            "language-name = English\nscene-desert-title = Golden Desert\nscene-desert-desc = Dunes\n",
        )],
        "en",
    )
    .unwrap();

    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        // Mirror VisibilityPlugin's Mesh2d registration so the headless animation query runs.
        .register_required_components::<Mesh2d, Visibility>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<Assets<ColorMaterial>>()
        .init_resource::<Assets<DiurnalSkyMaterial>>();

    app.world_mut().spawn((
        Window {
            resolution: WindowResolution::new(1280, 720),
            ..default()
        },
        PrimaryWindow,
    ));

    app.add_plugins((
        ClockEnginePlugin::new(cfg.clone(), i18n)
            .with_initial_scene(SceneId::new(DESERT_SCENE_ID))
            .with_seed(77)
            .without_base_scene(),
        SceneParticlesPlugin,
    ))
    .register_clock_scene(DesertScenePlugin);

    // Registry contains Desert metadata with "desert" music profile.
    {
        let reg = app.world().resource::<SceneRegistryResource>();
        let meta = reg
            .0
            .get(&SceneId::new(DESERT_SCENE_ID))
            .expect("desert registered");
        assert_eq!(meta.music_profile_id, "desert");
    }

    // Step through curtain opening -> Desert scene spawns & applies Desert clock theme + extras!
    for _ in 0..8 {
        app.update();
    }
    let scene_roots = app
        .world_mut()
        .query_filtered::<Entity, With<SceneRoot>>()
        .iter(app.world())
        .count();
    assert!(scene_roots >= 1, "DesertSceneRoot must spawn");
    assert_eq!(
        app.world().resource::<ClockTheme>().bezel_color,
        desert_clock_theme().bezel_color
    );

    let extras = app.world().resource::<ClockVisualExtras>();
    assert_eq!(extras.hand_style, ClockHandStyle::Desert);
    assert_eq!(extras.dial_style, ClockDialStyle::DesertCarved);
    assert!(
        extras.night_face_backlight.red > 0.1,
        "Desert must configure soft warm nighttime dial backlight"
    );
    assert_eq!(extras.bezel_emissive, LinearRgba::BLACK);

    // Check the materials for the six pyramid faces, four dunes, water and moon.
    assert_eq!(
        app.world()
            .resource::<Assets<DesertPyramidMaterial>>()
            .len(),
        6,
        "Expected 3 two-faced WGSL pyramids"
    );
    assert_eq!(
        app.world().resource::<Assets<DesertDuneMaterial>>().len(),
        4,
        "Expected 4 parallax WGSL dune ribbons"
    );
    assert_eq!(
        app.world().resource::<Assets<DesertWaterMaterial>>().len(),
        1,
        "Expected 1 WGSL oasis water pool"
    );
    assert_eq!(
        app.world().resource::<Assets<DesertMoonMaterial>>().len(),
        1,
        "Expected one crescent moon"
    );

    // Advance to AwaitingAnswer and submit the exact right answer -> bursts celebratory particles!
    for _ in 0..18 {
        app.update();
    }
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::AwaitingAnswer
    );

    let target = app.world().resource::<GameClockState>().target;
    // Both bodies follow the same path, with the crescent half a day behind the sun.
    let mut discs = app.world_mut().query_filtered::<(
        &Transform,
        &Visibility,
        Has<MeshMaterial2d<DesertMoonMaterial>>,
    ), With<CelestialDisc>>();
    for (hour, side) in [
        (6, -1.),
        (8, -1.),
        (12, 0.),
        (16, 1.),
        (18, -1.),
        (20, -1.),
        (0, 0.),
        (4, 1.),
    ] {
        let time = GameTime::new(hour, 0, 0).unwrap().to_continuous();
        app.world_mut()
            .resource_mut::<GameClockState>()
            .set_continuous(time, &cfg);
        app.update();
        let skies = app.world().resource::<Assets<DiurnalSkyMaterial>>();
        let sky = skies.iter().next().unwrap().1.data;
        let daytime = (6..18).contains(&hour);
        let twilight = matches!(hour, 6 | 18);
        assert_eq!(discs.iter(app.world()).count(), 2);
        for (tr, visibility, moon) in discs.iter(app.world()) {
            assert_eq!(
                *visibility != Visibility::Hidden,
                twilight || moon != daytime
            );
            let halo = if moon {
                sky.moon_params
            } else {
                sky.sun_params
            };
            assert!((tr.translation.x / 1920. + 0.5 - halo.x).abs() < 1e-5);
            assert!(((368. - tr.translation.y) / 420. - halo.y).abs() < 1e-5);
        }
        let light = if daytime {
            sky.sun_params
        } else {
            sky.moon_params
        };
        if side == 0. {
            assert!((light.x - 0.5).abs() < 1e-5, "off-center at {hour}:00");
        } else {
            assert!((light.x - 0.5) * side > 0., "wrong side at {hour}:00");
        }
        let moons = app.world().resource::<Assets<DesertMoonMaterial>>();
        let opacity = moons.iter().next().unwrap().1.data.params.x;
        if twilight {
            assert!(opacity > 0. && opacity < 1.);
            assert!((sky.sun_params.y - sky.moon_params.y).abs() < 1e-5);
            continue;
        }
        assert_eq!(opacity, f32::from(!daytime));
        let stones = app.world().resource::<Assets<DesertPyramidMaterial>>();
        assert_eq!(stones.len(), 6);
        for (_, material) in stones.iter() {
            if side != 0. {
                let left = material.data.lighting.y > 0.5;
                assert_eq!(material.data.lighting.x > 0.5, left == (side < 0.));
            }
        }
    }
    app.world_mut()
        .resource_mut::<GameClockState>()
        .set_continuous(target.to_continuous(), &cfg);
    let t12 = target.to_12h(&cfg.day_periods);
    app.world_mut()
        .write_message(SubmitAnswerRequest(PlayerAnswer::TwelveHour {
            hour: t12.hour,
            minute: t12.minute,
            second: None,
            period: t12.period,
        }));

    // Step 2 frames so AnswerEvaluated -> ParticleBurstMessage -> SceneParticle entities spawn.
    app.update();
    app.update();
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::Celebrating
    );

    let particle_count = app
        .world_mut()
        .query::<&SceneParticle>()
        .iter(app.world())
        .count();
    assert!(
        particle_count >= 40,
        "Expected celebratory desert star + pyramid sparkle burst, got {particle_count}"
    );
}
