//! Echoes of the Valley. The alphorn's rising triad returns inverted on the flute.
//! Compile once at registration, including the delayed answers from the opposite slope.
use super::{LoopVoiceRole::*, RichLoopNote, RichMusicLoop, ScheduledNote};
use crate::voice::Timbre::*;

pub(super) const BPM: f32 = 80.;
const BEAT: f32 = 60. / BPM;

pub(super) fn arrangement() -> RichMusicLoop {
    let mut notes = Vec::with_capacity(200);
    let mut play = |role, b: f32, len: f32, pitch, gain, timbre, pan, room| {
        notes.push(RichLoopNote {
            role,
            note: ScheduledNote::new(b * BEAT, len * BEAT, pitch, gain, timbre, pan, room),
        });
    };
    // Dadd9 | A/C# | Bm7 | G6 | D/F# | Em7 | Asus4 - A | D6.
    for (bar, (bass, lo, mid, hi)) in [
        (38., 57., 62., 66.),
        (37., 57., 61., 64.),
        (35., 54., 59., 62.),
        (43., 55., 59., 64.),
        (42., 57., 62., 66.),
        (40., 55., 59., 62.),
        (33., 57., 62., 64.),
        (38., 57., 62., 66.),
    ]
    .into_iter()
    .enumerate()
    {
        let b = bar as f32 * 3.;
        play(Bass, b, 1.29, bass, 0.24, SoftBass, 0., 0.09);
        play(Pad, b, 2.83, lo, 0.091, WarmPad, 0.21, 0.31);
        play(
            Evening,
            b + 0.07,
            2.66,
            hi,
            0.116,
            ChamberStrings,
            0.22,
            0.36,
        );
        play(
            NightAmbience,
            b + 0.1,
            2.72,
            hi,
            0.095,
            WarmPad,
            -0.31,
            0.35,
        );
        for (offset, key) in [(0., lo), (0.54, mid), (1., hi), (2., mid)] {
            let key = if bar == 6 && offset == 2. { 61. } else { key };
            play(
                Ostinato,
                b + offset,
                0.63,
                key,
                if offset == 0. { 0.183 } else { 0.145 },
                MountainGuitar,
                -0.29,
                0.21,
            );
        }
        play(
            Evening,
            b + 1.54,
            0.75,
            lo + 12.,
            0.14,
            MountainGuitar,
            0.31,
            0.24,
        );
        for beat in [1., 2.] {
            play(
                DayAmbience,
                b + beat,
                0.43,
                if beat == 2. { hi } else { mid },
                0.112,
                Accordion,
                0.24,
                0.17,
            );
        }
    }
    for (b, pitch, len) in [
        (0., 50., 0.84),
        (1., 54., 0.85),
        (2., 57., 1.61),
        (4., 52., 0.67),
        (11.5, 45., 0.41),
        (12., 50., 1.37),
        (13.5, 57., 0.43),
        (14., 62., 1.32),
        (16., 59., 0.79),
        (20., 57., 0.72),
        (21., 50., 1.9),
    ] {
        play(Melody, b, len, pitch, 0.31, Alphorn, -0.13, 0.39);
        if len > 1. {
            play(
                Melody,
                b + 0.72,
                len * 0.88,
                pitch,
                0.084,
                Alphorn,
                0.51,
                0.56,
            );
        }
    }
    // Small rests separate the flute's phrases from the long horn calls.
    for (b, p, len) in [
        (4.5, 69., 0.38),
        (5., 73., 0.38),
        (5.5, 76., 0.36),
        (6., 78., 0.96),
        (7.14, 74., 0.54),
        (8., 71., 0.72),
        (9., 74., 0.43),
        (9.5, 71., 0.33),
        (10., 67., 1.12),
        (16.5, 67., 0.36),
        (17., 71., 0.37),
        (17.5, 74., 0.34),
        (18., 76., 0.86),
        (19., 74., 0.4),
        (19.5, 73., 0.4),
        (20., 69., 0.74),
        (21., 74., 1.48),
    ] {
        play(DayAmbience, b, len, p, 0.164, DesertFlute, 0.19, 0.32);
        play(Morning, b, len, p - 12., 0.141, DesertFlute, -0.18, 0.36);
    }
    for (b, n) in [(1.78, 74.), (8.56, 71.), (15.46, 79.), (22.52, 81.)] {
        play(Sparkle, b, 0.58, n, 0.068, MusicBoxBell, 0.39, 0.44);
        play(
            NightAmbience,
            b + 0.5,
            0.66,
            n - 12.,
            0.067,
            CrystalChime,
            -0.41,
            0.37,
        );
    }
    for b in [2.73, 9.35, 17.71] {
        play(DayAmbience, b, 0.53, 62., 0.074, Cowbell, -0.53, 0.3);
        play(
            DayAmbience,
            b + 0.39,
            0.37,
            69.,
            0.052,
            Cowbell,
            -0.42,
            0.32,
        );
    }
    for b in [0., 6., 12., 18.] {
        play(Pad, b, 5.96, 72., 0.10, Waterfall, 0.61, 0.08);
        play(Pad, b + 0.35, 4.28, 55., 0.072, Waterfall, -0.53, 0.1);
        play(
            NightAmbience,
            b + 2.2,
            2.55,
            63.,
            0.065,
            Waterfall,
            -0.29,
            0.28,
        );
    }
    for b in [2.9, 8.7, 15.4, 22.3] {
        let pan = if b < 12. { -0.55 } else { 0.51 };
        for (delta, a, z) in [(0., 92., 99.), (0.21, 96., 93.), (0.43, 94., 101.)] {
            notes.push(RichLoopNote {
                role: Morning,
                note: ScheduledNote::with_slide(
                    (b + delta) * BEAT,
                    0.103,
                    a,
                    z,
                    0.048,
                    Ocarina,
                    pan,
                    0.3,
                ),
            });
        }
        for j in 0..4 {
            notes.push(RichLoopNote {
                role: NightAmbience,
                note: ScheduledNote::with_slide(
                    b * BEAT + j as f32 * 0.124,
                    0.066,
                    99.,
                    98.,
                    0.019,
                    Ocarina,
                    -pan,
                    0.12,
                ),
            });
        }
        notes.push(RichLoopNote {
            role: DayAmbience,
            note: ScheduledNote::with_slide(b * BEAT, 0.19, 82., 89., 0.053, Waterfall, 0.26, 0.1),
        });
    }
    RichMusicLoop::new(24. * BEAT, notes)
}

pub(super) fn victory() -> Vec<ScheduledNote> {
    let mut notes = Vec::new();
    for (b, n, d) in [
        (0., 50., 0.23),
        (0.24, 54., 0.22),
        (0.48, 57., 0.38),
        (0.92, 62., 0.98),
    ] {
        notes.push(ScheduledNote::new(b, d, n, 0.47, Alphorn, -0.14, 0.34));
        notes.push(ScheduledNote::new(
            b + 0.035,
            d,
            n + 12.,
            0.27,
            MountainGuitar,
            0.27,
            0.22,
        ));
    }
    notes.push(ScheduledNote::new(
        1.32,
        0.77,
        81.,
        0.21,
        MusicBoxBell,
        0.37,
        0.4,
    ));
    notes
}

pub(super) fn try_again() -> Vec<ScheduledNote> {
    vec![
        ScheduledNote::new(0., 1.5, 59., 0.19, ChamberStrings, -0.26, 0.24),
        ScheduledNote::new(0., 0.4, 69., 0.26, DesertFlute, 0.1, 0.27),
        ScheduledNote::new(0.44, 0.43, 66., 0.24, DesertFlute, 0.1, 0.27),
        ScheduledNote::new(0.92, 0.74, 64., 0.19, DesertFlute, 0.1, 0.3),
        ScheduledNote::new(1.43, 0.68, 62., 0.21, MountainGuitar, 0., 0.31),
    ]
}
