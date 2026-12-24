//! Optional hand hints. Only the small bubbles use a custom material.
//! Bevy UI handles text shaping, picking and the logical / physical pixel conversion.
use bevy::asset::{AssetPath, embedded_asset, embedded_path};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use bevy::text::{LineBreak, LineHeight};
use clock_core::{AudioCue, GameLoopPhase, GameTime, HandAngles, TimeFormat};
use clock_engine::game_loop::GameLoopState;
use clock_engine::resources::{
    ActiveDifficulty, AudioCueMessage, ClockTheme, GameClockState, GameConfigResource,
    LocalizationResource,
};
use clock_engine::scene_plugin::{ActiveScene, SceneRegistryResource};
use clock_engine::viewport::{
    BASE_CLOCK_DIAMETER, LayoutState, WORLD_HEIGHT, compute_responsive_ui_scale,
    sync_viewports_and_clock_scale,
};

use crate::hud::HudBar;
use crate::modals::{ActiveModal, UiScreenState};
use crate::style::ui_font_bold;

pub(super) struct HintsPlugin;

impl Plugin for HintsPlugin {
    fn build(&self, app: &mut App) {
        if app.get_sub_app(bevy::render::RenderApp).is_some() {
            embedded_asset!(app, "hint.wgsl");
            app.add_plugins(UiMaterialPlugin::<HintGlass>::default());
        } else {
            app.init_resource::<Assets<HintGlass>>();
        }
        app.add_systems(
            Update,
            (sync_hints, place_hints, animate_hints)
                .chain()
                .after(sync_viewports_and_clock_scale),
        );
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct HintGlass {
    #[uniform(0)]
    rim: Vec4, // Linear RGB and shimmer phase.
    #[uniform(1)]
    sheen: Vec4, // Sky reflection and burst start time, negative between bursts.
    #[uniform(2)]
    bubble: Vec4, // Scene tint and persistent reveal flag.
}

impl UiMaterial for HintGlass {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            AssetPath::from_path_buf(embedded_path!("hint.wgsl")).with_source("embedded"),
        )
    }
}

const DIAMETER: f32 = 52.;
const OPEN_SCALE: f32 = 1.14;
const BURST_SECS: f64 = 0.68;

#[derive(Component)]
struct Hint {
    hand: usize,
    answer: String,
    opened: Option<f64>,
    show_unit_when_closed: bool,
    size: f32,
    label: Entity,
    unit: Entity,
    glass: Entity,
}

#[derive(PartialEq)]
struct Question {
    round: u32,
    time: GameTime,
    format: TimeFormat,
    values: [Option<u8>; 3],
}

fn can_reveal(phase: GameLoopPhase) -> bool {
    matches!(
        phase,
        GameLoopPhase::PostStopPause
            | GameLoopPhase::PanelSlidingIn
            | GameLoopPhase::AwaitingAnswer
    )
}

fn reveal(
    click: On<PointerClick>,
    mut hints: Query<&mut Hint>,
    screen: Res<UiScreenState>,
    game: Res<GameLoopState>,
    time: Res<Time>,
    mut audio: MessageWriter<AudioCueMessage>,
) {
    if click.button == PointerButton::Primary
        && screen.active_modal == ActiveModal::None
        && can_reveal(game.phase)
        && let Ok(mut hint) = hints.get_mut(click.entity)
        && hint.opened.is_none()
    {
        hint.opened = Some(time.elapsed_secs_f64());
        audio.write(AudioCueMessage(AudioCue::ButtonClick));
    }
}

// The enamel and hand colors come from the world. Dawn adds peach highlights,
// dusk adds rose and the night palette shifts toward cool moonlight.
fn glass_for(hand: usize, theme: &ClockTheme, clock: &GameClockState, accent: Color) -> HintGlass {
    let w = clock.diurnal.weights;
    let sky = vec3(1., 0.62, 0.28) * w.morning
        + vec3(0.18, 0.92, 1.) * w.day
        + vec3(1., 0.32, 0.52) * w.evening
        + vec3(0.44, 0.42, 1.) * w.night;
    let hand_color = [
        theme.hour_hand_hint_color,
        theme.minute_hand_hint_color,
        theme.second_hand_hint_color,
    ][hand];
    let enamel = theme.bezel_color.to_linear().to_vec4().truncate();
    // Interpolate hues once on spawn. Mixing complementary RGB colors would grey the film.
    let dye = Hsva::from(accent).mix(&Hsva::from(hand_color), 0.32);
    let bubble = Color::hsv(dye.hue, 0.91, 1.)
        .to_linear()
        .to_vec4()
        .truncate();
    let hand_tint = hand_color.to_linear().to_vec4().truncate();
    let bright = |v: Vec3| v / v.max_element().max(0.06);
    HintGlass {
        rim: bright(hand_tint.lerp(enamel, 0.18)).extend(hand as f32 * 2.1),
        sheen: bright(sky.lerp(enamel, 0.18)).extend(-1.),
        bubble: bubble.extend(0.),
    }
}

#[allow(clippy::too_many_arguments)]
fn sync_hints(
    mut commands: Commands,
    config: Res<GameConfigResource>,
    game: Res<GameLoopState>,
    clock: Res<GameClockState>,
    difficulty: Res<ActiveDifficulty>,
    theme: Res<ClockTheme>,
    active: Res<ActiveScene>,
    scenes: Res<SceneRegistryResource>,
    i18n: Res<LocalizationResource>,
    mut materials: ResMut<Assets<HintGlass>>,
    hints: Query<(Entity, &Hint)>,
    mut texts: Query<&mut Text>,
    mut current: Local<Option<Question>>,
) {
    // Keep the original values during feedback even if the player just changed stages.
    if config.0.hints_enabled
        && matches!(
            game.phase,
            GameLoopPhase::Celebrating | GameLoopPhase::ShowingCorrection
        )
    {
        return;
    }
    let stage = &difficulty.stage;
    let next = (config.0.hints_enabled && can_reveal(game.phase)).then(|| Question {
        round: game.round_number,
        time: clock.target,
        format: stage.time_format,
        values: stage.missing_dial_labels(clock.target),
    });
    let units = [
        "roller-hours-short",
        "roller-minutes-short",
        "roller-seconds-short",
    ];
    if *current == next {
        if current.is_some() && i18n.is_changed() {
            for (_, hint) in &hints {
                if let Ok(mut unit) = texts.get_mut(hint.unit) {
                    unit.0 = i18n.0.tr(units[hint.hand]);
                }
            }
        }
        return;
    }
    for (entity, _) in &hints {
        commands.entity(entity).despawn();
    }
    *current = next;
    let Some(question) = current.as_ref() else {
        return;
    };
    let accent = scenes
        .0
        .get(&active.current)
        .map_or(theme.bezel_color, |m| {
            let [r, g, b] = m.accent_rgb;
            Color::srgb(r, g, b)
        });
    for (hand, value) in question.values.iter().enumerate() {
        let Some(value) = value else { continue };
        let answer = if hand == 0 && question.format == TimeFormat::TwelveHour {
            value.to_string()
        } else {
            format!("{value:02}")
        };
        let root = commands
            .spawn((
                Name::new(["HourHint", "MinuteHint", "SecondHint"][hand]),
                Node {
                    position_type: PositionType::Absolute,
                    width: px(DIAMETER),
                    height: px(DIAMETER),
                    border_radius: BorderRadius::MAX,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                // Keep the glyph readable while the GPU warms up the material pipeline.
                BackgroundColor(accent.with_alpha(0.14)),
                GlobalZIndex(150),
            ))
            .observe(reveal)
            .id();
        // Only the circle can take clicks. The halo and flying sparks are transparent to picking.
        let glass = commands
            .spawn((
                ChildOf(root),
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(-35),
                    top: percent(-35),
                    width: percent(170),
                    height: percent(170),
                    ..default()
                },
                MaterialNode(materials.add(glass_for(hand, &theme, &clock, accent))),
            ))
            .id();
        let label = commands
            .spawn((
                ChildOf(root),
                Pickable::IGNORE,
                Text::new("?"),
                ui_font_bold(30.),
                TextColor(Color::srgba(1., 1., 1., 0.94)),
                TextLayout::linebreak(LineBreak::NoWrap),
                LineHeight::RelativeToFont(1.),
                TextShadow {
                    offset: vec2(0., 1.5),
                    color: Color::srgba(0.01, 0.02, 0.10, 0.9),
                },
            ))
            .id();
        let unit = commands
            .spawn((
                ChildOf(root),
                Pickable::IGNORE,
                Text::new(i18n.0.tr(units[hand])),
                ui_font_bold(13.),
                TextShadow {
                    offset: vec2(0., 1.),
                    color: Color::srgba(0., 0., 0.12, 0.8),
                },
                LineHeight::RelativeToFont(1.),
                TextLayout::linebreak(LineBreak::NoWrap),
                Node {
                    display: Display::None,
                    ..default()
                },
            ))
            .id();
        commands.entity(root).insert(Hint {
            hand,
            answer,
            opened: None,
            show_unit_when_closed: false,
            size: 1.,
            label,
            unit,
            glass,
        });
    }
}

#[derive(PartialEq, Clone, Copy)]
struct Geometry {
    scene: Vec2,
    radius: f32,
    hud_end: Vec2,
    angles: HandAngles,
    visible: [bool; 3],
}

struct Placement {
    centers: [Vec2; 3],
    diameter: f32,
    show_units: [bool; 3],
}

impl Geometry {
    fn place(self) -> Placement {
        let center = self.scene * 0.5;
        // Leave room for the larger revealed disc from the start. A tap never moves another hint.
        let angles = [
            self.angles.hour_cw_rad,
            self.angles.minute_cw_rad,
            self.angles.second_cw_rad,
        ];
        // Size to the space along the actual rays. A narrow scene still has plenty
        // of room above and below the dial when the hands point to twelve or six.
        let orbit_start = self.radius + 7.;
        let mut extent = 28. * OPEN_SCALE;
        for (i, &angle) in angles.iter().enumerate() {
            if self.visible[i] {
                let (x, y) = HandAngles::cw_to_unit_vec2(angle);
                let ray = vec2(x, y).abs();
                let available = (center - 3. - ray * orbit_start) / (1. + ray);
                extent = extent.min(available.min_element());
            }
        }
        extent = extent.max(24. * OPEN_SCALE);
        let diameter = extent * 2. / OPEN_SCALE;
        let orbit = orbit_start + extent;
        let bounds = Rect::from_corners(Vec2::splat(extent + 2.), self.scene - (extent + 2.));
        let mut centers = [Vec2::ZERO; 3];
        let mut show_units = [false; 3];
        // At midnight the minute stays in the middle, with hours to the left and seconds to the right.
        let order = [1, 0, 2];
        for (index, &i) in order.iter().enumerate() {
            if !self.visible[i] {
                continue;
            }
            let angle = angles[i];
            let earlier = &order[..index];
            // Search symmetrically along the bezel only when the actual ray is obstructed.
            // Equal angles fan out in opposite directions, including across twelve o'clock.
            for step in 0..360_u32 {
                let sign = if step.is_multiple_of(2) { 1. } else { -1. };
                let a = angle as f32 + sign * (step.div_ceil(2) as f32).to_radians();
                let pos = center + orbit * vec2(a.sin(), -a.cos());
                if !bounds.contains(pos)
                    || (pos.x < self.hud_end.x + extent && pos.y < self.hud_end.y + extent)
                {
                    continue;
                }
                if earlier
                    .iter()
                    .any(|&j| self.visible[j] && pos.distance(centers[j]) < 2. * extent + 4.)
                {
                    continue;
                }
                centers[i] = pos;
                show_units[i] = step > 8;
                break;
            }
            for &j in earlier {
                if self.visible[j] && (angle - angles[j]).cos() > 0.90 {
                    show_units[i] = true;
                    show_units[j] = true;
                }
            }
        }
        Placement {
            centers,
            diameter,
            show_units,
        }
    }
}

fn place_hints(
    layout: Res<LayoutState>,
    clock: Res<GameClockState>,
    hud: Query<&ComputedNode, With<HudBar>>,
    mut hints: Query<(Entity, &mut Hint)>,
    mut nodes: Query<&mut Node>,
    mut previous: Local<Option<Geometry>>,
) {
    if hints.is_empty() {
        *previous = None;
        return;
    }
    let frame = &layout.frame;
    let scale = compute_responsive_ui_scale(frame.window_width, frame.window_height);
    let scene = vec2(frame.scene_viewport.width, frame.scene_viewport.height) / scale;
    let mut visible = [false; 3];
    let mut fresh = false;
    for (_, hint) in &mut hints {
        visible[hint.hand] = true;
        fresh |= hint.is_added();
    }
    let hud_end = hud.single().map_or(Vec2::ZERO, |n| {
        n.size * n.inverse_scale_factor + vec2(22., 20.)
    });
    let geometry = Geometry {
        scene,
        hud_end,
        angles: clock.angles,
        visible,
        radius: 0.5 * BASE_CLOCK_DIAMETER * layout.clock_world_scale * scene.y / WORLD_HEIGHT,
    };
    if !fresh && *previous == Some(geometry) {
        return;
    }
    *previous = Some(geometry);
    let placement = geometry.place();
    for (entity, mut hint) in &mut hints {
        let pos = placement.centers[hint.hand] - DIAMETER * 0.5;
        let mut node = nodes.get_mut(entity).unwrap();
        node.left = px(pos.x);
        node.top = px(pos.y);
        hint.size = placement.diameter / DIAMETER;
        hint.show_unit_when_closed = placement.show_units[hint.hand];
    }
}

fn animate_hints(
    time: Res<Time>,
    hints: Query<(Entity, Ref<Hint>)>,
    mut transforms: Query<&mut UiTransform>,
    mut labels: Query<(&mut Text, &mut TextFont, &mut TextColor)>,
    mut nodes: Query<&mut Node>,
    glass_nodes: Query<&MaterialNode<HintGlass>>,
    mut materials: ResMut<Assets<HintGlass>>,
) {
    let now = time.elapsed_secs_f64();
    for (root, hint) in &hints {
        let elapsed = hint.opened.map(|t| (now - t) as f32);
        let growing = elapsed.map_or(0., |t| 1. - (1. - t / 0.22).max(0.).powi(3));
        let scale = hint.size * (1. + (OPEN_SCALE - 1.) * growing);
        let mut transform = transforms.get_mut(root).unwrap();
        if transform.scale.x != scale {
            transform.scale = Vec2::splat(scale);
        }
        let (mut text, mut font, mut color) = labels.get_mut(hint.label).unwrap();
        if hint.is_changed() {
            if elapsed.is_some() && text.0 == "?" {
                text.0.clone_from(&hint.answer);
            }
            // Nearby hands need units even before reveal. Every revealed value needs one.
            let show_unit = elapsed.is_some() || hint.show_unit_when_closed;
            let display = if show_unit {
                Display::Flex
            } else {
                Display::None
            };
            let mut unit = nodes.get_mut(hint.unit).unwrap();
            if unit.display != display {
                unit.display = display;
            }
            let size = bevy::text::FontSize::Px(if show_unit { 23. } else { 30. });
            if font.font_size != size {
                font.font_size = size;
            }
        }
        // Leave the question mark still. Only the film shifts gently before a tap.
        let Some(elapsed) = elapsed else {
            continue;
        };
        let handle = &glass_nodes.get(hint.glass).unwrap().0;
        let glass = materials.get(handle).unwrap();
        let pulse = 0.5 + 0.5 * (time.elapsed_secs_wrapped() * 3. + glass.rim.w).sin();
        let tint = glass.rim.truncate().lerp(glass.sheen.truncate(), pulse);
        let ink = Vec3::ONE.lerp(tint, 0.16 + 0.34 * pulse);
        color.0 = Color::linear_rgb(ink.x, ink.y, ink.z);
        // Keep the rim lit after the burst ends and the effect quad shrinks again.
        let burst = elapsed < BURST_SECS as f32;
        if glass.bubble.w == 0. || burst != (glass.sheen.w >= 0.) {
            let mut glass = materials.get_mut(handle).unwrap();
            glass.bubble.w = 1.;
            glass.sheen.w = if burst {
                time.elapsed_secs_wrapped()
            } else {
                -1.
            };
            transforms.get_mut(hint.glass).unwrap().scale =
                Vec2::splat(if burst { 4.6 / 1.7 } else { 1. });
        }
    }
}

#[cfg(test)]
mod tests;
