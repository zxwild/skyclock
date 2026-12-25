//! Riviera Breeze — 24-second, 16-bar Mediterranean Azure Coast composition in G Major.
//! Four evolving sections (`A / A' / B / C`, 4 bars each) using nylon acoustic guitar,
//! warm marimba, singing wooden flute, coastal harp, upright bass, pitched slit/frame drums,
//! and diurnal morning/day/evening/night colour layers — zero white noise in tonal voices.
use super::{LoopVoiceRole::*, RichLoopNote, RichMusicLoop, ScheduledNote};
use crate::voice::Timbre::*;

pub(super) const BPM: f32 = 160.0;
const BEAT: f32 = 60.0 / BPM; // 0.375 s -> 4 beats/bar = 1.5 s/bar -> 16 bars = 24.0 s exact.

struct ChordVoicing {
    bass: f32,
    bass2: f32,
    pad_lo: f32,
    pad_hi: f32,
    arp: [f32; 4],
}

const fn chord(bass: f32, bass2: f32, pad_lo: f32, pad_hi: f32, arp: [f32; 4]) -> ChordVoicing {
    ChordVoicing {
        bass,
        bass2,
        pad_lo,
        pad_hi,
        arp,
    }
}

/// Harmonic progression across 16 bars (4 sections of 4 bars: A, A', B, C).
/// Every chord uses consonant 6th / add9 / m7 voicings with zero semitone clashes.
const CHORDS: [ChordVoicing; 16] = [
    // Section A: G6 | Dadd9/F# | Em7 | Cadd9
    chord(43.0, 50.0, 55.0, 62.0, [55.0, 59.0, 62.0, 64.0]),
    chord(42.0, 50.0, 54.0, 62.0, [54.0, 57.0, 62.0, 64.0]),
    chord(40.0, 47.0, 52.0, 59.0, [52.0, 55.0, 59.0, 62.0]),
    chord(48.0, 55.0, 55.0, 62.0, [55.0, 60.0, 62.0, 64.0]),
    // Section A': G6 | Bm7 | Cadd9 | D6
    chord(43.0, 50.0, 55.0, 62.0, [55.0, 59.0, 62.0, 64.0]),
    chord(47.0, 54.0, 54.0, 62.0, [54.0, 59.0, 62.0, 66.0]),
    chord(48.0, 55.0, 55.0, 64.0, [55.0, 60.0, 64.0, 67.0]),
    chord(50.0, 57.0, 57.0, 62.0, [57.0, 62.0, 66.0, 69.0]),
    // Section B (lyrical Riviera chorus): Cadd9 | G6/B | Am7 | D6
    chord(48.0, 55.0, 55.0, 64.0, [55.0, 60.0, 62.0, 64.0]),
    chord(47.0, 50.0, 55.0, 62.0, [55.0, 59.0, 62.0, 67.0]),
    chord(45.0, 52.0, 52.0, 60.0, [52.0, 57.0, 60.0, 64.0]),
    chord(50.0, 57.0, 57.0, 66.0, [57.0, 62.0, 66.0, 69.0]),
    // Section C (radiant return home): Em7 | Cadd9 | G6 | D6
    chord(40.0, 47.0, 55.0, 62.0, [55.0, 59.0, 62.0, 67.0]),
    chord(48.0, 55.0, 55.0, 64.0, [55.0, 60.0, 64.0, 67.0]),
    chord(43.0, 50.0, 55.0, 62.0, [55.0, 59.0, 62.0, 67.0]),
    chord(50.0, 57.0, 57.0, 62.0, [57.0, 62.0, 66.0, 69.0]),
];

pub(super) fn arrangement() -> RichMusicLoop {
    let mut notes = Vec::with_capacity(420);
    let mut play = |role, beat: f32, dur_beats: f32, pitch: f32, gain: f32, timbre, pan, room| {
        notes.push(RichLoopNote {
            role,
            note: ScheduledNote::new(
                beat * BEAT,
                dur_beats * BEAT,
                pitch,
                gain,
                timbre,
                pan,
                room,
            ),
        });
    };

    for (bar, ch) in CHORDS.iter().enumerate() {
        let (bass, bass2, pad_lo, pad_hi) = (ch.bass, ch.bass2, ch.pad_lo, ch.pad_hi);
        let [a0, a1, a2, a3] = ch.arp;
        let b = bar as f32 * 4.0;
        let section = bar / 4;

        // 1. Warm Mediterranean acoustic bass (root + syncopated chord tone).
        play(Bass, b, 1.85, bass, 0.25, SoftBass, -0.05, 0.10);
        play(Bass, b + 2.5, 1.35, bass2, 0.19, SoftBass, -0.05, 0.10);

        // 2. Lush warm harmonic pad cushion (smooth breathy sea breeze, pure tonal).
        play(Pad, b, 3.85, pad_lo, 0.088, WarmPad, -0.22, 0.34);
        play(Pad, b + 0.06, 3.78, pad_hi, 0.082, WarmPad, 0.22, 0.34);

        // 3. Sunlit nylon guitar fingerpicking ostinato (8 pulses per bar = 128 notes).
        let pattern = [
            (0.0, a0, 0.165, 0.78),
            (0.5, a1, 0.125, 0.78),
            (1.0, a2, 0.145, 0.78),
            (1.5, a3, 0.135, 0.78),
            (2.0, a1, 0.150, 0.78),
            (2.5, a2, 0.125, 0.78),
            (3.0, a3, 0.145, 0.78),
            (3.5, a2, 0.115, 0.46),
        ];
        for (off, pitch, gain, dur) in pattern {
            play(
                Ostinato,
                b + off,
                dur,
                pitch,
                gain,
                MountainGuitar,
                -0.28,
                0.22,
            );
        }

        // 4. Gentle pitched coastal slit-drum & frame-drum bossa/calypso pulse (zero white noise).
        play(
            Percussion,
            b,
            0.36,
            bass + 12.0,
            0.13,
            FrameDrum,
            0.08,
            0.14,
        );
        play(
            Percussion,
            b + 1.5,
            0.28,
            a2 + 12.0,
            0.095,
            SlitDrum,
            0.24,
            0.18,
        );
        play(
            Percussion,
            b + 2.5,
            0.34,
            bass + 12.0,
            0.105,
            FrameDrum,
            0.08,
            0.14,
        );
        play(
            Percussion,
            b + 3.5,
            0.26,
            a3 + 12.0,
            0.085,
            SlitDrum,
            -0.20,
            0.18,
        );

        // 5. Sparkling water-glint coastal harp & celesta highlights (48 notes).
        play(
            Sparkle,
            b + 0.5,
            0.90,
            a3 + 12.0,
            0.105,
            HarpPluck,
            0.34,
            0.32,
        );
        play(
            Sparkle,
            b + 2.0,
            0.85,
            a2 + 12.0,
            0.095,
            HarpPluck,
            0.28,
            0.30,
        );
        if section >= 1 {
            play(
                Sparkle,
                b + 3.0,
                0.95,
                a3 + 12.0,
                0.082,
                Celesta,
                -0.36,
                0.38,
            );
        }

        // 6. Diurnal colour layers: Morning birdsong, Day harp shimmer, Evening Riviera accordion/strings, Night celesta glow.
        if bar % 2 == 0 {
            play(
                DayAmbience,
                b + 1.0,
                1.10,
                a1 + 12.0,
                0.088,
                HarpPluck,
                0.32,
                0.28,
            );
            play(
                Morning,
                b + 2.0,
                0.42,
                a3 + 24.0,
                0.048,
                Ocarina,
                -0.42,
                0.34,
            );
            play(
                Morning,
                b + 2.5,
                0.48,
                a2 + 24.0,
                0.042,
                Ocarina,
                -0.38,
                0.34,
            );
        }
        play(
            Evening,
            b + 0.08,
            3.40,
            pad_hi,
            0.088,
            ChamberStrings,
            0.26,
            0.36,
        );
        if bar % 2 == 1 {
            play(Evening, b + 2.0, 1.40, a2, 0.092, Accordion, -0.24, 0.26);
        }
        play(
            NightAmbience,
            b + 0.12,
            3.50,
            pad_lo,
            0.082,
            WarmPad,
            -0.30,
            0.40,
        );
        if bar % 2 == 0 {
            play(
                NightAmbience,
                b + 3.0,
                1.25,
                a3 + 12.0,
                0.068,
                Celesta,
                0.36,
                0.42,
            );
        }
    }

    // Main sung melody across 4 distinct 4-bar sections (A, A', B, C) in G Major (MIDI 67 = G4, 79 = G5).
    // Section A (bars 0..4): breezy sunlit marimba motif.
    let section_a: &[(f32, f32, f32)] = &[
        (0.0, 71.0, 0.85),  // B4
        (1.0, 74.0, 0.85),  // D5
        (2.0, 76.0, 1.25),  // E5
        (3.5, 74.0, 0.55),  // D5
        (4.0, 74.0, 0.90),  // D5
        (5.0, 71.0, 0.85),  // B4
        (6.0, 69.0, 1.45),  // A4
        (8.0, 71.0, 0.85),  // B4
        (9.0, 74.0, 0.85),  // D5
        (10.0, 76.0, 0.90), // E5
        (11.0, 74.0, 0.85), // D5
        (12.0, 72.0, 0.95), // C5
        (13.0, 74.0, 0.85), // D5
        (14.0, 76.0, 1.55), // E5
    ];
    for &(beat, pitch, dur) in section_a {
        play(Melody, beat, dur, pitch, 0.24, Marimba, 0.14, 0.24);
    }

    // Section A' (bars 4..8): playful sunlit lift to G5.
    let section_a_prime: &[(f32, f32, f32)] = &[
        (16.0, 71.0, 0.85), // B4
        (17.0, 74.0, 0.85), // D5
        (18.0, 79.0, 1.20), // G5
        (19.5, 76.0, 0.55), // E5
        (20.0, 74.0, 0.95), // D5
        (21.0, 71.0, 0.85), // B4
        (22.0, 74.0, 1.45), // D5
        (24.0, 76.0, 0.90), // E5
        (25.0, 79.0, 0.90), // G5
        (26.0, 76.0, 0.90), // E5
        (27.0, 74.0, 0.85), // D5
        (28.0, 74.0, 0.95), // D5
        (29.0, 71.0, 0.85), // B4
        (30.0, 69.0, 1.60), // A4
    ];
    for &(beat, pitch, dur) in section_a_prime {
        play(Melody, beat, dur, pitch, 0.245, Marimba, 0.14, 0.26);
    }

    // Section B (bars 8..12): lyrical singing flute over the turquoise bay chorus.
    let section_b: &[(f32, f32, f32)] = &[
        (32.0, 76.0, 1.40), // E5
        (33.5, 79.0, 0.60), // G5
        (34.5, 76.0, 1.15), // E5
        (36.0, 74.0, 1.40), // D5
        (37.5, 71.0, 0.65), // B4
        (38.5, 74.0, 1.20), // D5
        (40.0, 72.0, 1.20), // C5
        (41.5, 71.0, 0.60), // B4
        (42.5, 69.0, 1.15), // A4
        (44.0, 69.0, 0.95), // A4
        (45.0, 71.0, 0.95), // B4
        (46.0, 74.0, 1.65), // D5
    ];
    for &(beat, pitch, dur) in section_b {
        play(Melody, beat, dur, pitch, 0.22, DesertFlute, 0.18, 0.32);
        // Soft marimba echo one octave/unison shimmer on phrase peaks.
        if beat == 32.0 || beat == 36.0 || beat == 46.0 {
            play(Melody, beat + 0.5, 0.70, pitch, 0.12, Marimba, -0.16, 0.26);
        }
    }

    // Section C (bars 12..16): radiant sunset return home to G4/G5.
    let section_c: &[(f32, f32, f32)] = &[
        (48.0, 79.0, 0.95), // G5
        (49.0, 76.0, 0.85), // E5
        (50.0, 74.0, 1.15), // D5
        (51.5, 71.0, 0.55), // B4
        (52.0, 72.0, 0.95), // C5
        (53.0, 74.0, 0.85), // D5
        (54.0, 76.0, 1.35), // E5
        (56.0, 74.0, 0.95), // D5
        (57.0, 71.0, 0.85), // B4
        (58.0, 67.0, 1.45), // G4
        (60.0, 69.0, 0.90), // A4
        (61.0, 71.0, 0.90), // B4
        (62.0, 74.0, 1.45), // D5 -> resolves cleanly back to B4/G6 on bar 0
    ];
    for &(beat, pitch, dur) in section_c {
        play(Melody, beat, dur, pitch, 0.24, Marimba, 0.12, 0.26);
    }

    RichMusicLoop::new(64.0 * BEAT, notes)
}

/// Unique jubilant Riviera victory flourish in G Major (Marimba + Harp + Nylon Guitar + Celesta).
pub(super) fn victory() -> Vec<ScheduledNote> {
    let mut notes = Vec::new();
    for (t, pitch, dur) in [
        (0.00, 67.0, 0.22), // G4
        (0.18, 71.0, 0.22), // B4
        (0.36, 74.0, 0.24), // D5
        (0.56, 76.0, 0.24), // E5
        (0.76, 79.0, 0.88), // G5
    ] {
        notes.push(ScheduledNote::new(
            t, dur, pitch, 0.34, Marimba, -0.14, 0.26,
        ));
        notes.push(ScheduledNote::new(
            t + 0.03,
            dur + 0.18,
            pitch,
            0.24,
            HarpPluck,
            0.24,
            0.34,
        ));
    }
    // Sunlit G6 chord bloom on guitar + celesta shimmer.
    for (pitch, pan) in [(55.0, -0.22), (59.0, -0.08), (62.0, 0.08), (64.0, 0.22)] {
        notes.push(ScheduledNote::new(
            0.78,
            0.95,
            pitch,
            0.20,
            MountainGuitar,
            pan,
            0.28,
        ));
    }
    notes.push(ScheduledNote::new(
        1.04, 0.82, 86.0, 0.19, Celesta, 0.32, 0.42,
    ));
    notes
}

/// Gentle, warm coastal encouragement cadence when the answer needs another try.
pub(super) fn correction() -> Vec<ScheduledNote> {
    vec![
        ScheduledNote::new(0.00, 1.45, 55.0, 0.17, WarmPad, -0.24, 0.32),
        ScheduledNote::new(0.00, 0.38, 74.0, 0.24, DesertFlute, 0.12, 0.30),
        ScheduledNote::new(0.40, 0.40, 71.0, 0.22, DesertFlute, 0.10, 0.30),
        ScheduledNote::new(0.84, 0.68, 69.0, 0.20, DesertFlute, 0.08, 0.32),
        ScheduledNote::new(1.32, 0.72, 67.0, 0.22, MountainGuitar, 0.0, 0.32),
    ]
}
