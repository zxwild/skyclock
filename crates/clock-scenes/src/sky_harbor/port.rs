//! The two highland landings share a rock profile, with different strata and gardens.
use super::*;

pub(super) const HUB: Vec2 = vec2(46., 98.);
pub(super) const LENS: Vec2 = vec2(-49., 137.);

fn cliff(a: &mut Art, seed: i32) {
    let profile = |i: i32| {
        let u = i as f32 / 32. - 1.;
        let x = u * 124.;
        let drop = (1. - u.abs().powf(1.42)) * (115. + 22. * (u * 9.).cos() + 42. * hash(i + seed));
        (
            vec2(x, 6. - u * u * 9.),
            vec2(x * 0.71 + 7. * hash(i + 3), -drop - 6.),
        )
    };
    a.ribbon((0..=64).map(profile), 0x75634b, 0x314661);
    for i in 0..64 {
        let (p, b) = profile(i);
        let (q, c) = profile(i + 1);
        let j = i + seed;
        let s = hash(j * 37);
        let stone =
            [0x695b4b, 0x91806a, 0x494b49, 0x6a6860, 0xb59770, 0x505157][(s * 5.99) as usize];
        let ledge = p.lerp(b, 0.13 + 0.32 * hash(j + 31));
        let edge = q.lerp(c, 0.14 + 0.27 * hash(j + 42));
        a.band([p, q], [ledge, edge], 0x352e28, stone);
        let point = b.lerp(c, 0.54) + vec2(0., -6.);
        a.band([ledge, edge], [point, c], stone, 0x3e4a57);
        a.band(
            [ledge, edge],
            [b, point],
            if s > 0.5 { 0x867563 } else { 0x535046 },
            0x263346,
        );
        if i % 3 == 0 {
            let x = b.x + 5.;
            let y = b.y - 17. - hash(j + 52) * 31.;
            a.poly(&[(x - 2., y), (x + 3., y - 1.), (x, y - 7.)], 0x526075);
        }
        let moss = p - vec2(1., 8. + s * s * 31.);
        a.band([p, q], [moss, moss + vec2(3., 6.)], 0x769135, 0x253b2d);
    }
    for (y, w, h, c) in [
        (0., 124., 11., 0x32432c),
        (4., 122., 10., 0x92a544),
        (8., 116., 8., 0xb7bd58),
    ] {
        a.oval(0., y, w, h, c);
    }
}

fn fir(a: &mut Art, x: f32, y: f32, h: f32) {
    a.rect(x - 0.85, y, 1.7, h * 0.67, 0x48361f);
    for i in 0..6 {
        let t = i as f32 / 6.;
        let v = y + h * (0.12 + t * 0.67);
        let seed = x as i32 + i * 43;
        let w = h * (0.21 - 0.125 * t) * (0.63 + 0.48 * hash(seed + 13));
        let top = (x + 0.08 * w * (hash(seed) - 0.5), v + h * (0.34 - 0.12 * t));
        for dx in [-1., 1.] {
            let p = vec2(x + dx * w * 0.51, v + w * 0.72);
            let q = vec2(
                x + dx * w * (1. + 0.33 * hash(seed + 14)),
                v + w * (0.5 - hash(seed + 33)),
            );
            a.poly(
                &[(p.x, p.y), (q.x, q.y), (x, v + w * 0.32)],
                if dx < 0. { 0x6b803e } else { 0x264533 },
            );
        }
        a.poly(&[(x - w, v), top, (x + w, v + 1.), (x, v - 2.)], 0x204837);
        a.poly(
            &[(x - w, v), top, (x, v + 4.)],
            if i < 3 { 0x3f7040 } else { 0x679141 },
        );
    }
}

pub(super) fn distant() -> Mesh {
    let mut a = Art::default();
    cliff(&mut a, 493);
    for j in 0..23 {
        fir(
            &mut a,
            hash(j + 111) * 188. - 94.,
            9.,
            24. + hash(j + 11) * 72.,
        );
    }
    a.mesh()
}

fn window(a: &mut Art, g: &mut Art, x: f32, y: f32, w: f32, h: f32) {
    a.rect(x - 1.3, y - 1.4, w + 2.6, h + 2.7, 0x784935);
    band(a, x, y, w, h, 0x122733, 0x6494a4);
    g.rect(x, y, w, h, 0xffd274);
    a.rect(x - 1.6, y - 1.5, w + 3.2, 1.3, 0xffe9bf);
    g.disc(
        vec2(x + w * 0.5, y + h * 0.5),
        vec2(w, h) * 1.74,
        0xffa442,
        0.53,
        0.,
    );
}

fn lodge(a: &mut Art, g: &mut Art, x: f32) {
    // Sunlit gable, shaded return wall and overlapping courses of terracotta.
    a.oval(x + 6., 7., 52., 4., 0x57612a);
    band(a, x - 36., 7., 35., 25., 0xc09874, 0xffe3b3);
    band(a, x - 1., 7., 39., 26., 0x603832, 0xbb8662);
    a.poly(&[(x - 36., 31.), (x - 18., 51.), (x, 31.)], 0xebc692);
    a.rect(x + 17., 38., 7., 19., 0xa45a39);
    a.rect(x + 16., 55., 9., 3., 0x783a23);
    for i in 0..7 {
        let v = i as f32;
        let p = vec2(x - 18. + 3. * v, 52. - 3.2 * v);
        a.band(
            [p, p + vec2(39., 0.)],
            [p + vec2(3.4, -4.), p + vec2(43., -4.)],
            if x > 0. { 0x658894 } else { 0xe97943 },
            if x > 0. { 0x273b49 } else { 0x8a3325 },
        );
    }
    for dx in [-22., 22.] {
        line(a, vec2(x - 18., 53.), vec2(x - 18. + dx, 28.), 4., 0x663426);
        line(
            a,
            vec2(x - 18., 55.),
            vec2(x - 18. + dx, 30.),
            1.6,
            if x > 0. { 0xbac5bc } else { 0xfa9354 },
        );
    }
    if x > 0. {
        for i in 0..7 {
            a.rect(x + 1. + 5.4 * i as f32, 8., 1.3, 21., 0x604535);
        }
        band(a, x - 41., 25., 45., 4., 0x548289, 0x263444);
        for dx in [-38., -1.] {
            a.rect(x + dx, 7., 2., 19., 0x70412b);
        }
    } else {
        a.poly(&[(x + 2., 37.), (x + 10., 49.), (x + 18., 37.)], 0xf6cc88);
        window(a, g, x + 8., 37., 4., 5.);
        for x1 in [1., 19.] {
            line(a, vec2(x + x1, 36.), vec2(x + 10., 49.), 2., 0x6b3223);
        }
    }
    for dx in [-33., -10., 5., 17., 29.] {
        window(a, g, x + dx, 16., 5., 8.);
    }
    window(a, g, x - 20., 34., 5., 7.);
    a.rect(x - 22., 7., 9., 17., 0x553421);
    a.rect(x - 21., 7., 6., 15., 0x80452d);
    a.rect(x - 19., 18., 3., 3., 0xc9dbd7);
}

fn tower(a: &mut Art, g: &mut Art, beacon: bool) {
    let x = if beacon { LENS.x } else { HUB.x };
    let h = if beacon { 124. } else { 102. };
    let radius = |t: f32| if beacon { 21. - 10. * t } else { 25. - 9. * t };
    a.oval(x + 8., 9., 35., 5., 0x4d5428);
    for i in 0..6 {
        let red = beacon && (i == 2 || i == 4);
        let y = |t: f32| 9. + (h - 9.) * t;
        let lo = i as f32 / 6.;
        let hi = lo + 1. / 6.;
        let edge = |t: f32, u: f32| vec2(x + radius(t) * u, y(t) - 1.7 * (1. - u * u));
        let colors = if red {
            [0x9a2923, 0xf44b2c, 0xc2231b, 0x6b1f23, 0x511621]
        } else {
            [0xdabf9c, 0xfff8db, 0xfce9c8, 0xb19786, 0x766865]
        };
        for (j, c) in colors.windows(2).enumerate() {
            let u = [-1., -0.69, -0.1, 0.64, 1.];
            let pair = |v| [edge(lo, v), edge(hi, v)];
            a.band(pair(u[j]), pair(u[j + 1]), c[0], c[1]);
        }
        if !red && i != 0 {
            window(a, g, x - 5., y(lo) + 3., 4., 7.);
        }
    }
    a.rect(x - 6., 8., 11., 15., 0x4b3027);
    let y = if beacon { h } else { h - 34. };
    let w = if beacon { 19. } else { 32. };
    for i in -4..=4 {
        let dx = i as f32 * (w - 1.) / 4.;
        line(
            a,
            vec2(x + dx * 0.6, y - 11.),
            vec2(x + dx, y),
            1.7,
            0x473329,
        );
        a.rect(x + dx - 0.6, y, 1.2, 10., 0x392f29);
    }
    band(a, x - w, y - 2., 2. * w, 4., 0x79523a, 0x33262a);
    a.rect(x - w, y + 9., 2. * w, 1.3, 0x412f26);
    let roof = if beacon {
        band(a, x - 11., 125., 22., 21., 0x133944, 0xd9ebd9);
        for dx in [-11., -5., 5., 11.] {
            a.rect(x + dx - 1., 125., 2., 21., 0x152b38);
        }
        g.disc(LENS, Vec2::splat(52.), 0xffb229, 0.55, 0.);
        g.disc(LENS, Vec2::splat(18.), 0xffd950, 0.91, 0.);
        g.disc(LENS, Vec2::splat(8.), 0xffffde, 1., 0.4);
        146.
    } else {
        h
    };
    let w = if beacon { 15. } else { 21. };
    a.poly(&[(x - w, roof), (x, roof + 17.), (x + w, roof)], 0x712625);
    a.poly(&[(x - w, roof), (x, roof + 17.), (x + 4., roof)], 0xd84b27);
    a.rect(x - w, roof - 2., 2. * w, 3., 0x432728);
    a.rect(x - 0.8, roof + 16., 1.6, 11., 0x2f3027);
    a.oval(x, roof + 27., 2., 2., 0xd49d48);
}

pub(super) fn sails() -> Mesh {
    let mut a = Art::default();
    for axis in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
        let p = |x, y| axis * x + axis.perp() * y;
        a.band(
            [p(16., 0.), p(55., 0.)],
            [p(16., 8.), p(55., 13.)],
            0xb7885c,
            0xffedc4,
        );
        for i in 0..10 {
            let x = 16. + i as f32 * 4.3;
            line(&mut a, p(x, -2.), p(x, 6. + x * 0.15), 1.05, 0x6d4937);
        }
        line(&mut a, p(15., 9.), p(56., 14.), 1.9, 0x6c4431);
        line(&mut a, Vec2::ZERO, p(58., 0.), 3.5, 0x482d23);
        line(&mut a, p(2., 1.), p(58., 1.), 0.87, 0xe6a96b);
    }
    a.oval(0., 0., 6., 6., 0x3c2623);
    a.oval(-0.8, 0.7, 3.7, 3.7, 0xdf9d49);
    a.mesh()
}

pub(super) fn landing(beacon: bool) -> (Mesh, Mesh) {
    let mut a = Art::default();
    let mut g = Art::default();
    let side = if beacon { -1. } else { 1. };
    cliff(&mut a, if beacon { 42 } else { 144 });
    for i in 0..30 {
        let seed = if beacon { i } else { i + 99 };
        let x = (hash(seed + 17) * 2. - 1.) * 106.;
        let h = (18. + 49. * hash(seed + 7)) * (0.55 + x.abs() * 0.006);
        fir(&mut a, x, 10., h);
    }
    tower(&mut a, &mut g, beacon);
    lodge(&mut a, &mut g, -side * 24.);
    for i in 0..10 {
        fir(
            &mut a,
            side * (74. + 31. * hash(i)),
            4.,
            13. + 47. * hash(i + 78),
        );
    }
    // Rock shelves, ground cover, flowering clumps and miniature falls.
    for i in 0..96 {
        let x = hash(i + 88) * 235. - 117.;
        let y = hash(i + 202) * 10. - 6.;
        let r = 1. + hash(i + 172) * 5.;
        let c = if i % 3 == 0 { 0x6d7355 } else { 0x456029 };
        a.oval(x, y, r * 1.6, r, c);
        a.oval(
            x - 0.7,
            y + r * 0.37,
            r * 1.42,
            r * 0.62,
            if i % 3 == 0 { 0xaba178 } else { 0x85a232 },
        );
        if i % 4 == 0 {
            a.rect(x, y + r, 2., 2., 0xffbf34);
        }
    }
    for j in 0..176 {
        let x = hash(j + 4) * 229. - 114.;
        let y = hash(j + 104) * 9. - 4.;
        let w = 0.6 + hash(j) * 1.68;
        let c = [0xa6b746, 0x587423, 0xe3b42f, 0xf7d98a, 0x57732a][j as usize % 5];
        a.poly(
            &[(x - w, y), (x + w, y + 0.5), (x + 0.73 * w, y + w * 1.71)],
            c,
        );
    }
    if !beacon {
        a.band(
            [vec2(-40., 6.), vec2(-26., 6.)],
            [vec2(-85., -5.), vec2(-61., -5.)],
            0x4f8785,
            0xc3edeb,
        );
    }
    // Pier and guy ropes.
    let p = |x, y| vec2(-side * x, y);
    for i in 0..6 {
        let x = 81. + i as f32 * 17.;
        line(&mut a, p(x, -10.), p(x, 14.), 2.7, 0x402d23);
        if i < 5 {
            a.arc(
                p(x, 12.),
                p(x + 8., 6.),
                p(x + 17., 12.),
                (1.2, 1.2),
                0x483426,
            );
        }
        if i % 2 == 1 {
            line(&mut a, p(95., -38.), p(x, -4.), 4., 0x4e392c);
            g.disc(p(x, 15.), vec2(11., 11.), 0xffb84c, 0.6, 0.);
            g.oval(-side * x, 15., 1.9, 1.9, 0xffecac);
        }
    }
    a.band(
        [p(78., 0.), p(171., 0.)],
        [p(78., -7.), p(171., -7.)],
        0xd29251,
        0x442e26,
    );
    line(&mut a, p(148., 0.), p(148., 46.), 2., 0x513725);
    for i in 0..3 {
        let y = 46. - i as f32 * 4.;
        a.band(
            [p(148., y), p(170. - i as f32 * 4., y - 3.)],
            [p(148., y - 4.), p(166. - i as f32 * 4., y - 6.)],
            if i == 1 { 0xfff1d1 } else { 0xe54a29 },
            0xd44925,
        );
    }
    (a.mesh(), g.mesh())
}

// Perspective runs along the jetty towards the foot of the island.
pub(super) fn jetty(side: f32) -> (Mesh, Mesh) {
    let mut a = Art::default();
    let mut g = Art::default();
    let p = |x, y| vec2(-side * x, y);
    for i in 0..15 {
        let t = i as f32 / 14.;
        let y = 64. - t * t * 91.;
        let x = 138. + t * t * 247.;
        let b = 64. - ((i + 1) as f32 / 14.).powi(2) * 91.;
        a.band(
            [p(-5., y), p(x, y)],
            [p(-5., b), p(x + (y - b) * 2.71, b)],
            0x4e3027,
            0x372628,
        );
        a.band(
            [p(-5., y - 0.7), p(x - 1., y - 0.7)],
            [p(-5., b), p(x + (y - b) * 2.71, b)],
            if i % 3 == 0 { 0xe6ac66 } else { 0xc58852 },
            0x916038,
        );
        for j in 0..6 {
            let k = i * 37 + j;
            let start = p(hash(k) * x * 0.8, y + (b - y) * hash(k + 72));
            line(
                &mut a,
                start,
                start + p(hash(k + 2) * 42., 0.),
                0.62,
                0x92603c,
            );
        }
    }
    let posts = [
        (-12., 43., 1.32),
        (72., 58., 1.),
        (124., 59., 0.77),
        (194., 34., 1.14),
        (281., 2., 1.56),
    ];
    for &(x, y, s) in &posts {
        a.oval(-side * (x - 7.), y, 21. * s, 4. * s, 0x654128);
        let top = y + s * 42.;
        for (u, v, c, d) in [
            (-8., -3., 0x643b25, 0xbb8150),
            (-3., 4., 0xbb8150, 0x734025),
            (4., 8., 0x734025, 0x341f1c),
        ] {
            let edge = |dx: f32| [p(x + dx * s, y), p(x + dx * s, top)];
            a.band(edge(u), edge(v), c, d);
        }
        for dy in [6., 31., 39.] {
            let sign = -side * x;
            band(
                &mut a,
                sign - 9. * s,
                y + dy * s,
                18. * s,
                4. * s,
                0x535458,
                0x1b2026,
            );
            a.oval(sign - 3. * s, y + (dy + 2.) * s, 1.3 * s, 1.2 * s, 0xd69e50);
        }
        a.oval(-side * x, top, 8.9 * s, 2.4 * s, 0xe3ad65);
        a.oval(-side * x, top, 6.7 * s, 1.8 * s, 0x996042);
    }
    for segment in posts.windows(2) {
        let (x, y, s) = segment[0];
        let (xx, yy, ss) = segment[1];
        let u = p(x, y + 35. * s);
        let v = p(xx, yy + 35. * ss);
        let mid = (u + v) * 0.5 - vec2(0., 33. * s);
        for (dy, w, c) in [
            (0., 4.7, 0x412d20),
            (1., 2.6, 0xb47c47),
            (1.9, 0.85, 0xf6cb81),
        ] {
            let offset = vec2(0., dy);
            a.arc(u + offset, mid + offset, v + offset, (w * s, w * ss), c);
        }
    }
    let x = -side * 72.;
    let y = 101.;
    band(&mut a, x - 10., y, 20., 5., 0xdda756, 0x342520);
    band(&mut a, x - 7., y + 5., 14., 20., 0xffebad, 0xb67734);
    for dx in [-8., 0., 8.] {
        a.rect(x + dx - 1., y + 4., 2., 22., 0x3d2c27);
    }
    a.poly(
        &[(x - 12., y + 25.), (x, y + 36.), (x + 12., y + 25.)],
        0x2b3033,
    );
    a.poly(
        &[(x - 12., y + 25.), (x, y + 36.), (x + 1., y + 25.)],
        0x94602b,
    );
    a.oval(x, y + 36., 2.7, 3., 0xd19949);
    let center = vec2(x, y + 14.);
    g.disc(center, Vec2::splat(51.), 0xff8d22, 0.67, 0.);
    g.disc(center, vec2(14., 17.), 0xffdf63, 1., 0.);
    g.disc(center, vec2(6., 11.), 0xffface, 1., 0.1);
    g.disc(vec2(x, 56.), vec2(75., 15.), 0xffaf35, 0.75, 0.);
    (a.mesh(), g.mesh())
}

pub(super) fn veil() -> Mesh {
    let mut a = Art::default();
    a.stamp(
        Vec2::ZERO,
        Vec2::ONE,
        0.,
        Rect::new(0., 0., 1., 1.),
        0xffffff,
    );
    a.mesh()
}
