use std::path::PathBuf;

use clock_core::{
    BoxedProfileStorage, DEFAULT_LANGUAGE, GameConfig, JsonFileStorage, LocalizationManager,
    ProfileManager,
};
use clock_engine::viewport::primary_window_config_with_saved_size;

use crate::{
    PlatformBootstrap, apply_saved_preferences, build_app, load_embedded_config,
    load_embedded_localization, scene_for_seed,
};

pub fn run() {
    let mut config = load_game_config();
    let mut localization = load_localization();

    let (profile_manager, initial_stage) = load_profile_manager(&config.default_language);
    apply_saved_preferences(&mut config, &mut localization, profile_manager.as_ref());

    let saved_window_size = profile_manager
        .as_ref()
        .and_then(ProfileManager::saved_window_size);

    // Start each session in a randomly selected world; subsequent questions also
    // drop the curtain and pick a fresh random world automatically.
    let initial_scene = pick_random_initial_scene();
    let window_title = localization.tr("app-title");
    let primary_window =
        primary_window_config_with_saved_size(window_title, &config.layout, saved_window_size);

    let mut app = build_app(PlatformBootstrap {
        config,
        localization,
        profile_manager,
        initial_stage,
        initial_scene,
        primary_window,
        disable_asset_meta_check: false,
    });

    app.run();
}

fn pick_random_initial_scene() -> String {
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as usize ^ (d.as_secs() as usize))
        .unwrap_or(0);
    scene_for_seed(seed)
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
    load_embedded_config()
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
    load_embedded_localization()
}

fn load_profile_manager(
    default_lang: &str,
) -> (Option<ProfileManager<BoxedProfileStorage>>, usize) {
    match JsonFileStorage::system_default()
        .and_then(|storage| ProfileManager::load_or_init(storage, default_lang))
    {
        Ok(mgr) => {
            let stage = mgr
                .active_profile()
                .map(|p| p.difficulty.current_stage)
                .unwrap_or(0);
            (Some(mgr.into_boxed()), stage)
        }
        Err(err) => {
            eprintln!("Warning: could not initialize OS profile storage: {err}");
            (None, 0)
        }
    }
}
