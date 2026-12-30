use std::path::PathBuf;
use std::time::Duration;

use bevy::camera::NormalizedRenderTarget;
use bevy::input::keyboard::KeyboardInput;
use bevy::picking::{
    backend::HitData,
    events::Pointer,
    pointer::{Location, PointerId},
};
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
use clock_ui::icons::{
    build_avatar_icon, build_fullscreen_enter_icon, build_fullscreen_exit_icon, build_gear_icon,
    build_moon_icon, build_sun_icon,
};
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

fn find(world: &mut World, name: &str) -> Option<Entity> {
    world
        .query::<(Entity, &Name)>()
        .iter(world)
        .find(|(_, n)| n.as_str() == name)
        .map(|(e, _)| e)
}
fn click(world: &mut World, name: &str) {
    let entity = find(world, name).unwrap_or_else(|| panic!("missing {name}"));
    world.trigger(PointerClick {
        entity,
        pointer: Pointer::new(
            PointerId::Mouse,
            Location {
                target: NormalizedRenderTarget::None {
                    width: 1280,
                    height: 720,
                },
                position: Vec2::ZERO,
            },
        ),
        button: PointerButton::Primary,
        hit: HitData::new(Entity::PLACEHOLDER, 0., None, None),
        duration: Duration::from_millis(50),
        count: 1,
    });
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
    cfg
}

fn build_ui_test_app(tmp: &TempDir) -> App {
    let cfg = fast_config();
    let i18n = LocalizationManager::load_from_dir(
        workspace_root().join("locales"),
        clock_core::DEFAULT_LANGUAGE,
    )
    .expect("locales load");
    let storage = JsonFileStorage::new(StoragePaths::from_root(tmp.path()));
    let profiles =
        ProfileManager::load_or_init(storage, &cfg.default_language).expect("profile store init");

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
        .insert_resource(ProfileManagerResource::new(profiles));

    app.world_mut().spawn((
        Window {
            title: i18n.tr("app-title"),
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
    let fs_enter = build_fullscreen_enter_icon(64);
    let fs_exit = build_fullscreen_exit_icon(64);
    check_icon(&fs_enter, "fullscreen_enter");
    check_icon(&fs_exit, "fullscreen_exit");
    assert_ne!(
        fs_enter.data, fs_exit.data,
        "enter and exit fullscreen icons must depict distinct actions"
    );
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

#[test]
fn roller_wheel_flick_inertia_coasts_decelerates_and_snaps_cleanly() {
    let minutes: Vec<u8> = (0..60).collect();
    let mut wheel = RollerWheel::new(minutes);
    assert_eq!(wheel.value(), 0);

    // 1. Brisk upward flick across 3 frames (~14 steps/sec) -> coasts several slots,
    //    decelerates monotonically, reports slot crossings, and settles cleanly on a whole index.
    wheel.begin_drag();
    for _ in 0..3 {
        wheel.drag_delta_y_with_dt(-10.0, 0.016);
    }
    let val_at_release = wheel.value();
    wheel.end_drag();
    assert!(
        wheel.is_coasting(),
        "brisk flick should enter inertial coasting (vel={})",
        wheel.velocity()
    );
    let initial_speed = wheel.velocity().abs();
    assert!(initial_speed > 5.0);

    let mut prev_speed = initial_speed;
    let mut coast_ticks = 0usize;
    for _ in 0..90 {
        if wheel.tick_animation(0.016) {
            coast_ticks += 1;
        }
        let speed = wheel.velocity().abs();
        assert!(
            speed <= prev_speed + 1e-4,
            "inertia must decelerate monotonically ({speed} > {prev_speed})"
        );
        prev_speed = speed;
    }
    assert!(
        !wheel.is_coasting(),
        "inertia should settle within ~1.4 seconds"
    );
    assert!(
        coast_ticks >= 2,
        "brisk flick should coast across multiple digits, got {coast_ticks} ticks"
    );
    assert!(
        wheel.value() > val_at_release + 1,
        "flick should advance beyond release value {val_at_release}, landed on {}",
        wheel.value()
    );
    assert!(
        (wheel.continuous_pos() - wheel.selected_index() as f32).abs() < 0.01,
        "settled roller must snap cleanly to exact slot"
    );

    // 2. Holding finger still briefly before lifting cancels fling inertia (no accidental overshoot).
    wheel.set_value_snapped(20);
    wheel.begin_drag();
    wheel.drag_delta_y_with_dt(-16.0, 0.016);
    wheel.drag_delta_y_with_dt(-16.0, 0.016);
    for _ in 0..10 {
        wheel.tick_animation(0.016); // finger held still for 160ms
    }
    wheel.end_drag();
    assert!(
        !wheel.is_coasting(),
        "pausing before release should cancel inertia (vel={})",
        wheel.velocity()
    );

    // 3. Catching a spinning drum with begin_drag stops coasting immediately.
    wheel.set_value_snapped(30);
    wheel.begin_drag();
    for _ in 0..3 {
        wheel.drag_delta_y_with_dt(14.0, 0.016); // downward flick
    }
    wheel.end_drag();
    assert!(wheel.is_coasting() && wheel.velocity() < 0.0);
    wheel.tick_animation(0.016);
    wheel.begin_drag();
    assert_eq!(wheel.velocity(), 0.0);
    assert!(!wheel.is_coasting());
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

    let world = app.world_mut();
    assert_eq!(
        world.resource::<LocalizationResource>().0.active_locale(),
        "en"
    );
    let mut labels = world.query::<&Text>();
    assert!(labels.iter(world).any(|label| label.0 == "Alice"));
    assert!(!labels.iter(world).any(|label| label.0 == "Алиса"));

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
        assert_eq!(input.period, None);
        assert!(input.build_answer().is_none());
        input.hour.set_value_snapped(t12.hour);
        input.minute.set_value_snapped(t12.minute);
        input.period = Some(t12.period);
        input.build_answer().unwrap()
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
    assert_eq!(input.period, None);
    assert!(input.show_second_hand);
    assert_eq!(input.hour.len(), 24);
    assert_eq!(input.minute.len(), 60);
    assert_eq!(input.second.len(), 12); // 0, 5, 10, ..., 55
    assert!(matches!(
        input.build_answer(),
        Some(PlayerAnswer::TwentyFourHour {
            second: Some(_),
            ..
        })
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
fn settings_tabs_group_cards_and_restore_the_page_on_back() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_ui_test_app(&tmp);
    app.update();
    app.world_mut()
        .resource_mut::<UiScreenState>()
        .open_modal(ActiveModal::Settings);
    app.update();

    assert!(find(app.world_mut(), "SettingsGraphicsTab").is_some());
    let cards = |world: &mut World| {
        let area = find(world, "ModalScrollArea").unwrap();
        world
            .get::<Children>(area)
            .unwrap()
            .iter()
            .collect::<Vec<_>>()
    };
    let general = [
        "profile-language-label",
        "profile-title",
        "profile-stats-title",
    ];
    assert_eq!(
        cards(app.world_mut()),
        general.map(|name| find(app.world_mut(), name).unwrap())
    );
    assert!(find(app.world_mut(), "HintsSwitch").is_none());
    for (name, modal) in general.into_iter().zip([
        ActiveModal::Language,
        ActiveModal::Profiles,
        ActiveModal::Stats,
    ]) {
        click(app.world_mut(), name);
        app.update();
        assert_eq!(app.world().resource::<UiScreenState>().active_modal, modal);
        click(app.world_mut(), "ModalBackButton");
        app.update();
        assert!(find(app.world_mut(), "profile-title").is_some());
    }

    click(app.world_mut(), "SettingsInterfaceTab");
    app.update();
    let interface = cards(app.world_mut());
    assert_eq!(interface.len(), 6);
    assert_eq!(
        Some(interface[0]),
        find(app.world_mut(), "scene-select-title")
    );
    assert_eq!(Some(interface[1]), find(app.world_mut(), "HintsSwitch"));
    assert_eq!(
        Some(interface[2]),
        find(app.world_mut(), "RollerSteppersSwitch")
    );
    assert!(find(app.world_mut(), "profile-title").is_none());
    click(app.world_mut(), "scene-select-title");
    app.update();
    click(app.world_mut(), "ModalBackButton");
    app.update();
    assert!(find(app.world_mut(), "HintsSwitch").is_some());

    click(app.world_mut(), "ModalBackButton");
    app.update();
    // The HUD avatar opens Profiles directly, without a Settings page underneath.
    app.world_mut()
        .resource_mut::<UiScreenState>()
        .open_modal(ActiveModal::Profiles);
    app.update();
    click(app.world_mut(), "ModalBackButton");
    app.update();
    assert_eq!(
        app.world().resource::<UiScreenState>().active_modal,
        ActiveModal::None
    );
}

#[test]
fn settings_answer_clock_scale_updates_runtime_clamps_bounds_and_persists() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_ui_test_app(&tmp);
    app.update();

    app.world_mut()
        .resource_mut::<UiScreenState>()
        .open_modal(ActiveModal::Settings);
    app.update();
    click(app.world_mut(), "SettingsInterfaceTab");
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

#[test]
fn settings_answer_panel_width_snaps_updates_runtime_and_persists() {
    use clock_engine::resources::GameConfigResource;
    let tmp = TempDir::new().unwrap();
    let mut app = build_ui_test_app(&tmp);
    app.update();
    app.world_mut()
        .resource_mut::<UiScreenState>()
        .open_modal(ActiveModal::Settings);
    app.update();
    click(app.world_mut(), "SettingsInterfaceTab");
    app.update();
    for (requested, expected) in [(5, 20), (95, 50), (33, 35)] {
        app.world_mut()
            .write_message(UiProfileAction::SetAnswerPanelWidth(requested));
        app.update();
        assert_eq!(
            app.world()
                .resource::<GameConfigResource>()
                .0
                .layout
                .answer_panel_width_percent,
            expected
        );
        let saved = ProfileManager::load_or_init(
            JsonFileStorage::new(StoragePaths::from_root(tmp.path())),
            "en",
        )
        .unwrap();
        assert_eq!(saved.answer_panel_width_percent(), expected);
    }
}

#[test]
fn panel_metrics_fit_all_supported_sizes_and_formats() {
    use clock_engine::viewport::compute_responsive_ui_scale;
    use clock_ui::panel_metrics::AnswerPanelMetrics;
    for (w, h, dpi) in [
        (800., 600., 1.),
        (1024., 768., 1.),
        (1280., 720., 1.),
        (1280., 800., 1.),
        (1920., 1080., 1.),
        (1440., 810., 2.),
        (2560., 1080., 1.),
        (3440., 1440., 1.),
    ] {
        let scale = compute_responsive_ui_scale(w, h);
        for width in (20..=50).step_by(5) {
            let panel_w = w * dpi * width as f32 / 100. / (scale * dpi);
            let panel_h = h * dpi / (scale * dpi);
            for seconds in [true, false] {
                for twelve in [true, false] {
                    let m = AnswerPanelMetrics::compute(panel_w, panel_h, seconds, twelve);
                    let n = if seconds { 3. } else { 2. };
                    let used = n * m.column_width + (n - 1.) * (m.colon_width + 2. * m.column_gap);
                    assert!(used <= m.content_width + 0.001 && m.content_width <= 540.);
                    assert!(used + 2. * m.padding + m.border <= panel_w + 0.001);
                    assert!(
                        m.required_height() <= panel_h + 0.001,
                        "{w} x {h}, {width}%: {m:?}"
                    );
                    assert!(m.column_width >= m.column_min && m.column_width <= m.column_max);
                    assert!(m.column_min >= 48. && m.step_height >= 40.);
                    assert!(m.drum_height >= 110. && m.digits >= 24.);
                    assert!(
                        m.period_height >= 44. && m.settings_size >= 40. && m.submit_height >= 52.
                    );
                    for font in [
                        m.heading_font,
                        m.settings_font,
                        m.label_font,
                        m.digits,
                        m.step_font,
                        m.colon_font,
                        m.period_font,
                        m.banner_font,
                        m.submit_font,
                    ] {
                        assert!(font >= 13.);
                        assert_eq!(font.fract(), 0.);
                    }
                    let mut wheel = RollerWheel::new((0..60).collect());
                    wheel.set_pixels_per_step(42. * m.drum_radius / 64.);
                    wheel.begin_drag();
                    wheel.drag_delta_y(-42. * m.drum_radius / 64.);
                    wheel.end_drag();
                    assert_eq!(wheel.value(), 1);
                }
            }
        }
    }
}

#[test]
fn standard_panel_retains_original_geometry() {
    use clock_ui::panel_metrics::{AnswerPanelMetrics, PanelMode};
    let m = AnswerPanelMetrics::compute(512., 720., true, true);
    assert_eq!(m.mode, PanelMode::Regular);
    assert_eq!(
        (
            m.padding,
            m.border,
            m.row_gap,
            m.heading_font,
            m.gear,
            m.settings_font
        ),
        (24., 4., 14., 32., 24., 15.)
    );
    assert_eq!(
        (
            m.column_min,
            m.column_max,
            m.column_gap,
            m.label_font,
            m.step_height
        ),
        (104., 146., 8., 24., 46.)
    );
    assert_eq!(
        (
            m.drum_height,
            m.drum_radius,
            m.band_height,
            m.digits,
            m.colon_font,
            m.colon_margin
        ),
        (166., 64., 54., 40., 38., 32.)
    );
    assert_eq!(
        (
            m.period_icon,
            m.period_font,
            m.banner_min,
            m.banner_font,
            m.submit_height,
            m.submit_font
        ),
        (32., 18., 64., 22., 68., 28.)
    );
}

#[test]
fn hints_switch_persists_and_taps_reveal_only_one_hand_until_the_next_question() {
    use clock_core::GameTime;
    use clock_engine::resources::GameConfigResource;

    fn label(world: &mut World, name: &str) -> String {
        let root = find(world, name).unwrap();
        world
            .get::<Children>(root)
            .unwrap()
            .iter()
            .find_map(|e| world.get::<Text>(e))
            .unwrap()
            .0
            .clone()
    }

    let tmp = TempDir::new().unwrap();
    let mut app = build_ui_test_app(&tmp);
    app.update();
    let world = app.world_mut();
    let cfg = world.resource::<GameConfigResource>().0.clone();
    world.insert_resource(ActiveDifficulty::from_config(&cfg, 18));
    world.insert_resource(GameClockState::from_time(
        GameTime::new(22, 7, 43).unwrap(),
        &cfg,
    ));
    world.resource_mut::<GameLoopState>().phase = GameLoopPhase::AwaitingAnswer;
    world
        .resource_mut::<UiScreenState>()
        .open_modal(ActiveModal::Settings);
    app.update();
    click(app.world_mut(), "SettingsInterfaceTab");
    app.update();
    assert!(find(app.world_mut(), "HourHint").is_none());
    click(app.world_mut(), "HintsSwitch");
    app.update();
    assert!(app.world().resource::<GameConfigResource>().0.hints_enabled);
    let reload = || {
        ProfileManager::load_or_init(
            JsonFileStorage::new(StoragePaths::from_root(tmp.path())),
            "en",
        )
        .unwrap()
        .hints_enabled()
    };
    assert_eq!(reload(), Some(true));

    // An open dialog blocks taps, including taps outside the card.
    click(app.world_mut(), "HourHint");
    app.update();
    assert_eq!(label(app.world_mut(), "HourHint"), "?");
    app.world_mut().resource_mut::<UiScreenState>().close();
    app.update();
    click(app.world_mut(), "MinuteHint");
    app.update();
    assert_eq!(label(app.world_mut(), "HourHint"), "?");
    assert_eq!(label(app.world_mut(), "MinuteHint"), "07");
    assert_eq!(label(app.world_mut(), "SecondHint"), "?");
    click(app.world_mut(), "HourHint");
    click(app.world_mut(), "SecondHint");
    app.world_mut()
        .write_message(UiProfileAction::SetAnswerPanelWidth(20));
    for _ in 0..18 {
        app.update();
    }
    for (name, number) in [
        ("HourHint", "22"),
        ("MinuteHint", "07"),
        ("SecondHint", "43"),
    ] {
        assert_eq!(label(app.world_mut(), name), number);
    }
    assert_eq!(
        app.world().resource::<GameLoopState>().phase,
        GameLoopPhase::AwaitingAnswer
    );
    // The next question must clear all the numbers even if it repeats the same target.
    app.world_mut().resource_mut::<GameLoopState>().round_number += 1;
    app.update();
    for name in ["HourHint", "MinuteHint", "SecondHint"] {
        assert_eq!(label(app.world_mut(), name), "?");
    }
    app.world_mut().resource_mut::<GameLoopState>().phase = GameLoopPhase::PanelSlidingOut;
    app.update();
    assert!(find(app.world_mut(), "MinuteHint").is_none());
    app.world_mut()
        .write_message(UiProfileAction::SetHintsEnabled(false));
    app.update();
    assert!(!app.world().resource::<GameConfigResource>().0.hints_enabled);
    assert_eq!(reload(), Some(false));
}

#[test]
fn roller_steppers_have_minus_on_top_plus_on_bottom_and_hide_expands_drum_digits() {
    use clock_engine::resources::GameConfigResource;
    use clock_ui::answer_panel::AnswerInputState;
    use clock_ui::panel_metrics::AnswerPanelMetrics;
    use clock_ui::roller_model::RollerWheel;

    fn child_text(world: &mut World, name: &str) -> String {
        let root = find(world, name).unwrap();
        world
            .get::<Children>(root)
            .unwrap()
            .iter()
            .find_map(|e| world.get::<Text>(e))
            .unwrap()
            .0
            .clone()
    }

    let tmp = TempDir::new().unwrap();
    let mut app = build_ui_test_app(&tmp);
    app.update();
    app.world_mut().resource_mut::<GameLoopState>().phase = GameLoopPhase::AwaitingAnswer;
    app.update();

    // 1. Verify top stepper is "−" (decrements) and bottom stepper is "+" (increments)
    //    matching the drum order where smaller values sit above and larger values sit below.
    let col = find(app.world_mut(), "RollerColumn_Hour").unwrap();
    let dec = find(app.world_mut(), "RollerStepDec_Hour").unwrap();
    let drum = find(app.world_mut(), "RollerDrum_Hour").unwrap();
    let inc = find(app.world_mut(), "RollerStepInc_Hour").unwrap();
    let col_children: Vec<Entity> = app.world().get::<Children>(col).unwrap().iter().collect();
    let pos = |e: Entity| col_children.iter().position(|&c| c == e).unwrap();
    assert!(pos(dec) < pos(drum) && pos(drum) < pos(inc));
    assert_eq!(child_text(app.world_mut(), "RollerStepDec_Hour"), "−");
    assert_eq!(child_text(app.world_mut(), "RollerStepInc_Hour"), "+");

    // In 12h mode starting at 12: top "−" goes to 11, bottom "+" returns to 12 then 1.
    assert_eq!(app.world().resource::<AnswerInputState>().hour.value(), 12);
    click(app.world_mut(), "RollerStepDec_Hour");
    app.update();
    assert_eq!(app.world().resource::<AnswerInputState>().hour.value(), 11);
    click(app.world_mut(), "RollerStepInc_Hour");
    app.update();
    assert_eq!(app.world().resource::<AnswerInputState>().hour.value(), 12);
    click(app.world_mut(), "RollerStepInc_Hour");
    app.update();
    assert_eq!(app.world().resource::<AnswerInputState>().hour.value(), 1);

    let before_metrics = *app.world().resource::<AnswerPanelMetrics>();
    assert!(before_metrics.show_steppers);

    // 2. Toggle RollerSteppersSwitch off in Settings -> Interface.
    app.world_mut()
        .resource_mut::<UiScreenState>()
        .open_modal(ActiveModal::Settings);
    app.update();
    click(app.world_mut(), "SettingsInterfaceTab");
    app.update();
    click(app.world_mut(), "RollerSteppersSwitch");
    app.update();

    assert!(
        !app.world()
            .resource::<GameConfigResource>()
            .0
            .roller_steppers_enabled
    );
    let after_metrics = *app.world().resource::<AnswerPanelMetrics>();
    assert!(!after_metrics.show_steppers);
    assert!(after_metrics.drum_height > before_metrics.drum_height + 70.);
    assert!(after_metrics.drum_radius > before_metrics.drum_radius + 20.);
    assert!(
        (after_metrics.column_height() - before_metrics.column_height()).abs() < 0.01,
        "hiding steppers should reclaim exact column height without shifting colons"
    );
    assert_eq!(app.world().get::<Node>(dec).unwrap().display, Display::None);
    assert_eq!(app.world().get::<Node>(inc).unwrap().display, Display::None);

    // Expanded drum should display 5 clearly visible numbers (-2..=2) vs 3 in compact mode.
    let wheel = RollerWheel::new((0..60).collect());
    let compact_visible = wheel
        .visible_slots_extended(before_metrics.drum_radius, false)
        .iter()
        .filter(|s| s.alpha > 0.25)
        .count();
    let expanded_visible = wheel
        .visible_slots_extended(after_metrics.drum_radius, true)
        .iter()
        .filter(|s| s.alpha > 0.25)
        .count();
    assert_eq!(compact_visible, 3);
    assert_eq!(expanded_visible, 5);

    // Persisted in ProfileManager storage.
    let saved = ProfileManager::load_or_init(
        JsonFileStorage::new(StoragePaths::from_root(tmp.path())),
        "en",
    )
    .unwrap();
    assert_eq!(saved.roller_steppers_enabled(), Some(false));
}

#[test]
fn profile_modal_stage_buttons_adjust_player_level_and_sync_runtime() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_ui_test_app(&tmp);
    app.update();

    let active_id = {
        let mut pm = app.world_mut().resource_mut::<ProfileManagerResource>();
        if let Some(id) = pm.0.active_profile_id() {
            id
        } else {
            pm.0.create_profile("Mia", "fox").unwrap().id
        }
    };
    assert_eq!(app.world().resource::<ActiveDifficulty>().stage_index, 0);

    app.world_mut()
        .resource_mut::<UiScreenState>()
        .open_modal(ActiveModal::Profiles);
    app.update();

    let inc_name = format!("ProfileStageInc_{active_id}");
    let dec_name = format!("ProfileStageDec_{active_id}");
    assert!(find(app.world_mut(), &inc_name).is_some());
    assert!(find(app.world_mut(), &dec_name).is_some());

    // Clicking "+" twice promotes the active player to stage 2 (displayed as 3/20).
    click(app.world_mut(), &inc_name);
    app.update();
    click(app.world_mut(), &inc_name);
    app.update();
    assert_eq!(app.world().resource::<ActiveDifficulty>().stage_index, 2);

    let lock = format!("ProfileStageLock_{active_id}");
    click(app.world_mut(), &lock);
    app.update();
    for button in [&inc_name, &dec_name] {
        click(app.world_mut(), button);
        app.update();
        assert_eq!(app.world().resource::<ActiveDifficulty>().stage_index, 2);
    }
    let saved = ProfileManager::load_or_init(
        JsonFileStorage::new(StoragePaths::from_root(tmp.path())),
        "en",
    )
    .unwrap();
    assert!(saved.active_profile().unwrap().stage_locked);
    click(app.world_mut(), &lock);
    app.update();

    // Clicking "−" once brings them back to stage 1 (displayed as 2/20).
    click(app.world_mut(), &dec_name);
    app.update();
    assert_eq!(app.world().resource::<ActiveDifficulty>().stage_index, 1);

    // Reload from disk to confirm persistence.
    let saved = ProfileManager::load_or_init(
        JsonFileStorage::new(StoragePaths::from_root(tmp.path())),
        "en",
    )
    .unwrap();
    assert_eq!(
        saved
            .profiles()
            .iter()
            .find(|p| p.id == active_id)
            .unwrap()
            .difficulty
            .current_stage,
        1
    );
}

#[test]
fn web_graphics_tab_selects_one_resolution_and_shares_it_between_profiles() {
    use clock_core::RenderResolution::*;
    use clock_ui::modals::{SettingsTab, WebResolution};
    use clock_ui::style::palette;
    let tmp = TempDir::new().unwrap();
    let mut app = build_ui_test_app(&tmp);
    app.init_resource::<WebResolution>();
    app.update();
    app.world_mut()
        .resource_mut::<UiScreenState>()
        .open_modal(ActiveModal::Settings);
    app.update();
    click(app.world_mut(), "SettingsGraphicsTab");
    app.update();
    assert!(find(app.world_mut(), "HintsSwitch").is_none());
    assert!(find(app.world_mut(), "FpsCounterSwitch").is_some());
    click(app.world_mut(), "FpsCounterSwitch");
    app.update();
    let choices = [
        ("settings-resolution-high", High),
        ("settings-resolution-medium", Medium),
        ("settings-resolution-low", Low),
        ("settings-resolution-minimum", Minimum),
        ("settings-resolution-maximum", Maximum),
    ];
    for (key, value) in choices {
        click(app.world_mut(), key);
        app.update();
        let world = app.world_mut();
        assert_eq!(world.resource::<WebResolution>().0, value);
        assert_eq!(
            world.resource::<UiScreenState>().settings_tab,
            Some(SettingsTab::Graphics)
        );
        for (name, option) in choices {
            let id = find(world, name).unwrap();
            assert_eq!(
                world.get::<BackgroundColor>(id).unwrap().0 == palette::PRIMARY_BTN,
                option == value
            );
        }
        let saved = ProfileManager::load_or_init(
            JsonFileStorage::new(StoragePaths::from_root(tmp.path())),
            "en",
        )
        .unwrap();
        assert_eq!(saved.render_resolution(), value);
        assert_eq!(saved.fps_counter_enabled(), Some(true));
    }
    click(app.world_mut(), "settings-resolution-medium");
    app.update();
    let mut pm = app.world_mut().resource_mut::<ProfileManagerResource>();
    pm.0.create_profile("Sam", "fox").unwrap();
    assert_eq!(pm.0.render_resolution(), Medium);
    click(app.world_mut(), "SettingsGeneralTab");
    app.update();
    assert!(find(app.world_mut(), "ResolutionCard").is_none());
}

#[test]
fn graphics_tab_toggles_top_right_fps_counter_and_persists() {
    let tmp = TempDir::new().unwrap();
    let mut app = build_ui_test_app(&tmp);
    app.update();

    {
        let mut pm = app.world_mut().resource_mut::<ProfileManagerResource>();
        if pm.0.active_profile_id().is_none() {
            pm.0.create_profile("Mia", "fox").unwrap();
        }
    }
    app.world_mut()
        .resource_mut::<UiScreenState>()
        .open_modal(ActiveModal::Settings);
    app.update();

    let badge_entity = find(app.world_mut(), "HudFpsBadge").expect("HudFpsBadge should exist");
    let text_entity = find(app.world_mut(), "HudFpsText").expect("HudFpsText should exist");
    assert_eq!(
        app.world().get::<Node>(badge_entity).unwrap().display,
        Display::None,
        "FPS badge should be hidden by default"
    );

    assert!(find(app.world_mut(), "SettingsGraphicsTab").is_some());
    click(app.world_mut(), "SettingsGraphicsTab");
    app.update();
    assert!(
        find(app.world_mut(), "FpsCounterSwitch").is_some(),
        "FpsCounterSwitch should live in the Graphics tab"
    );

    assert!(find(app.world_mut(), "ResolutionCard").is_none());
    click(app.world_mut(), "FpsCounterSwitch");
    // ManualDuration is 50 ms per update: 2 updates reach the 100 ms averaging window -> 20 FPS.
    app.update();
    app.update();
    app.update();

    let badge_node = app.world().get::<Node>(badge_entity).unwrap();
    assert_eq!(badge_node.display, Display::Flex);
    assert!(
        matches!(badge_node.right, Val::Px(r) if r > 0.0)
            && matches!(badge_node.top, Val::Px(t) if t > 0.0),
        "FPS badge must be anchored at top-right: right={:?}, top={:?}",
        badge_node.right,
        badge_node.top
    );
    assert_eq!(
        app.world().get::<Text>(text_entity).unwrap().0,
        "20 FPS",
        "100 ms average over 50 ms frames should report 20 FPS"
    );

    // Persisted on disk across reload.
    let saved = ProfileManager::load_or_init(
        JsonFileStorage::new(StoragePaths::from_root(tmp.path())),
        "en",
    )
    .unwrap();
    assert_eq!(saved.fps_counter_enabled(), Some(true));

    // Toggling OFF hides the badge and resets text.
    click(app.world_mut(), "FpsCounterSwitch");
    app.update();
    app.update();
    assert_eq!(
        app.world().get::<Node>(badge_entity).unwrap().display,
        Display::None
    );
    assert_eq!(app.world().get::<Text>(text_entity).unwrap().0, "-- FPS");
}

#[test]
fn spin_duration_clamps_and_survives_reload() {
    use clock_engine::resources::GameConfigResource;
    let tmp = TempDir::new().unwrap();
    let mut app = build_ui_test_app(&tmp);
    app.update();
    for (requested, expected) in [(2, 4), (12, 10), (7, 7)] {
        app.world_mut()
            .write_message(UiProfileAction::SetSpinDuration(requested));
        app.update();
        assert_eq!(
            app.world()
                .resource::<GameConfigResource>()
                .0
                .game_loop
                .spin_duration_seconds,
            f32::from(expected)
        );
        let saved = ProfileManager::load_or_init(
            JsonFileStorage::new(StoragePaths::from_root(tmp.path())),
            "en",
        )
        .unwrap();
        assert_eq!(saved.spin_duration_seconds(), Some(expected));
    }
}
