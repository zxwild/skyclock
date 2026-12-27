//! Lightweight JavaScript bridge for WebAssembly browser & Android tablet UX:
//! - Floating top-of-screen HTML `<input>` bar for soft-keyboard profile name editing
//! - Browser Fullscreen API state & toggling
//! - Synchronizing the active locale with HTML overlays

use js_sys::{Function, Reflect};
use wasm_bindgen::{JsCast, JsValue};

fn web_bridge_obj() -> Option<JsValue> {
    let window = web_sys::window()?;
    let obj = Reflect::get(&window, &JsValue::from_str("__skyclockWeb")).ok()?;
    if obj.is_undefined() || obj.is_null() {
        None
    } else {
        Some(obj)
    }
}

fn call_bridge(method: &str, args: &[JsValue]) -> Option<JsValue> {
    let bridge = web_bridge_obj()?;
    let func_val = Reflect::get(&bridge, &JsValue::from_str(method)).ok()?;
    let func: Function = func_val.dyn_into().ok()?;
    let js_args = js_sys::Array::new();
    for arg in args {
        js_args.push(arg);
    }
    func.apply(&bridge, &js_args).ok()
}

/// Opens the top-of-screen HTML name input bar (positioned safely above Android virtual keyboards).
pub fn open_name_input(current_name: &str, label: &str, done_label: &str) {
    let _ = call_bridge(
        "openNameInput",
        &[
            JsValue::from_str(current_name),
            JsValue::from_str(label),
            JsValue::from_str(done_label),
        ],
    );
}

/// Closes the HTML name input bar if open.
pub fn close_name_input() {
    let _ = call_bridge("closeNameInput", &[]);
}

/// Polls any pending text update from the HTML name input bar.
/// Returns `Some((text, committed))` if the value changed since the last poll.
pub fn consume_name_input() -> Option<(String, bool)> {
    let res = call_bridge("consumeNameInput", &[])?;
    if res.is_undefined() || res.is_null() {
        return None;
    }
    let text = Reflect::get(&res, &JsValue::from_str("value"))
        .ok()?
        .as_string()?;
    let committed = Reflect::get(&res, &JsValue::from_str("committed"))
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    Some((text, committed))
}

/// Returns `true` if the browser Fullscreen API is supported on this device.
pub fn is_fullscreen_supported() -> bool {
    call_bridge("isFullscreenSupported", &[])
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

/// Returns `true` if the document is currently in fullscreen mode.
pub fn is_fullscreen() -> bool {
    web_sys::window()
        .and_then(|w| w.document())
        .is_some_and(|d| d.fullscreen_element().is_some())
}

/// Requests entering or exiting browser fullscreen mode.
pub fn toggle_fullscreen() {
    let _ = call_bridge("toggleFullscreen", &[]);
}

/// Updates the active language code used by HTML overlays (orientation hint, name bar, etc.).
pub fn set_html_language(locale: &str) {
    let _ = call_bridge("setLanguage", &[JsValue::from_str(locale)]);
}

/// Returns `true` on touch-capable mobile phones and tablets.
pub fn is_touch_device() -> bool {
    call_bridge("isTouchDevice", &[])
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

/// Resize the drawing surface without changing the displayed bounds.
pub fn set_canvas_scale(scale: f64) {
    let _ = call_bridge("setCanvasScale", &[JsValue::from_f64(scale)]);
}

/// Returns browser CSS `env(safe-area-inset-*)` values `(left, top, bottom)` in CSS pixels
/// plus any additional host zoom. DPR compensation leaves this at 1.
pub fn safe_area_insets() -> (f32, f32, f32, f32) {
    let Some(res) = call_bridge("getSafeAreaInsets", &[]) else {
        return (0.0, 0.0, 0.0, 1.0);
    };
    let read = |key: &str, fallback: f32| {
        Reflect::get(&res, &JsValue::from_str(key))
            .ok()
            .and_then(|v| v.as_f64())
            .filter(|v| v.is_finite() && *v > 0.0)
            .map(|v| v as f32)
            .unwrap_or(fallback)
    };
    (
        read("left", 0.0),
        read("top", 0.0),
        read("bottom", 0.0),
        read("cssScale", 1.0).max(1.0),
    )
}
