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
    resources::{AnswerEvaluatedMessage, SpawnSceneMessage, SwitchSceneRequest},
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
    cfg.game_loop.correction_display_seconds = 10000.;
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
    app.world_mut().resource_mut::<GameLoopState>().phase = GameLoopPhase::ShowingCorrection;
    app.finish();
    app.cleanup();
    app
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
fn settings_scroll_reaches_the_panel_width_presets_and_keeps_them_visible() {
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
    app.world_mut().write_message(KeyboardInput {
        key_code: KeyCode::PageDown,
        logical_key: Key::PageDown,
        state: ButtonState::Pressed,
        text: None,
        repeat: false,
        window,
    });
    app.update();
    let (after, visible) = bounds(app.world_mut());
    assert_eq!(after, viewport);
    assert!(
        viewport.inflate(1.).contains(visible.min) && viewport.inflate(1.).contains(visible.max)
    );

    app.world_mut()
        .write_message(UiProfileAction::SetAnswerPanelWidth(40));
    app.update();
    assert_eq!(bounds(app.world_mut()), (viewport, visible));
    for tab in [SettingsTab::General, SettingsTab::Interface] {
        let mut screen = app.world_mut().resource_mut::<UiScreenState>();
        screen.settings_tab = Some(tab);
        screen.dirty = true;
        app.update();
    }
    assert_eq!(bounds(app.world_mut()), (viewport, visible));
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
    let hud_rect = |app: &mut App| {
        let world = app.world_mut();
        let (_, node, transform) = world
            .query::<(&Name, &ComputedNode, &UiGlobalTransform)>()
            .iter(world)
            .find(|(name, ..)| name.as_str() == "HudProfileButton")
            .unwrap();
        Rect::from_center_size(transform.translation, node.size())
    };
    let rect = hud_rect(&mut app);
    assert!(rect.max.x <= 400. && rect.height() <= 50., "{rect:?}");
    let temp = tempfile::TempDir::new().unwrap();
    let storage =
        clock_core::JsonFileStorage::new(clock_core::StoragePaths::from_root(temp.path()));
    let mut profiles = clock_core::ProfileManager::load_or_init(storage, "de").unwrap();
    profiles.create_profile(&"W".repeat(40), "fox").unwrap();
    app.insert_resource(clock_engine::resources::ProfileManagerResource(profiles));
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
