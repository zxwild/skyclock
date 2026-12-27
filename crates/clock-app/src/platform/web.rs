use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowBackendScaleFactorChanged, WindowResolution};
use clock_core::{
    BoxedProfileStorage, DEFAULT_LANGUAGE, InMemoryStorage, LocalStorageProfileStorage,
    ProfileManager,
};
use clock_ui::modals::WebResolution;
use js_sys::{Function, Math, Reflect};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};

use crate::{
    PlatformBootstrap, apply_saved_preferences, build_app, load_embedded_config,
    load_embedded_localization, match_supported_locale, scene_for_seed,
};

/// Installs the browser panic hook and registers the Bevy startup callback with the HTML
/// Start overlay so the first round and audio begin only after the user clicks Start.
pub fn run() {
    console_error_panic_hook::set_once();

    if register_deferred_web_start() {
        return;
    }

    // Fallback when loaded without the HTML Start overlay shell.
    launch_web_app();
}

fn register_deferred_web_start() -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    let Ok(bridge) = Reflect::get(&window, &JsValue::from_str("__skyclockWeb")) else {
        return false;
    };
    if bridge.is_undefined() || bridge.is_null() {
        return false;
    }
    let Ok(register_val) = Reflect::get(&bridge, &JsValue::from_str("registerAppStarter")) else {
        return false;
    };
    let Ok(register_fn) = register_val.dyn_into::<Function>() else {
        return false;
    };

    let starter = Closure::once_into_js(launch_web_app);
    register_fn.call1(&bridge, &starter).is_ok()
}

fn apply_web_resolution(window: &mut WindowResolution, dpr: f64, preset: &WebResolution) {
    let (target, css_scale) = super::web_render_scale(dpr, preset.0);
    window.set_scale_factor_override(target);
    clock_ui::web_bridge::set_canvas_scale(css_scale);
}

fn sync_web_resolution(
    mut scale_events: MessageReader<WindowBackendScaleFactorChanged>,
    preset: Res<WebResolution>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    let changed = scale_events.read().last();
    if changed.is_none() && !preset.is_changed() {
        return;
    }
    if let Ok(mut window) = windows.single_mut() {
        let dpr = changed.map_or_else(
            || f64::from(window.resolution.base_scale_factor()),
            |e| e.scale_factor,
        );
        apply_web_resolution(&mut window.resolution, dpr, &preset);
    }
}

fn launch_web_app() {
    let mut config = load_embedded_config();
    let mut localization = load_embedded_localization();

    let browser_lang = detect_browser_language();
    let (profile_manager, initial_stage) = load_web_profile_manager(browser_lang);
    apply_saved_preferences(&mut config, &mut localization, profile_manager.as_ref());

    clock_ui::web_bridge::set_html_language(localization.active_locale());
    let preset = WebResolution(
        profile_manager
            .as_ref()
            .map(ProfileManager::render_resolution)
            .unwrap_or_default(),
    );

    let window_title = localization.tr("app-title");
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        doc.set_title(&window_title);
    }

    let browser_dpr = web_sys::window()
        .map(|w| w.device_pixel_ratio())
        .unwrap_or(1.0);
    let mut resolution = WindowResolution::default();
    apply_web_resolution(&mut resolution, browser_dpr, &preset);

    let primary_window = Window {
        title: window_title,
        resolution,
        canvas: Some("#skyclock-canvas".to_string()),
        fit_canvas_to_parent: true,
        prevent_default_event_handling: true,
        ..default()
    };

    let seed = (Math::random() * 1_000_000.0) as usize;
    let initial_scene = scene_for_seed(seed);

    let mut app = build_app(PlatformBootstrap {
        config,
        localization,
        profile_manager,
        initial_stage,
        initial_scene,
        primary_window,
        disable_asset_meta_check: true,
    });

    // Finish layout at the old density before the browser resizes the canvas.
    app.insert_resource(preset).add_systems(
        PostUpdate,
        sync_web_resolution.after(bevy::ui::UiSystems::Layout),
    );
    app.run();
}

fn detect_browser_language() -> &'static str {
    let raw = web_sys::window()
        .and_then(|w| w.navigator().language())
        .unwrap_or_else(|| DEFAULT_LANGUAGE.to_string());
    match_supported_locale(&raw)
}

fn load_web_profile_manager(
    default_lang: &str,
) -> (Option<ProfileManager<BoxedProfileStorage>>, usize) {
    match ProfileManager::load_or_init(LocalStorageProfileStorage::new(), default_lang) {
        Ok(mgr) => {
            let stage = mgr
                .active_profile()
                .map(|p| p.difficulty.current_stage)
                .unwrap_or(0);
            (Some(mgr.into_boxed()), stage)
        }
        Err(err) => {
            warn!("localStorage profile store unavailable ({err}); falling back to memory");
            match ProfileManager::load_or_init(InMemoryStorage::new(), default_lang) {
                Ok(mgr) => (Some(mgr.into_boxed()), 0),
                Err(_) => (None, 0),
            }
        }
    }
}
