use std::time::Duration;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use bevy::window::{PrimaryWindow, WindowResolution};
use clock_core::{
    AudioCue, GameConfig, GameLoopPhase, LocalizationManager, PlayerAnswer, SceneId, SceneMetadata,
    TimeFormat,
};
use clock_engine::ClockEnginePlugin;
use clock_engine::clock_face::{
    ClockDialGimbal, ClockHourNumeral, ClockMinuteNumeral, ClockRigRoot, ClockTickMark,
    HourHandEntity, HourSectorOverlay, MinuteHandEntity, SecondHandEntity,
};
use clock_engine::curtain::CurtainState;
use clock_engine::game_loop::{AnswerPanelRoot, GameLoopState};
use clock_engine::numerals::{build_atlas_quad_mesh, build_number_mesh, build_numeral_atlas};
use clock_engine::resources::{
    ActiveDifficulty, AudioCueMessage, ClockVisualExtras, GameClockState, SpawnSceneMessage,
    SubmitAnswerRequest, SwitchSceneRequest,
};
use clock_engine::scene_plugin::{
    ActiveScene, AppClockSceneExt, ClockScenePlugin, SceneRegistryResource, SceneRoot,
};
use clock_engine::viewport::{
    Clock3dCamera, LayoutState, Scene2dCamera, compute_clock_world_scale,
};

fn test_localization() -> LocalizationManager {
    LocalizationManager::from_entries(
        &[(
            "en",
            "language-name = English\napp-title = Sunny Clock\nquestion-what-time = What time is it?\nbutton-answer = Answer\nperiod-day = Day\nperiod-night = Night\nphase-morning = Morning\nphase-day = Day\nphase-evening = Evening\nphase-night = Night\ntime-format-12h = { $time } ({ $period })\nfeedback-correct = Well done!\nfeedback-wrong = Correct time: { $time }\n",
        )],
        "en",
    )
    .expect("test locale parses")
}

fn fast_test_config() -> GameConfig {
    let mut cfg = GameConfig::default();
    cfg.game_loop.curtain_close_seconds = 0.2;
    cfg.game_loop.curtain_open_seconds = 0.2;
    cfg.game_loop.spin_duration_seconds = 0.4;
    cfg.game_loop.post_stop_pause_seconds = 0.1;
    cfg.game_loop.panel_slide_in_seconds = 0.2;
    cfg.game_loop.panel_slide_out_seconds = 0.2;
    cfg.game_loop.celebration_seconds = 0.2;
    cfg
}

fn build_headless_app(config: GameConfig, initial_scene: &str, win_w: u32, win_h: u32) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<Assets<ColorMaterial>>();

    // Spawn a headless primary window so viewport and aspect-ratio systems run normally.
    app.world_mut().spawn((
        Window {
            resolution: WindowResolution::new(win_w, win_h),
            ..default()
        },
        PrimaryWindow,
    ));

    app.add_plugins(
        ClockEnginePlugin::new(config, test_localization())
            .with_initial_scene(SceneId::new(initial_scene))
            .with_seed(12345),
    );
    app
}

fn step_frames(app: &mut App, count: usize) {
    for _ in 0..count {
        app.update();
    }
}

#[derive(Component)]
struct CustomSceneMarker(&'static str);

struct TestScenePlugin {
    id: &'static str,
}

impl ClockScenePlugin for TestScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(self.id),
            title_i18n_key: format!("scene-{}-title", self.id),
            description_i18n_key: format!("scene-{}-desc", self.id),
            music_profile_id: self.id.to_string(),
            accent_rgb: [0.8, 0.5, 0.2],
        }
    }

    fn build_scene(&self, app: &mut App) {
        let target_id = self.id;
        app.add_systems(
            Update,
            move |mut commands: Commands, mut evs: MessageReader<SpawnSceneMessage>| {
                if evs.read().any(|e| e.0.as_str() == target_id) {
                    commands.spawn((SceneRoot, CustomSceneMarker(target_id)));
                }
            },
        );
    }
}

#[test]
fn procedural_numeral_meshes_generate_valid_3d_geometry() {
    for label in ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "12", "55"] {
        let mesh = build_number_mesh(label, 34.0, 5.0, 4.0);
        let pos_count = mesh.count_vertices();
        assert!(pos_count > 12, "label '{label}' should have 3D vertices");
        let indices = mesh.indices().expect("numeral mesh must be indexed");
        assert!(indices.len() >= 12);
        assert_eq!(indices.len() % 3, 0);
        for idx in indices.iter() {
            assert!(idx < pos_count, "index out of bounds in label '{label}'");
        }
    }
}

#[test]
fn window_enforces_minimum_4_to_3_aspect_ratio() {
    let mut app = build_headless_app(fast_test_config(), "base_sky", 600, 800);
    step_frames(&mut app, 2);

    let mut q = app
        .world_mut()
        .query_filtered::<&Window, With<PrimaryWindow>>();
    let win = q.single(app.world()).unwrap();
    let ratio = win.resolution.width() / win.resolution.height();
    assert!(
        ratio + 1e-3 >= 4.0 / 3.0,
        "expected window aspect >= 4:3, got {ratio} ({}x{})",
        win.resolution.width(),
        win.resolution.height()
    );
}

#[test]
fn cameras_apply_symmetric_60_40_viewport_with_constant_clock_scale() {
    let cfg = fast_test_config();
    let mut app = build_headless_app(cfg.clone(), "base_sky", 1280, 720);

    // Panel closed (reveal = 0.0).
    app.world_mut().resource_mut::<LayoutState>().panel_reveal = 0.0;
    app.update();

    let scale_closed = {
        let mut q = app
            .world_mut()
            .query_filtered::<&Transform, With<ClockRigRoot>>();
        q.single(app.world()).unwrap().scale.x
    };
    {
        let mut cam2d = app
            .world_mut()
            .query_filtered::<&Camera, With<Scene2dCamera>>();
        let vp2d = cam2d
            .single(app.world())
            .unwrap()
            .viewport
            .as_ref()
            .unwrap();
        assert_eq!(vp2d.physical_position, UVec2::ZERO);
        assert_eq!(vp2d.physical_size, UVec2::new(1280, 720));

        let mut cam3d = app
            .world_mut()
            .query_filtered::<&Camera, With<Clock3dCamera>>();
        let vp3d = cam3d
            .single(app.world())
            .unwrap()
            .viewport
            .as_ref()
            .unwrap();
        assert_eq!(vp3d.physical_size, UVec2::new(1280, 720));
    }

    // Panel fully open (reveal = 1.0 -> 60% width = 768px).
    app.world_mut().resource_mut::<LayoutState>().panel_reveal = 1.0;
    app.update();

    let scale_open = {
        let mut q = app
            .world_mut()
            .query_filtered::<&Transform, With<ClockRigRoot>>();
        q.single(app.world()).unwrap().scale.x
    };
    assert!(
        (scale_closed - scale_open).abs() < 1e-5,
        "clock size must stay constant when panel slides in ({scale_closed} vs {scale_open})"
    );
    {
        let mut cam2d = app
            .world_mut()
            .query_filtered::<&Camera, With<Scene2dCamera>>();
        let vp2d = cam2d
            .single(app.world())
            .unwrap()
            .viewport
            .as_ref()
            .unwrap();
        assert_eq!(vp2d.physical_position, UVec2::ZERO);
        assert_eq!(vp2d.physical_size, UVec2::new(768, 720));

        let mut cam3d = app
            .world_mut()
            .query_filtered::<&Camera, With<Clock3dCamera>>();
        let vp3d = cam3d
            .single(app.world())
            .unwrap()
            .viewport
            .as_ref()
            .unwrap();
        assert_eq!(vp3d.physical_size, UVec2::new(768, 720));
    }

    // Compare 4:3 vs 16:9 safe clock scale (4:3 60% width is narrower than height, so scale shrinks to avoid clipping).
    let s_16_9 = compute_clock_world_scale(1280.0, 720.0, &cfg.layout);
    let s_4_3 = compute_clock_world_scale(800.0, 600.0, &cfg.layout);
    assert!(
        s_4_3 < s_16_9,
        "4:3 clock scale ({s_4_3}) must shrink below 16:9 ({s_16_9})"
    );
}

#[test]
fn scene_plugins_register_and_swap_cleanly_behind_animated_curtain() {
    let mut app = build_headless_app(fast_test_config(), "desert_test", 1280, 720);
    app.register_clock_scene(TestScenePlugin { id: "desert_test" });
    app.register_clock_scene(TestScenePlugin { id: "castle_test" });

    assert!(
        app.world()
            .resource::<SceneRegistryResource>()
            .0
            .contains(&SceneId::new("desert_test"))
    );
    assert!(
        app.world()
            .resource::<SceneRegistryResource>()
            .0
            .contains(&SceneId::new("castle_test"))
    );

    // First few frames: curtain opens and spawns desert_test behind closed curtain.
    step_frames(&mut app, 8);
    assert_eq!(
        app.world().resource::<ActiveScene>().current,
        SceneId::new("desert_test")
    );
    assert!(app.world().resource::<CurtainState>().coverage < 0.05);

    {
        let mut q = app.world_mut().query::<&CustomSceneMarker>();
        let spawned: Vec<&str> = q.iter(app.world()).map(|m| m.0).collect();
        assert_eq!(spawned, vec!["desert_test"]);
    }

    // Request scene switch to castle_test.
    app.world_mut()
        .write_message(SwitchSceneRequest(SceneId::new("castle_test")));
    app.update();
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::CurtainClosing
    );

    // Advance until curtain closes, swaps scenes, and opens again.
    step_frames(&mut app, 12);
    assert_eq!(
        app.world().resource::<ActiveScene>().current,
        SceneId::new("castle_test")
    );
    assert!(app.world().resource::<CurtainState>().coverage < 0.05);

    {
        let mut q = app.world_mut().query::<&CustomSceneMarker>();
        let spawned: Vec<&str> = q.iter(app.world()).map(|m| m.0).collect();
        assert_eq!(spawned, vec!["castle_test"]);
    }
}

#[test]
fn full_9_step_game_loop_spin_panel_slide_and_answer_evaluation() {
    let cfg = fast_test_config();
    let mut app = build_headless_app(cfg.clone(), "base_sky", 1280, 720);

    // Collect audio cues emitted across the loop.
    #[derive(Resource, Default)]
    struct RecordedCues(Vec<AudioCue>);
    app.init_resource::<RecordedCues>().add_systems(
        PostUpdate,
        |mut reader: MessageReader<AudioCueMessage>, mut rec: ResMut<RecordedCues>| {
            for cue in reader.read() {
                rec.0.push(cue.0);
            }
        },
    );

    // 1. Curtain opens -> enters Spinning.
    step_frames(&mut app, 7);
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::Spinning
    );

    // Mid-spin: clock speed intensity > 0 and 3D gimbal is actively tilted.
    step_frames(&mut app, 3);
    assert!(
        app.world()
            .resource::<GameClockState>()
            .spin_speed_intensity
            > 0.1
    );
    let mid_spin_rot = {
        let mut q = app
            .world_mut()
            .query_filtered::<&Transform, With<ClockDialGimbal>>();
        q.single(app.world()).unwrap().rotation
    };
    assert!(mid_spin_rot.angle_between(Quat::IDENTITY) > 0.01);

    // 2. Finish spin -> PostStopPause -> PanelSlidingIn -> AwaitingAnswer.
    step_frames(&mut app, 16);
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::AwaitingAnswer
    );
    assert!((app.world().resource::<LayoutState>().panel_reveal - 1.0).abs() < 1e-4);

    // Verify hands align with locked target time.
    let target = app.world().resource::<GameClockState>().target;
    let expected_angles = clock_core::HandAngles::from_game_time(target);
    let hour_rot = {
        let mut q = app
            .world_mut()
            .query_filtered::<&Transform, With<HourHandEntity>>();
        q.single(app.world()).unwrap().rotation
    };
    let min_rot = {
        let mut q = app
            .world_mut()
            .query_filtered::<&Transform, With<MinuteHandEntity>>();
        q.single(app.world()).unwrap().rotation
    };
    assert!(
        hour_rot.angle_between(Quat::from_rotation_z(expected_angles.hour_z_rotation())) < 1e-3
    );
    assert!(
        min_rot.angle_between(Quat::from_rotation_z(expected_angles.minute_z_rotation())) < 1e-3
    );

    // Verify answer panel node is visible and positioned at left = 60%.
    {
        let mut q = app
            .world_mut()
            .query_filtered::<(&Node, &Visibility), With<AnswerPanelRoot>>();
        let (node, vis) = q.single(app.world()).unwrap();
        assert_eq!(*vis, Visibility::Visible);
        assert_eq!(node.left, Val::Percent(60.0));
        assert_eq!(node.width, Val::Percent(40.0));
    }

    // 3. Submit exact correct answer -> enters Celebrating with VictoryMarch cue.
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
    assert!(
        app.world()
            .resource::<RecordedCues>()
            .0
            .contains(&AudioCue::VictoryMarch)
    );

    // 4. After celebration -> PanelSlidingOut -> CurtainClosing -> CurtainOpening -> Spinning for round 2!
    step_frames(&mut app, 9);
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::CurtainClosing
    );
    assert!(app.world().resource::<LayoutState>().panel_reveal < 1e-4);

    step_frames(&mut app, 10);
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::Spinning
    );
    assert!(app.world().resource::<GameLoopState>().round_number >= 2);

    // 5. Advance to AwaitingAnswer in round 2 and test wrong answer -> ShowingCorrection + SadMelody.
    step_frames(&mut app, 20);
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::AwaitingAnswer
    );
    let target2 = app.world().resource::<GameClockState>().target;
    assert_ne!(target.task_phase(), target2.task_phase());
    let t12_2 = target2.to_12h(&cfg.day_periods);
    let wrong_hour = if t12_2.hour == 12 { 1 } else { t12_2.hour + 1 };
    let stage = app.world().resource::<ActiveDifficulty>().stage.clone();
    let wrong_ans = match stage.time_format {
        TimeFormat::TwelveHour => PlayerAnswer::TwelveHour {
            hour: wrong_hour,
            minute: t12_2.minute,
            second: None,
            period: t12_2.period,
        },
        TimeFormat::TwentyFourHour => PlayerAnswer::TwentyFourHour {
            hour: (target2.hour() + 1) % 24,
            minute: target2.minute(),
            second: None,
        },
    };
    app.world_mut()
        .write_message(SubmitAnswerRequest(wrong_ans));
    app.update();
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::ShowingCorrection
    );
    assert!(
        app.world()
            .resource::<RecordedCues>()
            .0
            .contains(&AudioCue::SadMelody)
    );
    // The previous auto-dismiss timer was 4.5 seconds.
    step_frames(&mut app, 110);
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::ShowingCorrection
    );
    assert_eq!(app.world().resource::<GameClockState>().target, target2);
    assert_eq!(app.world().resource::<LayoutState>().panel_reveal, 1.);
    app.world_mut()
        .write_message(clock_engine::game_loop::ContinueAfterCorrection);
    app.update();
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::PanelSlidingOut
    );
    step_frames(&mut app, 40);
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::AwaitingAnswer
    );
    assert_ne!(
        app.world().resource::<GameClockState>().target.task_phase(),
        target2.task_phase()
    );
}

#[test]
fn procedural_clock_adapts_ticks_numerals_hints_and_second_hand_to_difficulty() {
    let cfg = fast_test_config();
    let mut app = build_headless_app(cfg.clone(), "base_sky", 1280, 720);
    app.update();

    // Stage 0: 60 ticks, 12 hour numerals, 12 minute numerals, hour sector ON, second hand OFF.
    let count_visible_ticks = |app: &mut App| {
        let mut q = app.world_mut().query::<(&ClockTickMark, &Visibility)>();
        q.iter(app.world())
            .filter(|(_, v)| **v == Visibility::Visible)
            .count()
    };
    let count_visible_hours = |app: &mut App| {
        let mut q = app.world_mut().query::<(&ClockHourNumeral, &Visibility)>();
        q.iter(app.world())
            .filter(|(_, v)| **v == Visibility::Visible)
            .count()
    };
    let count_visible_mins = |app: &mut App| {
        let mut q = app
            .world_mut()
            .query::<(&ClockMinuteNumeral, &Visibility)>();
        q.iter(app.world())
            .filter(|(_, v)| **v == Visibility::Visible)
            .count()
    };

    assert_eq!(count_visible_ticks(&mut app), 60);
    assert_eq!(count_visible_hours(&mut app), 12);
    assert_eq!(count_visible_mins(&mut app), 12);
    {
        let mut q = app
            .world_mut()
            .query_filtered::<&Visibility, With<SecondHandEntity>>();
        assert_eq!(*q.single(app.world()).unwrap(), Visibility::Hidden);
        let mut sq = app
            .world_mut()
            .query_filtered::<&Visibility, With<HourSectorOverlay>>();
        assert_eq!(*sq.single(app.world()).unwrap(), Visibility::Visible);
    }

    // Switch to final Stage 19: 12 ticks, 0 hour numerals, 0 minute numerals, hour sector OFF, second hand ON.
    let last_idx = cfg.adaptive.stages.len() - 1;
    *app.world_mut().resource_mut::<ActiveDifficulty>() =
        ActiveDifficulty::from_config(&cfg, last_idx);
    app.update();

    assert_eq!(count_visible_ticks(&mut app), 12);
    assert_eq!(count_visible_hours(&mut app), 0);
    assert_eq!(count_visible_mins(&mut app), 0);
    {
        let mut q = app
            .world_mut()
            .query_filtered::<&Visibility, With<SecondHandEntity>>();
        assert_eq!(*q.single(app.world()).unwrap(), Visibility::Visible);
        let mut sq = app
            .world_mut()
            .query_filtered::<&Visibility, With<HourSectorOverlay>>();
        assert_eq!(*sq.single(app.world()).unwrap(), Visibility::Hidden);
    }
}

#[test]
fn adaptivity_matrix_from_4_3_to_21_9_and_hidpi() {
    use clock_engine::viewport::{BASE_CLOCK_DIAMETER, WORLD_HEIGHT, compute_responsive_ui_scale};

    let resolutions: &[(&str, u32, u32, f32)] = &[
        ("4:3 min", 800, 600, 1.0),
        ("4:3 XGA", 1024, 768, 1.0),
        ("16:10 WXGA", 1280, 800, 1.0),
        ("16:9 HD", 1280, 720, 1.0),
        ("16:9 FHD", 1920, 1080, 1.0),
        ("16:9 Retina 2x", 1440, 810, 2.0),
        ("21:9 UWFHD", 2560, 1080, 1.0),
        ("21:9 UWQHD", 3440, 1440, 1.0),
    ];

    let mut app = build_headless_app(fast_test_config(), "base_sky", 1280, 720);
    app.insert_resource(UiScale(1.));
    app.world_mut().resource_mut::<GameLoopState>().phase = GameLoopPhase::AwaitingAnswer;
    for &(label, logical_w, logical_h, scale_factor) in resolutions {
        let phys_w = (logical_w as f32 * scale_factor).round() as u32;
        let phys_h = (logical_h as f32 * scale_factor).round() as u32;
        let mut res = WindowResolution::new(phys_w, phys_h);
        res.set_scale_factor_override(Some(scale_factor));
        let world = app.world_mut();
        world
            .query_filtered::<&mut Window, With<PrimaryWindow>>()
            .single_mut(world)
            .unwrap()
            .resolution = res;
        for percent in (20..=50).step_by(5) {
            let ratio = f32::from(percent) / 100.;
            let mut cfg = fast_test_config();
            cfg.layout.answer_panel_width_percent = percent;
            app.insert_resource(LayoutState::initial(&cfg.layout));
            app.insert_resource(clock_engine::resources::GameConfigResource(cfg));
            // Measure closed (0%), half-open (50%), and open (100%) panel states.
            let mut scales = Vec::new();
            for reveal in [0.0_f32, 0.5, 1.0] {
                app.world_mut().resource_mut::<LayoutState>().panel_reveal = reveal;
                app.update();

                let clock_scale = app
                    .world_mut()
                    .query_filtered::<&Transform, With<ClockRigRoot>>()
                    .single(app.world())
                    .unwrap()
                    .scale
                    .x;
                scales.push(clock_scale);

                let vp2d = app
                    .world_mut()
                    .query_filtered::<&Camera, With<Scene2dCamera>>()
                    .single(app.world())
                    .unwrap()
                    .viewport
                    .as_ref()
                    .unwrap()
                    .clone();
                let vp3d = app
                    .world_mut()
                    .query_filtered::<&Camera, With<Clock3dCamera>>()
                    .single(app.world())
                    .unwrap()
                    .viewport
                    .as_ref()
                    .unwrap()
                    .clone();

                assert_eq!(
                    vp2d.physical_size, vp3d.physical_size,
                    "{label} camera sync"
                );
                assert_eq!(vp2d.physical_size.y, phys_h, "{label} height");
                let expected_w = ((phys_w as f32) * (1.0 - ratio * reveal)).round() as u32;
                assert!(
                    vp2d.physical_size.x.abs_diff(expected_w) <= 1,
                    "{label} reveal={reveal}: expected width ~{expected_w}, got {}",
                    vp2d.physical_size.x
                );
            }

            // Clock scale must remain identical across panel slide (no distortion / jumping).
            assert!(
                (scales[0] - scales[1]).abs() < 1e-5,
                "{label} mid-slide scale"
            );
            assert!((scales[0] - scales[2]).abs() < 1e-5, "{label} open scale");

            // Clock world diameter must fit strictly inside the final scene world area (zero clipping).
            let aspect = logical_w as f32 / logical_h as f32;
            let final_world_w = WORLD_HEIGHT * aspect * (1. - ratio);
            let clock_world_diam = BASE_CLOCK_DIAMETER * scales[0];
            assert!(
                clock_world_diam < final_world_w * 0.90,
                "{label}: clock diameter {clock_world_diam} too wide for final scene {final_world_w}"
            );
            assert!(
                clock_world_diam < WORLD_HEIGHT * 0.90,
                "{label}: clock diameter {clock_world_diam} too tall for {WORLD_HEIGHT}"
            );

            // Panel sizing must not change global UI scaling.
            let ui_scale = app.world().resource::<UiScale>().0;
            assert!(
                (ui_scale - compute_responsive_ui_scale(logical_w as f32, logical_h as f32)).abs()
                    < 1e-3,
                "{label}: UiScale sync"
            );
            let panel = app.world().resource::<LayoutState>().panel_size_ui();
            assert!((panel.x - logical_w as f32 * ratio / ui_scale).abs() < 0.001);
            assert!((panel.y - logical_h as f32 / ui_scale).abs() < 0.001);
        }
    }
}

#[test]
fn open_panel_animates_in_lockstep_and_can_reverse_mid_transition() {
    let mut cfg = fast_test_config();
    cfg.layout.answer_panel_width_percent = 20;
    let mut app = build_headless_app(cfg, "base_sky", 800, 600);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        50,
    )));
    app.world_mut().resource_mut::<GameLoopState>().phase = GameLoopPhase::AwaitingAnswer;
    app.world_mut().resource_mut::<LayoutState>().panel_reveal = 1.;
    app.update();
    assert_eq!(app.world().resource::<LayoutState>().panel_width_ratio, 0.2);
    for (target, frames) in [(50, 5), (20, 2), (45, 5)] {
        app.world_mut()
            .resource_mut::<clock_engine::resources::GameConfigResource>()
            .0
            .layout
            .answer_panel_width_percent = target;
        let end = f32::from(target) / 100.;
        let mut prev = app.world().resource::<LayoutState>().panel_width_ratio;
        for step in 1..=frames {
            app.update();
            let world = app.world_mut();
            let layout = world.resource::<LayoutState>();
            let r = layout.panel_width_ratio;
            assert!((r - end).abs() < (prev - end).abs());
            assert_eq!(r == end, step == 5);
            assert!((layout.frame.answer_panel.width - 800. * r).abs() < 0.001);
            let scale = layout.clock_world_scale;
            let expected = (800. * (1. - r)).min(600.) * 0.82 * 720. / 600. / 560.;
            assert!((scale - expected).abs() < 0.001);
            let node = world
                .query_filtered::<&Node, With<AnswerPanelRoot>>()
                .single(world)
                .unwrap();
            assert_eq!(node.width, Val::Percent(r * 100.));
            assert_eq!(node.left, Val::Percent(100. - r * 100.));
            for cam in world
                .query_filtered::<&Camera, Or<(With<Scene2dCamera>, With<Clock3dCamera>)>>()
                .iter(world)
            {
                assert_eq!(
                    cam.viewport.as_ref().unwrap().physical_size.x,
                    (800. * (1. - r)).round() as u32
                );
            }
            prev = r;
        }
    }
}

#[test]
fn clock_visual_extras_default_has_zero_emissive_and_preserves_dial_colors() {
    let extras = ClockVisualExtras::default();
    assert_eq!(
        extras.bezel_emissive,
        LinearRgba::BLACK,
        "default bezel_emissive must be LinearRgba::BLACK (not WHITE)"
    );
    assert_eq!(
        extras.luminous_dial,
        LinearRgba::BLACK,
        "default luminous_dial must be LinearRgba::BLACK (not WHITE)"
    );
    assert_eq!(
        extras.inner_ring_emissive,
        LinearRgba::BLACK,
        "default inner_ring_emissive must be LinearRgba::BLACK (not WHITE)"
    );

    // Also verify after engine sync runs that standard dial materials have zero RGB self-emission.
    let mut app = build_headless_app(fast_test_config(), "base_sky", 1280, 720);
    step_frames(&mut app, 2);

    let mats = app.world().resource::<Assets<StandardMaterial>>();
    for (_, mat) in mats.iter() {
        assert_eq!(
            (mat.emissive.red, mat.emissive.green, mat.emissive.blue),
            (0.0, 0.0, 0.0),
            "default clock scene materials must not self-emit white"
        );
    }
}

#[test]
fn sdf_numeral_atlas_has_smooth_antialiasing_embossed_relief_and_valid_quads() {
    let labels = ["1", "8", "12", "55"];
    let atlas = build_numeral_atlas(&labels, 120, 96, 0.09);
    assert_eq!(atlas.cols, 4);
    assert_eq!(atlas.rows, 1);

    let face_bytes = atlas
        .face_image
        .data
        .as_ref()
        .expect("face atlas must have RGBA8 pixel data");
    let shadow_bytes = atlas
        .shadow_image
        .data
        .as_ref()
        .expect("shadow atlas must have RGBA8 pixel data");
    assert_eq!(face_bytes.len(), (4 * 120 * 96 * 4) as usize);
    assert_eq!(shadow_bytes.len(), face_bytes.len());

    let mut face_opaque = 0usize;
    let mut face_aa = 0usize;
    let mut min_relief_luma = 255u8;
    let mut max_relief_luma = 0u8;
    for px in face_bytes.as_chunks::<4>().0 {
        let a = px[3];
        if a == 255 {
            face_opaque += 1;
            min_relief_luma = min_relief_luma.min(px[0]);
            max_relief_luma = max_relief_luma.max(px[0]);
        } else if a > 0 {
            face_aa += 1;
        }
    }
    assert!(face_opaque > 500, "glyphs must have solid interior pixels");
    assert!(
        face_aa > 100,
        "glyphs must have smooth anti-aliased edge pixels"
    );
    assert!(
        max_relief_luma > min_relief_luma + 12,
        "subtle embossed relief should produce gentle highlight/shade contrast ({min_relief_luma}..{max_relief_luma})"
    );

    let mut shadow_soft = 0usize;
    for px in shadow_bytes.as_chunks::<4>().0 {
        assert_eq!(
            &px[0..3],
            &[255, 255, 255],
            "shadow atlas RGB must stay pure white so bilinear filtering never bleeds dark fringes"
        );
        if px[3] > 0 && px[3] < 255 {
            shadow_soft += 1;
        }
    }
    assert!(
        shadow_soft > 1000,
        "drop shadow atlas must have smooth feathered penumbra pixels"
    );

    for idx in 0..labels.len() as u32 {
        let quad = build_atlas_quad_mesh(40.0, 32.0, idx, 0, atlas.cols, atlas.rows, 120, 96);
        assert_eq!(
            quad.count_vertices(),
            4,
            "each glyph quad must be 4 vertices (2 triangles)"
        );
        assert_eq!(quad.indices().unwrap().len(), 6);
        if let Some(bevy::mesh::VertexAttributeValues::Float32x2(uvs)) =
            quad.attribute(Mesh::ATTRIBUTE_UV_0)
        {
            for &[u, v] in uvs {
                assert!((0.0..=1.0).contains(&u), "UV u out of range: {u}");
                assert!((0.0..=1.0).contains(&v), "UV v out of range: {v}");
            }
        } else {
            panic!("atlas quad missing UV_0 attribute");
        }
    }
}

#[test]
fn answer_clock_scale_keeps_full_size_while_spinning_and_scales_50_to_120_in_answer_mode() {
    let mut cfg = fast_test_config();
    cfg.layout.answer_clock_scale_percent = 70;
    let mut app = build_headless_app(cfg.clone(), "base_sky", 1280, 720);

    let expected_base = compute_clock_world_scale(1280.0, 720.0, &cfg.layout);

    // 1. Panel closed / spinning (reveal = 0.0) -> clock stays at 100% baseline size.
    app.world_mut().resource_mut::<LayoutState>().panel_reveal = 0.0;
    app.update();
    let scale_spin = {
        let mut q = app
            .world_mut()
            .query_filtered::<&Transform, With<ClockRigRoot>>();
        q.single(app.world()).unwrap().scale.x
    };
    assert!(
        (scale_spin - expected_base).abs() < 1e-4,
        "spinning clock must stay 100% baseline ({expected_base}), got {scale_spin}"
    );

    // 2. Mid-slide (reveal = 0.5) -> midpoint between 100% and 70% = 85%.
    app.world_mut().resource_mut::<LayoutState>().panel_reveal = 0.5;
    app.update();
    let scale_mid = {
        let mut q = app
            .world_mut()
            .query_filtered::<&Transform, With<ClockRigRoot>>();
        q.single(app.world()).unwrap().scale.x
    };
    assert!(
        (scale_mid - expected_base * 0.85).abs() < 1e-4,
        "mid-slide scale should be 85% ({}), got {scale_mid}",
        expected_base * 0.85
    );

    // 3. Answer mode (reveal = 1.0) -> 70% of baseline.
    app.world_mut().resource_mut::<LayoutState>().panel_reveal = 1.0;
    app.update();
    let scale_70 = {
        let mut q = app
            .world_mut()
            .query_filtered::<&Transform, With<ClockRigRoot>>();
        q.single(app.world()).unwrap().scale.x
    };
    assert!(
        (scale_70 - expected_base * 0.70).abs() < 1e-4,
        "answer mode at 70% should be {}, got {scale_70}",
        expected_base * 0.70
    );

    // 4. Live config change to 120% & 50% updates answer-mode scale immediately while spinning remains 100%.
    for pct in [50_u16, 120_u16] {
        app.world_mut()
            .resource_mut::<clock_engine::resources::GameConfigResource>()
            .0
            .layout
            .answer_clock_scale_percent = pct;

        app.world_mut().resource_mut::<LayoutState>().panel_reveal = 0.0;
        app.update();
        let s0 = app
            .world_mut()
            .query_filtered::<&Transform, With<ClockRigRoot>>()
            .single(app.world())
            .unwrap()
            .scale
            .x;
        assert!(
            (s0 - expected_base).abs() < 1e-4,
            "spin scale must stay 100% even when answer setting is {pct}%"
        );

        app.world_mut().resource_mut::<LayoutState>().panel_reveal = 1.0;
        app.update();
        let s1 = app
            .world_mut()
            .query_filtered::<&Transform, With<ClockRigRoot>>()
            .single(app.world())
            .unwrap()
            .scale
            .x;
        let want = expected_base * (pct as f32 / 100.0);
        assert!(
            (s1 - want).abs() < 1e-4,
            "answer scale at {pct}% should be {want}, got {s1}"
        );
    }
}

#[test]
fn window_size_auto_saves_on_resize_and_restores_clamped_on_relaunch() {
    use bevy::window::WindowCloseRequested;
    use clock_core::{JsonFileStorage, ProfileManager, SavedWindowSize, StoragePaths};
    use clock_engine::resources::ProfileManagerResource;
    use clock_engine::viewport::primary_window_config_with_saved_size;

    let cfg = fast_test_config();

    // 1. Restoration helper: restores valid saved size, clamps narrow sizes to 4:3, defaults to 1280x720.
    let w_default = primary_window_config_with_saved_size("Clock", &cfg.layout, None);
    assert_eq!(w_default.resolution.width() as u32, 1280);
    assert_eq!(w_default.resolution.height() as u32, 720);

    let w_saved = primary_window_config_with_saved_size(
        "Clock",
        &cfg.layout,
        Some(SavedWindowSize {
            width: 1520,
            height: 900,
        }),
    );
    assert_eq!(w_saved.resolution.width() as u32, 1520);
    assert_eq!(w_saved.resolution.height() as u32, 900);

    let w_clamped = primary_window_config_with_saved_size(
        "Clock",
        &cfg.layout,
        Some(SavedWindowSize {
            width: 700,
            height: 900,
        }),
    );
    assert!(
        w_clamped.resolution.width() / w_clamped.resolution.height() + 1e-3
            >= cfg.layout.min_aspect_ratio
    );

    // 2. Live Bevy auto-save on resize (debounced) + immediate flush on WindowCloseRequested.
    let tmp_dir = std::env::temp_dir().join(format!(
        "clock_game_window_save_test_{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&tmp_dir);

    let storage = JsonFileStorage::new(StoragePaths::from_root(&tmp_dir));
    let mgr = ProfileManager::load_or_init(storage, "en").unwrap();
    assert_eq!(mgr.saved_window_size(), None);

    let mut app = build_headless_app(cfg, "base_sky", 1280, 720);
    app.insert_resource(ProfileManagerResource::new(mgr));
    app.update(); // initializes persistence state

    // Resize window to 1480x880 and advance > 0.35s debounce (each update is 50ms -> 9 updates = 450ms).
    let win_entity = {
        let mut wq = app
            .world_mut()
            .query_filtered::<(Entity, &mut Window), With<PrimaryWindow>>();
        let (e, mut w) = wq.single_mut(app.world_mut()).unwrap();
        w.resolution.set(1480.0, 880.0);
        e
    };
    for _ in 0..9 {
        app.update();
    }

    let reloaded = ProfileManager::load_or_init(
        JsonFileStorage::new(StoragePaths::from_root(&tmp_dir)),
        "en",
    )
    .unwrap();
    assert_eq!(
        reloaded.saved_window_size(),
        Some(SavedWindowSize {
            width: 1480,
            height: 880
        })
    );

    // Resize to 1600x920 and emit WindowCloseRequested immediately (before 0.35s debounce expires).
    {
        let mut wq = app
            .world_mut()
            .query_filtered::<&mut Window, With<PrimaryWindow>>();
        wq.single_mut(app.world_mut())
            .unwrap()
            .resolution
            .set(1600.0, 920.0);
    }
    app.world_mut()
        .write_message(WindowCloseRequested { window: win_entity });
    app.update();

    let reloaded_close = ProfileManager::load_or_init(
        JsonFileStorage::new(StoragePaths::from_root(&tmp_dir)),
        "en",
    )
    .unwrap();
    assert_eq!(
        reloaded_close.saved_window_size(),
        Some(SavedWindowSize {
            width: 1600,
            height: 920
        })
    );

    let _ = std::fs::remove_dir_all(&tmp_dir);
}
