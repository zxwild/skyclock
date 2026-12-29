//! The stone approach, the upstream keep and the gate on the opposite bank.
use super::*;
use Anchor::{Gate, Keep};
use Finish::{Cloth, Fire, Lit, Solid, Trees};

const SLATE: u32 = 0x293139;
const DARK: u32 = 0x211d1e;
const GOLD: u32 = 0xeab75c;

fn masonry(a: &mut Art, x: f32, y: f32, w: f32, h: f32, step: f32) {
    let n = (h / step).ceil() as i32;
    let dy = h / n as f32;
    let shades = [0xa7967e, 0xc3ae91, 0xb5a795, 0xcab99f, 0xae9c84, 0x948471];
    a.rect(x, y, w, h, 0x665e55);
    for row in 0..n {
        let mut left = x;
        let mut seed = row * 461 + (x * 9.) as i32;
        while left < x + w - 0.5 {
            seed += 1;
            let width = (dy * (1.15 + hash(seed) * 1.85)).min(x + w - left);
            band(
                a,
                left,
                y + row as f32 * dy,
                width - 0.42,
                dy - 0.58,
                shades[(hash(seed + 58) * 5.99) as usize],
                0x938670,
            );
            left += width;
        }
    }
}

// Dressed radial voussoirs and an inner shadow under the barrel vault.
fn arch(a: &mut Art, center: Vec2, r: f32, thick: f32, n: i32) {
    let at = |u: f32| Vec2::from_angle(u * PI / n as f32);
    for i in 0..n {
        let j = i as f32;
        let key = i == n / 2;
        let outer = r + thick * if key { 1.25 } else { 1. };
        let hue = [0xc0ad90, 0xa99881, 0xe0cbaa, 0xb9ab93][(4. * hash(i + 44)) as usize];
        let rim = |t| [center + at(t) * outer, center + at(t) * (r - 0.5)];
        a.band(rim(j), rim(j + 1.), 0x6c6253, 0x5d5347);
        a.band(
            rim(j + 0.04),
            rim(j + 0.96),
            if key { 0xf4deac } else { hue },
            0x91816e,
        );
    }
}

fn lantern(a: &mut Art, lit: &mut Art, x: f32, y: f32, s: f32) {
    a.rect(x - s, y, s * 2., s * 9., DARK);
    a.rect(x - 2.7 * s, y + 7. * s, 5.4 * s, 7. * s, SLATE);
    a.poly(
        &[
            (x - 3.8 * s, y + 14. * s),
            (x, y + 18.6 * s),
            (x + 3.8 * s, y + 14. * s),
        ],
        DARK,
    );
    let p = vec2(x, y + 10.7 * s);
    for (radius, alpha) in [(21., 0.21), (9., 0.54), (5., 0.74)] {
        lit.disc(p, Vec2::splat(radius * s), 0xff902c, alpha, 0.);
    }
    lit.rect(x - 1.8 * s, y + 8. * s, 3.6 * s, 5.2 * s, 0xffec9d);
}

pub(super) fn bridge() -> (Art, Art) {
    let (mut a, mut lamps) = (Art::default(), Art::default());
    let base = RIVER;
    for i in -1..=1 {
        let x = i as f32 * SPAN;
        let p = vec2(x, base);
        let edge = |t: f32| p + vec2(57., 51.) * Vec2::from_angle(t * PI / 32.);
        a.ribbon(
            (0..=32).map(|k| {
                let v = edge(k as f32);
                (v, v + vec2(6., -6.))
            }),
            0x272828,
            0x635b51,
        );
        a.ribbon(
            (0..=32).map(|k| {
                let v = edge(k as f32);
                (vec2(v.x, base + 74.), v)
            }),
            0xaba089,
            0x564b42,
        );
        arch(&mut a, p, 56., 10., 23);
        let pier = x + 0.5 * SPAN;
        band(&mut a, pier - 16., base, 32., 74., 0x9f907b, 0x483e33);
        masonry(&mut a, pier - 10., base + 9., 20., 60., 7.);
        a.poly(
            &[
                (pier - 15., base),
                (pier, base - 5.),
                (pier, base + 38.),
                (pier - 10., base + 31.),
            ],
            0x877966,
        );
        a.poly(
            &[
                (pier + 15., base),
                (pier, base - 5.),
                (pier, base + 38.),
                (pier + 10., base + 31.),
            ],
            0x50483d,
        );
        band(
            &mut a,
            x - SPAN * 0.5,
            base + 68.,
            SPAN,
            16.,
            0xc4ab8a,
            0x514b40,
        );
        a.rect(x - SPAN * 0.5, base + 70., SPAN, 2., 0x605543);
        a.rect(x - SPAN * 0.5, base + 83., SPAN, 1.6, 0xe4cca3);
        a.rect(pier - 5., base + 83., 10., 4., 0x7f7561);
        lantern(&mut a, &mut lamps, pier, base + 87., 0.83);
    }
    (a, lamps)
}

fn window(a: &mut Art, lights: &mut Art, p: Vec2, w: f32, h: f32, on: bool) {
    let (x, y) = (p.x, p.y);
    let r = w * 0.5;
    a.rect(x - r - 1.2, y - 1., w + 2.4, h + 1., 0x645c55);
    a.oval(x, y + h, r + 1.6, r + 2., 0xd0ba99);
    a.oval(x, y + h, r, r, 0x181e23);
    band(a, x - r, y, w, h, 0x14171d, 0x39434c);
    a.rect(x + r - 1., y, 1., h, 0xe8d5b1);
    band(a, x - r - 2., y - 2.4, w + 4., 2.5, 0xdac5a4, 0x453c30);
    if on {
        lights.disc(
            p + Vec2::Y * h * 0.6,
            vec2(w * 1.8, h * 1.4),
            0xff9425,
            0.27,
            0.,
        );
        for side in [-1., 1.] {
            band(
                lights,
                x + side * w * 0.225 - w * 0.16,
                y + 0.5,
                w * 0.32,
                h,
                0xff962b,
                0xffdf8e,
            );
        }
        lights.oval(x, y + h, r * 0.71, r * 0.7, 0xffb744);
    } else {
        a.rect(x - 0.48, y, 0.96, h, 0x958572);
    }
    a.rect(x - r, y + 0.62 * h, w, 0.7, 0x635547);
}

fn parapet(a: &mut Art, x: f32, y: f32, w: f32) {
    band(a, x - 2., y - 10., w + 4., 10., 0xc1b397, 0x5c5145);
    let n = (w / 14.).ceil() as i32;
    let span = w / n as f32;
    for i in 0..n {
        let l = x + i as f32 * span;
        band(a, l, y, span * 0.57, 9., 0xd9c3a0, 0x8c7867);
        a.rect(l - 0.6, y + 8., span * 0.57 + 1.2, 1.7, 0xe2cba9);
        a.poly(
            &[
                (l + span * 0.57, y + 9.),
                (l + span * 0.72, y + 7.),
                (l + span * 0.72, y),
                (l + span * 0.57, y),
            ],
            0x605849,
        );
    }
}

fn tower(
    b: &mut Builder,
    bank: Anchor,
    pos: Vec2,
    w: f32,
    h: f32,
    roof: f32,
    flag: bool,
) -> [Mesh; 2] {
    let mut stone = CastleStoneMaterial {
        tile: b.tile.clone(),
        ..default()
    };
    stone.data.style = vec4(w / 10.5, h / 5.2, 0., 0.);
    let wall = b.mat.stone.add(stone);
    b.add(
        bank,
        pos,
        build_castle_tower_mesh(w, w * 0.96, h, 6),
        Finish::Stone(wall),
    );
    let mut slate = CastleRoofMaterial::default();
    slate.data.style = vec4(w / 5., roof / 4.1, 0.26, 0.);
    let roof_mat = b.mat.slate.add(slate);
    b.add(
        bank,
        pos + vec2(0., h),
        build_turret_roof_mesh(w * 1.24, roof, 0.19, 14),
        Finish::Slate(roof_mat),
    );
    let (mut a, mut lights) = (Art::default(), Art::default());
    let r = w * 0.5;
    let stories = (h / 54.).round().max(1.) as i32;
    for i in 0..stories {
        let y = h - 39. - i as f32 * (h - 17.) / stories as f32;
        if y < 12. {
            continue;
        }
        for j in -1_i32..=1 {
            let slim = j != 0;
            let p = vec2(j as f32 * r * 0.67, y);
            if i % 2 == 1 {
                a.rect(p.x - 1.4, p.y, 2.8, 12., 0x322b27);
                a.rect(p.x + 1.4, p.y, 0.9, 12., 0xdec5a3);
            } else {
                window(
                    &mut a,
                    &mut lights,
                    p,
                    if slim { w * 0.083 } else { w * 0.126 },
                    (w * 0.22).min(18.),
                    (i + j + pos.x as i32).rem_euclid(3) != 1,
                );
            }
        }
        if i > 0 {
            band(&mut a, -r - 1., y - 8., w + 2., 4., 0xcab69e, 0x50483f);
        }
    }
    // Corbels, overhanging gallery, copper flashing and the finial.
    for i in -5..=5 {
        let x = r * (i as f32 * 0.276).sin();
        let d = (1. - (x / r).abs() * 0.55) * w * 0.052;
        a.poly(
            &[
                (x - d, h - 8.),
                (x + d, h - 8.),
                (x + d * 0.5, h - 16.),
                (x - d * 0.6, h - 17.),
            ],
            0x503f31,
        );
        band(&mut a, x - d, h - 14., d * 1.6, 6., 0x7e6b59, 0xc5ac8a);
    }
    band(&mut a, -r * 1.1, h - 9., w * 1.1, 9., 0x574438, 0xbdab8d);
    band(&mut a, -r * 1.24, h - 2., w * 1.24, 3.1, 0x60636a, 0x161923);
    a.rect(-r * 1.22, h + 1., w * 1.22, 0.96, 0x9fa39b);
    for j in [-1., 1.] {
        line(
            &mut a,
            vec2(j * r * 0.8, h + 1.),
            vec2(0., h + roof),
            0.85,
            0x60686b,
        );
    }
    let top = h + roof;
    a.rect(
        -0.87,
        top - 2.,
        1.74,
        if flag { 34. } else { 11. },
        0x423420,
    );
    a.oval(0., top, 2.6, 3.2, GOLD);
    if flag {
        a.oval(0., top + 34., 2., 2.3, GOLD);
        b.add(
            bank,
            pos + vec2(25., top + 19.),
            Mesh::from(Rectangle::new(50., 29.))
                .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1_f32; 4]; 4]),
            Cloth,
        );
    }
    [a, lights].map(|layer| layer.mesh().translated_by(pos.extend(0.)))
}

fn hall(a: &mut Art, lit: &mut Art, x: f32, y: f32, w: f32, h: f32) {
    masonry(a, x, y, w, h, 9.);
    let e = y + h;
    let g = e + 0.29 * w;
    a.poly(
        &[(x - 6., e), (x + w + 7., e), (x + w - 13., g), (x + 17., g)],
        0x424951,
    );
    for j in 0..10 {
        let t = j as f32 / 10.;
        a.rect(
            x - 6. + 23. * t,
            e + t * (g - e),
            w + 13. - 43. * t,
            1.1,
            0x242d37,
        );
    }
    a.rect(x + 17., g, w - 30., 2., 0x887562);
    band(a, x - 5., e - 6., w + 10., 6., 0x201d1a, 0x958166);
    for i in 0..(w / 22.) as i32 {
        let u = x + 11. + 22. * i as f32;
        // The flanking towers conceal most of the great hall.
        if (h > 120. && !(-8.0..38.0).contains(&u)) || (h <= 120. && u.abs() > 46.) {
            continue;
        }
        window(a, lit, vec2(u, e - 31.), 8., 15., i % 3 != 2);
        if h > 120. {
            window(a, lit, vec2(u, e - 74.), 8., 15., i % 3 != 1);
        }
    }
    for j in 0..3 {
        let u = x + (0.27 + j as f32 * 0.23) * w;
        a.rect(u - 6., e + 5., 12., 10., 0xa18c73);
        a.poly(
            &[(u - 8., e + 14.), (u, e + 26.), (u + 8., e + 14.)],
            0x282b32,
        );
        a.rect(u - 2., e + 6., 4., 7., DARK);
    }
}

// The bridge seats on a stone sill. Continue the road beyond the lower
// edge even at the smallest projection, keeping its edges in perspective.
fn causeway(a: &mut Art, lights: &mut Art) {
    let p = |u: f32, v: f32| vec2(-121. - v * 0.98 + u * (76. + v * 0.37), -64. - v);
    a.band(
        [p(-1., 0.), p(1., 0.)],
        [p(-1., 310.), p(1., 310.)],
        0x544734,
        0x372c23,
    );
    let mut v = 0.;
    for j in 0..26 {
        let depth = 7. + v * 0.055;
        let mut u = -1.;
        let mut k = j * 71;
        while u < 0.999 {
            let next = (u + 0.16 + 0.28 * hash(k)).min(1.);
            let ink =
                [0xb8a17d, 0x99866c, 0x938675, 0xcab491, 0xb9a78d][(hash(k + 29) * 5.) as usize];
            a.band(
                [p(u, v), p(next - 0.009, v)],
                [p(u, v + depth - 0.8), p(next - 0.009, v + depth - 0.8)],
                ink,
                0x796a56,
            );
            u = next;
            k += 1;
        }
        v += depth;
        if v > 310. {
            break;
        }
    }
    for s in [-1., 1.] {
        let edge = p(s, 0.);
        line(a, edge, p(s, 310.), 7., 0xc5ad8a);
        masonry(a, edge.x - 12., edge.y - 9., 24., 26., 6.);
        band(a, edge.x - 14., edge.y + 14., 28., 6., 0xe0c6a2, 0x695948);
        lantern(a, lights, edge.x, edge.y + 19., 1.75);
    }
}

fn gate() -> (Art, Art) {
    let (mut a, mut lights) = (Art::default(), Art::default());
    masonry(&mut a, -66., 36., 132., 137., 7.);
    parapet(&mut a, -67., 173., 134.);
    for i in -1..=1 {
        window(
            &mut a,
            &mut lights,
            vec2(i as f32 * 21., 132.),
            9.,
            18.,
            true,
        );
    }
    a.oval(0., 89., 24., 24., DARK);
    arch(&mut a, vec2(0., 89.), 24., 8., 15);
    a.rect(-24., 49., 48., 41., DARK);
    for j in -5..=5 {
        let x = j as f32 * 4.;
        let top = 87. + (22. * 22. - x * x).sqrt();
        band(&mut a, x - 1.8, 52., 3.5, top - 52., 0x3b2318, 0x84512c);
    }
    for j in 0..4 {
        a.rect(-23., 96. + j as f32 * 3., 46., 1.2, 0x141518);
    }
    for j in -6..=6 {
        let x = j as f32 * 3.5;
        a.poly(
            &[
                (x - 0.9, 88.),
                (x, 83.),
                (x + 0.9, 88.),
                (x + 0.9, 105.),
                (x - 0.9, 105.),
            ],
            DARK,
        );
    }
    for s in [-1., 1.] {
        let x: f32 = 24. * s;
        for i in 0..5 {
            band(
                &mut a,
                x.min(x + 8. * s),
                49. + 8. * i as f32,
                8.,
                7.7,
                0xc9b192,
                0x8e785f,
            );
        }
        for y in [60., 78.] {
            a.rect(if s < 0. { -22. } else { 4. }, y, 18., 2.7, DARK);
        }
        lantern(&mut a, &mut lights, s * 34., 67., 1.18);
    }
    causeway(&mut a, &mut lights);
    // Bridge timbers widen towards the viewer. Both chains hang from wall sockets.
    let edge = |s: f32, t: f32| vec2(-121. * t + s * (24. + t * 34.), 52. - 117. * t);
    for j in 0..23 {
        let l = j as f32 / 23.;
        let r = (j + 1) as f32 / 23.;
        a.band(
            [edge(-1., l), edge(1., l)],
            [edge(-1., r), edge(1., r)],
            0xc29459,
            0x593e28,
        );
    }
    for s in [-1., 1.] {
        let end = edge(s, 1.);
        line(&mut a, edge(s, 0.), end, 4.2, 0x45301e);
        for j in 0..=7 {
            let p = edge(s, j as f32 / 7.);
            line(&mut a, p, p + vec2(0., 14.), 3., 0x3b281c);
        }
        line(
            &mut a,
            edge(s, 0.) + Vec2::Y * 13.,
            end + Vec2::Y * 13.,
            3.2,
            0x654027,
        );
        a.arc(
            vec2(s * 29., 106.),
            end * 0.5 + vec2(-10., 20.),
            end,
            (2., 3.2),
            0x232324,
        );
    }
    (a, lights)
}

pub(super) fn build(b: &mut Builder) {
    for bank in [Keep, Gate] {
        let left = matches!(bank, Keep);
        let (mut a, mut rooms) = (Art::default(), Art::default());
        let level = if left { 119. } else { 54. };
        hall(
            &mut a,
            &mut rooms,
            -127.,
            level,
            224.,
            if left { 145. } else { 113. },
        );
        b.layer(bank, a, Solid);
        b.layer(bank, rooms, Lit);
        let towers = if left {
            [
                (-123., 107., 57., 163., 68.),
                (58., 119., 51., 179., 73.),
                (-49., 100., 94., 218., 105.),
                (113., 68., 57., 132., 61.),
            ]
        } else {
            [
                (129., 42., 58., 170., 76.),
                (-132., 38., 50., 151., 58.),
                (78., 48., 78., 183., 87.),
                (-78., 45., 72., 163., 74.),
            ]
        };
        // Windows and trim never move relative to their bank. Batch the
        // two passes separately so the night lights stay above the stone.
        let mut rows = towers
            .into_iter()
            .enumerate()
            .map(|(i, (x, y, w, h, r))| tower(b, bank, vec2(x, y), w, h, r, i == 2));
        let mut facade = rows.next().unwrap();
        for row in rows {
            for (dst, src) in facade.iter_mut().zip(row) {
                dst.merge(&src).expect("matching castle vertex attributes");
            }
        }
        for (mesh, finish) in facade.into_iter().zip([Solid, Lit]) {
            b.add(bank, Vec2::ZERO, mesh, finish);
        }
        let (rock, trees) = valley::bank(left);
        b.layer(bank, rock, Solid);
        b.layer(bank, trees, Trees);
        if left {
            let mut a = Art::default();
            masonry(&mut a, -153., 90., 223., 64., 7.);
            parapet(&mut a, -153., 154., 223.);
            for i in 0..8 {
                let x = -141. + 27. * i as f32;
                a.rect(x, 118., 3., 14., DARK);
                a.rect(x, 125., 8., 2., DARK);
            }
            b.layer(bank, a, Solid);
        } else {
            let (portal, glow) = gate();
            b.layer(bank, portal, Solid);
            b.layer(bank, glow, Fire);
        }
    }
}
