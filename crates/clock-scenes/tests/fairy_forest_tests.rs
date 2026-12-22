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
use clock_scenes::desert_shaders::{DesertMoonMaterial, DesertWaterMaterial};
use clock_scenes::fairy_forest::{
    FAIRY_FOREST_SCENE_ID, FAIRY_FOREST_SKY_PALETTE, FairyForestScenePlugin,
    build_gnarled_trunk_mesh, build_mushroom_cap_mesh, fairy_forest_clock_theme,
};
use clock_scenes::forest_shaders::{
    ForestBarkMaterial, ForestGladeMaterial, ForestMistMaterial, ForestMushroomMaterial,
};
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
fn fairy_forest_procedural_meshes_and_wgsl_shaders_are_valid() {
    for (name, mesh) in [
        (
            "gnarled_oak_trunk",
            build_gnarled_trunk_mesh(96.0, 680.0, 22.0),
        ),
        (
            "mushroom_cap_wide",
            build_mushroom_cap_mesh(54.0, 32.0, 0.22, 24),
        ),
        (
            "mushroom_cap_bell",
            build_mushroom_cap_mesh(38.0, 38.0, 0.34, 24),
        ),
    ] {
        let vcount = mesh.count_vertices();
        assert!(vcount >= 12, "{name} must have smooth vertices");
        let indices = mesh.indices().expect("mesh must be indexed");
        assert!(indices.len() >= 12 && indices.len() % 3 == 0);
        for idx in indices.iter() {
            assert!(idx < vcount, "{name} index out of bounds");
        }
    }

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

    // All embedded Fairy Forest WGSL shaders must define bind group 2 and fragment entry points,
    // and avoid Metal-incompatible pow() calls.
    for (name, wgsl, struct_name) in [
        (
            "forest_bark.wgsl",
            include_str!("../src/forest_bark.wgsl"),
            "ForestBarkUniform",
        ),
        (
            "forest_glade.wgsl",
            include_str!("../src/forest_glade.wgsl"),
            "ForestGladeUniform",
        ),
        (
            "forest_mist.wgsl",
            include_str!("../src/forest_mist.wgsl"),
            "ForestMistUniform",
        ),
        (
            "forest_mushroom.wgsl",
            include_str!("../src/forest_mushroom.wgsl"),
            "ForestMushroomUniform",
        ),
    ] {
        assert!(wgsl.contains("@group(2) @binding(0)"), "{name} bind group");
        assert!(wgsl.contains("@fragment"), "{name} fragment entry");
        assert!(wgsl.contains(struct_name), "{name} uniform struct");
        assert!(
            !wgsl.contains("pow("),
            "{name} should stay Metal-safe without pow()"
        );
    }
}

#[test]
fn fairy_forest_scene_spawns_oak_woodland_clock_shaders_and_celebration_vortex() {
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

    // Verify layered WGSL shader materials were allocated by FairyForestScenePlugin.
    assert!(app.world().resource::<Assets<ForestBarkMaterial>>().len() >= 4);
    assert!(app.world().resource::<Assets<ForestGladeMaterial>>().len() >= 2);
    assert!(app.world().resource::<Assets<ForestMistMaterial>>().len() >= 2);
    assert!(
        app.world()
            .resource::<Assets<ForestMushroomMaterial>>()
            .len()
            >= 9
    );
    assert!(
        !app.world()
            .resource::<Assets<DesertMoonMaterial>>()
            .is_empty()
    );
    assert!(
        !app.world()
            .resource::<Assets<DesertWaterMaterial>>()
            .is_empty()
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
    assert!(
        particle_count >= 40,
        "expected fairy celebration spark burst, got {particle_count}"
    );
}
