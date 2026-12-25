#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(not(target_arch = "wasm32"))]
pub use native::run;
#[cfg(target_arch = "wasm32")]
pub use web::run;

/// Maximum effective device pixel ratio rendered by the web WebGPU swapchain.
/// Paired with the matching CSS `#canvas-host` scale in `web/index.html` so logical
/// layout and pointer coordinates remain 1:1 while high-DPI mobile GPUs shade far fewer pixels.
pub const MAX_WEB_DPR: f32 = 1.75;

/// Returns `Some(MAX_WEB_DPR)` when `browser_dpr` exceeds [`MAX_WEB_DPR`], or `None`
/// to let the browser's native DPR pass through untouched.
pub fn web_scale_factor_override(browser_dpr: f64) -> Option<f32> {
    if browser_dpr.is_finite() && browser_dpr > f64::from(MAX_WEB_DPR) {
        Some(MAX_WEB_DPR)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{MAX_WEB_DPR, web_scale_factor_override};

    #[test]
    fn web_dpr_cap_only_overrides_above_threshold() {
        assert_eq!(web_scale_factor_override(1.0), None);
        assert_eq!(web_scale_factor_override(1.5), None);
        assert_eq!(web_scale_factor_override(1.75), None);
        assert_eq!(web_scale_factor_override(2.0), Some(MAX_WEB_DPR));
        assert_eq!(web_scale_factor_override(2.75), Some(MAX_WEB_DPR));
        assert_eq!(web_scale_factor_override(3.0), Some(MAX_WEB_DPR));
        assert_eq!(web_scale_factor_override(f64::NAN), None);
        assert_eq!(web_scale_factor_override(f64::INFINITY), None);
    }
}
