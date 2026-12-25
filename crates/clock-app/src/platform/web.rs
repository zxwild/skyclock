use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowBackendScaleFactorChanged, WindowResolution};
use clock_core::{
    BoxedProfileStorage, DEFAULT_LANGUAGE, InMemoryStorage, LocalStorageProfileStorage,
    ProfileManager,
};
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

fn notify_js_sync_canvas_dpr_cap() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Ok(bridge) = Reflect::get(&window, &JsValue::from_str("__skyclockWeb")) else {
        return;
    };
    if bridge.is_undefined() || bridge.is_null() {
        return;
    }
    if let Ok(val) = Reflect::get(&bridge, &JsValue::from_str("syncCanvasDprCap"))
        && let Ok(func) = val.dyn_into::<Function>()
    {
        let _ = func.call0(&bridge);
    }
}

fn sync_web_dpr_cap(
    mut scale_events: MessageReader<WindowBackendScaleFactorChanged>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    let Some(last) = scale_events.read().last() else {
        return;
    };
    let target = super::web_scale_factor_override(last.scale_factor);
    if let Ok(mut window) = windows.single_mut()
        && window.resolution.scale_factor_override() != target
    {
        window.resolution.set_scale_factor_override(target);
    }
    notify_js_sync_canvas_dpr_cap();
}

fn launch_web_app() {
    let mut config = load_embedded_config();
    let mut localization = load_embedded_localization();

    let browser_lang = detect_browser_language();
    let (profile_manager, initial_stage) = load_web_profile_manager(browser_lang);
    apply_saved_preferences(&mut config, &mut localization, profile_manager.as_ref());

    clock_ui::web_bridge::set_html_language(localization.active_locale());
    notify_js_sync_canvas_dpr_cap();

    let window_title = localization.tr("app-title");
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        doc.set_title(&window_title);
    }

    let browser_dpr = web_sys::window()
        .map(|w| w.device_pixel_ratio())
        .unwrap_or(1.0);
    let mut resolution = WindowResolution::default();
    resolution.set_scale_factor_override(super::web_scale_factor_override(browser_dpr));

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

    app.add_systems(Update, sync_web_dpr_cap);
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
