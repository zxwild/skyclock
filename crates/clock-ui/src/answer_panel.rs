pub use crate::panel_metrics::{AnswerPanelMetrics, PanelMode};
use bevy::input::mouse::MouseScrollUnit;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::{FontSize, LineBreak, LineHeight};
use clock_core::{
    AudioCue, DayPeriod, DifficultyStage, DifficultyTransition, GameLoopPhase, PlayerAnswer,
    TimeFormat,
};
use clock_engine::game_loop::AnswerPanelRoot;
use clock_engine::game_loop::{AnswerPanelContentSlot, GameLoopState};
use clock_engine::resources::{
    ActiveDifficulty, AudioCueMessage, ClockTheme, GameClockState, GameConfigResource,
    LocalizationResource, SubmitAnswerRequest,
};
use clock_engine::viewport::{LayoutState, sync_viewports_and_clock_scale};

use crate::icons::UiIcons;
use crate::modals::{ActiveModal, UiScreenState};
use crate::roller_model::{RollerKind, RollerWheel};
use crate::style::{palette, ui_font, ui_font_bold};

/// Live state of the digital rollers and 12h Day/Night switch on the right-hand answer panel.
#[derive(Resource, Debug, Clone)]
pub struct AnswerInputState {
    pub hour: RollerWheel,
    pub minute: RollerWheel,
    pub second: RollerWheel,
    pub period: Option<DayPeriod>,
    pub time_format: TimeFormat,
    pub show_second_hand: bool,
    synced_stage_id: String,
    last_synced_round: u32,
}

impl AnswerInputState {
    pub fn from_stage(stage: &DifficultyStage) -> Self {
        let mut state = Self {
            hour: RollerWheel::new(stage.valid_hour_roller_values()),
            minute: RollerWheel::new(stage.valid_minute_roller_values()),
            second: RollerWheel::new(if stage.show_second_hand {
                stage.valid_second_roller_values()
            } else {
                vec![0]
            }),
            period: None,
            time_format: stage.time_format,
            show_second_hand: stage.show_second_hand,
            synced_stage_id: stage.id.clone(),
            last_synced_round: 0,
        };
        state.reset_for_new_round();
        state
    }

    pub fn sync_to_stage(&mut self, stage: &DifficultyStage) {
        if self.synced_stage_id == stage.id
            && self.time_format == stage.time_format
            && self.show_second_hand == stage.show_second_hand
        {
            return;
        }
        self.hour.set_values(stage.valid_hour_roller_values());
        self.minute.set_values(stage.valid_minute_roller_values());
        self.second.set_values(if stage.show_second_hand {
            stage.valid_second_roller_values()
        } else {
            vec![0]
        });
        if self.time_format != stage.time_format {
            self.period = None;
        }
        self.time_format = stage.time_format;
        self.show_second_hand = stage.show_second_hand;
        self.synced_stage_id = stage.id.clone();
    }

    /// Resets rollers to a clean neutral reading (`12:00` in 12h or `00:00` in 24h) for a new round.
    pub fn reset_for_new_round(&mut self) {
        match self.time_format {
            TimeFormat::TwelveHour => self.hour.set_value_snapped(12),
            TimeFormat::TwentyFourHour => self.hour.set_value_snapped(0),
        }
        self.minute.set_value_snapped(0);
        self.second.set_value_snapped(0);
        self.period = None;
    }

    pub fn wheel_mut(&mut self, kind: RollerKind) -> &mut RollerWheel {
        match kind {
            RollerKind::Hour => &mut self.hour,
            RollerKind::Minute => &mut self.minute,
            RollerKind::Second => &mut self.second,
        }
    }

    pub fn wheel(&self, kind: RollerKind) -> &RollerWheel {
        match kind {
            RollerKind::Hour => &self.hour,
            RollerKind::Minute => &self.minute,
            RollerKind::Second => &self.second,
        }
    }

    /// A 12-hour answer is incomplete until the child chooses a period.
    pub fn build_answer(&self) -> Option<PlayerAnswer> {
        let sec = self.show_second_hand.then_some(self.second.value());
        Some(match self.time_format {
            TimeFormat::TwelveHour => PlayerAnswer::TwelveHour {
                hour: self.hour.value(),
                minute: self.minute.value(),
                second: sec,
                period: self.period?,
            },
            TimeFormat::TwentyFourHour => PlayerAnswer::TwentyFourHour {
                hour: self.hour.value(),
                minute: self.minute.value(),
                second: sec,
            },
        })
    }
}

#[derive(Component)]
struct PanelSettingsButton;

#[derive(Component)]
struct RollerColumn(RollerKind);

#[derive(Component)]
struct RollerHeaderText(RollerKind);

#[derive(Component)]
struct RollerStepButton {
    kind: RollerKind,
    delta: i32,
}

#[derive(Component)]
struct RollerDrumViewport(RollerKind);

#[derive(Component)]
struct RollerSlotLabel {
    kind: RollerKind,
    slot_idx: usize,
}

#[derive(Component)]
struct PeriodOptionButton(DayPeriod);

#[derive(Component)]
struct PeriodOptionLabel(DayPeriod);

#[derive(Component)]
struct FeedbackBannerRoot;

#[derive(Component)]
struct FeedbackBannerText;

#[derive(Component)]
struct SubmitAnswerButton;

#[derive(Component)]
struct SubmitAnswerLabel;

#[derive(Component, Default)]
struct PeriodHalo {
    remaining: f32,
}

const PERIOD_HALO_SECONDS: f32 = 1.8;

/// Stable roles let the same entities, input state and pointer observers survive reflow.
#[derive(Component, Clone, Copy, Debug)]
enum PanelPart {
    Root,
    Slot,
    Header,
    Settings,
    SettingsLabel,
    Gear,
    Rollers,
    Column(RollerKind),
    Colon(bool),
    Step,
    Drum,
    Band,
    Cap,
    Periods,
    Period,
    PeriodIcon,
    Banner,
    Submit,
}

#[derive(Component, Clone, Copy, Debug)]
enum PanelLabel {
    Question,
    Settings,
    Unit(RollerKind),
    Colon,
    Step,
    Digits,
    Period(DayPeriod),
    Feedback,
    Submit,
}

impl PanelPart {
    fn apply(self, node: &mut Node, m: &AnswerPanelMetrics) {
        let visible = |show| if show { Display::Flex } else { Display::None };
        let px = Val::Px;
        let narrow = m.mode == PanelMode::Narrow;
        match self {
            Self::Root => {
                node.padding = UiRect::all(px(m.padding));
                node.border = UiRect::left(px(m.border));
            }
            Self::Slot => {
                node.row_gap = px(m.row_gap);
                node.max_width = px(AnswerPanelMetrics::MAX_CONTENT_WIDTH);
            }
            Self::Header => node.column_gap = px(m.heading_gap),
            Self::Settings => {
                node.min_width = px(m.settings_size);
                node.min_height = px(m.settings_size);
                node.padding = if m.mode == PanelMode::Regular {
                    UiRect::axes(px(12.), px(8.))
                } else {
                    UiRect::ZERO
                };
                node.justify_content = JustifyContent::Center;
            }
            Self::SettingsLabel => node.display = visible(m.mode == PanelMode::Regular),
            Self::Gear | Self::PeriodIcon => {
                let edge = if matches!(self, Self::Gear) {
                    m.gear
                } else {
                    m.period_icon
                };
                node.width = px(edge);
                node.height = px(edge);
            }
            Self::Rollers => node.column_gap = px(m.column_gap),
            Self::Column(kind) => {
                node.display = visible(kind != RollerKind::Second || m.show_seconds);
                node.flex_basis = px(0.);
                node.min_width = px(m.column_min);
                node.max_width = px(m.column_max);
                node.row_gap = px(m.column_row_gap);
            }
            Self::Colon(second) => {
                node.display = visible(!second || m.show_seconds);
                node.margin.top = px(m.colon_margin);
                node.width = px(m.colon_width);
                node.flex_shrink = 0.;
            }
            Self::Step => {
                node.display = visible(m.show_steppers);
                node.height = px(m.step_height);
            }
            Self::Drum => node.height = px(m.drum_height),
            Self::Band => node.height = px(m.band_height),
            Self::Cap => node.height = px(m.cap_height),
            Self::Periods => {
                node.display = visible(m.twelve_hour);
                node.flex_direction = if narrow {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                };
                node.column_gap = px(m.period_gap);
                node.row_gap = px(m.period_gap);
            }
            Self::Period => {
                node.flex_basis = if narrow { Val::Auto } else { px(0.) };
                node.min_width = px(0.);
                node.min_height = px(m.period_height);
                node.padding =
                    UiRect::axes(px(m.period_padding), px(if narrow { 4. } else { 12. }));
                node.column_gap = px(m.period_icon_gap);
            }
            Self::Banner => {
                node.min_height = px(m.banner_min);
                node.padding = UiRect::axes(px(m.banner_padding), px(6.));
            }
            Self::Submit => {
                node.min_height = px(m.submit_height);
                node.padding = UiRect::axes(
                    px(m.submit_padding),
                    px(
                        (m.submit_height - 5. - m.submit_font * AnswerPanelMetrics::LINE_HEIGHT)
                            * 0.5,
                    ),
                );
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_panel_metrics(
    layout: Res<LayoutState>,
    config: Res<GameConfigResource>,
    i18n: Res<LocalizationResource>,
    mut input: ResMut<AnswerInputState>,
    mut metrics: ResMut<AnswerPanelMetrics>,
    mut parts: Query<(&PanelPart, &mut Node)>,
    mut labels: Query<(&PanelLabel, &mut TextFont, &mut Text)>,
) {
    let size = layout.panel_size_ui();
    let next = AnswerPanelMetrics::compute_with_steppers(
        size.x,
        size.y,
        input.show_second_hand,
        input.time_format == TimeFormat::TwelveHour,
        config.0.roller_steppers_enabled,
    );
    let resized = metrics.is_added() || next != *metrics;
    if !resized && !i18n.is_changed() {
        return;
    }
    if resized {
        *metrics = next;
        for (part, mut node) in &mut parts {
            part.apply(&mut node, &next);
        }
        let step = if next.show_steppers {
            42. * next.drum_radius / 64.
        } else {
            next.drum_radius * RollerWheel::EXPANDED_SLOT_ANGLE_RAD.sin()
        };
        for kind in [RollerKind::Hour, RollerKind::Minute, RollerKind::Second] {
            input.wheel_mut(kind).set_pixels_per_step(step);
        }
    }
    let m = &next;
    let short = m.short_labels(i18n.0.active_locale());
    for (label, mut font, mut text) in &mut labels {
        let (size, translation) = match *label {
            PanelLabel::Question => (m.heading_font, Some(i18n.0.tr("question-what-time"))),
            PanelLabel::Settings => (m.settings_font, Some(i18n.0.tr("settings-title"))),
            PanelLabel::Unit(kind) => {
                let key = match (kind, short) {
                    (RollerKind::Hour, false) => "roller-hours",
                    (RollerKind::Minute, false) => "roller-minutes",
                    (RollerKind::Second, false) => "roller-seconds",
                    (RollerKind::Hour, true) => "roller-hours-short",
                    (RollerKind::Minute, true) => "roller-minutes-short",
                    (RollerKind::Second, true) => "roller-seconds-short",
                };
                (m.label_font, Some(i18n.0.tr(key)))
            }
            PanelLabel::Period(period) => (m.period_font, Some(i18n.0.period_label(period))),
            PanelLabel::Submit => (m.submit_font, Some(i18n.0.tr("button-answer"))),
            PanelLabel::Colon => (m.colon_font, None),
            PanelLabel::Digits => (m.digits, None),
            PanelLabel::Step => (m.step_font, None),
            PanelLabel::Feedback => (m.banner_font, None),
        };
        if font.font_size != FontSize::Px(size) {
            font.font_size = FontSize::Px(size);
        }
        if let Some(s) = translation
            && text.0 != s
        {
            text.0 = s;
        }
    }
}

/// Plugin populating [`AnswerPanelContentSlot`] with volumetric 3D digital rollers,
/// Day/Night switch, 24-hour input, feedback banners, and the primary Answer button.
pub struct AnswerPanelUiPlugin;

impl Plugin for AnswerPanelUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostStartup, spawn_answer_panel_ui)
            .add_systems(
                Update,
                (
                    sync_input_state_with_round_and_difficulty
                        .after(sync_viewports_and_clock_scale),
                    apply_panel_metrics,
                    tick_roller_animations,
                    render_rollers_and_controls,
                    render_submit_controls,
                    render_feedback,
                )
                    .chain(),
            );
    }
}

fn wrapped(justify: Justify) -> impl Bundle {
    (
        TextLayout::new(justify, LineBreak::WordOrCharacter),
        LineHeight::RelativeToFont(AnswerPanelMetrics::LINE_HEIGHT),
        Node {
            min_width: Val::Px(0.),
            width: Val::Percent(100.),
            ..default()
        },
    )
}

fn spawn_answer_panel_ui(
    mut commands: Commands,
    layout: Res<LayoutState>,
    config: Res<GameConfigResource>,
    root_q: Query<Entity, With<AnswerPanelRoot>>,
    slot_q: Query<Entity, With<AnswerPanelContentSlot>>,
    difficulty: Res<ActiveDifficulty>,
    icons: Res<UiIcons>,
) {
    commands.insert_resource(AnswerInputState::from_stage(&difficulty.stage));

    let panel = layout.panel_size_ui();
    commands.insert_resource(AnswerPanelMetrics::compute_with_steppers(
        panel.x,
        panel.y,
        difficulty.stage.show_second_hand,
        difficulty.stage.time_format == TimeFormat::TwelveHour,
        config.0.roller_steppers_enabled,
    ));
    let (Ok(slot), Ok(root)) = (slot_q.single(), root_q.single()) else {
        return;
    };
    commands.entity(root).insert(PanelPart::Root);
    commands.entity(slot).insert(PanelPart::Slot);
    commands.entity(slot).with_children(|root| {
        // 1. Top header row: friendly large question title + compact Settings button on the right.
        root.spawn((
            PanelPart::Header,
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                padding: UiRect::top(Val::Px(4.0)),
                ..default()
            },
        ))
        .with_children(|hdr| {
            hdr.spawn((
                PanelLabel::Question,
                wrapped(Justify::Left),
                Text::default(),
                ui_font(16.),
                TextColor(palette::INK_DARK),
            ));

            hdr.spawn((
                Name::new("PanelSettingsButton"),
                PanelSettingsButton,
                PanelPart::Settings,
                Node {
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(16.0)),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(6.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(palette::STEP_BTN_BG),
                BorderColor::all(palette::CARD_BORDER),
            ))
            .observe(on_click_panel_settings)
            .observe(on_hover_panel_settings)
            .observe(on_out_panel_settings)
            .with_children(|btn| {
                btn.spawn((
                    PanelPart::Gear,
                    ImageNode::new(icons.gear.clone()),
                    Node::default(),
                    Pickable::IGNORE,
                ));
                btn.spawn((
                    PanelLabel::Settings,
                    PanelPart::SettingsLabel,
                    Text::default(),
                    ui_font(16.),
                    TextColor(palette::INK_DARK),
                    Pickable::IGNORE,
                ));
            });
        });

        // 2. Volumetric digital rollers row (Hour : Minute [: Second]).
        root.spawn((
            Name::new("RollersRow"),
            PanelPart::Rollers,
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|row| {
            spawn_roller_column(row, RollerKind::Hour);

            row.spawn((
                PanelPart::Colon(false),
                PanelLabel::Colon,
                TextLayout::no_wrap(),
                Text::new(":"),
                ui_font(16.),
                TextColor(palette::INK_DARK),
                Node::default(),
            ));

            spawn_roller_column(row, RollerKind::Minute);

            row.spawn((
                PanelPart::Colon(true),
                PanelLabel::Colon,
                TextLayout::no_wrap(),
                Text::new(":"),
                ui_font(16.),
                TextColor(palette::INK_DARK),
                Node {
                    display: Display::None,
                    ..default()
                },
            ));

            spawn_roller_column(row, RollerKind::Second);
        });

        // 3. Stylized Day / Night switch (12-hour format ONLY; hidden in 24-hour format).
        root.spawn((
            Name::new("PeriodToggleContainer"),
            PanelPart::Periods,
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Stretch,
                ..default()
            },
        ))
        .with_children(|toggle| {
            spawn_period_button(toggle, DayPeriod::Day, icons.sun.clone());
            spawn_period_button(toggle, DayPeriod::Night, icons.moon.clone());

            // Keep the glow behind both options in row and column layouts.
            let stops = vec![ColorStop::auto(Color::NONE); 5];
            toggle.spawn((
                PeriodHalo::default(),
                ZIndex(-1),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(-6.),
                    right: px(-6.),
                    top: px(-6.),
                    bottom: px(-6.),
                    border: UiRect::all(px(3.)),
                    border_radius: BorderRadius::all(px(24.)),
                    ..default()
                },
                BorderGradient::from(LinearGradient::to_bottom_right(stops)),
                BoxShadow::new(Color::NONE, px(0.), px(0.), px(1.), px(6.)),
                Visibility::Hidden,
                Pickable::IGNORE,
            ));
        });

        // 4. Contextual feedback banner (Celebration or Clear Right-Answer Demonstration).
        root.spawn((
            Name::new("FeedbackBannerRoot"),
            FeedbackBannerRoot,
            PanelPart::Banner,
            Node {
                width: Val::Percent(100.0),

                border: UiRect::all(Val::Px(3.0)),
                border_radius: BorderRadius::all(Val::Px(16.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            BackgroundColor(palette::SUCCESS_BG),
            BorderColor::all(palette::SUCCESS_BORDER),
        ))
        .with_children(|banner| {
            banner.spawn((
                FeedbackBannerText,
                PanelLabel::Feedback,
                wrapped(Justify::Center),
                Text::new(""),
                ui_font(16.),
                TextColor(palette::INK_DARK),
            ));
        });

        // 5. Large, visually inviting "Answer" button.
        root.spawn((
            Name::new("SubmitAnswerButton"),
            SubmitAnswerButton,
            Hovered::default(),
            PanelPart::Submit,
            Node {
                width: Val::Percent(100.0),

                border: UiRect::bottom(Val::Px(5.0)),
                border_radius: BorderRadius::all(Val::Px(20.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(palette::ANSWER_BTN_DISABLED),
            BorderColor::all(palette::ANSWER_BTN_DISABLED_BORDER),
        ))
        .observe(on_click_submit_answer)
        .with_children(|btn| {
            btn.spawn((
                SubmitAnswerLabel,
                PanelLabel::Submit,
                wrapped(Justify::Center),
                Text::default(),
                ui_font(16.),
                TextColor(palette::INK_DARK),
                Pickable::IGNORE,
            ));
        });
    });
}

fn spawn_roller_column(parent: &mut ChildSpawnerCommands, kind: RollerKind) {
    let initial_display = if kind == RollerKind::Second {
        Display::None
    } else {
        Display::Flex
    };

    parent
        .spawn((
            Name::new(format!("RollerColumn_{kind:?}")),
            RollerColumn(kind),
            PanelPart::Column(kind),
            Node {
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                display: initial_display,
                ..default()
            },
        ))
        .observe(on_scroll_roller)
        .with_children(|col| {
            // Column unit label (Hours / Minutes / Seconds) — localized to fit the available width.
            col.spawn((Node {
                justify_content: JustifyContent::Center,
                padding: UiRect::bottom(Val::Px(2.0)),
                ..default()
            },))
                .with_children(|hdr| {
                    hdr.spawn((
                        RollerHeaderText(kind),
                        PanelLabel::Unit(kind),
                        Text::default(),
                        ui_font_bold(16.),
                        TextColor(palette::INK_DARK),
                    ));
                });

            // Large "−" step button above roller (matches smaller numbers shown above center).
            col.spawn((
                Name::new(format!("RollerStepDec_{kind:?}")),
                RollerStepButton { kind, delta: -1 },
                PanelPart::Step,
                Node {
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(14.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(palette::STEP_BTN_BG),
                BorderColor::all(palette::CARD_BORDER),
            ))
            .observe(on_click_step_button)
            .observe(on_hover_step_button)
            .observe(on_out_step_button)
            .with_children(|btn| {
                btn.spawn((
                    Text::new("−"),
                    PanelLabel::Step,
                    ui_font(16.),
                    TextColor(palette::INK_DARK),
                    Pickable::IGNORE,
                ));
            });

            // 3D Volumetric cylindrical drum housing (supports wheel/trackpad scroll + drag-and-snap).
            col.spawn((
                Name::new(format!("RollerDrum_{kind:?}")),
                RollerDrumViewport(kind),
                PanelPart::Drum,
                Node {
                    border: UiRect::all(Val::Px(3.0)),
                    border_radius: BorderRadius::all(Val::Px(18.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(palette::DRUM_BG),
                BorderColor::all(palette::CARD_BORDER),
            ))
            .observe(on_drag_start_roller)
            .observe(on_drag_roller)
            .observe(on_drag_end_roller)
            .with_children(|drum| {
                // Highlighted center selection band (clearly frames the chosen number).
                drum.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(4.0),
                        right: Val::Px(4.0),

                        border: UiRect::vertical(Val::Px(2.5)),
                        border_radius: BorderRadius::all(Val::Px(12.0)),
                        ..default()
                    },
                    PanelPart::Band,
                    BackgroundColor(palette::DRUM_WINDOW),
                    BorderColor::all(palette::DRUM_WINDOW_BORDER),
                    Pickable::IGNORE,
                ));

                // 7 cylindrical slots (-3..=3) projected smoothly via UiTransform (outer ±3 show when steppers are hidden).
                for slot_idx in 0..7 {
                    drum.spawn((
                        RollerSlotLabel { kind, slot_idx },
                        PanelLabel::Digits,
                        TextLayout::no_wrap(),
                        Node {
                            position_type: PositionType::Absolute,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        UiTransform::IDENTITY,
                        Pickable::IGNORE,
                        Text::new("00"),
                        ui_font(16.),
                        TextColor(palette::INK_DARK),
                    ));
                }

                // Top & bottom subtle cylinder-depth shadow caps for realistic 3D curvature.
                drum.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(0.0),
                        left: Val::Px(0.0),
                        right: Val::Px(0.0),
                        ..default()
                    },
                    PanelPart::Cap,
                    BackgroundColor(Color::srgba(0.18, 0.16, 0.14, 0.14)),
                    Pickable::IGNORE,
                ));
                drum.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: Val::Px(0.0),
                        left: Val::Px(0.0),
                        right: Val::Px(0.0),
                        ..default()
                    },
                    PanelPart::Cap,
                    BackgroundColor(Color::srgba(0.18, 0.16, 0.14, 0.14)),
                    Pickable::IGNORE,
                ));
            });

            // Large "+" step button below roller (matches larger numbers shown below center).
            col.spawn((
                Name::new(format!("RollerStepInc_{kind:?}")),
                RollerStepButton { kind, delta: 1 },
                PanelPart::Step,
                Node {
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(14.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(palette::STEP_BTN_BG),
                BorderColor::all(palette::CARD_BORDER),
            ))
            .observe(on_click_step_button)
            .observe(on_hover_step_button)
            .observe(on_out_step_button)
            .with_children(|btn| {
                btn.spawn((
                    Text::new("+"),
                    PanelLabel::Step,
                    ui_font(16.),
                    TextColor(palette::INK_DARK),
                    Pickable::IGNORE,
                ));
            });
        });
}

fn spawn_period_button(parent: &mut ChildSpawnerCommands, period: DayPeriod, icon: Handle<Image>) {
    parent
        .spawn((
            PeriodOptionButton(period),
            PanelPart::Period,
            Node {
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),

                border: UiRect::all(Val::Px(3.0)),
                border_radius: BorderRadius::all(Val::Px(18.0)),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(palette::PERIOD_INACTIVE_BG),
            BorderColor::all(palette::CARD_BORDER),
        ))
        .observe(on_click_period_button)
        .with_children(|btn| {
            btn.spawn((
                PanelPart::PeriodIcon,
                ImageNode::new(icon),
                Node {
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ));
            btn.spawn((
                PeriodOptionLabel(period),
                PanelLabel::Period(period),
                Text::default(),
                ui_font(16.),
                wrapped(Justify::Center),
                TextColor(palette::INK_DARK),
                Pickable::IGNORE,
            ));
        });
}

// ---------------------------------------------------------------------------
// Pointer Observers (Settings, Buttons, Wheel/Touchpad Scroll, Drag & Snap)
// ---------------------------------------------------------------------------

fn on_click_panel_settings(
    _trigger: On<PointerClick>,
    mut screen: ResMut<UiScreenState>,
    mut audio: MessageWriter<AudioCueMessage>,
) {
    audio.write(AudioCueMessage(AudioCue::ButtonClick));
    screen.open_modal(ActiveModal::Settings);
}

fn on_hover_panel_settings(
    _trigger: On<PointerOver>,
    mut bg_q: Query<&mut BackgroundColor, With<PanelSettingsButton>>,
) {
    if let Ok(mut bg) = bg_q.single_mut() {
        bg.0 = palette::STEP_BTN_HOVER;
    }
}

fn on_out_panel_settings(
    _trigger: On<PointerOut>,
    mut bg_q: Query<&mut BackgroundColor, With<PanelSettingsButton>>,
) {
    if let Ok(mut bg) = bg_q.single_mut() {
        bg.0 = palette::STEP_BTN_BG;
    }
}

fn on_click_step_button(
    trigger: On<PointerClick>,
    loop_state: Res<GameLoopState>,
    btn_q: Query<&RollerStepButton>,
    mut input: ResMut<AnswerInputState>,
    mut audio: MessageWriter<AudioCueMessage>,
) {
    if loop_state.phase != GameLoopPhase::AwaitingAnswer {
        return;
    }
    if let Ok(btn) = btn_q.get(trigger.entity)
        && input.wheel_mut(btn.kind).step_by(btn.delta)
    {
        audio.write(AudioCueMessage(AudioCue::RollerStep));
    }
}

fn on_hover_step_button(
    trigger: On<PointerOver>,
    mut bg_q: Query<&mut BackgroundColor, With<RollerStepButton>>,
) {
    if let Ok(mut bg) = bg_q.get_mut(trigger.entity) {
        bg.0 = palette::STEP_BTN_HOVER;
    }
}

fn on_out_step_button(
    trigger: On<PointerOut>,
    mut bg_q: Query<&mut BackgroundColor, With<RollerStepButton>>,
) {
    if let Ok(mut bg) = bg_q.get_mut(trigger.entity) {
        bg.0 = palette::STEP_BTN_BG;
    }
}

fn on_scroll_roller(
    mut trigger: On<PointerScroll>,
    loop_state: Res<GameLoopState>,
    col_q: Query<&RollerColumn>,
    mut input: ResMut<AnswerInputState>,
    mut audio: MessageWriter<AudioCueMessage>,
) {
    if loop_state.phase != GameLoopPhase::AwaitingAnswer {
        return;
    }
    let Ok(col) = col_q.get(trigger.entity) else {
        return;
    };
    trigger.propagate(false);
    let is_pixel = matches!(trigger.unit, MouseScrollUnit::Pixel);
    let steps = input.wheel_mut(col.0).apply_scroll(trigger.y, is_pixel);
    if steps != 0 {
        audio.write(AudioCueMessage(AudioCue::RollerStep));
    }
}

fn on_drag_start_roller(
    trigger: On<PointerDragStart>,
    loop_state: Res<GameLoopState>,
    drum_q: Query<&RollerDrumViewport>,
    mut input: ResMut<AnswerInputState>,
) {
    if loop_state.phase != GameLoopPhase::AwaitingAnswer {
        return;
    }
    if let Ok(drum) = drum_q.get(trigger.entity) {
        input.wheel_mut(drum.0).begin_drag();
    }
}

fn on_drag_roller(
    trigger: On<PointerDrag>,
    time: Res<Time>,
    loop_state: Res<GameLoopState>,
    drum_q: Query<&RollerDrumViewport>,
    mut input: ResMut<AnswerInputState>,
    mut audio: MessageWriter<AudioCueMessage>,
) {
    if loop_state.phase != GameLoopPhase::AwaitingAnswer {
        return;
    }
    if let Ok(drum) = drum_q.get(trigger.entity)
        && input
            .wheel_mut(drum.0)
            .drag_delta_y_with_dt(trigger.delta.y, time.delta_secs())
    {
        audio.write(AudioCueMessage(AudioCue::RollerStep));
    }
}

fn on_drag_end_roller(
    trigger: On<PointerDragEnd>,
    drum_q: Query<&RollerDrumViewport>,
    mut input: ResMut<AnswerInputState>,
) {
    if let Ok(drum) = drum_q.get(trigger.entity) {
        input.wheel_mut(drum.0).end_drag();
    }
}

fn on_click_period_button(
    trigger: On<PointerClick>,
    loop_state: Res<GameLoopState>,
    btn_q: Query<&PeriodOptionButton>,
    mut input: ResMut<AnswerInputState>,
    mut audio: MessageWriter<AudioCueMessage>,
) {
    if loop_state.phase != GameLoopPhase::AwaitingAnswer {
        return;
    }
    if let Ok(btn) = btn_q.get(trigger.entity)
        && input.time_format == TimeFormat::TwelveHour
        && input.period != Some(btn.0)
    {
        input.period = Some(btn.0);
        audio.write(AudioCueMessage(AudioCue::PeriodToggle));
    }
}

fn on_click_submit_answer(
    _trigger: On<PointerClick>,
    loop_state: Res<GameLoopState>,
    input: Res<AnswerInputState>,
    mut halo: Single<&mut PeriodHalo>,
    mut submit: MessageWriter<SubmitAnswerRequest>,
    mut audio: MessageWriter<AudioCueMessage>,
) {
    if loop_state.phase != GameLoopPhase::AwaitingAnswer {
        return;
    }
    let Some(answer) = input.build_answer() else {
        halo.remaining = PERIOD_HALO_SECONDS;
        return;
    };
    audio.write(AudioCueMessage(AudioCue::ButtonClick));
    submit.write(SubmitAnswerRequest(answer));
}

// ---------------------------------------------------------------------------
// Frame Synchronization Systems
// ---------------------------------------------------------------------------

fn sync_input_state_with_round_and_difficulty(
    difficulty: Res<ActiveDifficulty>,
    loop_state: Res<GameLoopState>,
    mut input: ResMut<AnswerInputState>,
) {
    input.sync_to_stage(&difficulty.stage);

    // A fresh spin starts a new question, even if the difficulty is unchanged.
    if input.last_synced_round != loop_state.round_number {
        input.last_synced_round = loop_state.round_number;
        input.reset_for_new_round();
    }
}

fn tick_roller_animations(
    time: Res<Time>,
    mut input: ResMut<AnswerInputState>,
    mut audio: MessageWriter<AudioCueMessage>,
) {
    let dt = time.delta_secs();
    let hour_step = input.hour.tick_animation(dt);
    let min_step = input.minute.tick_animation(dt);
    let sec_step = input.second.tick_animation(dt);
    if hour_step || min_step || sec_step {
        audio.write(AudioCueMessage(AudioCue::RollerStep));
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn render_rollers_and_controls(
    input: Res<AnswerInputState>,
    difficulty: Res<ActiveDifficulty>,
    theme: Res<ClockTheme>,
    metrics: Res<AnswerPanelMetrics>,
    mut header_q: Query<
        (&RollerHeaderText, &mut TextColor),
        (Without<RollerSlotLabel>, Without<PeriodOptionLabel>),
    >,
    mut drum_border_q: Query<(&RollerDrumViewport, &mut BorderColor)>,
    mut slot_q: Query<
        (
            &RollerSlotLabel,
            &mut Text,
            &mut TextColor,
            &mut UiTransform,
        ),
        Without<PeriodOptionLabel>,
    >,
    mut period_btn_q: Query<
        (&PeriodOptionButton, &mut BackgroundColor, &mut BorderColor),
        Without<RollerDrumViewport>,
    >,
    mut period_lbl_q: Query<(&PeriodOptionLabel, &mut TextColor)>,
) {
    let color_coded = difficulty.stage.visual_hints.color_coded_hands;
    let accent_for = |kind: RollerKind| -> Color {
        if !color_coded {
            return palette::CARD_BORDER;
        }
        match kind {
            RollerKind::Hour => theme.hour_hand_hint_color,
            RollerKind::Minute => theme.minute_hand_hint_color,
            RollerKind::Second => theme.second_hand_hint_color,
        }
    };

    for (hdr, mut color) in &mut header_q {
        color.0 = if color_coded {
            accent_for(hdr.0)
        } else {
            palette::INK_DARK
        };
    }

    for (drum, mut border) in &mut drum_border_q {
        *border = BorderColor::all(accent_for(drum.0));
    }

    // Project all 3 volumetric drums onto their 7 cylindrical UI slots.
    let expanded = !metrics.show_steppers;
    let hour_slots = input
        .hour
        .visible_slots_extended(metrics.drum_radius, expanded);
    let min_slots = input
        .minute
        .visible_slots_extended(metrics.drum_radius, expanded);
    let sec_slots = input
        .second
        .visible_slots_extended(metrics.drum_radius, expanded);
    let pad_hour = input.time_format == TimeFormat::TwentyFourHour;

    for (slot_meta, mut text, mut color, mut ui_tr) in &mut slot_q {
        let proj = match slot_meta.kind {
            RollerKind::Hour => hour_slots[slot_meta.slot_idx],
            RollerKind::Minute => min_slots[slot_meta.slot_idx],
            RollerKind::Second => sec_slots[slot_meta.slot_idx],
        };
        let pad = match slot_meta.kind {
            RollerKind::Hour => pad_hour,
            RollerKind::Minute | RollerKind::Second => true,
        };
        let formatted = RollerWheel::format_value(proj.value, pad);
        if text.0 != formatted {
            text.0 = formatted;
        }
        ui_tr.translation = Val2::px(0.0, proj.y_offset_px);
        ui_tr.scale = Vec2::new(proj.scale_x, proj.scale_y);

        let base = if proj.is_selected {
            palette::INK_DARK
        } else {
            palette::INK_MUTED
        };
        let srgba = base.to_srgba();
        color.0 = Color::srgba(srgba.red, srgba.green, srgba.blue, proj.alpha);
    }

    for (btn, mut bg, mut border) in &mut period_btn_q {
        let selected = input.period == Some(btn.0);
        match (btn.0, selected) {
            (DayPeriod::Day, true) => {
                bg.0 = palette::DAY_ACTIVE_BG;
                *border = BorderColor::all(palette::DAY_ACTIVE_BORDER);
            }
            (DayPeriod::Night, true) => {
                bg.0 = palette::NIGHT_ACTIVE_BG;
                *border = BorderColor::all(palette::NIGHT_ACTIVE_BORDER);
            }
            (_, false) => {
                bg.0 = palette::PERIOD_INACTIVE_BG;
                *border = BorderColor::all(palette::CARD_BORDER);
            }
        }
    }

    for (lbl, mut color) in &mut period_lbl_q {
        let selected = input.period == Some(lbl.0);
        color.0 = match (lbl.0, selected) {
            (DayPeriod::Night, true) => Color::WHITE,
            _ => palette::INK_DARK,
        };
    }
}

fn render_submit_controls(
    time: Res<Time>,
    loop_state: Res<GameLoopState>,
    input: Res<AnswerInputState>,
    button: Single<(&Hovered, &mut BackgroundColor, &mut BorderColor), With<SubmitAnswerButton>>,
    mut label: Single<&mut TextColor, With<SubmitAnswerLabel>>,
    halo: Single<(
        &mut PeriodHalo,
        &mut Visibility,
        &mut BorderGradient,
        &mut BoxShadow,
    )>,
) {
    let awaiting = loop_state.phase == GameLoopPhase::AwaitingAnswer;
    let ready = input.build_answer().is_some();
    let (hover, mut bg, mut border) = button.into_inner();
    let (fill, edge, ink) = if awaiting && ready {
        let fill = if hover.get() {
            palette::ANSWER_BTN_HOVER
        } else {
            palette::ANSWER_BTN_BG
        };
        (fill, palette::ANSWER_BTN_BORDER, Color::WHITE)
    } else {
        (
            palette::ANSWER_BTN_DISABLED,
            palette::ANSWER_BTN_DISABLED_BORDER,
            palette::INK_DARK,
        )
    };
    bg.set_if_neq(BackgroundColor(fill));
    border.set_if_neq(BorderColor::all(edge));
    label.set_if_neq(TextColor(ink));

    let (mut halo, mut visibility, mut gradient, mut shadow) = halo.into_inner();
    if halo.remaining <= 0. {
        return;
    }
    halo.remaining = (halo.remaining - time.delta_secs()).max(0.);
    if !awaiting || ready || halo.remaining == 0. {
        halo.remaining = 0.;
        *visibility = Visibility::Hidden;
        return;
    }
    visibility.set_if_neq(Visibility::Inherited);
    let progress = 1. - halo.remaining / PERIOD_HALO_SECONDS;
    let alpha = (halo.remaining / 0.45).min(1.);
    let hue = 190. + 360. * progress;
    if let Gradient::Linear(ring) = &mut gradient.0[0] {
        for (i, stop) in ring.stops.iter_mut().enumerate() {
            stop.color = Color::hsla((hue + i as f32 * 75.) % 360., 0.9, 0.54, alpha);
        }
    }
    // Only a faint tint should show through the gap between the two buttons.
    shadow.0[0].color = Color::hsla(hue % 360., 0.95, 0.55, 0.14 * alpha);
}

fn render_feedback(
    loop_state: Res<GameLoopState>,
    clock: Res<GameClockState>,
    difficulty: Res<ActiveDifficulty>,
    config: Res<GameConfigResource>,
    i18n: Res<LocalizationResource>,
    mut banner_q: Query<
        (&mut Node, &mut BackgroundColor, &mut BorderColor),
        With<FeedbackBannerRoot>,
    >,
    mut banner_text_q: Query<&mut Text, With<FeedbackBannerText>>,
) {
    let Ok((mut node, mut bg, mut border)) = banner_q.single_mut() else {
        return;
    };
    let Ok(mut text) = banner_text_q.single_mut() else {
        return;
    };

    match loop_state.phase {
        GameLoopPhase::Celebrating => {
            if node.display != Display::Flex {
                node.display = Display::Flex;
            }
            bg.0 = palette::SUCCESS_BG;
            *border = BorderColor::all(palette::SUCCESS_BORDER);
            let mut msg = i18n.0.tr("feedback-correct");
            if let Some(DifficultyTransition::Promoted { to, .. }) = loop_state.last_transition {
                let stage_num = (to + 1).to_string();
                let up = i18n.0.tr_param("feedback-level-up", "stage", &stage_num);
                msg = format!("{msg}  {up}");
            }
            if text.0 != msg {
                text.0 = msg;
            }
        }
        GameLoopPhase::ShowingCorrection => {
            if node.display != Display::Flex {
                node.display = Display::Flex;
            }
            bg.0 = palette::CORRECTION_BG;
            *border = BorderColor::all(palette::CORRECTION_BORDER);
            let expected = loop_state
                .last_evaluation
                .map(|e| e.expected)
                .unwrap_or(clock.target);
            let fmt_time = i18n.0.format_time_display(
                expected,
                difficulty.stage.time_format,
                difficulty.stage.show_second_hand,
                &config.0.day_periods,
            );
            let msg = i18n.0.tr_param("feedback-wrong", "time", &fmt_time);
            if text.0 != msg {
                text.0 = msg;
            }
        }
        _ => {
            if node.display != Display::None {
                node.display = Display::None;
            }
        }
    }
}

#[cfg(test)]
mod tests;
