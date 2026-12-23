use std::path::PathBuf;

use bevy::prelude::*;
use clock_audio::ClockAudioPlugin;
use clock_core::{
    DEFAULT_LANGUAGE, GameConfig, JsonFileStorage, LocalizationManager, ProfileManager, SceneId,
};
use clock_engine::ClockEnginePlugin;
use clock_engine::resources::ProfileManagerResource;
use clock_engine::scene_plugin::AppClockSceneExt;
use clock_engine::viewport::primary_window_config_with_saved_size;
use clock_scenes::aquarium::AquariumScenePlugin;
use clock_scenes::beach::BeachScenePlugin;
use clock_scenes::castle::CastleScenePlugin;
use clock_scenes::cozy_farm::CozyFarmScenePlugin;
use clock_scenes::desert::DesertScenePlugin;
use clock_scenes::fairy_forest::FairyForestScenePlugin;
use clock_scenes::japanese_garden::JapaneseGardenScenePlugin;
use clock_scenes::maya_jungle::MayaJungleScenePlugin;
use clock_scenes::mountains::MountainsScenePlugin;
use clock_scenes::north_pole::NorthPoleScenePlugin;
use clock_scenes::railway::RailwayScenePlugin;
use clock_scenes::sky_harbor::SkyHarborScenePlugin;
use clock_scenes::spaceport::SpaceportScenePlugin;
use clock_scenes::{ALL_SCENE_IDS, ClockScenesCommonPlugin};
use clock_ui::ClockUiPlugin;

fn pick_random_initial_scene() -> String {
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as usize ^ (d.as_secs() as usize))
        .unwrap_or(0);
    ALL_SCENE_IDS[seed % ALL_SCENE_IDS.len()].to_string()
}

fn main() {
    let mut config = load_game_config();
    let mut localization = load_localization();

    let (profile_mgr_opt, initial_stage) = load_profile_manager(&config.default_language);
    let language = profile_mgr_opt.as_ref().map_or(
        config.default_language.as_str(),
        ProfileManager::effective_language,
    );
    localization.set_locale_or_default(language);
    let mut saved_window_size = None;
    if let Some(ref mgr) = profile_mgr_opt {
        config.layout.answer_clock_scale_percent = mgr.answer_clock_scale_percent();
        config.layout.answer_panel_width_percent = mgr.answer_panel_width_percent();
        if let Some(enabled) = mgr.hints_enabled() {
            config.hints_enabled = enabled;
        }
        saved_window_size = mgr.saved_window_size();
    }

    // Start each session in a randomly selected world; subsequent questions also
    // drop the curtain and pick a fresh random world automatically.
    let initial_scene = pick_random_initial_scene();

    let window_title = localization.tr("app-title");
    let primary_window =
        primary_window_config_with_saved_size(window_title, &config.layout, saved_window_size);

    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(primary_window),
        ..default()
    }));

    if let Some(mgr) = profile_mgr_opt {
        app.insert_resource(ProfileManagerResource(mgr));
    }

    app.add_plugins((
        ClockEnginePlugin::new(config, localization)
            .with_initial_stage(initial_stage)
            .with_initial_scene(SceneId::new(initial_scene))
            .without_base_scene(),
        ClockUiPlugin,
        ClockAudioPlugin::default(),
        ClockScenesCommonPlugin,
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

    app.run();
}

fn resolve_asset_dir(relative: &str) -> Option<PathBuf> {
    let cwd_candidate = PathBuf::from(relative);
    if cwd_candidate.exists() {
        return Some(cwd_candidate);
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        for ancestor in dir.ancestors().take(4) {
            let candidate = ancestor.join(relative);
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    None
}

fn load_game_config() -> GameConfig {
    if let Ok(paths) = clock_core::StoragePaths::from_system_defaults() {
        let override_path = paths.config_override_file();
        if override_path.exists() {
            match GameConfig::load_from_file(&override_path) {
                Ok(cfg) => return cfg,
                Err(err) => {
                    eprintln!(
                        "Warning: failed to load user config {}: {err}; falling back to defaults",
                        override_path.display()
                    );
                }
            }
        }
    }
    if let Some(path) = resolve_asset_dir("config/default_config.toml") {
        match GameConfig::load_from_file(&path) {
            Ok(cfg) => return cfg,
            Err(err) => {
                eprintln!(
                    "Warning: failed to load {}: {err}; using defaults",
                    path.display()
                );
            }
        }
    }
    GameConfig::default()
}

// Keep the translation fallback independent of the chosen startup language.
fn load_localization() -> LocalizationManager {
    if let Some(dir) = resolve_asset_dir("locales") {
        match LocalizationManager::load_from_dir(&dir, DEFAULT_LANGUAGE) {
            Ok(mgr) => return mgr,
            Err(err) => eprintln!(
                "Warning: failed to load locales from {}: {err}",
                dir.display()
            ),
        }
    }
    LocalizationManager::from_entries(
        &[
            (DEFAULT_LANGUAGE, include_str!("../../../locales/en.ftl")),
            ("ru", include_str!("../../../locales/ru.ftl")),
            ("es", include_str!("../../../locales/es.ftl")),
            ("de", include_str!("../../../locales/de.ftl")),
            ("fr", include_str!("../../../locales/fr.ftl")),
            ("zh-CN", include_str!("../../../locales/zh-CN.ftl")),
            ("ja", include_str!("../../../locales/ja.ftl")),
        ],
        DEFAULT_LANGUAGE,
    )
    .expect("embedded locales must parse")
}

fn load_profile_manager(default_lang: &str) -> (Option<ProfileManager<JsonFileStorage>>, usize) {
    match JsonFileStorage::system_default()
        .and_then(|storage| ProfileManager::load_or_init(storage, default_lang))
    {
        Ok(mgr) => {
            let stage = mgr
                .active_profile()
                .map(|p| p.difficulty.current_stage)
                .unwrap_or(0);
            (Some(mgr), stage)
        }
        Err(err) => {
            eprintln!("Warning: could not initialize OS profile storage: {err}");
            (None, 0)
        }
    }
}
