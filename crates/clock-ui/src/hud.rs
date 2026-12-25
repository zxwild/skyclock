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
use crate::style::{palette, ui_font};

#[derive(Component)]
pub(crate) struct HudBar;

const HUD_INSET: Vec2 = Vec2::new(16., 14.);
const HUD_PADDING: UiRect = UiRect::axes(Val::Px(12.), Val::Px(7.));
const HUD_GAP: Val = Val::Px(8.);
/// Shared height for the top-left profile pill and bottom-left fullscreen square button
/// (34px avatar + 7px*2 padding + 2px*2 border = 52px).
pub(crate) const HUD_CONTROL_HEIGHT: f32 = 52.0;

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

/// Compact translucent HUD widgets: top-left user profile pill and bottom-left fullscreen toggle.
/// All secondary controls (World, Language, Statistics) live inside the Settings dialog.
pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostStartup, (spawn_top_hud, spawn_fullscreen_hud))
            .add_systems(Update, (sync_top_hud, sync_fullscreen_hud))
            .add_systems(
                PostUpdate,
                clear_sky_discs.before(bevy::ui::UiSystems::Prepare),
            );
    }
}

fn hud_fg_tint() -> Color {
    Color::srgba(1.0, 1.0, 1.0, palette::HUD_FG_ALPHA)
}

fn hud_ink_color() -> Color {
    palette::INK_DARK.with_alpha(palette::HUD_FG_ALPHA)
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
                BorderColor::all(palette::HUD_PILL_BORDER),
            ))
            .observe(on_open_profiles)
            .observe(on_hover_profile_hud)
            .observe(on_out_profile_hud)
            .with_children(|pill| {
                pill.spawn((
                    HudProfileAvatar,
                    ImageNode::new(icons.avatar("fox")).with_color(hud_fg_tint()),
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
                    TextColor(hud_ink_color()),
                    Pickable::IGNORE,
                ));
                pill.spawn((
                    Node {
                        flex_shrink: 0.,
                        padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                        border_radius: BorderRadius::all(Val::Px(10.0)),
                        ..default()
                    },
                    BackgroundColor(palette::HUD_BADGE_BG),
                    Pickable::IGNORE,
                ))
                .with_children(|badge| {
                    badge.spawn((
                        HudStageBadgeText,
                        Text::new("1/20"),
                        ui_font(14.0),
                        TextColor(hud_ink_color()),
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
            BackgroundColor(palette::HUD_PILL_BG),
            BorderColor::all(palette::HUD_PILL_BORDER),
            GlobalZIndex(300),
        ))
        .observe(on_toggle_fullscreen)
        .observe(on_hover_fullscreen_hud)
        .observe(on_out_fullscreen_hud)
        .with_children(|btn| {
            btn.spawn((
                HudFullscreenIcon,
                ImageNode::new(icons.fullscreen_enter.clone()).with_color(hud_fg_tint()),
                Node {
                    width: Val::Px(28.0),
                    height: Val::Px(28.0),
                    ..default()
                },
                Pickable::IGNORE,
            ));
        });
}

/// Keep the avatar and stage clickable when a stopped clock puts a disc behind the name.
/// Test the expanded bounds even while compact, otherwise the HUD would toggle every frame.
#[allow(clippy::too_many_arguments)]
fn clear_sky_discs(
    layout: Res<LayoutState>,
    game: Res<GameLoopState>,
    discs: Query<(&CelestialDisc, &Transform, &Visibility)>,
    bar: Single<(Entity, &ComputedNode), With<HudBar>>,
    pill: Single<Entity, With<HudProfileButton>>,
    name: Single<Entity, With<HudProfileNameText>>,
    mut nodes: Query<&mut Node>,
    mut expanded: Local<Option<Vec2>>,
) {
    if expanded.is_none() && (discs.is_empty() || game.phase == GameLoopPhase::Spinning) {
        return;
    }
    let (bar, measured) = *bar;
    let size = expanded.unwrap_or_else(|| measured.size() * measured.inverse_scale_factor);
    let full = Rect::from_corners(HUD_INSET, HUD_INSET + size);
    let frame = &layout.frame;
    let ui = compute_responsive_ui_scale(frame.window_width, frame.window_height);
    let scene = vec2(frame.scene_viewport.width, frame.scene_viewport.height) / ui;
    let scale = scene.y / WORLD_HEIGHT;
    let compact = game.phase != GameLoopPhase::Spinning
        && discs.iter().any(|(disc, tr, vis)| {
            if *vis == Visibility::Hidden {
                return false;
            }
            let center = scene * 0.5 + vec2(tr.translation.x, -tr.translation.y) * scale;
            let radius = disc.0 * tr.scale.x * scale + 4.;
            center.distance_squared(center.clamp(full.min, full.max)) < radius * radius
        });
    if compact == expanded.is_some() {
        return;
    }
    *expanded = compact.then_some(size);
    let [mut bar, mut pill, mut name] = nodes.get_many_mut([bar, *pill, *name]).unwrap();
    let inset = if compact { Vec2::splat(5.) } else { HUD_INSET };
    bar.left = px(inset.x);
    bar.top = px(inset.y);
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

fn on_open_profiles(
    _trigger: On<PointerClick>,
    mut screen: ResMut<UiScreenState>,
    mut audio: MessageWriter<AudioCueMessage>,
) {
    audio.write(AudioCueMessage(AudioCue::ButtonClick));
    screen.open_modal(ActiveModal::Profiles);
}

fn on_hover_profile_hud(
    _trigger: On<PointerOver>,
    mut bg_q: Query<&mut BackgroundColor, With<HudProfileButton>>,
) {
    if let Ok(mut bg) = bg_q.single_mut() {
        bg.0 = palette::HUD_PILL_HOVER_BG;
    }
}

fn on_out_profile_hud(
    _trigger: On<PointerOut>,
    mut bg_q: Query<&mut BackgroundColor, With<HudProfileButton>>,
) {
    if let Ok(mut bg) = bg_q.single_mut() {
        bg.0 = palette::HUD_PILL_BG;
    }
}

fn on_hover_fullscreen_hud(
    _trigger: On<PointerOver>,
    mut bg_q: Query<&mut BackgroundColor, With<HudFullscreenButton>>,
) {
    if let Ok(mut bg) = bg_q.single_mut() {
        bg.0 = palette::HUD_PILL_HOVER_BG;
    }
}

fn on_out_fullscreen_hud(
    _trigger: On<PointerOut>,
    mut bg_q: Query<&mut BackgroundColor, With<HudFullscreenButton>>,
) {
    if let Ok(mut bg) = bg_q.single_mut() {
        bg.0 = palette::HUD_PILL_BG;
    }
}

#[cfg(target_arch = "wasm32")]
fn on_toggle_fullscreen(_trigger: On<PointerClick>, mut audio: MessageWriter<AudioCueMessage>) {
    audio.write(AudioCueMessage(AudioCue::ButtonClick));
    crate::web_bridge::toggle_fullscreen();
}

#[cfg(not(target_arch = "wasm32"))]
fn on_toggle_fullscreen(
    _trigger: On<PointerClick>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut audio: MessageWriter<AudioCueMessage>,
) {
    audio.write(AudioCueMessage(AudioCue::ButtonClick));
    if let Ok(mut window) = windows.single_mut() {
        window.mode = match window.mode {
            WindowMode::Windowed => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            _ => WindowMode::Windowed,
        };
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
    icons: Res<UiIcons>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut icon_q: Query<&mut ImageNode, With<HudFullscreenIcon>>,
) {
    let Ok(mut img) = icon_q.single_mut() else {
        return;
    };
    let is_fullscreen = windows
        .single()
        .is_ok_and(|w| !matches!(w.mode, WindowMode::Windowed));
    let target = if is_fullscreen {
        &icons.fullscreen_exit
    } else {
        &icons.fullscreen_enter
    };
    if img.image != *target {
        img.image = target.clone();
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
