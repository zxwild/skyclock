//! Clover Lane. A fingerpicked song in G major, two dotted beats per bar.
//! The thumb keeps time under a single treble line in all four light states.
use super::{LoopVoiceRole::*, RichLoopNote, RichMusicLoop, ScheduledNote};
use crate::voice::Timbre::*;

pub(super) const BPM: f32 = 80.;
const EIGHTH: f32 = 60. / (3. * BPM);

// Two alternating thumb notes, two inner strings, then (pitch, eighths).
// Unused eighths at the end of a line are rests for the answering instrument.
type Bar = ([u8; 4], &'static [(u8, u8)]);
const G: [u8; 4] = [43, 50, 55, 59];
const EM: [u8; 4] = [40, 47, 55, 59];
const C: [u8; 4] = [48, 43, 52, 55];
const D: [u8; 4] = [50, 45, 54, 57];
const REFRAIN: &[(u8, u8)] = &[(67, 2), (71, 1), (69, 2), (67, 1)];
const SCORE: [Bar; 16] = [
    // A. A little rise and two descending steps, answered on the dominant.
    (G, REFRAIN),
    (EM, &[(64, 3), (62, 2), (64, 1)]),
    (C, &[(67, 2), (64, 1), (62, 2), (64, 1)]),
    (D, &[(66, 4)]),
    // A'. Stretch the second line and settle on the open D over G/B.
    (G, REFRAIN),
    (EM, &[(64, 3), (67, 2), (69, 1)]),
    (C, &[(72, 2), (69, 1), (67, 2), (64, 1)]),
    ([47, 50, 55, 59], &[(62, 4)]),
    // B. Lift the melody in thirds to its only high D, then walk back down.
    ([45, 52, 55, 60], &[(64, 2), (67, 1), (69, 3)]),
    (EM, &[(71, 2), (69, 1), (67, 2), (71, 1)]),
    (C, &[(74, 3), (72, 2), (69, 1)]),
    (D, &[(66, 2), (64, 1), (62, 2)]),
    // C. Repeat the opening over a new bass movement and come home to G.
    (G, REFRAIN),
    (C, &[(64, 3), (67, 2), (64, 1)]),
    (D, &[(62, 2), (64, 1), (66, 3)]),
    (G, &[(67, 4)]),
];

pub(super) fn arrangement() -> RichMusicLoop {
    let mut notes = Vec::with_capacity(300);
    for (bar, ([root, thumb, low, high], line)) in SCORE.iter().copied().enumerate() {
        let mut play = |role, at: f32, len: f32, key: u8, gain, voice, pan, room| {
            notes.push(RichLoopNote {
                role,
                note: ScheduledNote::new(
                    (bar as f32 * 6. + at) * EIGHTH,
                    len * EIGHTH,
                    key.into(),
                    gain,
                    voice,
                    pan,
                    room,
                ),
            });
        };
        let mut beat = 0;
        for &(pitch, length) in line {
            let accent = match length {
                1 => 0.255,
                2 => 0.32,
                _ => 0.35,
            };
            // Lean into the second dotted beat and give the pickups a little space.
            let delay = match beat {
                3 => 0.04,
                5 => 0.06,
                _ => 0.,
            };
            play(
                Melody,
                beat as f32 + delay,
                length as f32 - 0.12 - delay,
                pitch,
                if beat == 0 { accent } else { accent * 0.92 },
                NylonGuitar,
                -0.04,
                0.24,
            );
            beat += length;
        }

        // Offset the fingers from the thumb by a few milliseconds. Let the
        // melody ring alone above a quieter roll at the top of the bridge.
        let backing = if bar == 10 || bar % 4 == 3 { 0.7 } else { 1. };
        play(Bass, 0., 2.65, root, 0.145, SoftBass, 0., 0.12);
        play(
            Bass,
            3.02,
            2.45,
            thumb,
            0.126 * backing,
            NylonGuitar,
            -0.12,
            0.16,
        );
        play(Pad, 0.08, 5.6, low, 0.072, WarmPad, 0.24, 0.24);
        play(Pad, 0.16, 5.55, high, 0.06, WarmPad, -0.24, 0.22);
        let turn = if bar % 2 == 0 { high } else { low };
        for (at, key, level) in [
            (0.07, low, 0.095),
            (1.04, high, 0.119),
            (2.07, low, 0.078),
            (4.03, turn, 0.102),
        ] {
            play(
                Ostinato,
                at,
                1.35,
                key,
                level * backing,
                NylonGuitar,
                -0.31,
                0.17,
            );
        }

        // Damp the last thumb stroke before the next chord. From Em the
        // seventh (D) steps down to C without leaving a low B ringing.
        let pickup = if root == EM[0] { 50 } else { thumb };
        play(
            Ostinato,
            5.04,
            0.61,
            pickup,
            0.068 * backing,
            NylonGuitar,
            -0.31,
            0.17,
        );

        // A muted banjo replies on the right. At night the same notes pass
        // to a second guitar, leaving the sung rhythm unchanged at twilight.
        let mut reply = |at, pitch, level| {
            play(DayAmbience, at, 0.94, pitch, level, Banjo, 0.34, 0.19);
            play(
                NightAmbience,
                at,
                1.22,
                pitch,
                level * 0.68,
                NylonGuitar,
                0.34,
                0.26,
            );
        };
        if bar % 4 == 3 {
            reply(4.06, low, 0.143);
            reply(5.02, if bar == 15 { 62 } else { high }, 0.163);
        } else if bar % 2 == 1 {
            reply(1.08, low, 0.098);
            reply(2.02, high, 0.115);
        } else {
            reply(1.52, high, 0.09);
        }

        if bar % 2 == 0 {
            play(Percussion, 0., 0.72, root, 0.047, FrameDrum, 0., 0.08);
        } else {
            play(Sparkle, 3.15, 1.5, high, 0.052, HarpPluck, 0.23, 0.28);
        }
        play(
            Morning,
            0.12,
            2.5,
            line[0].0,
            0.074,
            DesertFlute,
            0.19,
            0.29,
        );
        play(
            Evening,
            0.21,
            5.35,
            root + 12,
            0.086,
            ChamberStrings,
            -0.2,
            0.28,
        );
    }
    RichMusicLoop::new(SCORE.len() as f32 * 6. * EIGHTH, notes)
}

pub(super) fn victory() -> Vec<ScheduledNote> {
    // The first three notes of the refrain, with an upward turn.
    vec![
        ScheduledNote::new(0., 0.67, 43., 0.16, SoftBass, 0., 0.14),
        ScheduledNote::new(0., 0.3, 67., 0.27, NylonGuitar, -0.06, 0.22),
        ScheduledNote::new(0.17, 0.23, 59., 0.125, Banjo, 0.24, 0.16),
        ScheduledNote::new(0.34, 0.16, 71., 0.24, NylonGuitar, -0.06, 0.2),
        ScheduledNote::new(0.51, 0.27, 69., 0.21, NylonGuitar, -0.06, 0.21),
        ScheduledNote::new(0.82, 0.17, 71., 0.22, NylonGuitar, -0.06, 0.21),
        ScheduledNote::new(0.97, 0.84, 55., 0.16, NylonGuitar, -0.23, 0.22),
        ScheduledNote::new(1., 0.8, 59., 0.13, NylonGuitar, 0.21, 0.22),
        ScheduledNote::new(1.03, 0.8, 74., 0.245, NylonGuitar, 0., 0.26),
    ]
}

pub(super) fn try_again() -> Vec<ScheduledNote> {
    vec![
        ScheduledNote::new(0., 0.33, 69., 0.215, NylonGuitar, 0.06, 0.23),
        ScheduledNote::new(0.36, 0.34, 67., 0.2, NylonGuitar, 0., 0.24),
        ScheduledNote::new(0.76, 0.85, 64., 0.2, NylonGuitar, -0.06, 0.28),
        ScheduledNote::new(0.8, 0.78, 55., 0.113, NylonGuitar, 0.22, 0.24),
    ]
}
