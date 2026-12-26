//! Transfer Orbit. A half-time bass pulse under a shifting three-plus-three-plus-two arpeggio.
//! Positions are in eighth notes. The sequencer stretches the entire score at night.
use super::{LoopVoiceRole::*, RichLoopNote, RichMusicLoop, ScheduledNote};
use crate::voice::Timbre::*;

pub(super) const BPM: f32 = 160.;
const STEP: f32 = 30. / BPM;

// D major, with a suspended dominant at the return. Each row holds the bass,
// three notes of the arpeggio and a call in the upper register.
type Bar = ([u8; 4], &'static [(u8, u8)]);
const SCORE: [Bar; 16] = [
    // A. A short rising call, then a long answer.
    (
        [38, 54, 57, 62],
        &[(0, 1), (66, 2), (69, 1), (76, 3), (74, 1)],
    ),
    ([45, 52, 57, 61], &[(73, 4), (69, 2), (64, 2)]),
    ([47, 54, 59, 62], &[(66, 3), (71, 1), (74, 3), (69, 1)]),
    ([43, 55, 59, 62], &[(67, 5), (0, 2), (62, 1)]),
    // A'. The reply starts early, on the previous bar's last eighth.
    ([42, 54, 57, 62], &[(66, 2), (69, 2), (76, 2), (78, 2)]),
    ([40, 52, 55, 59], &[(79, 3), (76, 2), (71, 3)]),
    ([43, 55, 59, 62], &[(74, 3), (71, 2), (67, 2), (69, 1)]),
    ([45, 52, 57, 61], &[(73, 3), (69, 3), (0, 2)]),
    // B. Long bowed notes over a descending bass.
    ([47, 54, 59, 62], &[(71, 5), (74, 3)]),
    ([45, 54, 57, 62], &[(76, 4), (78, 4)]),
    ([43, 55, 59, 62], &[(79, 3), (74, 2), (71, 3)]),
    ([40, 52, 55, 59], &[(76, 6), (0, 2)]),
    // C. Short echoes settle back onto the open fifth.
    ([43, 55, 59, 62], &[(74, 2), (71, 1), (69, 2), (67, 3)]),
    ([42, 54, 57, 62], &[(69, 3), (66, 2), (62, 3)]),
    ([40, 52, 55, 59], &[(64, 3), (67, 1), (71, 2), (76, 2)]),
    ([45, 52, 57, 62], &[(74, 2), (69, 3), (64, 2), (0, 1)]),
];

pub(super) fn arrangement() -> RichMusicLoop {
    let mut notes = Vec::with_capacity(320);
    for (bar, ([bass, lo, mid, hi], line)) in SCORE.iter().copied().enumerate() {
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
        let (voice, gain) = match bar / 4 {
            1 => (Vibraphone, 0.29),
            2 => (ChamberStrings, 0.28),
            _ => (SynthLead, 0.22),
        };
        let mut pos = 0.;
        for &(key, length) in line {
            if key > 0 {
                play(
                    Melody,
                    pos,
                    length as f32 - 0.12,
                    key,
                    gain,
                    voice,
                    -0.07,
                    0.32,
                );
            }
            pos += length as f32;
        }
        debug_assert_eq!(pos, 8.);
        play(Bass, 0., 3.34, bass, 0.26, SoftBass, 0., 0.08);
        play(Bass, 4.5, 2.55, lo - 12, 0.18, SoftBass, 0., 0.09);
        play(Pad, 0.08, 7.36, mid, 0.126, WarmPad, 0.18, 0.33);
        let turn = if bar % 2 == 0 { hi } else { mid };
        for (i, (beat, pitch)) in [
            (0., lo),
            (1., mid),
            (3., hi),
            (4., lo),
            (6., turn),
            (7., mid),
        ]
        .into_iter()
        .enumerate()
        {
            play(
                Ostinato,
                beat,
                0.71,
                pitch,
                if i % 2 == 0 { 0.123 } else { 0.073 },
                HarpPluck,
                -0.39,
                0.21,
            );
        }
        play(Percussion, 0., 0.5, 40, 0.108, FrameDrum, 0., 0.09);
        if bar / 4 != 2 {
            play(Percussion, 4., 0.46, mid, 0.082, SlitDrum, 0.26, 0.13);
        }
        play(
            Sparkle,
            5.5,
            1.04,
            turn + 12,
            0.066,
            CrystalChime,
            0.42,
            0.38,
        );
        play(Morning, 2., 2.36, mid + 12, 0.126, Celesta, -0.28, 0.34);
        play(DayAmbience, 3.12, 2.84, hi, 0.113, SynthLead, 0.31, 0.26);
        play(Evening, 0.26, 6.79, lo, 0.145, ChamberStrings, -0.27, 0.38);
        play(
            NightAmbience,
            1.5,
            3.24,
            lo + 12,
            0.125,
            Vibraphone,
            0.32,
            0.37,
        );
    }
    RichMusicLoop::new(SCORE.len() as f32 * 8. * STEP, notes)
}

pub(super) fn victory() -> Vec<ScheduledNote> {
    vec![
        ScheduledNote::new(0., 0.88, 38., 0.27, SoftBass, 0., 0.13),
        ScheduledNote::new(0., 0.15, 62., 0.34, SynthLead, -0.14, 0.25),
        ScheduledNote::new(0.14, 0.15, 69., 0.33, SynthLead, 0., 0.25),
        ScheduledNote::new(0.28, 0.31, 74., 0.35, SynthLead, 0.12, 0.26),
        ScheduledNote::new(0.28, 0.73, 66., 0.22, ChamberStrings, -0.21, 0.28),
        ScheduledNote::new(0.59, 0.14, 76., 0.27, Celesta, -0.19, 0.31),
        ScheduledNote::new(0.73, 0.56, 78., 0.31, SynthLead, 0., 0.32),
        ScheduledNote::new(0.81, 0.44, 81., 0.19, CrystalChime, 0.27, 0.37),
    ]
}

pub(super) fn try_again() -> Vec<ScheduledNote> {
    vec![
        ScheduledNote::new(0., 0.93, 47., 0.18, WarmPad, 0., 0.23),
        ScheduledNote::new(0., 0.27, 74., 0.26, Vibraphone, 0.15, 0.3),
        ScheduledNote::new(0.29, 0.24, 69., 0.23, Vibraphone, 0., 0.3),
        ScheduledNote::new(0.57, 0.57, 66., 0.21, SynthLead, -0.14, 0.33),
    ]
}
