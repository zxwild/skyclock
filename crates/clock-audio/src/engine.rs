use clock_core::{AudioConfig, AudioCue};

use crate::dsp::StereoEffects;
use crate::music::{MusicProfileRegistry, MusicSequencer, SceneMusicProfile};
use crate::sfx::trigger_audio_cue;
use crate::voice::VoicePool;

/// Lock-free commands sent from the Bevy gameplay thread to the real-time audio synthesis thread.
#[derive(Debug, Clone)]
pub enum AudioCommand {
    PlayCue {
        cue: AudioCue,
        spin_intensity: f32,
        is_day_period: bool,
    },
    SetSceneProfile(String),
    RegisterProfile(Box<SceneMusicProfile>),
    SetDaylightFactor(f32),
    /// Signed dawn (+) and dusk (-) blend for arrangements that distinguish them.
    SetTwilight(f32),
    SetVolumes(AudioConfig),
    SetMusicEnabled(bool),
}

/// Complete real-time procedural stereo synthesizer combining polyphonic timbres,
/// background scene sequencer, themed victory marches / sad melodies, SFX, and stereo effects.
pub struct AudioSynthEngine {
    sample_rate: f32,
    dt: f32,
    volumes: AudioConfig,
    music_enabled: bool,
    daylight_factor: f32,
    tick_tock_parity: bool,
    voices: VoicePool,
    sequencer: MusicSequencer,
    registry: MusicProfileRegistry,
    effects: StereoEffects,
}

impl AudioSynthEngine {
    pub fn new(sample_rate: f32, volumes: AudioConfig) -> Self {
        let sr = sample_rate.max(8_000.0);
        Self {
            sample_rate: sr,
            dt: 1.0 / sr,
            volumes,
            music_enabled: true,
            daylight_factor: 0.85,
            tick_tock_parity: false,
            voices: VoicePool::new(),
            sequencer: MusicSequencer::default(),
            registry: MusicProfileRegistry::default(),
            effects: StereoEffects::new(sr),
        }
    }

    pub fn sample_rate(&self) -> f32 {
        self.sample_rate
    }

    pub fn active_profile_id(&self) -> &str {
        self.sequencer.active_profile_id()
    }

    pub fn active_voice_count(&self) -> usize {
        self.voices.active_voice_count()
    }

    pub fn is_jingle_playing(&self) -> bool {
        self.sequencer.is_jingle_playing()
    }

    pub fn music_duck_gain(&self) -> f32 {
        self.sequencer.music_duck_gain()
    }

    pub fn registry(&self) -> &MusicProfileRegistry {
        &self.registry
    }

    /// Processes a single [`AudioCommand`] on the synthesis thread.
    pub fn apply_command(&mut self, cmd: AudioCommand) {
        match cmd {
            AudioCommand::PlayCue {
                cue,
                spin_intensity,
                is_day_period,
            } => {
                trigger_audio_cue(
                    cue,
                    spin_intensity,
                    is_day_period,
                    &mut self.tick_tock_parity,
                    &mut self.voices,
                    &mut self.sequencer,
                    &self.registry,
                );
            }
            AudioCommand::SetSceneProfile(profile_id) => {
                self.sequencer.set_profile(&profile_id);
            }
            AudioCommand::RegisterProfile(profile) => {
                self.registry.register(*profile);
            }
            AudioCommand::SetTwilight(balance) => self.sequencer.set_twilight(balance),
            AudioCommand::SetDaylightFactor(factor) => {
                self.daylight_factor = factor.clamp(0.0, 1.0);
            }
            AudioCommand::SetVolumes(cfg) => {
                self.volumes = cfg;
            }
            AudioCommand::SetMusicEnabled(enabled) => {
                self.music_enabled = enabled;
            }
        }
    }

    /// Synthesizes one stereo sample frame `(left, right)` in `[-1.0, 1.0]`.
    #[inline]
    pub fn render_stereo_frame(&mut self) -> (f32, f32) {
        if self.music_enabled
            || self.sequencer.is_jingle_playing()
            || self.sequencer.has_overlay_jingle()
        {
            self.sequencer.tick(
                self.dt,
                self.daylight_factor,
                self.music_enabled,
                &self.registry,
                &mut self.voices,
            );
        }

        let music_gain = if self.music_enabled {
            self.volumes.music_volume * self.sequencer.music_duck_gain()
        } else {
            0.0
        };
        let sfx_gain = self.volumes.sfx_volume;

        let (ml, mr, sl, sr, rl, rr) =
            self.voices
                .render_buses(self.dt, self.sample_rate, music_gain, sfx_gain);

        let (out_l, out_r) = self.effects.process(
            ml,
            mr,
            sl,
            sr,
            rl,
            rr,
            self.daylight_factor,
            self.sample_rate,
        );

        let master = self.volumes.master_volume.clamp(0.0, 1.0);
        (out_l * master, out_r * master)
    }

    /// Renders an interleaved multi-channel f32 buffer (stereo or mono/surround down/up-mapped).
    pub fn render_interleaved_f32(&mut self, buffer: &mut [f32], channels: usize) {
        let ch = channels.max(1);
        for frame in buffer.chunks_mut(ch) {
            let (l, r) = self.render_stereo_frame();
            if ch == 1 {
                frame[0] = (l + r) * 0.5;
            } else {
                frame[0] = l;
                frame[1] = r;
                for extra in frame.iter_mut().skip(2) {
                    *extra = 0.0;
                }
            }
        }
    }
}
