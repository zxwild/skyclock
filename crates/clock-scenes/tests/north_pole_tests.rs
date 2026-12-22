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
use clock_scenes::north_pole::{
    NORTH_POLE_SCENE_ID, NorthPoleScenePlugin, build_iceberg_mesh, build_igloo_dome_mesh,
    build_polar_glow_mesh, build_polar_shelf_mesh, north_pole_clock_theme,
};
use clock_scenes::north_pole_shaders::{
    NorthPoleAuroraMaterial, NorthPoleIceMaterial, NorthPoleSnowMaterial, NorthPoleWaterMaterial,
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
fn north_pole_procedural_meshes_and_metal_safe_wgsl_shaders_are_valid() {
    for (name, mesh) in [
        ("iceberg", build_iceberg_mesh(270.0, 255.0, 10, 8, 1.2)),
        ("igloo_dome", build_igloo_dome_mesh(156.0, 92.0, 18, 12)),
        (
            "polar_shelf",
            build_polar_shelf_mesh(2400.0, -440.0, 48, |u| {
                -252.0 + 18.0 * (u * std::f32::consts::TAU).sin()
            }),
        ),
        ("polar_glow", build_polar_glow_mesh(96.0, 32)),
    ] {
        let vcount = mesh.count_vertices();
        assert!(
            vcount >= 12,
            "{name} must have valid vertices, got {vcount}"
        );
        let indices = mesh.indices().expect("mesh must be indexed");
        assert!(indices.len() >= 18 && indices.len().is_multiple_of(3));
        for idx in indices.iter() {
            assert!(idx < vcount, "{name} index out of bounds");
        }
    }

    let shaders = [
        (
            "north_pole_aurora.wgsl",
            include_str!("../src/north_pole_aurora.wgsl"),
        ),
        (
            "north_pole_ice.wgsl",
            include_str!("../src/north_pole_ice.wgsl"),
        ),
        (
            "north_pole_water.wgsl",
            include_str!("../src/north_pole_water.wgsl"),
        ),
        (
            "north_pole_snow.wgsl",
            include_str!("../src/north_pole_snow.wgsl"),
        ),
    ];

    for (name, src) in shaders {
        assert!(src.contains("@fragment"), "{name} missing @fragment");
        assert!(
            src.contains("@group(2) @binding(0)"),
            "{name} missing uniform binding"
        );
        assert!(
            src.contains("@location(2) uv: vec2<f32>"),
            "{name} must declare explicit Bevy 0.20 VertexOutput uv"
        );
        assert!(
            !src.contains("#import"),
            "{name} must not use fragile #import bevy_sprite directives"
        );

        let code_only: String = src
            .lines()
            .map(|l| l.split("//").next().unwrap_or(""))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            !code_only.contains("pow("),
            "{name} must stay Metal-safe (no pow() calls)"
        );

        // Strictly ascending numeric smoothstep(lo, hi, x) ranges for macOS Metal safety.
        let mut cursor = code_only.as_str();
        while let Some(pos) = cursor.find("smoothstep(") {
            let after = &cursor[pos + "smoothstep(".len()..];
            if let Some(end) = after.find(')') {
                let args: Vec<&str> = after[..end].split(',').map(str::trim).collect();
                if args.len() >= 2
                    && let (Ok(lo), Ok(hi)) = (args[0].parse::<f32>(), args[1].parse::<f32>())
                {
                    assert!(
                        lo < hi,
                        "{name} has inverted or degenerate smoothstep({lo}, {hi}, ...)"
                    );
                }
            }
            cursor = after;
        }
    }
}

#[test]
fn north_pole_scene_spawns_frost_crystal_clock_aurora_shaders_and_celebration_stars() {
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
            .resource::<Assets<NorthPoleAuroraMaterial>>()
            .is_empty()
    );
    assert!(
        app.world().resource::<Assets<NorthPoleIceMaterial>>().len() >= 6,
        "Expected 4 icebergs + igloo dome & tunnel materials"
    );
    assert!(
        !app.world()
            .resource::<Assets<NorthPoleWaterMaterial>>()
            .is_empty()
    );
    assert!(
        app.world()
            .resource::<Assets<NorthPoleSnowMaterial>>()
            .len()
            >= 2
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

    // Advance to AwaitingAnswer and submit the right answer -> launches Aurora star fireworks!
    for _ in 0..18 {
        app.update();
    }
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::AwaitingAnswer
    );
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
    let particle_count = app
        .world_mut()
        .query::<&SceneParticle>()
        .iter(app.world())
        .count();
    assert!(
        particle_count >= 40,
        "Expected North Pole celebration Aurora starbursts (>= 40 particles), got {particle_count}"
    );
}
