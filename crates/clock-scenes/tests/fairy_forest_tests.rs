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
use clock_engine::scene_plugin::{AppClockSceneExt, SceneRegistryResource, SceneRoot};
use clock_scenes::desert_shaders::DesertMoonMaterial;
use clock_scenes::fairy_forest::{
    FAIRY_FOREST_SCENE_ID, FAIRY_FOREST_SKY_PALETTE, FairyForestScenePlugin,
    fairy_forest_clock_theme,
};
use clock_scenes::forest_shaders::ForestMaterial;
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
fn forest_shader_is_portable_and_follows_the_day() {
    use naga::valid::{Capabilities, ValidationFlags, Validator};
    let source = include_str!("../src/forest.wgsl");
    assert!(!source.contains("#import") && !source.contains("pow("));
    let module = naga::front::wgsl::parse_str(source).unwrap();
    Validator::new(ValidationFlags::all(), Capabilities::empty())
        .validate(&module)
        .unwrap();

    let diurnal_cfg = DiurnalConfig::default();
    let noon = GameTime::new(12, 0, 0)
        .unwrap()
        .to_continuous()
        .diurnal_state(&diurnal_cfg);
    let midnight = GameTime::new(0, 0, 0)
        .unwrap()
        .to_continuous()
        .diurnal_state(&diurnal_cfg);

    let u_noon = FAIRY_FOREST_SKY_PALETTE
        .evaluate_uniform(&noon, 1.0, 0.0, 2400.0, 1080.0, 345.0, 286.0, 28.0);
    let u_night = FAIRY_FOREST_SKY_PALETTE
        .evaluate_uniform(&midnight, 1.0, 0.5, 2400.0, 1080.0, 345.0, 286.0, 28.0);
    assert!(u_noon.zenith_color.blue > u_night.zenith_color.blue * 3.0);
}

#[test]
fn forest_shares_textures_and_launches_one_bounded_swarm() {
    let cfg = fast_config();
    let i18n = LocalizationManager::from_entries(
        &[(
            "en",
            "language-name = English\nscene-fairy_forest-title = Fairy Forest\nscene-fairy_forest-desc = Glade\n",
        )],
        "en",
    )
    .unwrap();

    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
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
            .with_initial_scene(SceneId::new(FAIRY_FOREST_SCENE_ID))
            .with_seed(91)
            .without_base_scene(),
        SceneParticlesPlugin,
    ))
    .register_clock_scene(FairyForestScenePlugin);

    {
        let reg = app.world().resource::<SceneRegistryResource>();
        let meta = reg.0.get(&SceneId::new(FAIRY_FOREST_SCENE_ID)).unwrap();
        assert_eq!(meta.music_profile_id, "fairy_forest");
    }

    // Advance until Fairy Forest spawns and enters AwaitingAnswer.
    for _ in 0..35 {
        app.update();
        if app.world().resource::<GameLoopState>().phase == GameLoopPhase::AwaitingAnswer {
            break;
        }
    }
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::AwaitingAnswer
    );

    // Verify OakWoodland dial, OakLeaf hands, and nighttime readability backlight are applied.
    let expected_theme = fairy_forest_clock_theme();
    assert_eq!(
        app.world().resource::<ClockTheme>().face_color,
        expected_theme.face_color
    );
    let extras = app.world().resource::<ClockVisualExtras>();
    assert_eq!(extras.hand_style, ClockHandStyle::OakLeaf);
    assert_eq!(extras.dial_style, ClockDialStyle::OakWoodland);
    assert!(
        extras.night_face_backlight.red > 0.25 && extras.night_face_backlight.green > 0.25,
        "OakWoodland dial must enable warm night_face_backlight for kids' readability"
    );

    let materials = app.world().resource::<Assets<ForestMaterial>>();
    assert!(!materials.is_empty());
    let (_, first) = materials.iter().next().unwrap();
    for (_, m) in materials.iter() {
        assert_eq!(m.tile, first.tile);
        assert_eq!(m.plants, first.plants);
    }
    assert_eq!(
        app.world().resource::<Assets<DesertMoonMaterial>>().len(),
        1
    );
    let meshes = app.world().resource::<Assets<Mesh>>().len();
    let images = app.world().resource::<Assets<Image>>().len();
    for _ in 0..20 {
        app.update();
    }
    assert_eq!(app.world().resource::<Assets<Mesh>>().len(), meshes);
    assert_eq!(app.world().resource::<Assets<Image>>().len(), images);
    assert_eq!(
        app.world_mut()
            .query::<&SceneParticle>()
            .iter(app.world())
            .count(),
        0
    );
    let scene_roots = app
        .world_mut()
        .query_filtered::<Entity, With<SceneRoot>>()
        .iter(app.world())
        .count();
    assert!(scene_roots >= 1);

    // Submit the exact correct answer and verify celebratory fairy sparks burst!
    let target = app.world().resource::<GameClockState>().target;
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

    let particle_count = app
        .world_mut()
        .query::<&SceneParticle>()
        .iter(app.world())
        .count();
    assert_eq!(particle_count, 20);
    for _ in 0..54 {
        app.update();
    }
    assert_eq!(
        app.world_mut()
            .query::<&SceneParticle>()
            .iter(app.world())
            .count(),
        0
    );
}
