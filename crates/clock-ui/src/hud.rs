use bevy::prelude::*;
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

#[derive(Component)]
struct HudProfileButton;

#[derive(Component)]
struct HudProfileAvatar;

#[derive(Component)]
struct HudProfileNameText;

#[derive(Component)]
struct HudStageBadgeText;

/// Compact floating top-left HUD pill showing only the active player's icon, name, and stage.
/// All secondary controls (World, Language, Statistics) live inside the Settings dialog.
pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostStartup, spawn_top_hud)
            .add_systems(Update, sync_top_hud)
            .add_systems(
                PostUpdate,
                clear_sky_discs.before(bevy::ui::UiSystems::Prepare),
            );
    }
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
