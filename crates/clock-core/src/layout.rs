use crate::config::LayoutConfig;

/// Pixel rectangle representing a camera `Viewport` or UI panel region.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewportRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Computed layout for the scene viewport, answer panel, and safe maximum clock diameter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameLayout {
    /// Window dimensions after enforcing minimum aspect ratio constraints if requested.
    pub window_width: f32,
    pub window_height: f32,
    /// Current normalized panel reveal fraction in `[0.0, 1.0]`.
    pub panel_reveal: f32,
    /// Camera viewport rectangle for the scene (100% width when closed, the remaining width when open).
    pub scene_viewport: ViewportRect,
    /// Answer panel rectangle anchored to the right side of the window.
    pub answer_panel: ViewportRect,
    /// Fraction of the original scene horizontally cropped symmetrically from EACH side
    /// (left and right) so the clock remains centered and undistorted.
    pub symmetric_horizontal_crop_each_side: f32,
    /// Safe maximum clock diameter in pixels, calculated from the smallest dimension of the
    /// final scene area so the clock is never clipped at any supported aspect ratio.
    pub max_clock_diameter: f32,
    /// Whether the current window meets the minimum aspect ratio (4:3).
    pub meets_min_aspect_ratio: bool,
}

impl FrameLayout {
    /// Computes the frame layout for a window size and panel animation reveal `[0.0, 1.0]`.
    pub fn compute(
        window_width: f32,
        window_height: f32,
        panel_reveal: f32,
        config: &LayoutConfig,
    ) -> Self {
        Self::compute_with_panel_ratio(
            window_width,
            window_height,
            panel_reveal,
            config.answer_panel_width_ratio(),
            config,
        )
    }

    /// Intermediate animation samples must not be snapped to the settings grid.
    pub fn compute_with_panel_ratio(
        window_width: f32,
        window_height: f32,
        panel_reveal: f32,
        panel_ratio: f32,
        config: &LayoutConfig,
    ) -> Self {
        let w = window_width.max(1.0);
        let h = window_height.max(1.0);
        let reveal = panel_reveal.clamp(0.0, 1.0);
        let target_panel_ratio = panel_ratio.clamp(
            f32::from(crate::MIN_ANSWER_PANEL_WIDTH_PERCENT) / 100.,
            f32::from(crate::MAX_ANSWER_PANEL_WIDTH_PERCENT) / 100.,
        );

        let current_panel_ratio = target_panel_ratio * reveal;
        let current_scene_ratio = 1.0 - current_panel_ratio;

        let scene_width = w * current_scene_ratio;
        let panel_width = w * current_panel_ratio;

        // When the viewport narrows from W to scene_width while preserving world vertical scale,
        // the camera naturally shows a centered horizontal slice, cropping equal portions on left and right.
        let symmetric_horizontal_crop_each_side = (1.0 - current_scene_ratio) * 0.5;

        // Spec requirement: max clock diameter is computed from the smallest side of the final scene area
        // so the clock maintains constant size and never clips when the panel slides in.
        let final_scene_width = w * (1.0 - target_panel_ratio);
        let limiting_side = final_scene_width.min(h);
        let max_clock_diameter = limiting_side * config.clock_diameter_margin_ratio;

        let aspect = w / h;
        let meets_min_aspect_ratio = aspect + 1e-4 >= config.min_aspect_ratio;

        Self {
            window_width: w,
            window_height: h,
            panel_reveal: reveal,
            scene_viewport: ViewportRect {
                x: 0.0,
                y: 0.0,
                width: scene_width,
                height: h,
            },
            answer_panel: ViewportRect {
                x: scene_width,
                y: 0.0,
                width: panel_width,
                height: h,
            },
            symmetric_horizontal_crop_each_side,
            max_clock_diameter,
            meets_min_aspect_ratio,
        }
    }

    /// Clamps a candidate `(width, height)` so its aspect ratio is at least `min_aspect_ratio` (4:3).
    pub fn clamp_window_to_min_aspect(
        width: f32,
        height: f32,
        config: &LayoutConfig,
    ) -> (f32, f32) {
        let min_w = config.min_window_width.max(320.0);
        let min_h = config.min_window_height.max(240.0);
        let mut w = width.max(min_w);
        let h = height.max(min_h);
        let min_required_width = h * config.min_aspect_ratio;
        if w < min_required_width {
            w = min_required_width;
        }
        (w, h)
    }
}
