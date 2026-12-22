//! The Jade Temple — a marimba call and an ocarina answer over eight bars in 4/4.
//! Build the entire score at registration. Playback uses the shared cursor and pool.
use super::{LoopVoiceRole::*, RichLoopNote, RichMusicLoop, ScheduledNote};
use crate::voice::Timbre::*;

pub(super) const BPM: f32 = 102.0;
const BEAT: f32 = 60.0 / BPM;

pub(super) fn arrangement() -> RichMusicLoop {
    let mut notes = Vec::with_capacity(180);
    let mut play =
        |role, beat: f32, beats: f32, pitch: f32, gain: f32, timbre, pan: f32, room: f32| {
            notes.push(RichLoopNote {
                role,
                note: ScheduledNote::new(beat * BEAT, beats * BEAT, pitch, gain, timbre, pan, room),
            });
        };
    // E6, Amaj9, C#m7, Bsus, Amaj9, E/G#, Bsus, E6. Leave breathing space
    // between phrases and trade the upper and lower parts in the second half.
    for (bar, (bass, low, high)) in [
        (40., 56., 59.),
        (45., 59., 64.),
        (37., 56., 64.),
        (35., 54., 64.),
        (45., 59., 64.),
        (44., 59., 64.),
        (35., 54., 64.),
        (40., 56., 61.),
    ]
    .into_iter()
    .enumerate()
    {
        let b = bar as f32 * 4.;
        play(Pad, b, 3.64, low, 0.116, WarmPad, -0.36, 0.31);
        play(Pad, b + 0.12, 3.51, high, 0.105, WarmPad, 0.34, 0.33);
        play(Bass, b, 1.31, bass, 0.31, SoftBass, 0., 0.09);
        play(
            Bass,
            b + 2.5,
            0.72,
            if bar == 5 { 47. } else { bass + 7. },
            0.20,
            SoftBass,
            0.,
            0.1,
        );
        for (offset, key) in [(0.75, low), (1.5, high), (2.75, low + 12.)] {
            play(Ostinato, b + offset, 0.30, key, 0.18, Marimba, -0.29, 0.23);
        }
        if bar > 0 && bar < 7 {
            let accent = if bar == 4 || bar == 5 { 1.12 } else { 0.87 };
            play(
                Percussion,
                b,
                0.24,
                45.,
                0.26 * accent,
                FrameDrum,
                -0.10,
                0.11,
            );
            play(
                Percussion,
                b + 1.75,
                0.26,
                52.,
                0.25 * accent,
                SlitDrum,
                0.21,
                0.22,
            );
            play(
                Percussion,
                b + 3.,
                0.25,
                47.,
                0.22 * accent,
                SlitDrum,
                0.16,
                0.16,
            );
            for (at, vel) in [(0.5, 0.09), (1.52, 0.14), (2.51, 0.085), (3.54, 0.12)] {
                play(
                    Percussion,
                    b + at,
                    0.11,
                    99.,
                    vel * accent,
                    Shaker,
                    -0.36,
                    0.06,
                );
            }
        }
        // Overlapping short envelopes keep the brook continuous, even at the seam.
        for at in [b, b + 2.] {
            play(Pad, at, 2.12, 73., 0.068, Waterfall, 0.47, 0.14);
        }
    }

    // E major pentatonic: E F# G# B C#. The opening three notes reappear
    // in both answer cues, so the child hears the same musical character.
    for (at, midi, len) in [
        (0., 64., 0.62),
        (0.5, 68., 0.42),
        (1., 71., 0.64),
        (2., 73., 0.55),
        (3.25, 71., 0.56),
        (4., 68., 0.52),
        (4.75, 66., 0.38),
        (5.25, 64., 0.68),
        (6.5, 71., 0.43),
        (7., 73., 0.53),
        (10.5, 68., 0.32),
        (11., 71., 0.41),
        (14.25, 66., 0.44),
        (15., 71., 0.6),
        (16., 73., 0.5),
        (16.5, 76., 0.42),
        (17., 80., 0.55),
        (18.5, 76., 0.56),
        (19., 73., 0.62),
        (20., 71., 0.48),
        (21.25, 68., 0.46),
        (22., 66., 0.43),
        (23., 64., 0.55),
        (25.5, 66., 0.35),
        (26., 71., 0.52),
        (28., 68., 0.54),
        (28.5, 66., 0.47),
        (29., 64., 0.82),
        (30.75, 59., 0.44),
        (31.5, 66., 0.33),
    ] {
        play(
            Melody,
            at,
            len,
            midi,
            if at < 8. { 0.43 } else { 0.33 },
            Marimba,
            -0.1,
            0.32,
        );
    }
    for (at, midi, len) in [
        (7.5, 71., 0.38),
        (8., 76., 1.28),
        (9.5, 73., 0.46),
        (10., 71., 1.17),
        (11.5, 68., 0.42),
        (12., 66., 0.83),
        (13., 68., 0.42),
        (13.5, 71., 1.45),
        (15.5, 73., 0.38),
        (16., 76., 1.42),
        (17.5, 78., 0.46),
        (18., 80., 0.92),
        (19., 78., 0.42),
        (19.5, 76., 1.6),
        (21.5, 71., 0.44),
        (22., 73., 1.06),
        (23.5, 68., 0.45),
        (24., 71., 1.36),
        (26.5, 68., 0.47),
        (27., 66., 0.91),
        (28., 64., 1.88),
    ] {
        play(Melody, at, len, midi, 0.285, Ocarina, 0.14, 0.42);
    }
    for (at, key) in [
        (3.5, 83.),
        (7.25, 85.),
        (17., 88.),
        (19.5, 83.),
        (24., 78.),
        (30., 76.),
    ] {
        play(Sparkle, at, 0.44, key, 0.115, CrystalChime, 0.44, 0.55);
    }
    for at in [2.32, 12.89, 21.36, 29.8] {
        play(Pad, at, 0.48, 83., 0.052, NoiseBrush, -0.53, 0.22);
    }
    // Two distant cricket calls with uneven chirps. The sequencer skips silent
    // day/night parts before allocating a voice.
    for at in [1.68, 9.7, 22.7, 26.94] {
        for dt in [0., 0.146, 0.30] {
            play(
                NightAmbience,
                at + dt,
                0.064,
                102.,
                0.025,
                Ocarina,
                -0.58,
                0.19,
            );
        }
    }
    for (role, at, len, from, to, velocity, instrument, pan) in [
        (DayAmbience, 2.67, 0.25, 86., 92., 0.071, Ocarina, -0.61),
        (DayAmbience, 3.04, 0.33, 93., 87., 0.062, Ocarina, -0.61),
        (DayAmbience, 14.92, 0.21, 88., 95., 0.066, Ocarina, 0.52),
        (DayAmbience, 15.23, 0.26, 91., 88., 0.059, Ocarina, 0.52),
        (NightAmbience, 5.57, 0.28, 62., 55., 0.13, SlitDrum, 0.43),
        (NightAmbience, 5.99, 0.19, 66., 55., 0.10, SlitDrum, 0.43),
        (NightAmbience, 18.68, 0.31, 64., 52., 0.13, SlitDrum, -0.52),
        (Sparkle, 6.09, 0.16, 69., 91., 0.06, Ocarina, 0.5),
        (Sparkle, 23.28, 0.14, 71., 93., 0.054, Ocarina, 0.43),
    ] {
        notes.push(RichLoopNote {
            role,
            note: ScheduledNote::with_slide(
                at * BEAT,
                len * BEAT,
                from,
                to,
                velocity,
                instrument,
                pan,
                0.36,
            ),
        });
    }
    RichMusicLoop::new(32. * BEAT, notes)
}

pub(super) fn victory() -> Vec<ScheduledNote> {
    let mut notes = Vec::with_capacity(16);
    for (i, key) in [64., 68., 71., 73., 76., 80., 83.].into_iter().enumerate() {
        let t = i as f32 * 0.145;
        notes.push(ScheduledNote::new(
            t,
            0.26,
            key,
            0.51,
            Marimba,
            -0.25 + t * 0.48,
            0.34,
        ));
    }
    for (t, len, key, gain, voice) in [
        (0., 0.2, 46., 0.44, FrameDrum),
        (0.29, 0.22, 52., 0.37, SlitDrum),
        (0.43, 0.21, 73., 0.31, Ocarina),
        (0.58, 0.23, 76., 0.37, Ocarina),
        (0.87, 0.21, 47., 0.38, SlitDrum),
        (0.88, 0.32, 71., 0.33, Ocarina),
        (1.17, 0.61, 76., 0.45, Ocarina),
        (1.17, 0.50, 88., 0.27, CrystalChime),
        (1.17, 0.46, 64., 0.42, Marimba),
    ] {
        notes.push(ScheduledNote::new(t, len, key, gain, voice, 0.07, 0.32));
    }
    notes.sort_by(|a, b| a.start_sec.total_cmp(&b.start_sec));
    notes
}

pub(super) fn correction() -> Vec<ScheduledNote> {
    vec![
        ScheduledNote::new(0., 0.34, 71., 0.34, Ocarina, 0.08, 0.41),
        ScheduledNote::new(0.03, 0.5, 52., 0.28, Marimba, -0.18, 0.37),
        ScheduledNote::new(0.35, 0.25, 68., 0.32, Ocarina, 0.02, 0.41),
        ScheduledNote::new(0.63, 0.34, 66., 0.29, Ocarina, 0., 0.44),
        ScheduledNote::new(0.96, 0.59, 64., 0.26, Ocarina, -0.08, 0.47),
        ScheduledNote::new(1.05, 0.33, 59., 0.24, Marimba, 0.18, 0.35),
        ScheduledNote::new(1.32, 0.41, 64., 0.26, Marimba, 0.12, 0.42),
    ]
}
