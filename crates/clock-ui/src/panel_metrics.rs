//! Geometry in Bevy UI units, before global UI scaling and display DPI.
use bevy::prelude::Resource;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelMode {
    Narrow,
    Compact,
    Regular,
}

/// All dimensions use the full panel box, even while the panel is sliding.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct AnswerPanelMetrics {
    pub mode: PanelMode,
    pub show_seconds: bool,
    pub twelve_hour: bool,
    pub show_steppers: bool,
    pub padding: f32,
    pub border: f32,
    pub content_width: f32,
    pub row_gap: f32,
    pub heading_font: f32,
    pub heading_gap: f32,
    pub gear: f32,
    pub settings_font: f32,
    pub settings_size: f32,
    pub column_width: f32,
    pub column_min: f32,
    pub column_max: f32,
    pub column_gap: f32,
    pub column_row_gap: f32,
    pub label_font: f32,
    pub step_height: f32,
    pub step_font: f32,
    pub drum_height: f32,
    pub drum_radius: f32,
    pub digits: f32,
    pub band_height: f32,
    pub cap_height: f32,
    pub colon_width: f32,
    pub colon_font: f32,
    pub colon_margin: f32,
    pub period_height: f32,
    pub period_font: f32,
    pub period_icon: f32,
    pub period_gap: f32,
    pub period_padding: f32,
    pub period_icon_gap: f32,
    pub banner_min: f32,
    pub banner_font: f32,
    pub banner_padding: f32,
    pub submit_height: f32,
    pub submit_font: f32,
    pub submit_padding: f32,
}

impl AnswerPanelMetrics {
    pub const MAX_CONTENT_WIDTH: f32 = 540.;
    pub const LINE_HEIGHT: f32 = 1.1;

    pub fn compute(width: f32, height: f32, show_seconds: bool, twelve_hour: bool) -> Self {
        Self::compute_with_steppers(width, height, show_seconds, twelve_hour, true)
    }

    pub fn compute_with_steppers(
        width: f32,
        height: f32,
        show_seconds: bool,
        twelve_hour: bool,
        show_steppers: bool,
    ) -> Self {
        // 422 = 2*24 padding + 4 border + 3*104 columns + 2*13 colons + 4*8 gaps.
        let mode = if width >= 422. {
            PanelMode::Regular
        } else if width >= 300. {
            PanelMode::Compact
        } else {
            PanelMode::Narrow
        };
        let t = ((width - 210.) / 212.).clamp(0., 1.);
        let px = |small: f32, full: f32| small + t * (full - small);
        // Bevy keys its glyph atlases by the exact float bits of each font size.
        // Reuse a bounded set of sizes throughout the animation at a given UI scale.
        let font = |small, full| px(small, full).round();
        let padding = px(10., 24.);
        let border = 4.;
        let content_width = (width - 2. * padding - border).min(Self::MAX_CONTENT_WIDTH);
        let columns = if show_seconds { 3. } else { 2. };
        let column_gap = px(2., 8.);
        let colon_width = px(9., 13.);
        let column_max = 146.;
        let column_width = ((content_width - (columns - 1.) * (colon_width + 2. * column_gap))
            / columns)
            .min(column_max);
        let column_row_gap = px(4., 6.);
        let step_height = px(42., 46.);
        let base_drum_height = px(114., 166.);
        let (drum_height, drum_radius, cap_height) = if show_steppers {
            (base_drum_height, px(44., 64.), px(17., 26.))
        } else {
            // Reclaim the exact height of the two hidden stepper buttons and their gaps so
            // the drum expands organically to reveal 5 readable digits while preserving the
            // column's vertical center and colon alignment.
            let expanded_height = base_drum_height + 2. * step_height + 2. * column_row_gap;
            (
                expanded_height,
                (expanded_height * 0.455).round(),
                px(26., 38.),
            )
        };
        let mut m = Self {
            mode,
            show_seconds,
            twelve_hour,
            show_steppers,
            padding,
            border,
            content_width,
            row_gap: px(8., 14.),
            heading_font: font(18., 32.),
            heading_gap: px(6., 10.),
            gear: 24.,
            settings_font: 15.,
            settings_size: 44.,
            column_width,
            column_min: column_width.clamp(48., 104.),
            column_max,
            column_gap,
            column_row_gap,
            label_font: font(16., 24.),
            step_height,
            step_font: font(24., 30.),
            drum_height,
            drum_radius,
            digits: font(25., 40.),
            band_height: px(36., 54.),
            cap_height,
            colon_width,
            colon_font: font(23., 38.),
            colon_margin: px(22., 32.),
            period_height: px(46., 62.),
            period_font: font(14., 18.),
            period_icon: px(24., 32.),
            period_gap: px(6., 12.),
            period_padding: px(5., 10.),
            period_icon_gap: px(4., 8.),
            banner_min: 64.,
            banner_padding: px(6., 16.),
            banner_font: match mode {
                PanelMode::Narrow => 15.,
                PanelMode::Compact => 19.,
                PanelMode::Regular => 22.,
            },
            submit_height: px(54., 68.),
            submit_font: font(20., 28.),
            submit_padding: px(10., 24.),
        };
        // Give multi-line feedback priority over decorative whitespace.
        let gaps = if twelve_hour { 4. } else { 3. };
        m.row_gap = (m.row_gap - (m.required_height() - height).max(0.) / gaps).max(2.);
        m
    }

    pub fn column_height(&self) -> f32 {
        let steppers = if self.show_steppers {
            2. * self.step_height + 2. * self.column_row_gap
        } else {
            0.
        };
        self.label_font * 1.2 + 2. + self.drum_height + steppers + self.column_row_gap
    }

    /// Reserve two heading lines and the longest bundled correction, including seconds.
    pub fn required_height(&self) -> f32 {
        let lines = match self.mode {
            PanelMode::Narrow => 6.,
            PanelMode::Compact => 4.,
            PanelMode::Regular => 3.,
        };
        let banner = self
            .banner_min
            .max(18. + lines * Self::LINE_HEIGHT * self.banner_font);
        let period = if !self.twelve_hour {
            0.
        } else if self.mode == PanelMode::Narrow {
            2. * self.period_height + self.period_gap + self.row_gap
        } else {
            self.period_height
                .max(30. + 2. * self.period_font * Self::LINE_HEIGHT)
                + self.row_gap
        };
        2. * self.padding
            + 3. * self.row_gap
            + 4.
            + self
                .settings_size
                .max(2. * Self::LINE_HEIGHT * self.heading_font)
            + self.column_height()
            + period
            + banner
            + self.submit_height
    }

    /// Conservative advances in em for the widest bold unit label in each locale.
    pub fn short_labels(&self, locale: &str) -> bool {
        let em = match locale {
            "ja" | "zh-CN" => 1.2,
            "de" | "fr" | "es" if self.show_seconds => 5.7,
            "ru" if !self.show_seconds => 4.6,
            _ => 5.3,
        };
        self.column_width < self.label_font * em
    }
}
