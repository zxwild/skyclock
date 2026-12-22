use std::collections::BTreeMap;

mod maya;

use crate::dsp::midi_to_hz;
use crate::voice::{AudioBus, NoteTrigger, Timbre, VoicePool};

/// A single timed note inside a procedural melody (victory march or sad melody).
#[derive(Debug, Clone, Copy)]
pub struct ScheduledNote {
    /// Start time in seconds relative to the start of the jingle.
    pub start_sec: f32,
    pub duration_sec: f32,
    /// Starting MIDI pitch (`60.0` = C4).
    pub midi: f32,
    /// Optional ending MIDI pitch for glissandi / descending steam whistles.
    pub pitch_end_midi: Option<f32>,
    pub velocity: f32,
    pub timbre: Timbre,
    pub pan: f32,
    pub reverb_send: f32,
}

impl ScheduledNote {
    pub fn new(
        start_sec: f32,
        duration_sec: f32,
        midi: f32,
        velocity: f32,
        timbre: Timbre,
        pan: f32,
        reverb_send: f32,
    ) -> Self {
        Self {
            start_sec,
            duration_sec,
            midi,
            pitch_end_midi: None,
            velocity,
            timbre,
            pan,
            reverb_send,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn with_slide(
        start_sec: f32,
        duration_sec: f32,
        midi: f32,
        pitch_end_midi: f32,
        velocity: f32,
        timbre: Timbre,
        pan: f32,
        reverb_send: f32,
    ) -> Self {
        Self {
            start_sec,
            duration_sec,
            midi,
            pitch_end_midi: Some(pitch_end_midi),
            velocity,
            timbre,
            pan,
            reverb_send,
        }
    }
}

/// Orchestration role inside a multi-track [`RichMusicLoop`], enabling smooth diurnal
/// mix adaptation (lively daytime percussion & oud -> serene moonlit pad, qanun & flute).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopVoiceRole {
    Melody,
    Ostinato,
    Sparkle,
    Pad,
    Bass,
    Percussion,
    DayAmbience,
    NightAmbience,
}

/// Single sample-accurately timed note in a multi-instrument [`RichMusicLoop`].
#[derive(Debug, Clone, Copy)]
pub struct RichLoopNote {
    pub note: ScheduledNote,
    pub role: LoopVoiceRole,
}

/// Complete multi-track procedural composition (typically 10–20 seconds) played with O(1)
/// cursor lookup on the real-time audio synthesis thread.
#[derive(Debug, Clone)]
pub struct RichMusicLoop {
    /// Total seamless loop duration in seconds at base tempo.
    pub duration_sec: f32,
    /// Notes sorted strictly ascending by `note.start_sec`.
    pub notes: Vec<RichLoopNote>,
}

impl RichMusicLoop {
    pub fn new(duration_sec: f32, mut notes: Vec<RichLoopNote>) -> Self {
        notes.sort_by(|a, b| a.note.start_sec.total_cmp(&b.note.start_sec));
        Self {
            duration_sec: duration_sec.max(1.0),
            notes,
        }
    }
}

/// Complete musical identity for a game scene: background loop, victory march, and sad melody.
#[derive(Debug, Clone)]
pub struct SceneMusicProfile {
    pub id: String,
    /// Base tempo in beats per minute (gently slows during night phase).
    pub bpm: f32,
    /// Tonic MIDI note (e.g. `60` = C4, `62` = D4, `67` = G4).
    pub root_midi: i32,
    /// Scale intervals in semitones above `root_midi` (at least 5 notes).
    pub scale: Vec<i32>,
    pub lead_timbre: Timbre,
    pub harmony_timbre: Timbre,
    pub bass_timbre: Timbre,
    /// Lead motif steps: `Some((scale_degree, gate_beats))` or `None` for rest.
    pub lead_steps: Vec<Option<(i32, f32)>>,
    /// Alternate variation phrase played every 2nd cycle for musical storytelling.
    pub lead_variation_steps: Vec<Option<(i32, f32)>>,
    /// 4-bar harmonic chord progression as scale-degree triads/open fifths.
    pub chord_bars: Vec<Vec<i32>>,
    /// Bass pattern as scale degrees (shifted down 2 octaves).
    pub bass_steps: Vec<Option<i32>>,
    /// Gentle rhythmic percussion accent velocity.
    pub drum_steps: Vec<Option<f32>>,
    /// Optional multi-instrument full-arrangement loop overriding the step grid when present.
    pub rich_loop: Option<RichMusicLoop>,
    /// Short, upbeat, celebratory procedural victory march tailored to this scene.
    pub victory_march: Vec<ScheduledNote>,
    /// Short, gentle, sympathetic procedural sad melody tailored to this scene.
    pub sad_melody: Vec<ScheduledNote>,
}

impl SceneMusicProfile {
    /// Maps a signed scale degree (can wrap across octaves) into a MIDI pitch.
    pub fn degree_to_midi(&self, degree: i32, octave_shift: i32) -> f32 {
        let len = self.scale.len().max(1) as i32;
        let oct = degree.div_euclid(len) + octave_shift;
        let idx = degree.rem_euclid(len) as usize;
        (self.root_midi + oct * 12 + self.scale[idx]) as f32
    }
}

/// Extensible registry of themed scene music profiles.
#[derive(Debug, Clone)]
pub struct MusicProfileRegistry {
    profiles: BTreeMap<String, SceneMusicProfile>,
}

impl Default for MusicProfileRegistry {
    fn default() -> Self {
        let mut reg = Self {
            profiles: BTreeMap::new(),
        };
        reg.register(default_storybook_profile());
        reg.register(desert_scene_profile());
        reg.register(castle_scene_profile());
        reg.register(maya_jungle_scene_profile());
        reg.register(aquarium_scene_profile());
        reg.register(beach_scene_profile());
        reg.register(mountains_scene_profile());
        reg.register(north_pole_scene_profile());
        reg.register(railway_scene_profile());
        reg.register(sky_harbor_scene_profile());
        reg.register(japanese_garden_scene_profile());
        reg.register(fairy_forest_scene_profile());
        reg.register(cozy_farm_scene_profile());
        reg.register(spaceport_scene_profile());
        reg
    }
}

impl MusicProfileRegistry {
    pub fn register(&mut self, profile: SceneMusicProfile) {
        self.profiles.insert(profile.id.clone(), profile);
    }

    pub fn get(&self, id: &str) -> &SceneMusicProfile {
        self.profiles
            .get(id)
            .or_else(|| self.profiles.get("default"))
            .expect("default music profile always registered")
    }

    pub fn contains(&self, id: &str) -> bool {
        self.profiles.contains_key(id)
    }

    pub fn profile_ids(&self) -> Vec<String> {
        self.profiles.keys().cloned().collect()
    }
}

/// Real-time procedural background music sequencer & timed jingle player.
#[derive(Debug, Clone)]
pub struct MusicSequencer {
    active_profile_id: String,
    step_index: usize,
    cycle_count: usize,
    step_timer_sec: f32,
    rich_loop_pos_sec: f32,
    rich_loop_cursor: usize,
    active_jingle: Vec<(ScheduledNote, bool)>,
    jingle_elapsed_sec: f32,
    jingle_total_sec: f32,
    overlay_jingle: Vec<(ScheduledNote, bool)>,
    overlay_elapsed_sec: f32,
    music_duck_gain: f32,
}

impl Default for MusicSequencer {
    fn default() -> Self {
        Self::new("default")
    }
}

impl MusicSequencer {
    pub fn new(initial_profile: &str) -> Self {
        Self {
            active_profile_id: initial_profile.to_string(),
            step_index: 0,
            cycle_count: 0,
            step_timer_sec: 0.0,
            rich_loop_pos_sec: 0.0,
            rich_loop_cursor: 0,
            active_jingle: Vec::new(),
            jingle_elapsed_sec: 0.0,
            jingle_total_sec: 0.0,
            overlay_jingle: Vec::new(),
            overlay_elapsed_sec: 0.0,
            music_duck_gain: 1.0,
        }
    }

    pub fn set_profile(&mut self, profile_id: &str) {
        if self.active_profile_id != profile_id {
            self.active_profile_id = profile_id.to_string();
            self.step_index = 0;
            self.cycle_count = 0;
            self.step_timer_sec = 0.0;
            self.rich_loop_pos_sec = 0.0;
            self.rich_loop_cursor = 0;
        }
    }

    pub fn active_profile_id(&self) -> &str {
        &self.active_profile_id
    }

    pub fn music_duck_gain(&self) -> f32 {
        self.music_duck_gain
    }

    pub fn play_victory_march(&mut self, registry: &MusicProfileRegistry) {
        let notes = registry.get(&self.active_profile_id).victory_march.clone();
        self.start_jingle(notes);
    }

    pub fn play_sad_melody(&mut self, registry: &MusicProfileRegistry) {
        let notes = registry.get(&self.active_profile_id).sad_melody.clone();
        self.start_jingle(notes);
    }

    pub fn start_jingle(&mut self, notes: Vec<ScheduledNote>) {
        self.jingle_total_sec = notes
            .iter()
            .map(|n| n.start_sec + n.duration_sec)
            .fold(0.0_f32, f32::max);
        self.active_jingle = notes.into_iter().map(|n| (n, false)).collect();
        self.jingle_elapsed_sec = 0.0;
    }

    pub fn start_overlay_jingle(&mut self, notes: Vec<ScheduledNote>) {
        self.overlay_jingle = notes.into_iter().map(|n| (n, false)).collect();
        self.overlay_elapsed_sec = 0.0;
    }

    pub fn is_jingle_playing(&self) -> bool {
        !self.active_jingle.is_empty() && self.jingle_elapsed_sec <= self.jingle_total_sec + 0.15
    }

    pub fn has_overlay_jingle(&self) -> bool {
        !self.overlay_jingle.is_empty()
    }

    pub fn tick(
        &mut self,
        dt: f32,
        daylight_factor: f32,
        music_enabled: bool,
        registry: &MusicProfileRegistry,
        voices: &mut VoicePool,
    ) {
        // 1a. Advance active victory march / sad melody jingle.
        let jingle_active = self.is_jingle_playing();
        if jingle_active {
            self.jingle_elapsed_sec += dt;
            for (note, fired) in &mut self.active_jingle {
                if !*fired && self.jingle_elapsed_sec >= note.start_sec {
                    *fired = true;
                    let is_drum = note.timbre == Timbre::FrameDrum;
                    let freq = midi_to_hz(note.midi);
                    let pitch_end = if let Some(end_midi) = note.pitch_end_midi {
                        Some(midi_to_hz(end_midi))
                    } else if is_drum {
                        Some(freq * 0.72)
                    } else {
                        None
                    };
                    voices.trigger(NoteTrigger {
                        timbre: note.timbre,
                        freq_hz: if is_drum { freq * 1.45 } else { freq },
                        pitch_end_hz: pitch_end,
                        velocity: note.velocity,
                        duration_sec: note.duration_sec,
                        pan: note.pan,
                        reverb_send: note.reverb_send,
                        bus: AudioBus::Jingle,
                        custom_adsr: None,
                    });
                }
            }
            if !self.is_jingle_playing() {
                self.active_jingle.clear();
            }
        }

        // 1b. Advance overlay sparkle chimes.
        if !self.overlay_jingle.is_empty() {
            self.overlay_elapsed_sec += dt;
            let mut all_fired = true;
            for (note, fired) in &mut self.overlay_jingle {
                if !*fired {
                    if self.overlay_elapsed_sec >= note.start_sec {
                        *fired = true;
                        voices.trigger(NoteTrigger {
                            timbre: note.timbre,
                            freq_hz: midi_to_hz(note.midi),
                            pitch_end_hz: note.pitch_end_midi.map(midi_to_hz),
                            velocity: note.velocity,
                            duration_sec: note.duration_sec,
                            pan: note.pan,
                            reverb_send: note.reverb_send,
                            bus: AudioBus::Sfx,
                            custom_adsr: None,
                        });
                    } else {
                        all_fired = false;
                    }
                }
            }
            if all_fired {
                self.overlay_jingle.clear();
            }
        }

        let target_duck = if jingle_active { 0.18 } else { 1.0 };
        let duck_rate = if jingle_active { 10.0 } else { 3.5 };
        self.music_duck_gain += (target_duck - self.music_duck_gain) * (duck_rate * dt).min(1.0);

        if !music_enabled {
            return;
        }

        // 2. Advance background scene music loop (tempo gently relaxes at night).
        let profile = registry.get(&self.active_profile_id);
        let daylight = daylight_factor.clamp(0.0, 1.0);
        let tempo_scale = 0.90 + 0.10 * daylight;

        if let Some(rich) = &profile.rich_loop
            && !rich.notes.is_empty()
            && rich.duration_sec > 0.0
        {
            let trigger_rich_note = |entry: &RichLoopNote, voices: &mut VoicePool| {
                let n = entry.note;
                let role_scale = match entry.role {
                    LoopVoiceRole::Melody => 0.88 + 0.12 * daylight,
                    LoopVoiceRole::Ostinato => 0.82 + 0.18 * daylight,
                    LoopVoiceRole::Sparkle => 0.92 + 0.08 * (1.0 - daylight),
                    LoopVoiceRole::Pad => 0.86 + 0.24 * (1.0 - daylight),
                    LoopVoiceRole::Bass => 0.90 + 0.10 * daylight,
                    LoopVoiceRole::Percussion => 0.36 + 0.64 * daylight,
                    LoopVoiceRole::DayAmbience => daylight,
                    LoopVoiceRole::NightAmbience => 1.0 - daylight,
                };
                if role_scale <= 0.001 {
                    return;
                }
                voices.trigger(NoteTrigger {
                    timbre: n.timbre,
                    freq_hz: midi_to_hz(n.midi),
                    pitch_end_hz: n.pitch_end_midi.map(midi_to_hz),
                    velocity: n.velocity * role_scale,
                    duration_sec: n.duration_sec / tempo_scale,
                    pan: n.pan,
                    reverb_send: n.reverb_send,
                    bus: AudioBus::Music,
                    custom_adsr: None,
                });
            };

            while self.rich_loop_cursor < rich.notes.len()
                && rich.notes[self.rich_loop_cursor].note.start_sec <= self.rich_loop_pos_sec
            {
                trigger_rich_note(&rich.notes[self.rich_loop_cursor], voices);
                self.rich_loop_cursor += 1;
            }

            self.rich_loop_pos_sec += dt * tempo_scale;
            if self.rich_loop_pos_sec >= rich.duration_sec {
                self.rich_loop_pos_sec %= rich.duration_sec;
                self.rich_loop_cursor = 0;
                while self.rich_loop_cursor < rich.notes.len()
                    && rich.notes[self.rich_loop_cursor].note.start_sec <= self.rich_loop_pos_sec
                {
                    trigger_rich_note(&rich.notes[self.rich_loop_cursor], voices);
                    self.rich_loop_cursor += 1;
                }
            }
            return;
        }

        let eff_bpm = (profile.bpm * tempo_scale).max(40.0);
        let step_sec = 30.0 / eff_bpm;

        self.step_timer_sec -= dt;
        if self.step_timer_sec > 0.0 {
            return;
        }
        self.step_timer_sec += step_sec;

        let total_steps = profile.lead_steps.len().max(12);
        let step = self.step_index % total_steps;
        let use_variation = self.cycle_count % 2 == 1 && !profile.lead_variation_steps.is_empty();
        let lead_pattern = if use_variation {
            &profile.lead_variation_steps
        } else {
            &profile.lead_steps
        };

        // Lead melody voice (shifts slightly softer at night).
        if let Some(&Some((deg, gate_beats))) = lead_pattern.get(step % lead_pattern.len().max(1)) {
            let lead_timbre =
                if daylight_factor < 0.25 && profile.lead_timbre == Timbre::CastleBrass {
                    Timbre::LutePluck
                } else {
                    profile.lead_timbre
                };
            let midi = profile.degree_to_midi(deg, 0);
            let pan = if step.is_multiple_of(2) { -0.14 } else { 0.14 };
            voices.trigger(NoteTrigger {
                timbre: lead_timbre,
                freq_hz: midi_to_hz(midi),
                pitch_end_hz: None,
                velocity: 0.26 * (0.86 + 0.14 * daylight_factor),
                duration_sec: gate_beats * step_sec * 1.75,
                pan,
                reverb_send: 0.36,
                bus: AudioBus::Music,
                custom_adsr: None,
            });
        }

        // Harmonic pad / chord voicing at the start of every bar (supports 4/4 and 3/4 waltz!).
        let bar_steps = (total_steps / profile.chord_bars.len().max(1)).max(1);
        if step.is_multiple_of(bar_steps) && !profile.chord_bars.is_empty() {
            let bar_idx = (step / bar_steps) % profile.chord_bars.len();
            let chord = &profile.chord_bars[bar_idx];
            for (i, &deg) in chord.iter().enumerate() {
                let midi = profile.degree_to_midi(deg, -1);
                let pan = (i as f32 - 1.0) * 0.30;
                voices.trigger(NoteTrigger {
                    timbre: profile.harmony_timbre,
                    freq_hz: midi_to_hz(midi),
                    pitch_end_hz: None,
                    velocity: 0.095,
                    duration_sec: step_sec * (bar_steps as f32 - 0.25),
                    pan,
                    reverb_send: 0.44,
                    bus: AudioBus::Music,
                    custom_adsr: None,
                });
            }
        }

        // Warm acoustic bass voice.
        if !profile.bass_steps.is_empty()
            && let Some(&Some(deg)) = profile.bass_steps.get(step % profile.bass_steps.len())
        {
            let midi = profile.degree_to_midi(deg, -2);
            voices.trigger(NoteTrigger {
                timbre: profile.bass_timbre,
                freq_hz: midi_to_hz(midi),
                pitch_end_hz: None,
                velocity: 0.20,
                duration_sec: step_sec * 1.5,
                pan: 0.0,
                reverb_send: 0.12,
                bus: AudioBus::Music,
                custom_adsr: None,
            });
        }

        // Gentle rhythmic percussion pulse (softens at night).
        if !profile.drum_steps.is_empty()
            && let Some(&Some(vel)) = profile.drum_steps.get(step % profile.drum_steps.len())
        {
            let is_accent = step.is_multiple_of(bar_steps);
            let start_hz = if is_accent { 165.0 } else { 245.0 };
            let end_hz = if is_accent { 82.0 } else { 150.0 };
            voices.trigger(NoteTrigger {
                timbre: Timbre::FrameDrum,
                freq_hz: start_hz,
                pitch_end_hz: Some(end_hz),
                velocity: vel * (0.45 + 0.55 * daylight_factor),
                duration_sec: 0.11,
                pan: if is_accent { -0.10 } else { 0.14 },
                reverb_send: 0.14,
                bus: AudioBus::Music,
                custom_adsr: None,
            });
        }

        self.step_index = (self.step_index + 1) % total_steps;
        if self.step_index == 0 {
            self.cycle_count = self.cycle_count.wrapping_add(1);
        }
    }
}

// ---------------------------------------------------------------------------
// Built-in Harmonized Melodic Scene Profiles (Default + 13 Worlds)
// ---------------------------------------------------------------------------

/// Sunny Storybook default profile (C Major: Marimba + WarmPad + SoftBass).
pub fn default_storybook_profile() -> SceneMusicProfile {
    SceneMusicProfile {
        id: "default".to_string(),
        bpm: 102.0,
        root_midi: 60, // C4
        scale: vec![0, 2, 4, 5, 7, 9, 11],
        lead_timbre: Timbre::Marimba,
        harmony_timbre: Timbre::WarmPad,
        bass_timbre: Timbre::SoftBass,
        // I (C E G) | IV (F A C) | V (G B D) | I (C E G)
        lead_steps: vec![
            Some((0, 0.9)),
            None,
            Some((2, 0.9)),
            Some((4, 1.0)),
            Some((5, 1.2)),
            None,
            Some((3, 0.9)),
            Some((5, 0.9)),
            Some((4, 1.0)),
            None,
            Some((6, 0.9)),
            Some((4, 0.9)),
            Some((2, 0.9)),
            None,
            Some((0, 1.8)),
            None,
        ],
        lead_variation_steps: vec![
            Some((4, 0.9)),
            None,
            Some((7, 1.0)),
            Some((4, 0.9)),
            Some((5, 1.1)),
            None,
            Some((7, 0.9)),
            Some((5, 0.9)),
            Some((4, 1.0)),
            Some((2, 0.8)),
            Some((4, 0.9)),
            Some((6, 0.9)),
            Some((7, 1.2)),
            None,
            Some((4, 1.6)),
            None,
        ],
        chord_bars: vec![vec![0, 2, 4], vec![3, 5, 7], vec![4, 6, 8], vec![0, 2, 4]],
        bass_steps: vec![
            Some(0),
            None,
            Some(4),
            None,
            Some(3),
            None,
            Some(0),
            None,
            Some(4),
            None,
            Some(1),
            None,
            Some(0),
            None,
            Some(4),
            None,
        ],
        drum_steps: vec![
            Some(0.14),
            None,
            None,
            Some(0.07),
            Some(0.12),
            None,
            Some(0.08),
            None,
            Some(0.14),
            None,
            None,
            Some(0.07),
            Some(0.12),
            None,
            Some(0.08),
            None,
        ],
        rich_loop: None,
        victory_march: build_victory_march(60, Timbre::Marimba, Timbre::Celesta),
        sad_melody: build_sad_melody(60, Timbre::Marimba, Timbre::WarmPad),
    }
}

/// Golden Desert scene profile: rich 17.8-second multi-instrument Arabian caravan arrangement
/// in D Hijaz (Ney DesertFlute + OudPluck + Qanun zither + WarmPad + SoftBass + Maqsum/Baladi Darbuka & Riq).
pub fn desert_scene_profile() -> SceneMusicProfile {
    SceneMusicProfile {
        id: "desert".to_string(),
        bpm: 108.0,
        root_midi: 62, // D4
        // Authentic D Hijaz scale: D Eb F# G A Bb C
        scale: vec![0, 1, 4, 5, 7, 8, 10],
        lead_timbre: Timbre::DesertFlute,
        harmony_timbre: Timbre::OudPluck,
        bass_timbre: Timbre::SoftBass,
        lead_steps: vec![
            Some((0, 1.1)),
            None,
            Some((2, 0.9)),
            Some((4, 1.1)),
            Some((5, 1.2)),
            None,
            Some((4, 0.9)),
            Some((2, 0.9)),
            Some((3, 1.0)),
            None,
            Some((4, 0.9)),
            Some((6, 1.0)),
            Some((4, 0.9)),
            Some((2, 0.8)),
            Some((0, 1.8)),
            None,
        ],
        lead_variation_steps: vec![
            Some((4, 1.1)),
            None,
            Some((7, 1.1)),
            Some((6, 0.9)),
            Some((5, 1.2)),
            None,
            Some((4, 0.9)),
            Some((5, 0.9)),
            Some((6, 1.0)),
            None,
            Some((4, 0.9)),
            Some((3, 0.9)),
            Some((2, 1.0)),
            None,
            Some((0, 1.8)),
            None,
        ],
        chord_bars: vec![vec![0, 2, 4], vec![1, 3, 5], vec![6, 8, 10], vec![0, 2, 4]],
        bass_steps: vec![
            Some(0),
            None,
            None,
            Some(4),
            Some(1),
            None,
            None,
            Some(5),
            Some(6),
            None,
            None,
            Some(3),
            Some(0),
            None,
            Some(4),
            None,
        ],
        drum_steps: vec![
            Some(0.18),
            None,
            Some(0.10),
            None,
            Some(0.15),
            None,
            Some(0.12),
            None,
            Some(0.18),
            None,
            Some(0.10),
            None,
            Some(0.15),
            None,
            Some(0.12),
            None,
        ],
        rich_loop: Some(build_desert_rich_loop()),
        victory_march: build_desert_victory_march(),
        sad_melody: build_desert_sad_melody(),
    }
}

/// Medieval Castle scene profile (G Major royal minstrel theme: Lute + CastleBrass + WarmPad).
pub fn castle_scene_profile() -> SceneMusicProfile {
    SceneMusicProfile {
        id: "castle".to_string(),
        bpm: 106.0,
        root_midi: 67, // G4
        scale: vec![0, 2, 4, 5, 7, 9, 11],
        lead_timbre: Timbre::LutePluck,
        harmony_timbre: Timbre::WarmPad,
        bass_timbre: Timbre::SoftBass,
        // G | C | D | G
        lead_steps: vec![
            Some((0, 0.9)),
            Some((2, 0.8)),
            Some((4, 1.1)),
            None,
            Some((5, 0.9)),
            Some((4, 0.8)),
            Some((3, 1.1)),
            None,
            Some((4, 0.9)),
            Some((6, 0.8)),
            Some((4, 0.9)),
            Some((2, 0.8)),
            Some((0, 1.0)),
            Some((4, 0.8)),
            Some((0, 1.8)),
            None,
        ],
        lead_variation_steps: vec![
            Some((4, 0.9)),
            None,
            Some((7, 1.1)),
            Some((4, 0.8)),
            Some((5, 0.9)),
            Some((7, 0.8)),
            Some((5, 1.0)),
            None,
            Some((4, 0.9)),
            Some((2, 0.8)),
            Some((1, 0.9)),
            Some((4, 0.8)),
            Some((2, 0.9)),
            Some((1, 0.8)),
            Some((0, 1.8)),
            None,
        ],
        chord_bars: vec![vec![0, 2, 4], vec![3, 5, 7], vec![4, 6, 8], vec![0, 2, 4]],
        bass_steps: vec![
            Some(0),
            None,
            Some(4),
            None,
            Some(3),
            None,
            Some(0),
            None,
            Some(4),
            None,
            Some(1),
            None,
            Some(0),
            None,
            Some(4),
            None,
        ],
        drum_steps: vec![
            Some(0.16),
            None,
            None,
            None,
            Some(0.14),
            None,
            Some(0.08),
            None,
            Some(0.16),
            None,
            Some(0.10),
            None,
            Some(0.14),
            None,
            Some(0.08),
            None,
        ],
        rich_loop: Some(build_castle_rich_loop()),
        victory_march: build_castle_victory_march(),
        sad_melody: build_castle_sad_melody(),
    }
}

/// The Jade Temple. E major pentatonic over a syncopated eight-bar ostinato.
pub fn maya_jungle_scene_profile() -> SceneMusicProfile {
    SceneMusicProfile {
        id: "maya_jungle".to_string(),
        bpm: maya::BPM,
        root_midi: 64, // E4
        scale: vec![0, 2, 4, 5, 7, 9, 11],
        lead_timbre: Timbre::Marimba,
        harmony_timbre: Timbre::WarmPad,
        bass_timbre: Timbre::SoftBass,
        // E | A | B | E (joyful syncopated pentatonic marimba contour!)
        lead_steps: vec![
            Some((0, 0.8)),
            Some((2, 0.7)),
            Some((4, 1.0)),
            None,
            Some((5, 0.8)),
            Some((7, 0.8)),
            Some((5, 1.0)),
            None,
            Some((4, 0.8)),
            Some((2, 0.7)),
            Some((4, 0.8)),
            Some((5, 0.8)),
            Some((4, 0.9)),
            Some((2, 0.7)),
            Some((0, 1.5)),
            None,
        ],
        lead_variation_steps: vec![
            Some((4, 0.8)),
            Some((5, 0.7)),
            Some((7, 1.1)),
            None,
            Some((5, 0.8)),
            Some((4, 0.8)),
            Some((3, 1.0)),
            None,
            Some((4, 0.8)),
            Some((6, 0.8)),
            Some((4, 0.8)),
            Some((2, 0.8)),
            Some((4, 0.9)),
            None,
            Some((0, 1.6)),
            None,
        ],
        chord_bars: vec![vec![0, 2, 4], vec![3, 5, 7], vec![4, 6, 8], vec![0, 2, 4]],
        bass_steps: vec![
            Some(0),
            None,
            Some(4),
            None,
            Some(3),
            None,
            Some(0),
            None,
            Some(4),
            None,
            Some(1),
            None,
            Some(0),
            None,
            Some(4),
            None,
        ],
        drum_steps: vec![
            Some(0.20),
            None,
            Some(0.11),
            Some(0.09),
            None,
            Some(0.16),
            Some(0.10),
            None,
            Some(0.20),
            None,
            Some(0.11),
            Some(0.09),
            Some(0.14),
            None,
            Some(0.10),
            None,
        ],
        rich_loop: Some(maya::arrangement()),
        victory_march: maya::victory(),
        sad_melody: maya::correction(),
    }
}

/// Aquarium View scene profile: lush 16-second G Major / E minor underwater barcarolle-waltz
/// on silky Vibraphone, rippling stereo Harp, singing Flute & sparkling Celesta chimes.
pub fn aquarium_scene_profile() -> SceneMusicProfile {
    SceneMusicProfile {
        id: "aquarium".to_string(),
        bpm: 90.0,
        root_midi: 67, // G4
        scale: vec![0, 2, 4, 5, 7, 9, 11],
        lead_timbre: Timbre::Vibraphone,
        harmony_timbre: Timbre::HarpPluck,
        bass_timbre: Timbre::SoftBass,
        // Graceful 12-step 3/4 flowing waltz: G | Em | C | D
        lead_steps: vec![
            Some((4, 1.3)),
            Some((2, 0.9)),
            Some((4, 1.1)),
            Some((5, 1.3)),
            Some((4, 0.9)),
            Some((2, 1.1)),
            Some((3, 1.3)),
            Some((5, 0.9)),
            Some((7, 1.2)),
            Some((4, 1.8)),
            Some((2, 0.9)),
            None,
        ],
        lead_variation_steps: vec![
            Some((7, 1.3)),
            Some((4, 0.9)),
            Some((2, 1.1)),
            Some((5, 1.3)),
            Some((7, 0.9)),
            Some((5, 1.1)),
            Some((3, 1.3)),
            Some((2, 0.9)),
            Some((3, 1.1)),
            Some((4, 1.6)),
            None,
            Some((0, 1.5)),
        ],
        chord_bars: vec![vec![0, 2, 4], vec![5, 7, 9], vec![3, 5, 7], vec![4, 6, 8]],
        bass_steps: vec![
            Some(0),
            None,
            Some(4),
            Some(5),
            None,
            Some(2),
            Some(3),
            None,
            Some(0),
            Some(4),
            None,
            Some(1),
        ],
        drum_steps: vec![],
        rich_loop: Some(build_aquarium_rich_loop()),
        victory_march: build_aquarium_victory_march(),
        sad_melody: build_aquarium_sad_melody(),
    }
}

/// Sunny Beach scene profile (A Major breezy island melody: Marimba + WarmPad + Calypso drum).
pub fn beach_scene_profile() -> SceneMusicProfile {
    SceneMusicProfile {
        id: "beach".to_string(),
        bpm: 114.0,
        root_midi: 69, // A4
        scale: vec![0, 2, 4, 5, 7, 9, 11],
        lead_timbre: Timbre::Marimba,
        harmony_timbre: Timbre::WarmPad,
        bass_timbre: Timbre::SoftBass,
        // A | D | E | A
        lead_steps: vec![
            Some((0, 0.8)),
            None,
            Some((2, 0.8)),
            Some((4, 1.1)),
            Some((5, 0.9)),
            None,
            Some((3, 0.8)),
            Some((5, 0.9)),
            Some((4, 0.9)),
            None,
            Some((6, 0.8)),
            Some((4, 0.9)),
            Some((2, 0.8)),
            Some((4, 0.8)),
            Some((0, 1.6)),
            None,
        ],
        lead_variation_steps: vec![
            Some((4, 0.8)),
            None,
            Some((7, 1.0)),
            Some((4, 0.8)),
            Some((5, 0.9)),
            Some((7, 0.8)),
            Some((5, 1.0)),
            None,
            Some((4, 0.9)),
            Some((2, 0.8)),
            Some((4, 0.9)),
            Some((6, 0.8)),
            Some((7, 1.2)),
            None,
            Some((4, 1.5)),
            None,
        ],
        chord_bars: vec![vec![0, 2, 4], vec![3, 5, 7], vec![4, 6, 8], vec![0, 2, 4]],
        bass_steps: vec![
            Some(0),
            None,
            None,
            Some(4),
            Some(3),
            None,
            None,
            Some(0),
            Some(4),
            None,
            None,
            Some(1),
            Some(0),
            None,
            Some(4),
            None,
        ],
        drum_steps: vec![
            Some(0.16),
            None,
            None,
            Some(0.11),
            None,
            None,
            Some(0.13),
            None,
            Some(0.16),
            None,
            Some(0.10),
            None,
            Some(0.13),
            None,
            Some(0.10),
            None,
        ],
        rich_loop: None,
        victory_march: build_victory_march(69, Timbre::Marimba, Timbre::Celesta),
        sad_melody: build_sad_melody(69, Timbre::Marimba, Timbre::WarmPad),
    }
}

/// Alpine Mountains scene profile (C Major pastoral mountain melody: Flute + WarmPad).
pub fn mountains_scene_profile() -> SceneMusicProfile {
    SceneMusicProfile {
        id: "mountains".to_string(),
        bpm: 96.0,
        root_midi: 60, // C4
        scale: vec![0, 2, 4, 5, 7, 9, 11],
        lead_timbre: Timbre::DesertFlute,
        harmony_timbre: Timbre::WarmPad,
        bass_timbre: Timbre::SoftBass,
        // C | G | F | C
        lead_steps: vec![
            Some((0, 1.1)),
            None,
            Some((4, 1.1)),
            Some((2, 0.9)),
            Some((4, 1.2)),
            None,
            Some((6, 0.9)),
            Some((4, 1.0)),
            Some((5, 1.1)),
            None,
            Some((3, 0.9)),
            Some((5, 0.9)),
            Some((4, 1.0)),
            Some((2, 0.8)),
            Some((0, 1.8)),
            None,
        ],
        lead_variation_steps: vec![
            Some((4, 1.1)),
            None,
            Some((7, 1.2)),
            Some((4, 0.9)),
            Some((6, 1.1)),
            None,
            Some((4, 0.9)),
            Some((1, 0.9)),
            Some((3, 1.1)),
            Some((5, 0.9)),
            Some((7, 1.1)),
            None,
            Some((4, 1.0)),
            Some((2, 0.8)),
            Some((0, 1.8)),
            None,
        ],
        chord_bars: vec![vec![0, 2, 4], vec![4, 6, 8], vec![3, 5, 7], vec![0, 2, 4]],
        bass_steps: vec![
            Some(0),
            None,
            None,
            None,
            Some(4),
            None,
            None,
            None,
            Some(3),
            None,
            None,
            None,
            Some(0),
            None,
            Some(4),
            None,
        ],
        drum_steps: vec![
            Some(0.14),
            None,
            None,
            None,
            Some(0.10),
            None,
            None,
            None,
            Some(0.14),
            None,
            None,
            None,
            Some(0.10),
            None,
            None,
            None,
        ],
        rich_loop: None,
        victory_march: build_victory_march(60, Timbre::CastleBrass, Timbre::DesertFlute),
        sad_melody: build_sad_melody(60, Timbre::DesertFlute, Timbre::WarmPad),
    }
}

/// North Pole & Aurora Borealis: sparkling 16-bar (24.0s) E Major 6/8 winter fairytale suite
/// with Celesta, CrystalChime, MusicBoxBell, HarpPluck, FeltPiano, pure DesertFlute & ChamberStrings!
pub fn north_pole_scene_profile() -> SceneMusicProfile {
    SceneMusicProfile {
        id: "north_pole".to_string(),
        bpm: 120.0,
        root_midi: 64, // E4
        scale: vec![0, 2, 4, 5, 7, 9, 11],
        lead_timbre: Timbre::Celesta,
        harmony_timbre: Timbre::WarmPad,
        bass_timbre: Timbre::SoftBass,
        // Fallback step data (rich_loop is primary)
        lead_steps: vec![
            Some((4, 1.0)),
            Some((2, 0.9)),
            Some((4, 1.1)),
            None,
            Some((5, 1.0)),
            Some((4, 0.9)),
            Some((2, 1.1)),
            None,
            Some((3, 1.0)),
            Some((5, 0.9)),
            Some((7, 1.1)),
            None,
            Some((6, 0.9)),
            Some((4, 0.9)),
            Some((4, 1.5)),
            None,
        ],
        lead_variation_steps: vec![
            Some((7, 1.0)),
            Some((4, 0.9)),
            Some((2, 1.1)),
            None,
            Some((5, 1.0)),
            Some((7, 0.9)),
            Some((5, 1.1)),
            None,
            Some((3, 1.0)),
            Some((5, 0.9)),
            Some((3, 1.0)),
            Some((2, 0.9)),
            Some((1, 0.9)),
            Some((4, 0.9)),
            Some((0, 1.7)),
            None,
        ],
        chord_bars: vec![vec![0, 2, 4], vec![5, 7, 9], vec![3, 5, 7], vec![4, 6, 8]],
        bass_steps: vec![
            Some(0),
            None,
            Some(4),
            None,
            Some(5),
            None,
            Some(2),
            None,
            Some(3),
            None,
            Some(0),
            None,
            Some(4),
            None,
            Some(1),
            None,
        ],
        drum_steps: vec![
            Some(0.09),
            None,
            Some(0.06),
            None,
            Some(0.09),
            None,
            Some(0.06),
            None,
            Some(0.09),
            None,
            Some(0.06),
            None,
            Some(0.09),
            None,
            Some(0.06),
            None,
        ],
        rich_loop: Some(build_north_pole_rich_loop()),
        victory_march: build_north_pole_victory_march(),
        sad_melody: build_north_pole_sad_melody(),
    }
}

/// Railway Viaduct & Vintage Steam Train: G Major bouncy locomotive folk march,
/// rhythmic rail-clack percussion, triumphant train whistle march on win, slowing steam + sliding whistle on miss!
pub fn railway_scene_profile() -> SceneMusicProfile {
    SceneMusicProfile {
        id: "railway".to_string(),
        bpm: 118.0,
        root_midi: 67, // G4
        scale: vec![0, 2, 4, 5, 7, 9, 11],
        lead_timbre: Timbre::Marimba,
        harmony_timbre: Timbre::WarmPad,
        bass_timbre: Timbre::SoftBass,
        // G | C | D | G
        lead_steps: vec![
            Some((0, 0.7)),
            Some((2, 0.7)),
            Some((4, 0.9)),
            Some((2, 0.7)),
            Some((3, 0.8)),
            Some((5, 0.7)),
            Some((7, 0.9)),
            Some((5, 0.7)),
            Some((4, 0.8)),
            Some((6, 0.7)),
            Some((4, 0.8)),
            Some((1, 0.7)),
            Some((2, 0.8)),
            Some((4, 0.8)),
            Some((0, 1.4)),
            None,
        ],
        lead_variation_steps: vec![
            Some((4, 0.8)),
            Some((4, 0.6)),
            Some((7, 1.0)),
            Some((4, 0.7)),
            Some((5, 0.8)),
            Some((3, 0.7)),
            Some((5, 0.9)),
            None,
            Some((4, 0.8)),
            Some((2, 0.7)),
            Some((4, 0.8)),
            Some((6, 0.8)),
            Some((7, 1.0)),
            None,
            Some((4, 1.4)),
            None,
        ],
        chord_bars: vec![vec![0, 2, 4], vec![3, 5, 7], vec![4, 6, 8], vec![0, 2, 4]],
        bass_steps: vec![
            Some(0),
            None,
            Some(4),
            None,
            Some(3),
            None,
            Some(0),
            None,
            Some(4),
            None,
            Some(1),
            None,
            Some(0),
            None,
            Some(4),
            None,
        ],
        // Iconic rail-clack chug-a-chug cadence!
        drum_steps: vec![
            Some(0.20),
            Some(0.11),
            Some(0.16),
            Some(0.11),
            Some(0.20),
            Some(0.11),
            Some(0.16),
            Some(0.11),
            Some(0.20),
            Some(0.11),
            Some(0.16),
            Some(0.11),
            Some(0.20),
            Some(0.11),
            Some(0.16),
            Some(0.11),
        ],
        rich_loop: None,
        victory_march: build_railway_victory_march(),
        sad_melody: build_railway_sad_whistle(),
    }
}

/// 6. Sky Harbor & Hot-Air Balloons: soaring 16-bar (24.0s) C Major 3/4 storybook orchestral waltz
///    with Accordion, FeltPiano, ChamberStrings, pure DesertFlute, HarpPluck, Vibraphone & Celesta!
pub fn sky_harbor_scene_profile() -> SceneMusicProfile {
    SceneMusicProfile {
        id: "sky_harbor".to_string(),
        bpm: 120.0,
        root_midi: 60, // C4
        scale: vec![0, 2, 4, 5, 7, 9, 11],
        lead_timbre: Timbre::Accordion,
        harmony_timbre: Timbre::WarmPad,
        bass_timbre: Timbre::SoftBass,
        // Fallback step data (rich_loop is primary)
        lead_steps: vec![
            Some((4, 1.3)),
            Some((2, 0.8)),
            Some((4, 1.0)),
            Some((5, 1.3)),
            Some((4, 0.8)),
            Some((2, 1.0)),
            Some((3, 1.3)),
            Some((5, 0.8)),
            Some((7, 1.1)),
            Some((6, 1.2)),
            Some((4, 0.9)),
            Some((2, 0.9)),
        ],
        lead_variation_steps: vec![
            Some((7, 1.3)),
            Some((4, 0.8)),
            Some((2, 1.0)),
            Some((5, 1.3)),
            Some((7, 0.8)),
            Some((5, 1.0)),
            Some((3, 1.2)),
            Some((5, 0.8)),
            Some((3, 1.0)),
            Some((4, 1.5)),
            None,
            Some((0, 1.4)),
        ],
        chord_bars: vec![vec![0, 2, 4], vec![5, 7, 9], vec![3, 5, 7], vec![4, 6, 8]],
        bass_steps: vec![
            Some(0),
            Some(4),
            Some(4),
            Some(5),
            Some(2),
            Some(2),
            Some(3),
            Some(0),
            Some(0),
            Some(4),
            Some(1),
            Some(1),
        ],
        drum_steps: vec![
            Some(0.14),
            None,
            None,
            Some(0.14),
            None,
            None,
            Some(0.14),
            None,
            None,
            Some(0.14),
            None,
            None,
        ],
        rich_loop: Some(build_sky_harbor_rich_loop()),
        victory_march: build_sky_harbor_waltz_victory(),
        sad_melody: build_sky_harbor_sad_melody(),
    }
}

/// Japanese Garden & Koi Pond: serene D Major Yo Pentatonic on Koto & bamboo Celesta chimes,
/// with rustling leaves and a single warm bronze Gong on wrong answers!
pub fn japanese_garden_scene_profile() -> SceneMusicProfile {
    SceneMusicProfile {
        id: "japanese_garden".to_string(),
        bpm: 86.0,
        root_midi: 62, // D4
        // Classic bright Japanese Yo Pentatonic: D E F# A B (zero semitone clashes!)
        scale: vec![0, 2, 4, 7, 9],
        lead_timbre: Timbre::Koto,
        harmony_timbre: Timbre::WarmPad,
        bass_timbre: Timbre::SoftBass,
        // 4 bars of consonant open-5th pentatonic harmony
        lead_steps: vec![
            Some((0, 1.1)),
            None,
            Some((2, 0.9)),
            Some((3, 1.1)),
            Some((4, 1.2)),
            None,
            Some((3, 0.9)),
            Some((2, 0.9)),
            Some((5, 1.2)),
            None,
            Some((4, 0.9)),
            Some((3, 0.9)),
            Some((2, 1.0)),
            Some((1, 0.9)),
            Some((0, 1.8)),
            None,
        ],
        lead_variation_steps: vec![
            Some((3, 1.1)),
            None,
            Some((5, 1.1)),
            Some((4, 0.9)),
            Some((3, 1.1)),
            Some((2, 0.9)),
            Some((1, 1.1)),
            None,
            Some((2, 1.0)),
            Some((3, 0.9)),
            Some((5, 1.2)),
            None,
            Some((3, 1.0)),
            Some((2, 0.9)),
            Some((0, 1.8)),
            None,
        ],
        chord_bars: vec![vec![0, 3], vec![1, 4], vec![2, 5], vec![0, 3]],
        bass_steps: vec![
            Some(0),
            None,
            None,
            None,
            Some(1),
            None,
            None,
            None,
            Some(3),
            None,
            None,
            None,
            Some(0),
            None,
            None,
            None,
        ],
        drum_steps: vec![],
        rich_loop: None,
        victory_march: build_japanese_pentatonic_victory(),
        sad_melody: build_japanese_gong_sad(),
    }
}

/// Fairy Forest & Mushroom Glade: enchanting 16-second F Lydian / F Major fairytale
/// Celtic Harp, Celesta, Woodland Flute & WarmPad arrangement!
pub fn fairy_forest_scene_profile() -> SceneMusicProfile {
    SceneMusicProfile {
        id: "fairy_forest".to_string(),
        bpm: 90.0,
        root_midi: 65, // F4
        scale: vec![0, 2, 4, 6, 7, 9, 11],
        lead_timbre: Timbre::Celesta,
        harmony_timbre: Timbre::HarpPluck,
        bass_timbre: Timbre::SoftBass,
        lead_steps: vec![
            Some((0, 1.0)),
            Some((2, 0.8)),
            Some((4, 1.1)),
            Some((7, 1.0)),
            Some((5, 1.1)),
            None,
            Some((4, 0.9)),
            Some((2, 0.9)),
            Some((3, 1.0)),
            Some((5, 0.8)),
            Some((7, 1.1)),
            Some((5, 0.9)),
            Some((4, 1.2)),
            None,
            Some((2, 1.2)),
            None,
        ],
        lead_variation_steps: vec![
            Some((7, 1.0)),
            Some((4, 0.8)),
            Some((2, 1.0)),
            Some((4, 0.9)),
            Some((5, 1.1)),
            Some((7, 0.8)),
            Some((5, 1.0)),
            None,
            Some((3, 1.0)),
            Some((2, 0.8)),
            Some((3, 1.0)),
            Some((5, 0.9)),
            Some((4, 0.9)),
            Some((2, 0.8)),
            Some((0, 1.8)),
            None,
        ],
        chord_bars: vec![vec![0, 2, 4], vec![1, 3, 5], vec![5, 7, 9], vec![4, 6, 8]],
        bass_steps: vec![
            Some(0),
            None,
            Some(4),
            None,
            Some(1),
            None,
            Some(4),
            None,
            Some(5),
            None,
            Some(2),
            None,
            Some(4),
            None,
            Some(1),
            None,
        ],
        drum_steps: vec![],
        rich_loop: Some(build_fairy_forest_rich_loop()),
        victory_march: build_fairy_forest_victory_march(),
        sad_melody: build_fairy_forest_harp_sad(),
    }
}

/// 9. Cozy Farm & Windmill: sunny A Major folk Banjo & Flute countryside melody!
pub fn cozy_farm_scene_profile() -> SceneMusicProfile {
    SceneMusicProfile {
        id: "cozy_farm".to_string(),
        bpm: 114.0,
        root_midi: 69, // A4
        scale: vec![0, 2, 4, 5, 7, 9, 11],
        lead_timbre: Timbre::Banjo,
        harmony_timbre: Timbre::WarmPad,
        bass_timbre: Timbre::SoftBass,
        // A | D | E | A
        lead_steps: vec![
            Some((0, 0.7)),
            Some((2, 0.7)),
            Some((4, 0.9)),
            Some((2, 0.7)),
            Some((3, 0.8)),
            Some((5, 0.7)),
            Some((3, 0.8)),
            Some((5, 0.7)),
            Some((4, 0.8)),
            Some((6, 0.7)),
            Some((4, 0.8)),
            Some((2, 0.7)),
            Some((4, 0.8)),
            Some((2, 0.7)),
            Some((0, 1.4)),
            None,
        ],
        lead_variation_steps: vec![
            Some((4, 0.7)),
            Some((5, 0.7)),
            Some((7, 1.0)),
            Some((4, 0.7)),
            Some((5, 0.8)),
            Some((7, 0.7)),
            Some((5, 0.9)),
            None,
            Some((4, 0.8)),
            Some((2, 0.7)),
            Some((1, 0.8)),
            Some((4, 0.7)),
            Some((2, 0.8)),
            Some((1, 0.7)),
            Some((0, 1.5)),
            None,
        ],
        chord_bars: vec![vec![0, 2, 4], vec![3, 5, 7], vec![4, 6, 8], vec![0, 2, 4]],
        bass_steps: vec![
            Some(0),
            None,
            Some(4),
            None,
            Some(3),
            None,
            Some(0),
            None,
            Some(4),
            None,
            Some(1),
            None,
            Some(0),
            None,
            Some(4),
            None,
        ],
        drum_steps: vec![
            Some(0.16),
            None,
            Some(0.10),
            None,
            Some(0.16),
            None,
            Some(0.10),
            None,
            Some(0.16),
            None,
            Some(0.10),
            None,
            Some(0.16),
            None,
            Some(0.10),
            None,
        ],
        rich_loop: None,
        victory_march: build_victory_march(69, Timbre::Banjo, Timbre::DesertFlute),
        sad_melody: build_sad_melody(69, Timbre::Banjo, Timbre::WarmPad),
    }
}

/// 10. Futuristic Spaceport: bright uplifting C Major synthwave adventure theme on SynthLead & WarmPad!
pub fn spaceport_scene_profile() -> SceneMusicProfile {
    SceneMusicProfile {
        id: "spaceport".to_string(),
        bpm: 120.0,
        root_midi: 60, // C4
        scale: vec![0, 2, 4, 5, 7, 9, 11],
        lead_timbre: Timbre::SynthLead,
        harmony_timbre: Timbre::WarmPad,
        bass_timbre: Timbre::SoftBass,
        // C | G | Am | F (classic uplifting futuristic anthem!)
        lead_steps: vec![
            Some((4, 0.9)),
            None,
            Some((7, 0.9)),
            Some((4, 0.8)),
            Some((6, 0.9)),
            None,
            Some((4, 0.9)),
            Some((1, 0.8)),
            Some((5, 0.9)),
            None,
            Some((7, 0.9)),
            Some((5, 0.8)),
            Some((3, 0.9)),
            Some((5, 0.8)),
            Some((4, 1.5)),
            None,
        ],
        lead_variation_steps: vec![
            Some((7, 0.9)),
            None,
            Some((9, 0.9)),
            Some((7, 0.8)),
            Some((6, 0.9)),
            Some((4, 0.8)),
            Some((6, 0.9)),
            None,
            Some((5, 0.9)),
            Some((4, 0.8)),
            Some((2, 0.9)),
            Some((5, 0.8)),
            Some((3, 0.9)),
            Some((4, 0.8)),
            Some((7, 1.5)),
            None,
        ],
        chord_bars: vec![vec![0, 2, 4], vec![4, 6, 8], vec![5, 7, 9], vec![3, 5, 7]],
        bass_steps: vec![
            Some(0),
            Some(0),
            Some(4),
            None,
            Some(4),
            Some(4),
            Some(1),
            None,
            Some(5),
            Some(5),
            Some(2),
            None,
            Some(3),
            Some(3),
            Some(0),
            None,
        ],
        drum_steps: vec![
            Some(0.18),
            None,
            Some(0.10),
            None,
            Some(0.18),
            None,
            Some(0.10),
            Some(0.08),
            Some(0.18),
            None,
            Some(0.10),
            None,
            Some(0.18),
            None,
            Some(0.12),
            None,
        ],
        rich_loop: None,
        victory_march: build_victory_march(60, Timbre::SynthLead, Timbre::Celesta),
        sad_melody: build_spaceport_synth_sad(),
    }
}

// ---------------------------------------------------------------------------
// Bespoke Victory Marches & Gentle Sad Feedback Melodies
// ---------------------------------------------------------------------------

fn build_victory_march(root_midi: i32, lead: Timbre, sparkle: Timbre) -> Vec<ScheduledNote> {
    let r = root_midi as f32;
    let mut notes = vec![
        ScheduledNote::new(0.00, 0.22, r, 0.54, lead, -0.10, 0.34),
        ScheduledNote::new(0.22, 0.18, r + 4.0, 0.56, lead, 0.05, 0.34),
        ScheduledNote::new(0.40, 0.22, r + 7.0, 0.60, lead, 0.12, 0.36),
        ScheduledNote::new(0.62, 0.28, r + 12.0, 0.66, lead, 0.0, 0.40),
        ScheduledNote::new(0.92, 0.18, r + 7.0, 0.54, sparkle, -0.22, 0.44),
        ScheduledNote::new(1.10, 0.72, r + 12.0, 0.70, lead, 0.0, 0.48),
        ScheduledNote::new(1.10, 0.72, r + 4.0, 0.36, sparkle, -0.35, 0.50),
        ScheduledNote::new(1.10, 0.72, r + 7.0, 0.36, sparkle, 0.35, 0.50),
        ScheduledNote::new(0.00, 0.34, r - 12.0, 0.42, Timbre::SoftBass, 0.0, 0.15),
        ScheduledNote::new(0.40, 0.34, r - 5.0, 0.42, Timbre::SoftBass, 0.0, 0.15),
        ScheduledNote::new(1.10, 0.65, r - 12.0, 0.50, Timbre::SoftBass, 0.0, 0.18),
    ];

    for &(t, midi, vel) in &[
        (0.00_f32, 50.0_f32, 0.42_f32),
        (0.22, 57.0, 0.28),
        (0.40, 50.0, 0.42),
        (0.62, 57.0, 0.32),
        (0.92, 57.0, 0.28),
        (1.10, 48.0, 0.48),
    ] {
        notes.push(ScheduledNote::new(
            t,
            0.14,
            midi,
            vel,
            Timbre::FrameDrum,
            0.0,
            0.20,
        ));
    }

    notes
}

fn build_sad_melody(root_midi: i32, lead: Timbre, cushion: Timbre) -> Vec<ScheduledNote> {
    let r = root_midi as f32;
    vec![
        ScheduledNote::new(0.00, 0.34, r + 7.0, 0.42, lead, -0.10, 0.42),
        ScheduledNote::new(0.34, 0.34, r + 5.0, 0.38, lead, 0.05, 0.42),
        ScheduledNote::new(0.68, 0.34, r + 3.0, 0.36, lead, -0.05, 0.45),
        ScheduledNote::new(1.02, 0.55, r, 0.34, lead, 0.0, 0.50),
        ScheduledNote::new(0.00, 0.68, r - 5.0, 0.20, cushion, -0.25, 0.48),
        ScheduledNote::new(0.68, 0.90, r - 12.0, 0.22, cushion, 0.25, 0.52),
    ]
}

/// Rich 8-bar (~17.8 second) eastern storybook caravan composition for the Golden Desert in D Hijaz:
/// - Lush modal WarmPad strings (D → Eb → Cm → D → Gm → Eb → Cm → Eb→D)
/// - Swaying syncopated acoustic bass pulse
/// - Hand-picked Oud ostinato + call-and-response solo phrase in Bar 3
/// - Sparkling Qanun zither arpeggios & descending Hijaz scalar flourishes
/// - Singing expressive Ney (DesertFlute) A-section + soaring B-section over the pyramids
/// - Authentic Maqsum (bars 1–4) & Baladi (bars 5–8) Darbuka + Riq zill percussion with fills
fn build_desert_rich_loop() -> RichMusicLoop {
    const BPM: f32 = 108.0;
    let beat = 60.0 / BPM; // 0.5556 s
    let total_beats = 32.0_f32; // 8 bars * 4 beats = 17.7778 s
    let mut notes = Vec::with_capacity(320);

    let mut push = |role: LoopVoiceRole,
                    beat_pos: f32,
                    dur_beats: f32,
                    midi: f32,
                    vel: f32,
                    timbre: Timbre,
                    pan: f32,
                    rev: f32| {
        notes.push(RichLoopNote {
            note: ScheduledNote::new(
                beat_pos * beat,
                dur_beats * beat,
                midi,
                vel,
                timbre,
                pan,
                rev,
            ),
            role,
        });
    };

    // -----------------------------------------------------------------------
    // 1. Lush Modal WarmPad Cushion (wide stereo desert atmosphere)
    // -----------------------------------------------------------------------
    let pad_chords: &[(f32, f32, [f32; 3])] = &[
        (0.0, 3.85, [50.0, 57.0, 66.0]),  // Bar 1: D major (D3, A3, F#4)
        (4.0, 3.85, [51.0, 58.0, 67.0]),  // Bar 2: Eb major (Eb3, Bb3, G4) — Hijaz bII!
        (8.0, 3.85, [48.0, 55.0, 63.0]),  // Bar 3: C minor (C3, G3, Eb4)
        (12.0, 3.85, [50.0, 57.0, 66.0]), // Bar 4: D major (D3, A3, F#4)
        (16.0, 3.85, [55.0, 58.0, 62.0]), // Bar 5: G minor (G3, Bb3, D4) — Section B lift!
        (20.0, 3.85, [51.0, 58.0, 67.0]), // Bar 6: Eb major (Eb3, Bb3, G4)
        (24.0, 3.85, [48.0, 55.0, 63.0]), // Bar 7: C minor (C3, G3, Eb4)
        (28.0, 1.90, [51.0, 58.0, 67.0]), // Bar 8a: Eb major (bII cadence)
        (30.0, 1.90, [50.0, 57.0, 66.0]), // Bar 8b: D major (home resolution)
    ];
    for &(start_b, dur_b, chord) in pad_chords {
        for (i, &midi) in chord.iter().enumerate() {
            let pan = (i as f32 - 1.0) * 0.36;
            let vel = if i == 2 { 0.056 } else { 0.068 };
            push(
                LoopVoiceRole::Pad,
                start_b,
                dur_b,
                midi,
                vel,
                Timbre::WarmPad,
                pan,
                0.54,
            );
        }
    }

    // -----------------------------------------------------------------------
    // 2. Hypnotic Syncopated Caravan Bass (SoftBass)
    // -----------------------------------------------------------------------
    let bass_bars: &[(f32, f32, f32)] = &[
        (0.0, 38.0, 45.0),  // Bar 1: D2 / A2
        (4.0, 39.0, 46.0),  // Bar 2: Eb2 / Bb2
        (8.0, 36.0, 43.0),  // Bar 3: C2 / G2
        (12.0, 38.0, 45.0), // Bar 4: D2 / A2
        (16.0, 43.0, 38.0), // Bar 5: G2 / D2
        (20.0, 39.0, 46.0), // Bar 6: Eb2 / Bb2
        (24.0, 36.0, 43.0), // Bar 7: C2 / G2
    ];
    for &(bar_b, root, fifth) in bass_bars {
        push(
            LoopVoiceRole::Bass,
            bar_b,
            1.35,
            root,
            0.19,
            Timbre::SoftBass,
            0.0,
            0.12,
        );
        push(
            LoopVoiceRole::Bass,
            bar_b + 1.5,
            0.85,
            fifth,
            0.14,
            Timbre::SoftBass,
            0.0,
            0.12,
        );
        push(
            LoopVoiceRole::Bass,
            bar_b + 2.5,
            0.90,
            root,
            0.16,
            Timbre::SoftBass,
            0.0,
            0.12,
        );
        push(
            LoopVoiceRole::Bass,
            bar_b + 3.5,
            0.45,
            fifth,
            0.11,
            Timbre::SoftBass,
            0.0,
            0.12,
        );
    }
    // Bar 8 split turnaround bass (Eb2 -> Bb2 -> D2 -> A2 -> Eb2 pickup into D2).
    push(
        LoopVoiceRole::Bass,
        28.0,
        0.95,
        39.0,
        0.19,
        Timbre::SoftBass,
        0.0,
        0.12,
    );
    push(
        LoopVoiceRole::Bass,
        29.0,
        0.90,
        46.0,
        0.15,
        Timbre::SoftBass,
        0.0,
        0.12,
    );
    push(
        LoopVoiceRole::Bass,
        30.0,
        0.95,
        38.0,
        0.20,
        Timbre::SoftBass,
        0.0,
        0.12,
    );
    push(
        LoopVoiceRole::Bass,
        31.0,
        0.48,
        45.0,
        0.14,
        Timbre::SoftBass,
        0.0,
        0.12,
    );
    push(
        LoopVoiceRole::Bass,
        31.5,
        0.45,
        39.0,
        0.13,
        Timbre::SoftBass,
        0.0,
        0.12,
    );

    // -----------------------------------------------------------------------
    // 3. Hand-Picked Middle-Eastern Oud (ostinato + Bar 3 call-and-response solo!)
    // -----------------------------------------------------------------------
    let oud_ostinato_bars: &[(f32, [f32; 8])] = &[
        // Bar 1 (D): D3 A3 F#3 A3 D4 A3 F#3 A3
        (0.0, [50.0, 57.0, 54.0, 57.0, 62.0, 57.0, 54.0, 57.0]),
        // Bar 2 (Eb): Eb3 Bb3 G3 Bb3 Eb4 Bb3 G3 Bb3
        (4.0, [51.0, 58.0, 55.0, 58.0, 63.0, 58.0, 55.0, 58.0]),
        // Bar 4 (D): D3 A3 F#3 A3 D4 A3 F#3 A3
        (12.0, [50.0, 57.0, 54.0, 57.0, 62.0, 57.0, 54.0, 57.0]),
        // Bar 5 (Gm): G3 D4 Bb3 D4 G4 D4 Bb3 D4
        (16.0, [55.0, 62.0, 58.0, 62.0, 67.0, 62.0, 58.0, 62.0]),
        // Bar 6 (Eb): Eb3 Bb3 G3 Bb3 Eb4 Bb3 G3 Bb3
        (20.0, [51.0, 58.0, 55.0, 58.0, 63.0, 58.0, 55.0, 58.0]),
        // Bar 7 (Cm): C3 G3 Eb3 G3 C4 G3 Eb4 G3
        (24.0, [48.0, 55.0, 51.0, 55.0, 60.0, 55.0, 63.0, 55.0]),
        // Bar 8 (Eb -> D): Eb3 Bb3 G3 Bb3 | D3 A3 F#3 D4
        (28.0, [51.0, 58.0, 55.0, 58.0, 50.0, 57.0, 54.0, 62.0]),
    ];
    for &(bar_b, seq) in oud_ostinato_bars {
        for (i, &midi) in seq.iter().enumerate() {
            let b = bar_b + i as f32 * 0.5;
            let vel = if i % 4 == 0 {
                0.155
            } else if i % 2 == 0 {
                0.135
            } else {
                0.115
            };
            let pan = -0.28 + (i % 2) as f32 * 0.08;
            push(
                LoopVoiceRole::Ostinato,
                b,
                0.52,
                midi,
                vel,
                Timbre::OudPluck,
                pan,
                0.34,
            );
        }
        // Subtle characteristic eastern risha 16th-note double-pick ornament on beat 2.75!
        push(
            LoopVoiceRole::Ostinato,
            bar_b + 2.75,
            0.25,
            seq[5],
            0.095,
            Timbre::OudPluck,
            -0.22,
            0.34,
        );
    }

    // Bar 3 (beats 8..12): Oud steps forward with warm lyrical call-and-response melody over Cm!
    push(
        LoopVoiceRole::Ostinato,
        8.0,
        0.90,
        48.0,
        0.14,
        Timbre::OudPluck,
        -0.32,
        0.32,
    );
    push(
        LoopVoiceRole::Ostinato,
        10.0,
        0.90,
        48.0,
        0.14,
        Timbre::OudPluck,
        -0.32,
        0.32,
    );
    for &(b, dur, midi, vel) in &[
        (8.0_f32, 0.52_f32, 67.0_f32, 0.21_f32), // G4
        (8.5, 0.52, 63.0, 0.19),                 // Eb4
        (9.0, 0.52, 67.0, 0.20),                 // G4
        (9.5, 0.55, 72.0, 0.22),                 // C5
        (10.0, 0.52, 70.0, 0.21),                // Bb4
        (10.5, 0.52, 67.0, 0.19),                // G4
        (11.0, 0.52, 63.0, 0.18),                // Eb4
        (11.5, 0.52, 67.0, 0.19),                // G4
    ] {
        push(
            LoopVoiceRole::Melody,
            b,
            dur,
            midi,
            vel,
            Timbre::OudPluck,
            -0.10,
            0.40,
        );
    }

    // -----------------------------------------------------------------------
    // 4. Singing Expressive Ney Flute (DesertFlute — A section + Soaring B section!)
    // -----------------------------------------------------------------------
    let ney_phrase: &[(f32, f32, f32, f32)] = &[
        // Bar 1 (D Hijaz opening call: D4 -> Eb4 -> F#4 -> G4 -> A4!)
        (0.00, 0.65, 62.0, 0.20),
        (0.75, 0.24, 63.0, 0.17), // iconic Hijaz flat-2 pickup
        (1.00, 0.92, 66.0, 0.22), // F#4 augmented-second bloom!
        (2.00, 0.46, 67.0, 0.20),
        (2.50, 1.32, 69.0, 0.23), // warm held A4
        // Bar 2 (Eb major mirage arch: Bb4 -> A4 -> G4 -> Bb4 -> G4)
        (4.00, 1.12, 70.0, 0.23),
        (5.25, 0.24, 69.0, 0.18),
        (5.50, 0.92, 67.0, 0.21),
        (6.50, 0.46, 70.0, 0.20),
        (7.00, 0.85, 67.0, 0.19),
        // Bar 3 (Cm: soft flute echo answering the Oud solo!)
        (10.50, 0.46, 67.0, 0.16),
        (11.00, 0.85, 63.0, 0.17),
        // Bar 4 (D Hijaz cadence: F#4 -> G4 -> F#4 -> Eb4 -> D4)
        (12.00, 0.70, 66.0, 0.22),
        (12.75, 0.24, 67.0, 0.19),
        (13.00, 0.46, 66.0, 0.20),
        (13.50, 0.46, 63.0, 0.19), // expressive Hijaz drop!
        (14.00, 1.62, 62.0, 0.22), // warm home rest
        // Bar 5 (Gm Section B — soaring golden peak over the pyramids: G4 -> Bb4 -> D5 -> C5 -> Bb4!)
        (16.00, 0.46, 67.0, 0.20),
        (16.50, 0.46, 70.0, 0.22),
        (17.00, 1.35, 74.0, 0.24), // radiant D5 apex!
        (18.50, 0.46, 72.0, 0.21),
        (19.00, 0.90, 70.0, 0.21),
        // Bar 6 (Eb major panoramic glide: Bb4 -> G4 -> Eb4 -> G4 -> Bb4)
        (20.00, 0.92, 70.0, 0.22),
        (21.00, 0.46, 67.0, 0.20),
        (21.50, 0.46, 63.0, 0.18),
        (22.00, 0.90, 67.0, 0.21),
        (23.00, 0.90, 70.0, 0.22),
        // Bar 7 (Cm winding caravan reflection: C5 -> Bb4 -> G4 -> Eb4 -> G4)
        (24.00, 0.92, 72.0, 0.22),
        (25.00, 0.46, 70.0, 0.20),
        (25.50, 0.92, 67.0, 0.21),
        (26.50, 0.46, 63.0, 0.18),
        (27.00, 0.85, 67.0, 0.20),
        // Bar 8 (Eb -> D Hijaz serene resolution leading smoothly back to Bar 1!)
        (28.00, 0.90, 67.0, 0.21),
        (29.00, 0.90, 63.0, 0.20),
        (30.00, 0.70, 66.0, 0.22),
        (30.75, 0.24, 63.0, 0.18),
        (31.00, 0.92, 62.0, 0.21),
    ];
    for (i, &(b, dur, midi, vel)) in ney_phrase.iter().enumerate() {
        let pan = if i % 2 == 0 { 0.06 } else { -0.04 };
        push(
            LoopVoiceRole::Melody,
            b,
            dur,
            midi,
            vel,
            Timbre::DesertFlute,
            pan,
            0.46,
        );
    }

    // -----------------------------------------------------------------------
    // 5. Sparkling Qanun Zither Arpeggios & Hijaz Scalar Flourishes (panned right)
    // -----------------------------------------------------------------------
    let qanun_flourishes: &[(f32, f32, f32, f32)] = &[
        // Bar 1 golden answer
        (3.00, 0.48, 69.0, 0.12),
        (3.25, 0.48, 66.0, 0.11),
        (3.50, 0.48, 62.0, 0.11),
        (3.75, 0.48, 69.0, 0.12),
        // Bar 2 shimmering Eb mirage arpeggio
        (6.50, 0.50, 75.0, 0.11),
        (6.75, 0.50, 79.0, 0.12),
        (7.00, 0.55, 82.0, 0.12),
        (7.50, 0.50, 79.0, 0.11),
        // Bar 3 gentle Cm sparkle accents behind Oud solo
        (8.00, 0.70, 72.0, 0.10),
        (9.50, 0.70, 75.0, 0.10),
        (11.00, 0.75, 79.0, 0.11),
        // Bar 4 iconic descending D-Hijaz zither cascade (A4 -> G4 -> F#4 -> Eb4 -> D4)!
        (14.50, 0.45, 69.0, 0.13),
        (14.75, 0.45, 67.0, 0.13),
        (15.00, 0.45, 66.0, 0.13),
        (15.25, 0.45, 63.0, 0.12),
        (15.50, 0.65, 62.0, 0.13),
        // Bar 5 soaring Gm cascade supporting the Ney peak
        (18.00, 0.50, 67.0, 0.12),
        (18.25, 0.50, 70.0, 0.12),
        (18.50, 0.50, 74.0, 0.13),
        (19.00, 0.55, 79.0, 0.13),
        (19.50, 0.55, 74.0, 0.12),
        // Bar 6 flowing Eb shimmer
        (21.50, 0.48, 70.0, 0.11),
        (22.00, 0.48, 67.0, 0.11),
        (22.25, 0.48, 63.0, 0.11),
        (22.50, 0.48, 67.0, 0.11),
        (23.00, 0.55, 70.0, 0.12),
        (23.50, 0.55, 75.0, 0.12),
        // Bar 7 delicate Cm counterpoint
        (26.00, 0.55, 67.0, 0.11),
        (26.50, 0.55, 72.0, 0.12),
        (27.00, 0.55, 75.0, 0.12),
        (27.50, 0.55, 72.0, 0.11),
        // Bar 8 radiant ascending golden D-major sweep into seamless Bar 1 wrap!
        (30.00, 0.55, 62.0, 0.13),
        (30.33, 0.55, 66.0, 0.13),
        (30.66, 0.55, 69.0, 0.14),
        (31.00, 0.65, 74.0, 0.14),
        (31.50, 0.55, 78.0, 0.12),
    ];
    for (i, &(b, dur, midi, vel)) in qanun_flourishes.iter().enumerate() {
        let pan = 0.24 + (i % 3) as f32 * 0.06;
        push(
            LoopVoiceRole::Sparkle,
            b,
            dur,
            midi,
            vel,
            Timbre::Qanun,
            pan,
            0.50,
        );
    }

    // -----------------------------------------------------------------------
    // 6. Authentic Darbuka (Maqsum Bars 1–4, Baladi Bars 5–8) + Riq Tambourine
    // -----------------------------------------------------------------------
    fn push_drum(
        notes: &mut Vec<RichLoopNote>,
        beat: f32,
        beat_pos: f32,
        start_midi: f32,
        end_midi: f32,
        vel: f32,
        pan: f32,
    ) {
        notes.push(RichLoopNote {
            note: ScheduledNote::with_slide(
                beat_pos * beat,
                0.13,
                start_midi,
                end_midi,
                vel,
                Timbre::FrameDrum,
                pan,
                0.16,
            ),
            role: LoopVoiceRole::Percussion,
        });
    }

    fn push_riq(
        notes: &mut Vec<RichLoopNote>,
        beat: f32,
        beat_pos: f32,
        midi: f32,
        vel: f32,
        pan: f32,
    ) {
        notes.push(RichLoopNote {
            note: ScheduledNote::new(
                beat_pos * beat,
                0.085,
                midi,
                vel,
                Timbre::RiqJingle,
                pan,
                0.34,
            ),
            role: LoopVoiceRole::Percussion,
        });
    }

    for bar_idx in 0..8_u32 {
        let b = bar_idx as f32 * 4.0;
        let is_baladi = bar_idx >= 4;

        // Beat 0.0: deep warm DUM
        push_drum(
            &mut notes,
            beat,
            b,
            50.0,
            37.0,
            if is_baladi { 0.195 } else { 0.185 },
            -0.12,
        );
        // Beat 0.5: tek in Maqsum, resonant second DUM in Baladi!
        if is_baladi {
            push_drum(&mut notes, beat, b + 0.5, 52.0, 39.0, 0.155, -0.06);
        } else {
            push_drum(&mut notes, beat, b + 0.5, 63.0, 55.0, 0.100, 0.16);
        }
        // Beat 1.0: crisp airy Riq jingle shimmer
        push_riq(&mut notes, beat, b + 1.0, 99.0, 0.055, 0.34);
        // Beat 1.5: crisp rim TEK
        push_drum(&mut notes, beat, b + 1.5, 64.0, 56.0, 0.115, 0.14);
        // Beat 2.0: warm mid-low DUM
        push_drum(&mut notes, beat, b + 2.0, 51.0, 38.0, 0.175, -0.10);
        // Beat 2.5: delicate Riq shimmer
        push_riq(&mut notes, beat, b + 2.5, 102.0, 0.050, 0.38);
        // Beat 3.0: bright rim TEK
        push_drum(&mut notes, beat, b + 3.0, 63.0, 55.0, 0.120, 0.16);

        // Phrase-ending darbuka turnaround fills on Bar 4 & Bar 8!
        if bar_idx == 3 || bar_idx == 7 {
            push_drum(&mut notes, beat, b + 3.25, 65.0, 57.0, 0.085, 0.20);
            push_drum(&mut notes, beat, b + 3.50, 63.0, 55.0, 0.105, 0.14);
            push_drum(&mut notes, beat, b + 3.75, 66.0, 58.0, 0.115, 0.22);
            push_riq(&mut notes, beat, b + 3.50, 101.0, 0.060, 0.34);
        } else {
            push_drum(&mut notes, beat, b + 3.50, 65.0, 57.0, 0.075, 0.20);
            push_riq(&mut notes, beat, b + 3.50, 100.0, 0.042, 0.32);
        }
    }

    RichMusicLoop::new(total_beats * beat, notes)
}

/// Desert victory: cheerful eastern march on OudPluck, sparkling Qanun, Riq zills & airy DesertFlute!
fn build_desert_victory_march() -> Vec<ScheduledNote> {
    let r = 62.0_f32; // D4
    let mut notes = vec![
        // Lively plucked Oud eastern fanfare phrase (D - F# - G - A - B - D5).
        ScheduledNote::new(0.00, 0.18, r, 0.54, Timbre::OudPluck, -0.18, 0.34),
        ScheduledNote::new(0.18, 0.16, r + 4.0, 0.56, Timbre::OudPluck, -0.10, 0.34),
        ScheduledNote::new(0.34, 0.16, r + 5.0, 0.54, Timbre::OudPluck, 0.02, 0.34),
        ScheduledNote::new(0.50, 0.22, r + 7.0, 0.62, Timbre::OudPluck, 0.12, 0.36),
        ScheduledNote::new(0.72, 0.18, r + 9.0, 0.58, Timbre::OudPluck, -0.08, 0.38),
        ScheduledNote::new(0.90, 0.22, r + 12.0, 0.66, Timbre::OudPluck, 0.08, 0.42),
        ScheduledNote::new(1.12, 0.72, r + 12.0, 0.64, Timbre::OudPluck, 0.0, 0.48),
        // Joyful singing DesertFlute counter-melody soaring above the oud.
        ScheduledNote::new(0.34, 0.20, r + 7.0, 0.44, Timbre::DesertFlute, 0.20, 0.44),
        ScheduledNote::new(0.54, 0.18, r + 9.0, 0.46, Timbre::DesertFlute, 0.24, 0.44),
        ScheduledNote::new(0.72, 0.20, r + 12.0, 0.50, Timbre::DesertFlute, 0.18, 0.46),
        ScheduledNote::new(0.92, 0.18, r + 14.0, 0.50, Timbre::DesertFlute, 0.14, 0.48),
        ScheduledNote::new(1.12, 0.74, r + 12.0, 0.56, Timbre::DesertFlute, 0.0, 0.52),
        ScheduledNote::new(1.12, 0.72, r + 4.0, 0.30, Timbre::OudPluck, -0.34, 0.48),
        ScheduledNote::new(1.12, 0.72, r + 7.0, 0.30, Timbre::OudPluck, 0.34, 0.48),
        // Sparkling Qanun triumphant eastern arpeggio flourish!
        ScheduledNote::new(0.90, 0.28, r + 4.0, 0.32, Timbre::Qanun, 0.26, 0.50),
        ScheduledNote::new(0.97, 0.28, r + 7.0, 0.34, Timbre::Qanun, 0.30, 0.50),
        ScheduledNote::new(1.04, 0.34, r + 12.0, 0.38, Timbre::Qanun, 0.34, 0.52),
        ScheduledNote::new(1.12, 0.68, r + 16.0, 0.40, Timbre::Qanun, 0.28, 0.56),
        // Warm soft bass foundation.
        ScheduledNote::new(0.00, 0.36, r - 12.0, 0.40, Timbre::SoftBass, 0.0, 0.15),
        ScheduledNote::new(0.50, 0.36, r - 5.0, 0.40, Timbre::SoftBass, 0.0, 0.15),
        ScheduledNote::new(1.12, 0.68, r - 12.0, 0.48, Timbre::SoftBass, 0.0, 0.18),
    ];

    // Sparkling eastern jingle bells & riq zills accenting the cheerful march rhythm!
    for &(t, midi, vel, pan) in &[
        (0.18_f32, r + 19.0, 0.24_f32, -0.35_f32),
        (0.50, r + 24.0, 0.26, 0.35),
        (0.72, r + 19.0, 0.22, -0.28),
        (0.90, r + 24.0, 0.28, 0.28),
        (1.12, r + 24.0, 0.32, -0.22),
        (1.22, r + 28.0, 0.26, 0.22),
    ] {
        notes.push(ScheduledNote::new(
            t,
            0.20,
            midi,
            vel,
            Timbre::MusicBoxBell,
            pan,
            0.52,
        ));
    }
    for &(t, pan) in &[
        (0.18_f32, -0.32_f32),
        (0.50, 0.32),
        (0.90, -0.28),
        (1.12, 0.28),
    ] {
        notes.push(ScheduledNote::new(
            t,
            0.09,
            101.0,
            0.20,
            Timbre::RiqJingle,
            pan,
            0.40,
        ));
    }

    // Lively eastern frame-drum / darbuka march rhythm (dum-tek-tek-dum-tek).
    for &(t, midi, vel) in &[
        (0.00_f32, 50.0_f32, 0.42_f32),
        (0.18, 60.0, 0.24),
        (0.34, 62.0, 0.22),
        (0.50, 50.0, 0.42),
        (0.72, 60.0, 0.28),
        (0.90, 62.0, 0.26),
        (1.12, 48.0, 0.48),
    ] {
        notes.push(ScheduledNote::new(
            t,
            0.13,
            midi,
            vel,
            Timbre::FrameDrum,
            0.0,
            0.20,
        ));
    }

    notes
}

/// Desert miss: soft, expressive minor descending phrase on DesertFlute with quiet Oud cushion.
fn build_desert_sad_melody() -> Vec<ScheduledNote> {
    let r = 62.0_f32; // D4 minor
    vec![
        ScheduledNote::new(0.00, 0.32, r + 7.0, 0.42, Timbre::DesertFlute, -0.08, 0.46),
        ScheduledNote::new(0.32, 0.28, r + 5.0, 0.38, Timbre::DesertFlute, 0.04, 0.46),
        ScheduledNote::new(0.60, 0.30, r + 3.0, 0.36, Timbre::DesertFlute, -0.04, 0.48),
        ScheduledNote::new(0.90, 0.24, r + 2.0, 0.32, Timbre::DesertFlute, 0.04, 0.50),
        ScheduledNote::new(1.14, 0.62, r, 0.34, Timbre::DesertFlute, 0.0, 0.54),
        // Quiet gentle OudPluck harmonic arpeggio underneath.
        ScheduledNote::new(0.00, 0.55, r - 12.0, 0.20, Timbre::OudPluck, -0.26, 0.44),
        ScheduledNote::new(0.32, 0.52, r - 5.0, 0.18, Timbre::OudPluck, 0.24, 0.46),
        ScheduledNote::new(0.90, 0.85, r - 12.0, 0.20, Timbre::OudPluck, 0.0, 0.50),
    ]
}

/// Railway victory: lively chug-a-chug wheel rhythm + triumphant double steam whistle!
fn build_railway_victory_march() -> Vec<ScheduledNote> {
    let mut notes = build_victory_march(67, Timbre::Marimba, Timbre::CastleBrass);
    // Double triumphant steam whistle toot-toot!
    notes.push(ScheduledNote::new(
        0.08,
        0.28,
        74.0,
        0.46,
        Timbre::SteamWhistle,
        -0.15,
        0.42,
    ));
    notes.push(ScheduledNote::new(
        0.46,
        0.48,
        79.0,
        0.52,
        Timbre::SteamWhistle,
        0.15,
        0.46,
    ));
    // Extra rhythmic wheel-clack pulse
    for i in 0..8 {
        let t = i as f32 * 0.18;
        notes.push(ScheduledNote::new(
            t,
            0.09,
            if i % 2 == 0 { 52.0 } else { 60.0 },
            0.28,
            Timbre::FrameDrum,
            0.0,
            0.16,
        ));
    }
    notes
}

/// Railway miss: slowing steam hiss + protracted descending locomotive whistle!
fn build_railway_sad_whistle() -> Vec<ScheduledNote> {
    vec![
        ScheduledNote::with_slide(
            0.05,
            1.15,
            74.0,
            65.0,
            0.46,
            Timbre::SteamWhistle,
            0.0,
            0.48,
        ),
        ScheduledNote::with_slide(
            0.00,
            0.35,
            92.0,
            82.0,
            0.24,
            Timbre::NoiseBrush,
            -0.20,
            0.30,
        ),
        ScheduledNote::with_slide(0.48, 0.45, 86.0, 74.0, 0.20, Timbre::NoiseBrush, 0.20, 0.34),
        ScheduledNote::new(0.05, 1.10, 55.0, 0.22, Timbre::WarmPad, 0.0, 0.42),
    ]
}

/// Sky Harbor victory: buoyant orchestral 3/4 waltz flourish on Harp, FeltPiano, Accordion,
/// soaring DesertFlute, warm ChamberStrings, and sunlit Celesta/MusicBoxBell chimes!
fn build_sky_harbor_waltz_victory() -> Vec<ScheduledNote> {
    let mut notes = Vec::with_capacity(34);

    // Shimmering ascending Cmaj9 harp wind-gust sweep
    for (i, &m) in [60.0_f32, 64.0, 67.0, 71.0, 74.0, 76.0].iter().enumerate() {
        notes.push(ScheduledNote::new(
            i as f32 * 0.055,
            0.60,
            m,
            0.30,
            Timbre::HarpPluck,
            -0.44 + i as f32 * 0.17,
            0.55,
        ));
    }

    // Soaring 3/4 waltz melody: E5 -> G5 -> C6 | B5 -> D6 -> C6!
    let melody: &[(f32, f32, f32)] = &[
        (0.06, 0.24, 76.0), // E5
        (0.30, 0.24, 79.0), // G5
        (0.54, 0.28, 84.0), // C6
        (0.82, 0.22, 83.0), // B5
        (1.04, 0.24, 86.0), // D6
        (1.28, 0.88, 84.0), // C6 triumphant apex
    ];
    for (i, &(t, dur, m)) in melody.iter().enumerate() {
        notes.push(ScheduledNote::new(
            t,
            dur,
            m - 12.0,
            0.40,
            Timbre::Accordion,
            -0.16,
            0.44,
        ));
        notes.push(ScheduledNote::new(
            t + 0.015,
            dur * 1.05,
            m,
            0.42,
            Timbre::DesertFlute,
            0.16,
            0.52,
        ));
        if i >= 2 {
            notes.push(ScheduledNote::new(
                t + 0.02,
                dur * 1.10,
                m - 12.0,
                0.28,
                Timbre::ChamberStrings,
                0.0,
                0.56,
            ));
        }
    }

    // Buoyant FeltPiano + SoftBass waltz accompaniment: C | G | Cmaj9
    notes.push(ScheduledNote::new(
        0.06,
        0.42,
        48.0,
        0.40,
        Timbre::SoftBass,
        -0.05,
        0.18,
    ));
    notes.push(ScheduledNote::new(
        0.30,
        0.34,
        64.0,
        0.26,
        Timbre::FeltPiano,
        -0.24,
        0.42,
    ));
    notes.push(ScheduledNote::new(
        0.54,
        0.34,
        67.0,
        0.26,
        Timbre::FeltPiano,
        0.24,
        0.42,
    ));
    notes.push(ScheduledNote::new(
        0.82,
        0.42,
        43.0,
        0.40,
        Timbre::SoftBass,
        0.05,
        0.18,
    ));
    notes.push(ScheduledNote::new(
        1.04,
        0.34,
        67.0,
        0.26,
        Timbre::FeltPiano,
        -0.20,
        0.44,
    ));
    notes.push(ScheduledNote::new(
        1.28,
        0.90,
        48.0,
        0.46,
        Timbre::SoftBass,
        0.0,
        0.20,
    ));

    // Warm sunlit Cmaj9 resolution chord & sparkling chimes
    for (i, &m) in [60.0_f32, 64.0, 67.0, 74.0].iter().enumerate() {
        notes.push(ScheduledNote::new(
            1.28 + i as f32 * 0.02,
            0.92,
            m,
            0.22,
            Timbre::FeltPiano,
            -0.30 + i as f32 * 0.20,
            0.52,
        ));
    }
    notes.push(ScheduledNote::new(
        1.30,
        0.95,
        88.0,
        0.28,
        Timbre::Celesta,
        0.28,
        0.66,
    ));
    notes.push(ScheduledNote::new(
        1.36,
        0.95,
        91.0,
        0.24,
        Timbre::MusicBoxBell,
        -0.28,
        0.68,
    ));
    notes.push(ScheduledNote::new(
        0.06,
        2.05,
        60.0,
        0.18,
        Timbre::WarmPad,
        0.0,
        0.54,
    ));

    notes
}

/// Japanese Garden victory: sparkling pentatonic Koto & bamboo Celesta flourish!
fn build_japanese_pentatonic_victory() -> Vec<ScheduledNote> {
    // D4, E4, F#4, A4, B4, D5, F#5
    let pitches = [62.0_f32, 64.0, 66.0, 69.0, 71.0, 74.0, 78.0];
    let mut notes = Vec::new();
    for (i, &p) in pitches.iter().enumerate() {
        let t = i as f32 * 0.14;
        notes.push(ScheduledNote::new(
            t,
            0.42,
            p,
            0.52,
            Timbre::Koto,
            (i as f32 - 3.0) * 0.12,
            0.45,
        ));
        if i >= 3 {
            notes.push(ScheduledNote::new(
                t + 0.05,
                0.55,
                p + 12.0,
                0.34,
                Timbre::Celesta,
                -(i as f32 - 3.0) * 0.14,
                0.58,
            ));
        }
    }
    notes.push(ScheduledNote::new(
        0.98,
        0.85,
        74.0,
        0.58,
        Timbre::Koto,
        0.0,
        0.52,
    ));
    notes.push(ScheduledNote::new(
        0.98,
        0.85,
        81.0,
        0.40,
        Timbre::Celesta,
        0.25,
        0.62,
    ));
    notes.push(ScheduledNote::new(
        0.00,
        0.90,
        50.0,
        0.30,
        Timbre::WarmPad,
        0.0,
        0.45,
    ));
    notes
}

/// Japanese Garden miss: soft rustling leaves + single deep resonant bronze Gong!
fn build_japanese_gong_sad() -> Vec<ScheduledNote> {
    vec![
        ScheduledNote::with_slide(
            0.00,
            0.55,
            96.0,
            88.0,
            0.24,
            Timbre::NoiseBrush,
            -0.25,
            0.40,
        ),
        ScheduledNote::new(0.18, 1.65, 42.0, 0.64, Timbre::Gong, 0.0, 0.62),
    ]
}

/// Rich 8-bar (16.0 second) 6/8 enchanting fairytale woodland composition in F Lydian / F Major:
/// - Airy harmonic WarmPad strings (Fmaj7 -> G6/F Lydian -> Dm9 -> Am7/C6 -> Bbmaj7 -> Am7 -> Gm7 -> C9sus4->C7)
/// - Swaying 6/8 acoustic pizzicato SoftBass foundation
/// - Continuous stereo Celtic Harp (HarpPluck) arpeggio ripples & bar-8 turnaround glissando
/// - Sparkling Celesta A-theme & call-and-response soaring Woodland Flute (DesertFlute) B-theme
/// - Twinkling MusicBoxBell firefly chimes & whisper-soft fairy woodland pulse
fn build_fairy_forest_rich_loop() -> RichMusicLoop {
    // 6/8 flowing fairytale waltz-barcarolle: 6 eighth-notes per bar = 2.000 s/bar -> 8 bars = 16.0 s.
    const EIGHTH: f32 = 1.0 / 3.0; // 0.33333 s
    const TOTAL_EIGHTHS: f32 = 48.0; // 8 bars * 6 eighths = 16.000 s
    let mut notes = Vec::with_capacity(300);

    #[allow(clippy::too_many_arguments)]
    fn push_note(
        notes: &mut Vec<RichLoopNote>,
        role: LoopVoiceRole,
        eighth_pos: f32,
        dur_eighths: f32,
        midi: f32,
        vel: f32,
        timbre: Timbre,
        pan: f32,
        rev: f32,
    ) {
        notes.push(RichLoopNote {
            note: ScheduledNote::new(
                eighth_pos * EIGHTH,
                dur_eighths * EIGHTH,
                midi,
                vel,
                timbre,
                pan,
                rev,
            ),
            role,
        });
    }

    // -----------------------------------------------------------------------
    // 1. Airy Woodland WarmPad Harmony (8 bars, gentle stereo spread)
    // -----------------------------------------------------------------------
    let pad_chords: &[(f32, f32, [f32; 3])] = &[
        (0.0, 5.85, [53.0, 60.0, 64.0]),  // Bar 1: Fmaj7 (F3, C4, E4)
        (6.0, 5.85, [55.0, 59.0, 64.0]),  // Bar 2: G6 Lydian (G3, B3, E4) — magical #4 wonder!
        (12.0, 5.85, [50.0, 57.0, 64.0]), // Bar 3: Dm9 (D3, A3, E4)
        (18.0, 5.85, [57.0, 60.0, 67.0]), // Bar 4: Am7 (A3, C4, G4)
        (24.0, 5.85, [58.0, 62.0, 65.0]), // Bar 5: Bbmaj7 (Bb3, D4, F4) — warm B-section bloom!
        (30.0, 5.85, [57.0, 60.0, 64.0]), // Bar 6: Am7 (A3, C4, E4)
        (36.0, 5.85, [55.0, 58.0, 62.0]), // Bar 7: Gm7 (G3, Bb3, D4)
        (42.0, 2.90, [48.0, 58.0, 65.0]), // Bar 8a: C9sus4 (C3, Bb3, F4)
        (45.0, 2.90, [48.0, 55.0, 64.0]), // Bar 8b: C7/E (C3, G3, E4) -> seamless resolve to F!
    ];
    for &(start_e, dur_e, chord) in pad_chords {
        for (i, &midi) in chord.iter().enumerate() {
            let pan = (i as f32 - 1.0) * 0.42;
            let vel = if i == 2 { 0.048 } else { 0.058 };
            push_note(
                &mut notes,
                LoopVoiceRole::Pad,
                start_e,
                dur_e,
                midi,
                vel,
                Timbre::WarmPad,
                pan,
                0.62,
            );
        }
    }

    // -----------------------------------------------------------------------
    // 2. Swaying 6/8 Acoustic Woodland Pizzicato Bass (SoftBass)
    // -----------------------------------------------------------------------
    let bass_bars: &[(f32, f32, f32)] = &[
        (0.0, 41.0, 48.0),  // Bar 1: F2 -> C3
        (6.0, 43.0, 50.0),  // Bar 2: G2 -> D3
        (12.0, 50.0, 45.0), // Bar 3: D3 -> A2
        (18.0, 45.0, 48.0), // Bar 4: A2 -> C3
        (24.0, 46.0, 41.0), // Bar 5: Bb2 -> F2
        (30.0, 45.0, 52.0), // Bar 6: A2 -> E3
        (36.0, 43.0, 50.0), // Bar 7: G2 -> D3
        (42.0, 48.0, 48.0), // Bar 8: C3 -> C3
    ];
    for &(bar_e, b1, b4) in bass_bars {
        push_note(
            &mut notes,
            LoopVoiceRole::Bass,
            bar_e,
            2.6,
            b1,
            0.16,
            Timbre::SoftBass,
            0.0,
            0.16,
        );
        push_note(
            &mut notes,
            LoopVoiceRole::Bass,
            bar_e + 3.0,
            2.4,
            b4,
            0.12,
            Timbre::SoftBass,
            0.0,
            0.16,
        );
    }

    // -----------------------------------------------------------------------
    // 3. Flowing Celtic Harp Arpeggios rippling gently across the stereo glade (HarpPluck)
    // -----------------------------------------------------------------------
    let harp_bars: &[(f32, [f32; 6])] = &[
        (0.0, [53.0, 60.0, 65.0, 69.0, 64.0, 60.0]), // Bar 1: Fmaj7
        (6.0, [55.0, 62.0, 67.0, 71.0, 69.0, 62.0]), // Bar 2: G6 Lydian (B4 shimmer!)
        (12.0, [50.0, 57.0, 62.0, 65.0, 69.0, 64.0]), // Bar 3: Dm9
        (18.0, [57.0, 60.0, 64.0, 67.0, 72.0, 67.0]), // Bar 4: Am7 -> C
        (24.0, [58.0, 62.0, 65.0, 69.0, 74.0, 69.0]), // Bar 5: Bbmaj7
        (30.0, [57.0, 60.0, 64.0, 69.0, 72.0, 67.0]), // Bar 6: Am7
        (36.0, [55.0, 58.0, 62.0, 65.0, 70.0, 65.0]), // Bar 7: Gm7
        (42.0, [48.0, 55.0, 60.0, 65.0, 64.0, 67.0]), // Bar 8: C9sus4 -> C
    ];
    for &(bar_e, arp) in harp_bars {
        for (i, &midi) in arp.iter().enumerate() {
            let pan = -0.34 + (i as f32 / 5.0) * 0.68;
            let vel = if i == 0 {
                0.175
            } else if i == 3 {
                0.150
            } else {
                0.125
            };
            push_note(
                &mut notes,
                LoopVoiceRole::Ostinato,
                bar_e + i as f32,
                2.2,
                midi,
                vel,
                Timbre::HarpPluck,
                pan,
                0.52,
            );
        }
    }

    // -----------------------------------------------------------------------
    // 4. Sparkling Celesta Fairytale Melody (A-section Bars 1–4 + reprise Bars 7–8)
    // -----------------------------------------------------------------------
    let celesta_melody: &[(f32, f32, f32, f32)] = &[
        // Bar 1 (Fmaj7): C5 - A4 - F4 -> A4 - C5
        (0.0, 1.8, 72.0, 0.21),
        (2.0, 1.0, 69.0, 0.17),
        (3.0, 1.8, 65.0, 0.18),
        (5.0, 1.0, 69.0, 0.17),
        // Bar 2 (G6 Lydian): B4 (Lydian magic!) - D5 - E5 - D5
        (6.0, 1.9, 71.0, 0.21),
        (8.0, 1.0, 74.0, 0.18),
        (9.0, 1.9, 76.0, 0.22),
        (11.0, 1.0, 74.0, 0.17),
        // Bar 3 (Dm9): C5 - A4 - F4 - G4 - A4
        (12.0, 1.8, 72.0, 0.20),
        (14.0, 1.0, 69.0, 0.17),
        (15.0, 1.0, 65.0, 0.16),
        (16.0, 1.0, 67.0, 0.17),
        (17.0, 1.0, 69.0, 0.18),
        // Bar 4 (Am7 -> C6): G4 -> E4 (gentle phrase breath)
        (18.0, 2.8, 67.0, 0.19),
        (21.0, 2.4, 64.0, 0.16),
        // Bar 5–6 light twinkling Celesta counter-echoes beneath the Flute!
        (27.0, 1.6, 81.0, 0.13), // A5
        (29.0, 1.2, 77.0, 0.12), // F5
        (33.0, 1.8, 79.0, 0.13), // G5
        // Bar 7 (Gm7): Bb4 - D5 - C5 - A4 - G4
        (36.0, 1.8, 70.0, 0.20),
        (38.0, 1.0, 74.0, 0.19),
        (39.0, 1.4, 72.0, 0.18),
        (40.5, 0.75, 69.0, 0.16),
        (41.25, 0.75, 67.0, 0.16),
        // Bar 8 (C9sus4 -> C7): A4 -> G4 -> E4 -> C5 pickup!
        (42.0, 1.8, 69.0, 0.19),
        (44.0, 1.0, 67.0, 0.17),
        (45.0, 2.2, 64.0, 0.18),
    ];
    for &(pos, dur, midi, vel) in celesta_melody {
        let pan = -0.14 + (pos * 0.19).sin() * 0.16;
        push_note(
            &mut notes,
            LoopVoiceRole::Melody,
            pos,
            dur,
            midi,
            vel,
            Timbre::Celesta,
            pan,
            0.58,
        );
    }

    // -----------------------------------------------------------------------
    // 5. Singing Woodland Flute B-Section Answer (Bars 5–8 + gentle Bar 2 echo)
    // -----------------------------------------------------------------------
    let flute_phrase: &[(f32, f32, f32, f32)] = &[
        // Soft sunlit echo in Bar 2
        (9.0, 2.4, 76.0, 0.11),
        // Soaring B-section lyrical melody (Bars 5–6: Bbmaj7 -> Am7)
        (24.0, 1.9, 74.0, 0.18), // D5
        (26.0, 1.0, 77.0, 0.19), // F5
        (27.0, 1.9, 76.0, 0.20), // E5
        (29.0, 1.0, 74.0, 0.17), // D5
        (30.0, 2.6, 72.0, 0.20), // C5
        (33.0, 1.6, 69.0, 0.17), // A4
        (34.5, 1.4, 72.0, 0.17), // C5
        // Warm duet resolution in Bars 7–8 (Gm7 -> C7)
        (36.0, 2.8, 70.0, 0.16), // Bb4
        (39.0, 2.6, 69.0, 0.15), // A4
        (42.0, 2.8, 67.0, 0.16), // G4
        (45.0, 2.5, 67.0, 0.14), // G4 -> blends into Fmaj7!
    ];
    for &(pos, dur, midi, vel) in flute_phrase {
        push_note(
            &mut notes,
            LoopVoiceRole::Melody,
            pos,
            dur,
            midi,
            vel,
            Timbre::DesertFlute,
            0.18,
            0.54,
        );
    }

    // -----------------------------------------------------------------------
    // 6. Firefly Music-Box Chimes & Turnaround Harp Sparkle (Sparkle role)
    // -----------------------------------------------------------------------
    let chimes: &[(f32, f32, f32)] = &[
        (4.5, 76.0, 0.30),   // Bar 1 firefly chime E5
        (10.5, 83.0, -0.32), // Bar 2 high B5 Lydian twinkle
        (16.5, 81.0, 0.28),  // Bar 3 A5 twinkle
        (22.5, 79.0, -0.26), // Bar 4 G5 twinkle
        (28.5, 81.0, 0.34),  // Bar 5 A5
        (34.5, 84.0, -0.34), // Bar 6 C6
        (40.5, 77.0, 0.28),  // Bar 7 F5
    ];
    for &(pos, midi, pan) in chimes {
        push_note(
            &mut notes,
            LoopVoiceRole::Sparkle,
            pos,
            2.2,
            midi,
            0.095,
            Timbre::MusicBoxBell,
            pan,
            0.66,
        );
    }
    // Delicate ascending fairytale harp glissando in Bar 8 leading straight back to Bar 1 Fmaj7!
    let gliss = [60.0_f32, 64.0, 67.0, 69.0, 72.0, 76.0];
    for (gi, &m) in gliss.iter().enumerate() {
        push_note(
            &mut notes,
            LoopVoiceRole::Sparkle,
            45.2 + gi as f32 * 0.42,
            1.6,
            m,
            0.11 + gi as f32 * 0.008,
            Timbre::HarpPluck,
            -0.38 + gi as f32 * 0.15,
            0.62,
        );
    }

    // -----------------------------------------------------------------------
    // 7. Whisper-Soft Fairy Woodland Pulse (Percussion — naturally dims at night)
    // -----------------------------------------------------------------------
    for bar in 0..8 {
        let b = (bar * 6) as f32;
        // Soft warm woodland heartbeat on bar downbeat.
        push_note(
            &mut notes,
            LoopVoiceRole::Percussion,
            b,
            0.45,
            41.0,
            0.065,
            Timbre::FrameDrum,
            0.0,
            0.22,
        );
        // Tiny dewy fairy chime-shaker accent on beat 4.
        push_note(
            &mut notes,
            LoopVoiceRole::Percussion,
            b + 3.0,
            0.25,
            88.0,
            0.036,
            Timbre::RiqJingle,
            if bar % 2 == 0 { 0.32 } else { -0.32 },
            0.35,
        );
    }

    RichMusicLoop::new(TOTAL_EIGHTHS * EIGHTH, notes)
}

/// Fairy Forest victory: radiant ascending Celtic Harp glissando + joyful Celesta & Flute fairytale fanfare!
fn build_fairy_forest_victory_march() -> Vec<ScheduledNote> {
    let mut notes = Vec::with_capacity(28);
    // Sparkling ascending F Lydian harp sweep (F4 -> G4 -> A4 -> C5 -> E5 -> F5)
    for (i, &m) in [65.0_f32, 67.0, 69.0, 72.0, 76.0, 77.0].iter().enumerate() {
        notes.push(ScheduledNote::new(
            i as f32 * 0.065,
            0.55,
            m,
            0.34,
            Timbre::HarpPluck,
            -0.42 + i as f32 * 0.17,
            0.56,
        ));
    }
    // Joyful celesta & woodland flute fairytale melody
    let lead: &[(f32, f32, f32)] = &[
        (0.18, 0.24, 72.0), // C5
        (0.42, 0.22, 74.0), // D5
        (0.64, 0.24, 76.0), // E5
        (0.88, 0.30, 77.0), // F5
        (1.18, 0.24, 81.0), // A5
        (1.42, 0.85, 77.0), // F5 home glow!
    ];
    for &(t, dur, m) in lead {
        notes.push(ScheduledNote::new(
            t,
            dur,
            m,
            0.52,
            Timbre::Celesta,
            -0.10,
            0.55,
        ));
        notes.push(ScheduledNote::new(
            t + 0.02,
            dur,
            m - 12.0,
            0.30,
            Timbre::DesertFlute,
            0.16,
            0.48,
        ));
    }
    // Warm Fmaj7 chord bloom + high fairy bell sparkle on climax
    notes.push(ScheduledNote::new(
        0.0,
        0.90,
        53.0,
        0.24,
        Timbre::WarmPad,
        -0.25,
        0.50,
    ));
    notes.push(ScheduledNote::new(
        0.90,
        1.20,
        53.0,
        0.28,
        Timbre::WarmPad,
        0.25,
        0.55,
    ));
    notes.push(ScheduledNote::new(
        1.42,
        0.85,
        41.0,
        0.42,
        Timbre::SoftBass,
        0.0,
        0.18,
    ));
    notes.push(ScheduledNote::new(
        1.44,
        0.90,
        84.0,
        0.32,
        Timbre::MusicBoxBell,
        0.28,
        0.68,
    ));
    notes.push(ScheduledNote::new(
        1.52,
        0.85,
        81.0,
        0.28,
        Timbre::HarpPluck,
        -0.28,
        0.62,
    ));
    notes
}

/// Fairy Forest miss: gentle sympathetic minor Celtic Harp arpeggio & soft Celesta sigh.
fn build_fairy_forest_harp_sad() -> Vec<ScheduledNote> {
    vec![
        ScheduledNote::new(0.00, 0.55, 72.0, 0.40, Timbre::HarpPluck, -0.26, 0.54),
        ScheduledNote::new(0.22, 0.55, 69.0, 0.36, Timbre::HarpPluck, -0.08, 0.54),
        ScheduledNote::new(0.44, 0.55, 65.0, 0.34, Timbre::HarpPluck, 0.10, 0.56),
        ScheduledNote::new(0.66, 0.85, 62.0, 0.32, Timbre::HarpPluck, 0.26, 0.60),
        ScheduledNote::new(0.70, 0.90, 69.0, 0.26, Timbre::Celesta, 0.0, 0.62),
        ScheduledNote::new(0.00, 1.35, 50.0, 0.18, Timbre::WarmPad, 0.0, 0.54),
    ]
}

/// Spaceport miss: soft descending electronic synth chime.
fn build_spaceport_synth_sad() -> Vec<ScheduledNote> {
    vec![
        ScheduledNote::with_slide(0.00, 0.42, 72.0, 67.0, 0.40, Timbre::SynthLead, -0.15, 0.45),
        ScheduledNote::with_slide(0.42, 0.52, 67.0, 60.0, 0.36, Timbre::SynthLead, 0.15, 0.48),
        ScheduledNote::new(0.00, 0.95, 48.0, 0.22, Timbre::WarmPad, 0.0, 0.45),
    ]
}

/// Rich 8-bar (16.0 second) 3/4 luminous underwater barcarolle-waltz in G Major / E minor:
/// - Warm oceanic WarmPad strings (Gmaj7 -> Em9 -> Cmaj7 -> D6/D7 -> Em7 -> Bm7 -> Cmaj7/Am7 -> Dsus4/D7)
/// - Buoyant 3/4 swaying SoftBass foundation
/// - Rippling stereo HarpPluck water arpeggios every bar + Bar-8 bubble glissando turnaround
/// - Singing silky Vibraphone A-theme & airy Flute + Celesta B-section duet
/// - Crystalline MusicBoxBell rising-bubble chimes & whisper-soft aquatic pulse
fn build_aquarium_rich_loop() -> RichMusicLoop {
    // 3/4 waltz-barcarolle at 90 BPM: 6 eighth-notes per bar = 2.000 s/bar -> 8 bars = 16.000 s.
    const EIGHTH: f32 = 1.0 / 3.0;
    const TOTAL_EIGHTHS: f32 = 48.0;
    let mut notes = Vec::with_capacity(280);

    #[allow(clippy::too_many_arguments)]
    fn push_note(
        notes: &mut Vec<RichLoopNote>,
        role: LoopVoiceRole,
        eighth_pos: f32,
        dur_eighths: f32,
        midi: f32,
        vel: f32,
        timbre: Timbre,
        pan: f32,
        rev: f32,
    ) {
        notes.push(RichLoopNote {
            note: ScheduledNote::new(
                eighth_pos * EIGHTH,
                dur_eighths * EIGHTH,
                midi,
                vel,
                timbre,
                pan,
                rev,
            ),
            role,
        });
    }

    // 1. Lush oceanic WarmPad chords across all 8 bars.
    let pad_chords: &[(f32, f32, [f32; 3])] = &[
        (0.0, 5.85, [55.0, 62.0, 66.0]),  // Bar 1: Gmaj7 (G3, D4, F#4)
        (6.0, 5.85, [52.0, 59.0, 66.0]),  // Bar 2: Em9 (E3, B3, F#4)
        (12.0, 5.85, [48.0, 55.0, 59.0]), // Bar 3: Cmaj7 (C3, G3, B3)
        (18.0, 2.90, [50.0, 57.0, 64.0]), // Bar 4a: D6 (D3, A3, E4)
        (21.0, 2.90, [50.0, 57.0, 60.0]), // Bar 4b: D7 (D3, A3, C4)
        (24.0, 5.85, [52.0, 59.0, 62.0]), // Bar 5: Em7 (E3, B3, D4) — B-section lift!
        (30.0, 5.85, [59.0, 62.0, 66.0]), // Bar 6: Bm7 (B3, D4, F#4)
        (36.0, 2.90, [48.0, 55.0, 64.0]), // Bar 7a: Cmaj7 (C3, G3, E4)
        (39.0, 2.90, [57.0, 60.0, 64.0]), // Bar 7b: Am7 (A3, C4, E4)
        (42.0, 2.90, [50.0, 55.0, 62.0]), // Bar 8a: Dsus4 (D3, G3, D4)
        (45.0, 2.90, [50.0, 54.0, 60.0]), // Bar 8b: D7 (D3, F#3, C4) -> home to Gmaj7!
    ];
    for &(start_e, dur_e, chord) in pad_chords {
        for (i, &midi) in chord.iter().enumerate() {
            let pan = (i as f32 - 1.0) * 0.40;
            let vel = if i == 2 { 0.044 } else { 0.056 };
            push_note(
                &mut notes,
                LoopVoiceRole::Pad,
                start_e,
                dur_e,
                midi,
                vel,
                Timbre::WarmPad,
                pan,
                0.62,
            );
        }
    }

    // 2. Buoyant 3/4 swaying SoftBass foundation.
    let bass_bars: &[(f32, f32, f32)] = &[
        (0.0, 43.0, 50.0),  // Bar 1: G2 -> D3
        (6.0, 40.0, 47.0),  // Bar 2: E2 -> B2
        (12.0, 48.0, 43.0), // Bar 3: C3 -> G2
        (18.0, 50.0, 45.0), // Bar 4: D3 -> A2
        (24.0, 40.0, 47.0), // Bar 5: E2 -> B2
        (30.0, 47.0, 42.0), // Bar 6: B2 -> F#2
        (36.0, 48.0, 45.0), // Bar 7: C3 -> A2
        (42.0, 50.0, 45.0), // Bar 8: D3 -> A2
    ];
    for &(bar_e, b1, b4) in bass_bars {
        push_note(
            &mut notes,
            LoopVoiceRole::Bass,
            bar_e,
            2.7,
            b1,
            0.165,
            Timbre::SoftBass,
            0.0,
            0.16,
        );
        push_note(
            &mut notes,
            LoopVoiceRole::Bass,
            bar_e + 3.0,
            2.3,
            b4,
            0.12,
            Timbre::SoftBass,
            0.0,
            0.16,
        );
    }

    // 3. Rippling stereo HarpPluck water arpeggios every bar (6 eighth-notes).
    let harp_bars: &[(f32, [f32; 6])] = &[
        (0.0, [55.0, 62.0, 67.0, 71.0, 66.0, 62.0]), // Bar 1: Gmaj7
        (6.0, [52.0, 59.0, 64.0, 67.0, 71.0, 66.0]), // Bar 2: Em9
        (12.0, [48.0, 55.0, 60.0, 64.0, 67.0, 64.0]), // Bar 3: Cmaj7
        (18.0, [50.0, 57.0, 62.0, 66.0, 69.0, 62.0]), // Bar 4: D6 -> D7
        (24.0, [52.0, 59.0, 62.0, 67.0, 71.0, 67.0]), // Bar 5: Em7
        (30.0, [59.0, 62.0, 66.0, 69.0, 74.0, 66.0]), // Bar 6: Bm7
        (36.0, [48.0, 55.0, 64.0, 57.0, 60.0, 64.0]), // Bar 7: Cmaj7 -> Am7
        (42.0, [50.0, 55.0, 62.0, 57.0, 60.0, 66.0]), // Bar 8: Dsus4 -> D7
    ];
    for &(bar_e, arp) in harp_bars {
        for (i, &midi) in arp.iter().enumerate() {
            let pan = -0.36 + (i as f32 / 5.0) * 0.72;
            let vel = if i == 0 {
                0.175
            } else if i == 3 {
                0.145
            } else {
                0.118
            };
            push_note(
                &mut notes,
                LoopVoiceRole::Ostinato,
                bar_e + i as f32,
                2.4,
                midi,
                vel,
                Timbre::HarpPluck,
                pan,
                0.56,
            );
        }
    }

    // 4. Singing silky Vibraphone melody (A-section Bars 1–4 & reprise Bars 7–8).
    let vibe_melody: &[(f32, f32, f32, f32)] = &[
        // Bar 1 (Gmaj7): D5 - B4 - G4 -> B4 - D5
        (0.0, 2.0, 74.0, 0.22),
        (2.0, 1.0, 71.0, 0.18),
        (3.0, 2.0, 67.0, 0.19),
        (5.0, 1.0, 71.0, 0.17),
        // Bar 2 (Em9): F#5 - E5 - B4 - D5
        (6.0, 2.0, 78.0, 0.21),
        (8.0, 1.0, 76.0, 0.19),
        (9.0, 2.0, 71.0, 0.18),
        (11.0, 1.0, 74.0, 0.18),
        // Bar 3 (Cmaj7): E5 - G5 - F#5 - E5 - D5
        (12.0, 1.9, 76.0, 0.21),
        (14.0, 1.0, 79.0, 0.20),
        (15.0, 1.0, 78.0, 0.18),
        (16.0, 1.0, 76.0, 0.17),
        (17.0, 1.0, 74.0, 0.18),
        // Bar 4 (D6 -> D7): A4 -> F#4 breathing cadence
        (18.0, 2.8, 69.0, 0.20),
        (21.0, 2.4, 66.0, 0.17),
        // Soft counter-harmonies in Bars 5–6 under the Flute duet
        (27.0, 2.4, 74.0, 0.12),
        (33.0, 2.4, 78.0, 0.12),
        // Bar 7 (Cmaj7 -> Am7): G5 - E5 - C5 -> E5 - D5
        (36.0, 1.9, 79.0, 0.21),
        (38.0, 1.0, 76.0, 0.19),
        (39.0, 1.4, 72.0, 0.18),
        (40.5, 0.75, 76.0, 0.17),
        (41.25, 0.75, 74.0, 0.17),
        // Bar 8 (Dsus4 -> D7): C5 - B4 - A4 (resolving cleanly into Bar 1 D5/G!)
        (42.0, 1.9, 72.0, 0.20),
        (44.0, 1.0, 71.0, 0.18),
        (45.0, 2.4, 69.0, 0.19),
    ];
    for &(pos, dur, midi, vel) in vibe_melody {
        let pan = -0.16 + (pos * 0.17).sin() * 0.14;
        push_note(
            &mut notes,
            LoopVoiceRole::Melody,
            pos,
            dur,
            midi,
            vel,
            Timbre::Vibraphone,
            pan,
            0.58,
        );
    }

    // 5. Soaring lyrical Flute & Celesta duet in Section B (Bars 5–8).
    let flute_phrase: &[(f32, f32, f32, f32)] = &[
        (24.0, 2.0, 79.0, 0.18), // G5
        (26.0, 1.0, 78.0, 0.19), // F#5
        (27.0, 2.0, 76.0, 0.20), // E5
        (29.0, 1.0, 74.0, 0.18), // D5
        (30.0, 2.6, 78.0, 0.20), // F#5
        (33.0, 1.6, 74.0, 0.17), // D5
        (34.5, 1.4, 71.0, 0.17), // B4
        (36.0, 2.8, 76.0, 0.16), // E5
        (39.0, 2.6, 72.0, 0.15), // C5
        (42.0, 2.8, 71.0, 0.16), // B4
        (45.0, 2.5, 69.0, 0.14), // A4
    ];
    for &(pos, dur, midi, vel) in flute_phrase {
        push_note(
            &mut notes,
            LoopVoiceRole::Melody,
            pos,
            dur,
            midi,
            vel,
            Timbre::DesertFlute,
            0.18,
            0.54,
        );
        push_note(
            &mut notes,
            LoopVoiceRole::Sparkle,
            pos + 0.08,
            dur * 0.72,
            midi + 12.0,
            vel * 0.42,
            Timbre::Celesta,
            -0.22,
            0.66,
        );
    }

    // 6. Crystalline rising-bubble MusicBoxBell chimes & Bar-8 harp cascade turnaround.
    let bubbles: &[(f32, f32, f32)] = &[
        (4.5, 79.0, 0.32),   // G5
        (10.5, 83.0, -0.30), // B5
        (16.5, 84.0, 0.28),  // C6
        (22.5, 81.0, -0.28), // A5
        (28.5, 86.0, 0.34),  // D6
        (34.5, 83.0, -0.32), // B5
        (40.5, 81.0, 0.28),  // A5
    ];
    for &(pos, midi, pan) in bubbles {
        push_note(
            &mut notes,
            LoopVoiceRole::Sparkle,
            pos,
            2.2,
            midi,
            0.095,
            Timbre::MusicBoxBell,
            pan,
            0.68,
        );
    }
    // Delicate ascending bubbly harp sweep leading smoothly into Bar 1 Gmaj7.
    for (gi, &m) in [62.0_f32, 66.0, 69.0, 72.0, 74.0, 79.0].iter().enumerate() {
        push_note(
            &mut notes,
            LoopVoiceRole::Sparkle,
            45.2 + gi as f32 * 0.42,
            1.6,
            m,
            0.105 + gi as f32 * 0.008,
            Timbre::HarpPluck,
            -0.38 + gi as f32 * 0.15,
            0.62,
        );
    }

    // 7. Gentle aquatic heartbeat & shimmer pulse (fades smoothly at night).
    for bar in 0..8 {
        let b = (bar * 6) as f32;
        push_note(
            &mut notes,
            LoopVoiceRole::Percussion,
            b,
            0.45,
            43.0,
            0.058,
            Timbre::FrameDrum,
            0.0,
            0.26,
        );
        push_note(
            &mut notes,
            LoopVoiceRole::Percussion,
            b + 3.0,
            0.25,
            91.0,
            0.032,
            Timbre::RiqJingle,
            if bar % 2 == 0 { 0.30 } else { -0.30 },
            0.38,
        );
    }

    RichMusicLoop::new(TOTAL_EIGHTHS * EIGHTH, notes)
}

/// Aquarium victory: sparkling ascending bubble cascade on Harp & Celesta + joyful Vibraphone/Flute G Major fanfare!
fn build_aquarium_victory_march() -> Vec<ScheduledNote> {
    let mut notes = Vec::with_capacity(28);
    // Ascending G Major bubbly harp sweep (G4 -> B4 -> D5 -> F#5 -> G5 -> B5)
    for (i, &m) in [67.0_f32, 71.0, 74.0, 78.0, 79.0, 83.0].iter().enumerate() {
        notes.push(ScheduledNote::new(
            i as f32 * 0.065,
            0.55,
            m,
            0.34,
            Timbre::HarpPluck,
            -0.42 + i as f32 * 0.17,
            0.56,
        ));
    }
    let lead: &[(f32, f32, f32)] = &[
        (0.18, 0.24, 74.0), // D5
        (0.42, 0.22, 76.0), // E5
        (0.64, 0.24, 78.0), // F#5
        (0.88, 0.30, 79.0), // G5
        (1.18, 0.24, 83.0), // B5
        (1.42, 0.90, 79.0), // G5 home sparkle!
    ];
    for &(t, dur, m) in lead {
        notes.push(ScheduledNote::new(
            t,
            dur,
            m,
            0.52,
            Timbre::Vibraphone,
            -0.10,
            0.55,
        ));
        notes.push(ScheduledNote::new(
            t + 0.02,
            dur,
            m - 12.0,
            0.30,
            Timbre::DesertFlute,
            0.16,
            0.48,
        ));
        notes.push(ScheduledNote::new(
            t + 0.04,
            dur * 0.75,
            m + 12.0,
            0.20,
            Timbre::Celesta,
            0.22,
            0.62,
        ));
    }
    notes.push(ScheduledNote::new(
        0.0,
        0.90,
        55.0,
        0.24,
        Timbre::WarmPad,
        -0.25,
        0.50,
    ));
    notes.push(ScheduledNote::new(
        0.90,
        1.25,
        55.0,
        0.28,
        Timbre::WarmPad,
        0.25,
        0.55,
    ));
    notes.push(ScheduledNote::new(
        1.42,
        0.90,
        43.0,
        0.42,
        Timbre::SoftBass,
        0.0,
        0.18,
    ));
    notes.push(ScheduledNote::new(
        1.46,
        0.95,
        86.0,
        0.32,
        Timbre::MusicBoxBell,
        0.28,
        0.68,
    ));
    notes
}

/// Aquarium miss: gentle rippling minor Vibraphone & Harp descent with warm fading cushion.
fn build_aquarium_sad_melody() -> Vec<ScheduledNote> {
    vec![
        ScheduledNote::new(0.00, 0.55, 74.0, 0.40, Timbre::Vibraphone, -0.22, 0.56),
        ScheduledNote::new(0.24, 0.55, 71.0, 0.36, Timbre::HarpPluck, -0.06, 0.54),
        ScheduledNote::new(0.48, 0.55, 67.0, 0.34, Timbre::Vibraphone, 0.10, 0.56),
        ScheduledNote::new(0.72, 0.90, 64.0, 0.32, Timbre::HarpPluck, 0.24, 0.62),
        ScheduledNote::new(0.74, 0.95, 71.0, 0.24, Timbre::Celesta, 0.0, 0.64),
        ScheduledNote::new(0.00, 1.40, 52.0, 0.18, Timbre::WarmPad, 0.0, 0.56),
    ]
}

/// Rich 8-bar (16.0 second) 4/4 royal medieval castle composition in G Major / E minor (120 BPM):
/// - Warm hall WarmPad strings (G | D/F# | Em7 | Cmaj7 | G | D | Am7 | D7)
/// - Buoyant walking medieval SoftBass foundation
/// - Interlocking stereo LutePluck & HarpPluck arpeggios + bar-8 harp flourish turnaround
/// - Noble CastleBrass A-section melody & soaring pure DesertFlute + Celesta B-section duet
/// - Delicate FrameDrum minstrel pulse & rare MusicBoxBell tower-clock chimes
fn build_castle_rich_loop() -> RichMusicLoop {
    const BEAT: f32 = 0.5; // 120 BPM -> 32 beats = 16.0 s exact seamless loop!
    const TOTAL_BEATS: f32 = 32.0;

    let mut notes = Vec::with_capacity(220);

    let push_note = |notes: &mut Vec<RichLoopNote>,
                     role: LoopVoiceRole,
                     beat_pos: f32,
                     dur_beats: f32,
                     midi: f32,
                     vel: f32,
                     timbre: Timbre,
                     pan: f32,
                     reverb: f32| {
        notes.push(RichLoopNote {
            note: ScheduledNote::new(
                beat_pos * BEAT,
                dur_beats * BEAT,
                midi,
                vel,
                timbre,
                pan,
                reverb,
            ),
            role,
        });
    };

    // 8-bar harmonic progression: (bass_midi, chord_triad_and_color, arp_pattern_6)
    let bars: &[(f32, [f32; 3], [f32; 6])] = &[
        // Bar 1: G Major
        (
            43.0,
            [55.0, 59.0, 62.0],
            [55.0, 59.0, 62.0, 67.0, 62.0, 59.0],
        ),
        // Bar 2: D/F#
        (
            42.0,
            [54.0, 57.0, 62.0],
            [54.0, 57.0, 62.0, 66.0, 62.0, 57.0],
        ),
        // Bar 3: Em7
        (
            40.0,
            [55.0, 59.0, 64.0],
            [52.0, 55.0, 59.0, 62.0, 59.0, 55.0],
        ),
        // Bar 4: Cmaj7
        (
            48.0,
            [55.0, 60.0, 64.0],
            [48.0, 55.0, 59.0, 64.0, 59.0, 55.0],
        ),
        // Bar 5: G Major (Section B lift)
        (
            43.0,
            [55.0, 59.0, 62.0],
            [55.0, 62.0, 67.0, 71.0, 67.0, 62.0],
        ),
        // Bar 6: D Major
        (
            50.0,
            [54.0, 57.0, 62.0],
            [50.0, 57.0, 62.0, 66.0, 62.0, 57.0],
        ),
        // Bar 7: Am7
        (
            45.0,
            [55.0, 60.0, 64.0],
            [52.0, 57.0, 60.0, 64.0, 60.0, 57.0],
        ),
        // Bar 8: D7 resolution back to G Major
        (
            50.0,
            [54.0, 57.0, 60.0],
            [50.0, 54.0, 57.0, 60.0, 62.0, 66.0],
        ),
    ];

    for (bar_idx, &(bass, chord, arp)) in bars.iter().enumerate() {
        let b = bar_idx as f32 * 4.0;

        // 1. Warm royal hall string pad cushion.
        for (i, &c) in chord.iter().enumerate() {
            let pan = -0.34 + i as f32 * 0.34;
            push_note(
                &mut notes,
                LoopVoiceRole::Pad,
                b,
                3.85,
                c,
                0.085,
                Timbre::WarmPad,
                pan,
                0.60,
            );
        }

        // 2. Buoyant medieval walking bass (beats 0, 2, gentle pickup on 3.5).
        push_note(
            &mut notes,
            LoopVoiceRole::Bass,
            b,
            1.35,
            bass,
            0.24,
            Timbre::SoftBass,
            -0.06,
            0.16,
        );
        push_note(
            &mut notes,
            LoopVoiceRole::Bass,
            b + 2.0,
            1.10,
            bass + 7.0,
            0.19,
            Timbre::SoftBass,
            0.06,
            0.16,
        );
        if bar_idx == 3 || bar_idx == 7 {
            push_note(
                &mut notes,
                LoopVoiceRole::Bass,
                b + 3.0,
                0.85,
                bass + 5.0,
                0.17,
                Timbre::SoftBass,
                0.0,
                0.18,
            );
        }

        // 3. Interlocking stereo LutePluck & HarpPluck accompaniment.
        for (i, &m) in arp.iter().enumerate() {
            let offset = i as f32 * 0.66;
            if offset < 3.9 {
                let is_lute = i % 2 == 0;
                push_note(
                    &mut notes,
                    LoopVoiceRole::Ostinato,
                    b + offset,
                    1.05,
                    m + if is_lute { 0.0 } else { 12.0 },
                    if is_lute { 0.145 } else { 0.115 },
                    if is_lute {
                        Timbre::LutePluck
                    } else {
                        Timbre::HarpPluck
                    },
                    if is_lute { -0.32 } else { 0.32 },
                    0.46,
                );
            }
        }

        // Extra eighth-note courtly lute sparkle on beats 0.5 and 2.5.
        push_note(
            &mut notes,
            LoopVoiceRole::Ostinato,
            b + 0.5,
            0.65,
            chord[2] + 12.0,
            0.095,
            Timbre::LutePluck,
            -0.18,
            0.42,
        );
        push_note(
            &mut notes,
            LoopVoiceRole::Ostinato,
            b + 2.5,
            0.65,
            chord[1] + 12.0,
            0.090,
            Timbre::HarpPluck,
            0.22,
            0.46,
        );

        // 4. Delicate FrameDrum minstrel dance pulse.
        push_note(
            &mut notes,
            LoopVoiceRole::Percussion,
            b,
            0.35,
            45.0,
            0.095,
            Timbre::FrameDrum,
            0.0,
            0.22,
        );
        push_note(
            &mut notes,
            LoopVoiceRole::Percussion,
            b + 2.0,
            0.28,
            52.0,
            0.072,
            Timbre::FrameDrum,
            0.10,
            0.20,
        );
        if bar_idx >= 4 {
            push_note(
                &mut notes,
                LoopVoiceRole::Percussion,
                b + 3.0,
                0.24,
                57.0,
                0.055,
                Timbre::FrameDrum,
                -0.14,
                0.22,
            );
        }
    }

    // 5. Section A (Bars 1–4): Noble, warm CastleBrass courtly melody in pure G Major.
    let brass_a: &[(f32, f32, f32, f32)] = &[
        (0.0, 1.0, 67.0, 0.16),   // G4
        (1.0, 0.85, 71.0, 0.17),  // B4
        (2.0, 1.6, 74.0, 0.19),   // D5
        (4.0, 0.9, 74.0, 0.17),   // D5
        (5.0, 0.85, 78.0, 0.17),  // F#5
        (6.0, 1.6, 69.0, 0.18),   // A4
        (8.0, 0.9, 71.0, 0.17),   // B4
        (9.0, 0.85, 74.0, 0.18),  // D5
        (10.0, 1.5, 76.0, 0.19),  // E5
        (12.0, 1.0, 72.0, 0.17),  // C5
        (13.0, 0.85, 71.0, 0.16), // B4
        (14.0, 1.6, 69.0, 0.17),  // A4
    ];
    for (i, &(pos, dur, midi, vel)) in brass_a.iter().enumerate() {
        push_note(
            &mut notes,
            LoopVoiceRole::Melody,
            pos,
            dur,
            midi,
            vel,
            Timbre::CastleBrass,
            if i % 2 == 0 { -0.08 } else { 0.08 },
            0.48,
        );
    }

    // 6. Section B (Bars 5–8): Soaring pure DesertFlute & Celesta royal promenade!
    let flute_b: &[(f32, f32, f32, f32)] = &[
        (16.0, 1.35, 79.0, 0.20), // G5
        (17.5, 0.45, 78.0, 0.17), // F#5
        (18.0, 1.6, 74.0, 0.20),  // D5
        (20.0, 1.0, 78.0, 0.19),  // F#5
        (21.0, 0.9, 76.0, 0.18),  // E5
        (22.0, 1.6, 74.0, 0.19),  // D5
        (24.0, 1.0, 76.0, 0.19),  // E5
        (25.0, 0.9, 72.0, 0.18),  // C5
        (26.0, 1.6, 71.0, 0.18),  // B4
        (28.0, 1.2, 69.0, 0.19),  // A4
        (29.5, 0.5, 71.0, 0.18),  // B4
        (30.0, 1.5, 74.0, 0.19),  // D5 -> resolves cleanly to G4/G5 at Bar 1!
    ];
    for &(pos, dur, midi, vel) in flute_b {
        push_note(
            &mut notes,
            LoopVoiceRole::Melody,
            pos,
            dur,
            midi,
            vel,
            Timbre::DesertFlute,
            0.12,
            0.52,
        );
        push_note(
            &mut notes,
            LoopVoiceRole::Sparkle,
            pos + 0.06,
            dur * 0.70,
            midi + 12.0,
            vel * 0.34,
            Timbre::Celesta,
            -0.20,
            0.62,
        );
    }

    // 7. Distant royal tower clock bell chimes & Bar-8 harp turnaround glissando.
    for &(pos, midi, pan) in &[
        (3.0, 79.0_f32, 0.34_f32),
        (11.0, 83.0, -0.34),
        (19.0, 86.0, 0.30),
        (27.0, 81.0, -0.30),
    ] {
        push_note(
            &mut notes,
            LoopVoiceRole::Sparkle,
            pos,
            1.6,
            midi,
            0.10,
            Timbre::MusicBoxBell,
            pan,
            0.68,
        );
    }
    for (i, &m) in [62.0_f32, 66.0, 69.0, 74.0, 78.0].iter().enumerate() {
        push_note(
            &mut notes,
            LoopVoiceRole::Sparkle,
            30.6 + i as f32 * 0.22,
            1.05,
            m,
            0.10 + i as f32 * 0.012,
            Timbre::HarpPluck,
            -0.36 + i as f32 * 0.18,
            0.58,
        );
    }

    RichMusicLoop::new(TOTAL_BEATS * BEAT, notes)
}

/// Castle victory: noble royal CastleBrass fanfare + sweeping Harp & Lute + celebratory tower chimes!
fn build_castle_victory_march() -> Vec<ScheduledNote> {
    let mut notes = Vec::with_capacity(28);
    // Ascending royal G Major harp sweep
    for (i, &m) in [55.0_f32, 59.0, 62.0, 67.0, 71.0, 74.0].iter().enumerate() {
        notes.push(ScheduledNote::new(
            i as f32 * 0.06,
            0.55,
            m,
            0.34,
            Timbre::HarpPluck,
            -0.42 + i as f32 * 0.16,
            0.52,
        ));
    }
    // Triumphant brass horn fanfare: G4 -> D5 -> G5 -> F#5 -> G5!
    let fanfare: &[(f32, f32, f32)] = &[
        (0.10, 0.22, 67.0),
        (0.32, 0.20, 71.0),
        (0.52, 0.24, 74.0),
        (0.76, 0.28, 79.0),
        (1.04, 0.18, 78.0),
        (1.22, 0.92, 79.0),
    ];
    for &(t, dur, m) in fanfare {
        notes.push(ScheduledNote::new(
            t,
            dur,
            m,
            0.48,
            Timbre::CastleBrass,
            -0.08,
            0.50,
        ));
        notes.push(ScheduledNote::new(
            t + 0.02,
            dur * 0.85,
            m - 12.0,
            0.30,
            Timbre::LutePluck,
            0.18,
            0.42,
        ));
    }
    // Royal marching snare/kettle pulse + final bell chord.
    for i in 0..6 {
        notes.push(ScheduledNote::new(
            i as f32 * 0.22,
            0.14,
            if i % 2 == 0 { 43.0 } else { 50.0 },
            0.22,
            Timbre::FrameDrum,
            0.0,
            0.22,
        ));
    }
    notes.push(ScheduledNote::new(
        1.24,
        1.0,
        83.0,
        0.30,
        Timbre::MusicBoxBell,
        0.26,
        0.66,
    ));
    notes.push(ScheduledNote::new(
        1.26,
        1.0,
        86.0,
        0.28,
        Timbre::Celesta,
        -0.26,
        0.66,
    ));
    notes.push(ScheduledNote::new(
        1.22,
        0.92,
        43.0,
        0.42,
        Timbre::SoftBass,
        0.0,
        0.18,
    ));
    notes.push(ScheduledNote::new(
        0.0,
        2.0,
        55.0,
        0.22,
        Timbre::WarmPad,
        0.0,
        0.50,
    ));
    notes
}

/// Castle miss: gentle minstrel minor descent on LutePluck, warm fading hall pad, and quiet bell.
fn build_castle_sad_melody() -> Vec<ScheduledNote> {
    vec![
        ScheduledNote::new(0.00, 0.48, 74.0, 0.42, Timbre::LutePluck, -0.18, 0.52),
        ScheduledNote::new(0.28, 0.48, 71.0, 0.38, Timbre::HarpPluck, 0.06, 0.52),
        ScheduledNote::new(0.56, 0.52, 67.0, 0.36, Timbre::LutePluck, -0.06, 0.54),
        ScheduledNote::new(0.86, 0.92, 64.0, 0.34, Timbre::HarpPluck, 0.16, 0.60),
        ScheduledNote::new(0.88, 0.95, 76.0, 0.20, Timbre::MusicBoxBell, 0.22, 0.64),
        ScheduledNote::new(0.00, 1.45, 52.0, 0.18, Timbre::WarmPad, 0.0, 0.54),
    ]
}

/// Rich 16-bar (24.0 second) 3/4 storybook orchestral waltz in C Major for Sky Harbor:
/// Inspired by timeless animated sky-waltz cinema with 4 distinct emotional chapters:
/// - Section A  (Bars  1–4,  0.0– 6.0s): "Departure from the Cloud Pier" — intimate FeltPiano waltz,
///   singing Parisian Accordion theme, descending bass (Cmaj7 -> G/B -> Am7 -> Em7/G), Harp breezes
/// - Section A' (Bars  5–8,  6.0–12.0s): "Rising Through Sunlit Clouds" — Accordion & pure DesertFlute
///   call-and-response duet, warm ChamberStrings bloom, Vibraphone shimmer & Harp turnaround glissando
/// - Section B  (Bars  9–12, 12.0–18.0s): "Soaring Above the Cloud Sea" (Climax) — flowing 6-eighth
///   FeltPiano wind arpeggios, sweeping ChamberStrings + high DesertFlute melody, Lydian Fmaj7(#11)
///   and luminous E7/G# -> Am9 emotional lift
/// - Section C  (Bars 13–16, 18.0–24.0s): "Dreamy Homecoming" — tender pedal-bass cadence
///   (Dm7/F -> magical Fm6 -> C/G -> G9sus4->G7) with MusicBoxBell & Celesta starlight and a
///   silky Harp + Accordion pickup leading seamlessly back into Bar 1
fn build_sky_harbor_rich_loop() -> RichMusicLoop {
    const BEAT: f32 = 0.5; // 120 BPM in 3/4 -> 1.5 s per bar, 16 bars = 48 beats = 24.0 s exact!
    const TOTAL_BEATS: f32 = 48.0;

    let mut notes = Vec::with_capacity(420);

    let push_note = |notes: &mut Vec<RichLoopNote>,
                     role: LoopVoiceRole,
                     beat_pos: f32,
                     dur_beats: f32,
                     midi: f32,
                     vel: f32,
                     timbre: Timbre,
                     pan: f32,
                     reverb: f32| {
        notes.push(RichLoopNote {
            note: ScheduledNote::new(
                beat_pos * BEAT,
                dur_beats * BEAT,
                midi,
                vel,
                timbre,
                pan,
                reverb,
            ),
            role,
        });
    };

    // 16-bar harmonic architecture:
    // (bass_midi, pad_triad, piano_flowing_6_eighths)
    // Carefully voiced so every split bar (G9sus4->G7, Em7->E7/G#) has zero semitone clashes!
    let bars: &[(f32, [f32; 3], [f32; 6])] = &[
        // --- Section A (Bars 0..3): Departure from the Cloud Pier ---
        // Bar 0: Cmaj7
        (
            48.0,
            [52.0, 55.0, 59.0],
            [48.0, 55.0, 64.0, 67.0, 71.0, 67.0],
        ),
        // Bar 1: G/B
        (
            47.0,
            [50.0, 55.0, 59.0],
            [47.0, 55.0, 62.0, 67.0, 71.0, 67.0],
        ),
        // Bar 2: Am7
        (
            45.0,
            [52.0, 55.0, 60.0],
            [45.0, 52.0, 60.0, 64.0, 67.0, 64.0],
        ),
        // Bar 3: Em7/G
        (
            43.0,
            [52.0, 55.0, 59.0],
            [43.0, 55.0, 62.0, 64.0, 67.0, 71.0],
        ),
        // --- Section A' (Bars 4..7): Rising Through Sunlit Clouds ---
        // Bar 4: Fmaj7
        (
            41.0,
            [53.0, 57.0, 60.0],
            [41.0, 53.0, 60.0, 64.0, 69.0, 64.0],
        ),
        // Bar 5: C/E
        (
            40.0,
            [52.0, 55.0, 60.0],
            [40.0, 52.0, 60.0, 64.0, 67.0, 64.0],
        ),
        // Bar 6: Dm9
        (
            38.0,
            [53.0, 57.0, 60.0],
            [50.0, 57.0, 60.0, 64.0, 69.0, 64.0],
        ),
        // Bar 7: G9sus4 -> G7 (neutral D-G-F pad avoids C/B clash)
        (
            43.0,
            [50.0, 55.0, 65.0],
            [43.0, 50.0, 60.0, 65.0, 59.0, 67.0],
        ),
        // --- Section B (Bars 8..11): Climax — Soaring Above the Cloud Sea ---
        // Bar 8: Fmaj7(#11)
        (
            41.0,
            [53.0, 57.0, 60.0],
            [53.0, 60.0, 64.0, 69.0, 72.0, 69.0],
        ),
        // Bar 9: G6
        (
            43.0,
            [55.0, 59.0, 62.0],
            [55.0, 62.0, 67.0, 71.0, 74.0, 71.0],
        ),
        // Bar 10: Em7 (beats 0..2) -> E7/G# (beat 2..3; neutral E-B-D pad avoids G/G# clash)
        (
            40.0,
            [52.0, 59.0, 62.0],
            [52.0, 59.0, 64.0, 67.0, 56.0, 68.0],
        ),
        // Bar 11: Am9
        (
            45.0,
            [52.0, 57.0, 60.0],
            [57.0, 64.0, 67.0, 71.0, 72.0, 76.0],
        ),
        // --- Section C (Bars 12..15): Dreamy Homecoming & Seamless Turnaround ---
        // Bar 12: Dm7/F (pedal bass F!)
        (
            41.0,
            [50.0, 57.0, 60.0],
            [53.0, 57.0, 60.0, 62.0, 65.0, 69.0],
        ),
        // Bar 13: Fm6 (magical nostalgic storybook color: F-Ab-C-D!)
        (
            41.0,
            [53.0, 56.0, 60.0],
            [53.0, 60.0, 62.0, 65.0, 68.0, 72.0],
        ),
        // Bar 14: C/G
        (
            43.0,
            [52.0, 55.0, 60.0],
            [55.0, 60.0, 64.0, 67.0, 72.0, 67.0],
        ),
        // Bar 15: G9sus4 -> G7 (airy cadence back into Cmaj7)
        (
            43.0,
            [50.0, 55.0, 65.0],
            [43.0, 55.0, 62.0, 65.0, 62.0, 71.0],
        ),
    ];

    for (bar_idx, &(bass, pad, arp)) in bars.iter().enumerate() {
        let b = bar_idx as f32 * 3.0;
        let is_climax = (8..=11).contains(&bar_idx);
        let is_section_a_prime = (4..=7).contains(&bar_idx);
        let is_section_c = bar_idx >= 12;

        // 1. Airy sky-cushion WarmPad (gentler in A, fuller in B, tapers softly on Bar 15 for wrap).
        let pad_vel = if is_climax {
            0.072
        } else if is_section_a_prime || is_section_c {
            0.062
        } else {
            0.052
        };
        let pad_dur = if bar_idx == 15 { 2.45 } else { 2.85 };
        for (i, &c) in pad.iter().enumerate() {
            let pan = -0.36 + i as f32 * 0.36;
            push_note(
                &mut notes,
                LoopVoiceRole::Pad,
                b,
                pad_dur,
                c,
                pad_vel,
                Timbre::WarmPad,
                pan,
                0.62,
            );
        }

        // 2. Warm pizzicato SoftBass waltz anchor + expressive passing bass steps.
        let bass_vel = if is_climax { 0.23 } else { 0.195 };
        if bar_idx == 10 {
            // Bar 10: Em7 -> E7/G# bass climb!
            push_note(
                &mut notes,
                LoopVoiceRole::Bass,
                b,
                1.85,
                bass,
                bass_vel,
                Timbre::SoftBass,
                -0.04,
                0.16,
            );
            push_note(
                &mut notes,
                LoopVoiceRole::Bass,
                b + 2.0,
                0.95,
                44.0,
                bass_vel * 0.95,
                Timbre::SoftBass,
                0.04,
                0.18,
            );
        } else if bar_idx == 11 {
            // Bar 11: Am9 -> passing G2 down to F2 (Dm7/F)!
            push_note(
                &mut notes,
                LoopVoiceRole::Bass,
                b,
                1.85,
                bass,
                bass_vel,
                Timbre::SoftBass,
                -0.04,
                0.16,
            );
            push_note(
                &mut notes,
                LoopVoiceRole::Bass,
                b + 2.0,
                0.95,
                43.0,
                bass_vel * 0.86,
                Timbre::SoftBass,
                0.04,
                0.16,
            );
        } else {
            let dur = if bar_idx == 15 { 2.30 } else { 2.45 };
            push_note(
                &mut notes,
                LoopVoiceRole::Bass,
                b,
                dur,
                bass,
                bass_vel,
                Timbre::SoftBass,
                -0.04,
                0.16,
            );
            // Gentle fifth-lift heartbeat on beat 2 in A' and B for graceful waltz sway.
            if is_section_a_prime || is_climax {
                push_note(
                    &mut notes,
                    LoopVoiceRole::Bass,
                    b + 2.0,
                    0.85,
                    bass + 7.0,
                    bass_vel * 0.52,
                    Timbre::SoftBass,
                    0.06,
                    0.18,
                );
            }
        }

        // 3. Expressive FeltPiano accompaniment:
        //    - Sections A, A' & Bar 14-15: classic storybook waltz "Oom - Pah - Pah" with rolled grace
        //    - Section B (Climax) & Bars 12-13: flowing 6-eighth wind-swept arpeggios!
        if is_climax || bar_idx == 12 || bar_idx == 13 {
            for (step_i, &m) in arp.iter().enumerate() {
                let offset = step_i as f32 * 0.5;
                let accent = match step_i {
                    0 => 1.15,
                    3 => 1.02,
                    _ => 0.84,
                };
                let pan = -0.30 + (step_i as f32 / 5.0) * 0.56;
                push_note(
                    &mut notes,
                    LoopVoiceRole::Ostinato,
                    b + offset,
                    0.95,
                    m,
                    (if is_climax { 0.105 } else { 0.092 }) * accent,
                    Timbre::FeltPiano,
                    pan,
                    0.48,
                );
            }
        } else {
            // Beat 0: warm low-mid root anchor
            push_note(
                &mut notes,
                LoopVoiceRole::Ostinato,
                b,
                1.35,
                arp[0],
                0.105,
                Timbre::FeltPiano,
                -0.24,
                0.42,
            );
            push_note(
                &mut notes,
                LoopVoiceRole::Ostinato,
                b + 0.04,
                1.15,
                arp[1],
                0.085,
                Timbre::FeltPiano,
                -0.14,
                0.44,
            );
            // Beat 1: rolled upper waltz chord ("Pah")
            push_note(
                &mut notes,
                LoopVoiceRole::Ostinato,
                b + 1.0,
                0.90,
                arp[2],
                0.088,
                Timbre::FeltPiano,
                -0.06,
                0.46,
            );
            push_note(
                &mut notes,
                LoopVoiceRole::Ostinato,
                b + 1.04,
                0.90,
                arp[3],
                0.082,
                Timbre::FeltPiano,
                0.12,
                0.46,
            );
            // Beat 2: lighter floating chord ("Pah")
            push_note(
                &mut notes,
                LoopVoiceRole::Ostinato,
                b + 2.0,
                0.85,
                arp[4],
                0.078,
                Timbre::FeltPiano,
                0.18,
                0.48,
            );
            push_note(
                &mut notes,
                LoopVoiceRole::Ostinato,
                b + 2.04,
                0.85,
                arp[5],
                0.072,
                Timbre::FeltPiano,
                0.28,
                0.48,
            );
        }

        // 4. Stereo HarpPluck breezes & silky wind-gust waves (varied per section).
        match bar_idx {
            1 | 3 | 5 => {
                // Delicate 3-note wind reply on beats 1.5, 2.0, 2.5
                for (i, &idx) in [2_usize, 3, 4].iter().enumerate() {
                    push_note(
                        &mut notes,
                        LoopVoiceRole::Ostinato,
                        b + 1.5 + i as f32 * 0.5,
                        1.05,
                        arp[idx] + 12.0,
                        0.080 + i as f32 * 0.008,
                        Timbre::HarpPluck,
                        0.20 + i as f32 * 0.12,
                        0.56,
                    );
                }
            }
            8 | 9 | 11 | 12 | 13 => {
                // Wide soaring stereo harp wave on beats 0.25, 1.0, 1.75, 2.5 during flight
                for (i, &idx) in [1_usize, 3, 4, 5].iter().enumerate() {
                    push_note(
                        &mut notes,
                        LoopVoiceRole::Ostinato,
                        b + 0.25 + i as f32 * 0.75,
                        1.25,
                        arp[idx] + if i >= 2 { 12.0 } else { 0.0 },
                        0.082,
                        Timbre::HarpPluck,
                        -0.38 + i as f32 * 0.25,
                        0.58,
                    );
                }
            }
            _ => {}
        }

        // 5. Tactful, airy FrameDrum waltz pulse (almost silent in A, buoyant in B, fades in C).
        if bar_idx >= 2 {
            let downbeat_vel = if is_climax {
                0.076
            } else if is_section_a_prime {
                0.060
            } else if is_section_c {
                0.048
            } else {
                0.044
            };
            push_note(
                &mut notes,
                LoopVoiceRole::Percussion,
                b,
                0.32,
                43.0,
                downbeat_vel,
                Timbre::FrameDrum,
                0.0,
                0.20,
            );
            if is_climax || bar_idx == 5 || bar_idx == 7 || bar_idx == 13 {
                push_note(
                    &mut notes,
                    LoopVoiceRole::Percussion,
                    b + 2.0,
                    0.22,
                    52.0,
                    downbeat_vel * 0.54,
                    Timbre::FrameDrum,
                    0.12,
                    0.22,
                );
            }
        }
    }

    // -------------------------------------------------------------------------
    // 6. SECTION A (Bars 0..3, beats 0..12): Singing Parisian Accordion Theme
    // -------------------------------------------------------------------------
    let acc_a: &[(f32, f32, f32, f32)] = &[
        (0.0, 1.40, 76.0, 0.165),  // E5
        (1.5, 0.48, 79.0, 0.145),  // G5
        (2.0, 0.96, 84.0, 0.178),  // C6 (lift!)
        (3.0, 1.40, 83.0, 0.170),  // B5
        (4.5, 0.48, 81.0, 0.145),  // A5
        (5.0, 0.96, 79.0, 0.160),  // G5
        (6.0, 0.95, 76.0, 0.158),  // E5
        (7.0, 0.95, 79.0, 0.165),  // G5
        (8.0, 0.96, 81.0, 0.172),  // A5
        (9.0, 1.85, 79.0, 0.168),  // G5 (floating breath)
        (11.0, 0.48, 76.0, 0.145), // E5 pickup
        (11.5, 0.48, 79.0, 0.155), // G5 pickup into A'
    ];
    for &(pos, dur, midi, vel) in acc_a {
        push_note(
            &mut notes,
            LoopVoiceRole::Melody,
            pos,
            dur,
            midi,
            vel,
            Timbre::Accordion,
            -0.12,
            0.46,
        );
    }

    // Gentle ChamberStrings inner warmth entering softly on Bar 2–3 to foreshadow lift.
    for &(pos, dur, midi, vel) in &[
        (6.0, 2.8, 64.0_f32, 0.068_f32), // E4
        (9.0, 2.8, 67.0, 0.072),         // G4
    ] {
        push_note(
            &mut notes,
            LoopVoiceRole::Pad,
            pos,
            dur,
            midi,
            vel,
            Timbre::ChamberStrings,
            0.24,
            0.58,
        );
    }

    // -------------------------------------------------------------------------
    // 7. SECTION A' (Bars 4..7, beats 12..24): Accordion & Pure Flute Duet
    // -------------------------------------------------------------------------
    let acc_ap: &[(f32, f32, f32, f32)] = &[
        (12.0, 1.40, 81.0, 0.168), // A5
        (13.5, 0.48, 79.0, 0.148), // G5
        (14.0, 0.96, 77.0, 0.158), // F5
        (15.0, 1.45, 76.0, 0.145), // E5 (warm harmony under Flute G5)
        (17.0, 0.95, 67.0, 0.135), // G4
        (18.0, 0.95, 74.0, 0.155), // D5
        (19.0, 0.95, 77.0, 0.162), // F5
        (20.0, 0.96, 81.0, 0.168), // A5
        (21.0, 1.85, 74.0, 0.148), // D5 (warm inner voice under Flute G5)
        (23.0, 0.95, 79.0, 0.152), // G5
    ];
    for &(pos, dur, midi, vel) in acc_ap {
        push_note(
            &mut notes,
            LoopVoiceRole::Melody,
            pos,
            dur,
            midi,
            vel,
            Timbre::Accordion,
            -0.18,
            0.46,
        );
    }

    let flute_ap: &[(f32, f32, f32, f32)] = &[
        (12.5, 1.25, 76.0, 0.140), // E5 gentle reply
        (14.0, 0.96, 81.0, 0.158), // A5 soaring answer
        (15.0, 1.40, 79.0, 0.180), // G5 takes the lead!
        (16.5, 0.48, 76.0, 0.155), // E5
        (17.0, 0.96, 72.0, 0.162), // C5
        (18.0, 0.95, 77.0, 0.160), // F5 duet in thirds
        (19.0, 0.95, 81.0, 0.168), // A5
        (20.0, 0.96, 84.0, 0.180), // C6
        (21.0, 1.40, 79.0, 0.175), // G5
        (22.5, 0.48, 81.0, 0.170), // A5
        (23.0, 0.98, 83.0, 0.185), // B5 leading into Climax C6!
    ];
    for &(pos, dur, midi, vel) in flute_ap {
        push_note(
            &mut notes,
            LoopVoiceRole::Melody,
            pos,
            dur,
            midi,
            vel,
            Timbre::DesertFlute,
            0.18,
            0.54,
        );
    }

    // ChamberStrings lush rising counterline across A'
    for &(pos, dur, midi, vel) in &[
        (12.0, 2.8, 69.0_f32, 0.088_f32), // A4
        (15.0, 2.8, 67.0, 0.088),         // G4
        (18.0, 2.8, 69.0, 0.095),         // A4
        (21.0, 1.9, 72.0, 0.092),         // C5 (G9sus4)
        (23.0, 0.95, 71.0, 0.098),        // B4 (G7 resolution!)
    ] {
        push_note(
            &mut notes,
            LoopVoiceRole::Pad,
            pos,
            dur,
            midi,
            vel,
            Timbre::ChamberStrings,
            0.0,
            0.58,
        );
    }

    // Bar 7 ascending Harp glissando launching into Section B!
    for (i, &m) in [62.0_f32, 67.0, 69.0, 71.0, 74.0, 79.0].iter().enumerate() {
        push_note(
            &mut notes,
            LoopVoiceRole::Sparkle,
            22.0 + i as f32 * 0.30,
            1.15,
            m,
            0.095 + i as f32 * 0.010,
            Timbre::HarpPluck,
            -0.40 + i as f32 * 0.16,
            0.58,
        );
    }

    // -------------------------------------------------------------------------
    // 8. SECTION B (Bars 8..11, beats 24..36): CLIMAX — Soaring Cloud-Sea Flight
    //    Sweeping ChamberStrings + high DesertFlute + lyrical Accordion counterpoint
    // -------------------------------------------------------------------------
    let climax_melody: &[(f32, f32, f32, f32)] = &[
        (24.0, 1.45, 84.0, 0.195), // C6 (Fmaj7#11 soaring lift!)
        (25.5, 0.48, 83.0, 0.175), // B5 (Lydian shimmer!)
        (26.0, 0.98, 81.0, 0.185), // A5
        (27.0, 1.45, 83.0, 0.190), // B5 (G6)
        (28.5, 0.48, 81.0, 0.170), // A5
        (29.0, 0.98, 79.0, 0.180), // G5
        (30.0, 1.45, 79.0, 0.182), // G5 (Em7)
        (31.5, 0.48, 81.0, 0.182), // A5
        (32.0, 0.98, 83.0, 0.198), // B5 (E7/G# luminous peak!)
        (33.0, 1.45, 84.0, 0.200), // C6 (Am9 triumphant warmth!)
        (34.5, 0.48, 83.0, 0.175), // B5
        (35.0, 0.98, 81.0, 0.180), // A5
    ];
    for &(pos, dur, midi, vel) in climax_melody {
        // High singing DesertFlute carries the sunlit crest
        push_note(
            &mut notes,
            LoopVoiceRole::Melody,
            pos,
            dur,
            midi,
            vel,
            Timbre::DesertFlute,
            0.14,
            0.56,
        );
        // Lush ChamberStrings double one octave below for cinematic Ghibli warmth
        push_note(
            &mut notes,
            LoopVoiceRole::Melody,
            pos,
            dur * 1.05,
            midi - 12.0,
            vel * 0.78,
            Timbre::ChamberStrings,
            -0.14,
            0.60,
        );
    }

    // Expressive Accordion harmonic counter-melody beneath the strings in Section B
    for &(pos, dur, midi, vel) in &[
        (24.0, 1.85, 76.0_f32, 0.120_f32), // E5
        (26.0, 0.95, 72.0, 0.115),         // C5
        (27.0, 1.85, 74.0, 0.120),         // D5
        (29.0, 0.95, 71.0, 0.115),         // B4
        (30.0, 1.85, 71.0, 0.122),         // B4
        (32.0, 0.98, 68.0, 0.138),         // G#4 (E7/G# signature color!)
        (33.0, 1.85, 72.0, 0.128),         // C5 (resolving G#->A/C warmth)
        (35.0, 0.95, 76.0, 0.120),         // E5
    ] {
        push_note(
            &mut notes,
            LoopVoiceRole::Ostinato,
            pos,
            dur,
            midi,
            vel,
            Timbre::Accordion,
            -0.24,
            0.48,
        );
    }

    // -------------------------------------------------------------------------
    // 9. SECTION C (Bars 12..15, beats 36..48): Dreamy Homecoming (Dm7/F -> Fm6 -> C/G -> G7)
    // -------------------------------------------------------------------------
    let acc_c: &[(f32, f32, f32, f32)] = &[
        (36.0, 1.40, 81.0, 0.165), // A5 (Dm7/F)
        (37.5, 0.48, 79.0, 0.148), // G5
        (38.0, 0.96, 77.0, 0.155), // F5
        (39.0, 1.45, 80.0, 0.172), // Ab5 (Fm6 magical wistful glow!)
        (40.5, 0.48, 79.0, 0.150), // G5
        (41.0, 0.96, 77.0, 0.156), // F5
        (42.0, 1.45, 79.0, 0.164), // G5 (C/G sunlit clarity!)
        (43.5, 0.48, 76.0, 0.145), // E5
        (44.0, 0.96, 72.0, 0.150), // C5
        (45.0, 1.40, 74.0, 0.152), // D5 (G9sus4->G7)
        (46.5, 0.48, 71.0, 0.138), // B4
        (47.0, 0.48, 67.0, 0.135), // G4
        (47.5, 0.48, 74.0, 0.148), // D5 -> silky step to E5 at beat 0.0!
    ];
    for &(pos, dur, midi, vel) in acc_c {
        push_note(
            &mut notes,
            LoopVoiceRole::Melody,
            pos,
            dur,
            midi,
            vel,
            Timbre::Accordion,
            -0.12,
            0.50,
        );
    }

    // Pure DesertFlute tender echo & octave halo in Section C
    for &(pos, dur, midi, vel) in &[
        (36.0, 1.40, 77.0_f32, 0.130_f32), // F5
        (38.0, 0.96, 74.0, 0.125),         // D5
        (39.0, 1.45, 72.0, 0.135),         // C5 (warm sixth below Ab5!)
        (41.0, 0.96, 74.0, 0.130),         // D5 (Fm6 color tone)
        (42.0, 1.85, 76.0, 0.142),         // E5
        (45.0, 1.40, 79.0, 0.130),         // G5
        (46.5, 1.25, 74.0, 0.118),         // D5 gentle fade into Bar 0
    ] {
        push_note(
            &mut notes,
            LoopVoiceRole::Melody,
            pos,
            dur,
            midi,
            vel,
            Timbre::DesertFlute,
            0.18,
            0.56,
        );
    }

    // Softly fading ChamberStrings sustain in Section C (Fm6 -> C/G glow)
    for &(pos, dur, midi, vel) in &[
        (36.0, 2.8, 69.0_f32, 0.082_f32), // A4
        (39.0, 2.8, 68.0, 0.088),         // Ab4 (pure heart-melting suspension!)
        (42.0, 2.8, 67.0, 0.080),         // G4
    ] {
        push_note(
            &mut notes,
            LoopVoiceRole::Pad,
            pos,
            dur,
            midi,
            vel,
            Timbre::ChamberStrings,
            0.0,
            0.62,
        );
    }

    // -------------------------------------------------------------------------
    // 10. SPARKLE & ATMOSPHERE: Vibraphone clouds, Celesta & MusicBoxBell starlight,
    //     and Bar-15 Harp turnaround leading seamlessly back into Bar 0!
    // -------------------------------------------------------------------------
    for &(pos, dur, midi, vel, pan) in &[
        (4.0, 1.8, 74.0_f32, 0.088_f32, -0.32_f32), // Bar 1 D5
        (16.0, 1.8, 72.0, 0.090, 0.30),             // Bar 5 C5
        (25.0, 1.9, 76.0, 0.095, -0.28),            // Bar 8 E5
        (34.0, 1.9, 76.0, 0.095, 0.28),             // Bar 11 E5
        (40.0, 1.8, 72.0, 0.092, -0.30),            // Bar 13 C5 (Fm6)
        (43.0, 1.8, 79.0, 0.090, 0.30),             // Bar 14 G5
    ] {
        push_note(
            &mut notes,
            LoopVoiceRole::Sparkle,
            pos,
            dur,
            midi,
            vel,
            Timbre::Vibraphone,
            pan,
            0.60,
        );
    }

    // Sunlit Celesta & MusicBoxBell sky-glints placed strictly on chord tones
    for &(pos, midi, timbre, pan) in &[
        (10.0, 83.0_f32, Timbre::Celesta, 0.34_f32), // Bar 3 B5
        (10.5, 86.0, Timbre::Celesta, -0.26),        // Bar 3 D6
        (11.0, 88.0, Timbre::MusicBoxBell, 0.22),    // Bar 3 E6
        (14.0, 88.0, Timbre::Celesta, -0.34),        // Bar 4 E6
        (20.0, 88.0, Timbre::MusicBoxBell, 0.34),    // Bar 6 E6
        (26.0, 88.0, Timbre::Celesta, 0.30),         // Bar 8 E6
        (28.0, 86.0, Timbre::Celesta, -0.32),        // Bar 9 D6
        (29.0, 91.0, Timbre::MusicBoxBell, 0.32),    // Bar 9 G6
        (33.5, 88.0, Timbre::Celesta, -0.28),        // Bar 11 E6
        (35.0, 84.0, Timbre::Celesta, 0.28),         // Bar 11 C6
        (39.5, 84.0, Timbre::MusicBoxBell, 0.30),    // Bar 13 C6 (Fm6 sparkle!)
        (41.0, 86.0, Timbre::Celesta, -0.30),        // Bar 13 D6 (Fm6 6th!)
        (44.0, 88.0, Timbre::Celesta, 0.26),         // Bar 14 E6
        (46.5, 86.0, Timbre::MusicBoxBell, -0.24),   // Bar 15 D6
    ] {
        push_note(
            &mut notes,
            LoopVoiceRole::Sparkle,
            pos,
            1.45,
            midi,
            0.088,
            timbre,
            pan,
            0.68,
        );
    }

    // Bar 15 silky Harp turnaround glissando (G7 -> Cmaj7 at 0.0 s)
    for (i, &m) in [67.0_f32, 71.0, 74.0, 77.0, 79.0].iter().enumerate() {
        push_note(
            &mut notes,
            LoopVoiceRole::Sparkle,
            46.0 + i as f32 * 0.36,
            1.10,
            m,
            0.090 + i as f32 * 0.008,
            Timbre::HarpPluck,
            -0.36 + i as f32 * 0.18,
            0.60,
        );
    }

    RichMusicLoop::new(TOTAL_BEATS * BEAT, notes)
}

/// Sky Harbor miss: gentle, warm encouraging waltz sigh on FeltPiano, Accordion, DesertFlute & Celesta
/// (like a hot-air balloon dipping softly into a cloud before rising again).
fn build_sky_harbor_sad_melody() -> Vec<ScheduledNote> {
    vec![
        // Gentle descending 3/4 sigh: G5 -> E5 -> D5 -> C5 over Am7 -> Fm6 -> C
        ScheduledNote::new(0.00, 0.42, 79.0, 0.36, Timbre::DesertFlute, 0.14, 0.54),
        ScheduledNote::new(0.00, 0.45, 72.0, 0.32, Timbre::Accordion, -0.14, 0.48),
        ScheduledNote::new(0.32, 0.42, 76.0, 0.34, Timbre::DesertFlute, 0.10, 0.54),
        ScheduledNote::new(0.32, 0.45, 69.0, 0.30, Timbre::FeltPiano, -0.22, 0.48),
        ScheduledNote::new(0.64, 0.46, 74.0, 0.32, Timbre::Accordion, -0.10, 0.52),
        ScheduledNote::new(0.64, 0.46, 68.0, 0.26, Timbre::FeltPiano, 0.18, 0.52),
        ScheduledNote::new(0.98, 0.88, 72.0, 0.34, Timbre::FeltPiano, 0.0, 0.58),
        ScheduledNote::new(1.00, 0.88, 76.0, 0.24, Timbre::DesertFlute, 0.18, 0.60),
        ScheduledNote::new(1.02, 0.90, 84.0, 0.18, Timbre::Celesta, -0.24, 0.66),
        ScheduledNote::new(0.00, 1.55, 57.0, 0.16, Timbre::WarmPad, 0.0, 0.56),
        ScheduledNote::new(0.64, 1.05, 53.0, 0.16, Timbre::ChamberStrings, 0.0, 0.56),
    ]
}

/// Rich 16-bar (24.0 second) 6/8 winter fairytale suite in E Major for North Pole:
/// Sparkling Nutcracker-meets-Aurora Borealis orchestration across 4 distinct chapters:
/// - Chapter A  (Bars  1–4,  0.0– 6.0s): "Dancing Snowflakes" — crystalline Celesta & MusicBoxBell
///   theme over gentle FeltPiano & HarpPluck 6/8 ripples and descending pizzicato bass
///   (Emaj7 -> B/D# -> C#m7 -> G#m7/B)
/// - Chapter A' (Bars  5–8,  6.0–12.0s): "Warm Igloo Hearth" — pure DesertFlute & Celesta duet,
///   warm ChamberStrings swell, velvety Vibraphone & Harp turnaround glissando
///   (Amaj7 -> E/G# -> F#m9 -> B9sus4->B7)
/// - Chapter B  (Bars  9–12, 12.0–18.0s): "Aurora Borealis Dance" (Climax) — sweeping ChamberStrings
///   and soaring DesertFlute with cascading stereo HarpPluck & CrystalChime glints over
///   Amaj7(#11) -> B6 -> G#m7->G#7/B# -> C#m9
/// - Chapter C  (Bars 13–16, 18.0–24.0s): "Starlit Polar Night" — tender pedal-bass cadence
///   (F#m7/A -> magical Am6 -> E/B -> B9sus4->B7) with CrystalChime & MusicBoxBell starlight
///   and a silky Harp + Celesta pickup looping seamlessly back into Bar 1
fn build_north_pole_rich_loop() -> RichMusicLoop {
    const EIGHTH: f32 = 0.25; // 6/8 -> 6 eighths = 1.5 s per bar, 16 bars = 96 eighths = 24.0 s exact!
    const TOTAL_EIGHTHS: f32 = 96.0;

    let mut notes = Vec::with_capacity(440);

    let push_note = |notes: &mut Vec<RichLoopNote>,
                     role: LoopVoiceRole,
                     eighth_pos: f32,
                     dur_eighths: f32,
                     midi: f32,
                     vel: f32,
                     timbre: Timbre,
                     pan: f32,
                     reverb: f32| {
        notes.push(RichLoopNote {
            note: ScheduledNote::new(
                eighth_pos * EIGHTH,
                dur_eighths * EIGHTH,
                midi,
                vel,
                timbre,
                pan,
                reverb,
            ),
            role,
        });
    };

    // 16-bar E Major 6/8 harmonic progression:
    // (bass_midi, pad_triad, 6_eighth_arpeggio)
    // Neutral pads on split bars (B9sus4->B7, G#m7->G#7/B#) avoid semitone rubs!
    let bars: &[(f32, [f32; 3], [f32; 6])] = &[
        // --- Chapter A (Bars 0..3): Dancing Snowflakes ---
        // Bar 0: Emaj7 (E G# B D#)
        (
            52.0,
            [56.0, 59.0, 63.0],
            [52.0, 59.0, 64.0, 68.0, 71.0, 68.0],
        ),
        // Bar 1: B/D# (D# F# B)
        (
            51.0,
            [54.0, 59.0, 63.0],
            [51.0, 59.0, 66.0, 71.0, 75.0, 71.0],
        ),
        // Bar 2: C#m7 (C# E G# B)
        (
            49.0,
            [56.0, 59.0, 64.0],
            [49.0, 56.0, 64.0, 68.0, 71.0, 68.0],
        ),
        // Bar 3: G#m7/B (B D# F# G#)
        (
            47.0,
            [56.0, 59.0, 63.0],
            [47.0, 54.0, 63.0, 68.0, 71.0, 68.0],
        ),
        // --- Chapter A' (Bars 4..7): Warm Igloo Hearth ---
        // Bar 4: Amaj7 (A C# E G#)
        (
            45.0,
            [57.0, 61.0, 64.0],
            [45.0, 57.0, 64.0, 68.0, 73.0, 68.0],
        ),
        // Bar 5: E/G# (G# B E)
        (
            44.0,
            [56.0, 59.0, 64.0],
            [44.0, 56.0, 64.0, 68.0, 71.0, 68.0],
        ),
        // Bar 6: F#m9 (F# A C# E G#)
        (
            42.0,
            [57.0, 61.0, 64.0],
            [54.0, 61.0, 64.0, 68.0, 73.0, 68.0],
        ),
        // Bar 7: B9sus4 -> B7 (neutral F#-B-A pad avoids E/D# rub)
        (
            47.0,
            [54.0, 59.0, 69.0],
            [47.0, 54.0, 64.0, 69.0, 63.0, 71.0],
        ),
        // --- Chapter B (Bars 8..11): Aurora Borealis Dance (Climax!) ---
        // Bar 8: Amaj7(#11) (A C# E G# D#)
        (
            45.0,
            [57.0, 61.0, 64.0],
            [57.0, 64.0, 68.0, 73.0, 76.0, 73.0],
        ),
        // Bar 9: B6 (B D# F# G#)
        (
            47.0,
            [59.0, 63.0, 66.0],
            [59.0, 66.0, 71.0, 75.0, 78.0, 75.0],
        ),
        // Bar 10: G#m7 (eighths 0..4) -> G#7/B# (eighths 4..6; neutral G#-D#-F# pad avoids B/C rub)
        (
            44.0,
            [56.0, 63.0, 66.0],
            [56.0, 63.0, 68.0, 71.0, 60.0, 72.0],
        ),
        // Bar 11: C#m9 (C# E G# B D#)
        (
            49.0,
            [56.0, 61.0, 64.0],
            [61.0, 68.0, 71.0, 75.0, 76.0, 80.0],
        ),
        // --- Chapter C (Bars 12..15): Starlit Polar Night ---
        // Bar 12: F#m7/A (pedal bass A!)
        (
            45.0,
            [54.0, 61.0, 64.0],
            [57.0, 61.0, 64.0, 66.0, 69.0, 73.0],
        ),
        // Bar 13: Am6 (magical polar starlight color: A C E F#!)
        (
            45.0,
            [57.0, 60.0, 64.0],
            [57.0, 64.0, 66.0, 69.0, 72.0, 76.0],
        ),
        // Bar 14: E/B (serene crystalline resolution)
        (
            47.0,
            [56.0, 59.0, 64.0],
            [59.0, 64.0, 68.0, 71.0, 76.0, 71.0],
        ),
        // Bar 15: B9sus4 -> B7 (delicate turnaround into Emaj7)
        (
            47.0,
            [54.0, 59.0, 69.0],
            [47.0, 59.0, 66.0, 69.0, 66.0, 75.0],
        ),
    ];

    for (bar_idx, &(bass, pad, arp)) in bars.iter().enumerate() {
        let e = bar_idx as f32 * 6.0;
        let is_climax = (8..=11).contains(&bar_idx);
        let is_ap = (4..=7).contains(&bar_idx);
        let is_c = bar_idx >= 12;

        // 1. Shimmering Arctic sky WarmPad cushion.
        let pad_vel = if is_climax {
            0.072
        } else if is_ap || is_c {
            0.060
        } else {
            0.048
        };
        let pad_dur = if bar_idx == 15 { 5.0 } else { 5.75 };
        for (i, &c) in pad.iter().enumerate() {
            let pan = -0.36 + i as f32 * 0.36;
            push_note(
                &mut notes,
                LoopVoiceRole::Pad,
                e,
                pad_dur,
                c,
                pad_vel,
                Timbre::WarmPad,
                pan,
                0.64,
            );
        }

        // 2. Buoyant 6/8 pizzicato SoftBass (beats 0 & 3, plus expressive passing bass in B).
        let bass_vel = if is_climax { 0.225 } else { 0.185 };
        if bar_idx == 10 {
            push_note(
                &mut notes,
                LoopVoiceRole::Bass,
                e,
                3.6,
                bass,
                bass_vel,
                Timbre::SoftBass,
                -0.05,
                0.16,
            );
            // B# (= C3, midi 48) leading smoothly up to C#3 (49)!
            push_note(
                &mut notes,
                LoopVoiceRole::Bass,
                e + 4.0,
                1.85,
                48.0,
                bass_vel * 0.94,
                Timbre::SoftBass,
                0.05,
                0.18,
            );
        } else if bar_idx == 11 {
            push_note(
                &mut notes,
                LoopVoiceRole::Bass,
                e,
                3.6,
                bass,
                bass_vel,
                Timbre::SoftBass,
                -0.05,
                0.16,
            );
            push_note(
                &mut notes,
                LoopVoiceRole::Bass,
                e + 4.0,
                1.85,
                47.0,
                bass_vel * 0.86,
                Timbre::SoftBass,
                0.05,
                0.16,
            );
        } else {
            let dur = if bar_idx == 15 { 4.5 } else { 3.2 };
            push_note(
                &mut notes,
                LoopVoiceRole::Bass,
                e,
                dur,
                bass,
                bass_vel,
                Timbre::SoftBass,
                -0.05,
                0.16,
            );
            if bar_idx != 15 {
                push_note(
                    &mut notes,
                    LoopVoiceRole::Bass,
                    e + 3.0,
                    2.6,
                    bass + 7.0,
                    bass_vel * 0.60,
                    Timbre::SoftBass,
                    0.06,
                    0.18,
                );
            }
        }

        // 3. Interlocking 6/8 FeltPiano & stereo HarpPluck snowfall ripples.
        for (step_i, &m) in arp.iter().enumerate() {
            let accent = match step_i {
                0 => 1.16,
                3 => 1.04,
                _ => 0.82,
            };
            let pan = -0.32 + (step_i as f32 / 5.0) * 0.64;
            if is_climax || bar_idx == 12 || bar_idx == 13 {
                // Full cascading FeltPiano + alternating upper HarpPluck waterfall!
                push_note(
                    &mut notes,
                    LoopVoiceRole::Ostinato,
                    e + step_i as f32,
                    2.0,
                    m,
                    (if is_climax { 0.098 } else { 0.086 }) * accent,
                    Timbre::FeltPiano,
                    pan * 0.85,
                    0.50,
                );
                if step_i % 2 == 1 {
                    push_note(
                        &mut notes,
                        LoopVoiceRole::Ostinato,
                        e + step_i as f32 + 0.08,
                        2.4,
                        m + 12.0,
                        0.082,
                        Timbre::HarpPluck,
                        -pan,
                        0.60,
                    );
                }
            } else {
                // Delicate Nutcracker-style alternating HarpPluck & FeltPiano snowflakes.
                let use_harp = step_i % 2 == 0;
                push_note(
                    &mut notes,
                    LoopVoiceRole::Ostinato,
                    e + step_i as f32,
                    2.1,
                    if use_harp && step_i >= 2 { m + 12.0 } else { m },
                    (if use_harp { 0.092 } else { 0.082 }) * accent,
                    if use_harp {
                        Timbre::HarpPluck
                    } else {
                        Timbre::FeltPiano
                    },
                    pan,
                    0.54,
                );
            }
        }

        // 4. Whisper-soft wintry FrameDrum & icy CrystalChime sleigh-pulse (fades gently at night).
        if bar_idx >= 2 {
            let p_vel = if is_climax {
                0.068
            } else if is_ap {
                0.054
            } else {
                0.042
            };
            push_note(
                &mut notes,
                LoopVoiceRole::Percussion,
                e,
                0.55,
                45.0,
                p_vel,
                Timbre::FrameDrum,
                0.0,
                0.22,
            );
            if is_climax || bar_idx == 5 || bar_idx == 7 || bar_idx == 13 {
                push_note(
                    &mut notes,
                    LoopVoiceRole::Percussion,
                    e + 3.0,
                    0.45,
                    52.0,
                    p_vel * 0.56,
                    Timbre::FrameDrum,
                    0.14,
                    0.24,
                );
            }
        }
    }

    // -------------------------------------------------------------------------
    // 5. CHAPTER A (Bars 0..3, eighths 0..24): Crystalline Celesta & MusicBoxBell Snowflakes
    // -------------------------------------------------------------------------
    let celesta_a: &[(f32, f32, f32, f32)] = &[
        (0.0, 2.8, 80.0, 0.165),  // G#5
        (3.0, 1.0, 83.0, 0.155),  // B5
        (4.0, 2.0, 88.0, 0.180),  // E6 (sparkling lift!)
        (6.0, 2.8, 87.0, 0.172),  // D#6
        (9.0, 1.0, 85.0, 0.150),  // C#6
        (10.0, 2.0, 83.0, 0.162), // B5
        (12.0, 2.0, 80.0, 0.160), // G#5
        (14.0, 2.0, 83.0, 0.168), // B5
        (16.0, 2.0, 85.0, 0.175), // C#6
        (18.0, 3.8, 83.0, 0.168), // B5 (serene crystalline float)
        (22.0, 1.0, 80.0, 0.145), // G#5 pickup
        (23.0, 1.0, 83.0, 0.158), // B5 pickup into A'
    ];
    for (i, &(pos, dur, midi, vel)) in celesta_a.iter().enumerate() {
        push_note(
            &mut notes,
            LoopVoiceRole::Melody,
            pos,
            dur,
            midi,
            vel,
            Timbre::Celesta,
            -0.14,
            0.58,
        );
        if i % 3 == 0 {
            push_note(
                &mut notes,
                LoopVoiceRole::Sparkle,
                pos + 0.08,
                dur * 0.9,
                midi,
                vel * 0.42,
                Timbre::MusicBoxBell,
                0.24,
                0.68,
            );
        }
    }

    // Soft ChamberStrings warm entrance on Bars 2–3
    for &(pos, dur, midi, vel) in &[
        (12.0, 5.6, 68.0_f32, 0.066_f32), // G#4
        (18.0, 5.6, 71.0, 0.072),         // B4
    ] {
        push_note(
            &mut notes,
            LoopVoiceRole::Pad,
            pos,
            dur,
            midi,
            vel,
            Timbre::ChamberStrings,
            0.22,
            0.60,
        );
    }

    // -------------------------------------------------------------------------
    // 6. CHAPTER A' (Bars 4..7, eighths 24..48): Warm Igloo Hearth — Flute & Celesta Duet
    // -------------------------------------------------------------------------
    let celesta_ap: &[(f32, f32, f32, f32)] = &[
        (24.0, 2.8, 85.0, 0.162), // C#6
        (27.0, 1.0, 83.0, 0.148), // B5
        (28.0, 2.0, 81.0, 0.155), // A5
        (30.0, 2.8, 80.0, 0.148), // G#5 (harmony under Flute B5)
        (34.0, 2.0, 76.0, 0.140), // E5
        (36.0, 2.0, 78.0, 0.155), // F#5
        (38.0, 2.0, 81.0, 0.162), // A5
        (40.0, 2.0, 85.0, 0.170), // C#6
        (42.0, 3.6, 78.0, 0.148), // F#5
        (46.0, 2.0, 83.0, 0.155), // B5
    ];
    for &(pos, dur, midi, vel) in celesta_ap {
        push_note(
            &mut notes,
            LoopVoiceRole::Melody,
            pos,
            dur,
            midi,
            vel,
            Timbre::Celesta,
            -0.18,
            0.56,
        );
    }

    let flute_ap: &[(f32, f32, f32, f32)] = &[
        (25.0, 2.4, 80.0, 0.142), // G#5 warm answer
        (28.0, 2.0, 85.0, 0.160), // C#6
        (30.0, 2.8, 83.0, 0.182), // B5 takes the lead!
        (33.0, 1.0, 80.0, 0.158), // G#5
        (34.0, 2.0, 76.0, 0.165), // E5
        (36.0, 2.0, 81.0, 0.162), // A5
        (38.0, 2.0, 85.0, 0.170), // C#6
        (40.0, 2.0, 88.0, 0.182), // E6
        (42.0, 2.8, 83.0, 0.176), // B5
        (45.0, 1.0, 85.0, 0.170), // C#6
        (46.0, 2.0, 87.0, 0.188), // D#6 lifting into Aurora Climax!
    ];
    for &(pos, dur, midi, vel) in flute_ap {
        push_note(
            &mut notes,
            LoopVoiceRole::Melody,
            pos,
            dur,
            midi,
            vel,
            Timbre::DesertFlute,
            0.18,
            0.56,
        );
    }

    // Lush ChamberStrings rising inner voice across A'
    for &(pos, dur, midi, vel) in &[
        (24.0, 5.6, 73.0_f32, 0.088_f32), // C#5
        (30.0, 5.6, 71.0, 0.088),         // B4
        (36.0, 5.6, 73.0, 0.095),         // C#5
        (42.0, 3.8, 76.0, 0.092),         // E5 (B9sus4)
        (46.0, 2.0, 75.0, 0.098),         // D#5 (B7 resolution!)
    ] {
        push_note(
            &mut notes,
            LoopVoiceRole::Pad,
            pos,
            dur,
            midi,
            vel,
            Timbre::ChamberStrings,
            0.0,
            0.60,
        );
    }

    // Bar 7 ascending Arctic Harp glissando launching into the Aurora Climax!
    for (i, &m) in [66.0_f32, 71.0, 73.0, 75.0, 78.0, 83.0].iter().enumerate() {
        push_note(
            &mut notes,
            LoopVoiceRole::Sparkle,
            44.0 + i as f32 * 0.60,
            2.2,
            m,
            0.092 + i as f32 * 0.010,
            Timbre::HarpPluck,
            -0.42 + i as f32 * 0.17,
            0.60,
        );
    }

    // -------------------------------------------------------------------------
    // 7. CHAPTER B (Bars 8..11, eighths 48..72): CLIMAX — Aurora Borealis Dance!
    //    Sweeping ChamberStrings + high DesertFlute + CrystalChime aurora glints
    // -------------------------------------------------------------------------
    let climax_melody: &[(f32, f32, f32, f32)] = &[
        (48.0, 2.8, 88.0, 0.195), // E6 (Amaj7#11 soaring Aurora curtain!)
        (51.0, 1.0, 87.0, 0.175), // D#6 (Lydian crystal shimmer!)
        (52.0, 2.0, 85.0, 0.185), // C#6
        (54.0, 2.8, 87.0, 0.190), // D#6 (B6)
        (57.0, 1.0, 85.0, 0.172), // C#6
        (58.0, 2.0, 83.0, 0.180), // B5
        (60.0, 2.8, 83.0, 0.182), // B5 (G#m7)
        (63.0, 1.0, 85.0, 0.182), // C#6
        (64.0, 2.0, 87.0, 0.198), // D#6 (G#7/B# radiant peak!)
        (66.0, 2.8, 88.0, 0.200), // E6 (C#m9 deep glowing warmth!)
        (69.0, 1.0, 87.0, 0.176), // D#6
        (70.0, 2.0, 85.0, 0.180), // C#6
    ];
    for &(pos, dur, midi, vel) in climax_melody {
        push_note(
            &mut notes,
            LoopVoiceRole::Melody,
            pos,
            dur,
            midi,
            vel,
            Timbre::DesertFlute,
            0.15,
            0.58,
        );
        push_note(
            &mut notes,
            LoopVoiceRole::Melody,
            pos,
            dur * 1.08,
            midi - 12.0,
            vel * 0.80,
            Timbre::ChamberStrings,
            -0.15,
            0.62,
        );
    }

    // Sparkling Celesta counter-voice harmonizing beneath the Aurora climax
    for &(pos, dur, midi, vel) in &[
        (48.0, 3.6, 80.0_f32, 0.115_f32), // G#5
        (52.0, 2.0, 76.0, 0.110),         // E5
        (54.0, 3.6, 78.0, 0.115),         // F#5
        (58.0, 2.0, 75.0, 0.110),         // D#5
        (60.0, 3.6, 75.0, 0.118),         // D#5
        (64.0, 2.0, 72.0, 0.130),         // B#4 (= C5 on G#7/B#!)
        (66.0, 3.6, 76.0, 0.122),         // E5
        (70.0, 2.0, 80.0, 0.115),         // G#5
    ] {
        push_note(
            &mut notes,
            LoopVoiceRole::Ostinato,
            pos,
            dur,
            midi,
            vel,
            Timbre::Celesta,
            -0.24,
            0.56,
        );
    }

    // -------------------------------------------------------------------------
    // 8. CHAPTER C (Bars 12..15, eighths 72..96): Starlit Polar Night & Seamless Wrap
    // -------------------------------------------------------------------------
    let celesta_c: &[(f32, f32, f32, f32)] = &[
        (72.0, 2.8, 85.0, 0.165), // C#6 (F#m7/A)
        (75.0, 1.0, 83.0, 0.148), // B5
        (76.0, 2.0, 81.0, 0.155), // A5
        (78.0, 2.8, 84.0, 0.172), // C6 (Am6 magical polar starlight!)
        (81.0, 1.0, 83.0, 0.150), // B5
        (82.0, 2.0, 81.0, 0.156), // A5
        (84.0, 2.8, 83.0, 0.164), // B5 (E/B crystalline clarity!)
        (87.0, 1.0, 80.0, 0.146), // G#5
        (88.0, 2.0, 76.0, 0.150), // E5
        (90.0, 2.8, 78.0, 0.152), // F#5 (B9sus4->B7)
        (93.0, 1.0, 75.0, 0.138), // D#5
        (94.0, 1.0, 71.0, 0.135), // B4
        (95.0, 1.0, 78.0, 0.148), // F#5 -> silky step to G#5 at eighth 0.0!
    ];
    for &(pos, dur, midi, vel) in celesta_c {
        push_note(
            &mut notes,
            LoopVoiceRole::Melody,
            pos,
            dur,
            midi,
            vel,
            Timbre::Celesta,
            -0.14,
            0.58,
        );
    }

    // Pure DesertFlute tender lullaby echo in Chapter C
    for &(pos, dur, midi, vel) in &[
        (72.0, 2.8, 81.0_f32, 0.128_f32), // A5
        (76.0, 2.0, 78.0, 0.122),         // F#5
        (78.0, 2.8, 76.0, 0.134),         // E5 (warm sixth under C6!)
        (82.0, 2.0, 78.0, 0.128),         // F#5 (Am6 color tone)
        (84.0, 3.6, 80.0, 0.140),         // G#5
        (90.0, 2.8, 83.0, 0.126),         // B5
        (93.0, 2.4, 78.0, 0.115),         // F#5 soft fade into Bar 0
    ] {
        push_note(
            &mut notes,
            LoopVoiceRole::Melody,
            pos,
            dur,
            midi,
            vel,
            Timbre::DesertFlute,
            0.18,
            0.58,
        );
    }

    // Warm fading ChamberStrings glow on Am6 -> E/B
    for &(pos, dur, midi, vel) in &[
        (72.0, 5.6, 73.0_f32, 0.080_f32), // C#5
        (78.0, 5.6, 72.0, 0.088),         // C5 (heart-melting Am6 suspension!)
        (84.0, 5.6, 71.0, 0.078),         // B4
    ] {
        push_note(
            &mut notes,
            LoopVoiceRole::Pad,
            pos,
            dur,
            midi,
            vel,
            Timbre::ChamberStrings,
            0.0,
            0.64,
        );
    }

    // -------------------------------------------------------------------------
    // 9. SPARKLE & WINTER MAGIC: Vibraphone aurora pads, CrystalChime & MusicBoxBell ice glints,
    //    and Bar-15 silky Harp turnaround leading straight into Bar 0!
    // -------------------------------------------------------------------------
    for &(pos, dur, midi, vel, pan) in &[
        (8.0, 3.6, 78.0_f32, 0.085_f32, -0.32_f32), // Bar 1 F#5
        (32.0, 3.6, 76.0, 0.088, 0.30),             // Bar 5 E5
        (50.0, 3.8, 80.0, 0.092, -0.28),            // Bar 8 G#5
        (68.0, 3.8, 80.0, 0.092, 0.28),             // Bar 11 G#5
        (80.0, 3.6, 76.0, 0.090, -0.30),            // Bar 13 E5 (Am6)
        (86.0, 3.6, 83.0, 0.088, 0.30),             // Bar 14 B5
    ] {
        push_note(
            &mut notes,
            LoopVoiceRole::Sparkle,
            pos,
            dur,
            midi,
            vel,
            Timbre::Vibraphone,
            pan,
            0.62,
        );
    }

    // Ice-crystal glints on CrystalChime & MusicBoxBell placed strictly on chord tones!
    for &(pos, midi, timbre, pan) in &[
        (20.0, 87.0_f32, Timbre::CrystalChime, 0.34_f32), // Bar 3 D#6
        (21.0, 90.0, Timbre::CrystalChime, -0.26),        // Bar 3 F#6
        (22.0, 92.0, Timbre::MusicBoxBell, 0.22),         // Bar 3 G#6
        (28.0, 92.0, Timbre::CrystalChime, -0.34),        // Bar 4 G#6
        (40.0, 92.0, Timbre::MusicBoxBell, 0.34),         // Bar 6 G#6
        (49.5, 92.0, Timbre::CrystalChime, 0.30),         // Bar 8 G#6
        (52.0, 88.0, Timbre::CrystalChime, -0.30),        // Bar 8 E6
        (56.0, 90.0, Timbre::CrystalChime, -0.32),        // Bar 9 F#6
        (58.0, 95.0, Timbre::MusicBoxBell, 0.32),         // Bar 9 B6
        (67.0, 92.0, Timbre::CrystalChime, -0.28),        // Bar 11 G#6
        (70.0, 88.0, Timbre::CrystalChime, 0.28),         // Bar 11 E6
        (79.0, 88.0, Timbre::MusicBoxBell, 0.30),         // Bar 13 E6 (Am6 starlight!)
        (82.0, 90.0, Timbre::CrystalChime, -0.30),        // Bar 13 F#6 (Am6 6th!)
        (88.0, 92.0, Timbre::CrystalChime, 0.26),         // Bar 14 G#6
        (93.0, 90.0, Timbre::MusicBoxBell, -0.24),        // Bar 15 F#6
    ] {
        push_note(
            &mut notes,
            LoopVoiceRole::Sparkle,
            pos,
            2.8,
            midi,
            0.084,
            timbre,
            pan,
            0.70,
        );
    }

    // Bar 15 shimmering Harp turnaround glissando (B7 -> Emaj7 at 0.0 s)
    for (i, &m) in [71.0_f32, 75.0, 78.0, 81.0, 83.0].iter().enumerate() {
        push_note(
            &mut notes,
            LoopVoiceRole::Sparkle,
            92.0 + i as f32 * 0.72,
            2.1,
            m,
            0.088 + i as f32 * 0.008,
            Timbre::HarpPluck,
            -0.38 + i as f32 * 0.19,
            0.62,
        );
    }

    RichMusicLoop::new(TOTAL_EIGHTHS * EIGHTH, notes)
}

/// North Pole victory: dazzling Aurora Borealis crystal flourish in E Major on HarpPluck,
/// Celesta, CrystalChime, pure DesertFlute, warm ChamberStrings & FeltPiano!
fn build_north_pole_victory_march() -> Vec<ScheduledNote> {
    let mut notes = Vec::with_capacity(34);

    // Shimmering ascending Emaj9 harp snow-burst sweep
    for (i, &m) in [64.0_f32, 68.0, 71.0, 75.0, 78.0, 80.0].iter().enumerate() {
        notes.push(ScheduledNote::new(
            i as f32 * 0.055,
            0.62,
            m,
            0.30,
            Timbre::HarpPluck,
            -0.44 + i as f32 * 0.17,
            0.58,
        ));
    }

    // Joyful sparkling E Major melody: G#5 -> B5 -> E6 -> D#6 -> F#6 -> E6!
    let melody: &[(f32, f32, f32)] = &[
        (0.06, 0.22, 80.0), // G#5
        (0.28, 0.22, 83.0), // B5
        (0.50, 0.26, 88.0), // E6
        (0.78, 0.20, 87.0), // D#6
        (0.98, 0.24, 90.0), // F#6
        (1.24, 0.92, 88.0), // E6 crystalline apex!
    ];
    for (i, &(t, dur, m)) in melody.iter().enumerate() {
        notes.push(ScheduledNote::new(
            t,
            dur * 1.05,
            m,
            0.40,
            Timbre::Celesta,
            -0.16,
            0.56,
        ));
        notes.push(ScheduledNote::new(
            t + 0.015,
            dur * 1.05,
            m,
            0.36,
            Timbre::DesertFlute,
            0.16,
            0.54,
        ));
        if i >= 2 {
            notes.push(ScheduledNote::new(
                t + 0.02,
                dur * 1.12,
                m - 12.0,
                0.30,
                Timbre::ChamberStrings,
                0.0,
                0.60,
            ));
            notes.push(ScheduledNote::new(
                t + 0.03,
                dur * 0.90,
                m,
                0.22,
                Timbre::CrystalChime,
                if i % 2 == 0 { 0.26 } else { -0.26 },
                0.68,
            ));
        }
    }

    // Warm FeltPiano & SoftBass foundation (E -> B -> Emaj9)
    notes.push(ScheduledNote::new(
        0.06,
        0.42,
        52.0,
        0.38,
        Timbre::SoftBass,
        -0.05,
        0.18,
    ));
    notes.push(ScheduledNote::new(
        0.78,
        0.40,
        47.0,
        0.38,
        Timbre::SoftBass,
        0.05,
        0.18,
    ));
    notes.push(ScheduledNote::new(
        1.24,
        0.94,
        52.0,
        0.44,
        Timbre::SoftBass,
        0.0,
        0.20,
    ));

    for (i, &m) in [64.0_f32, 68.0, 71.0, 78.0].iter().enumerate() {
        notes.push(ScheduledNote::new(
            1.24 + i as f32 * 0.02,
            0.94,
            m,
            0.22,
            Timbre::FeltPiano,
            -0.30 + i as f32 * 0.20,
            0.54,
        ));
    }
    notes.push(ScheduledNote::new(
        1.28,
        0.98,
        92.0,
        0.26,
        Timbre::CrystalChime,
        0.28,
        0.70,
    ));
    notes.push(ScheduledNote::new(
        1.34,
        0.98,
        95.0,
        0.22,
        Timbre::MusicBoxBell,
        -0.28,
        0.70,
    ));
    notes.push(ScheduledNote::new(
        0.06,
        2.05,
        64.0,
        0.18,
        Timbre::WarmPad,
        0.0,
        0.56,
    ));

    notes
}

/// North Pole miss: gentle, cozy snowy sigh on FeltPiano, Celesta, ChamberStrings & MusicBoxBell.
fn build_north_pole_sad_melody() -> Vec<ScheduledNote> {
    vec![
        // Warm encouraging winter cadence: B5 -> G#5 -> F#5 -> E5 over C#m7 -> Am6 -> E
        ScheduledNote::new(0.00, 0.44, 83.0, 0.34, Timbre::Celesta, 0.14, 0.58),
        ScheduledNote::new(0.00, 0.46, 76.0, 0.30, Timbre::FeltPiano, -0.16, 0.50),
        ScheduledNote::new(0.32, 0.44, 80.0, 0.32, Timbre::DesertFlute, 0.12, 0.56),
        ScheduledNote::new(0.32, 0.46, 73.0, 0.28, Timbre::FeltPiano, -0.20, 0.50),
        ScheduledNote::new(0.64, 0.48, 78.0, 0.30, Timbre::Celesta, -0.12, 0.58),
        ScheduledNote::new(0.64, 0.48, 72.0, 0.26, Timbre::FeltPiano, 0.18, 0.54),
        ScheduledNote::new(0.98, 0.90, 76.0, 0.32, Timbre::FeltPiano, 0.0, 0.60),
        ScheduledNote::new(1.00, 0.90, 80.0, 0.22, Timbre::CrystalChime, 0.20, 0.66),
        ScheduledNote::new(1.02, 0.92, 88.0, 0.18, Timbre::MusicBoxBell, -0.22, 0.68),
        ScheduledNote::new(0.00, 1.55, 61.0, 0.16, Timbre::WarmPad, 0.0, 0.58),
        ScheduledNote::new(0.64, 1.05, 57.0, 0.16, Timbre::ChamberStrings, 0.0, 0.58),
    ]
}
