use std::time::Duration;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use bevy::window::{PrimaryWindow, WindowResolution};
use clock_core::{GameConfig, GameLoopPhase, LocalizationManager, PlayerAnswer, SceneId};
use clock_engine::ClockEnginePlugin;
use clock_engine::game_loop::GameLoopState;
use clock_engine::resources::{
    ClockDialStyle, ClockHandStyle, ClockTheme, ClockVisualExtras, GameClockState,
    SubmitAnswerRequest,
};
use clock_engine::scene_plugin::{ActiveScene, AppClockSceneExt, SceneRoot};
use clock_scenes::desert_shaders::DesertMoonMaterial;
use clock_scenes::north_pole::{NORTH_POLE_SCENE_ID, NorthPoleScenePlugin, north_pole_clock_theme};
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
fn north_pole_idles_without_particles_and_bounds_the_victory_burst() {
    let cfg = fast_config();
    let i18n = LocalizationManager::from_entries(
        &[(
            "en",
            "language-name = English\nscene-north_pole-title = North Pole\nscene-north_pole-desc = Aurora\n",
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
            .with_initial_scene(SceneId::new(NORTH_POLE_SCENE_ID))
            .with_seed(91)
            .without_base_scene(),
        SceneParticlesPlugin,
    ))
    .register_clock_scene(NorthPoleScenePlugin);

    for _ in 0..8 {
        app.update();
    }

    assert_eq!(
        app.world().resource::<ActiveScene>().current,
        SceneId::new(NORTH_POLE_SCENE_ID)
    );
    assert_eq!(
        app.world().resource::<ClockTheme>().bezel_color,
        north_pole_clock_theme().bezel_color
    );

    let extras = app.world().resource::<ClockVisualExtras>();
    assert_eq!(extras.hand_style, ClockHandStyle::FrostCrystal);
    assert_eq!(extras.dial_style, ClockDialStyle::FrostCrystal);
    assert!(
        extras.night_face_backlight.red > 0.25 && extras.night_face_backlight.blue > 0.30,
        "FrostCrystal dial must enable night_face_backlight for kids' readability"
    );

    assert!(
        !app.world()
            .resource::<Assets<DesertMoonMaterial>>()
            .is_empty()
    );

    let root_names: Vec<String> = {
        let mut q = app.world_mut().query_filtered::<&Name, With<SceneRoot>>();
        q.iter(app.world())
            .map(|n| n.as_str().to_string())
            .collect()
    };
    assert!(root_names.contains(&"NorthPoleSceneRoot".to_string()));

    // Snow and spindrift reuse scene geometry even while waiting for input.
    for _ in 0..18 {
        app.update();
    }
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::AwaitingAnswer
    );
    let particle_count = |app: &mut App| {
        app.world_mut()
            .query::<&SceneParticle>()
            .iter(app.world())
            .count()
    };
    assert_eq!(particle_count(&mut app), 0);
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

    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::Celebrating
    );
    assert_eq!(particle_count(&mut app), 20);
    for _ in 0..32 {
        app.update();
    }
    assert_eq!(particle_count(&mut app), 0);
}
