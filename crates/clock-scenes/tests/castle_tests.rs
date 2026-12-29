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
    SubmitAnswerRequest, SwitchSceneRequest,
};
use clock_engine::scene_plugin::{ActiveScene, AppClockSceneExt, SceneRegistryResource, SceneRoot};
use clock_scenes::castle::{
    CASTLE_SCENE_ID, CASTLE_SKY_PALETTE, CastleScenePlugin, build_castle_tower_mesh,
    build_radial_glow_mesh, build_turret_roof_mesh, castle_clock_theme,
};
use clock_scenes::castle_shaders::{CastleRoofMaterial, CastleStoneMaterial, CastleWaterMaterial};
use clock_scenes::desert::{DESERT_SCENE_ID, DesertScenePlugin, desert_clock_theme};
use clock_scenes::desert_shaders::DesertMoonMaterial;
use clock_scenes::particles::{SceneParticle, SceneParticlesPlugin};
use clock_scenes::sky_shader::DiurnalSkyMaterial;
use clock_scenes::svg_geometry::build_svg_polygon_mesh;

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
fn castle_svg_architecture_silhouettes_tessellate_cleanly() {
    let shapes = [
        (
            "tower",
            "M -52 0 L -52 248 L -62 248 L -62 276 L -40 276 L -40 258 L -16 258 L -16 276 L 16 276 L 16 258 L 40 258 L 40 276 L 62 276 L 62 248 L 52 248 L 52 0 Z",
        ),
        ("spire", "M -64 0 Q -26 52 0 132 Q 26 52 64 0 Z"),
        (
            "arch_window",
            "M -13 0 L -13 24 Q -13 44 0 52 Q 13 44 13 24 L 13 0 Z",
        ),
        (
            "banner",
            "M 0 12 Q 32 18 76 10 L 58 0 L 76 -10 Q 32 -4 0 -12 Z",
        ),
        (
            "torch_flame",
            "M 0 0 Q 12 10 8 24 Q 4 32 0 40 Q -4 32 -8 24 Q -12 10 0 0 Z",
        ),
    ];

    for (name, svg) in shapes {
        let mesh = build_svg_polygon_mesh(svg, 6);
        let vcount = mesh.count_vertices();
        assert!(
            vcount >= 6,
            "{name} expected polygon vertices, got {vcount}"
        );
        let indices = mesh.indices().expect("indexed");
        assert!(indices.len() >= 12 && indices.len().is_multiple_of(3));
        for idx in indices.iter() {
            assert!(idx < vcount, "{name} index out of bounds");
        }
    }
}

#[test]
fn castle_wgsl_sky_palette_is_distinct_and_diurnally_synchronized() {
    let diurnal = DiurnalConfig::default();
    let day = GameTime::new(13, 0, 0)
        .unwrap()
        .to_continuous()
        .diurnal_state(&diurnal);
    let night = GameTime::new(1, 0, 0)
        .unwrap()
        .to_continuous()
        .diurnal_state(&diurnal);

    let u_day =
        CASTLE_SKY_PALETTE.evaluate_uniform(&day, 2.0, 0.0, 2400.0, 1080.0, 345.0, 270.0, -18.0);
    let u_night =
        CASTLE_SKY_PALETTE.evaluate_uniform(&night, 2.0, 0.5, 2400.0, 1080.0, 345.0, 270.0, -18.0);

    // Keep the cloud layer translucent at midday, with no heat shimmer.
    assert_eq!(u_day.atmosphere.y, 0.0);
    assert!((0.35..=0.5).contains(&u_day.atmosphere.z));
    assert!(u_day.zenith_color.blue > u_night.zenith_color.blue * 5.0);
    assert!((u_night.atmosphere.w - 0.5).abs() < 1e-4);
}

#[test]
fn desert_and_castle_plugins_swap_seamlessly_through_curtain_with_fireworks() {
    let cfg = fast_config();
    let i18n = LocalizationManager::from_entries(
        &[(
            "en",
            "language-name = English\nscene-desert-title = Golden Desert\nscene-desert-desc = Dunes\nscene-castle-title = Medieval Castle\nscene-castle-desc = Towers\n",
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
            .with_initial_scene(SceneId::new(DESERT_SCENE_ID))
            .with_seed(101)
            .without_base_scene(),
        SceneParticlesPlugin,
    ))
    .register_clock_scene(DesertScenePlugin)
    .register_clock_scene(CastleScenePlugin);

    // 1. Both scenes registered cleanly with their own music profiles.
    {
        let reg = app.world().resource::<SceneRegistryResource>();
        assert_eq!(reg.0.len(), 2);
        assert_eq!(
            reg.0
                .get(&SceneId::new(DESERT_SCENE_ID))
                .unwrap()
                .music_profile_id,
            "desert"
        );
        assert_eq!(
            reg.0
                .get(&SceneId::new(CASTLE_SCENE_ID))
                .unwrap()
                .music_profile_id,
            "castle"
        );
    }

    // 2. Start in Desert -> Desert clock theme is active.
    for _ in 0..8 {
        app.update();
    }
    assert_eq!(
        app.world().resource::<ActiveScene>().current,
        SceneId::new(DESERT_SCENE_ID)
    );
    assert_eq!(
        app.world().resource::<ClockTheme>().bezel_color,
        desert_clock_theme().bezel_color
    );

    // 3. Switch to Medieval Castle via animated curtain -> old Desert SceneRoot despawns,
    //    CastleSceneRoot spawns, and ClockTheme switches to forged iron Castle theme!
    app.world_mut()
        .write_message(SwitchSceneRequest(SceneId::new(CASTLE_SCENE_ID)));
    for _ in 0..12 {
        app.update();
    }
    assert_eq!(
        app.world().resource::<ActiveScene>().current,
        SceneId::new(CASTLE_SCENE_ID)
    );
    assert_eq!(
        app.world().resource::<ClockTheme>().bezel_color,
        castle_clock_theme().bezel_color
    );
    let extras = app.world().resource::<ClockVisualExtras>();
    assert_eq!(extras.hand_style, ClockHandStyle::Royal);
    assert_eq!(extras.dial_style, ClockDialStyle::CastleRoyal);
    assert!(
        extras.night_face_backlight.red > 0.25 && extras.night_face_backlight.green > 0.25,
        "CastleRoyal dial must enable warm night_face_backlight for kids' readability"
    );
    assert!(app.world().resource::<Assets<CastleStoneMaterial>>().len() >= 8);
    assert!(app.world().resource::<Assets<CastleRoofMaterial>>().len() >= 6);
    assert!(
        !app.world()
            .resource::<Assets<CastleWaterMaterial>>()
            .is_empty()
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
    assert!(root_names.contains(&"CastleSceneRoot".to_string()));
    assert!(!root_names.contains(&"DesertSceneRoot".to_string()));

    // On a second visit the castle reuses its geometry and materials.
    let towers = |world: &mut World| {
        let mut ids = world
            .query::<(&Mesh2d, &MeshMaterial2d<CastleStoneMaterial>)>()
            .iter(world)
            .map(|(mesh, material)| (mesh.0.id(), material.0.id()))
            .collect::<Vec<_>>();
        ids.sort_unstable();
        ids
    };
    let first = towers(app.world_mut());
    assert_eq!(first.len(), 8);
    for scene in [DESERT_SCENE_ID, CASTLE_SCENE_ID] {
        app.world_mut()
            .write_message(SwitchSceneRequest(SceneId::new(scene)));
        for _ in 0..12 {
            app.update();
        }
        assert_eq!(
            app.world().resource::<ActiveScene>().current,
            SceneId::new(scene)
        );
    }
    assert_eq!(first, towers(app.world_mut()));

    // 4. Advance to AwaitingAnswer in Castle and submit right answer -> launches royal fireworks!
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
        "Expected royal castle firework salvos (>= 40 stars), got {particle_count}"
    );
}

#[test]
fn castle_procedural_meshes_and_wgsl_shaders_are_valid() {
    for (name, mesh) in [
        (
            "castle_tower",
            build_castle_tower_mesh(118.0, 108.0, 294.0, 6),
        ),
        ("turret_roof", build_turret_roof_mesh(134.0, 142.0, 0.34, 8)),
        ("radial_glow", build_radial_glow_mesh(92.0, 32)),
    ] {
        let vcount = mesh.count_vertices();
        assert!(vcount >= 8, "{name} must have valid vertices");
        let indices = mesh.indices().expect("mesh must be indexed");
        assert!(indices.len() >= 12 && indices.len().is_multiple_of(3));
        for idx in indices.iter() {
            assert!(idx < vcount, "{name} index out of bounds");
        }
    }

    for (name, wgsl, struct_name) in [
        (
            "castle_detail.wgsl",
            include_str!("../src/castle_detail.wgsl"),
            "struct Detail",
        ),
        (
            "castle_stone.wgsl",
            include_str!("../src/castle_stone.wgsl"),
            "CastleStoneUniform",
        ),
        (
            "castle_roof.wgsl",
            include_str!("../src/castle_roof.wgsl"),
            "CastleRoofUniform",
        ),
        (
            "castle_water.wgsl",
            include_str!("../src/castle_water.wgsl"),
            "CastleWaterUniform",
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
        assert!(
            wgsl.contains("@location(2) uv: vec2<f32>") || wgsl.contains("@location(2) uv: vec2f"),
            "{name} must declare explicit Bevy 0.20 VertexOutput with @location(2) uv"
        );
        let code: String = wgsl
            .lines()
            .map(|l| l.split("//").next().unwrap_or(""))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            !code.contains("#import"),
            "{name} must not use broken #import bevy_sprite paths in Bevy 0.20"
        );
        assert!(
            !code.contains("pow("),
            "{name} should stay Metal-safe without pow()"
        );
        // Verify every smoothstep(a, b, x) with numeric literals has a < b (Metal requirement).
        for part in code.split("smoothstep(").skip(1) {
            let args: Vec<&str> = part.split(',').take(2).collect();
            if args.len() == 2
                && let (Ok(lo), Ok(hi)) =
                    (args[0].trim().parse::<f32>(), args[1].trim().parse::<f32>())
            {
                assert!(
                    lo < hi,
                    "{name} has reversed smoothstep({lo}, {hi}, ...) which breaks Metal"
                );
            }
        }
    }
}
