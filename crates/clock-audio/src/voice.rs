use std::f32::consts::TAU;

use crate::dsp::{
    AdsrSpec, Envelope, FastNoise, StateVariableFilter, equal_power_pan, soft_triangle,
    warm_additive_saw,
};

pub const MAX_POLYPHONY: usize = 64;

/// Mixing bus for independent volume scaling and music ducking during fanfare/melodies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioBus {
    Music,
    Sfx,
    Jingle,
}

/// Rich procedural instrument & percussive timbres synthesized without any audio samples.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Timbre {
    /// A wooden alphorn with a soft lip onset and a slowly opening bell.
    Alphorn,
    /// A plucked nylon string, with a faster decay on its upper partials.
    MountainGuitar,
    /// Distant, slightly inharmonic pasture bell.
    Cowbell,
    /// Warm wooden marimba (fundamental + 4th harmonic wooden strike transient).
    Marimba,
    /// Round, nearly sinusoidal vessel flute with a gentle breath attack.
    Ocarina,
    /// Two coupled wooden tongues of a slit drum.
    SlitDrum,
    /// Short, high-passed seed rattle.
    Shaker,
    /// Low, rolling noise of falling water.
    Waterfall,
    /// Sparkling harmonic music-box bell with gentle shimmer.
    MusicBoxBell,
    /// Warm Middle-Eastern oud / plucked acoustic string for the Desert scene.
    OudPluck,
    /// Warm expressive wooden flute / ney with gentle singing vibrato (zero noise hiss).
    DesertFlute,
    /// Sparkling Middle-Eastern qanun / plucked zither with double-course shimmer.
    Qanun,
    /// Delicate metallic eastern riq tambourine / finger-cymbal shimmer.
    RiqJingle,
    /// Warm Renaissance lute / harp pluck for the Medieval Castle scene.
    LutePluck,
    /// Bright noble brass horn / fanfare trumpet for heroic castle themes & victory marches.
    CastleBrass,
    /// Lush detuned warm pad for background harmonic cushions.
    WarmPad,
    /// Round acoustic pizzicato / upright bass.
    SoftBass,
    /// Crisp wooden clock escapement tick-tock & roller click.
    WoodTick,
    /// Pitched frame-drum / darbuka / marching drum membrane with pitch-drop envelope.
    FrameDrum,
    /// Filtered stereo noise brush for curtain whoosh, steam puffs & rustling leaves.
    NoiseBrush,
    /// Sweet crystalline fairytale celesta (pure harmonic chime for Fairy Forest & Aquarium).
    Celesta,
    /// Luminous Celtic fairytale harp with warm finger-plucked fundamental and airy harmonic bloom.
    HarpPluck,
    /// Warm silky vibraphone bar with soft felt-mallet strike and gentle motor tremolo.
    Vibraphone,
    /// Warm expressive accordion reed timbre for Sky Harbor waltzes.
    Accordion,
    /// Crisp plucked Japanese koto string for Japanese Garden pentatonic melodies.
    Koto,
    /// End-blown bamboo flute with a bending attack and delayed vibrato.
    Shakuhachi,
    /// Lightly muted banjo for the Cozy Farm responses.
    Banjo,
    /// Fingerpicked acoustic guitar with softly rounded nylon strings.
    NylonGuitar,
    /// Single bowed string, with a soft change of bow and delayed vibrato.
    Fiddle,
    /// Bright melodic retro-futuristic analog synth lead for Spaceport.
    SynthLead,
    /// Warm multi-pipe locomotive whistle (supports pitch slides, zero static hiss).
    SteamWhistle,
    /// Deep resonant bronze temple gong for Japanese Garden feedback.
    Gong,
    /// Intimate soft-hammer felt piano for expressive storybook waltz accompaniment & phrasing.
    FeltPiano,
    /// Lush warm chamber string ensemble (violins/cellos) with expressive bow swell & vibrato.
    ChamberStrings,
    /// Sparkling crystalline ice-chime / orchestral glockenspiel with shimmering overtones (zero noise).
    CrystalChime,
}

impl Timbre {
    pub fn default_adsr(self) -> AdsrSpec {
        match self {
            Self::Alphorn => AdsrSpec {
                attack_sec: 0.095,
                decay_sec: 0.2,
                sustain_level: 0.82,
                release_sec: 0.36,
            },
            Self::MountainGuitar => AdsrSpec {
                attack_sec: 0.005,
                decay_sec: 0.39,
                sustain_level: 0.12,
                release_sec: 0.22,
            },
            Self::Cowbell => AdsrSpec {
                attack_sec: 0.004,
                decay_sec: 0.28,
                sustain_level: 0.065,
                release_sec: 0.29,
            },
            Self::Marimba => AdsrSpec {
                attack_sec: 0.003,
                decay_sec: 0.22,
                sustain_level: 0.04,
                release_sec: 0.16,
            },
            Self::Ocarina => AdsrSpec {
                attack_sec: 0.036,
                decay_sec: 0.12,
                sustain_level: 0.76,
                release_sec: 0.19,
            },
            Self::SlitDrum => AdsrSpec {
                attack_sec: 0.002,
                decay_sec: 0.16,
                sustain_level: 0.03,
                release_sec: 0.09,
            },
            Self::Shaker => AdsrSpec {
                attack_sec: 0.009,
                decay_sec: 0.061,
                sustain_level: 0.0,
                release_sec: 0.032,
            },
            Self::Waterfall => AdsrSpec {
                attack_sec: 0.23,
                decay_sec: 0.12,
                sustain_level: 0.97,
                release_sec: 0.65,
            },
            Self::MusicBoxBell => AdsrSpec {
                attack_sec: 0.004,
                decay_sec: 0.42,
                sustain_level: 0.08,
                release_sec: 0.50,
            },
            Self::OudPluck => AdsrSpec {
                attack_sec: 0.004,
                decay_sec: 0.36,
                sustain_level: 0.07,
                release_sec: 0.24,
            },
            Self::DesertFlute => AdsrSpec {
                attack_sec: 0.055,
                decay_sec: 0.14,
                sustain_level: 0.72,
                release_sec: 0.24,
            },
            Self::Qanun => AdsrSpec {
                attack_sec: 0.0025,
                decay_sec: 0.46,
                sustain_level: 0.06,
                release_sec: 0.40,
            },
            Self::RiqJingle => AdsrSpec {
                attack_sec: 0.0015,
                decay_sec: 0.075,
                sustain_level: 0.0,
                release_sec: 0.055,
            },
            Self::LutePluck => AdsrSpec {
                attack_sec: 0.005,
                decay_sec: 0.38,
                sustain_level: 0.08,
                release_sec: 0.28,
            },
            Self::CastleBrass => AdsrSpec {
                attack_sec: 0.032,
                decay_sec: 0.12,
                sustain_level: 0.76,
                release_sec: 0.22,
            },
            Self::WarmPad => AdsrSpec {
                attack_sec: 0.28,
                decay_sec: 0.40,
                sustain_level: 0.65,
                release_sec: 0.65,
            },
            Self::SoftBass => AdsrSpec {
                attack_sec: 0.012,
                decay_sec: 0.26,
                sustain_level: 0.35,
                release_sec: 0.18,
            },
            Self::WoodTick => AdsrSpec {
                attack_sec: 0.001,
                decay_sec: 0.028,
                sustain_level: 0.0,
                release_sec: 0.025,
            },
            Self::FrameDrum => AdsrSpec {
                attack_sec: 0.002,
                decay_sec: 0.14,
                sustain_level: 0.0,
                release_sec: 0.10,
            },
            Self::NoiseBrush => AdsrSpec {
                attack_sec: 0.04,
                decay_sec: 0.18,
                sustain_level: 0.25,
                release_sec: 0.22,
            },
            Self::Celesta => AdsrSpec {
                attack_sec: 0.004,
                decay_sec: 0.48,
                sustain_level: 0.10,
                release_sec: 0.60,
            },
            Self::HarpPluck => AdsrSpec {
                attack_sec: 0.0025,
                decay_sec: 0.68,
                sustain_level: 0.05,
                release_sec: 0.56,
            },
            Self::Vibraphone => AdsrSpec {
                attack_sec: 0.004,
                decay_sec: 0.85,
                sustain_level: 0.08,
                release_sec: 0.65,
            },
            Self::Accordion => AdsrSpec {
                attack_sec: 0.038,
                decay_sec: 0.14,
                sustain_level: 0.78,
                release_sec: 0.20,
            },
            Self::Shakuhachi => AdsrSpec {
                attack_sec: 0.058,
                decay_sec: 0.19,
                sustain_level: 0.79,
                release_sec: 0.23,
            },
            Self::Koto => AdsrSpec {
                attack_sec: 0.002,
                decay_sec: 0.58,
                sustain_level: 0.23,
                release_sec: 0.34,
            },
            Self::NylonGuitar => AdsrSpec {
                attack_sec: 0.009,
                decay_sec: 0.68,
                sustain_level: 0.23,
                release_sec: 0.26,
            },
            Self::Fiddle => AdsrSpec {
                attack_sec: 0.048,
                decay_sec: 0.14,
                sustain_level: 0.81,
                release_sec: 0.125,
            },
            Self::Banjo => AdsrSpec {
                attack_sec: 0.006,
                decay_sec: 0.29,
                sustain_level: 0.04,
                release_sec: 0.16,
            },
            Self::SynthLead => AdsrSpec {
                attack_sec: 0.014,
                decay_sec: 0.16,
                sustain_level: 0.68,
                release_sec: 0.22,
            },
            Self::SteamWhistle => AdsrSpec {
                attack_sec: 0.045,
                decay_sec: 0.12,
                sustain_level: 0.80,
                release_sec: 0.28,
            },
            Self::Gong => AdsrSpec {
                attack_sec: 0.018,
                decay_sec: 1.40,
                sustain_level: 0.14,
                release_sec: 1.20,
            },
            Self::FeltPiano => AdsrSpec {
                attack_sec: 0.006,
                decay_sec: 0.92,
                sustain_level: 0.09,
                release_sec: 0.42,
            },
            Self::ChamberStrings => AdsrSpec {
                attack_sec: 0.135,
                decay_sec: 0.24,
                sustain_level: 0.80,
                release_sec: 0.44,
            },
            Self::CrystalChime => AdsrSpec {
                attack_sec: 0.0025,
                decay_sec: 0.56,
                sustain_level: 0.05,
                release_sec: 0.62,
            },
        }
    }
}

/// Parameters required to trigger a single polyphonic voice.
#[derive(Debug, Clone, Copy)]
pub struct NoteTrigger {
    pub timbre: Timbre,
    pub freq_hz: f32,
    /// Optional end frequency for pitch sweeps (drum membrane drop, curtain whoosh, glissando).
    pub pitch_end_hz: Option<f32>,
    pub velocity: f32,
    pub duration_sec: f32,
    pub pan: f32,
    pub reverb_send: f32,
    pub bus: AudioBus,
    pub custom_adsr: Option<AdsrSpec>,
}

#[derive(Debug, Clone)]
struct Voice {
    active: bool,
    timbre: Timbre,
    bus: AudioBus,
    start_freq_hz: f32,
    end_freq_hz: f32,
    velocity: f32,
    duration_sec: f32,
    age_sec: f32,
    pan_l: f32,
    pan_r: f32,
    reverb_send: f32,
    phase: f32,
    phase2: f32,
    mod_phase: f32,
    envelope: Envelope,
    filter: StateVariableFilter,
}

impl Voice {
    fn inactive() -> Self {
        Self {
            active: false,
            timbre: Timbre::Marimba,
            bus: AudioBus::Sfx,
            start_freq_hz: 440.0,
            end_freq_hz: 440.0,
            velocity: 0.0,
            duration_sec: 0.1,
            age_sec: 0.0,
            pan_l: 0.707,
            pan_r: 0.707,
            reverb_send: 0.0,
            phase: 0.0,
            phase2: 0.0,
            mod_phase: 0.0,
            envelope: Envelope::new(Timbre::Marimba.default_adsr(), 0.1),
            filter: StateVariableFilter::default(),
        }
    }

    fn trigger(&mut self, trig: NoteTrigger) {
        let (pan_l, pan_r) = equal_power_pan(trig.pan);
        self.active = true;
        self.timbre = trig.timbre;
        self.bus = trig.bus;
        self.start_freq_hz = trig.freq_hz.max(20.0);
        self.end_freq_hz = trig.pitch_end_hz.unwrap_or(trig.freq_hz).max(20.0);
        self.velocity = trig.velocity.clamp(0.0, 1.5);
        self.duration_sec = trig.duration_sec.max(0.01);
        self.age_sec = 0.0;
        self.pan_l = pan_l;
        self.pan_r = pan_r;
        self.reverb_send = trig.reverb_send.clamp(0.0, 1.0);
        self.phase = 0.0;
        self.phase2 = 0.0;
        self.mod_phase = 0.0;
        self.envelope = Envelope::new(
            trig.custom_adsr
                .unwrap_or_else(|| trig.timbre.default_adsr()),
            trig.duration_sec,
        );
        self.filter = StateVariableFilter::default();
    }

    #[inline]
    fn render_sample(&mut self, dt: f32, sample_rate: f32, noise: &mut FastNoise) -> f32 {
        if !self.active {
            return 0.0;
        }
        let env = self.envelope.tick(dt);
        if self.envelope.is_finished() {
            self.active = false;
            return 0.0;
        }

        self.age_sec += dt;
        let t_norm = (self.age_sec / self.duration_sec).clamp(0.0, 1.0);
        let freq = self.start_freq_hz + (self.end_freq_hz - self.start_freq_hz) * t_norm;

        let raw = match self.timbre {
            Timbre::Alphorn => {
                let breath = (self.age_sec * 6.).min(1.);
                let bend = 1. - 0.018 * (1. - breath).powi(2);
                self.phase = (self.phase + TAU * freq * dt * bend).rem_euclid(TAU);
                let (s, c) = self.phase.sin_cos();
                let second = 2. * s * c;
                0.66 * s
                    + breath
                        * (0.29 * second
                            + 0.16 * (2. * second * c - s)
                            + 0.046 * second * (4. * c * c - 2.))
            }
            Timbre::MountainGuitar => {
                self.phase = (self.phase + TAU * freq * dt).rem_euclid(TAU);
                let (s, c) = self.phase.sin_cos();
                let bright = (1. - self.age_sec * 3.).max(0.);
                0.77 * s
                    + 0.25 * s * c
                    + bright * (0.16 * (4. * c * c - 1.) * s + 0.065 * (5. * self.phase).sin())
            }
            Timbre::Cowbell => {
                self.phase = (self.phase + TAU * freq * dt).rem_euclid(TAU);
                self.phase2 = (self.phase2 + TAU * freq * 1.487 * dt).rem_euclid(TAU);
                0.52 * self.phase.sin()
                    + 0.31 * self.phase2.sin()
                    + 0.13 * (3. * self.phase).sin() * (1. - self.age_sec * 18.).max(0.)
            }
            Timbre::Marimba => {
                self.phase = (self.phase + freq * dt * TAU).rem_euclid(TAU);
                self.mod_phase = (self.mod_phase + freq * 4.0 * dt * TAU).rem_euclid(TAU);
                let strike = (-self.age_sec * 42.0).exp();
                let body = self.phase.sin() + 0.24 * strike * self.mod_phase.sin();
                body * 0.85
            }
            Timbre::Ocarina => {
                let bend = 1.0 - 0.012 * (1.0 - self.age_sec * 18.0).max(0.0);
                let vibrato = 0.003 * (self.age_sec * 4.7 * TAU).sin();
                self.phase = (self.phase + freq * (bend + vibrato) * dt * TAU).rem_euclid(TAU);
                0.84 * self.phase.sin()
                    + 0.07 * (2.0 * self.phase).sin()
                    + 0.04 * (3.0 * self.phase).sin()
            }
            Timbre::SlitDrum => {
                self.phase = (self.phase + freq * dt * TAU).rem_euclid(TAU);
                self.phase2 = (self.phase2 + freq * 2.69 * dt * TAU).rem_euclid(TAU);
                let strike = (1.0 - self.age_sec * 14.0).max(0.0);
                0.78 * self.phase.sin()
                    + strike * (0.38 * self.phase2.sin() + 0.085 * noise.next_sample())
            }
            Timbre::Shaker => {
                let (_, band, high) =
                    self.filter
                        .process(noise.next_sample(), freq, 0.24, sample_rate);
                0.52 * band + 0.36 * high
            }
            Timbre::Waterfall => {
                let (low, band, _) =
                    self.filter
                        .process(noise.next_sample(), freq, 0.09, sample_rate);
                0.86 * low + 0.28 * band
            }
            Timbre::MusicBoxBell => {
                // Pure harmonic music-box chime (integer overtones so chords stay sweet & consonant).
                let chime = (-self.age_sec * 8.5).exp();
                self.phase = (self.phase + freq * dt * TAU).rem_euclid(TAU);
                self.phase2 = (self.phase2 + (freq * 1.0015) * dt * TAU).rem_euclid(TAU);
                0.68 * self.phase.sin()
                    + 0.22 * self.phase2.sin()
                    + 0.18 * chime * (2.0 * self.phase).sin()
                    + 0.08 * chime * (3.0 * self.phase).sin()
            }
            Timbre::OudPluck => {
                // Warm double-course Middle-Eastern oud with hollow wooden body resonance.
                self.phase = (self.phase + freq * dt * TAU).rem_euclid(TAU);
                self.phase2 = (self.phase2 + (freq * 1.0018) * dt * TAU).rem_euclid(TAU);
                let bright = (-self.age_sec * 6.0).exp();
                let body = 0.24 * self.phase.sin();
                let exc =
                    0.56 * warm_additive_saw(self.phase) + 0.34 * soft_triangle(self.phase2) + body;
                let cutoff = 680.0 + 3900.0 * bright;
                let (lp, _, _) = self.filter.process(exc, cutoff, 0.20, sample_rate);
                lp * 1.05
            }
            Timbre::DesertFlute => {
                // Pure, warm expressive wooden flute / ney without white-noise hiss:
                // subtle onset pitch bloom, singing 5.0 Hz pitch + amplitude vibrato,
                // gentle 2nd/3rd-harmonic embouchure attack bloom, and silky low-pass smoothing.
                let vib_fade = (self.age_sec * 3.2).min(1.0);
                let vib_lfo = (self.age_sec * 5.0 * TAU).sin();
                let onset_bend = 1.0 - 0.004 * (-self.age_sec * 28.0).exp();
                let f_vib = freq * onset_bend * (1.0 + 0.0065 * vib_lfo * vib_fade);
                self.phase = (self.phase + f_vib * dt * TAU).rem_euclid(TAU);

                let chiff = (-self.age_sec * 24.0).exp();
                let amp_vib = 1.0 + 0.035 * vib_lfo * vib_fade;
                let tone = (0.76 * self.phase.sin()
                    + (0.20 + 0.10 * chiff) * (2.0 * self.phase).sin()
                    + (0.045 + 0.035 * chiff) * (3.0 * self.phase).sin())
                    * amp_vib;

                let cutoff = (f_vib * 3.6).clamp(900.0, 4200.0);
                let (lp, _, _) = self.filter.process(tone, cutoff, 0.08, sample_rate);
                lp * 1.02
            }
            Timbre::Qanun => {
                // Sparkling Middle-Eastern qanun zither: bright double-course pluck & silky overtones.
                self.phase = (self.phase + freq * dt * TAU).rem_euclid(TAU);
                self.phase2 = (self.phase2 + (freq * 1.0024) * dt * TAU).rem_euclid(TAU);
                let bright = (-self.age_sec * 7.2).exp();
                let shimmer = (-self.age_sec * 11.5).exp();
                let strings = 0.46 * warm_additive_saw(self.phase)
                    + 0.34 * warm_additive_saw(self.phase2)
                    + 0.24 * shimmer * (2.0 * self.phase).sin()
                    + 0.12 * shimmer * (3.0 * self.phase2).sin();
                let cutoff = 820.0 + 4800.0 * bright;
                let (lp, _, _) = self.filter.process(strings, cutoff, 0.22, sample_rate);
                lp * 1.04
            }
            Timbre::RiqJingle => {
                // Delicate eastern riq tambourine / brass finger-cymbal shimmer.
                let base_f = freq.clamp(1200.0, 6200.0);
                self.phase = (self.phase + base_f * dt * TAU).rem_euclid(TAU);
                self.phase2 = (self.phase2 + base_f * 1.37 * dt * TAU).rem_euclid(TAU);
                self.mod_phase = (self.mod_phase + base_f * 1.79 * dt * TAU).rem_euclid(TAU);
                let ring = (-self.age_sec * 24.0).exp();
                let zills = (0.42 * self.phase.sin()
                    + 0.32 * self.phase2.sin()
                    + 0.26 * self.mod_phase.sin())
                    * ring;
                let (_, bp_shimmer, _) = self.filter.process(
                    noise.next_sample(),
                    (base_f * 1.6).min(11_000.0),
                    0.45,
                    sample_rate,
                );
                (zills * 0.65 + bp_shimmer * 0.55 * (-self.age_sec * 34.0).exp()) * 0.95
            }
            Timbre::LutePluck => {
                // Warm medieval harp/lute string with soft resonant body.
                self.phase = (self.phase + freq * dt * TAU).rem_euclid(TAU);
                let bright = (-self.age_sec * 5.0).exp();
                let raw_str =
                    0.60 * soft_triangle(self.phase) + 0.40 * warm_additive_saw(self.phase);
                let (lp, _, _) =
                    self.filter
                        .process(raw_str, 550.0 + 3200.0 * bright, 0.12, sample_rate);
                lp * 1.1
            }
            Timbre::CastleBrass => {
                // Heroic warm brass swell (filter opens on attack for authentic brass bite).
                self.phase = (self.phase + freq * dt * TAU).rem_euclid(TAU);
                self.phase2 = (self.phase2 + (freq * 1.004) * dt * TAU).rem_euclid(TAU);
                let swell = (self.age_sec / 0.065).clamp(0.0, 1.0);
                let osc =
                    0.55 * warm_additive_saw(self.phase) + 0.45 * warm_additive_saw(self.phase2);
                let cutoff = 650.0 + 2600.0 * swell * env;
                let (lp, _, _) = self.filter.process(osc, cutoff, 0.22, sample_rate);
                lp * 0.95
            }
            Timbre::WarmPad => {
                self.phase = (self.phase + freq * dt * TAU).rem_euclid(TAU);
                self.phase2 = (self.phase2 + (freq * 0.996) * dt * TAU).rem_euclid(TAU);
                let osc = 0.50 * soft_triangle(self.phase) + 0.50 * warm_additive_saw(self.phase2);
                let (lp, _, _) = self.filter.process(osc, 1250.0, 0.10, sample_rate);
                lp * 0.72
            }
            Timbre::SoftBass => {
                self.phase = (self.phase + freq * dt * TAU).rem_euclid(TAU);
                let osc = 0.72 * self.phase.sin() + 0.28 * soft_triangle(self.phase);
                let (lp, _, _) = self.filter.process(osc, 460.0, 0.10, sample_rate);
                lp * 1.15
            }
            Timbre::WoodTick => {
                // Short resonant wooden cavity impulse + filtered click.
                self.phase = (self.phase + freq * dt * TAU).rem_euclid(TAU);
                let snap = noise.next_sample() * (-self.age_sec * 140.0).exp();
                let wood = self.phase.sin() * (-self.age_sec * 65.0).exp();
                let (_, bp, _) = self
                    .filter
                    .process(snap + wood * 0.9, freq, 0.55, sample_rate);
                (bp * 1.4 + wood * 0.55).clamp(-1.0, 1.0)
            }
            Timbre::FrameDrum => {
                // Pitch-dropping drum head membrane + brief fingertip slap transient.
                let drop_freq = self.end_freq_hz
                    + (self.start_freq_hz - self.end_freq_hz) * (-self.age_sec * 28.0).exp();
                self.phase = (self.phase + drop_freq * dt * TAU).rem_euclid(TAU);
                let slap = noise.next_sample() * (-self.age_sec * 95.0).exp() * 0.35;
                let (lp_slap, _, _) = self.filter.process(slap, 1800.0, 0.15, sample_rate);
                self.phase.sin() * 0.95 + lp_slap
            }
            Timbre::NoiseBrush => {
                // Swept bandpass noise for curtain whoosh, steam puffs, or rustling leaves.
                let n = noise.next_sample();
                let (_, bp, _) = self.filter.process(n, freq, 0.42, sample_rate);
                bp * 1.15
            }
            Timbre::Celesta => {
                // Sweet fairytale celesta: warm fundamental + glistening octave/4th hammer bell.
                let hammer = (-self.age_sec * 18.0).exp();
                self.phase = (self.phase + freq * dt * TAU).rem_euclid(TAU);
                self.mod_phase = (self.mod_phase + freq * 4.0 * dt * TAU).rem_euclid(TAU);
                let tone = 0.74 * self.phase.sin()
                    + 0.18 * (2.0 * self.phase).sin()
                    + 0.16 * hammer * self.mod_phase.sin();
                tone * 0.92
            }
            Timbre::HarpPluck => {
                // Luminous Celtic fairytale harp: warm nylon-gut fundamental, gentle 2nd/3rd
                // harmonic bloom on finger release, and resonant wooden soundboard warmth.
                self.phase = (self.phase + freq * dt * TAU).rem_euclid(TAU);
                self.phase2 = (self.phase2 + (freq * 1.0014) * dt * TAU).rem_euclid(TAU);
                let pluck_bright = (-self.age_sec * 5.2).exp();
                let finger_air = (-self.age_sec * 22.0).exp();
                let string = 0.56 * self.phase.sin()
                    + 0.24 * soft_triangle(self.phase2)
                    + 0.18 * pluck_bright * (2.0 * self.phase).sin()
                    + 0.08 * finger_air * (3.0 * self.phase).sin();
                let cutoff = 720.0 + 3600.0 * pluck_bright;
                let (lp, _, _) = self.filter.process(string, cutoff, 0.16, sample_rate);
                lp * 1.08
            }
            Timbre::Vibraphone => {
                // Warm silky vibraphone bar: soft felt-mallet strike, fast-decaying 4th overtone,
                // and classic gentle motor tremolo for dreamy underwater melodies.
                self.phase = (self.phase + freq * dt * TAU).rem_euclid(TAU);
                self.mod_phase = (self.mod_phase + freq * 4.0 * dt * TAU).rem_euclid(TAU);
                let mallet = (-self.age_sec * 16.0).exp();
                let tremolo = 0.84 + 0.16 * (self.age_sec * 4.6 * TAU).sin();
                let bar = 0.78 * self.phase.sin()
                    + 0.14 * (2.0 * self.phase).sin() * (-self.age_sec * 3.8).exp()
                    + 0.18 * mallet * self.mod_phase.sin();
                let (lp, _, _) = self
                    .filter
                    .process(bar * tremolo, 2400.0, 0.14, sample_rate);
                lp * 1.06
            }
            Timbre::Accordion => {
                // Expressive Parisian musette accordion: slightly detuned dual reeds, gentle
                // delayed bellows vibrato, and subtle warm filter bloom on onset (zero noise).
                let vib_fade = (self.age_sec * 3.0).min(1.0);
                let vib = 1.0 + 0.0042 * vib_fade * (self.age_sec * 4.8 * TAU).sin();
                let f = freq * vib;
                self.phase = (self.phase + f * dt * TAU).rem_euclid(TAU);
                self.phase2 = (self.phase2 + (f * 1.0036) * dt * TAU).rem_euclid(TAU);
                let reed = 0.50 * warm_additive_saw(self.phase)
                    + 0.42 * warm_additive_saw(self.phase2)
                    + 0.14 * self.phase.sin();
                let bellows = 0.72 + 0.28 * (self.age_sec / 0.11).min(1.0);
                let cutoff = (1200.0 + 750.0 * bellows).clamp(900.0, 2200.0);
                let (lp, _, _) = self.filter.process(reed, cutoff, 0.18, sample_rate);
                lp * 0.84
            }
            Timbre::Shakuhachi => {
                // Rise into pitch, then let a slow yuri develop only on held notes.
                let onset = (-self.age_sec * 19.).exp();
                let swell = ((self.age_sec - 0.14) * 2.9).clamp(0., 1.);
                let yuri = (TAU * self.age_sec * (4.1 + 0.45 * swell)).sin() * swell;
                let pitch = freq * (1. - 0.022 * onset + 0.006 * yuri);
                self.phase = (self.phase + pitch * dt * TAU).rem_euclid(TAU);
                let (s, c) = self.phase.sin_cos();
                let second = 2. * s * c;
                let third = 2. * second * c - s;
                let edge = 0.115 + 0.32 * onset + 0.055 * yuri;
                (0.71 * s
                    + edge * second
                    + 0.094 * third
                    + (0.04 + onset * 0.12) * (2. * third * c - second))
                    * (1. + 0.064 * yuri)
            }
            Timbre::Koto => {
                // A hard plectrum excites the upper partials first. The slightly
                // stretched third partial and the open string ring on together.
                let pick = (-self.age_sec * 38.).exp();
                let ring = (-self.age_sec * 6.).exp();
                // Press the string behind the bridge briefly on sustained notes.
                let press = (1. - ((self.age_sec - 0.38) * 4.).abs()).max(0.)
                    * ((self.duration_sec - 0.5) * 4.).clamp(0., 1.);
                let step = TAU * freq * dt * (1. + 0.011 * pick + 0.012 * press);
                self.phase = (self.phase + step).rem_euclid(TAU);
                self.phase2 = (self.phase2 + 3.006 * step).rem_euclid(TAU);
                let (s, c) = self.phase.sin_cos();
                let second = 2. * s * c;
                let third = 2. * second * c - s;
                let fourth = 2. * third * c - second;
                let fifth = 2. * fourth * c - third;
                let sixth = 2. * fifth * c - fourth;
                let seventh = 2. * sixth * c - fifth;
                let eighth = 2. * seventh * c - sixth;
                0.48 * s
                    + (0.115 + 0.23 * ring) * second
                    + (0.066 + 0.165 * ring) * self.phase2.sin()
                    + ring * (0.15 * fourth + 0.102 * fifth + 0.07 * sixth)
                    + pick * (0.13 * seventh + 0.136 * eighth + 0.1 * (2. * eighth * c - seventh))
            }
            Timbre::NylonGuitar => {
                // Flesh of the fingertip, with a slightly stretched second partial.
                // The upper strings lose their bright attack before the body stops ringing.
                let touch = (-24. * self.age_sec).exp();
                let ring = (-3.8 * self.age_sec).exp();
                let step = TAU * freq * dt * (1. + 0.003 * touch);
                self.phase = (self.phase + step).rem_euclid(TAU);
                self.phase2 = (self.phase2 + 2.002 * step).rem_euclid(TAU);
                let (s, c) = self.phase.sin_cos();
                let second = 2. * s * c;
                let third = 2. * second * c - s;
                let fourth = 2. * third * c - second;
                let fifth = 2. * fourth * c - third;
                let sixth = 2. * fifth * c - fourth;
                let seventh = 2. * sixth * c - fifth;
                let contact = touch * (0.55 + self.velocity);
                (0.56 + 0.09 * ring) * s
                    + (0.135 + 0.15 * ring) * self.phase2.sin()
                    + (0.036 + 0.113 * ring) * third
                    + contact * (0.106 * fourth - 0.073 * fifth - 0.063 * sixth + 0.044 * seventh)
            }
            Timbre::Fiddle => {
                // A single string settling into pitch. The bridge emphasizes the
                // middle partials while the bow gradually loses pressure.
                let age = self.age_sec;
                let vibrato =
                    ((age - 0.18) * 4.).clamp(0., 1.) * (age * TAU * (5.05 + 0.21 * age)).sin();
                let onset = (-28. * age).exp();
                let f = freq * (1. - 0.009 * onset + 0.006 * vibrato);
                self.phase = (self.phase + TAU * f * dt).rem_euclid(TAU);
                let (s, c) = self.phase.sin_cos();
                let second = 2. * s * c;
                let third = 2. * second * c - s;
                let fourth = 2. * third * c - second;
                let fifth = 2. * fourth * c - third;
                let sixth = 2. * fifth * c - fourth;
                let seventh = 2. * sixth * c - fifth;
                let eighth = 2. * seventh * c - sixth;
                let pressure = (1. - 0.22 * t_norm) * (1. + 0.042 * vibrato);
                let bridge =
                    0.17 * fourth + 0.15 * fifth + 0.116 * sixth + 0.096 * seventh + 0.075 * eighth;
                let bow =
                    0.38 * s + 0.335 * second + 0.225 * third + bridge * (pressure + 0.31 * onset);
                let (lp, _, _) =
                    self.filter
                        .process(bow, 2200. + 1120. * pressure * env, 0.14, sample_rate);
                lp * pressure
            }
            Timbre::Banjo => {
                // Short bridge resonance with a cloth mute under the head.
                let snap = (-16. * self.age_sec).exp();
                let step = TAU * freq * dt * (1. + 0.005 * snap);
                self.phase = (self.phase + step).rem_euclid(TAU);
                let (s, c) = self.phase.sin_cos();
                let second = 2. * s * c;
                let third = 2. * second * c - s;
                let fourth = 2. * third * c - second;
                let fifth = 2. * fourth * c - third;
                let sixth = 2. * fifth * c - fourth;
                let seventh = 2. * sixth * c - fifth;
                0.48 * s
                    + (0.3 + 0.09 * snap) * second
                    + (0.135 + 0.125 * snap) * third
                    + snap * (0.136 * fourth + 0.095 * fifth + 0.085 * sixth + 0.06 * seventh)
            }
            Timbre::SynthLead => {
                // Lush melodic analog synth lead with soft detuned chorus & smooth filter bloom.
                self.phase = (self.phase + freq * dt * TAU).rem_euclid(TAU);
                self.phase2 = (self.phase2 + (freq * 1.0032) * dt * TAU).rem_euclid(TAU);
                let osc = 0.48 * warm_additive_saw(self.phase)
                    + 0.32 * soft_triangle(self.phase2)
                    + 0.20 * (0.5 * self.phase).sin();
                let cutoff = 1100.0 + 2200.0 * (-self.age_sec * 3.5).exp();
                let (lp, _, _) = self.filter.process(osc, cutoff, 0.26, sample_rate);
                lp * 0.92
            }
            Timbre::SteamWhistle => {
                // Clean multi-pipe locomotive whistle (fundamental + warm 5th + major-3rd chime,
                // subtle pressure onset bloom & gentle flutter, zero harsh white-noise hiss).
                let onset_bend = 1.0 - 0.012 * (-self.age_sec * 18.0).exp();
                let flutter = 1.0 + 0.003 * (self.age_sec * 6.2 * TAU).sin();
                let f = freq * onset_bend * flutter;
                self.phase = (self.phase + f * dt * TAU).rem_euclid(TAU);
                self.phase2 = (self.phase2 + f * 1.498 * dt * TAU).rem_euclid(TAU);
                self.mod_phase = (self.mod_phase + f * 1.26 * dt * TAU).rem_euclid(TAU);
                let pipes = 0.58 * self.phase.sin()
                    + 0.25 * self.phase2.sin()
                    + 0.15 * self.mod_phase.sin()
                    + 0.10 * (2.0 * self.phase).sin();
                let cutoff = (f * 3.4).clamp(900.0, 3800.0);
                let (lp, _, _) = self.filter.process(pipes, cutoff, 0.10, sample_rate);
                lp * 0.96
            }
            Timbre::Gong => {
                // Deep warm bronze temple gong: resonant low fundamental + shimmering slow swell.
                self.phase = (self.phase + freq * dt * TAU).rem_euclid(TAU);
                self.phase2 = (self.phase2 + freq * 1.502 * dt * TAU).rem_euclid(TAU);
                self.mod_phase = (self.mod_phase + freq * 2.38 * dt * TAU).rem_euclid(TAU);
                let bloom = (self.age_sec * 2.6).min(1.0);
                let shimmer = 0.5 + 0.5 * (self.age_sec * 3.4 * TAU).sin();
                let raw_gong = 0.62 * self.phase.sin()
                    + 0.24 * bloom * self.phase2.sin()
                    + 0.16 * shimmer * (-self.age_sec * 1.4).exp() * self.mod_phase.sin();
                let (lp, _, _) = self.filter.process(raw_gong, 1400.0, 0.18, sample_rate);
                lp * 1.05
            }
            Timbre::FeltPiano => {
                // Intimate soft-felt storybook piano: warm unison pair, gentle hammer overtone
                // decay, and silky register-tracking low-pass filter (zero noise hiss).
                self.phase = (self.phase + freq * dt * TAU).rem_euclid(TAU);
                self.phase2 = (self.phase2 + (freq * 1.0009) * dt * TAU).rem_euclid(TAU);
                let hammer = (-self.age_sec * 7.5).exp();
                let upper = (-self.age_sec * 14.0).exp();
                let body = 0.56 * self.phase.sin()
                    + 0.22 * self.phase2.sin()
                    + (0.14 + 0.16 * hammer) * (2.0 * self.phase).sin()
                    + (0.04 + 0.10 * upper) * (3.0 * self.phase2).sin()
                    + 0.05 * upper * (4.0 * self.phase).sin();
                let cutoff = (freq * (2.6 + 3.8 * hammer)).clamp(720.0, 4200.0);
                let (lp, _, _) = self.filter.process(body, cutoff, 0.10, sample_rate);
                lp * 1.06
            }
            Timbre::ChamberStrings => {
                // Lush singing chamber string ensemble: 3 subtly detuned bowed voices with
                // delayed lyrical vibrato and bow-pressure filter bloom (zero noise hiss).
                let vib_fade = (self.age_sec * 1.85).min(1.0);
                let vib_lfo = (self.age_sec * 5.1 * TAU).sin();
                let f = freq * (1.0 + 0.0052 * vib_lfo * vib_fade);
                self.phase = (self.phase + f * dt * TAU).rem_euclid(TAU);
                self.phase2 = (self.phase2 + (f * 1.0034) * dt * TAU).rem_euclid(TAU);
                self.mod_phase = (self.mod_phase + (f * 0.9967) * dt * TAU).rem_euclid(TAU);
                let bow = 0.36 * warm_additive_saw(self.phase)
                    + 0.28 * warm_additive_saw(self.phase2)
                    + 0.26 * soft_triangle(self.mod_phase)
                    + 0.14 * self.phase.sin();
                let cutoff = (760.0 + 1850.0 * env).clamp(760.0, 2900.0);
                let (lp, _, _) = self.filter.process(bow, cutoff, 0.14, sample_rate);
                lp * 0.88
            }
            Timbre::CrystalChime => {
                // Sparkling pure ice-crystal glockenspiel / arctic chime: integer harmonic
                // partials with gentle shimmer modulation and silky low-pass smoothing (zero noise).
                self.phase = (self.phase + freq * dt * TAU).rem_euclid(TAU);
                self.phase2 = (self.phase2 + (freq * 2.0012) * dt * TAU).rem_euclid(TAU);
                let strike = (-self.age_sec * 14.0).exp();
                let shimmer = 0.94 + 0.06 * (self.age_sec * 6.2 * TAU).sin();
                let bell = (0.64 * self.phase.sin()
                    + 0.22 * self.phase2.sin() * (-self.age_sec * 3.2).exp()
                    + 0.16 * strike * (3.0 * self.phase).sin())
                    * shimmer;
                let cutoff = (freq * 4.2).clamp(1800.0, 5600.0);
                let (lp, _, _) = self.filter.process(bell, cutoff, 0.08, sample_rate);
                lp * 0.96
            }
        };

        raw * env * self.velocity
    }
}

/// Fixed-capacity polyphonic synthesizer voice pool with automatic quietest-voice stealing.
#[derive(Debug, Clone)]
pub struct VoicePool {
    voices: Vec<Voice>,
    noise: FastNoise,
}

impl Default for VoicePool {
    fn default() -> Self {
        Self::new()
    }
}

impl VoicePool {
    pub fn new() -> Self {
        Self {
            voices: vec![Voice::inactive(); MAX_POLYPHONY],
            noise: FastNoise::new(0x5EED_C10C),
        }
    }

    pub fn trigger(&mut self, trig: NoteTrigger) {
        if let Some(slot) = self.voices.iter_mut().find(|v| !v.active) {
            slot.trigger(trig);
            return;
        }
        // Voice stealing: pick the quietest currently active voice.
        if let Some(quietest) = self.voices.iter_mut().min_by(|a, b| {
            a.envelope
                .current_level()
                .total_cmp(&b.envelope.current_level())
        }) {
            quietest.trigger(trig);
        }
    }

    pub fn active_voice_count(&self) -> usize {
        self.voices.iter().filter(|v| v.active).count()
    }

    /// Mixes all active voices into `(music_l, music_r, sfx_l, sfx_r, reverb_l, reverb_r)`.
    #[inline]
    pub fn render_buses(
        &mut self,
        dt: f32,
        sample_rate: f32,
        music_gain: f32,
        sfx_gain: f32,
    ) -> (f32, f32, f32, f32, f32, f32) {
        let mut music_l = 0.0_f32;
        let mut music_r = 0.0_f32;
        let mut sfx_l = 0.0_f32;
        let mut sfx_r = 0.0_f32;
        let mut rev_l = 0.0_f32;
        let mut rev_r = 0.0_f32;

        for v in &mut self.voices {
            if !v.active {
                continue;
            }
            let sample = v.render_sample(dt, sample_rate, &mut self.noise);
            let l = sample * v.pan_l;
            let r = sample * v.pan_r;

            match v.bus {
                AudioBus::Music => {
                    let ml = l * music_gain;
                    let mr = r * music_gain;
                    music_l += ml;
                    music_r += mr;
                    rev_l += ml * v.reverb_send;
                    rev_r += mr * v.reverb_send;
                }
                AudioBus::Sfx | AudioBus::Jingle => {
                    let sl = l * sfx_gain;
                    let sr = r * sfx_gain;
                    sfx_l += sl;
                    sfx_r += sr;
                    rev_l += sl * v.reverb_send;
                    rev_r += sr * v.reverb_send;
                }
            }
        }

        (music_l, music_r, sfx_l, sfx_r, rev_l, rev_r)
    }
}
