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
use clock_scenes::particles::{SceneParticle, SceneParticlesPlugin};
use clock_scenes::sky_harbor::{
    SKY_HARBOR_SCENE_ID, SkyHarborScenePlugin, build_airship_hull_mesh,
    build_balloon_envelope_mesh, build_floating_island_mesh, build_radial_glow_mesh,
    build_rainbow_arc_mesh, sky_harbor_clock_theme,
};
use clock_scenes::sky_harbor_shaders::{SkyBalloonMaterial, SkyCloudMaterial, SkyIslandMaterial};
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
fn sky_harbor_procedural_meshes_and_metal_safe_wgsl_shaders_are_valid() {
    for (name, mesh) in [
        (
            "balloon_envelope",
            build_balloon_envelope_mesh(92.0, 118.0, 18, 16),
        ),
        ("airship_hull", build_airship_hull_mesh(190.0, 62.0, 22, 12)),
        (
            "floating_island",
            build_floating_island_mesh(246.0, 162.0, 14, 10, 1.3),
        ),
        ("radial_glow", build_radial_glow_mesh(96.0, 32)),
        ("rainbow_arc", build_rainbow_arc_mesh(390.0, 404.0, 48)),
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
            "sky_harbor_balloon.wgsl",
            include_str!("../src/sky_harbor_balloon.wgsl"),
        ),
        (
            "sky_harbor_cloud.wgsl",
            include_str!("../src/sky_harbor_cloud.wgsl"),
        ),
        (
            "sky_harbor_island.wgsl",
            include_str!("../src/sky_harbor_island.wgsl"),
        ),
    ];

    for (name, src) in shaders {
        use naga::valid::{Capabilities, ValidationFlags, Validator};
        let module = naga::front::wgsl::parse_str(src)
            .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(src)));
        Validator::new(ValidationFlags::all(), Capabilities::empty())
            .validate(&module)
            .unwrap();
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

        // Enforce strictly ascending numeric smoothstep(lo, hi, x) ranges for macOS Metal safety.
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

fn harbor_app() -> (App, GameConfig) {
    let cfg = fast_config();
    let i18n = LocalizationManager::from_entries(
        &[(
            "en",
            "language-name = English\nscene-sky_harbor-title = Sky Harbor\nscene-sky_harbor-desc = Balloons\n",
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
            .with_initial_scene(SceneId::new(SKY_HARBOR_SCENE_ID))
            .with_seed(77)
            .without_base_scene(),
        SceneParticlesPlugin,
    ))
    .register_clock_scene(SkyHarborScenePlugin);

    (app, cfg)
}

#[test]
fn sky_harbor_scene_spawns_brass_compass_clock_shaders_and_celebration_confetti() {
    let (mut app, cfg) = harbor_app();
    for _ in 0..8 {
        app.update();
    }

    assert_eq!(
        app.world().resource::<ActiveScene>().current,
        SceneId::new(SKY_HARBOR_SCENE_ID)
    );
    assert_eq!(
        app.world().resource::<ClockTheme>().bezel_color,
        sky_harbor_clock_theme().bezel_color
    );

    let extras = app.world().resource::<ClockVisualExtras>();
    assert_eq!(extras.hand_style, ClockHandStyle::Aviation);
    assert_eq!(extras.dial_style, ClockDialStyle::SkyHarborBrass);
    assert!(
        extras.night_face_backlight.red > 0.25 && extras.night_face_backlight.green > 0.25,
        "SkyHarborBrass dial must enable warm night_face_backlight for kids' readability"
    );

    assert!(
        app.world().resource::<Assets<SkyBalloonMaterial>>().len() >= 6,
        "Expected 5 hot-air balloons + 1 cruising airship material"
    );
    assert!(
        app.world().resource::<Assets<SkyCloudMaterial>>().len() >= 7,
        "Expected cumulus clouds + two-layer cloud sea materials"
    );
    assert!(
        app.world().resource::<Assets<SkyIslandMaterial>>().len() >= 6,
        "Expected floating island cliffs + timber pier materials"
    );
    assert!(
        !app.world()
            .resource::<Assets<DesertMoonMaterial>>()
            .is_empty(),
        "Expected child-friendly crescent moon material"
    );

    let root_names: Vec<String> = {
        let mut q = app.world_mut().query_filtered::<&Name, With<SceneRoot>>();
        q.iter(app.world())
            .map(|n| n.as_str().to_string())
            .collect()
    };
    assert!(root_names.contains(&"SkyHarborSceneRoot".to_string()));

    // Advance to AwaitingAnswer and submit the right answer -> launches sky confetti & island fireworks!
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
        "Expected Sky Harbor celebration confetti & star bursts (>= 40 particles), got {particle_count}"
    );

    app.update();
    let silk = app.world().resource::<Assets<SkyBalloonMaterial>>();
    assert_eq!(
        silk.iter()
            .filter(|(_, mat)| mat.data.style.x < 3. && mat.data.params.w > 0.)
            .count(),
        5
    );
}

#[test]
fn a_missed_answer_brings_in_the_mist_without_lighting_the_burners_in_unison() {
    let (mut app, cfg) = harbor_app();
    for _ in 0..26 {
        app.update();
    }
    let target = app
        .world()
        .resource::<GameClockState>()
        .target
        .to_12h(&cfg.day_periods);
    app.world_mut()
        .write_message(SubmitAnswerRequest(PlayerAnswer::TwelveHour {
            hour: target.hour % 12 + 1,
            minute: target.minute,
            second: None,
            period: target.period,
        }));
    app.update();
    app.update();
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::ShowingCorrection
    );
    let clouds = app.world().resource::<Assets<SkyCloudMaterial>>();
    assert!(clouds.iter().all(|(_, c)| c.data.style.w > 0.));
    let silk = app.world().resource::<Assets<SkyBalloonMaterial>>();
    assert!(silk.iter().all(|(_, mat)| mat.data.params.w == 0.));
}
