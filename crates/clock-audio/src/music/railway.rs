//! The Mail Express, 6/8. The two rail joints fall just before the second pulse.
//! Times in the arrangement are eighth notes. The sequencer stores seconds.
use super::{LoopVoiceRole::*, RichLoopNote, RichMusicLoop, ScheduledNote};
use crate::voice::Timbre::*;

pub(super) const BPM: f32 = 80.;
const EIGHTH: f32 = 60. / (3. * BPM);

// Bass and three upper voices, with inversions to keep the inner parts close.
const HARMONY: [[u8; 4]; 16] = [
    [43, 55, 59, 62],
    [40, 55, 59, 64],
    [36, 55, 60, 64],
    [38, 54, 57, 62],
    [47, 55, 59, 62],
    [45, 55, 60, 64],
    [40, 55, 59, 64],
    [38, 54, 57, 62],
    [36, 55, 60, 64],
    [47, 55, 59, 62],
    [45, 57, 60, 64],
    [38, 54, 57, 62],
    [43, 55, 59, 62],
    [40, 55, 59, 64],
    [36, 55, 60, 64],
    [38, 54, 57, 62],
];

// (pitch, length). A zero pitch leaves a breath for the answering instrument.
const THEME: [&[(u8, u8)]; 16] = [
    // A. A short upbeat and a rising third over the rocking piano.
    &[(0, 1), (71, 1), (74, 1), (76, 2), (74, 1)],
    &[(71, 3), (67, 2), (69, 1)],
    &[(72, 2), (71, 1), (67, 2), (64, 1)],
    &[(66, 1), (69, 1), (74, 3), (0, 1)],
    // A'. The accordion carries the motif over the bar line.
    &[(71, 1), (74, 1), (76, 1), (79, 2), (76, 1)],
    &[(76, 2), (72, 1), (69, 3)],
    &[(67, 2), (71, 1), (76, 2), (74, 1)],
    &[(69, 3), (66, 2), (0, 1)],
    // B. Longer bows on the open viaduct.
    &[(64, 2), (67, 1), (72, 3)],
    &[(74, 4), (71, 2)],
    &[(69, 2), (72, 1), (76, 3)],
    &[(78, 3), (74, 2), (0, 1)],
    // C. Piano in the lower register, ending on the dominant.
    &[(71, 2), (67, 1), (62, 2), (64, 1)],
    &[(67, 2), (71, 1), (76, 2), (71, 1)],
    &[(72, 3), (67, 1), (64, 1), (67, 1)],
    &[(69, 2), (66, 1), (62, 2), (69, 1)],
];

pub(super) fn arrangement() -> RichMusicLoop {
    let mut notes = Vec::with_capacity(320);
    for (bar, [bass, lo, mid, hi]) in HARMONY.into_iter().enumerate() {
        let mut play = |role, offset: f32, length: f32, pitch: u8, gain, timbre, pan, room| {
            let start = (bar as f32 * 6. + offset) * EIGHTH;
            notes.push(RichLoopNote {
                role,
                note: ScheduledNote::new(
                    start,
                    length * EIGHTH,
                    pitch as f32,
                    gain,
                    timbre,
                    pan,
                    room,
                ),
            });
        };
        let section = bar / 4;
        let (lead, gain) = match section {
            1 => (Accordion, 0.22),
            2 => (ChamberStrings, 0.29),
            _ => (FeltPiano, 0.31),
        };
        let mut beat = 0.;
        for &(pitch, length) in THEME[bar] {
            if pitch != 0 {
                let accent = if beat == 3. { 1. } else { 0.90 };
                play(
                    Melody,
                    beat,
                    length as f32 - 0.09,
                    pitch,
                    gain * accent,
                    lead,
                    -0.06,
                    0.23,
                );
            }
            beat += length as f32;
        }
        debug_assert_eq!(beat, 6.);
        play(Bass, 0., 1.82, bass, 0.25, SoftBass, 0., 0.08);
        play(Bass, 3., 1.37, lo - 12, 0.19, SoftBass, 0., 0.08);
        play(Pad, 0.08, 5.45, mid, 0.09, WarmPad, 0.21, 0.27);
        for (i, key) in [lo, mid, hi, if bar % 2 == 0 { mid } else { lo }]
            .into_iter()
            .enumerate()
        {
            play(
                Ostinato,
                [0., 1.03, 3., 4.04][i],
                0.62,
                key,
                if i % 2 == 0 { 0.14 } else { 0.10 },
                FeltPiano,
                -0.32,
                0.16,
            );
        }
        // Light, offset pairs, with a four-bar break for the strings.
        if section != 2 {
            play(Percussion, 0., 0.35, 42, 0.105, FrameDrum, 0., 0.07);
            play(Percussion, 2.12, 0.24, lo, 0.092, SlitDrum, -0.25, 0.09);
            play(Percussion, 2.62, 0.19, hi, 0.063, SlitDrum, 0.23, 0.1);
        }
        play(Sparkle, 5.01, 0.78, mid + 12, 0.086, HarpPluck, 0.39, 0.26);
        play(DayAmbience, 3.10, 1.38, mid, 0.085, Accordion, 0.32, 0.15);
        play(Morning, 1.06, 1.43, hi + 12, 0.105, DesertFlute, 0.32, 0.3);
        play(
            Morning,
            4.06,
            1.33,
            mid + 12,
            0.091,
            DesertFlute,
            0.28,
            0.29,
        );
        play(Evening, 0.16, 4.74, hi, 0.128, ChamberStrings, -0.23, 0.32);
        play(
            NightAmbience,
            if bar % 2 == 0 { 2. } else { 4. },
            1.16,
            lo + 24,
            0.103,
            Celesta,
            0.39,
            0.36,
        );
    }
    RichMusicLoop::new(16. * 6. * EIGHTH, notes)
}

pub(super) fn victory() -> Vec<ScheduledNote> {
    vec![
        ScheduledNote::new(0., 0.68, 43., 0.28, SoftBass, 0., 0.13),
        ScheduledNote::new(0., 0.23, 67., 0.34, FeltPiano, -0.21, 0.21),
        ScheduledNote::new(0.04, 0.24, 62., 0.33, SteamWhistle, -0.12, 0.34),
        ScheduledNote::new(0.16, 0.25, 71., 0.3, FeltPiano, -0.09, 0.2),
        ScheduledNote::new(0.32, 0.26, 74., 0.29, FeltPiano, 0.09, 0.21),
        ScheduledNote::new(0.48, 0.52, 67., 0.36, SteamWhistle, 0.12, 0.39),
        ScheduledNote::new(0.48, 0.64, 79., 0.25, Celesta, 0.31, 0.4),
    ]
}
pub(super) fn try_again() -> Vec<ScheduledNote> {
    vec![
        ScheduledNote::new(0., 0.77, 55., 0.16, FeltPiano, -0.21, 0.2),
        ScheduledNote::new(0., 0.25, 71., 0.28, FeltPiano, 0.18, 0.23),
        ScheduledNote::new(0.26, 0.27, 69., 0.23, FeltPiano, 0.08, 0.23),
        ScheduledNote::new(0.55, 0.64, 67., 0.21, FeltPiano, 0., 0.27),
    ]
}
