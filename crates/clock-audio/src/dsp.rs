use std::f32::consts::{PI, TAU};

/// Converts a MIDI note number (`60` = middle C4, `69` = A4 = 440 Hz) to frequency in Hz.
#[inline]
pub fn midi_to_hz(midi: f32) -> f32 {
    440.0 * 2.0_f32.powf((midi - 69.0) / 12.0)
}

/// Fast, allocation-free deterministic XorShift32 PRNG for procedural noise, breath, and percussion.
#[derive(Debug, Clone)]
pub struct FastNoise {
    state: u32,
}

impl FastNoise {
    pub fn new(seed: u32) -> Self {
        Self {
            state: if seed == 0 { 0xA341_316C } else { seed },
        }
    }

    /// Returns a uniform white-noise sample in `[-1.0, 1.0]`.
    #[inline]
    pub fn next_sample(&mut self) -> f32 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.state = x;
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

/// Smooth ADSR amplitude envelope with automatic gate release.
#[derive(Debug, Clone, Copy)]
pub struct AdsrSpec {
    pub attack_sec: f32,
    pub decay_sec: f32,
    pub sustain_level: f32,
    pub release_sec: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EnvStage {
    Attack,
    Decay,
    Sustain,
    Release,
    Finished,
}

#[derive(Debug, Clone)]
pub struct Envelope {
    spec: AdsrSpec,
    stage: EnvStage,
    level: f32,
    elapsed: f32,
    gate_duration: f32,
    release_start_level: f32,
}

impl Envelope {
    pub fn new(spec: AdsrSpec, gate_duration: f32) -> Self {
        Self {
            spec,
            stage: EnvStage::Attack,
            level: 0.0,
            elapsed: 0.0,
            gate_duration: gate_duration.max(0.005),
            release_start_level: spec.sustain_level,
        }
    }

    #[inline]
    pub fn is_finished(&self) -> bool {
        self.stage == EnvStage::Finished
    }

    #[inline]
    pub fn current_level(&self) -> f32 {
        self.level
    }

    /// Advances the envelope by `dt` seconds and returns the gain in `[0.0, 1.0]`.
    #[inline]
    pub fn tick(&mut self, dt: f32) -> f32 {
        self.elapsed += dt;
        if self.stage != EnvStage::Release
            && self.stage != EnvStage::Finished
            && self.elapsed >= self.gate_duration
        {
            self.stage = EnvStage::Release;
            self.release_start_level = self.level;
            self.elapsed = 0.0;
        }

        match self.stage {
            EnvStage::Attack => {
                let atk = self.spec.attack_sec.max(0.0005);
                self.level = (self.level + dt / atk).min(1.0);
                if self.level >= 1.0 {
                    self.stage = EnvStage::Decay;
                }
            }
            EnvStage::Decay => {
                let dec = self.spec.decay_sec.max(0.002);
                let rate = (1.0 - self.spec.sustain_level) / dec;
                self.level = (self.level - rate * dt).max(self.spec.sustain_level);
                if self.level <= self.spec.sustain_level + 1e-4 {
                    self.level = self.spec.sustain_level;
                    self.stage = EnvStage::Sustain;
                }
            }
            EnvStage::Sustain => {
                self.level = self.spec.sustain_level;
            }
            EnvStage::Release => {
                let rel = self.spec.release_sec.max(0.003);
                // Smooth exponential tail avoids abrupt clicks.
                let coeff = (-4.5 * dt / rel).exp();
                self.level *= coeff;
                if self.level < 0.0004 {
                    self.level = 0.0;
                    self.stage = EnvStage::Finished;
                }
            }
            EnvStage::Finished => {
                self.level = 0.0;
            }
        }
        self.level
    }
}

/// Simple, unconditionally stable one-pole low-pass / state-variable filter for per-voice tone shaping.
#[derive(Debug, Clone)]
pub struct StateVariableFilter {
    low: f32,
    band: f32,
}

impl Default for StateVariableFilter {
    fn default() -> Self {
        Self {
            low: 0.0,
            band: 0.0,
        }
    }
}

impl StateVariableFilter {
    /// Processes one sample and returns `(lowpass, bandpass, highpass)`.
    #[inline]
    pub fn process(
        &mut self,
        input: f32,
        cutoff_hz: f32,
        resonance: f32,
        sample_rate: f32,
    ) -> (f32, f32, f32) {
        let clamped_hz = cutoff_hz.clamp(30.0, sample_rate * 0.42);
        let f = (2.0 * (PI * clamped_hz / sample_rate).sin()).clamp(0.001, 0.95);
        let q = (1.0 - resonance.clamp(0.0, 0.92)).clamp(0.08, 1.0);

        let high = input - self.low - q * self.band;
        self.band = (self.band + f * high).clamp(-4.0, 4.0);
        self.low = (self.low + f * self.band).clamp(-4.0, 4.0);
        (self.low, self.band, high)
    }
}

/// Fixed-size comb filter for lush, zero-allocation Schroeder stereo reverb.
#[derive(Debug, Clone)]
struct CombFilter {
    buffer: Vec<f32>,
    idx: usize,
    filter_store: f32,
    feedback: f32,
    damp: f32,
}

impl CombFilter {
    fn new(delay_samples: usize, feedback: f32, damp: f32) -> Self {
        Self {
            buffer: vec![0.0; delay_samples.max(16)],
            idx: 0,
            filter_store: 0.0,
            feedback,
            damp,
        }
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let output = self.buffer[self.idx];
        self.filter_store = output * (1.0 - self.damp) + self.filter_store * self.damp;
        self.buffer[self.idx] = input + self.filter_store * self.feedback;
        self.idx = (self.idx + 1) % self.buffer.len();
        output
    }
}

/// Fixed-size all-pass diffuser for reverb density.
#[derive(Debug, Clone)]
struct AllPassFilter {
    buffer: Vec<f32>,
    idx: usize,
    feedback: f32,
}

impl AllPassFilter {
    fn new(delay_samples: usize, feedback: f32) -> Self {
        Self {
            buffer: vec![0.0; delay_samples.max(8)],
            idx: 0,
            feedback,
        }
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let buf_out = self.buffer[self.idx];
        let output = -input + buf_out;
        self.buffer[self.idx] = input + buf_out * self.feedback;
        self.idx = (self.idx + 1) % self.buffer.len();
        output
    }
}

/// Stereo master effects processor: ping-pong warm delay + 4-comb/2-allpass reverb + soft limiter.
#[derive(Debug, Clone)]
pub struct StereoEffects {
    combs_l: [CombFilter; 4],
    combs_r: [CombFilter; 4],
    allpass_l: [AllPassFilter; 2],
    allpass_r: [AllPassFilter; 2],
    delay_l: Vec<f32>,
    delay_r: Vec<f32>,
    delay_idx: usize,
    delay_feedback: f32,
    delay_wet: f32,
    reverb_wet: f32,
    music_filter_l: StateVariableFilter,
    music_filter_r: StateVariableFilter,
}

impl StereoEffects {
    pub fn new(sample_rate: f32) -> Self {
        let scale = sample_rate / 44_100.0;
        let s = |n: usize| ((n as f32 * scale).round() as usize).max(16);

        let fb = 0.78;
        let damp = 0.32;
        Self {
            combs_l: [
                CombFilter::new(s(1116), fb, damp),
                CombFilter::new(s(1188), fb, damp),
                CombFilter::new(s(1277), fb, damp),
                CombFilter::new(s(1356), fb, damp),
            ],
            combs_r: [
                CombFilter::new(s(1139), fb, damp),
                CombFilter::new(s(1211), fb, damp),
                CombFilter::new(s(1300), fb, damp),
                CombFilter::new(s(1379), fb, damp),
            ],
            allpass_l: [
                AllPassFilter::new(s(556), 0.5),
                AllPassFilter::new(s(441), 0.5),
            ],
            allpass_r: [
                AllPassFilter::new(s(579), 0.5),
                AllPassFilter::new(s(464), 0.5),
            ],
            delay_l: vec![0.0; s(14_700)], // ~333 ms
            delay_r: vec![0.0; s(18_400)], // ~417 ms stereo ping-pong
            delay_idx: 0,
            delay_feedback: 0.24,
            delay_wet: 0.12,
            reverb_wet: 0.22,
            music_filter_l: StateVariableFilter::default(),
            music_filter_r: StateVariableFilter::default(),
        }
    }

    /// Processes stereo dry + reverb-send signals with diurnal warmth filtering and soft limiting.
    #[inline]
    #[allow(clippy::too_many_arguments)]
    pub fn process(
        &mut self,
        music_l: f32,
        music_r: f32,
        sfx_l: f32,
        sfx_r: f32,
        reverb_in_l: f32,
        reverb_in_r: f32,
        daylight_factor: f32,
        sample_rate: f32,
    ) -> (f32, f32) {
        // Gentle diurnal warmth filter on background music (warmer & silkier at night).
        let music_cutoff = 3_200.0 + 7_800.0 * daylight_factor.clamp(0.0, 1.0);
        let (ml, _, _) = self
            .music_filter_l
            .process(music_l, music_cutoff, 0.08, sample_rate);
        let (mr, _, _) = self
            .music_filter_r
            .process(music_r, music_cutoff, 0.08, sample_rate);

        // Stereo reverb.
        let mut rev_l = 0.0;
        let mut rev_r = 0.0;
        for comb in &mut self.combs_l {
            rev_l += comb.process(reverb_in_l);
        }
        for comb in &mut self.combs_r {
            rev_r += comb.process(reverb_in_r);
        }
        rev_l *= 0.25;
        rev_r *= 0.25;
        for ap in &mut self.allpass_l {
            rev_l = ap.process(rev_l);
        }
        for ap in &mut self.allpass_r {
            rev_r = ap.process(rev_r);
        }

        // Subtle ping-pong delay on the reverb send bus.
        let idx_l = self.delay_idx % self.delay_l.len();
        let idx_r = self.delay_idx % self.delay_r.len();
        let dl = self.delay_l[idx_l];
        let dr = self.delay_r[idx_r];
        self.delay_l[idx_l] = reverb_in_l * 0.45 + dr * self.delay_feedback;
        self.delay_r[idx_r] = reverb_in_r * 0.45 + dl * self.delay_feedback;
        self.delay_idx = self.delay_idx.wrapping_add(1);

        let night_shimmer = self.reverb_wet + (1.0 - daylight_factor.clamp(0.0, 1.0)) * 0.08;
        let out_l = ml + sfx_l + rev_l * night_shimmer + dl * self.delay_wet;
        let out_r = mr + sfx_r + rev_r * night_shimmer + dr * self.delay_wet;

        // Warm analog-style soft limiter preventing harsh digital clipping.
        (soft_limit(out_l), soft_limit(out_r))
    }
}

/// Equal-power stereo pan law (`pan` in `[-1.0, 1.0]` -> `(left_gain, right_gain)`).
#[inline]
pub fn equal_power_pan(pan: f32) -> (f32, f32) {
    let angle = (pan.clamp(-1.0, 1.0) + 1.0) * 0.25 * PI;
    (angle.cos(), angle.sin())
}

/// Warm harmonic sine/triangle blend oscillator helper (`phase` in `[0, TAU)`).
#[inline]
pub fn soft_triangle(phase: f32) -> f32 {
    let p = (phase / TAU).rem_euclid(1.0);
    if p < 0.25 {
        p * 4.0
    } else if p < 0.75 {
        2.0 - p * 4.0
    } else {
        p * 4.0 - 4.0
    }
}

/// Warm band-limited-feel sawtooth built from first 5 harmonics (smooth, never aliased/harsh).
#[inline]
pub fn warm_additive_saw(phase: f32) -> f32 {
    0.58 * phase.sin()
        + 0.28 * (2.0 * phase).sin()
        + 0.16 * (3.0 * phase).sin()
        + 0.09 * (4.0 * phase).sin()
        + 0.05 * (5.0 * phase).sin()
}

/// C1-continuous warm soft limiter: unity gain below 0.75, smooth tanh knee into `(-1.0, 1.0)`.
#[inline]
pub fn soft_limit(x: f32) -> f32 {
    const KNEE: f32 = 0.75;
    const HEADROOM: f32 = 1.0 - KNEE;
    let ax = x.abs();
    if ax <= KNEE {
        x
    } else {
        x.signum() * (KNEE + HEADROOM * ((ax - KNEE) / HEADROOM).tanh())
    }
}
