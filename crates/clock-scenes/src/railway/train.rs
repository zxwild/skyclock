//! Side elevation in local units. The front buffer is x = 0 and the rail head is y = 0.
use super::{Art, band, hash, line};
use bevy::prelude::*;
use std::f32::consts::TAU;

pub(super) const LENGTH: f32 = 448.;
pub(super) const STACK: Vec2 = Vec2::new(-38., 91.);
pub(super) const DRIVERS: [f32; 3] = [-125., -90., -55.];
pub(super) const RADIUS: f32 = 16.;

pub(super) fn crank(angle: f32) -> Vec2 {
    Vec2::from_angle(-angle) * 9.
}

pub(super) fn wheel() -> Mesh {
    let mut a = Art::default();
    for (r, c) in [
        (16., 0x211e1b),
        (15., 0xb5ac9b),
        (13.9, 0x292523),
        (12.7, 0x0f1316),
    ] {
        // Use a fine circular rim even for the smaller bogies.
        let rim: [(f32, f32); 36] = std::array::from_fn(|i| {
            let p = Vec2::from_angle(i as f32 * TAU / 36.) * r;
            (p.x, p.y)
        });
        a.poly(&rim, c);
    }
    for i in 0..14 {
        let p = Vec2::from_angle(TAU * i as f32 / 14.) * 13.;
        line(&mut a, Vec2::ZERO, p, 1.25, 0x786859);
        line(&mut a, Vec2::ZERO, p, 0.55, 0xb6a898);
    }
    for (r, c) in [(4.2, 0x433933), (3.1, 0xcdb98a), (1.65, 0x443529)] {
        a.oval(0., 0., r, r, c);
    }
    a.poly(&[(-13., -4.), (-7., -6.), (-7., 6.), (-13., 4.)], 0x302d2c);
    a.mesh()
}

pub(super) fn coupling() -> Mesh {
    let mut a = Art::default();
    band(&mut a, -125., -2., 70., 4., 0xffedc2, 0x564c43);
    a.rect(-125., -0.75, 70., 1., 0x695745);
    for x in DRIVERS {
        a.oval(x, 0., 3.6, 3.6, 0xc4b396);
        a.oval(x, 0., 2., 2., 0x343132);
    }
    a.mesh()
}

pub(super) fn piston() -> Mesh {
    let mut a = Art::default();
    band(&mut a, 0., -1.8, 65., 3.6, 0xffefcf, 0x64584f);
    a.oval(0., 0., 3., 3., 0x45372c);
    a.oval(0., 0., 1.8, 1.8, 0xf5d598);
    a.rect(61., -3.2, 9., 6.4, 0xb39c81);
    a.mesh()
}

pub(super) fn body() -> Mesh {
    let mut a = Art::default();
    // Bogies, running boards and couplers, behind the moving wheels.
    a.rect(-448., 13., 445., 6., 0x241f1d);
    for (x, w) in [(-445., 187.), (-248., 76.), (-164., 159.)] {
        band(&mut a, x, 18., w, 12., 0x49413b, 0x15181d);
        a.rect(x, 29., w, 3., 0x994428);
        a.rect(x, 32., w, 1., 0xd8ae67);
    }
    // Varnished teak compartment coach and curved clerestory roof.
    band(&mut a, -443., 30., 183., 41., 0xad5032, 0x512722);
    for y in [34., 47., 68.] {
        a.rect(-441., y, 179., 0.9, 0xd8a968);
    }
    for i in 0..10 {
        let x = -437. + i as f32 * 17.6;
        a.rect(x - 1., 49., 15., 17., 0xe1b778);
        band(&mut a, x, 50., 13., 15., 0x30424a, 0x9aaea6);
        a.rect(x, 60., 13., 1., 0x544035);
        a.rect(x, 36., 13., 9., 0x6f3022);
        a.rect(x + 1., 36., 12., 1., 0xbd7045);
        if i % 3 == 0 {
            a.rect(x - 3., 31., 1.4, 39., 0x48231d);
        }
    }
    a.rect(-447., 70., 191., 3., 0x161d22);
    band(&mut a, -444., 73., 185., 5., 0x898983, 0x393a3a);
    for x in [-410., -357., -304.] {
        a.rect(x, 78., 7., 3., 0x40372e);
    }
    // Coal, flared tender sides and lining.
    for i in 0..56 {
        let x = i as f32;
        a.oval(
            -239. + x,
            47. + (x * 0.056).sin() * 6. + hash(i) * 4.,
            3.1,
            3.,
            [0x191e24, 0x26262a, 0x423f38][i as usize % 3],
        );
    }
    band(&mut a, -247., 30., 74., 20., 0x344b40, 0x142021);
    a.rect(-248., 49., 76., 1.8, 0x9b814d);
    for x in [-243., -177.] {
        a.rect(x, 33., 0.8, 14., 0xdab669);
    }
    for y in [33., 46.] {
        a.rect(-243., y, 66., 0.8, 0xdab669);
    }
    // Firebox and cab with a recessed window, hand rail and steps.
    band(&mut a, -164., 32., 42., 44., 0x3f5942, 0x0e2827);
    a.rect(-162., 34., 38., 40., 0xa78b50);
    a.rect(-161., 35., 36., 38., 0x203528);
    for x in [-157., -141.] {
        a.rect(x - 1., 53., 14., 17., 0xd8b773);
        band(&mut a, x, 54., 12., 15., 0x151d21, 0x748a81);
    }
    a.rect(-168., 76., 49., 4., 0x1e2627);
    a.rect(-166., 80., 45., 1.8, 0x948470);
    for y in [8., 14., 20., 26.] {
        a.rect(-166., y, 9., 1.4, 0xcdba92);
    }
    a.rect(-164., 14., 1., 58., 0xa79472);
    // Banded cylindrical boiler. A narrow sky reflection above a deep underside.
    for (x, w, top, hi, mid, low) in [
        (-123., 82., 0x415849, 0x81958a, 0x233b32, 0x0d1a1c),
        (-41., 27., 0x343738, 0x75797a, 0x292f34, 0x0f1215),
    ] {
        band(&mut a, x, 34., w, 19., mid, low);
        band(&mut a, x, 53., w, 9., hi, mid);
        band(&mut a, x, 62., w, 5., top, hi);
        a.rect(x, 67., w, 1., 0xb3ab86);
    }
    for x in [-120., -96., -70., -44., -18.] {
        a.rect(x - 1., 34., 3.3, 34., 0x292923);
        band(&mut a, x, 34., 1.6, 34., 0xffdd86, 0x846338);
        a.rect(x, 59., 1.6, 4., 0xffebbb);
    }
    a.rect(-122., 49., 106., 1., 0xd9c08a);
    a.rect(-122., 39., 97., 1.8, 0x151e21);
    for x in [-106., -78.] {
        a.oval(x, 75., 7., 6., 0x4d5640);
        a.rect(x - 7., 67., 14., 8., 0x304333);
        a.rect(x + 3., 68., 1.6, 9., 0xd6bc80);
        a.rect(x - 9., 67., 18., 1.5, 0xc9984e);
    }
    a.rect(-44., 67., 12., 5., 0x232425);
    a.poly(
        &[(-42., 71.), (-34., 71.), (-31., 90.), (-45., 90.)],
        0x1c2427,
    );
    a.rect(-36., 70., 1.6, 19., 0x666865);
    a.rect(-46., 88., 16., 3., 0x15181b);
    a.rect(-46., 90., 16., 1., 0xd8bc81);
    // Smoke box, lamp, buffer and piston housing.
    a.rect(-15., 36., 4., 29., 0x131b1c);
    a.rect(-11., 40., 1., 21., 0x9d9278);
    a.rect(-13., 44., 7., 11., 0x8c6034);
    a.oval(-6., 49.5, 3.1, 6., 0xf4c677);
    a.oval(-5., 50., 1.8, 4., 0xffedbb);
    a.rect(-15., 16., 12., 6., 0x9f3a22);
    a.rect(-4., 14., 4., 10., 0x251e1a);
    band(&mut a, -39., 19., 20., 10., 0x888475, 0x131619);
    a.rect(-39., 18., 20., 2., 0x51402e);
    // A wisp stays attached to the lip between successive moving puffs.
    for j in 0..5 {
        let t = j as f32 / 4.;
        a.disc(
            STACK + vec2(-3. * t, 13. * t),
            vec2(6. + 4. * t, 9.),
            0xe6ded1,
            0.4 - 0.24 * t,
            0.,
        );
    }
    for i in 0..34 {
        a.oval(-160. + i as f32 * 4.5, 30.5, 0.6, 0.6, 0xe4b883);
    }
    a.mesh()
}

pub(super) fn lights() -> Mesh {
    let mut a = Art::default();
    for i in 0..10 {
        let x = -437. + i as f32 * 17.6;
        band(&mut a, x, 50., 13., 15., 0xffcc76, 0xb76827);
        a.rect(x, 60., 13., 1., 0x704124);
        a.disc(vec2(x + 6., 57.), vec2(16., 17.), 0xffb738, 0.26, 0.);
    }
    for x in [-157., -141.] {
        band(&mut a, x, 54., 12., 15., 0xffbd54, 0x91521e);
    }
    for r in [10., 21., 34.] {
        a.disc(vec2(-5., 50.), Vec2::splat(r), 0xffc15c, 0.4, 0.);
    }
    for i in 0..13 {
        let t = i as f32 / 12.;
        let r = 4. + t * 19.;
        a.disc(
            vec2(-4. + t * 111., 50. - t * 9.),
            vec2(14. + t * 16., r),
            0xffda80,
            0.28 * (1. - t),
            0.,
        );
    }
    a.oval(-5., 50., 2., 4., 0xfffee6);
    a.mesh()
}
