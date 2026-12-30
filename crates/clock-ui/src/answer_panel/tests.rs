use super::*;
use bevy::camera::RenderTargetInfo;
use bevy::time::TimeUpdateStrategy;
use bevy::ui::{UiGlobalTransform, UiSystems};
use bevy::window::{PrimaryWindow, WindowResolution};
use clock_core::{GameConfig, GameTime, LocalizationManager, SceneId};
use clock_engine::viewport::UiOverlayCamera;
use clock_engine::{
    curtain::CurtainState,
    game_loop::GameLoopPlugin,
    resources::{AnswerEvaluatedMessage, GameClockState, SpawnSceneMessage, SwitchSceneRequest},
    scene_plugin::{ActiveScene, SceneRegistryResource},
    viewport::ViewportLayoutPlugin,
};
use std::time::Duration;

fn layout_app() -> App {
    let mut app = App::new();
    let localization = LocalizationManager::load_from_dir(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../locales"),
        "de",
    )
    .unwrap();
    app.add_plugins(MinimalPlugins)
        .add_plugins((
            bevy::asset::AssetPlugin::default(),
            TransformPlugin,
            bevy::input::InputPlugin,
            bevy::window::WindowPlugin {
                primary_window: None,
                ..default()
            },
            bevy::image::ImagePlugin::default(),
            bevy::image::TextureAtlasPlugin,
            bevy::text::TextPlugin,
            bevy::picking::PickingPlugin,
            bevy::picking::InteractionPlugin,
            bevy::ui::UiPlugin,
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            250,
        )));
    let mut cfg = GameConfig::default();
    cfg.layout.answer_panel_width_percent = 20;
    app.world_mut().spawn((
        Window {
            resolution: WindowResolution::new(800, 600),
            ..default()
        },
        PrimaryWindow,
    ));
    // Exercise the production panel and viewport systems without building 3D meshes.
    app.insert_resource(GameLoopState::new(&cfg, Some(1)))
        .insert_resource(GameClockState::from_time(
            GameTime::new(10, 58, 45).unwrap(),
            &cfg,
        ))
        .insert_resource(ActiveDifficulty::from_config(&cfg, 0))
        .insert_resource(LayoutState::initial(&cfg.layout))
        .insert_resource(GameConfigResource(cfg))
        .insert_resource(LocalizationResource(localization))
        .insert_resource(ActiveScene::new(SceneId::new("test")))
        .init_resource::<ClockTheme>()
        .init_resource::<SceneRegistryResource>()
        .init_resource::<CurtainState>()
        .add_message::<AudioCueMessage>()
        .add_message::<SubmitAnswerRequest>()
        .add_message::<AnswerEvaluatedMessage>()
        .add_message::<SpawnSceneMessage>()
        .add_message::<SwitchSceneRequest>()
        .add_plugins((ViewportLayoutPlugin, GameLoopPlugin, crate::ClockUiPlugin));
    // Only the GPU's render target is simulated. Taffy and text shaping run as in-game.
    app.add_systems(
        PostUpdate,
        (|windows: Query<&Window, With<PrimaryWindow>>,
          mut cams: Query<&mut Camera, With<UiOverlayCamera>>| {
            let res = &windows.single().unwrap().resolution;
            cams.single_mut().unwrap().computed.target_info = Some(RenderTargetInfo {
                physical_size: res.physical_size(),
                scale_factor: res.scale_factor(),
            });
        })
        .before(UiSystems::Prepare),
    );
    app.world_mut().resource_mut::<LayoutState>().panel_reveal = 1.;
    app.world_mut().resource_mut::<GameLoopState>().phase = GameLoopPhase::AwaitingAnswer;
    app.finish();
    app.cleanup();
    app
}

fn click(world: &mut World, entity: Entity) {
    use bevy::picking::{
        backend::HitData,
        pointer::{Location, PointerId},
    };
    use bevy::window::WindowRef;

    let window = world
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .single(world)
        .unwrap();
    let location = Location {
        target: bevy::camera::NormalizedRenderTarget::Window(
            WindowRef::Primary.normalize(Some(window)).unwrap(),
        ),
        position: Vec2::ZERO,
    };
    world.trigger(PointerClick {
        entity,
        pointer: Pointer::new(PointerId::Mouse, location),
        button: PointerButton::Primary,
        hit: HitData::new(window, 0., None, None),
        duration: Duration::from_millis(30),
        count: 1,
    });
}

#[test]
fn russian_roller_headers_match_every_revealed_hint() {
    let mut app = layout_app();
    let world = app.world_mut();
    world
        .resource_mut::<LocalizationResource>()
        .0
        .set_locale("ru")
        .unwrap();
    world.resource_mut::<GameConfigResource>().0.hints_enabled = true;
    let cfg = &world.resource::<GameConfigResource>().0;
    let stage = ActiveDifficulty::from_config(cfg, 18);
    // The hour and second hands are close together, the minute hand is isolated.
    let clock = GameClockState::from_time(GameTime::new(13, 46, 12).unwrap(), cfg);
    world.insert_resource(stage);
    world.insert_resource(clock);
    world.resource_mut::<GameLoopState>().phase = GameLoopPhase::AwaitingAnswer;
    app.update();

    let world = app.world_mut();
    let hints = [
        (RollerKind::Hour, "HourHint", "13", "час"),
        (RollerKind::Minute, "MinuteHint", "46", "мин"),
        (RollerKind::Second, "SecondHint", "12", "сек"),
    ]
    .map(|(kind, name, number, unit)| {
        let root = world
            .query::<(Entity, &Name)>()
            .iter(world)
            .find(|(_, n)| n.as_str() == name)
            .unwrap()
            .0;
        click(world, root);
        (kind, root, number, unit)
    });
    app.update();
    let world = app.world_mut();
    for (kind, root, number, unit) in hints {
        let visible: Vec<_> = world
            .get::<Children>(root)
            .unwrap()
            .iter()
            .filter(|&id| world.get::<ComputedNode>(id).unwrap().size().min_element() > 0.)
            .filter_map(|id| world.get::<Text>(id).map(|t| t.0.as_str()))
            .collect();
        assert_eq!(visible, [number, unit]);
        let (_, header) = world
            .query::<(&RollerHeaderText, &Text)>()
            .iter(world)
            .find(|(header, _)| header.0 == kind)
            .unwrap();
        assert_eq!(header.0, unit);
    }
}

#[test]
fn missing_period_prompts_without_submitting_and_resets_each_round() {
    let mut app = layout_app();
    app.world_mut().resource_mut::<GameLoopState>().phase = GameLoopPhase::AwaitingAnswer;
    app.update();
    let world = app.world_mut();
    let submit = world
        .query_filtered::<Entity, With<SubmitAnswerButton>>()
        .single(world)
        .unwrap();
    let halo = world
        .query_filtered::<Entity, With<PeriodHalo>>()
        .single(world)
        .unwrap();
    let fill = |app: &App| app.world().get::<BackgroundColor>(submit).unwrap().0;
    let visible = |app: &App| *app.world().get::<Visibility>(halo).unwrap() != Visibility::Hidden;
    let ring = |app: &App| app.world().get::<BorderGradient>(halo).unwrap().clone();

    for period in [DayPeriod::Day, DayPeriod::Night] {
        assert_eq!(app.world().resource::<AnswerInputState>().period, None);
        assert_eq!(fill(&app), palette::ANSWER_BTN_DISABLED);
        assert!(!visible(&app));
        let world = app.world_mut();
        let mut options = world.query::<(Entity, &PeriodOptionButton, &BackgroundColor)>();
        assert!(
            options
                .iter(world)
                .all(|(_, _, bg)| bg.0 == palette::PERIOD_INACTIVE_BG)
        );
        let option = options
            .iter(world)
            .find(|(_, btn, _)| btn.0 == period)
            .unwrap()
            .0;
        let stack = |id| world.get::<bevy::ui::ComputedStackIndex>(id).unwrap().0;
        assert!(
            stack(halo) < stack(option),
            "the glow must not tint the labels"
        );
        click(world, submit);
        assert!(world.resource::<Messages<SubmitAnswerRequest>>().is_empty());
        app.update();
        assert!(visible(&app));
        assert_eq!(fill(&app), palette::ANSWER_BTN_DISABLED);
        let first = ring(&app);
        app.update();
        assert_ne!(ring(&app), first);
        for _ in 0..8 {
            app.update();
        }
        assert!(!visible(&app));
        assert_eq!(
            app.world().resource::<GameLoopState>().phase,
            GameLoopPhase::AwaitingAnswer
        );

        click(app.world_mut(), submit);
        app.update();
        assert!(visible(&app));
        click(app.world_mut(), option);
        app.update();
        assert!(!visible(&app));
        assert_eq!(fill(&app), palette::ANSWER_BTN_BG);
        click(app.world_mut(), submit);
        let requests = app.world().resource::<Messages<SubmitAnswerRequest>>();
        assert_eq!(requests.len(), 1);
        let answer = requests.iter_current_update_messages().next().unwrap().0;
        assert!(
            matches!(answer, PlayerAnswer::TwelveHour { period: chosen, .. } if chosen == period)
        );
        app.update();
        app.world_mut().resource_mut::<GameLoopState>().round_number += 1;
        app.world_mut().resource_mut::<GameLoopState>().phase = GameLoopPhase::AwaitingAnswer;
        app.update();
    }
}

#[test]
fn twenty_four_hour_submit_needs_no_period() {
    let mut app = layout_app();
    app.world_mut().resource_mut::<GameLoopState>().phase = GameLoopPhase::AwaitingAnswer;
    app.world_mut()
        .resource_mut::<ActiveDifficulty>()
        .stage
        .time_format = TimeFormat::TwentyFourHour;
    app.update();
    let world = app.world_mut();
    let (submit, bg) = world
        .query_filtered::<(Entity, &BackgroundColor), With<SubmitAnswerButton>>()
        .single(world)
        .unwrap();
    assert_eq!(bg.0, palette::ANSWER_BTN_BG);
    click(world, submit);
    let requests = world.resource::<Messages<SubmitAnswerRequest>>();
    assert!(matches!(
        requests.iter_current_update_messages().next().unwrap().0,
        PlayerAnswer::TwentyFourHour { .. }
    ));
    app.update();
    let world = app.world_mut();
    assert_eq!(
        *world
            .query_filtered::<&Visibility, With<PeriodHalo>>()
            .single(world)
            .unwrap(),
        Visibility::Hidden
    );
}

fn check_layout(app: &mut App, expected_count: usize, case: &str) {
    let world = app.world_mut();
    let dpi = world
        .query_filtered::<&Window, With<PrimaryWindow>>()
        .single(world)
        .unwrap()
        .scale_factor();
    let layout = world.resource::<LayoutState>();
    let scale = world.resource::<UiScale>().0 * dpi;
    let box_ui = layout.frame.answer_panel;
    let panel = Rect::new(
        box_ui.x * dpi,
        0.,
        (box_ui.x + box_ui.width) * dpi,
        box_ui.height * dpi,
    );
    let mut controls = Vec::new();
    for (part, node, transform) in world
        .query::<(&PanelPart, &ComputedNode, &UiGlobalTransform)>()
        .iter(world)
    {
        if node.size() == Vec2::ZERO {
            continue;
        }
        let rect = Rect::from_center_size(transform.translation, node.size());
        let bounds = panel.inflate(1.);
        assert!(
            bounds.contains(rect.min) && bounds.contains(rect.max),
            "{case}: {part:?} {rect:?} outside {panel:?}"
        );
        let min = match part {
            PanelPart::Step => vec2(48., 40.),
            PanelPart::Drum => vec2(48., 110.),
            PanelPart::Period => vec2(0., 44.),
            PanelPart::Submit => vec2(0., 52.),
            PanelPart::Settings => Vec2::splat(40.),
            _ => continue,
        };
        assert!(
            (node.size() + Vec2::ONE).cmpge(min * scale).all(),
            "{case}: {part:?} {:?} smaller than {min:?} at {scale}",
            node.size()
        );
        for (other_part, other) in &controls {
            assert!(
                rect.intersect(*other).is_empty(),
                "{case}: {part:?} {rect:?} overlaps {other_part:?} {other:?}"
            );
        }
        controls.push((*part, rect));
    }
    assert_eq!(controls.len(), expected_count, "{case}");
    for (label, node, transform, parent) in world
        .query::<(&PanelLabel, &ComputedNode, &UiGlobalTransform, &ChildOf)>()
        .iter(world)
    {
        if node.size() == Vec2::ZERO || matches!(label, PanelLabel::Digits) {
            continue;
        }
        let rect = Rect::from_center_size(transform.translation, node.size());
        let parent = world.entity(parent.parent());
        let bounds = Rect::from_center_size(
            parent.get::<UiGlobalTransform>().unwrap().translation,
            parent.get::<ComputedNode>().unwrap().size(),
        )
        .inflate(1.);
        assert!(
            bounds.contains(rect.min) && bounds.contains(rect.max),
            "{case}: {label:?} {rect:?} outside {bounds:?}"
        );
    }
}

#[test]
fn interactive_rects_fit() {
    for (width, height, dpi) in [
        (800, 600, 1),
        (1024, 768, 1),
        (1280, 720, 1),
        (1280, 800, 1),
        (1920, 1080, 1),
        (1440, 810, 2),
        (2560, 1080, 1),
        (3440, 1440, 1),
    ] {
        // Release the glyph atlases for the previous screen scale between cases.
        let mut app = layout_app();
        app.world_mut().resource_mut::<GameLoopState>().phase = GameLoopPhase::Celebrating;
        app.world_mut()
            .resource_mut::<GameConfigResource>()
            .0
            .game_loop
            .celebration_seconds = 10_000.;
        app.update();
        let mut resolution = WindowResolution::new(width * dpi, height * dpi);
        resolution.set_scale_factor_override(Some(dpi as f32));
        let world = app.world_mut();
        world
            .query_filtered::<&mut Window, With<PrimaryWindow>>()
            .single_mut(world)
            .unwrap()
            .resolution = resolution;
        for percent in (20..=50).step_by(5) {
            app.world_mut()
                .resource_mut::<GameConfigResource>()
                .0
                .layout
                .answer_panel_width_percent = percent;
            for (seconds, twelve) in [(true, true), (true, false), (false, false), (false, true)] {
                let stage = &mut app
                    .world_mut()
                    .resource_mut::<ActiveDifficulty>()
                    .into_inner()
                    .stage;
                stage.show_second_hand = seconds;
                stage.time_format = if twelve {
                    TimeFormat::TwelveHour
                } else {
                    TimeFormat::TwentyFourHour
                };
                for locale in ["de", "fr", "ru", "en", "es", "ja", "zh-CN"] {
                    app.world_mut()
                        .resource_mut::<LocalizationResource>()
                        .0
                        .set_locale(locale)
                        .unwrap();
                    app.update();
                    let case =
                        format!("{width}x{height}@{dpi} {percent}% {seconds} {twelve} {locale}");
                    assert_eq!(
                        app.world().resource::<LayoutState>().panel_width_ratio,
                        f32::from(percent) / 100.
                    );
                    check_layout(
                        &mut app,
                        8 + 3 * usize::from(seconds) + 2 * usize::from(twelve),
                        &case,
                    );
                }
            }
        }
    }
}

#[test]
fn settings_scroll_reaches_spin_presets_and_keeps_them_visible() {
    use crate::modals::{SettingsTab, UiProfileAction};
    use bevy::input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    };

    fn bounds(world: &mut World) -> (Rect, Rect) {
        let (area, children) = world
            .query_filtered::<(Entity, &Children), With<SettingsTab>>()
            .single(world)
            .unwrap();
        let rect = |id| {
            let node = world.get::<ComputedNode>(id).unwrap();
            let transform = world.get::<UiGlobalTransform>(id).unwrap();
            Rect::from_center_size(transform.translation, node.size())
        };
        (rect(area), rect(*children.last().unwrap()))
    }

    let mut app = layout_app();
    app.init_resource::<crate::modals::WebResolution>();
    let world = app.world_mut();
    let (window, mut win) = world
        .query_filtered::<(Entity, &mut Window), With<PrimaryWindow>>()
        .single_mut(world)
        .unwrap();
    // A narrow window and long French descriptions require extra lines.
    win.resolution = WindowResolution::new(1060, 720);
    world
        .resource_mut::<LocalizationResource>()
        .0
        .set_locale("fr")
        .unwrap();
    let mut screen = world.resource_mut::<UiScreenState>();
    screen.open_modal(ActiveModal::Settings);
    screen.settings_tab = Some(SettingsTab::Interface);
    for _ in 0..3 {
        app.update();
    }

    let (viewport, last) = bounds(app.world_mut());
    assert!(last.max.y > viewport.max.y);
    for _ in 0..2 {
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::PageDown,
            logical_key: Key::PageDown,
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window,
        });
        app.update();
    }
    let (after, visible) = bounds(app.world_mut());
    assert_eq!(after, viewport);
    assert!(
        viewport.inflate(1.).contains(visible.min) && viewport.inflate(1.).contains(visible.max)
    );

    let world = app.world_mut();
    let preset = world
        .query::<(&Text, &ChildOf)>()
        .iter(world)
        .find(|(text, _)| text.0 == "9 s")
        .unwrap()
        .1
        .parent();
    click(world, preset);
    app.update();
    assert_eq!(
        app.world()
            .resource::<GameConfigResource>()
            .0
            .game_loop
            .spin_duration_seconds,
        9.
    );
    assert_eq!(bounds(app.world_mut()), (viewport, visible));
    app.world_mut()
        .write_message(UiProfileAction::SetAnswerPanelWidth(40));
    app.update();
    assert_eq!(bounds(app.world_mut()), (viewport, visible));
    for tab in [
        SettingsTab::General,
        SettingsTab::Graphics,
        SettingsTab::Interface,
    ] {
        let mut screen = app.world_mut().resource_mut::<UiScreenState>();
        screen.settings_tab = Some(tab);
        screen.dirty = true;
        app.update();
    }
    assert_eq!(bounds(app.world_mut()), (viewport, visible));
}

fn hud_rect(app: &mut App) -> Rect {
    let world = app.world_mut();
    let (_, node, transform) = world
        .query::<(&Name, &ComputedNode, &UiGlobalTransform)>()
        .iter(world)
        .find(|(name, ..)| name.as_str() == "HudProfileButton")
        .unwrap();
    Rect::from_center_size(transform.translation, node.size())
}

#[test]
fn hud_makes_room_for_a_visible_celestial_disc_and_restores_after_scene_change() {
    use clock_engine::scene_plugin::CelestialDisc;

    let mut app = layout_app();
    app.world_mut()
        .resource_mut::<ActiveDifficulty>()
        .stage_index = 11;
    app.update();
    let full = hud_rect(&mut app);
    let frame = &app.world().resource::<LayoutState>().frame;
    let scene = vec2(frame.scene_viewport.width, frame.scene_viewport.height);
    let scale = scene.y / clock_engine::viewport::WORLD_HEIGHT;
    let center = full.max - vec2(20., 15.);
    let p = (center - scene * 0.5) * vec2(1., -1.) / scale;
    let disc = app
        .world_mut()
        .spawn((
            CelestialDisc(30.),
            Transform::from_translation(p.extend(0.)),
            Visibility::Hidden,
        ))
        .id();
    app.update();
    assert_eq!(hud_rect(&mut app), full);
    app.world_mut()
        .entity_mut(disc)
        .insert(Visibility::Inherited);
    for _ in 0..4 {
        app.update();
        let compact = hud_rect(&mut app);
        assert!(compact.max.x < center.x - 30. * scale);
        assert!(compact.height() >= 40. * 0.76 && compact.width() > 2. * compact.height());
    }
    app.world_mut().despawn(disc);
    app.update();
    assert_eq!(hud_rect(&mut app), full);
}

#[test]
fn hud_fits_beside_the_widest_panel() {
    let mut app = layout_app();
    app.update();
    app.world_mut()
        .resource_mut::<GameConfigResource>()
        .0
        .layout
        .answer_panel_width_percent = 50;
    app.update();
    let rect = hud_rect(&mut app);
    assert!(rect.max.x <= 400. && rect.height() <= 50., "{rect:?}");
    let temp = tempfile::TempDir::new().unwrap();
    let storage =
        clock_core::JsonFileStorage::new(clock_core::StoragePaths::from_root(temp.path()));
    let mut profiles = clock_core::ProfileManager::load_or_init(storage, "de").unwrap();
    profiles.create_profile(&"W".repeat(40), "fox").unwrap();
    app.insert_resource(clock_engine::resources::ProfileManagerResource::new(
        profiles,
    ));
    app.update();
    let rect = hud_rect(&mut app);
    assert!(
        rect.max.x <= 400. && rect.width() > 250. && rect.height() < 100.,
        "{rect:?}"
    );
}

#[test]
fn revealing_the_panel_does_not_reflow_its_contents() {
    let mut app = layout_app();
    app.update();
    let snapshot = |app: &mut App| {
        let world = app.world_mut();
        world
            .query_filtered::<(Entity, &ComputedNode), With<PanelPart>>()
            .iter(world)
            .map(|(entity, node)| (entity, node.size()))
            .collect::<std::collections::HashMap<_, _>>()
    };
    let initial = snapshot(&mut app);
    let metrics = *app.world().resource::<AnswerPanelMetrics>();
    for reveal in [0., 0.25, 0.5, 0.75, 1.] {
        app.world_mut().resource_mut::<LayoutState>().panel_reveal = reveal;
        app.update();
        assert_eq!(*app.world().resource::<AnswerPanelMetrics>(), metrics);
        assert_eq!(snapshot(&mut app), initial);
    }
}

#[test]
fn fullscreen_hud_button_is_bottom_left_rounded_square_matching_profile_height_and_opacity() {
    let mut app = layout_app();
    for _ in 0..3 {
        app.update();
    }
    let world = app.world_mut();
    let mut profile = None;
    let mut fullscreen = None;
    for (name, node, computed, tr, bg) in world
        .query::<(
            &Name,
            &Node,
            &ComputedNode,
            &UiGlobalTransform,
            &BackgroundColor,
        )>()
        .iter(world)
    {
        let rect = Rect::from_center_size(tr.translation, computed.size());
        if name.as_str() == "HudProfileButton" {
            profile = Some((rect, bg.0.alpha()));
        } else if name.as_str() == "HudFullscreenButton" {
            fullscreen = Some((rect, bg.0.alpha(), node.border_radius));
        }
    }

    let win_h = world
        .query_filtered::<&Window, With<PrimaryWindow>>()
        .single(world)
        .unwrap()
        .resolution
        .height();

    let (profile_rect, profile_alpha) = profile.expect("HudProfileButton should exist");
    let (fs_rect, fs_alpha, fs_radius) = fullscreen.expect("HudFullscreenButton should exist");

    assert!(
        (fs_rect.width() - fs_rect.height()).abs() <= 1.0,
        "fullscreen button should be square: {fs_rect:?}"
    );
    assert!(
        (fs_rect.height() - profile_rect.height()).abs() <= 2.0,
        "fullscreen height {} should match profile height {}",
        fs_rect.height(),
        profile_rect.height()
    );
    assert!(
        fs_rect.min.x <= 24.0 && (win_h - fs_rect.max.y).abs() <= 24.0,
        "fullscreen button should sit at bottom-left of window (h={win_h}): {fs_rect:?}"
    );
    assert!(
        (profile_alpha - 0.92).abs() < 0.02 && (fs_alpha - 0.16).abs() < 0.02,
        "profile pill should stay opaque (~0.92) and fullscreen button translucent (~0.16), got profile={profile_alpha}, fs={fs_alpha}"
    );
    assert_eq!(fs_radius, BorderRadius::all(Val::Px(14.0)));
}

#[test]
fn general_settings_rows_do_not_stretch_and_scrollbar_tracks_overflow() {
    use crate::modals::{ModalScrollbarThumb, ModalScrollbarTrack, SettingsTab};
    use bevy::input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    };

    let mut app = layout_app();
    let world = app.world_mut();
    let (window, mut win) = world
        .query_filtered::<(Entity, &mut Window), With<PrimaryWindow>>()
        .single_mut(world)
        .unwrap();
    win.resolution = WindowResolution::new(1060, 720);
    world
        .resource_mut::<LocalizationResource>()
        .0
        .set_locale("fr")
        .unwrap();
    let mut screen = world.resource_mut::<UiScreenState>();
    screen.open_modal(ActiveModal::Settings);
    screen.settings_tab = Some(SettingsTab::General);
    for _ in 0..3 {
        app.update();
    }

    // General tab: rows keep natural height with empty space below and hidden scrollbar.
    {
        let world = app.world_mut();
        let (area, children) = world
            .query_filtered::<(Entity, &Children), With<SettingsTab>>()
            .single(world)
            .unwrap();
        let rect = |id| {
            let n = world.get::<ComputedNode>(id).unwrap();
            let t = world.get::<UiGlobalTransform>(id).unwrap();
            Rect::from_center_size(t.translation, n.size())
        };
        let viewport = rect(area);
        let last_row = rect(*children.last().unwrap());
        for &child in children {
            let h = rect(child).height();
            assert!(
                h > 50.0 && h < 120.0,
                "General settings row should have natural compact height, got {h}"
            );
        }
        assert!(
            viewport.max.y - last_row.max.y > 80.0,
            "General settings should leave empty space at the bottom (viewport={viewport:?}, last={last_row:?})"
        );
        let track_vis = *world
            .query_filtered::<&Visibility, With<ModalScrollbarTrack>>()
            .single(world)
            .unwrap();
        assert_eq!(
            track_vis,
            Visibility::Hidden,
            "scrollbar must stay hidden when General settings do not overflow"
        );
    }

    // Switch to Interface tab (overflows in 1060x720 French): scrollbar becomes visible & thumb moves.
    {
        let mut screen = app.world_mut().resource_mut::<UiScreenState>();
        screen.settings_tab = Some(SettingsTab::Interface);
        screen.dirty = true;
    }
    for _ in 0..3 {
        app.update();
    }

    let (track_vis, thumb_top_before) = {
        let world = app.world_mut();
        let vis = *world
            .query_filtered::<&Visibility, With<ModalScrollbarTrack>>()
            .single(world)
            .unwrap();
        let top = match world
            .query_filtered::<&Node, With<ModalScrollbarThumb>>()
            .single(world)
            .unwrap()
            .top
        {
            Val::Px(v) => v,
            other => panic!("expected Val::Px for thumb top, got {other:?}"),
        };
        (vis, top)
    };
    assert_eq!(
        track_vis,
        Visibility::Inherited,
        "scrollbar must appear when Interface settings overflow"
    );

    app.world_mut().write_message(KeyboardInput {
        key_code: KeyCode::PageDown,
        logical_key: Key::PageDown,
        state: ButtonState::Pressed,
        text: None,
        repeat: false,
        window,
    });
    app.update();

    let thumb_top_after = match app
        .world_mut()
        .query_filtered::<&Node, With<ModalScrollbarThumb>>()
        .single(app.world())
        .unwrap()
        .top
    {
        Val::Px(v) => v,
        other => panic!("expected Val::Px for thumb top, got {other:?}"),
    };
    assert!(
        thumb_top_after > thumb_top_before + 10.0,
        "scrollbar thumb should move down when scrolling ({thumb_top_before} -> {thumb_top_after})"
    );
}

#[test]
fn stage_lock_precedes_edit_and_only_affects_the_tapped_profile() {
    use clock_engine::resources::ProfileManagerResource;
    let mut app = layout_app();
    let mut pm =
        clock_core::ProfileManager::load_or_init(clock_core::InMemoryStorage::new(), "de").unwrap();
    let id = pm.create_profile(&"W".repeat(40), "owl").unwrap().id;
    for n in 0..10 {
        pm.create_profile(&format!("Player {n}"), "lion").unwrap();
    }
    let active = pm.create_profile("Sam", "fox").unwrap().id;
    app.insert_resource(ProfileManagerResource::new(pm));
    app.update();
    for locale in ["de", "fr", "ru", "en", "es", "zh-CN", "ja"] {
        let world = app.world_mut();
        world
            .resource_mut::<LocalizationResource>()
            .0
            .set_locale(locale)
            .unwrap();
        world
            .resource_mut::<UiScreenState>()
            .open_modal(ActiveModal::Profiles);
        app.update();
        let world = app.world_mut();
        let area = |world: &mut World| {
            world
                .query::<(Entity, &Name)>()
                .iter(world)
                .find(|(_, name)| name.as_str() == "ModalScrollArea")
                .unwrap()
                .0
        };
        let list = area(world);
        world.get_mut::<ScrollPosition>(list).unwrap().y = 36.;
        app.update();
        let world = app.world_mut();
        let mut rect = |prefix: &str| {
            let key = format!("{prefix}_{id}");
            let (e, _, n, t) = world
                .query::<(Entity, &Name, &ComputedNode, &UiGlobalTransform)>()
                .iter(world)
                .find(|(_, name, ..)| name.as_str() == key)
                .unwrap();
            (e, Rect::from_center_size(t.translation, n.size()))
        };
        let (button, lock) = rect("ProfileStageLock");
        let (_, edit) = rect("ProfileEdit");
        assert!(
            lock.width() >= 32.
                && lock.max.x < edit.min.x
                && (lock.center().y - edit.center().y).abs() < 1.1
                && edit.max.x < 800.,
            "{locale} {lock:?} {edit:?}"
        );
        let old = world.resource::<ProfileManagerResource>().0.profiles()[0].stage_locked;
        click(world, button);
        app.update();
        let list = area(app.world_mut());
        assert_eq!(app.world().get::<ScrollPosition>(list).unwrap().y, 36.);
        let pm = &app.world().resource::<ProfileManagerResource>().0;
        assert_eq!(pm.active_profile_id(), Some(active));
        assert!(!pm.active_profile().unwrap().stage_locked);
        assert_ne!(pm.profiles()[0].stage_locked, old);
    }
}

#[test]
fn correction_preserves_question_format_and_waits_for_a_click() {
    let mut app = layout_app();
    for (format, hour, seconds, digits, part) in [
        (TimeFormat::TwelveHour, 19, false, "7:15", "Вечер"),
        (TimeFormat::TwentyFourHour, 0, true, "00:15:48", "Ночь"),
        (TimeFormat::TwelveHour, 6, true, "6:15:48", "Утро"),
        (TimeFormat::TwelveHour, 12, false, "12:15", "День"),
    ] {
        let world = app.world_mut();
        world
            .resource_mut::<LocalizationResource>()
            .0
            .set_locale("ru")
            .unwrap();
        let cfg = &world.resource::<GameConfigResource>().0;
        let target = GameTime::new(hour, 15, 48).unwrap();
        let clock = GameClockState::from_time(target, cfg);
        let mut stage = ActiveDifficulty::from_config(cfg, 0);
        stage.stage.time_format = format;
        stage.stage.show_second_hand = seconds;
        world.insert_resource(stage);
        world.insert_resource(clock);
        world.resource_mut::<GameLoopState>().phase = GameLoopPhase::AwaitingAnswer;
        world.write_message(SubmitAnswerRequest(match format {
            TimeFormat::TwelveHour => PlayerAnswer::TwelveHour {
                hour: 3,
                minute: 0,
                second: seconds.then_some(0),
                period: DayPeriod::Night,
            },
            TimeFormat::TwentyFourHour => PlayerAnswer::TwentyFourHour {
                hour: 3,
                minute: 0,
                second: seconds.then_some(0),
            },
        }));
        app.update();
        app.world_mut()
            .resource_mut::<ActiveDifficulty>()
            .stage
            .show_second_hand = !seconds;
        for _ in 0..22 {
            app.update();
        }
        let world = app.world_mut();
        assert_eq!(
            world.resource::<GameLoopState>().phase,
            GameLoopPhase::ShowingCorrection
        );
        let mut elements = world.query::<(
            Entity,
            &Name,
            &ComputedNode,
            &UiGlobalTransform,
            Option<&Text>,
        )>();
        let mut find = |key: &str| {
            let (id, _, node, transform, text) = elements
                .iter(world)
                .find(|(_, n, ..)| n.as_str() == key)
                .unwrap();
            (
                id,
                Rect::from_center_size(transform.translation, node.size()),
                text.map(|t| t.0.clone()),
            )
        };
        let (_, card, _) = find("CorrectionCard");
        let (button, bounds, _) = find("CorrectionNext");
        assert!(bounds.height() >= 44.);
        for (name, expected) in [("CorrectionTime", digits), ("CorrectionPhase", part)] {
            let (_, rect, text) = find(name);
            assert_eq!(text.as_deref(), Some(expected));
            assert!(rect.width() > 0. && card.contains(rect.min) && card.contains(rect.max));
            assert!(rect.max.y <= bounds.min.y);
        }
        click(world, button);
        app.update();
        let world = app.world_mut();
        assert_eq!(
            world.resource::<GameLoopState>().phase,
            GameLoopPhase::PanelSlidingOut
        );
        assert!(world.get_entity(button).is_err());
    }
}
