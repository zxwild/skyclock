//! Across the Red Bridge. Four phrases in 6/8, with two dotted-quarter beats per bar.
//! The yo scale on D (D E G A B) leaves the third open between the two soloists.
use super::{LoopVoiceRole::*, RichLoopNote, RichMusicLoop, ScheduledNote};
use crate::voice::Timbre::{self, *};

pub(super) const BPM: f32 = 80.;
const EIGHTH: f32 = 60. / (3. * BPM);
const BAR: f32 = 6. * EIGHTH;

// Onset and duration in eighths, MIDI pitch and relative emphasis. The long A
// bridges the bar line. The koto lets it ring when the flute takes a breath.
type Phrase = &'static [(u8, u8, u8, f32)];
const CALL: Phrase = &[
    (0, 2, 62, 0.9),
    (2, 1, 64, 0.75),
    (3, 4, 69, 1.),
    (7, 1, 71, 0.82),
    (8, 1, 69, 0.74),
    (9, 2, 67, 0.91),
    (11, 1, 64, 0.73),
];
const QUESTION: Phrase = &[
    (0, 3, 67, 0.91),
    (3, 2, 64, 0.75),
    (5, 1, 62, 0.69),
    (6, 4, 64, 0.8),
];
const REPLY: Phrase = &[
    (0, 2, 67, 0.89),
    (2, 1, 69, 0.8),
    (3, 2, 71, 0.99),
    (5, 1, 67, 0.68),
    (6, 4, 69, 0.92),
];
const BRIDGE: Phrase = &[
    (0, 3, 71, 0.91),
    (3, 2, 69, 0.76),
    (5, 1, 71, 0.78),
    (6, 5, 74, 0.96),
    (11, 1, 71, 0.73),
    (12, 2, 69, 0.94),
    (14, 1, 67, 0.84),
    (15, 3, 64, 0.89),
    (18, 2, 62, 0.78),
    (20, 2, 64, 0.66),
];
const HOME: Phrase = &[
    (0, 3, 67, 0.9),
    (3, 2, 64, 0.78),
    (5, 1, 57, 0.64),
    (6, 5, 62, 0.91),
];

// Each soloist gets a complete phrase. Leave an eighth or two for the
// answering instrument at the end of each four-bar section.
const MELODY: [(usize, Timbre, Phrase); 7] = [
    (0, Shakuhachi, CALL),
    (2, Shakuhachi, QUESTION),
    (4, Koto, CALL),
    (6, Koto, REPLY),
    (8, Shakuhachi, BRIDGE),
    (12, Shakuhachi, CALL),
    (14, Koto, HOME),
];

// Bass, two sustained strings, upper pluck. A low D stays under the opening
// change of harmony, then the bass rises with the melody in the bridge.
const CHORDS: [[u8; 4]; 16] = [
    [38, 50, 57, 62],
    [38, 50, 55, 59],
    [40, 52, 55, 59],
    [45, 52, 57, 64],
    [38, 50, 57, 62],
    [43, 50, 55, 59],
    [40, 52, 55, 59],
    [45, 52, 57, 64],
    [43, 50, 55, 59],
    [47, 50, 55, 62],
    [40, 52, 55, 59],
    [45, 52, 57, 64],
    [38, 50, 57, 62],
    [43, 50, 55, 59],
    [45, 52, 57, 64],
    [38, 50, 57, 62],
];

pub(super) fn arrangement() -> RichMusicLoop {
    let mut notes = Vec::with_capacity(300);
    for (bar, voice, phrase) in MELODY {
        let (gain, pan) = if voice == Koto {
            (0.305, -0.12)
        } else {
            (0.262, 0.08)
        };
        for &(at, len, key, accent) in phrase {
            notes.push(RichLoopNote {
                role: Melody,
                note: ScheduledNote::new(
                    bar as f32 * BAR + at as f32 * EIGHTH,
                    len as f32 * EIGHTH - 0.025,
                    key as f32,
                    gain * accent,
                    voice,
                    pan,
                    0.34,
                ),
            });
        }
    }

    for (bar, [bass, lo, mid, hi]) in CHORDS.into_iter().enumerate() {
        let mut play = |role, at: f32, len: f32, key: u8, level, voice, pan, room| {
            notes.push(RichLoopNote {
                role,
                note: ScheduledNote::new(
                    bar as f32 * BAR + at * EIGHTH,
                    len * EIGHTH,
                    key as f32,
                    level,
                    voice,
                    pan,
                    room,
                ),
            });
        };
        let cadence = bar % 4 == 3;
        let even = bar % 2 == 0;
        play(Bass, 0., 5.45, bass, 0.125, SoftBass, 0., 0.13);
        play(Pad, 0., 5.9, lo, 0.11, WarmPad, -0.2, 0.31);
        play(Pad, 0.11, 5.89, mid, 0.097, WarmPad, 0.2, 0.31);

        // Two quiet, slightly staggered plucks beneath each dotted beat.
        // Reverse the second pair at a cadence to leave the treble clear.
        let (first, last) = if cadence {
            (mid, lo)
        } else if even {
            (hi, mid)
        } else {
            (lo, hi)
        };
        for (at, key, level) in [
            (0.04, lo, 0.107),
            (1.04, mid, 0.068),
            (3.07, first, 0.087),
            (4.06, last, 0.053),
        ] {
            play(Ostinato, at, 1.75, key, level, HarpPluck, -0.31, 0.25);
        }
        if even {
            play(Percussion, 0., 0.58, 40, 0.075, FrameDrum, 0., 0.1);
        } else if cadence {
            // Bring out a single harmonic in the breath between phrases.
            let key = [57, 64, 69, 74][bar / 4];
            play(Sparkle, 4.58, 1.95, key, 0.043, Koto, 0.39, 0.43);
        }

        // Brush the strings just before the long A. Answer with a slower
        // arpeggio after the last D, letting the high strings fade across the loop.
        if bar == 4 {
            play(Sparkle, 2.65, 1.1, 62, 0.061, Koto, -0.17, 0.31);
            play(Sparkle, 2.83, 1.1, 67, 0.091, Koto, -0.17, 0.31);
        } else if bar == 15 {
            play(Sparkle, 1.44, 2., 57, 0.065, Koto, 0.16, 0.37);
            play(Sparkle, 1.78, 2., 62, 0.075, Koto, 0.21, 0.38);
        }

        // The time of day changes the accompaniment, never the tune.
        play(Morning, 0.35, 4.6, mid, 0.086, Shakuhachi, -0.32, 0.33);
        play(Morning, 3.91, 1.86, hi, 0.062, HarpPluck, 0.34, 0.37);
        play(DayAmbience, 0.14, 2.16, mid, 0.072, Koto, 0.36, 0.27);
        play(
            DayAmbience,
            if even { 3.1 } else { 2. },
            2.,
            lo,
            0.065,
            Koto,
            0.36,
            0.26,
        );
        play(Evening, 0.27, 5.6, hi, 0.125, ChamberStrings, -0.24, 0.35);
        play(
            NightAmbience,
            0.45,
            5.26,
            lo,
            0.089,
            ChamberStrings,
            0.22,
            0.37,
        );
        play(
            NightAmbience,
            if cadence { 4.88 } else { 1.16 },
            1.64,
            if even { hi + 12 } else { mid },
            if even { 0.043 } else { 0.061 },
            Celesta,
            0.39,
            0.4,
        );
    }
    RichMusicLoop::new(CHORDS.len() as f32 * BAR, notes)
}

pub(super) fn victory() -> Vec<ScheduledNote> {
    vec![
        ScheduledNote::new(0., 0.57, 50., 0.31, Koto, -0.18, 0.28),
        ScheduledNote::new(0.16, 0.35, 57., 0.34, Koto, -0.1, 0.31),
        ScheduledNote::new(0.28, 0.32, 62., 0.35, Koto, -0.02, 0.31),
        ScheduledNote::new(0.435, 0.27, 64., 0.30, Koto, 0.06, 0.32),
        ScheduledNote::new(0.57, 0.42, 69., 0.36, Koto, 0.13, 0.34),
        ScheduledNote::new(0.77, 0.55, 74., 0.29, Shakuhachi, 0.15, 0.38),
        ScheduledNote::new(1.38, 0.46, 81., 0.22, Celesta, 0.26, 0.4),
        ScheduledNote::new(1.47, 0.47, 74., 0.19, Celesta, -0.13, 0.41),
    ]
}

pub(super) fn try_again() -> Vec<ScheduledNote> {
    vec![
        ScheduledNote::new(0., 0.43, 69., 0.35, Koto, 0.11, 0.32),
        ScheduledNote::new(0.39, 0.56, 64., 0.31, Koto, -0.15, 0.35),
        ScheduledNote::new(0.69, 1.13, 50., 0.27, Gong, 0., 0.42),
    ]
}
