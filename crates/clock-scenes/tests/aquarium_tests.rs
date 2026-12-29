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
use clock_scenes::aquarium::{
    AQUARIUM_SCENE_ID, AQUARIUM_SKY_PALETTE, AquariumScenePlugin, aquarium_clock_theme,
    build_coral_branch_mesh, build_kelp_ribbon_mesh,
};
use clock_scenes::aquarium_shaders::{
    AquariumCoralMaterial, AquariumSandMaterial, AquariumWaterMaterial,
};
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
fn aquarium_procedural_meshes_and_wgsl_shaders_are_valid() {
    for (name, mesh) in [
        ("kelp_ribbon", build_kelp_ribbon_mesh(24.0, 220.0, 18.0, 12)),
        (
            "coral_branch",
            build_coral_branch_mesh(44.0, 140.0, 0.36, 12),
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

    let u_noon =
        AQUARIUM_SKY_PALETTE.evaluate_uniform(&noon, 1.0, 0.0, 2400.0, 1080.0, 340.0, 290.0, 28.0);
    let u_night = AQUARIUM_SKY_PALETTE
        .evaluate_uniform(&midnight, 1.0, 0.5, 2400.0, 1080.0, 340.0, 290.0, 28.0);
    assert!(u_noon.zenith_color.blue > u_night.zenith_color.blue * 3.0);

    // All embedded Aquarium WGSL shaders must define bind group 2 and fragment entry points,
    // and avoid Metal-incompatible pow() calls.
    for (name, wgsl, struct_name) in [
        (
            "aquarium_water.wgsl",
            include_str!("../src/aquarium_water.wgsl"),
            "AquariumWaterUniform",
        ),
        (
            "aquarium_sand.wgsl",
            include_str!("../src/aquarium_sand.wgsl"),
            "AquariumSandUniform",
        ),
        (
            "aquarium_coral.wgsl",
            include_str!("../src/aquarium_coral.wgsl"),
            "AquariumCoralUniform",
        ),
    ] {
        use naga::valid::{Capabilities, ValidationFlags, Validator};
        let module = naga::front::wgsl::parse_str(wgsl)
            .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(wgsl)));
        Validator::new(ValidationFlags::all(), Capabilities::empty())
            .validate(&module)
            .unwrap();
        assert!(wgsl.contains("@group(2) @binding(0)"), "{name} bind group");
        assert!(wgsl.contains("@fragment"), "{name} fragment entry");
        assert!(wgsl.contains(struct_name), "{name} uniform struct");
        let code: String = wgsl
            .lines()
            .map(|l| l.split("//").next().unwrap_or(""))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            !code.contains("pow("),
            "{name} should stay Metal-safe without pow()"
        );
    }
}

#[test]
fn aquarium_scene_spawns_pearl_porthole_and_responds_to_both_answers() {
    let cfg = fast_config();
    let i18n = LocalizationManager::from_entries(
        &[(
            "en",
            "language-name = English\nscene-aquarium-title = Aquarium\nscene-aquarium-desc = Reef\n",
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
            .with_initial_scene(SceneId::new(AQUARIUM_SCENE_ID))
            .with_seed(91)
            .without_base_scene(),
        SceneParticlesPlugin,
    ))
    .register_clock_scene(AquariumScenePlugin);

    {
        let reg = app.world().resource::<SceneRegistryResource>();
        let meta = reg.0.get(&SceneId::new(AQUARIUM_SCENE_ID)).unwrap();
        assert_eq!(meta.music_profile_id, "aquarium");
    }

    // Advance until Aquarium spawns and enters AwaitingAnswer.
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

    // Verify AquariumPearl dial, Nautical hands, and nighttime readability backlight are applied.
    let expected_theme = aquarium_clock_theme();
    assert_eq!(
        app.world().resource::<ClockTheme>().face_color,
        expected_theme.face_color
    );
    let extras = app.world().resource::<ClockVisualExtras>();
    assert_eq!(extras.hand_style, ClockHandStyle::Nautical);
    assert_eq!(extras.dial_style, ClockDialStyle::AquariumPearl);
    assert!(
        extras.night_face_backlight.red > 0.25 && extras.night_face_backlight.green > 0.25,
        "AquariumPearl dial must enable night_face_backlight for kids' readability"
    );

    // Verify layered WGSL shader materials were allocated by AquariumScenePlugin.
    assert!(
        !app.world()
            .resource::<Assets<AquariumWaterMaterial>>()
            .is_empty()
    );
    assert!(app.world().resource::<Assets<AquariumSandMaterial>>().len() >= 2);
    assert!(
        app.world()
            .resource::<Assets<AquariumCoralMaterial>>()
            .len()
            >= 8
    );
    assert!(
        !app.world()
            .resource::<Assets<DesertMoonMaterial>>()
            .is_empty()
    );

    let scene_roots = app
        .world_mut()
        .query_filtered::<Entity, With<SceneRoot>>()
        .iter(app.world())
        .count();
    assert!(scene_roots >= 1);

    // Submit the exact correct answer and verify celebratory bubble/star burst!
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
        "expected aquarium celebration bubble burst, got {particle_count}"
    );

    // On the next round a wrong hour sets off a fading underwater wave.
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
    app.world_mut()
        .write_message(SubmitAnswerRequest(PlayerAnswer::TwelveHour {
            hour: next.hour % 12 + 1,
            minute: next.minute,
            second: None,
            period: next.period,
        }));
    let wave = |app: &App| {
        app.world()
            .resource::<Assets<AquariumWaterMaterial>>()
            .iter()
            .find(|(_, m)| m.data.details.z == 0.)
            .unwrap()
            .1
            .data
            .details
            .x
    };
    assert_eq!(wave(&app), 0.);
    app.update();
    app.update();
    let initial = wave(&app);
    app.update();
    assert!(wave(&app) > 0. && wave(&app) < initial);
}
