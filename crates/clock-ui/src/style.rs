use bevy::prelude::*;
use bevy::text::{FontSize, FontSource, FontWeight};

const UI_FONT_FAMILIES: &str = "Nunito, Noto Sans SC, Noto Sans JP, Helvetica Neue, Arial, Segoe UI, Noto Sans, DejaVu Sans, PingFang SC, Hiragino Sans, sans-serif";

/// Shared child-friendly font stack powered by embedded Nunito (Latin, Cyrillic, European scripts)
/// with on-demand/system CJK fallbacks via Bevy 0.20's Parley text shaping.
pub fn ui_font(size: f32) -> TextFont {
    TextFont {
        font: FontSource::families(UI_FONT_FAMILIES),
        font_size: FontSize::Px(size),
        ..default()
    }
}

/// Heavy extra-bold font variant (`FontWeight::BLACK` / 900) for high-emphasis labels
/// such as roller headers ("Hours", "Minutes", "Seconds").
pub fn ui_font_bold(size: f32) -> TextFont {
    TextFont {
        font: FontSource::families(UI_FONT_FAMILIES),
        font_size: FontSize::Px(size),
        weight: FontWeight::BLACK,
        ..default()
    }
}

/// Cohesive warm storybook palette for UI controls, rollers, and modals.
pub mod palette {
    use bevy::prelude::Color;

    pub const INK_DARK: Color = Color::srgb(0.15, 0.19, 0.29);
    pub const INK_MUTED: Color = Color::srgb(0.38, 0.43, 0.54);
    pub const CREAM_BG: Color = Color::srgb(0.99, 0.97, 0.92);
    pub const CARD_BG: Color = Color::srgb(0.95, 0.92, 0.85);
    pub const CARD_BORDER: Color = Color::srgb(0.84, 0.77, 0.64);
    pub const DRUM_BG: Color = Color::srgb(1.0, 0.99, 0.96);
    pub const DRUM_WINDOW: Color = Color::srgba(0.99, 0.85, 0.42, 0.30);
    pub const DRUM_WINDOW_BORDER: Color = Color::srgb(0.88, 0.67, 0.22);
    pub const STEP_BTN_BG: Color = Color::srgb(0.92, 0.88, 0.79);
    pub const STEP_BTN_HOVER: Color = Color::srgb(0.87, 0.81, 0.69);

    pub const ANSWER_BTN_BG: Color = Color::srgb(0.18, 0.66, 0.39);
    pub const ANSWER_BTN_HOVER: Color = Color::srgb(0.22, 0.74, 0.45);
    pub const ANSWER_BTN_BORDER: Color = Color::srgb(0.11, 0.45, 0.25);
    pub const ANSWER_BTN_DISABLED: Color = Color::srgb(0.87, 0.88, 0.90);
    pub const ANSWER_BTN_DISABLED_BORDER: Color = Color::srgb(0.72, 0.74, 0.77);

    pub const DAY_ACTIVE_BG: Color = Color::srgb(1.0, 0.86, 0.40);
    pub const DAY_ACTIVE_BORDER: Color = Color::srgb(0.86, 0.56, 0.12);
    pub const NIGHT_ACTIVE_BG: Color = Color::srgb(0.19, 0.26, 0.50);
    pub const NIGHT_ACTIVE_BORDER: Color = Color::srgb(0.46, 0.58, 0.88);
    pub const PERIOD_INACTIVE_BG: Color = Color::srgb(0.91, 0.89, 0.83);

    pub const SUCCESS_BG: Color = Color::srgb(0.84, 0.96, 0.87);
    pub const SUCCESS_BORDER: Color = Color::srgb(0.20, 0.66, 0.38);
    pub const CORRECTION_BG: Color = Color::srgb(0.99, 0.91, 0.84);
    pub const CORRECTION_BORDER: Color = Color::srgb(0.86, 0.44, 0.24);

    pub const MODAL_BACKDROP: Color = Color::srgba(0.08, 0.10, 0.18, 0.62);
    pub const HUD_PILL_BG: Color = Color::srgba(0.99, 0.97, 0.92, 0.92);
    pub const HUD_FULLSCREEN_BG: Color = Color::srgba(0.99, 0.97, 0.92, 0.16);
    pub const HUD_FULLSCREEN_HOVER_BG: Color = Color::srgba(0.99, 0.97, 0.92, 0.42);
    pub const HUD_FULLSCREEN_BORDER: Color = Color::srgba(0.99, 0.97, 0.92, 0.34);
    pub const HUD_FULLSCREEN_ICON_ALPHA: f32 = 0.92;
    pub const SCROLLBAR_TRACK: Color = Color::srgba(0.84, 0.77, 0.64, 0.32);
    pub const SCROLLBAR_THUMB: Color = Color::srgba(0.62, 0.52, 0.38, 0.78);
    pub const SCROLLBAR_THUMB_HOVER: Color = Color::srgba(0.22, 0.50, 0.82, 0.88);
    pub const PRIMARY_BTN: Color = Color::srgb(0.22, 0.50, 0.82);
    pub const DANGER_BTN: Color = Color::srgb(0.82, 0.30, 0.28);
}
