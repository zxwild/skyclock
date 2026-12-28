//! A roe doe in summer coat. The neck pivots at the shoulder, the jaw
//! follows the poll and the ears turn independently of the head.
use crate::art::{Art, coat, line};
use bevy::prelude::*;

pub(super) const SHOULDER: Vec2 = vec2(-35., 78.);
pub(super) struct Pose {
    pub poll: Vec2,
    pub tilt: f32,
    pub neck: f32,
    pub flick: f32,
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub(super) fn pose(t: f32, win: f32) -> Pose {
    let rest = t.rem_euclid(16.);
    let listen = ease((rest - 7.) / 1.6) * ease((13. - rest) / 2.);
    let alert = listen.max(ease((win - 0.09) / 0.86));
    let neck = 1.37 - 1.53 * alert + 0.021 * (t * 2.6).sin();
    Pose {
        neck,
        poll: SHOULDER + Vec2::from_angle(neck).rotate(vec2(-48., 37.)),
        tilt: 0.41 - 0.70 * alert + 0.04 * (t * 3.7).sin(),
        flick: 0.28 * (t * 9.).sin() * ease(((t * 1.72).cos() - 0.64) * 3.)
            + 0.47 * ease(win * 7.) * ease((0.64 - win) * 2.),
    }
}

fn leg(a: &mut Art, x: f32, hind: bool, far: bool) {
    let joint = if hind { x + 9. } else { x - 2. };
    let foot = if far {
        joint - if hind { 13. } else { 0. }
    } else {
        joint + 3.
    };
    let y = if far { 3. } else { 0. };
    let fur = if far { 0x683c29 } else { 0xae6030 };
    let shade = if far { 0x422c26 } else { 0x774125 };
    let knee = vec2(joint, 33. + y);
    let ankle = vec2(foot, 8. + y);
    let shoulder = vec2(x, 71. + y);
    let bend = if hind {
        vec2(x - 19., 54.)
    } else {
        vec2(x + 3., 46.)
    };
    a.arc(
        shoulder,
        bend,
        knee,
        (if hind { 27. } else { 15. }, 5.),
        fur,
    );
    a.arc(
        shoulder + vec2(5., 0.),
        bend + vec2(4., 0.),
        knee,
        (6., 2.),
        shade,
    );
    a.oval(knee.x, knee.y, 3.1, 3.9, fur);
    line(a, knee, ankle, 3.6, shade);
    line(a, knee - Vec2::X, ankle - Vec2::X, 1.3, fur);
    a.oval(foot, ankle.y, 2.5, 2.7, shade);
    line(a, ankle, ankle - vec2(2., 5.), 3.6, fur);
    a.band(
        [vec2(foot - 4., y + 4.), vec2(foot, y + 4.)],
        [vec2(foot - 6., y), vec2(foot, y)],
        0x3c2b22,
        0x17181a,
    );
    a.disc(vec2(foot - 2., y), vec2(12., 2.5), 0x191c12, 0.92, 0.);
}

pub(super) fn body() -> Mesh {
    let mut a = Art::default();
    a.disc(vec2(-3., 1.), vec2(89., 11.), 0x121d10, 0.86, 0.);
    leg(&mut a, 29., true, true);
    leg(&mut a, -25., false, true);
    leg(&mut a, -36., false, false);
    leg(&mut a, 38., true, false);
    coat(
        &mut a,
        &[
            (-48., 75., 73.),
            (-44., 86., 61.),
            (-34., 94., 53.),
            (-15., 92., 51.),
            (6., 92., 54.),
            (28., 97., 60.),
            (44., 94., 57.),
            (55., 85., 66.),
            (55.5, 76., 74.),
        ],
        [0x95532e, 0xcc7e3b, 0x8c451f],
    );
    coat(
        &mut a,
        &[
            (-33., 55., 55.),
            (-21., 57., 51.),
            (0., 58., 52.),
            (23., 60., 58.),
            (26., 61., 61.),
        ],
        [0x8a4927, 0xdec693, 0xb38a5a],
    );
    a.oval(49., 76., 7.6, 12.5, 0xe3d1a3);
    coat(
        &mut a,
        &[
            (17., 71., 71.),
            (22., 88., 61.),
            (31., 94., 50.),
            (43., 92., 55.),
            (50., 84., 70.),
            (49., 78., 76.),
        ],
        [0xc37239, 0xd78540, 0x9b5226],
    );
    a.disc(vec2(-31., 74.), vec2(16., 22.), 0xde8541, 0.84, 0.);
    a.arc(
        vec2(-37., 93.),
        vec2(-14., 89.),
        vec2(32., 96.),
        (1., 2.),
        0x79482a,
    );
    a.mesh()
}

pub(super) fn neck() -> Mesh {
    let mut a = Art::default();
    coat(
        &mut a,
        &[
            (-55., 36., 33.),
            (-50., 45., 27.),
            (-42., 44., 19.),
            (-29., 34., 5.),
            (-15., 23., -13.),
            (-4., 16., -16.),
            (8., 11., -7.),
            (12., 6., 5.),
        ],
        [0xa4572c, 0xd4823f, 0xaa5d31],
    );
    a.arc(
        vec2(-49., 29.),
        vec2(-40., 14.),
        vec2(-21., -4.),
        (10., 0.4),
        0xf0d7ab,
    );
    a.disc(Vec2::ZERO, vec2(17., 16.), 0xc77538, 0.95, 0.);
    a.mesh()
}

pub(super) fn ear() -> Mesh {
    let mut a = Art::default();
    coat(
        &mut a,
        &[
            (-3., 1., -1.),
            (-3., 10., 0.),
            (1., 17., 3.),
            (8., 23., 8.),
            (16., 27., 20.),
            (17., 27., 26.),
        ],
        [0x47291a, 0x9f5930, 0x573426],
    );
    a.arc(
        vec2(0., 4.),
        vec2(5., 17.),
        vec2(15., 24.),
        (7., 0.3),
        0xf0d4a5,
    );
    a.arc(
        vec2(0., 5.),
        vec2(7., 14.),
        vec2(13., 22.),
        (4.8, 0.3),
        0x9b6249,
    );
    a.mesh()
}

pub(super) fn head() -> Mesh {
    let mut a = Art::default();
    coat(
        &mut a,
        &[
            (-32., -18., -20.),
            (-29., -12., -24.),
            (-19., -3., -21.),
            (-13., 5., -18.),
            (-5., 9., -17.),
            (5., 7., -12.),
            (10., 0., -5.),
        ],
        [0x713917, 0xce8848, 0x87502c],
    );
    a.disc(vec2(-6., -8.), vec2(10., 8.), 0xefac63, 0.71, 0.);
    a.arc(
        vec2(-30., -20.),
        vec2(-23., -23.),
        vec2(-9., -15.),
        (7., 1.),
        0xffedca,
    );
    a.arc(
        vec2(-30., -21.),
        vec2(-26., -21.),
        vec2(-21., -19.),
        (1., 0.5),
        0x48281c,
    );
    a.oval(-30., -16.9, 4.1, 3.2, 0x241e1e);
    a.oval(-31., -15.6, 1.35, 0.58, 0xc8baaa);
    a.oval(-13., -4., 4.5, 3.1, 0xf8d298);
    a.oval(-13., -3.4, 3.6, 2.9, 0x392119);
    a.oval(-13.7, -3.1, 2.7, 2.6, 0x171414);
    a.oval(-14.5, -2.2, 0.85, 0.85, 0xfffbdf);
    a.arc(
        vec2(-18., 0.),
        vec2(-12., 5.),
        vec2(-8., 0.),
        (1.3, 0.3),
        0xfdd395,
    );
    a.mesh()
}
