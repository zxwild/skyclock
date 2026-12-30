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
    ClockHandStyle, ClockTheme, ClockVisualExtras, GameClockState, SubmitAnswerRequest,
    SwitchSceneRequest,
};
use clock_engine::scene_plugin::{ActiveScene, AppClockSceneExt, SceneRegistryResource, SceneRoot};
use clock_scenes::ALL_SCENE_IDS;
use clock_scenes::aquarium::{
    AQUARIUM_SCENE_ID, AQUARIUM_SKY_PALETTE, AquariumScenePlugin, aquarium_clock_theme,
};
use clock_scenes::beach::{BEACH_SCENE_ID, BEACH_SKY_PALETTE, BeachScenePlugin, beach_clock_theme};
use clock_scenes::castle::{CASTLE_SCENE_ID, CastleScenePlugin};
use clock_scenes::cozy_farm::{
    COZY_FARM_SCENE_ID, COZY_FARM_SKY_PALETTE, CozyFarmScenePlugin, cozy_farm_clock_theme,
};
use clock_scenes::desert::{DESERT_SCENE_ID, DesertScenePlugin};
use clock_scenes::fairy_forest::{
    FAIRY_FOREST_SCENE_ID, FAIRY_FOREST_SKY_PALETTE, FairyForestScenePlugin,
    fairy_forest_clock_theme,
};
use clock_scenes::japanese_garden::{
    JAPANESE_GARDEN_SCENE_ID, JAPANESE_GARDEN_SKY_PALETTE, JapaneseGardenScenePlugin,
    japanese_garden_clock_theme,
};
use clock_scenes::maya_jungle::{
    MAYA_JUNGLE_SCENE_ID, MAYA_JUNGLE_SKY_PALETTE, MayaJungleScenePlugin, maya_jungle_clock_theme,
};
use clock_scenes::mountains::{
    MOUNTAINS_SCENE_ID, MOUNTAINS_SKY_PALETTE, MountainsScenePlugin, mountains_clock_theme,
};
use clock_scenes::north_pole::{
    NORTH_POLE_SCENE_ID, NORTH_POLE_SKY_PALETTE, NorthPoleScenePlugin, north_pole_clock_theme,
};
use clock_scenes::particles::{SceneParticle, SceneParticlesPlugin};
use clock_scenes::railway::{
    RAILWAY_SCENE_ID, RAILWAY_SKY_PALETTE, RailwayScenePlugin, railway_clock_theme,
};
use clock_scenes::sky_harbor::{
    SKY_HARBOR_SCENE_ID, SKY_HARBOR_SKY_PALETTE, SkyHarborScenePlugin, sky_harbor_clock_theme,
};
use clock_scenes::sky_shader::DiurnalSkyMaterial;
use clock_scenes::spaceport::{
    SPACEPORT_SCENE_ID, SPACEPORT_SKY_PALETTE, SpaceportScenePlugin, spaceport_clock_theme,
};

fn fast_config() -> GameConfig {
    let mut cfg = GameConfig::default();
    cfg.game_loop.curtain_close_seconds = 0.1;
    cfg.game_loop.curtain_open_seconds = 0.1;
    cfg.game_loop.spin_duration_seconds = 0.2;
    cfg.game_loop.post_stop_pause_seconds = 0.1;
    cfg.game_loop.panel_slide_in_seconds = 0.1;
    cfg.game_loop.panel_slide_out_seconds = 0.1;
    cfg.game_loop.celebration_seconds = 0.2;
    cfg.game_loop.correction_display_seconds = 0.2;
    cfg
}

fn build_all_worlds_app(initial_scene: &str) -> App {
    let cfg = fast_config();
    let i18n = LocalizationManager::from_entries(
        &[("en", "language-name = English\napp-title = Sunny Clock\n")],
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
        ClockEnginePlugin::new(cfg, i18n)
            .with_initial_scene(SceneId::new(initial_scene))
            .with_seed(12345)
            .without_base_scene(),
        SceneParticlesPlugin,
    ))
    .register_clock_scene(DesertScenePlugin)
    .register_clock_scene(CastleScenePlugin)
    .register_clock_scene(MayaJungleScenePlugin)
    .register_clock_scene(AquariumScenePlugin)
    .register_clock_scene(BeachScenePlugin)
    .register_clock_scene(MountainsScenePlugin)
    .register_clock_scene(NorthPoleScenePlugin)
    .register_clock_scene(RailwayScenePlugin)
    .register_clock_scene(SkyHarborScenePlugin)
    .register_clock_scene(JapaneseGardenScenePlugin)
    .register_clock_scene(FairyForestScenePlugin)
    .register_clock_scene(CozyFarmScenePlugin)
    .register_clock_scene(SpaceportScenePlugin);

    app
}

#[test]
fn all_eleven_added_worlds_have_valid_diurnal_palettes_and_distinct_themes() {
    let diurnal = DiurnalConfig::default();
    let noon = GameTime::new(12, 0, 0)
        .unwrap()
        .to_continuous()
        .diurnal_state(&diurnal);
    let midnight = GameTime::new(0, 0, 0)
        .unwrap()
        .to_continuous()
        .diurnal_state(&diurnal);

    for (name, palette) in [
        ("maya_jungle", MAYA_JUNGLE_SKY_PALETTE),
        ("aquarium", AQUARIUM_SKY_PALETTE),
        ("beach", BEACH_SKY_PALETTE),
        ("mountains", MOUNTAINS_SKY_PALETTE),
        ("north_pole", NORTH_POLE_SKY_PALETTE),
        ("railway", RAILWAY_SKY_PALETTE),
        ("sky_harbor", SKY_HARBOR_SKY_PALETTE),
        ("japanese_garden", JAPANESE_GARDEN_SKY_PALETTE),
        ("fairy_forest", FAIRY_FOREST_SKY_PALETTE),
        ("cozy_farm", COZY_FARM_SKY_PALETTE),
        ("spaceport", SPACEPORT_SKY_PALETTE),
    ] {
        let u_day = palette.evaluate_uniform(&noon, 1.0, 0.0, 2400.0, 1080.0, 345.0, 286.0, 28.0);
        let u_night =
            palette.evaluate_uniform(&midnight, 1.0, 0.0, 2400.0, 1080.0, 345.0, 286.0, 28.0);
        assert!(
            u_day.zenith_color.blue > u_night.zenith_color.blue * 3.0,
            "{name} day sky should be brighter than night sky"
        );
        assert!(u_day.sun_params.w > 0.9, "{name} noon daylight_factor");
        assert!(
            u_night.sun_params.w < 0.1,
            "{name} midnight daylight_factor"
        );
    }

    let bezels = [
        maya_jungle_clock_theme().bezel_color,
        aquarium_clock_theme().bezel_color,
        beach_clock_theme().bezel_color,
        mountains_clock_theme().bezel_color,
        north_pole_clock_theme().bezel_color,
        railway_clock_theme().bezel_color,
        sky_harbor_clock_theme().bezel_color,
        japanese_garden_clock_theme().bezel_color,
        fairy_forest_clock_theme().bezel_color,
        cozy_farm_clock_theme().bezel_color,
        spaceport_clock_theme().bezel_color,
    ];
    for i in 0..bezels.len() {
        for j in (i + 1)..bezels.len() {
            assert_ne!(bezels[i], bezels[j], "world themes {i} and {j} must differ");
        }
    }
}

#[test]
fn all_thirteen_worlds_spawn_theme_hands_and_celebrate_cleanly() {
    let mut app = build_all_worlds_app(MAYA_JUNGLE_SCENE_ID);
    app.update();

    {
        let reg = app.world().resource::<SceneRegistryResource>();
        assert_eq!(reg.0.len(), 13);
        for &id in ALL_SCENE_IDS {
            assert!(reg.0.contains(&SceneId::new(id)), "missing world {id}");
        }
    }

    let expected_worlds = [
        (
            MAYA_JUNGLE_SCENE_ID,
            maya_jungle_clock_theme().bezel_color,
            ClockHandStyle::Maya,
        ),
        (
            AQUARIUM_SCENE_ID,
            aquarium_clock_theme().bezel_color,
            ClockHandStyle::Nautical,
        ),
        (
            BEACH_SCENE_ID,
            beach_clock_theme().bezel_color,
            ClockHandStyle::Nautical,
        ),
        (
            MOUNTAINS_SCENE_ID,
            mountains_clock_theme().bezel_color,
            ClockHandStyle::Alpine,
        ),
        (
            NORTH_POLE_SCENE_ID,
            north_pole_clock_theme().bezel_color,
            ClockHandStyle::FrostCrystal,
        ),
        (
            RAILWAY_SCENE_ID,
            railway_clock_theme().bezel_color,
            ClockHandStyle::Railway,
        ),
        (
            SKY_HARBOR_SCENE_ID,
            sky_harbor_clock_theme().bezel_color,
            ClockHandStyle::Aviation,
        ),
        (
            JAPANESE_GARDEN_SCENE_ID,
            japanese_garden_clock_theme().bezel_color,
            ClockHandStyle::Brushstroke,
        ),
        (
            FAIRY_FOREST_SCENE_ID,
            fairy_forest_clock_theme().bezel_color,
            ClockHandStyle::OakLeaf,
        ),
        (
            COZY_FARM_SCENE_ID,
            cozy_farm_clock_theme().bezel_color,
            ClockHandStyle::WoodFarm,
        ),
        (
            SPACEPORT_SCENE_ID,
            spaceport_clock_theme().bezel_color,
            ClockHandStyle::Spaceport,
        ),
    ];

    let cfg = fast_config();
    for &(scene_id, expected_bezel, expected_hands) in &expected_worlds {
        if app.world().resource::<ActiveScene>().current.as_str() != scene_id {
            app.world_mut()
                .write_message(SwitchSceneRequest(SceneId::new(scene_id)));
        }
        for _ in 0..30 {
            app.update();
            if app.world().resource::<ActiveScene>().current.as_str() == scene_id
                && app.world().resource::<GameLoopState>().phase == GameLoopPhase::AwaitingAnswer
            {
                break;
            }
        }
        assert_eq!(
            app.world().resource::<ActiveScene>().current.as_str(),
            scene_id
        );
        assert_eq!(
            app.world().resource::<ClockTheme>().bezel_color,
            expected_bezel,
            "{scene_id} should apply its themed clock bezel"
        );
        assert_eq!(
            app.world().resource::<ClockVisualExtras>().hand_style,
            expected_hands,
            "{scene_id} should apply its bespoke 3D hand style"
        );
        let root_count = app
            .world_mut()
            .query_filtered::<Entity, With<SceneRoot>>()
            .iter(app.world())
            .count();
        assert!(root_count >= 1, "{scene_id} must spawn a SceneRoot");
        let mesh2d_count = app
            .world_mut()
            .query_filtered::<Entity, With<Mesh2d>>()
            .iter(app.world())
            .count();
        assert!(
            mesh2d_count >= 14,
            "{scene_id} should spawn rich scenery (got {mesh2d_count} Mesh2d entities)"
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
        let particles = app
            .world_mut()
            .query::<&SceneParticle>()
            .iter(app.world())
            .count();
        assert!(
            particles >= 20,
            "{scene_id} should spawn celebration particles (got {particles})"
        );
    }
}

#[test]
fn every_new_question_closes_curtain_and_picks_a_random_different_world() {
    let cfg = fast_config();
    let mut app = build_all_worlds_app(DESERT_SCENE_ID);

    for _ in 0..25 {
        app.update();
        if app.world().resource::<GameLoopState>().phase == GameLoopPhase::AwaitingAnswer {
            break;
        }
    }
    assert_eq!(
        app.world().resource::<ActiveScene>().current.as_str(),
        DESERT_SCENE_ID
    );
    assert_eq!(app.world().resource::<GameLoopState>().round_number, 1);

    let target = app.world().resource::<GameClockState>().target;
    let t12 = target.to_12h(&cfg.day_periods);
    app.world_mut()
        .write_message(SubmitAnswerRequest(PlayerAnswer::TwelveHour {
            hour: t12.hour,
            minute: t12.minute,
            second: None,
            period: t12.period,
        }));

    let mut saw_curtain_closing = false;
    let mut saw_curtain_opening = false;
    for _ in 0..40 {
        app.update();
        let phase = app.world().resource::<GameLoopState>().phase;
        if phase == GameLoopPhase::CurtainClosing {
            saw_curtain_closing = true;
        }
        if saw_curtain_closing && phase == GameLoopPhase::CurtainOpening {
            saw_curtain_opening = true;
        }
        if saw_curtain_opening && phase == GameLoopPhase::Spinning {
            break;
        }
    }

    assert!(
        saw_curtain_closing,
        "curtain must lower before next question"
    );
    assert!(
        saw_curtain_opening,
        "curtain must rise after swapping world"
    );
    assert_eq!(app.world().resource::<GameLoopState>().round_number, 2);

    let next_world = app
        .world()
        .resource::<ActiveScene>()
        .current
        .as_str()
        .to_string();
    assert_ne!(
        next_world, DESERT_SCENE_ID,
        "random world selector should switch away from the previous world"
    );
    assert!(
        ALL_SCENE_IDS.contains(&next_world.as_str()),
        "picked world '{next_world}' must be one of the 13 registered worlds"
    );
}

#[test]
fn detailed_scenes_reuse_geometry_and_restore_camera_sampling_after_switches() {
    use bevy::anti_alias::fxaa::Fxaa;
    use clock_engine::resources::ClockDialStyle;
    use clock_engine::viewport::{Clock3dCamera, Scene2dCamera, UiOverlayCamera};
    use clock_scenes::maya_shaders::{
        MayaFoliageMaterial, MayaMistMaterial, MayaTempleMaterial, MayaWaterMaterial,
        MayaWaterfallMaterial,
    };
    type GameCamera = Or<(
        With<Scene2dCamera>,
        With<Clock3dCamera>,
        With<UiOverlayCamera>,
    )>;
    let mut app = build_all_worlds_app(MAYA_JUNGLE_SCENE_ID);
    // MinimalPlugins omits the renderer which normally installs the MSAA component.
    app.add_systems(
        PostStartup,
        |mut commands: Commands, cameras: Query<Entity, GameCamera>| {
            for camera in &cameras {
                commands.entity(camera).insert(Msaa::Sample4);
            }
        },
    );
    let mut previous = std::collections::HashMap::new();
    for id in [
        MAYA_JUNGLE_SCENE_ID,
        MOUNTAINS_SCENE_ID,
        DESERT_SCENE_ID,
        BEACH_SCENE_ID,
        RAILWAY_SCENE_ID,
        SPACEPORT_SCENE_ID,
        JAPANESE_GARDEN_SCENE_ID,
        COZY_FARM_SCENE_ID,
        NORTH_POLE_SCENE_ID,
        MOUNTAINS_SCENE_ID,
        FAIRY_FOREST_SCENE_ID,
        CASTLE_SCENE_ID,
        SKY_HARBOR_SCENE_ID,
        AQUARIUM_SCENE_ID,
        MAYA_JUNGLE_SCENE_ID,
        FAIRY_FOREST_SCENE_ID,
        RAILWAY_SCENE_ID,
        SPACEPORT_SCENE_ID,
        JAPANESE_GARDEN_SCENE_ID,
        COZY_FARM_SCENE_ID,
        NORTH_POLE_SCENE_ID,
        BEACH_SCENE_ID,
        SKY_HARBOR_SCENE_ID,
        AQUARIUM_SCENE_ID,
        DESERT_SCENE_ID,
        MAYA_JUNGLE_SCENE_ID,
    ] {
        if app.world().resource::<ActiveScene>().current.as_str() != id {
            app.world_mut()
                .write_message(SwitchSceneRequest(SceneId::new(id)));
        }
        for _ in 0..32 {
            app.update();
        }
        let world = app.world_mut();
        assert_eq!(world.resource::<ActiveScene>().current.as_str(), id);
        let extras = world.resource::<ClockVisualExtras>();
        let expected = match id {
            DESERT_SCENE_ID => ClockDialStyle::DesertCarved,
            FAIRY_FOREST_SCENE_ID => ClockDialStyle::OakWoodland,
            SKY_HARBOR_SCENE_ID => ClockDialStyle::SkyHarborBrass,
            AQUARIUM_SCENE_ID => ClockDialStyle::AquariumPearl,
            CASTLE_SCENE_ID => ClockDialStyle::CastleRoyal,
            MOUNTAINS_SCENE_ID => ClockDialStyle::AlpineWalnut,
            NORTH_POLE_SCENE_ID => ClockDialStyle::FrostCrystal,
            COZY_FARM_SCENE_ID => ClockDialStyle::Harvest,
            JAPANESE_GARDEN_SCENE_ID => ClockDialStyle::Sakura,
            SPACEPORT_SCENE_ID => ClockDialStyle::Orbital,
            RAILWAY_SCENE_ID => ClockDialStyle::RailwayIron,
            BEACH_SCENE_ID => ClockDialStyle::RivieraAzure,
            _ => ClockDialStyle::MayaJade,
        };
        assert_eq!(extras.dial_style, expected);
        let filtered = matches!(
            id,
            BEACH_SCENE_ID
                | SKY_HARBOR_SCENE_ID
                | AQUARIUM_SCENE_ID
                | CASTLE_SCENE_ID
                | MAYA_JUNGLE_SCENE_ID
                | MOUNTAINS_SCENE_ID
                | DESERT_SCENE_ID
                | RAILWAY_SCENE_ID
                | SPACEPORT_SCENE_ID
                | JAPANESE_GARDEN_SCENE_ID
                | FAIRY_FOREST_SCENE_ID
                | NORTH_POLE_SCENE_ID
                | COZY_FARM_SCENE_ID
        );
        let mut cameras =
            world.query_filtered::<(&Msaa, Has<Clock3dCamera>, Has<Fxaa>), GameCamera>();
        assert_eq!(cameras.iter(world).count(), 3);
        for (msaa, dial, fxaa) in cameras.iter(world) {
            assert_eq!(*msaa, if filtered { Msaa::Off } else { Msaa::Sample4 });
            assert_eq!(fxaa, filtered && dial);
        }
        let temple_count = world
            .query::<&MeshMaterial2d<MayaTempleMaterial>>()
            .iter(world)
            .count();
        if id != MAYA_JUNGLE_SCENE_ID {
            assert_eq!(temple_count, 0, "temple survived the scene change");
        } else {
            assert_eq!(temple_count, 1);
            assert_eq!(world.resource::<Assets<MayaTempleMaterial>>().len(), 1);
            assert_eq!(world.resource::<Assets<MayaWaterMaterial>>().len(), 1);
            assert_eq!(world.resource::<Assets<MayaWaterfallMaterial>>().len(), 1);
            assert_eq!(world.resource::<Assets<MayaMistMaterial>>().len(), 1);
            assert_eq!(world.resource::<Assets<MayaFoliageMaterial>>().len(), 1);
        }
        if !filtered {
            continue;
        }
        let ids = world
            .query_filtered::<&Mesh2d, (With<SceneRoot>, Without<SceneParticle>)>()
            .iter(world)
            .map(|m| m.0.id())
            .collect::<std::collections::HashSet<_>>();
        assert!(ids.len() <= 48);
        if let Some(last) = previous.insert(id, ids.clone()) {
            assert_eq!(ids, last);
        }
        let meshes = world.resource::<Assets<Mesh>>();
        let mut vertices = 0;
        for id in &ids {
            let mesh = meshes.get(*id).unwrap();
            vertices += mesh.count_vertices();
            for i in mesh.indices().unwrap().iter() {
                assert!(i < mesh.count_vertices());
            }
        }
        assert!(vertices < 40_000, "static {id} geometry: {vertices}");
    }
}

#[test]
fn raised_rims_fit_a_square_scene_at_maximum_answer_scale() {
    check_rim(
        SKY_HARBOR_SCENE_ID,
        &["SkyHarborOuterEnamelStep", "SkyHarborInnerBrassBevel"],
    );
    check_rim(
        AQUARIUM_SCENE_ID,
        &["AquaOuterPortholeStep", "AquaInnerPearlCollar"],
    );
    check_rim(FAIRY_FOREST_SCENE_ID, &["OakOuterBarkStep", "OakCarving"]);
    check_rim(NORTH_POLE_SCENE_ID, &["PolarGlass", "PolarFrost"]);
    check_rim(COZY_FARM_SCENE_ID, &["HarvestOak", "HarvestBrass"]);
    check_rim(JAPANESE_GARDEN_SCENE_ID, &["SakuraLacquer", "SakuraBrass"]);
    check_rim(SPACEPORT_SCENE_ID, &["OrbitalSteel", "OrbitalTrack"]);
    check_rim(RAILWAY_SCENE_ID, &["StationBrass", "StationIron"]);
    check_rim(MOUNTAINS_SCENE_ID, &["TurnedWalnut", "AlpineBrass"]);
    check_rim(
        DESERT_SCENE_ID,
        &["DesertOuterStoneStep", "GoldLotuses", "TurquoiseFaience"],
    );
    check_rim(
        BEACH_SCENE_ID,
        &["RivieraCeramicRim", "RivieraBrass", "RivieraSeaStar"],
    );
}

fn check_rim(scene: &str, details: &[&str]) {
    use bevy::mesh::VertexAttributeValues;
    use clock_engine::resources::GameConfigResource;
    use clock_engine::viewport::{Clock3dCamera, LayoutState, WORLD_HEIGHT};

    let mut app = build_all_worlds_app(scene);
    if !app.is_plugin_added::<TransformPlugin>() {
        app.add_plugins(TransformPlugin);
    }
    let world = app.world_mut();
    let layout = &mut world.resource_mut::<GameConfigResource>().0.layout;
    layout.answer_clock_scale_percent = 120;
    layout.answer_panel_width_percent = 25;
    world
        .query::<&mut Window>()
        .single_mut(world)
        .unwrap()
        .resolution
        .set(800., 600.);
    for _ in 0..45 {
        app.update();
    }
    let world = app.world_mut();
    let scene = world.resource::<LayoutState>().frame.scene_viewport;
    assert_eq!((scene.width, scene.height), (600., 600.));
    let eye_z = world
        .query_filtered::<&Transform, With<Clock3dCamera>>()
        .single(world)
        .unwrap()
        .translation
        .z;
    let mut outer_radius = 0.0_f32;
    for (name, mesh, transform) in world
        .query::<(&Name, &Mesh3d, &GlobalTransform)>()
        .iter(world)
    {
        if !details.contains(&name.as_str()) {
            continue;
        }
        let mesh = world.resource::<Assets<Mesh>>().get(&mesh.0).unwrap();
        let Some(VertexAttributeValues::Float32x3(points)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("missing rim vertices")
        };
        for point in points {
            let p = transform.transform_point(Vec3::from(*point));
            outer_radius = outer_radius.max(p.truncate().length() * eye_z / (eye_z - p.z));
        }
    }
    assert!(
        (WORLD_HEIGHT * 0.49..WORLD_HEIGHT * 0.5).contains(&outer_radius),
        "projected radius {outer_radius}"
    );
}
