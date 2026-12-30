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
use clock_scenes::beach::materials::{
    BeachCliffMaterial, BeachFoliageMaterial, BeachSandMaterial, BeachWaterMaterial,
};
use clock_scenes::beach::{BEACH_SCENE_ID, BEACH_SKY_PALETTE, BeachScenePlugin, beach_clock_theme};
use clock_scenes::desert_shaders::DesertMoonMaterial;
use clock_scenes::particles::{SceneParticle, SceneParticlesPlugin};
use clock_scenes::sky_shader::DiurnalSkyMaterial;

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
fn beach_sky_palette_tracks_diurnal_cycle_cleanly() {
    let diurnal_cfg = DiurnalConfig::default();
    let noon = GameTime::new(13, 0, 0)
        .unwrap()
        .to_continuous()
        .diurnal_state(&diurnal_cfg);
    let sunset = GameTime::new(19, 0, 0)
        .unwrap()
        .to_continuous()
        .diurnal_state(&diurnal_cfg);
    let midnight = GameTime::new(2, 0, 0)
        .unwrap()
        .to_continuous()
        .diurnal_state(&diurnal_cfg);

    let day_u =
        BEACH_SKY_PALETTE.evaluate_uniform(&noon, 2.0, 0.0, 1920.0, 620.0, 600.0, 260.0, 42.0);
    let eve_u =
        BEACH_SKY_PALETTE.evaluate_uniform(&sunset, 2.0, 0.0, 1920.0, 620.0, 600.0, 260.0, 42.0);
    let night_u =
        BEACH_SKY_PALETTE.evaluate_uniform(&midnight, 2.0, 0.0, 1920.0, 620.0, 600.0, 260.0, 42.0);

    assert!(day_u.zenith_color.blue > day_u.zenith_color.red);
    assert!(eve_u.horizon_color.red > eve_u.horizon_color.blue);
    assert!(night_u.zenith_color.blue < day_u.zenith_color.blue * 0.45);
}

#[test]
fn beach_scene_spawns_riviera_clock_shaders_moon_and_celebration_particles() {
    let cfg = fast_config();
    let i18n = LocalizationManager::from_entries(
        &[(
            "en",
            "language-name = English\nscene-beach-title = Azure Coast\nscene-beach-desc = Sea\n",
        )],
        "en",
    )
    .unwrap();

    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .register_required_components::<Mesh2d, Visibility>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<Assets<ColorMaterial>>()
        .init_resource::<Assets<DiurnalSkyMaterial>>()
        .init_resource::<Assets<DesertMoonMaterial>>()
        .init_resource::<Assets<BeachCliffMaterial>>()
        .init_resource::<Assets<BeachWaterMaterial>>()
        .init_resource::<Assets<BeachSandMaterial>>()
        .init_resource::<Assets<BeachFoliageMaterial>>();

    app.world_mut().spawn((
        Window {
            resolution: WindowResolution::new(1280, 720),
            ..default()
        },
        PrimaryWindow,
    ));

    app.add_plugins((
        ClockEnginePlugin::new(cfg.clone(), i18n)
            .with_initial_scene(SceneId::new(BEACH_SCENE_ID))
            .with_seed(77)
            .without_base_scene(),
        SceneParticlesPlugin,
    ))
    .register_clock_scene(BeachScenePlugin);

    // Registry contains Beach metadata with "beach" music profile.
    {
        let reg = app.world().resource::<SceneRegistryResource>();
        let meta = reg
            .0
            .get(&SceneId::new(BEACH_SCENE_ID))
            .expect("beach registered");
        assert_eq!(meta.music_profile_id, "beach");
    }

    // Step through curtain opening -> Beach scene spawns & applies RivieraAzure theme + extras.
    for _ in 0..8 {
        app.update();
    }

    let world = app.world_mut();
    assert!(
        world
            .query_filtered::<Entity, With<SceneRoot>>()
            .iter(world)
            .count()
            >= 1,
        "BeachSceneRoot must spawn"
    );
    assert_eq!(
        world.resource::<ClockTheme>().bezel_color,
        beach_clock_theme().bezel_color
    );

    let extras = world.resource::<ClockVisualExtras>();
    assert_eq!(extras.dial_style, ClockDialStyle::RivieraAzure);
    assert_eq!(extras.hand_style, ClockHandStyle::Nautical);
    assert_eq!(extras.bezel_emissive, LinearRgba::BLACK);
    assert_eq!(extras.luminous_dial, LinearRgba::BLACK);
    assert_eq!(extras.inner_ring_emissive, LinearRgba::BLACK);
    assert!(
        extras.night_face_backlight.red > 0.05,
        "Beach must configure warm nighttime dial backlight"
    );

    assert_eq!(world.query::<&CelestialDisc>().iter(world).count(), 2);
    assert_eq!(world.resource::<Assets<DiurnalSkyMaterial>>().len(), 1);
    assert_eq!(world.resource::<Assets<DesertMoonMaterial>>().len(), 1);
    assert_eq!(world.resource::<Assets<BeachWaterMaterial>>().len(), 1);
    assert_eq!(world.resource::<Assets<BeachSandMaterial>>().len(), 1);
    assert_eq!(world.resource::<Assets<BeachCliffMaterial>>().len(), 3);
    assert_eq!(world.resource::<Assets<BeachFoliageMaterial>>().len(), 2);
    assert!(
        world
            .query::<&MeshMaterial2d<BeachCliffMaterial>>()
            .iter(world)
            .count()
            >= 4
    );
    assert!(
        world
            .query::<&MeshMaterial2d<BeachFoliageMaterial>>()
            .iter(world)
            .count()
            >= 6
    );
    assert!(
        world
            .resource::<Assets<ColorMaterial>>()
            .iter()
            .all(|(_, m)| m.alpha_mode == bevy::sprite_render::AlphaMode2d::Blend),
        "all beach ColorMaterials (including sun corona and shadows) must use AlphaMode2d::Blend"
    );

    // Advance to AwaitingAnswer so we can verify diurnal tracking and answer celebrations.
    for _ in 0..18 {
        app.update();
    }
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::AwaitingAnswer
    );

    // Verify daytime vs nighttime water & village glow synchronization.
    let noon = GameTime::new(13, 30, 0).unwrap().to_continuous();
    app.world_mut()
        .resource_mut::<GameClockState>()
        .set_continuous(noon, &cfg);
    app.update();

    let day_water = app
        .world()
        .resource::<Assets<BeachWaterMaterial>>()
        .iter()
        .next()
        .unwrap()
        .1
        .data;
    assert!(
        day_water.params.y > 0.85,
        "expected daytime daylight factor, got {}",
        day_water.params.y
    );
    assert!(
        day_water.extra.y < 0.05,
        "village glow should be off at midday, got {}",
        day_water.extra.y
    );

    let midnight = GameTime::new(23, 0, 0).unwrap().to_continuous();
    app.world_mut()
        .resource_mut::<GameClockState>()
        .set_continuous(midnight, &cfg);
    app.update();

    let night_water = app
        .world()
        .resource::<Assets<BeachWaterMaterial>>()
        .iter()
        .next()
        .unwrap()
        .1
        .data;
    assert!(
        night_water.params.y < 0.15,
        "expected nighttime daylight factor, got {}",
        night_water.params.y
    );
    assert!(
        night_water.extra.y > 0.75,
        "village & lighthouse glow should turn on at night, got {}",
        night_water.extra.y
    );
    let moon_opacity = app
        .world()
        .resource::<Assets<DesertMoonMaterial>>()
        .iter()
        .next()
        .unwrap()
        .1
        .data
        .params
        .x;
    assert!(
        moon_opacity > 0.85,
        "cratered crescent moon should be visible at night, got {moon_opacity}"
    );

    // Submit the exact right answer -> triggers celebratory bursts.
    let target = app.world().resource::<GameClockState>().target;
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

    app.update();
    app.update();
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::Celebrating
    );

    let particles = app
        .world_mut()
        .query::<&SceneParticle>()
        .iter(app.world())
        .count();
    assert!(
        particles >= 20,
        "expected celebratory sea spray on correct answer, got {particles}"
    );

    // The next, incorrect answer sends one wave towards shore.
    for _ in 0..60 {
        app.update();
        if app.world().resource::<GameLoopState>().phase == GameLoopPhase::AwaitingAnswer {
            break;
        }
    }
    let next = app
        .world()
        .resource::<GameClockState>()
        .target
        .to_12h(&cfg.day_periods);
    let wave = |app: &App| {
        let water = app.world().resource::<Assets<BeachWaterMaterial>>();
        let (_, mat) = water.iter().next().unwrap();
        mat.data.extra.w
    };
    assert_eq!(wave(&app), 0.);
    app.world_mut()
        .write_message(SubmitAnswerRequest(PlayerAnswer::TwelveHour {
            hour: next.hour % 12 + 1,
            minute: next.minute,
            second: None,
            period: next.period,
        }));
    app.update();
    app.update();
    let start = wave(&app);
    app.update();
    assert!(wave(&app) > 0. && wave(&app) < start);
}
