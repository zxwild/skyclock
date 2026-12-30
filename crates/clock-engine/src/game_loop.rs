use bevy::prelude::*;
use clock_core::{
    AnswerEvaluation, AudioCue, DifficultyTransition, GameConfig, GameLoopPhase, GameTime, SceneId,
    SceneRegistry, SpinTrajectory, evaluate_answer,
};
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

use crate::curtain::{CurtainState, ease_curtain_close, ease_curtain_open};
use crate::resources::{
    ActiveDifficulty, AnswerEvaluatedMessage, AudioCueMessage, GameClockState, GameConfigResource,
    ProfileManagerResource, SubmitAnswerRequest, SwitchSceneRequest,
};
use crate::scene_plugin::{
    ActiveScene, SceneRegistryResource, SceneRoot, swap_active_scene_behind_curtain,
};
use crate::viewport::{LayoutState, sync_viewports_and_clock_scale};

/// Root UI container for the right-hand answer panel that slides in/out synchronously
/// with the scene camera viewport crop.
#[derive(Component, Debug)]
pub struct AnswerPanelRoot;

/// Inner content slot inside [`AnswerPanelRoot`] populated by the UI panel plugin.
#[derive(Component, Debug)]
pub struct AnswerPanelContentSlot;

/// Explicit acknowledgement of the previous wrong answer.
#[derive(Message, Debug, Clone, Copy)]
pub struct ContinueAfterCorrection;

/// Master runtime state of the 9-step gameplay loop.
#[derive(Resource, Debug)]
pub struct GameLoopState {
    pub phase: GameLoopPhase,
    pub phase_elapsed: f32,
    pub spin_trajectory: Option<SpinTrajectory>,
    pub last_evaluation: Option<AnswerEvaluation>,
    pub last_transition: Option<DifficultyTransition>,
    pub round_number: u32,
    last_spin_tick_bucket: i64,
    rng: StdRng,
}

impl GameLoopState {
    pub fn new(config: &GameConfig, seed: Option<u64>) -> Self {
        let rng = match seed {
            Some(s) => StdRng::seed_from_u64(s),
            None => StdRng::from_rng(&mut rand::rng()),
        };
        // Start with curtain already closed so the initial scene spawns behind it and opens smoothly.
        Self {
            phase: GameLoopPhase::CurtainClosing,
            phase_elapsed: config.game_loop.curtain_close_seconds,
            spin_trajectory: None,
            last_evaluation: None,
            last_transition: None,
            round_number: 0,
            last_spin_tick_bucket: 0,
            rng,
        }
    }

    /// Selects a random registered world for the next round, avoiding repeating `current`
    /// whenever multiple worlds are registered.
    pub fn pick_random_scene(
        &mut self,
        registry: &SceneRegistry,
        current: &SceneId,
    ) -> Option<SceneId> {
        let all: Vec<SceneId> = registry.iter().map(|m| m.id.clone()).collect();
        if all.is_empty() {
            return None;
        }
        if all.len() == 1 {
            return Some(all[0].clone());
        }
        let others: Vec<SceneId> = all.into_iter().filter(|id| id != current).collect();
        let idx = self.rng.random_range(0..others.len());
        Some(others[idx].clone())
    }

    /// Generates a new valid target time for `difficulty` and plans a smooth forward spin.
    pub fn start_next_spin(
        &mut self,
        clock: &mut GameClockState,
        difficulty: &ActiveDifficulty,
        config: &GameConfig,
    ) {
        let prev = Some(clock.current.to_game_time_floor());
        let next_target = difficulty.stage.generate_task_time(&mut self.rng, prev);
        self.start_spin_to(next_target, clock, config);
    }

    /// Plans a smooth forward spin to an explicit `target` (useful for deterministic tests).
    pub fn start_spin_to(
        &mut self,
        target: GameTime,
        clock: &mut GameClockState,
        config: &GameConfig,
    ) {
        let traj = SpinTrajectory::plan(
            clock.current,
            target,
            config.game_loop.spin_extra_full_days,
            config.game_loop.spin_duration_seconds,
        );
        clock.target = target;
        self.spin_trajectory = Some(traj);
        self.phase = GameLoopPhase::Spinning;
        self.phase_elapsed = 0.0;
        self.round_number = self.round_number.saturating_add(1);
        self.last_spin_tick_bucket = (clock.current.total_seconds() / 1800.0).floor() as i64;
    }
}

/// Plugin driving the 9-step game loop state machine and right-hand sliding panel container.
pub struct GameLoopPlugin;

impl Plugin for GameLoopPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<ContinueAfterCorrection>()
            .add_systems(Startup, spawn_answer_panel_container)
            .add_systems(
                Update,
                (
                    handle_scene_switch_requests,
                    advance_game_loop.before(sync_viewports_and_clock_scale),
                    sync_answer_panel_slide.after(sync_viewports_and_clock_scale),
                )
                    .chain(),
            );
    }
}

fn spawn_answer_panel_container(mut commands: Commands, config: Res<GameConfigResource>) {
    commands
        .spawn((
            Name::new("AnswerPanelRoot"),
            AnswerPanelRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(100.0),
                top: Val::Percent(0.0),
                width: Val::Percent(config.0.layout.answer_panel_width_ratio() * 100.0),
                height: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(24.0)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Stretch,
                border: UiRect::left(Val::Px(4.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.98, 0.96, 0.91)),
            BorderColor::all(Color::srgb(0.84, 0.68, 0.36)),
            GlobalZIndex(200),
            Visibility::Hidden,
        ))
        .with_children(|panel| {
            panel.spawn((
                Name::new("AnswerPanelContentSlot"),
                AnswerPanelContentSlot,
                Node {
                    width: Val::Percent(100.0),
                    max_width: Val::Px(540.0),
                    height: Val::Percent(100.0),
                    align_self: AlignSelf::Center,
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Stretch,
                    row_gap: Val::Px(14.0),
                    ..default()
                },
            ));
        });
}

fn handle_scene_switch_requests(
    mut switch_requests: MessageReader<SwitchSceneRequest>,
    mut active_scene: ResMut<ActiveScene>,
    mut loop_state: ResMut<GameLoopState>,
    mut audio_writer: MessageWriter<AudioCueMessage>,
) {
    if loop_state.phase == GameLoopPhase::ShowingCorrection {
        switch_requests.clear();
        return;
    }
    if let Some(req) = switch_requests.read().last() {
        active_scene.pending = Some(req.0.clone());
        loop_state.phase = GameLoopPhase::CurtainClosing;
        loop_state.phase_elapsed = 0.0;
        loop_state.spin_trajectory = None;
        audio_writer.write(AudioCueMessage(AudioCue::CurtainWhoosh));
    }
}

#[allow(clippy::too_many_arguments)]
fn advance_game_loop(
    mut commands: Commands,
    time: Res<Time>,
    config: Res<GameConfigResource>,
    registry: Res<SceneRegistryResource>,
    mut loop_state: ResMut<GameLoopState>,
    mut clock: ResMut<GameClockState>,
    mut layout: ResMut<LayoutState>,
    mut curtain: ResMut<CurtainState>,
    mut active_scene: ResMut<ActiveScene>,
    mut difficulty: ResMut<ActiveDifficulty>,
    mut profiles: Option<ResMut<ProfileManagerResource>>,
    scene_roots: Query<Entity, With<SceneRoot>>,
    mut submit_reader: MessageReader<SubmitAnswerRequest>,
    mut acknowledgements: MessageReader<ContinueAfterCorrection>,
    mut eval_writer: MessageWriter<AnswerEvaluatedMessage>,
    mut audio_writer: MessageWriter<AudioCueMessage>,
) {
    let dt = time.delta_secs();
    let cfg = &config.0.game_loop;
    // Drain even outside the correction phase so an early click cannot skip the next answer.
    let acknowledged = !acknowledgements.is_empty();
    acknowledgements.clear();

    match loop_state.phase {
        GameLoopPhase::CurtainClosing => {
            loop_state.phase_elapsed += dt;
            let progress = (loop_state.phase_elapsed / cfg.curtain_close_seconds).clamp(0.0, 1.0);
            curtain.coverage = ease_curtain_close(progress);

            if progress >= 1.0 {
                curtain.coverage = 1.0;
                layout.panel_reveal = 0.0;
                clock.spin_speed_intensity = 0.0;
                swap_active_scene_behind_curtain(&mut commands, &mut active_scene, &scene_roots);
                loop_state.phase = GameLoopPhase::CurtainOpening;
                loop_state.phase_elapsed = 0.0;
                audio_writer.write(AudioCueMessage(AudioCue::CurtainWhoosh));
            }
        }

        GameLoopPhase::CurtainOpening => {
            loop_state.phase_elapsed += dt;
            let progress = (loop_state.phase_elapsed / cfg.curtain_open_seconds).clamp(0.0, 1.0);
            curtain.coverage = ease_curtain_open(progress);

            if progress >= 1.0 {
                curtain.coverage = 0.0;
                loop_state.start_next_spin(&mut clock, &difficulty, &config.0);
            }
        }

        GameLoopPhase::Spinning => {
            loop_state.phase_elapsed += dt;
            if let Some(traj) = loop_state.spin_trajectory {
                let sample = traj.sample(loop_state.phase_elapsed);
                clock.set_continuous(sample.time, &config.0);
                clock.spin_speed_intensity = sample.speed_intensity;

                // Emit discrete spin ticks as hands sweep across half-hour intervals.
                let bucket = (sample.time.total_seconds() / 1800.0).floor() as i64;
                if bucket != loop_state.last_spin_tick_bucket {
                    loop_state.last_spin_tick_bucket = bucket;
                    audio_writer.write(AudioCueMessage(AudioCue::SpinTick));
                }

                if sample.finished {
                    // Snap cleanly onto the canonical target time and pause.
                    let target = clock.target;
                    clock.set_continuous(target.to_continuous(), &config.0);
                    clock.spin_speed_intensity = 0.0;
                    loop_state.phase = GameLoopPhase::PostStopPause;
                    loop_state.phase_elapsed = 0.0;
                    audio_writer.write(AudioCueMessage(AudioCue::ClockTick));
                }
            } else {
                loop_state.start_next_spin(&mut clock, &difficulty, &config.0);
            }
        }

        GameLoopPhase::PostStopPause => {
            loop_state.phase_elapsed += dt;
            if loop_state.phase_elapsed >= cfg.post_stop_pause_seconds {
                loop_state.phase = GameLoopPhase::PanelSlidingIn;
                loop_state.phase_elapsed = 0.0;
            }
        }

        GameLoopPhase::PanelSlidingIn => {
            loop_state.phase_elapsed += dt;
            let u = (loop_state.phase_elapsed / cfg.panel_slide_in_seconds).clamp(0.0, 1.0);
            layout.panel_reveal = smoothstep(u);

            if u >= 1.0 {
                layout.panel_reveal = 1.0;
                loop_state.phase = GameLoopPhase::AwaitingAnswer;
                loop_state.phase_elapsed = 0.0;
            }
        }

        GameLoopPhase::AwaitingAnswer => {
            loop_state.phase_elapsed += dt;
            if let Some(submission) = submit_reader.read().last() {
                match evaluate_answer(
                    clock.target,
                    submission.0,
                    &difficulty.stage,
                    &config.0.day_periods,
                ) {
                    Ok(evaluation) => {
                        let transition = if let Some(ref mut prof_mgr) = profiles {
                            match prof_mgr
                                .0
                                .record_attempt(evaluation.is_correct, &config.0.adaptive)
                            {
                                Ok(tr) => {
                                    if let Some(active_prof) = prof_mgr.0.active_profile() {
                                        let next_idx = active_prof.difficulty.current_stage;
                                        if next_idx != difficulty.stage_index {
                                            *difficulty =
                                                ActiveDifficulty::from_config(&config.0, next_idx);
                                        }
                                    }
                                    Some(tr)
                                }
                                Err(err) => {
                                    warn!("Failed to record attempt on profile: {err}");
                                    None
                                }
                            }
                        } else {
                            None
                        };

                        if matches!(transition, Some(DifficultyTransition::Promoted { .. })) {
                            audio_writer.write(AudioCueMessage(AudioCue::StagePromoted));
                        }

                        loop_state.last_evaluation = Some(evaluation);
                        loop_state.last_transition = transition;
                        eval_writer.write(AnswerEvaluatedMessage {
                            evaluation,
                            transition,
                        });

                        if evaluation.is_correct {
                            audio_writer.write(AudioCueMessage(AudioCue::VictoryMarch));
                            loop_state.phase = GameLoopPhase::Celebrating;
                        } else {
                            audio_writer.write(AudioCueMessage(AudioCue::SadMelody));
                            loop_state.phase = GameLoopPhase::ShowingCorrection;
                        }
                        loop_state.phase_elapsed = 0.0;
                    }
                    Err(err) => {
                        warn!("Ignoring invalid answer submission: {err}");
                    }
                }
            }
        }

        GameLoopPhase::Celebrating => {
            loop_state.phase_elapsed += dt;
            if loop_state.phase_elapsed >= cfg.celebration_seconds {
                loop_state.phase = GameLoopPhase::PanelSlidingOut;
                loop_state.phase_elapsed = 0.0;
            }
        }

        GameLoopPhase::ShowingCorrection => {
            loop_state.phase_elapsed += dt;
            if acknowledged {
                audio_writer.write(AudioCueMessage(AudioCue::ButtonClick));
                loop_state.phase = GameLoopPhase::PanelSlidingOut;
                loop_state.phase_elapsed = 0.0;
            }
        }

        GameLoopPhase::PanelSlidingOut => {
            loop_state.phase_elapsed += dt;
            let u = (loop_state.phase_elapsed / cfg.panel_slide_out_seconds).clamp(0.0, 1.0);
            layout.panel_reveal = 1.0 - smoothstep(u);

            if u >= 1.0 {
                layout.panel_reveal = 0.0;
                // Before every new question: lower the curtain, randomly pick the next world,
                // raise the curtain, and spin the clock!
                if let Some(next_scene) =
                    loop_state.pick_random_scene(&registry.0, &active_scene.current)
                {
                    active_scene.pending = Some(next_scene);
                }
                loop_state.phase = GameLoopPhase::CurtainClosing;
                loop_state.phase_elapsed = 0.0;
                loop_state.spin_trajectory = None;
                audio_writer.write(AudioCueMessage(AudioCue::CurtainWhoosh));
            }
        }
    }
}

fn sync_answer_panel_slide(
    layout: Res<LayoutState>,
    mut panel_q: Query<(&mut Node, &mut Visibility), With<AnswerPanelRoot>>,
) {
    let Ok((mut node, mut vis)) = panel_q.single_mut() else {
        return;
    };
    let panel_pct = layout.panel_width_ratio * 100.0;
    let reveal = layout.panel_reveal.clamp(0.0, 1.0);
    let width = Val::Percent(panel_pct);
    let left = Val::Percent(100.0 - panel_pct * reveal);
    if node.width != width || node.left != left {
        node.width = width;
        node.left = left;
    }
    vis.set_if_neq(if reveal <= 0.002 {
        Visibility::Hidden
    } else {
        Visibility::Visible
    });
}

fn smoothstep(u: f32) -> f32 {
    let t = u.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
