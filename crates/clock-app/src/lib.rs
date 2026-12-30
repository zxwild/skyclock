//! Shared application assembly for SkyClock across native desktop and WebAssembly targets.

pub mod platform;

use bevy::asset::AssetMetaCheck;
use bevy::prelude::*;
use clock_audio::ClockAudioPlugin;
use clock_core::{
    BoxedProfileStorage, DEFAULT_LANGUAGE, GameConfig, LocalizationManager, ProfileManager, SceneId,
};
use clock_engine::ClockEnginePlugin;
use clock_engine::resources::ProfileManagerResource;
use clock_engine::scene_plugin::AppClockSceneExt;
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

/// Embedded copy of `config/default_config.toml` used on WebAssembly and as a native fallback.
pub const EMBEDDED_DEFAULT_CONFIG_TOML: &str = include_str!("../../../config/default_config.toml");

/// Loads the embedded default [`GameConfig`], falling back to `GameConfig::default()`.
pub fn load_embedded_config() -> GameConfig {
    GameConfig::from_toml_str(EMBEDDED_DEFAULT_CONFIG_TOML).unwrap_or_default()
}

/// Loads all seven built-in Fluent localization resources compiled into the binary.
pub fn load_embedded_localization() -> LocalizationManager {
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

/// Selects an initial scene id deterministically from a platform-provided entropy value.
pub fn scene_for_seed(seed: usize) -> String {
    ALL_SCENE_IDS[seed % ALL_SCENE_IDS.len()].to_string()
}

/// Maps a BCP-47 browser/OS language tag (e.g. `"ru-RU"`, `"zh-Hans-CN"`, `"ja-JP"`) to one of
/// the supported SkyClock locale codes, falling back to [`DEFAULT_LANGUAGE`] (`"en"`).
pub fn match_supported_locale(raw_tag: &str) -> &'static str {
    let lower = raw_tag.trim().to_ascii_lowercase();
    if lower.starts_with("ru") {
        "ru"
    } else if lower.starts_with("es") {
        "es"
    } else if lower.starts_with("de") {
        "de"
    } else if lower.starts_with("fr") {
        "fr"
    } else if lower.starts_with("zh") {
        "zh-CN"
    } else if lower.starts_with("ja") {
        "ja"
    } else {
        DEFAULT_LANGUAGE
    }
}

/// Platform-resolved startup inputs passed into [`build_app`].
pub struct PlatformBootstrap {
    pub config: GameConfig,
    pub localization: LocalizationManager,
    pub profile_manager: Option<ProfileManager<BoxedProfileStorage>>,
    pub initial_stage: usize,
    pub initial_scene: String,
    pub primary_window: Window,
    pub disable_asset_meta_check: bool,
}

/// Applies persisted profile preferences onto `config` and `localization` prior to window creation.
pub fn apply_saved_preferences(
    config: &mut GameConfig,
    localization: &mut LocalizationManager,
    profile_mgr: Option<&ProfileManager<BoxedProfileStorage>>,
) {
    let language = profile_mgr.map_or(
        config.default_language.as_str(),
        ProfileManager::effective_language,
    );
    localization.set_locale_or_default(language);

    let seconds = profile_mgr
        .and_then(ProfileManager::spin_duration_seconds)
        .unwrap_or_else(|| config.game_loop.spin_seconds());
    config.game_loop.spin_duration_seconds = f32::from(seconds);
    if let Some(mgr) = profile_mgr {
        config.layout.answer_clock_scale_percent = mgr.answer_clock_scale_percent();
        config.layout.answer_panel_width_percent = mgr.answer_panel_width_percent();
        if let Some(enabled) = mgr.hints_enabled() {
            config.hints_enabled = enabled;
        }
        if let Some(enabled) = mgr.roller_steppers_enabled() {
            config.roller_steppers_enabled = enabled;
        }
        if let Some(enabled) = mgr.fps_counter_enabled() {
            config.fps_counter_enabled = enabled;
        }
    }
}

/// Builds the complete SkyClock Bevy [`App`] with all shared plugins and all 13 themed worlds.
pub fn build_app(bootstrap: PlatformBootstrap) -> App {
    let mut app = App::new();

    let mut plugins = DefaultPlugins.set(WindowPlugin {
        primary_window: Some(bootstrap.primary_window),
        ..default()
    });
    if bootstrap.disable_asset_meta_check {
        plugins = plugins.set(AssetPlugin {
            meta_check: AssetMetaCheck::Never,
            ..default()
        });
    }
    app.add_plugins(plugins);

    if let Some(mgr) = bootstrap.profile_manager {
        app.insert_resource(ProfileManagerResource(mgr));
    }

    app.add_plugins((
        ClockEnginePlugin::new(bootstrap.config, bootstrap.localization)
            .with_initial_stage(bootstrap.initial_stage)
            .with_initial_scene(SceneId::new(bootstrap.initial_scene))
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

    app
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spin_preference_overrides_installation_timing_only_after_selection() {
        let mut cfg = load_embedded_config();
        let mut localization = load_embedded_localization();
        let storage: BoxedProfileStorage = Box::<clock_core::InMemoryStorage>::default();
        let mut manager = ProfileManager::load_or_init(storage, "en").unwrap();
        assert_eq!(cfg.game_loop.spin_duration_seconds, 6.);
        cfg.game_loop.spin_duration_seconds = 8.;
        apply_saved_preferences(&mut cfg, &mut localization, Some(&manager));
        assert_eq!(cfg.game_loop.spin_duration_seconds, 8.);
        manager.set_spin_duration_seconds(5).unwrap();
        apply_saved_preferences(&mut cfg, &mut localization, Some(&manager));
        assert_eq!(cfg.game_loop.spin_duration_seconds, 5.);
    }

    #[test]
    fn embedded_config_and_locales_load_cleanly() {
        let cfg = load_embedded_config();
        assert!(cfg.validate().is_ok());

        let i18n = load_embedded_localization();
        assert_eq!(i18n.active_locale(), DEFAULT_LANGUAGE);
        assert_eq!(i18n.available_locales().len(), 7);
    }

    #[test]
    fn browser_language_tags_map_to_supported_locales() {
        assert_eq!(match_supported_locale("ru-RU"), "ru");
        assert_eq!(match_supported_locale("es-MX"), "es");
        assert_eq!(match_supported_locale("de-AT"), "de");
        assert_eq!(match_supported_locale("fr-CA"), "fr");
        assert_eq!(match_supported_locale("zh-Hans-CN"), "zh-CN");
        assert_eq!(match_supported_locale("ja-JP"), "ja");
        assert_eq!(match_supported_locale("en-US"), "en");
        assert_eq!(match_supported_locale("pt-BR"), "en");
    }
}
