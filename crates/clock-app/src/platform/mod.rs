#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(not(target_arch = "wasm32"))]
pub use native::run;
#[cfg(target_arch = "wasm32")]
pub use web::run;

/// Maximum effective device pixel ratio rendered by the web WebGPU swapchain.
pub const MAX_WEB_DPR: f32 = 1.75;

/// Apply the preset after capping DPR, including on standard-density displays.
/// The inverse CSS transform keeps the window and pointer in logical pixels.
pub fn web_render_scale(
    browser_dpr: f64,
    preset: clock_core::RenderResolution,
) -> (Option<f32>, f64) {
    if !browser_dpr.is_finite() || browser_dpr <= 0.0 {
        return (None, 1.0);
    }
    let effective = browser_dpr.min(f64::from(MAX_WEB_DPR)) * (f64::from(preset.percent()) / 100.);
    (
        (effective < browser_dpr).then_some(effective as f32),
        browser_dpr / effective,
    )
}

#[cfg(test)]
mod tests {
    use super::web_render_scale;
    use clock_core::RenderResolution::*;

    #[test]
    fn resolution_preserves_logical_size_and_input_across_browser_densities() {
        for dpr in [1.0_f64, 1.25, 1.75, 2., 2.75, 3.] {
            for (preset, factor) in [
                (Maximum, 1.),
                (High, 0.9),
                (Medium, 0.8),
                (Low, 0.7),
                (Minimum, 0.6),
            ] {
                let (target, css) = web_render_scale(dpr, preset);
                assert_eq!(target.is_none(), dpr <= 1.75 && preset == Maximum);
                let effective = target.map(f64::from).unwrap_or(dpr);
                assert!((effective - dpr.min(1.75) * factor).abs() < 1e-6);
                // A browser pointer at 713 CSS pixels travels through the scaled canvas and winit.
                assert!((713. / css * dpr / effective - 713.).abs() < 0.001);
            }
        }
        for dpr in [0., -1., f64::NAN, f64::INFINITY] {
            assert_eq!(web_render_scale(dpr, Medium), (None, 1.));
        }
    }
}
