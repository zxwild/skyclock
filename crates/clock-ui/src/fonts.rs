//! Embedded cross-platform UI font registration and on-demand Web CJK font loading.
//!
//! Embeds the open-source Nunito variable font (OFL, Latin + Cyrillic + European scripts,
//! weights 200..900) so desktop and web render the exact same rounded child-friendly typography.
//! On WebAssembly, Chinese (`zh-CN`) and Japanese (`ja`) fonts are fetched lazily on demand when
//! those locales are selected, avoiding a multi-megabyte upfront download.

use bevy::prelude::*;
use bevy::text::Font;

#[cfg(target_arch = "wasm32")]
use std::collections::HashSet;
#[cfg(target_arch = "wasm32")]
use std::sync::{Arc, Mutex};

#[cfg(target_arch = "wasm32")]
use clock_engine::resources::LocalizationResource;

/// Embedded Nunito variable TrueType font (Regular through Black; Latin, Cyrillic, es/de/fr).
pub const EMBEDDED_NUNITO_TTF: &[u8] = include_bytes!("../assets/fonts/Nunito-Variable.ttf");

/// CDN URL for lazy on-demand Simplified Chinese (`zh-CN`) font loading on WebAssembly.
pub const WEB_FONT_URL_ZH_CN: &str =
    "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/notosanssc/NotoSansSC%5Bwght%5D.ttf";

/// CDN URL for lazy on-demand Japanese (`ja`) font loading on WebAssembly.
pub const WEB_FONT_URL_JA: &str =
    "https://cdn.jsdelivr.net/gh/google/fonts@main/ofl/notosansjp/NotoSansJP%5Bwght%5D.ttf";

/// Returns the lazy CJK font URL for locales that require glyphs outside Nunito's coverage.
pub fn cjk_font_url_for_locale(locale: &str) -> Option<&'static str> {
    if locale.starts_with("zh") {
        Some(WEB_FONT_URL_ZH_CN)
    } else if locale.starts_with("ja") {
        Some(WEB_FONT_URL_JA)
    } else {
        None
    }
}

#[cfg(target_arch = "wasm32")]
type PendingFontQueue = Arc<Mutex<Vec<(String, Vec<u8>)>>>;

/// Keeps embedded and dynamically loaded [`Font`] handles alive for the lifetime of the app.
#[derive(Resource, Default)]
pub struct LoadedUiFonts {
    handles: Vec<Handle<Font>>,
    #[cfg(target_arch = "wasm32")]
    requested_locales: HashSet<String>,
    #[cfg(target_arch = "wasm32")]
    pending_bytes: PendingFontQueue,
}

impl LoadedUiFonts {
    pub fn handle_count(&self) -> usize {
        self.handles.len()
    }
}

/// Registers the embedded Nunito variable font into Bevy's `Assets<Font>` collection.
///
/// Bevy 0.20's Parley pipeline automatically indexes newly added `Font` assets by their internal
/// family name (`"Nunito"`) and re-shapes any `TextFont` referencing it.
pub fn register_embedded_ui_fonts(
    mut loaded: ResMut<LoadedUiFonts>,
    fonts: Option<ResMut<Assets<Font>>>,
) {
    let Some(mut fonts) = fonts else {
        return;
    };
    if !loaded.handles.is_empty() {
        return;
    }
    let handle = fonts.add(Font::from_bytes(EMBEDDED_NUNITO_TTF.to_vec()));
    loaded.handles.push(handle);
}

/// On WebAssembly, triggers lazy CDN fetches for CJK fonts when `zh-CN` or `ja` is active
/// and registers completed font downloads into Bevy's `Assets<Font>`.
#[cfg(target_arch = "wasm32")]
pub fn sync_web_cjk_fonts(
    i18n: Option<Res<LocalizationResource>>,
    mut loaded: ResMut<LoadedUiFonts>,
    fonts: Option<ResMut<Assets<Font>>>,
) {
    // 1. Drain any completed async font downloads into Bevy's Font asset store.
    if let Some(mut fonts) = fonts {
        let ready: Vec<(String, Vec<u8>)> = loaded
            .pending_bytes
            .lock()
            .map(|mut q| std::mem::take(&mut *q))
            .unwrap_or_default();

        for (locale, bytes) in ready {
            info!(
                "Registered on-demand CJK font for locale '{locale}' ({} bytes)",
                bytes.len()
            );
            let handle = fonts.add(Font::from_bytes(bytes));
            loaded.handles.push(handle);
        }
    }

    // 2. Kick off an async fetch if the active locale needs a CJK font not yet requested.
    let Some(i18n) = i18n else {
        return;
    };
    let locale = i18n.0.active_locale().to_string();
    let Some(url) = cjk_font_url_for_locale(&locale) else {
        return;
    };
    if loaded.requested_locales.contains(&locale) {
        return;
    }
    loaded.requested_locales.insert(locale.clone());

    let sink = Arc::clone(&loaded.pending_bytes);
    wasm_bindgen_futures::spawn_local(async move {
        match fetch_font_bytes(url).await {
            Ok(bytes) => {
                if let Ok(mut q) = sink.lock() {
                    q.push((locale, bytes));
                }
            }
            Err(err) => {
                warn!("Failed to fetch on-demand CJK font for '{locale}' from {url}: {err}");
            }
        }
    });
}

#[cfg(target_arch = "wasm32")]
async fn fetch_font_bytes(url: &str) -> Result<Vec<u8>, String> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;

    let window = web_sys::window().ok_or_else(|| "browser window unavailable".to_string())?;
    let opts = web_sys::RequestInit::new();
    opts.set_method("GET");
    opts.set_mode(web_sys::RequestMode::Cors);

    let request = web_sys::Request::new_with_str_and_init(url, &opts)
        .map_err(|e| format!("request init failed: {e:?}"))?;
    let resp_val = JsFuture::from(window.fetch_with_request(&request))
        .await
        .map_err(|e| format!("fetch failed: {e:?}"))?;
    let resp: web_sys::Response = resp_val
        .dyn_into()
        .map_err(|_| "unexpected fetch response type".to_string())?;
    if !resp.ok() {
        return Err(format!("HTTP {}", resp.status()));
    }
    let buf_promise = resp
        .array_buffer()
        .map_err(|e| format!("array_buffer failed: {e:?}"))?;
    let buf = JsFuture::from(buf_promise)
        .await
        .map_err(|e| format!("array_buffer await failed: {e:?}"))?;
    let bytes = js_sys::Uint8Array::new(&buf).to_vec();
    if bytes.len() < 1024 {
        return Err("downloaded font payload unexpectedly small".to_string());
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_nunito_is_valid_truetype_binary() {
        assert!(EMBEDDED_NUNITO_TTF.len() > 100_000);
        // TrueType SFNT header tag: 0x00010000
        assert_eq!(&EMBEDDED_NUNITO_TTF[..4], &[0x00, 0x01, 0x00, 0x00]);
    }

    #[test]
    fn cjk_font_urls_resolve_only_for_cjk_locales() {
        assert_eq!(cjk_font_url_for_locale("zh-CN"), Some(WEB_FONT_URL_ZH_CN));
        assert_eq!(cjk_font_url_for_locale("ja"), Some(WEB_FONT_URL_JA));
        assert_eq!(cjk_font_url_for_locale("en"), None);
        assert_eq!(cjk_font_url_for_locale("ru"), None);
        assert_eq!(cjk_font_url_for_locale("de"), None);
        assert_eq!(cjk_font_url_for_locale("fr"), None);
        assert_eq!(cjk_font_url_for_locale("es"), None);
    }
}
