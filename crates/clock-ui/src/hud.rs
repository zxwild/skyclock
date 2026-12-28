use bevy::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};
use clock_core::{AudioCue, GameLoopPhase};
use clock_engine::game_loop::GameLoopState;
use clock_engine::resources::{
    ActiveDifficulty, AudioCueMessage, GameConfigResource, LocalizationResource,
    ProfileManagerResource,
};
use clock_engine::scene_plugin::CelestialDisc;
use clock_engine::viewport::{LayoutState, WORLD_HEIGHT, compute_responsive_ui_scale};

use crate::icons::UiIcons;
use crate::modals::{ActiveModal, UiScreenState};
use crate::style::{palette, ui_font, ui_font_bold};

#[derive(Component)]
pub(crate) struct HudBar;

const HUD_INSET: Vec2 = Vec2::new(16., 14.);
/// Real CSS viewport height threshold (landscape phone screens) for compact mobile HUD corner clearance.
const SMALL_MOBILE_MAX_HEIGHT_CSS: f32 = 560.0;
/// Left & vertical insets in real CSS pixels on compact mobile phone screens (~3.8% left, ~6.8% top/bottom on Pixel 5).
const SMALL_MOBILE_MIN_LEFT_INSET_CSS: f32 = 32.0;
const SMALL_MOBILE_MIN_VERTICAL_INSET_CSS: f32 = 27.0;
/// Modest corner insets in real CSS pixels on larger touch tablets.
const TABLET_MIN_LEFT_INSET_CSS: f32 = 24.0;
const TABLET_MIN_VERTICAL_INSET_CSS: f32 = 16.0;
const HUD_PADDING: UiRect = UiRect::axes(Val::Px(12.), Val::Px(7.));
const HUD_GAP: Val = Val::Px(8.);
/// Shared height for the top-left profile pill and bottom-left fullscreen square button
/// (34px avatar + 7px*2 padding + 2px*2 border = 52px).
pub(crate) const HUD_CONTROL_HEIGHT: f32 = 52.0;

/// Computes responsive `(top_left, bottom_left)` HUD insets in Bevy UI units.
///
/// Desktop windows keep the compact `HUD_INSET` (`16, 14`), while touch mobile screens and
/// browsers reporting non-zero CSS `env(safe-area-inset-*)` values add DPR-accurate corner
/// clearance so rounded phone corners and landscape camera cutouts never clip left HUD widgets
/// without pushing the profile pill onto the clock.
pub(crate) fn compute_hud_insets(
    window_width: f32,
    window_height: f32,
    is_mobile_touch: bool,
    safe_left_css: f32,
    safe_top_css: f32,
    safe_bottom_css: f32,
    canvas_css_scale: f32,
) -> (Vec2, Vec2) {
    let safe_left = safe_left_css.max(0.0);
    let safe_top = safe_top_css.max(0.0);
    let safe_bottom = safe_bottom_css.max(0.0);

    if !is_mobile_touch && safe_left <= 0.0 && safe_top <= 0.0 && safe_bottom <= 0.0 {
        return (HUD_INSET, HUD_INSET);
    }

    let css_scale = canvas_css_scale.max(1.0);
    let ui = compute_responsive_ui_scale(window_width, window_height).max(0.25);
    let real_h_css = window_height * css_scale;
    let is_small_mobile = is_mobile_touch && real_h_css < SMALL_MOBILE_MAX_HEIGHT_CSS;

    let (min_left_css, min_vert_css, safe_pad_x, safe_pad_y) = if is_small_mobile {
        (
            SMALL_MOBILE_MIN_LEFT_INSET_CSS,
            SMALL_MOBILE_MIN_VERTICAL_INSET_CSS,
            6.0,
            6.0,
        )
    } else if is_mobile_touch {
        (
            TABLET_MIN_LEFT_INSET_CSS,
            TABLET_MIN_VERTICAL_INSET_CSS,
            12.0,
            10.0,
        )
    } else {
        (0.0, 0.0, 12.0, 10.0)
    };

    let target_left_css = (safe_left + safe_pad_x).max(min_left_css);
    let target_top_css = (safe_top + safe_pad_y).max(min_vert_css);
    let target_bottom_css = (safe_bottom + safe_pad_y).max(min_vert_css);

    // Divide by `ui * css_scale` because `#canvas-host` is scaled up by `css_scale` when DPR > 1.75.
    let css_to_ui = ui * css_scale;
    let max_left_ui = ((window_width / ui) * 0.08).max(HUD_INSET.x);
    let max_vert_ui = ((window_height / ui) * 0.12).max(HUD_INSET.y);
    let left_ui = (target_left_css / css_to_ui).clamp(HUD_INSET.x, max_left_ui);
    let top_ui = (target_top_css / css_to_ui).clamp(HUD_INSET.y, max_vert_ui);
    let bottom_ui = (target_bottom_css / css_to_ui).clamp(HUD_INSET.y, max_vert_ui);

    (Vec2::new(left_ui, top_ui), Vec2::new(left_ui, bottom_ui))
}

fn live_hud_insets(layout: &LayoutState) -> (Vec2, Vec2) {
    #[cfg(target_arch = "wasm32")]
    let (is_mobile, safe) = (
        crate::web_bridge::is_touch_device(),
        crate::web_bridge::safe_area_insets(),
    );
    #[cfg(not(target_arch = "wasm32"))]
    let (is_mobile, safe_left, safe_top, safe_bottom, css_scale) = (false, 0.0, 0.0, 0.0, 1.0);
    #[cfg(target_arch = "wasm32")]
    let (safe_left, safe_top, safe_bottom, css_scale) =
        (safe.left, safe.top, safe.bottom, safe.css_scale);

    compute_hud_insets(
        layout.frame.window_width,
        layout.frame.window_height,
        is_mobile,
        safe_left,
        safe_top,
        safe_bottom,
        css_scale,
    )
}

fn live_fps_top_right_inset(layout: &LayoutState) -> Vec2 {
    #[cfg(target_arch = "wasm32")]
    let (is_mobile, safe_right, safe_top, css_scale) = {
        let safe = crate::web_bridge::safe_area_insets();
        (
            crate::web_bridge::is_touch_device(),
            safe.right,
            safe.top,
            safe.css_scale,
        )
    };
    #[cfg(not(target_arch = "wasm32"))]
    let (is_mobile, safe_right, safe_top, css_scale) = (false, 0.0, 0.0, 1.0);

    let (edge_inset, _) = compute_hud_insets(
        layout.frame.window_width,
        layout.frame.window_height,
        is_mobile,
        safe_right,
        safe_top,
        0.0,
        css_scale,
    );
    let ui = compute_responsive_ui_scale(layout.frame.window_width, layout.frame.window_height)
        .max(0.25);
    let visible_panel_w_ui =
        (layout.frame.window_width - layout.frame.scene_viewport.width).max(0.0) / ui;
    // Stay in the top-right corner of the active scene viewport: at the outer screen edge
    // during 100% mode, gliding smoothly beside the answer panel divider so the Settings
    // gear button is never obscured.
    let right_ui = (visible_panel_w_ui + HUD_INSET.x).max(edge_inset.x);
    Vec2::new(right_ui, edge_inset.y)
}

/// Fixed 100 ms window FPS averager that updates the displayed value strictly once per window.
#[derive(Resource, Debug, Default)]
pub(crate) struct FpsCounterSampler {
    elapsed_secs: f32,
    frame_count: u32,
    displayed_fps: Option<u32>,
}

impl FpsCounterSampler {
    /// Averaging and refresh interval in seconds (100 ms).
    pub(crate) const WINDOW_SECS: f32 = 0.1;
    /// Tolerance for f32 accumulation rounding (e.g. `0.040 + 0.040 + 0.020 == 0.099999994`).
    const WINDOW_EPSILON_SECS: f32 = 1e-5;

    /// Resets accumulated frames and clears the last displayed sample (called when toggled off).
    pub(crate) fn reset(&mut self) {
        self.elapsed_secs = 0.0;
        self.frame_count = 0;
        self.displayed_fps = None;
    }

    /// Records one rendered frame delta (`dt_secs`) and returns `Some(avg_fps)` once the
    /// accumulated window reaches `100 ms`.
    pub(crate) fn record_frame(&mut self, dt_secs: f32) -> Option<u32> {
        if !dt_secs.is_finite() || dt_secs <= 0.0 {
            return None;
        }
        self.elapsed_secs += dt_secs;
        self.frame_count += 1;
        if self.elapsed_secs + Self::WINDOW_EPSILON_SECS >= Self::WINDOW_SECS {
            let avg = (self.frame_count as f32 / self.elapsed_secs)
                .round()
                .clamp(0.0, 9999.0) as u32;
            self.elapsed_secs = 0.0;
            self.frame_count = 0;
            self.displayed_fps = Some(avg);
            Some(avg)
        } else {
            None
        }
    }

    #[cfg(test)]
    pub(crate) fn displayed_fps(&self) -> Option<u32> {
        self.displayed_fps
    }
}

#[derive(Component)]
struct HudProfileButton;

#[derive(Component)]
struct HudProfileAvatar;

#[derive(Component)]
struct HudProfileNameText;

#[derive(Component)]
struct HudStageBadgeText;

#[derive(Component)]
struct HudFullscreenButton;

#[derive(Component)]
struct HudFullscreenIcon;

#[derive(Component)]
struct HudFpsBadge;

#[derive(Component)]
struct HudFpsText;

/// Tracks desktop window maximized state across fullscreen transitions so exiting fullscreen
/// restores maximization when the window was maximized beforehand (even across async OS
/// transitions such as macOS native fullscreen Spaces).
#[cfg(not(target_arch = "wasm32"))]
#[derive(Resource, Debug, Default)]
pub(crate) struct DesktopFullscreenState {
    last_windowed_maximized: bool,
    restore_maximized_on_exit: bool,
    enter_requested: bool,
    was_fullscreen: bool,
    primed_in_fullscreen: bool,
    restore_watch_secs: f32,
    restore_retry_cooldown_secs: f32,
    restore_issued_after_exit: bool,
}

#[cfg(not(target_arch = "wasm32"))]
impl DesktopFullscreenState {
    /// Covers async fullscreen exit animations (e.g. macOS Spaces where winit clears
    /// `fullscreen()` immediately on `set_fullscreen(None)` and only runs
    /// `restore_state_from_fullscreen()` ~0.7–1.0s later in `windowDidExitFullScreen:`).
    const POST_EXIT_WATCH_SECS: f32 = 1.5;
    const RESTORE_RETRY_INTERVAL_SECS: f32 = 0.12;

    /// Records a user click requesting entry into fullscreen before the OS completes the transition.
    pub(crate) fn note_enter_requested(&mut self, live_maximized: bool) {
        self.restore_maximized_on_exit = live_maximized || self.last_windowed_maximized;
        self.enter_requested = true;
        self.primed_in_fullscreen = false;
        self.restore_watch_secs = 0.0;
        self.restore_retry_cooldown_secs = 0.0;
        self.restore_issued_after_exit = false;
    }

    /// Records a user click requesting exit from fullscreen.
    pub(crate) fn note_exit_requested(&mut self) {
        if self.enter_requested && !self.was_fullscreen {
            // Cancelled before OS finished entering fullscreen; still restore if needed.
            self.enter_requested = false;
            self.primed_in_fullscreen = false;
            if self.restore_maximized_on_exit {
                self.restore_maximized_on_exit = false;
                self.restore_watch_secs = Self::POST_EXIT_WATCH_SECS;
                self.restore_retry_cooldown_secs = 0.0;
                self.restore_issued_after_exit = false;
            }
        }
    }

    /// Advances the state machine for one frame. Returns `true` when the caller should issue
    /// `window.set_maximized(true)` to prime or restore the pre-fullscreen maximized state.
    ///
    /// When `prime_in_fullscreen` is `true` (macOS), issuing `set_maximized(true)` once while
    /// fullscreen and `!live_maximized` primes winit's internal `maximized` flag without leaving
    /// fullscreen, so `windowDidExitFullScreen:` restores zoom natively; keeping the post-exit
    /// watch active also catches late un-maximize callbacks if `isZoomed()` stayed true during
    /// the Space transition.
    pub(crate) fn step(
        &mut self,
        live_fullscreen: bool,
        live_maximized: bool,
        window_mode_is_windowed: bool,
        prime_in_fullscreen: bool,
        dt: f32,
    ) -> bool {
        if live_fullscreen {
            if !self.was_fullscreen && !self.enter_requested {
                // Fullscreen entered via OS shortcut / traffic-light button.
                self.restore_maximized_on_exit = self.last_windowed_maximized;
                self.primed_in_fullscreen = false;
            }
            self.enter_requested = false;
            self.was_fullscreen = true;
            self.restore_watch_secs = 0.0;
            self.restore_retry_cooldown_secs = 0.0;
            self.restore_issued_after_exit = false;
            if prime_in_fullscreen
                && self.restore_maximized_on_exit
                && !self.primed_in_fullscreen
                && !live_maximized
            {
                self.primed_in_fullscreen = true;
                return true;
            }
            return false;
        }

        if self.was_fullscreen {
            // OS just finished leaving fullscreen (or winit began async exit transition).
            self.was_fullscreen = false;
            self.primed_in_fullscreen = false;
            if self.restore_maximized_on_exit {
                self.restore_maximized_on_exit = false;
                self.restore_watch_secs = Self::POST_EXIT_WATCH_SECS;
                self.restore_retry_cooldown_secs = 0.0;
                self.restore_issued_after_exit = false;
            }
        }

        if self.restore_watch_secs > 0.0 {
            let dt = dt.max(0.0);
            self.restore_watch_secs = (self.restore_watch_secs - dt).max(0.0);
            if live_maximized {
                self.last_windowed_maximized = true;
                if self.restore_issued_after_exit || !prime_in_fullscreen {
                    self.restore_watch_secs = 0.0;
                    self.restore_retry_cooldown_secs = 0.0;
                }
                return false;
            }
            self.restore_retry_cooldown_secs = (self.restore_retry_cooldown_secs - dt).max(0.0);
            if self.restore_retry_cooldown_secs <= 0.0 {
                self.restore_retry_cooldown_secs = Self::RESTORE_RETRY_INTERVAL_SECS;
                self.restore_issued_after_exit = true;
                return true;
            }
            return false;
        }

        if window_mode_is_windowed && !self.enter_requested {
            self.last_windowed_maximized = live_maximized;
        }

        false
    }
}

/// Compact HUD widgets: top-left user profile pill and bottom-left translucent fullscreen toggle.
/// All secondary controls (World, Language, Statistics) live inside the Settings dialog.
pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(not(target_arch = "wasm32"))]
        app.init_resource::<DesktopFullscreenState>();
        app.init_resource::<FpsCounterSampler>();

        app.add_systems(
            PostStartup,
            (spawn_top_hud, spawn_fullscreen_hud, spawn_fps_hud),
        )
        .add_systems(Update, (sync_top_hud, sync_fullscreen_hud, sync_fps_hud))
        .add_systems(
            PostUpdate,
            clear_sky_discs.before(bevy::ui::UiSystems::Prepare),
        );
    }
}

fn fullscreen_icon_tint() -> Color {
    Color::srgba(1.0, 1.0, 1.0, palette::HUD_FULLSCREEN_ICON_ALPHA)
}

fn spawn_top_hud(mut commands: Commands, icons: Res<UiIcons>, i18n: Res<LocalizationResource>) {
    commands
        .spawn((
            Name::new("TopHudBar"),
            HudBar,
            Node {
                position_type: PositionType::Absolute,
                top: px(HUD_INSET.y),
                left: px(HUD_INSET.x),
                // Leave room for both insets even at the widest panel setting.
                max_width: Val::Percent(46.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                ..default()
            },
            GlobalZIndex(300),
        ))
        .with_children(|bar| {
            // Single compact user profile pill (avatar + name + stage badge) -> opens Profiles modal.
            bar.spawn((
                Name::new("HudProfileButton"),
                HudProfileButton,
                Node {
                    min_height: px(HUD_CONTROL_HEIGHT),
                    padding: HUD_PADDING,
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(24.0)),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: HUD_GAP,
                    ..default()
                },
                BackgroundColor(palette::HUD_PILL_BG),
                BorderColor::all(palette::CARD_BORDER),
            ))
            .observe(on_open_profiles)
            .with_children(|pill| {
                pill.spawn((
                    HudProfileAvatar,
                    ImageNode::new(icons.avatar("fox")),
                    Node {
                        width: Val::Px(34.0),
                        height: Val::Px(34.0),
                        flex_shrink: 0.,
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
                pill.spawn((
                    HudProfileNameText,
                    Node {
                        max_width: Val::Px(320.),
                        ..default()
                    },
                    TextLayout::linebreak(bevy::text::LineBreak::WordOrCharacter),
                    Text::new(i18n.0.tr("profile-create")),
                    ui_font(17.0),
                    TextColor(palette::INK_DARK),
                    Pickable::IGNORE,
                ));
                pill.spawn((
                    Node {
                        flex_shrink: 0.,
                        padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                        border_radius: BorderRadius::all(Val::Px(10.0)),
                        ..default()
                    },
                    BackgroundColor(palette::DAY_ACTIVE_BG),
                    Pickable::IGNORE,
                ))
                .with_children(|badge| {
                    badge.spawn((
                        HudStageBadgeText,
                        Text::new("1/20"),
                        ui_font(14.0),
                        TextColor(palette::INK_DARK),
                        Pickable::IGNORE,
                    ));
                });
            });
        });
}

fn spawn_fullscreen_hud(mut commands: Commands, icons: Res<UiIcons>) {
    #[cfg(target_arch = "wasm32")]
    if !crate::web_bridge::is_fullscreen_supported() {
        return;
    }

    commands
        .spawn((
            Name::new("HudFullscreenButton"),
            HudFullscreenButton,
            Node {
                position_type: PositionType::Absolute,
                left: px(HUD_INSET.x),
                bottom: px(HUD_INSET.y),
                width: px(HUD_CONTROL_HEIGHT),
                height: px(HUD_CONTROL_HEIGHT),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(14.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(palette::HUD_FULLSCREEN_BG),
            BorderColor::all(palette::HUD_FULLSCREEN_BORDER),
            GlobalZIndex(300),
        ))
        .observe(on_toggle_fullscreen)
        .observe(on_hover_fullscreen_hud)
        .observe(on_out_fullscreen_hud)
        .with_children(|btn| {
            btn.spawn((
                HudFullscreenIcon,
                ImageNode::new(icons.fullscreen_enter.clone()).with_color(fullscreen_icon_tint()),
                Node {
                    width: Val::Px(30.0),
                    height: Val::Px(30.0),
                    ..default()
                },
                Pickable::IGNORE,
            ));
        });
}

fn spawn_fps_hud(mut commands: Commands, config: Res<GameConfigResource>) {
    let display = if config.0.fps_counter_enabled {
        Display::Flex
    } else {
        Display::None
    };

    commands
        .spawn((
            Name::new("HudFpsBadge"),
            HudFpsBadge,
            Node {
                position_type: PositionType::Absolute,
                top: px(HUD_INSET.y),
                right: px(HUD_INSET.x),
                min_width: px(74.0),
                padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display,
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.11, 0.18, 0.64)),
            BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.24)),
            GlobalZIndex(600),
            Pickable::IGNORE,
        ))
        .with_children(|badge| {
            badge.spawn((
                Name::new("HudFpsText"),
                HudFpsText,
                Text::new("-- FPS"),
                ui_font_bold(15.0),
                TextColor(Color::srgba(0.96, 0.98, 1.0, 0.96)),
                Pickable::IGNORE,
            ));
        });
}

fn sync_fps_hud(
    config: Res<GameConfigResource>,
    layout: Res<LayoutState>,
    real_time: Res<Time<Real>>,
    mut sampler: ResMut<FpsCounterSampler>,
    mut badge_q: Query<&mut Node, With<HudFpsBadge>>,
    mut text_q: Query<&mut Text, With<HudFpsText>>,
) {
    let Ok(mut badge_node) = badge_q.single_mut() else {
        return;
    };

    if !config.0.fps_counter_enabled {
        if badge_node.display != Display::None {
            badge_node.display = Display::None;
            sampler.reset();
            if let Ok(mut txt) = text_q.single_mut() {
                txt.0 = "-- FPS".to_string();
            }
        }
        return;
    }

    if badge_node.display != Display::Flex {
        badge_node.display = Display::Flex;
    }

    let inset = live_fps_top_right_inset(&layout);
    let right = px(inset.x);
    let top = px(inset.y);
    if badge_node.right != right {
        badge_node.right = right;
    }
    if badge_node.top != top {
        badge_node.top = top;
    }

    if let Some(avg_fps) = sampler.record_frame(real_time.delta_secs())
        && let Ok(mut txt) = text_q.single_mut()
    {
        let next = format!("{avg_fps} FPS");
        if txt.0 != next {
            txt.0 = next;
        }
    }
}

/// Keep the avatar and stage clickable when a stopped clock puts a disc behind the name,
/// and keep left HUD widgets aligned with mobile/safe-area corner clearance.
/// Test the expanded bounds even while compact, otherwise the HUD would toggle every frame.
#[allow(clippy::too_many_arguments)]
fn clear_sky_discs(
    layout: Res<LayoutState>,
    game: Res<GameLoopState>,
    discs: Query<(&CelestialDisc, &Transform, &Visibility)>,
    bar: Single<(Entity, &ComputedNode), With<HudBar>>,
    pill: Single<Entity, With<HudProfileButton>>,
    name: Single<Entity, With<HudProfileNameText>>,
    fs_btn: Option<Single<Entity, With<HudFullscreenButton>>>,
    mut nodes: Query<&mut Node>,
    mut expanded: Local<Option<Vec2>>,
    mut last_insets: Local<Option<(Vec2, Vec2)>>,
) {
    let (top_inset, bottom_inset) = live_hud_insets(&layout);
    let insets_changed = *last_insets != Some((top_inset, bottom_inset));
    if insets_changed {
        *last_insets = Some((top_inset, bottom_inset));
        if let Some(fs_entity) = fs_btn
            && let Ok(mut fs_node) = nodes.get_mut(*fs_entity)
        {
            fs_node.left = px(bottom_inset.x);
            fs_node.bottom = px(bottom_inset.y);
        }
    }

    let (bar, measured) = *bar;
    let should_check_discs =
        !(expanded.is_none() && (discs.is_empty() || game.phase == GameLoopPhase::Spinning));
    let compact = if should_check_discs {
        let size = expanded.unwrap_or_else(|| measured.size() * measured.inverse_scale_factor);
        let full = Rect::from_corners(top_inset, top_inset + size);
        let frame = &layout.frame;
        let ui = compute_responsive_ui_scale(frame.window_width, frame.window_height);
        let scene = vec2(frame.scene_viewport.width, frame.scene_viewport.height) / ui;
        let scale = scene.y / WORLD_HEIGHT;
        game.phase != GameLoopPhase::Spinning
            && discs.iter().any(|(disc, tr, vis)| {
                if *vis == Visibility::Hidden {
                    return false;
                }
                let center = scene * 0.5 + vec2(tr.translation.x, -tr.translation.y) * scale;
                let radius = disc.0 * tr.scale.x * scale + 4.;
                center.distance_squared(center.clamp(full.min, full.max)) < radius * radius
            })
    } else {
        false
    };

    let compact_changed = compact != expanded.is_some();
    if !compact_changed && !insets_changed {
        return;
    }

    if compact_changed {
        let size = expanded.unwrap_or_else(|| measured.size() * measured.inverse_scale_factor);
        *expanded = compact.then_some(size);
    }

    let [mut bar, mut pill, mut name] = nodes.get_many_mut([bar, *pill, *name]).unwrap();
    let compact_inset = Vec2::new(
        (top_inset.x - (HUD_INSET.x - 5.0)).max(5.0),
        (top_inset.y - (HUD_INSET.y - 5.0)).max(5.0),
    );
    let inset = if compact { compact_inset } else { top_inset };
    bar.left = px(inset.x);
    bar.top = px(inset.y);
    if compact_changed {
        pill.padding = if compact {
            UiRect::all(px(2.))
        } else {
            HUD_PADDING
        };
        pill.min_height = if compact {
            Val::Auto
        } else {
            px(HUD_CONTROL_HEIGHT)
        };
        pill.column_gap = if compact { px(2.) } else { HUD_GAP };
        name.display = if compact {
            Display::None
        } else {
            Display::Flex
        };
    }
}

fn on_open_profiles(
    _trigger: On<PointerClick>,
    mut screen: ResMut<UiScreenState>,
    mut audio: MessageWriter<AudioCueMessage>,
) {
    audio.write(AudioCueMessage(AudioCue::ButtonClick));
    screen.open_modal(ActiveModal::Profiles);
}

fn on_hover_fullscreen_hud(
    _trigger: On<PointerOver>,
    mut bg_q: Query<&mut BackgroundColor, With<HudFullscreenButton>>,
) {
    if let Ok(mut bg) = bg_q.single_mut() {
        bg.0 = palette::HUD_FULLSCREEN_HOVER_BG;
    }
}

fn on_out_fullscreen_hud(
    _trigger: On<PointerOut>,
    mut bg_q: Query<&mut BackgroundColor, With<HudFullscreenButton>>,
) {
    if let Ok(mut bg) = bg_q.single_mut() {
        bg.0 = palette::HUD_FULLSCREEN_BG;
    }
}

#[cfg(target_arch = "wasm32")]
fn on_toggle_fullscreen(_trigger: On<PointerClick>, mut audio: MessageWriter<AudioCueMessage>) {
    audio.write(AudioCueMessage(AudioCue::ButtonClick));
    crate::web_bridge::toggle_fullscreen();
}

#[cfg(not(target_arch = "wasm32"))]
fn query_winit_fullscreen_and_maximized(entity: Entity) -> Option<(bool, bool)> {
    bevy::winit::WINIT_WINDOWS.with_borrow(|windows| {
        windows
            .get_window(entity)
            .map(|w| (w.fullscreen().is_some(), w.is_maximized()))
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn on_toggle_fullscreen(
    _trigger: On<PointerClick>,
    mut windows: Query<(Entity, &mut Window), With<PrimaryWindow>>,
    mut fs_state: ResMut<DesktopFullscreenState>,
    mut audio: MessageWriter<AudioCueMessage>,
) {
    audio.write(AudioCueMessage(AudioCue::ButtonClick));
    let Ok((entity, mut window)) = windows.single_mut() else {
        return;
    };

    let (live_fullscreen, live_maximized) = query_winit_fullscreen_and_maximized(entity)
        .unwrap_or((!matches!(window.mode, WindowMode::Windowed), false));
    let currently_fullscreen = live_fullscreen || !matches!(window.mode, WindowMode::Windowed);

    if currently_fullscreen {
        fs_state.note_exit_requested();
        if matches!(window.mode, WindowMode::Windowed) && live_fullscreen {
            // Entered fullscreen via OS button/shortcut while Bevy still thought mode == Windowed.
            bevy::winit::WINIT_WINDOWS.with_borrow(|ww| {
                if let Some(w) = ww.get_window(entity) {
                    w.set_fullscreen(None);
                }
            });
        } else {
            window.mode = WindowMode::Windowed;
        }
    } else {
        fs_state.note_enter_requested(live_maximized);
        window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
    }
}

#[cfg(target_arch = "wasm32")]
fn sync_fullscreen_hud(
    icons: Res<UiIcons>,
    mut icon_q: Query<&mut ImageNode, With<HudFullscreenIcon>>,
) {
    let Ok(mut img) = icon_q.single_mut() else {
        return;
    };
    let target = if crate::web_bridge::is_fullscreen() {
        &icons.fullscreen_exit
    } else {
        &icons.fullscreen_enter
    };
    if img.image != *target {
        img.image = target.clone();
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn sync_fullscreen_hud(
    time: Res<Time>,
    icons: Res<UiIcons>,
    mut fs_state: ResMut<DesktopFullscreenState>,
    mut windows: Query<(Entity, &mut Window), With<PrimaryWindow>>,
    mut icon_q: Query<&mut ImageNode, With<HudFullscreenIcon>>,
) {
    let Ok((entity, mut window)) = windows.single_mut() else {
        return;
    };

    let mode_is_windowed = matches!(window.mode, WindowMode::Windowed);
    let (live_fullscreen, live_maximized) =
        query_winit_fullscreen_and_maximized(entity).unwrap_or((!mode_is_windowed, false));

    // If the user exited fullscreen via OS shortcut/button while Bevy still held BorderlessFullscreen,
    // resync `window.mode` so subsequent clicks work cleanly.
    if fs_state.was_fullscreen && !live_fullscreen && !mode_is_windowed {
        window.mode = WindowMode::Windowed;
    }

    let should_maximize = fs_state.step(
        live_fullscreen,
        live_maximized,
        matches!(window.mode, WindowMode::Windowed),
        cfg!(target_os = "macos"),
        time.delta_secs(),
    );
    if should_maximize {
        window.set_maximized(true);
    }

    if let Ok(mut img) = icon_q.single_mut() {
        let is_fullscreen = live_fullscreen || !matches!(window.mode, WindowMode::Windowed);
        let target = if is_fullscreen {
            &icons.fullscreen_exit
        } else {
            &icons.fullscreen_enter
        };
        if img.image != *target {
            img.image = target.clone();
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sync_top_hud(
    profiles: Option<Res<ProfileManagerResource>>,
    difficulty: Res<ActiveDifficulty>,
    config: Res<GameConfigResource>,
    i18n: Res<LocalizationResource>,
    icons: Res<UiIcons>,
    mut avatar_q: Query<&mut ImageNode, With<HudProfileAvatar>>,
    mut name_q: Query<&mut Text, (With<HudProfileNameText>, Without<HudStageBadgeText>)>,
    mut stage_q: Query<&mut Text, (With<HudStageBadgeText>, Without<HudProfileNameText>)>,
) {
    let (profile_name, avatar_id) = profiles
        .as_deref()
        .and_then(|pm| pm.0.active_profile())
        .map(|p| (p.name.clone(), p.avatar_id.clone()))
        .unwrap_or_else(|| (i18n.0.tr("profile-create"), "fox".to_string()));

    if let Ok(mut img) = avatar_q.single_mut() {
        let handle = icons.avatar(&avatar_id);
        if img.image != handle {
            img.image = handle;
        }
    }

    if let Ok(mut txt) = name_q.single_mut()
        && txt.0 != profile_name
    {
        txt.0 = profile_name;
    }

    let stage_badge = format!(
        "{}/{}",
        difficulty.stage_index + 1,
        config.0.adaptive.stages.len()
    );
    if let Ok(mut txt) = stage_q.single_mut()
        && txt.0 != stage_badge
    {
        txt.0 = stage_badge;
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::DesktopFullscreenState;

    #[test]
    fn restores_maximized_state_after_exiting_fullscreen_on_windows_and_linux() {
        let mut s = DesktopFullscreenState::default();

        // 1. Window is maximized in windowed mode.
        assert!(!s.step(false, true, true, false, 0.016));

        // 2. User clicks fullscreen button; transition takes a couple of frames.
        s.note_enter_requested(true);
        assert!(!s.step(false, false, false, false, 0.05));
        assert!(!s.step(false, false, false, false, 0.05));

        // 3. OS enters fullscreen (must NOT call set_maximized while fullscreen on Win/Linux).
        assert!(!s.step(true, false, false, false, 0.05));

        // 4. User clicks exit fullscreen; OS still transitioning out.
        s.note_exit_requested();
        assert!(!s.step(true, false, true, false, 0.05));

        // 5. OS exits fullscreen and leaves window un-maximized -> must request maximize!
        assert!(s.step(false, false, true, false, 0.016));

        // 6. If OS misses first maximize request, retries after cooldown until live_maximized is true.
        assert!(!s.step(false, false, true, false, 0.05));
        assert!(s.step(false, false, true, false, 0.08));

        // 7. Once OS reports maximized, stops retrying and remembers maximized state.
        assert!(!s.step(false, true, true, false, 0.1));
        assert!(!s.step(false, true, true, false, 0.1));
    }

    #[test]
    fn macos_primes_maximized_in_fullscreen_and_catches_late_exit_unmaximize() {
        // Case A: winit reports !is_zoomed() once in fullscreen -> primes once so
        // `windowDidExitFullScreen:` restores zoom cleanly.
        let mut s = DesktopFullscreenState::default();
        assert!(!s.step(false, true, true, true, 0.016));
        s.note_enter_requested(true);
        assert!(s.step(true, false, false, true, 0.016));
        // Must only prime once while remaining fullscreen.
        assert!(!s.step(true, false, false, true, 0.016));
        assert!(!s.step(true, false, false, true, 0.5));

        // Case B: if macOS reported is_zoomed() == true during fullscreen and Space exit
        // animation, and `restore_state_from_fullscreen()` drops maximize ~0.8s later,
        // the 1.5s watch window catches the late drop and re-maximizes.
        let mut s2 = DesktopFullscreenState::default();
        assert!(!s2.step(false, true, true, true, 0.016));
        s2.note_enter_requested(true);
        assert!(!s2.step(true, true, false, true, 0.016));
        s2.note_exit_requested();
        // winit clears `fullscreen()` immediately while Space animation runs ~0.8s.
        assert!(!s2.step(false, true, true, true, 0.4));
        assert!(!s2.step(false, true, true, true, 0.4));
        // `windowDidExitFullScreen:` runs and un-maximizes the window -> must restore!
        assert!(s2.step(false, false, true, true, 0.016));
        // Once restored, watch stops cleanly.
        assert!(!s2.step(false, true, true, true, 0.016));
    }

    #[test]
    fn does_not_maximize_when_window_was_unmaximized_before_fullscreen() {
        for prime_in_fullscreen in [false, true] {
            let mut s = DesktopFullscreenState::default();

            // Windowed & unmaximized.
            assert!(!s.step(false, false, true, prime_in_fullscreen, 0.016));

            // Enter fullscreen via button -> exit -> must NOT maximize.
            s.note_enter_requested(false);
            assert!(!s.step(true, false, false, prime_in_fullscreen, 0.016));
            s.note_exit_requested();
            assert!(!s.step(false, false, true, prime_in_fullscreen, 0.016));
            assert!(!s.step(false, false, true, prime_in_fullscreen, 0.2));
        }
    }

    #[test]
    fn restores_maximized_state_when_fullscreen_toggled_via_os_controls() {
        let mut s = DesktopFullscreenState::default();

        // Maximized in windowed mode.
        assert!(!s.step(false, true, true, false, 0.016));

        // OS green button / shortcut enters fullscreen directly without clicking HUD button.
        assert!(!s.step(true, false, true, false, 0.016));

        // OS shortcut exits fullscreen leaving window un-maximized -> restores maximize!
        assert!(s.step(false, false, true, false, 0.016));
        assert!(!s.step(false, true, true, false, 0.016));
    }

    #[test]
    fn mobile_hud_insets_add_rounded_corner_and_safe_area_clearance() {
        use super::{HUD_INSET, compute_hud_insets};
        use clock_engine::viewport::compute_responsive_ui_scale;

        // Desktop keeps exact default HUD_INSET unchanged.
        let (desk_top, desk_bot) = compute_hud_insets(1280.0, 720.0, false, 0.0, 0.0, 0.0, 1.0);
        assert_eq!(desk_top, HUD_INSET);
        assert_eq!(desk_bot, HUD_INSET);

        // Compact phone (Pixel 5 landscape 851x393 CSS px at DPR 2.75 -> css_scale = 2.75 / 1.75):
        // Bevy logical canvas is 541.5x250.1, scaled back up by css_scale.
        // Resulting physical CSS offsets stay ~32 CSS px left (~3.8% width) and ~27 CSS px top/bottom (~6.9% height).
        let css_scale = 2.75_f32 / 1.75;
        let win_w = 851.0 / css_scale;
        let win_h = 393.0 / css_scale;
        let ui = compute_responsive_ui_scale(win_w, win_h);
        let (mob_top, mob_bot) = compute_hud_insets(win_w, win_h, true, 0.0, 0.0, 0.0, css_scale);
        let left_css = mob_top.x * ui * css_scale;
        let top_css = mob_top.y * ui * css_scale;
        let bot_css = mob_bot.y * ui * css_scale;
        assert!(
            (31.5..=33.0).contains(&left_css),
            "Pixel 5 left inset should be ~32 CSS px (~3.8% width), got {left_css}"
        );
        assert!(
            (26.5..=28.0).contains(&top_css) && (26.5..=28.0).contains(&bot_css),
            "Pixel 5 vertical insets should be ~27 CSS px (~6.9% height), got top={top_css}, bot={bot_css}"
        );
        assert_eq!(mob_top.x, mob_bot.x);

        // Landscape camera cutout (safe-area-inset-left = 28 CSS px) clears the cutout without colliding with clock.
        let (cut_top, cut_bot) = compute_hud_insets(win_w, win_h, true, 28.0, 0.0, 24.0, css_scale);
        let cut_left_css = cut_top.x * ui * css_scale;
        assert!(cut_left_css > left_css && cut_left_css <= 40.0);
        assert!(cut_bot.y > mob_bot.y);

        // Larger touch tablet (1280x800 CSS px, DPR 2.0): modest 24 CSS px left / 16 CSS px vertical clearance.
        let tab_scale = 2.0_f32 / 1.75;
        let tab_w = 1280.0 / tab_scale;
        let tab_h = 800.0 / tab_scale;
        let tab_ui = compute_responsive_ui_scale(tab_w, tab_h);
        let (tab_top, tab_bot) = compute_hud_insets(tab_w, tab_h, true, 0.0, 0.0, 0.0, tab_scale);
        assert!((tab_top.x * tab_ui * tab_scale - 24.0).abs() < 0.5);
        assert_eq!(tab_top.x, tab_bot.x);
    }

    #[test]
    fn fps_counter_sampler_averages_over_100ms_windows() {
        use super::FpsCounterSampler;

        let mut sampler = FpsCounterSampler::default();
        assert_eq!(sampler.displayed_fps(), None);
        // Ignore zero / negative / non-finite deltas.
        assert_eq!(sampler.record_frame(0.0), None);
        assert_eq!(sampler.record_frame(-0.016), None);
        assert_eq!(sampler.record_frame(f32::NAN), None);

        // 5 frames at 60 FPS (83.3 ms < 100 ms) do not trigger an update yet.
        for _ in 0..5 {
            assert_eq!(sampler.record_frame(1.0 / 60.0), None);
        }
        // 6th frame reaches 100.0 ms -> emits averaged 60 FPS.
        assert_eq!(sampler.record_frame(1.0 / 60.0), Some(60));
        assert_eq!(sampler.displayed_fps(), Some(60));

        // Variable frame times summing to 100 ms: 40 ms + 40 ms + 20 ms = 3 frames / 0.1s = 30 FPS.
        assert_eq!(sampler.record_frame(0.040), None);
        assert_eq!(sampler.record_frame(0.040), None);
        assert_eq!(sampler.record_frame(0.020), Some(30));
        assert_eq!(sampler.displayed_fps(), Some(30));

        // Reset clears displayed state and accumulated partial window.
        assert_eq!(sampler.record_frame(0.060), None);
        sampler.reset();
        assert_eq!(sampler.displayed_fps(), None);
        assert_eq!(sampler.record_frame(0.050), None);
        assert_eq!(sampler.record_frame(0.050), Some(20));
    }
}
