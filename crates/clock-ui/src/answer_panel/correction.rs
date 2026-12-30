//! A blocking answer card over the rollers, leaving the dial available for comparison.
use super::*;
use clock_core::{AnswerEvaluation, TimeOfDayPhase};
use clock_engine::game_loop::ContinueAfterCorrection;

fn digits(result: AnswerEvaluation) -> String {
    // A demotion can change the active stage before this card is built.
    let time = result.expected;
    let mut value = match result.format {
        TimeFormat::TwelveHour => format!("{}:{:02}", result.expected_12h.hour, time.minute()),
        TimeFormat::TwentyFourHour => format!("{:02}:{:02}", time.hour(), time.minute()),
    };
    if result.second_hand_active {
        use std::fmt::Write;
        write!(value, ":{:02}", time.second()).unwrap();
    }
    value
}

pub(super) fn sync(
    mut commands: Commands,
    game: Res<GameLoopState>,
    i18n: Res<LocalizationResource>,
    icons: Res<UiIcons>,
    layout: Res<LayoutState>,
    mut shown: Local<Option<(Entity, bool, f32)>>,
) {
    let compact = layout.panel_size_ui().x < 320.;
    let width = layout.panel_width_ratio;
    let active = game.phase == GameLoopPhase::ShowingCorrection;
    if let Some((entity, small, ratio)) = *shown {
        if active && compact == small && ratio == width && !i18n.is_changed() {
            return;
        }
        commands.entity(entity).despawn();
        *shown = None;
    }
    if !active {
        return;
    }
    let Some(result) = game.last_evaluation else {
        return;
    };
    let phase = result.expected.task_phase();
    let (image, background, ink) = match phase {
        TimeOfDayPhase::Night => (icons.moon.clone(), palette::NIGHT_ACTIVE_BG, Color::WHITE),
        TimeOfDayPhase::Morning => (
            icons.sun.clone(),
            Color::srgb(0.77, 0.91, 0.99),
            palette::INK_DARK,
        ),
        TimeOfDayPhase::Day => (icons.sun.clone(), palette::DAY_ACTIVE_BG, palette::INK_DARK),
        TimeOfDayPhase::Evening => (
            icons.moon.clone(),
            Color::srgb(0.39, 0.27, 0.52),
            Color::WHITE,
        ),
    };
    let root = commands
        .spawn((
            Name::new("CorrectionModal"),
            GlobalZIndex(550),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::End,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.09, 0.16, 0.18)),
        ))
        .id();
    *shown = Some((root, compact, width));
    let slot = commands
        .spawn((
            ChildOf(root),
            Node {
                width: percent(width * 100.),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(palette::MODAL_BACKDROP),
        ))
        .id();
    let mut card = commands.spawn((
        ChildOf(slot),
        Name::new("CorrectionCard"),
        Node {
            width: percent(94),
            max_width: px(420),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(18),
            padding: UiRect::axes(px(if compact { 9 } else { 22 }), px(24)),
            border: UiRect::all(px(3)),
            border_radius: BorderRadius::all(px(24)),
            ..default()
        },
        BackgroundColor(palette::CREAM_BG),
        BorderColor::all(palette::DRUM_WINDOW_BORDER),
    ));
    card.with_children(|card| {
        card.spawn((
            Text::new(i18n.0.tr("correction-title")),
            wrapped(Justify::Center),
            ui_font_bold(if compact { 20. } else { 26. }),
            TextColor(palette::INK_DARK),
        ));
        card.spawn((
            Name::new("CorrectionTime"),
            Text::new(digits(result)),
            TextLayout::new(Justify::Center, LineBreak::NoWrap),
            ui_font_bold(match (compact, result.second_hand_active) {
                (true, true) => 32.,
                (true, false) => 44.,
                (false, true) => 48.,
                (false, false) => 62.,
            }),
            TextColor(palette::INK_DARK),
        ));
        card.spawn((
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(8),
                min_height: px(50),
                width: percent(100),
                border_radius: BorderRadius::all(px(16)),
                ..default()
            },
            BackgroundColor(background),
        ))
        .with_children(|badge| {
            badge.spawn((
                ImageNode::new(image),
                Node {
                    width: px(32),
                    height: px(32),
                    ..default()
                },
            ));
            badge.spawn((
                Name::new("CorrectionPhase"),
                Text::new(i18n.0.phase_label(phase)),
                ui_font_bold(if compact { 19. } else { 23. }),
                TextColor(ink),
            ));
        });
        card.spawn((
            Name::new("CorrectionNext"),
            Node {
                width: percent(100),
                min_height: px(60),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(18)),
                border: UiRect::bottom(px(5)),
                ..default()
            },
            BackgroundColor(palette::ANSWER_BTN_BG),
            BorderColor::all(palette::ANSWER_BTN_BORDER),
        ))
        .observe(continue_round)
        .with_children(|button| {
            button.spawn((
                Text::new(i18n.0.tr("button-next")),
                wrapped(Justify::Center),
                ui_font_bold(if compact { 22. } else { 26. }),
                TextColor(Color::WHITE),
                Pickable::IGNORE,
            ));
        });
    });
}

fn continue_round(_: On<PointerClick>, mut next: MessageWriter<ContinueAfterCorrection>) {
    next.write(ContinueAfterCorrection);
}
