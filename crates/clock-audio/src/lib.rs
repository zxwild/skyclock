//! Independent real-time procedural audio synthesizer crate for the analog clock game.
//!
//! Zero external audio files: all UI effects, clock escapement ticking, spinning ratchets,
//! curtain whooshes, themed scene background music, victory marches, and sad melodies are
//! synthesized in real time with polyphonic timbres, ADSR envelopes, filters, stereo delay,
//! and Schroeder reverb.

pub mod backend;
pub mod dsp;
pub mod engine;
pub mod music;
pub mod sfx;
pub mod voice;

use bevy::prelude::*;
use clock_core::{AudioCue, DayPeriod, GameLoopPhase};
use clock_engine::game_loop::GameLoopState;
use clock_engine::resources::{
    ActiveDifficulty, AudioCueMessage, GameClockState, GameConfigResource,
};
use clock_engine::scene_plugin::{ActiveScene, SceneRegistryResource};

use crate::backend::AudioOutputBackend;
use crate::engine::AudioCommand;
use crate::music::SceneMusicProfile;

/// Bevy resource holding the live procedural audio backend handle.
#[derive(Resource)]
pub struct ProceduralAudioResource {
    pub backend: AudioOutputBackend,
    last_profile_id: String,
    last_daylight_sent: f32,
    last_twilight_sent: f32,
    ambient_tick_timer: f32,
}

impl ProceduralAudioResource {
    pub fn from_backend(backend: AudioOutputBackend) -> Self {
        Self {
            backend,
            last_profile_id: String::new(),
            last_daylight_sent: -1.0,
            last_twilight_sent: 0.,
            ambient_tick_timer: 0.0,
        }
    }
}

/// Queued custom scene music profiles registered before startup via [`AppClockAudioExt`].
#[derive(Resource, Default)]
struct PendingMusicProfiles(Vec<SceneMusicProfile>);

/// Extension trait allowing independent scene plugins to register custom procedural music
/// profiles without modifying `clock-core` or `clock-audio`.
pub trait AppClockAudioExt {
    fn register_music_profile(&mut self, profile: SceneMusicProfile) -> &mut Self;
}

impl AppClockAudioExt for App {
    fn register_music_profile(&mut self, profile: SceneMusicProfile) -> &mut Self {
        if !self.world().contains_resource::<PendingMusicProfiles>() {
            self.insert_resource(PendingMusicProfiles::default());
        }
        self.world_mut()
            .resource_mut::<PendingMusicProfiles>()
            .0
            .push(profile);
        self
    }
}

/// Bevy plugin connecting the real-time procedural synthesizer to gameplay cues, scenes,
/// and diurnal lighting.
#[derive(Default)]
pub struct ClockAudioPlugin {
    /// Set to `true` in headless automated tests to skip opening OS audio hardware.
    pub headless: bool,
}

impl Plugin for ClockAudioPlugin {
    fn build(&self, app: &mut App) {
        let headless = self.headless;
        app.init_resource::<PendingMusicProfiles>()
            .add_systems(
                Startup,
                move |commands: Commands,
                      config: Res<GameConfigResource>,
                      pending: ResMut<PendingMusicProfiles>| {
                    init_audio_backend(commands, config, pending, headless);
                },
            )
            .add_systems(
                PostUpdate,
                (
                    flush_pending_music_profiles,
                    sync_scene_music_and_diurnal_mood,
                    tick_ambient_clock_escapement,
                    forward_audio_cues,
                )
                    .chain(),
            );
    }
}

fn init_audio_backend(
    mut commands: Commands,
    config: Res<GameConfigResource>,
    mut pending: ResMut<PendingMusicProfiles>,
    headless: bool,
) {
    let backend = if headless {
        AudioOutputBackend::headless_silent().0
    } else {
        AudioOutputBackend::start(config.0.audio)
    };

    for profile in pending.0.drain(..) {
        backend.send(AudioCommand::RegisterProfile(Box::new(profile)));
    }
    backend.send(AudioCommand::SetVolumes(config.0.audio));

    commands.insert_resource(ProceduralAudioResource::from_backend(backend));
}

fn flush_pending_music_profiles(
    audio: Res<ProceduralAudioResource>,
    mut pending: ResMut<PendingMusicProfiles>,
) {
    for profile in pending.0.drain(..) {
        audio
            .backend
            .send(AudioCommand::RegisterProfile(Box::new(profile)));
    }
}

fn sync_scene_music_and_diurnal_mood(
    active_scene: Res<ActiveScene>,
    registry: Res<SceneRegistryResource>,
    clock: Res<GameClockState>,
    mut audio: ResMut<ProceduralAudioResource>,
) {
    let profile_id = registry
        .0
        .get(&active_scene.current)
        .map(|m| m.music_profile_id.as_str())
        .unwrap_or("default");

    if audio.last_profile_id != profile_id {
        audio.last_profile_id = profile_id.to_string();
        audio
            .backend
            .send(AudioCommand::SetSceneProfile(profile_id.to_string()));
    }

    let weights = clock.diurnal.weights;
    let twilight = weights.morning - weights.evening;
    if (twilight - audio.last_twilight_sent).abs() >= 0.02 {
        audio.last_twilight_sent = twilight;
        audio.backend.send(AudioCommand::SetTwilight(twilight));
    }
    let daylight = clock.diurnal.daylight_factor;
    if (daylight - audio.last_daylight_sent).abs() >= 0.02 {
        audio.last_daylight_sent = daylight;
        audio
            .backend
            .send(AudioCommand::SetDaylightFactor(daylight));
    }
}

/// Emits a soft rhythmic 1 Hz mechanical clock tick while the child contemplates the clock
/// when the second hand is active on higher stages.
fn tick_ambient_clock_escapement(
    time: Res<Time>,
    loop_state: Res<GameLoopState>,
    difficulty: Res<ActiveDifficulty>,
    mut audio: ResMut<ProceduralAudioResource>,
) {
    if loop_state.phase == GameLoopPhase::AwaitingAnswer && difficulty.stage.show_second_hand {
        audio.ambient_tick_timer += time.delta_secs();
        if audio.ambient_tick_timer >= 1.0 {
            audio.ambient_tick_timer -= 1.0;
            audio.backend.send(AudioCommand::PlayCue {
                cue: AudioCue::ClockTick,
                spin_intensity: 0.0,
                is_day_period: true,
            });
        }
    } else {
        audio.ambient_tick_timer = 0.0;
    }
}

fn forward_audio_cues(
    mut cues: MessageReader<AudioCueMessage>,
    clock: Res<GameClockState>,
    config: Res<GameConfigResource>,
    audio: Res<ProceduralAudioResource>,
) {
    let is_day = clock.current.day_period(&config.0.day_periods) == DayPeriod::Day;
    let spin_intensity = clock.spin_speed_intensity;

    for ev in cues.read() {
        audio.backend.send(AudioCommand::PlayCue {
            cue: ev.0,
            spin_intensity,
            is_day_period: is_day,
        });
    }
}
