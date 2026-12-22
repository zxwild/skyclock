use clock_core::AudioCue;

use crate::dsp::{AdsrSpec, midi_to_hz};
use crate::music::{MusicProfileRegistry, MusicSequencer, ScheduledNote};
use crate::voice::{AudioBus, NoteTrigger, Timbre, VoicePool};

/// Triggers high-quality procedural sound effects and melodies for each [`AudioCue`].
pub fn trigger_audio_cue(
    cue: AudioCue,
    spin_intensity: f32,
    is_day_period: bool,
    tick_tock_parity: &mut bool,
    voices: &mut VoicePool,
    sequencer: &mut MusicSequencer,
    registry: &MusicProfileRegistry,
) {
    match cue {
        AudioCue::ClockTick => {
            // Authentic alternating wooden clock escapement "tick" / "tock".
            let high_tick = *tick_tock_parity;
            *tick_tock_parity = !*tick_tock_parity;
            let freq = if high_tick { 1480.0 } else { 1140.0 };
            voices.trigger(NoteTrigger {
                timbre: Timbre::WoodTick,
                freq_hz: freq,
                pitch_end_hz: Some(freq * 0.82),
                velocity: 0.42,
                duration_sec: 0.045,
                pan: if high_tick { -0.08 } else { 0.08 },
                reverb_send: 0.14,
                bus: AudioBus::Sfx,
                custom_adsr: None,
            });
        }

        AudioCue::SpinTick => {
            // Pitched mechanical watchwork ratchet + bright bell glint scaling with spin speed.
            let intensity = spin_intensity.clamp(0.0, 1.0);
            let tick_hz = 880.0 + 960.0 * intensity;
            voices.trigger(NoteTrigger {
                timbre: Timbre::WoodTick,
                freq_hz: tick_hz,
                pitch_end_hz: Some(tick_hz * 0.85),
                velocity: 0.24 + 0.20 * intensity,
                duration_sec: 0.032,
                pan: (intensity - 0.5) * 0.4,
                reverb_send: 0.18,
                bus: AudioBus::Sfx,
                custom_adsr: None,
            });
            if intensity > 0.25 {
                let sparkle_midi = 72.0 + (intensity * 12.0).round();
                voices.trigger(NoteTrigger {
                    timbre: Timbre::MusicBoxBell,
                    freq_hz: midi_to_hz(sparkle_midi),
                    pitch_end_hz: None,
                    velocity: 0.12 * intensity,
                    duration_sec: 0.14,
                    pan: (0.5 - intensity) * 0.5,
                    reverb_send: 0.42,
                    bus: AudioBus::Sfx,
                    custom_adsr: None,
                });
            }
        }

        AudioCue::RollerStep => {
            // Crisp, warm tactile marimba-wood notch click for roller +, -, scroll, or drag snap.
            voices.trigger(NoteTrigger {
                timbre: Timbre::Marimba,
                freq_hz: midi_to_hz(79.0), // G5
                pitch_end_hz: Some(midi_to_hz(81.0)),
                velocity: 0.34,
                duration_sec: 0.065,
                pan: 0.18,
                reverb_send: 0.14,
                bus: AudioBus::Sfx,
                custom_adsr: Some(AdsrSpec {
                    attack_sec: 0.002,
                    decay_sec: 0.048,
                    sustain_level: 0.0,
                    release_sec: 0.035,
                }),
            });
        }

        AudioCue::PeriodToggle => {
            // Bright ascending solar chime for Day; soft descending lunar bell for Night.
            let (m1, m2) = if is_day_period {
                (72.0, 79.0)
            } else {
                (76.0, 69.0)
            };
            voices.trigger(NoteTrigger {
                timbre: Timbre::MusicBoxBell,
                freq_hz: midi_to_hz(m1),
                pitch_end_hz: Some(midi_to_hz(m2)),
                velocity: 0.38,
                duration_sec: 0.24,
                pan: if is_day_period { -0.15 } else { 0.15 },
                reverb_send: 0.42,
                bus: AudioBus::Sfx,
                custom_adsr: None,
            });
        }

        AudioCue::ButtonClick => {
            voices.trigger(NoteTrigger {
                timbre: Timbre::Marimba,
                freq_hz: midi_to_hz(74.0),
                pitch_end_hz: Some(midi_to_hz(76.0)),
                velocity: 0.36,
                duration_sec: 0.08,
                pan: 0.0,
                reverb_send: 0.16,
                bus: AudioBus::Sfx,
                custom_adsr: None,
            });
        }

        AudioCue::CurtainWhoosh => {
            // Dual stereo swept velvet fabric whoosh.
            voices.trigger(NoteTrigger {
                timbre: Timbre::NoiseBrush,
                freq_hz: 320.0,
                pitch_end_hz: Some(1280.0),
                velocity: 0.38,
                duration_sec: 0.46,
                pan: -0.35,
                reverb_send: 0.38,
                bus: AudioBus::Sfx,
                custom_adsr: Some(AdsrSpec {
                    attack_sec: 0.12,
                    decay_sec: 0.18,
                    sustain_level: 0.30,
                    release_sec: 0.24,
                }),
            });
            voices.trigger(NoteTrigger {
                timbre: Timbre::NoiseBrush,
                freq_hz: 960.0,
                pitch_end_hz: Some(260.0),
                velocity: 0.32,
                duration_sec: 0.48,
                pan: 0.35,
                reverb_send: 0.38,
                bus: AudioBus::Sfx,
                custom_adsr: Some(AdsrSpec {
                    attack_sec: 0.10,
                    decay_sec: 0.20,
                    sustain_level: 0.25,
                    release_sec: 0.26,
                }),
            });
        }

        AudioCue::VictoryMarch => {
            sequencer.play_victory_march(registry);
        }

        AudioCue::SadMelody => {
            sequencer.play_sad_melody(registry);
        }

        AudioCue::StagePromoted => {
            // Sparkling ascending celesta arpeggio celebrating adaptive level-up!
            let sparkle = vec![
                ScheduledNote::new(0.00, 0.25, 72.0, 0.44, Timbre::Celesta, -0.30, 0.55),
                ScheduledNote::new(0.10, 0.28, 76.0, 0.46, Timbre::Celesta, -0.10, 0.55),
                ScheduledNote::new(0.20, 0.30, 79.0, 0.48, Timbre::Celesta, 0.10, 0.58),
                ScheduledNote::new(0.30, 0.65, 84.0, 0.54, Timbre::Celesta, 0.30, 0.65),
            ];
            sequencer.start_overlay_jingle(sparkle);
        }
    }
}
