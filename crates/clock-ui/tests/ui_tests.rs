use std::path::PathBuf;
use std::time::Duration;

use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use bevy::window::{PrimaryWindow, WindowResolution};
use clock_core::{
    DEFAULT_AVATARS, GameConfig, GameLoopPhase, JsonFileStorage, LocalizationManager, PlayerAnswer,
    ProfileManager, StoragePaths, TimeFormat,
};
use clock_engine::ClockEnginePlugin;
use clock_engine::game_loop::GameLoopState;
use clock_engine::resources::{
    ActiveDifficulty, GameClockState, LocalizationResource, ProfileManagerResource,
    SubmitAnswerRequest,
};
use clock_ui::ClockUiPlugin;
use clock_ui::answer_panel::AnswerInputState;
use clock_ui::icons::{build_avatar_icon, build_gear_icon, build_moon_icon, build_sun_icon};
use clock_ui::modals::{ActiveModal, UiProfileAction, UiScreenState};
use clock_ui::roller_model::RollerWheel;
use tempfile::TempDir;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates")
        .parent()
        .expect("root")
        .to_path_buf()
}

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

fn build_ui_test_app(tmp: &TempDir) -> App {
    let cfg = fast_config();
    let i18n = LocalizationManager::load_from_dir(workspace_root().join("locales"), "en")
        .expect("locales load");
    let storage = JsonFileStorage::new(StoragePaths::from_root(tmp.path()));
    let profiles = ProfileManager::load_or_init(storage, "en").expect("profile store init");

    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )))
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<Assets<ColorMaterial>>()
        .init_resource::<Assets<Image>>()
        .add_message::<KeyboardInput>()
        .insert_resource(ProfileManagerResource(profiles));

    app.world_mut().spawn((
        Window {
            title: "Sunny Clock".to_string(),
            resolution: WindowResolution::new(1280, 720),
            ..default()
        },
        PrimaryWindow,
    ));

    app.add_plugins((
        ClockEnginePlugin::new(cfg, i18n).with_seed(99),
        ClockUiPlugin,
    ));
    app
}

// ---------------------------------------------------------------------------
// 1. Procedural Icon Generation Tests
// ---------------------------------------------------------------------------

#[test]
fn procedural_sun_moon_and_avatar_icons_produce_valid_rgba_images() {
    let check_icon = |img: &Image, name: &str| {
        assert_eq!(img.width(), 64, "{name} width");
        assert_eq!(img.height(), 64, "{name} height");
        let bytes = img.data.as_ref().expect("image pixel buffer");
        assert_eq!(bytes.len(), 64 * 64 * 4);
        let opaque_pixels = bytes
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|px| px[3] > 200)
            .count();
        assert!(
            opaque_pixels > 400,
            "{name} should have visible opaque artwork (got {opaque_pixels})"
        );
    };

    check_icon(&build_sun_icon(64), "sun");
    check_icon(&build_moon_icon(64), "moon");
    check_icon(&build_gear_icon(64), "gear");
    for &avatar in DEFAULT_AVATARS {
        check_icon(&build_avatar_icon(avatar, 64), avatar);
    }
}

// ---------------------------------------------------------------------------
// 2. Volumetric 3D Roller Kinematics Tests
// ---------------------------------------------------------------------------

#[test]
fn roller_wheel_cyclic_stepping_scroll_and_drag_snap() {
    // 12-hour wheel: [12, 1, 2, ..., 11]
    let hours_12: Vec<u8> = (0..12).map(|i| if i == 0 { 12 } else { i }).collect();
    let mut wheel = RollerWheel::new(hours_12);
    assert_eq!(wheel.value(), 12);

    // Step backward wraps 12 -> 11.
    assert!(wheel.step_by(-1));
    assert_eq!(wheel.value(), 11);

    // Step forward wraps 11 -> 12 -> 1.
    assert!(wheel.step_by(1));
    assert_eq!(wheel.value(), 12);
    assert!(wheel.step_by(1));
    assert_eq!(wheel.value(), 1);

    // Smooth animation converges cleanly to selected_index.
    for _ in 0..40 {
        wheel.tick_animation(0.016);
    }
    assert!((wheel.continuous_pos() - wheel.selected_index() as f32).abs() < 0.01);

    // Trackpad pixel scrolling accumulates fractional deltas and triggers discrete steps cleanly.
    let mut min_wheel = RollerWheel::new((0..60).step_by(5).collect());
    assert_eq!(min_wheel.value(), 0);
    assert_eq!(min_wheel.apply_scroll(12.0, true), 0); // half-step accumulated
    assert_eq!(min_wheel.apply_scroll(16.0, true), 1); // crosses 24px threshold -> +1 step (5)
    assert_eq!(min_wheel.value(), 5);

    // macOS fractional Line scroll deltas (< 0.85) accumulate and step cleanly without being swallowed.
    assert_eq!(min_wheel.apply_scroll(0.20, false), 0);
    assert_eq!(min_wheel.apply_scroll(0.25, false), 1); // 0.45 * 2.5 = 1.125 -> +1 step (10)
    assert_eq!(min_wheel.value(), 10);
    // Reset back to 5 before discrete -2.0 line check.
    assert_eq!(min_wheel.apply_scroll(-1.0, false), -1);
    assert_eq!(min_wheel.value(), 5);

    // Mouse wheel discrete line scroll backward wraps 5 -> 0 -> 55.
    assert_eq!(min_wheel.apply_scroll(-2.0, false), -2);
    assert_eq!(min_wheel.value(), 55);

    // Cursor drag upward increases value and magnetically snaps on release.
    min_wheel.begin_drag();
    assert!(min_wheel.is_dragging());
    min_wheel.drag_delta_y(-84.0); // ~2 steps upward: 55 -> 0 -> 5
    min_wheel.end_drag();
    assert!(!min_wheel.is_dragging());
    assert_eq!(min_wheel.value(), 5);

    // Volumetric 3D cylinder projection: center slot is crisp and un-foreshortened; edges curve away.
    for _ in 0..40 {
        min_wheel.tick_animation(0.016);
    }
    let slots = min_wheel.visible_slots(64.0);
    assert!(slots[2].is_selected);
    assert_eq!(slots[2].value, 5);
    assert!((slots[2].y_offset_px).abs() < 1.0);
    assert!(slots[2].scale_y > 0.98);
    assert!(slots[2].alpha > 0.98);

    // Neighbor slots have symmetric opposite vertical offsets and foreshortened scale/alpha.
    assert_eq!(slots[1].value, 0);
    assert_eq!(slots[3].value, 10);
    assert!(slots[1].y_offset_px < -20.0);
    assert!(slots[3].y_offset_px > 20.0);
    assert!(slots[0].scale_y < slots[1].scale_y);
    assert!(slots[0].alpha < slots[1].alpha);
}

// ---------------------------------------------------------------------------
// 3. Headless Bevy UI Integration: Profiles, Language, and 12h/24h Answer Input
// ---------------------------------------------------------------------------

#[test]
fn profile_creation_editing_language_switching_and_12h_24h_answer_flow() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_ui_test_app(&tmp);
    app.update();

    // 1. Fresh install with 0 profiles automatically opens the Create Profile modal.
    assert_eq!(
        app.world().resource::<UiScreenState>().active_modal,
        ActiveModal::ProfileEditor
    );

    // 2. Create child profile "Алиса" with "owl" avatar -> saves to disk and closes modal.
    {
        let mut screen = app.world_mut().resource_mut::<UiScreenState>();
        screen.editor.name = "Алиса".to_string();
        screen.editor.avatar_id = "owl".to_string();
    }
    app.world_mut()
        .write_message(UiProfileAction::SaveEditorForm);
    app.update();

    assert_eq!(
        app.world().resource::<UiScreenState>().active_modal,
        ActiveModal::None
    );
    let alice_id = {
        let pm = app.world().resource::<ProfileManagerResource>();
        let active = pm.0.active_profile().expect("Alice created and selected");
        assert_eq!(active.name, "Алиса");
        assert_eq!(active.avatar_id, "owl");
        active.id
    };

    // 3. Switch language to Russian via Language screen action -> updates i18n, window title, and profile!
    app.world_mut()
        .write_message(UiProfileAction::SetLanguage("ru".to_string()));
    app.update();
    assert_eq!(
        app.world()
            .resource::<LocalizationResource>()
            .0
            .active_locale(),
        "ru"
    );
    {
        let mut wq = app
            .world_mut()
            .query_filtered::<&Window, With<PrimaryWindow>>();
        assert_eq!(wq.single(app.world()).unwrap().title, "Солнечные часы");
    }

    // 4. Edit Alice's profile name to "Алиса К." and avatar to "panda".
    {
        let mut screen = app.world_mut().resource_mut::<UiScreenState>();
        screen.open_edit_profile(
            alice_id,
            "Алиса К.".to_string(),
            "panda".to_string(),
            Some("ru".to_string()),
        );
    }
    app.world_mut()
        .write_message(UiProfileAction::SaveEditorForm);
    app.update();
    {
        let pm = app.world().resource::<ProfileManagerResource>();
        let active = pm.0.active_profile().unwrap();
        assert_eq!(active.name, "Алиса К.");
        assert_eq!(active.avatar_id, "panda");
    }

    // 5. Advance loop to AwaitingAnswer in Stage 0 (12-hour format, Day/Night switch).
    for _ in 0..20 {
        app.update();
    }
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::AwaitingAnswer
    );

    let cfg = fast_config();
    let target = app.world().resource::<GameClockState>().target;
    let t12 = target.to_12h(&cfg.day_periods);

    // Dial exact matching 12h time + Day/Night on AnswerInputState and submit!
    let answer = {
        let mut input = app.world_mut().resource_mut::<AnswerInputState>();
        assert_eq!(input.time_format, TimeFormat::TwelveHour);
        assert!(!input.show_second_hand);
        input.hour.set_value_snapped(t12.hour);
        input.minute.set_value_snapped(t12.minute);
        input.period = t12.period;
        input.build_answer()
    };
    assert!(matches!(answer, PlayerAnswer::TwelveHour { .. }));

    app.world_mut().write_message(SubmitAnswerRequest(answer));
    app.update();
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::Celebrating
    );

    // Verify stats auto-saved on Alice's profile!
    {
        let pm = app.world().resource::<ProfileManagerResource>();
        assert_eq!(pm.0.active_profile().unwrap().stats.total_correct, 1);
    }

    // 6. Switch to Stage 17 (24-hour format + 5-second second hand) and verify rollers adapt!
    *app.world_mut().resource_mut::<ActiveDifficulty>() = ActiveDifficulty::from_config(&cfg, 17);
    app.update();

    let input = app.world().resource::<AnswerInputState>();
    assert_eq!(input.time_format, TimeFormat::TwentyFourHour);
    assert!(input.show_second_hand);
    assert_eq!(input.hour.len(), 24);
    assert_eq!(input.minute.len(), 60);
    assert_eq!(input.second.len(), 12); // 0, 5, 10, ..., 55
    assert!(matches!(
        input.build_answer(),
        PlayerAnswer::TwentyFourHour {
            second: Some(_),
            ..
        }
    ));

    // 7. Verify persisted profile reloads cleanly from disk with Russian preference & stats intact!
    let reloaded = ProfileManager::load_or_init(
        JsonFileStorage::new(StoragePaths::from_root(tmp.path())),
        "en",
    )
    .unwrap();
    assert_eq!(reloaded.active_profile_id(), Some(alice_id));
    assert_eq!(reloaded.active_profile().unwrap().name, "Алиса К.");
    assert_eq!(reloaded.effective_language(), "ru");
    assert_eq!(reloaded.active_profile().unwrap().stats.total_correct, 1);
}

#[test]
fn settings_answer_clock_scale_updates_runtime_clamps_bounds_and_persists() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_ui_test_app(&tmp);
    app.update();

    // Open the Settings modal so its answer-clock-scale card builds cleanly.
    app.world_mut()
        .resource_mut::<UiScreenState>()
        .open_modal(ActiveModal::Settings);
    app.update();
    assert_eq!(
        app.world().resource::<UiScreenState>().active_modal,
        ActiveModal::Settings
    );

    // Lower than 50% clamps to 50%.
    app.world_mut()
        .write_message(UiProfileAction::SetAnswerClockScale(20));
    app.update();
    assert_eq!(
        app.world()
            .resource::<clock_engine::resources::GameConfigResource>()
            .0
            .layout
            .answer_clock_scale_percent,
        50
    );

    // Higher than 120% clamps to 120%.
    app.world_mut()
        .write_message(UiProfileAction::SetAnswerClockScale(180));
    app.update();
    assert_eq!(
        app.world()
            .resource::<clock_engine::resources::GameConfigResource>()
            .0
            .layout
            .answer_clock_scale_percent,
        120
    );

    // Valid intermediate value (75%) updates runtime config and auto-saves to disk.
    app.world_mut()
        .write_message(UiProfileAction::SetAnswerClockScale(75));
    app.update();
    assert_eq!(
        app.world()
            .resource::<clock_engine::resources::GameConfigResource>()
            .0
            .layout
            .answer_clock_scale_percent,
        75
    );

    let reloaded = ProfileManager::load_or_init(
        JsonFileStorage::new(StoragePaths::from_root(tmp.path())),
        "en",
    )
    .unwrap();
    assert_eq!(reloaded.answer_clock_scale_percent(), 75);
}
