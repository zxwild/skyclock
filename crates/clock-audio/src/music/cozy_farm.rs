//! The Way Home. A two-beat air in A major, measured in eighth notes.
//! A half note takes 0.75 seconds. The two pickup notes live in bar sixteen.
use super::{LoopVoiceRole::*, RichLoopNote, RichMusicLoop, ScheduledNote};
use crate::voice::Timbre::*;

pub(super) const BPM: f32 = 80.;
const STEP: f32 = 60. / (4. * BPM);

// Bass, three guitar strings, then (onset, melody pitch, duration).
type Bar = ([u8; 4], &'static [(u8, u8, u8)]);
const SCORE: [Bar; 16] = [
    // A. Leap up a fourth, linger, then leave the question open.
    (
        [45, 52, 57, 61],
        &[(0, 69, 4), (4, 68, 1), (5, 66, 2), (7, 64, 1)],
    ),
    ([42, 54, 57, 61], &[(0, 66, 3), (3, 69, 1), (4, 73, 3)]),
    (
        [38, 50, 57, 66],
        &[(0, 71, 2), (2, 69, 1), (3, 66, 2), (5, 69, 2)],
    ),
    ([40, 52, 56, 59], &[(0, 68, 4), (6, 64, 1), (7, 64, 1)]),
    // A'. Same beginning, resolving to the open A string.
    (
        [45, 52, 57, 61],
        &[(0, 69, 4), (4, 68, 1), (5, 66, 2), (7, 64, 1)],
    ),
    ([38, 50, 54, 57], &[(0, 66, 3), (3, 69, 1), (4, 74, 3)]),
    (
        [40, 52, 56, 59],
        &[(0, 73, 2), (2, 71, 2), (4, 68, 2), (6, 71, 2)],
    ),
    ([45, 52, 57, 61], &[(0, 69, 5), (7, 68, 1)]),
    // B. F-sharp minor. One high E, with space around the bow change.
    (
        [42, 54, 57, 61],
        &[(0, 66, 2), (2, 69, 1), (3, 71, 1), (4, 73, 4)],
    ),
    ([37, 52, 56, 61], &[(0, 76, 5), (5, 73, 2)]),
    (
        [38, 50, 54, 57],
        &[(0, 74, 3), (3, 73, 1), (4, 71, 2), (6, 69, 2)],
    ),
    ([40, 52, 56, 59], &[(0, 68, 4), (6, 64, 1), (7, 64, 1)]),
    // C. A guitar reprise, handed back to the fiddle at the cadence.
    (
        [45, 52, 57, 61],
        &[(0, 69, 4), (4, 68, 1), (5, 66, 2), (7, 64, 1)],
    ),
    (
        [38, 50, 54, 57],
        &[(0, 66, 3), (3, 69, 1), (4, 71, 2), (6, 74, 2)],
    ),
    (
        [40, 52, 56, 59],
        &[(0, 73, 2), (2, 71, 1), (3, 68, 2), (5, 64, 1), (6, 68, 2)],
    ),
    ([45, 52, 57, 61], &[(0, 69, 5), (6, 64, 1), (7, 64, 1)]),
];

pub(super) fn arrangement() -> RichMusicLoop {
    let mut notes = Vec::with_capacity(320);
    for (bar, ([bass, lo, mid, hi], line)) in SCORE.iter().copied().enumerate() {
        let mut play = |role, at: f32, len: f32, key: u8, gain, voice, pan, room| {
            notes.push(RichLoopNote {
                role,
                note: ScheduledNote::new(
                    (bar as f32 * 8. + at) * STEP,
                    len * STEP,
                    key as f32,
                    gain,
                    voice,
                    pan,
                    room,
                ),
            });
        };
        for &(beat, pitch, length) in line {
            let at = beat as f32;
            let len = length as f32;
            let accent = if length == 1 { 0.81 } else { 1. };
            // Shared cadences keep the tune intact while daylight crossfades the soloists.
            if bar == 12 || (bar == 13 && beat < 4) {
                play(
                    Melody,
                    at,
                    len,
                    pitch,
                    0.30 * accent,
                    NylonGuitar,
                    -0.09,
                    0.28,
                );
            } else if length >= 4 && bar % 4 == 3 {
                play(Melody, at, len, pitch, 0.25, Fiddle, 0.05, 0.32);
            } else {
                play(
                    DayAmbience,
                    at,
                    len - 0.13,
                    pitch,
                    0.27 * accent,
                    Fiddle,
                    0.05,
                    0.3,
                );
                play(
                    NightAmbience,
                    at,
                    len,
                    pitch,
                    0.30 * accent,
                    NylonGuitar,
                    -0.09,
                    0.38,
                );
            }
        }
        let soft = if bar == 9 { 0.52 } else { 1. };
        play(Bass, 0., 5.8, bass, 0.17, SoftBass, 0., 0.14);
        play(Pad, 0., 7.82, lo, 0.12, WarmPad, -0.29, 0.29);
        play(Pad, 0.19, 7.81, mid, 0.099, WarmPad, 0.29, 0.3);
        let last = if bar % 2 == 0 { mid } else { hi };
        for (at, key, level) in [
            (0.05, lo, 0.158),
            (1.13, mid, 0.092),
            (2.06, hi, 0.14),
            (4.04, mid, 0.129),
            (5.21, lo, 0.078),
            (6.09, last, 0.093),
        ] {
            play(
                Ostinato,
                at,
                1.72,
                key,
                level * soft * 1.15,
                NylonGuitar,
                -0.34,
                0.19,
            );
        }
        if bar % 4 == 3 {
            play(DayAmbience, 4.35, 0.8, mid, 0.157, Banjo, 0.38, 0.24);
            play(DayAmbience, 5.17, 0.76, hi, 0.135, Banjo, 0.38, 0.27);
        } else if bar % 2 == 0 {
            play(Percussion, 0., 0.8, 42, 0.086, FrameDrum, 0.05, 0.1);
        }
        if bar % 2 == 1 {
            play(Sparkle, 2.4, 1.83, mid + 12, 0.063, HarpPluck, 0.39, 0.39);
        }
        play(Morning, 0., 4.12, line[0].1, 0.13, DesertFlute, 0.19, 0.34);
        play(
            Evening,
            0.3,
            7.6,
            bass + 12,
            0.195,
            ChamberStrings,
            -0.21,
            0.31,
        );
    }
    RichMusicLoop::new(SCORE.len() as f32 * 8. * STEP, notes)
}

pub(super) fn victory() -> Vec<ScheduledNote> {
    vec![
        ScheduledNote::new(0., 0.54, 45., 0.24, SoftBass, 0., 0.18),
        ScheduledNote::new(0., 0.29, 57., 0.26, Banjo, -0.18, 0.2),
        ScheduledNote::new(0.15, 0.28, 61., 0.24, Banjo, -0.12, 0.2),
        ScheduledNote::new(0.28, 0.32, 64., 0.29, Banjo, -0.05, 0.21),
        ScheduledNote::new(0.46, 0.38, 69., 0.31, Fiddle, 0.08, 0.26),
        ScheduledNote::new(0.83, 0.16, 71., 0.25, Fiddle, 0.08, 0.29),
        ScheduledNote::new(1., 0.73, 73., 0.28, Fiddle, 0.08, 0.31),
        ScheduledNote::new(1.01, 0.84, 69., 0.28, NylonGuitar, -0.25, 0.26),
        ScheduledNote::new(1.04, 0.8, 57., 0.26, NylonGuitar, 0.23, 0.25),
    ]
}

pub(super) fn try_again() -> Vec<ScheduledNote> {
    vec![
        ScheduledNote::new(0., 0.45, 71., 0.29, NylonGuitar, 0.14, 0.28),
        ScheduledNote::new(0.39, 0.48, 68., 0.26, NylonGuitar, 0., 0.28),
        ScheduledNote::new(0.84, 0.85, 64., 0.28, NylonGuitar, -0.11, 0.35),
        ScheduledNote::new(0.88, 0.82, 57., 0.18, NylonGuitar, 0.16, 0.33),
    ]
}
