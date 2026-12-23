use bevy::prelude::*;
use clock_core::AudioCue;
use clock_engine::resources::{
    ActiveDifficulty, AudioCueMessage, GameConfigResource, LocalizationResource,
    ProfileManagerResource,
};

use crate::icons::UiIcons;
use crate::modals::{ActiveModal, UiScreenState};
use crate::style::{palette, ui_font};

#[derive(Component)]
pub(crate) struct HudBar;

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
            .add_systems(Update, sync_top_hud);
    }
}

fn spawn_top_hud(mut commands: Commands, icons: Res<UiIcons>, i18n: Res<LocalizationResource>) {
    commands
        .spawn((
            Name::new("TopHudBar"),
            HudBar,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(14.0),
                left: Val::Px(16.0),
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
                Node {
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(24.0)),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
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
