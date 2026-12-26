//! Ripples on the Pond. Four six-second phrases in 2/4, measured in sixteenths.
use super::{LoopVoiceRole::*, RichLoopNote, RichMusicLoop, ScheduledNote};
use crate::voice::Timbre::{self, *};

pub(super) const BPM: f32 = 80.;
const STEP: f32 = 15. / BPM;

// Bass and three open strings, soloist, then (onset, pitch, length).
type Bar = ([u8; 4], Timbre, &'static [(u8, u8, u8)]);
const SCORE: [Bar; 16] = [
    // A. A ripple spreads out from the first pluck.
    (
        [38, 50, 57, 66],
        Koto,
        &[(0, 62, 2), (3, 66, 1), (4, 69, 3)],
    ),
    ([45, 52, 57, 64], Koto, &[(1, 71, 1), (2, 69, 3)]),
    (
        [47, 54, 59, 62],
        Koto,
        &[(0, 66, 3), (4, 62, 1), (5, 66, 1), (6, 71, 2)],
    ),
    ([40, 52, 59, 64], Koto, &[(1, 69, 1), (2, 64, 4)]),
    // A'. The flute picks up the last note. The koto answers off the beat.
    ([38, 50, 57, 64], Shakuhachi, &[(0, 64, 3), (3, 66, 4)]),
    (
        [42, 54, 57, 66],
        Koto,
        &[(1, 57, 2), (3, 62, 1), (4, 66, 3)],
    ),
    ([47, 54, 59, 62], Shakuhachi, &[(0, 69, 2), (2, 71, 5)]),
    (
        [45, 52, 57, 64],
        Koto,
        &[(1, 64, 1), (2, 62, 2), (5, 57, 3)],
    ),
    // B. A single breath over the bridge.
    (
        [47, 54, 59, 62],
        Shakuhachi,
        &[(0, 66, 3), (3, 69, 1), (4, 71, 5)],
    ),
    ([45, 52, 57, 64], Shakuhachi, &[(1, 74, 5), (6, 71, 2)]),
    ([42, 54, 57, 62], Shakuhachi, &[(0, 69, 5), (5, 66, 2)]),
    ([40, 52, 59, 64], Shakuhachi, &[(0, 64, 6)]),
    // C. Shortening replies. The final open string rings through the seam.
    (
        [38, 50, 57, 66],
        Koto,
        &[(0, 62, 2), (2, 66, 1), (3, 69, 1), (4, 74, 3)],
    ),
    ([47, 54, 59, 62], Shakuhachi, &[(0, 71, 4), (4, 66, 3)]),
    ([45, 52, 57, 64], Koto, &[(1, 69, 2), (3, 64, 3)]),
    (
        [38, 50, 57, 62],
        Koto,
        &[(0, 66, 2), (2, 64, 2), (6, 57, 5)],
    ),
];

pub(super) fn arrangement() -> RichMusicLoop {
    let mut notes = Vec::with_capacity(320);
    for (bar, ([bass, lo, mid, hi], solo, line)) in SCORE.iter().copied().enumerate() {
        let mut play = |role, at: f32, len: f32, key: u8, level, voice, pan, room| {
            notes.push(RichLoopNote {
                role,
                note: ScheduledNote::new(
                    (bar as f32 * 8. + at) * STEP,
                    len * STEP,
                    key as f32,
                    level,
                    voice,
                    pan,
                    room,
                ),
            });
        };
        let (gain, side) = if solo == Koto {
            (0.38, -0.16)
        } else {
            (0.215, 0.12)
        };
        for &(at, key, len) in line {
            play(
                Melody,
                at as f32,
                len as f32 - 0.12,
                key,
                gain,
                solo,
                side,
                0.35,
            );
        }
        play(Bass, 0., 6.9, bass, 0.18, SoftBass, 0., 0.16);
        play(Pad, 0., 7.92, lo, 0.14, WarmPad, -0.22, 0.3);
        play(Pad, 0.18, 7.82, mid, 0.115, WarmPad, 0.22, 0.3);
        let echo = if bar % 2 == 0 { hi } else { mid };
        // A loose broken chord with a pair of closely spaced grace notes.
        for (at, key, gain) in [
            (0.09, lo, 0.14),
            (2.16, mid, 0.085),
            (4.82, hi, 0.059),
            (5.17, echo, 0.098),
        ] {
            play(Ostinato, at, 1.49, key, gain, HarpPluck, -0.34, 0.26);
        }
        play(Sparkle, 6.57, 1.8, echo + 12, 0.061, Koto, 0.42, 0.42);
        if bar % 2 == 0 {
            play(Percussion, 0., 0.69, 40, 0.115, FrameDrum, 0.04, 0.12);
        } else {
            play(Percussion, 3.94, 0.6, lo, 0.043, SlitDrum, 0.25, 0.17);
        }
        play(Morning, 1., 4.1, hi, 0.098, Shakuhachi, -0.35, 0.38);
        play(Morning, 5.94, 1.52, mid + 12, 0.094, HarpPluck, 0.26, 0.39);
        play(DayAmbience, 1.54, 1.6, mid, 0.128, Koto, 0.28, 0.26);
        play(DayAmbience, 3.92, 2.3, hi, 0.117, Koto, 0.32, 0.25);
        play(DayAmbience, 6.05, 0.64, 45, 0.065, FrameDrum, -0.18, 0.11);
        play(Evening, 0.42, 7.28, hi, 0.152, ChamberStrings, -0.25, 0.37);
        play(
            NightAmbience,
            0.63,
            7.22,
            lo,
            0.125,
            ChamberStrings,
            0.17,
            0.42,
        );
        play(
            NightAmbience,
            if bar % 2 == 0 { 5.6 } else { 2.4 },
            2.2,
            echo + 12,
            0.116,
            Celesta,
            0.32,
            0.4,
        );
    }
    RichMusicLoop::new(SCORE.len() as f32 * 8. * STEP, notes)
}

pub(super) fn victory() -> Vec<ScheduledNote> {
    vec![
        ScheduledNote::new(0., 0.57, 50., 0.31, Koto, -0.18, 0.28),
        ScheduledNote::new(0.16, 0.35, 57., 0.34, Koto, -0.1, 0.31),
        ScheduledNote::new(0.28, 0.39, 62., 0.42, Koto, -0.02, 0.31),
        ScheduledNote::new(0.42, 0.38, 66., 0.39, Koto, 0.06, 0.32),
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
