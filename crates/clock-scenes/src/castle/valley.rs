//! Layers of the valley in decreasing order of distance.
use super::*;

fn crown(a: &mut Art, p: Vec2, r: f32, ink: u32) {
    a.stamp(
        p,
        vec2(2.5 * r, 2.1 * r),
        0.,
        Rect::new(0.5, 0., 1., 0.5),
        ink,
    );
}

fn ridge(i: i32, level: i32) -> Vec2 {
    let x = i as f32 * 3.;
    let k = level as f32;
    let u = x * 0.0084 + k * 2.8;
    let rock = (0.82 * u).sin() * 30. + (1.6 * u).cos() * 15. + (4.4 * u).sin() * 4.5;
    let y =
        78. - k * 51. + rock * (1. - k * 0.14) + (u * 9.4).cos() * 2.7 + (u * 14.6).sin() * 0.91;
    let crags = (u * 6.).sin().abs() * 9. + (u * 18.9).sin().abs() * 3.2;
    vec2(x, y + if level < 2 { crags - 7. } else { 0. })
}

pub(super) fn distance() -> (Art, Art, Art, Art) {
    let (mut hill, mut woods, mut houses, mut lights) = (
        Art::default(),
        Art::default(),
        Art::default(),
        Art::default(),
    );
    for (level, (lit, fog)) in [
        (0x708698, 0xbbbfb5),
        (0x536e77, 0x97a999),
        (0x36554e, 0x849474),
        (0x435836, 0xabb06a),
    ]
    .into_iter()
    .enumerate()
    {
        let k = level as i32;
        // Interpolate slope normals down each spur to a common haze layer.
        // Shared vertices avoid hard seams at the changes of slope.
        let linear = |hex: u32| {
            LinearRgba::from(Srgba::rgb_u8(
                (hex >> 16) as u8,
                (hex >> 8) as u8,
                hex as u8,
            ))
            .to_f32_array()
        };
        let (crest, foot) = (linear(lit), linear(fog));
        for i in (-325..=325).step_by(2) {
            let p = ridge(i, k);
            let slope = (ridge(i - 2, k).y - ridge(i + 2, k).y) / 12.;
            let dx = (p.x * 0.031 + k as f32).sin() * 18.;
            let floor = vec2(p.x + dx, -148. - k as f32 * 3.);
            hill.vertex(p, vec2(slope, 1.), crest);
            let end = hill.vertex(floor, Vec2::ZERO, foot);
            if i > -325 {
                hill.strip(end);
            }
        }
        if k >= 2 {
            for j in 0..2 {
                for i in -107..=107 {
                    let id = i + 419 * j;
                    let p = ridge(i * 3, k)
                        + vec2(5. * (hash(id) - 0.5), -8. * j as f32 - 8. * hash(id + 77));
                    let h = (6. + hash(id * 27) * 16.) * (0.35 + k as f32 * 0.23);
                    woods.stamp(
                        p,
                        vec2(h * 0.88, h * 1.5),
                        0.,
                        Rect::new(0.5, 0.5, 1., 1.),
                        (if k == 2 {
                            [0x486459, 0x496957, 0x50725e]
                        } else {
                            [0x354b2f, 0x445936, 0x53643b]
                        })[j as usize],
                    );
                }
            }
        }
    }
    for i in -110..110 {
        let x = i as f32 * 9.;
        if x.abs() < 114. || i % 3 == 0 {
            continue;
        }
        let y = -139. + hash(i * 5) * 7.;
        let h = hash(i * 17 + 3) * 13. + 8.;
        crown(
            &mut woods,
            vec2(x, y),
            h,
            if i % 3 == 1 { 0x677b3a } else { 0x344d30 },
        );
        if i % 2 != 0 || (x * 0.019).sin().abs() < 0.32 {
            continue;
        }
        let y = y + 10. + 7. * (x * 0.08).sin();
        let w = 11. + hash(32 * i) * 10.;
        let e = if i % 12 == 0 {
            y + 28.
        } else {
            y + 9. + hash(i) * 7.
        };
        houses.rect(x, y, w, e - y, 0xdac598);
        houses.rect(x + w * 0.7, y, w * 0.3, e - y, 0x987456);
        houses.poly(
            &[
                (x - 2., e),
                (x + w + 2., e),
                (x + w * 0.58, e + 7.),
                (x + w * 0.24, e + 7.),
            ],
            0x8b4224,
        );
        if i % 12 == 0 {
            houses.poly(
                &[(x - 1., e), (x + w + 1., e), (x + w * 0.5, e + 26.)],
                0x4b4641,
            );
        }
        for j in 0..2 {
            let p = vec2(x + 3. + j as f32 * 5., e - 6.);
            houses.rect(p.x, p.y, 2., 3., 0x463633);

            lights.rect(p.x, p.y, 2., 3., 0xffdb75);
        }
    }
    (hill, woods, houses, lights)
}

fn boulder(a: &mut Art, p: Vec2, size: Vec2, i: i32) {
    let pt = |x, y| p + size * vec2(x, y);
    let cut = 0.21 + 0.6 * hash(i * 3 + 65);
    let top = [pt(0.14, 0.82), pt(cut, 1.), pt(0.92, 0.87)];
    let lip = [pt(0., 0.59), pt(cut - 0.1, 0.75), pt(1., 0.61)];
    let base = [pt(0.07, 0.), pt(cut, 0.04), pt(0.97, 0.)];
    let color = [0x887966, 0x647065, 0x797466, 0x967f69][(hash(i + 7) * 4.) as usize];
    for j in 0..2 {
        a.band(
            [lip[j], lip[j + 1]],
            [base[j], base[j + 1]],
            if j == 0 { color } else { 0x504e43 },
            0x282d2a,
        );
        a.band(
            [top[j], top[j + 1]],
            [lip[j], lip[j + 1]],
            if i % 3 == 0 { 0x899044 } else { 0xb3a186 },
            color,
        );
    }
    if size.x > 14. {
        line(a, lip[1], base[1].lerp(base[0], 0.22), 0.9, 0x383931);
    }
}

pub(super) fn bank(left: bool) -> (Art, Art) {
    let (mut rock, mut leaves) = (Art::default(), Art::default());
    let sign = if left { -1. } else { 1. };
    let crest = |x: f32| {
        let h = if left { 118. } else { 57. };
        let tip = if left { 202. } else { 172. };
        h * ((tip + x * sign) / 99.).clamp(0., 1.) + 4. * (x * 0.08).sin()
    };
    rock.ribbon(
        (-55..=55).map(|i| {
            let x = i as f32 * 4.;
            (vec2(x, crest(x)), vec2(x, -3.))
        }),
        0x727044,
        0x303933,
    );
    for row in (0..4).rev() {
        for i in -7..=7 {
            let id = i + row * 43 + if left { 99 } else { 33 };
            let x = i as f32 * 30. + hash(id) * 13.;
            let y = crest(x) * 0.228 * row as f32 - 6.;
            let width = 34. + hash(id + 21) * 23.;
            let height = crest(x) * 0.39 + hash(id + 65) * 13.;
            boulder(&mut rock, vec2(x, y), vec2(width, height.max(6.)), id);
        }
    }
    for j in 0..75 {
        let x = hash(j * 11) * 414. - 207.;
        let y = crest(x) * (1. - hash(79 + j) * 0.95);
        if y < 4. {
            continue;
        }
        let r = 5. + hash(j * 71) * 20.;
        crown(
            &mut leaves,
            vec2(x, y),
            r,
            [0x263a1b, 0x566b2e, 0x81933e, 0x425421][j as usize % 4],
        );
    }
    for j in 0..34 {
        let x = hash(j * 31 + 9) * 452. - 226.;
        boulder(
            &mut rock,
            vec2(x, -11. * hash(j + 812) - 5.),
            vec2(8. + 14. * hash(j + 7), 5. + 12. * hash(j)),
            j,
        );
        rock.disc(
            vec2(x, -14. * hash(j + 812) - 4.),
            vec2(14., 0.86),
            0xd1e8db,
            0.78,
            0.,
        );
    }
    (rock, leaves)
}

// Uneven paving with foreshortened courses, tufts and small riverbank flowers.
pub(super) fn foreground(side: f32) -> (Art, Art) {
    let (mut a, mut leaves) = (Art::default(), Art::default());
    let pt = |x, y| vec2(x * -side, y);
    let bank = |u: f32| (134. - 0.51 * u + 6. * (u * 0.086).sin()).max(-4.);
    a.ribbon(
        (-4..=58).map(|j| {
            let x = j as f32 * 5.;
            (pt(x, bank(x)), pt(x, -12.))
        }),
        0x637032,
        0x273720,
    );
    for i in 0..38 {
        let x = i as f32 * 7.;
        boulder(
            &mut a,
            pt(x, bank(x) - 17.),
            vec2(13. + 16. * hash(i), 10. + hash(i + 117) * 16.),
            i * 7,
        );
    }
    for j in 0..4 {
        let mut x = -44. + hash(j + 51) * 18.;
        let y = j as f32 * 16.;
        while x < 248. - y * 1.9 {
            let w = 30. + hash((x * 31.) as i32 + 23) * 29.;
            let c = if x > 80. { 0xbbab86 } else { 0x948971 };
            a.band(
                [pt(x + 9., y + 16.), pt(x + w + 8., y + 16.)],
                [pt(x, y), pt(x + w - 1., y)],
                c,
                0x544f43,
            );
            line(&mut a, pt(x, y + 2.), pt(x + w - 1., y + 2.), 1., 0xcac09c);
            x += w;
        }
    }
    let seed = if side > 0. { 181 } else { 24 };
    for i in 0..22 {
        let x = hash(seed + i) * 140.;
        let y = bank(x) - hash(i + 36) * 19.;
        crown(
            &mut leaves,
            pt(x, y),
            16. + hash(i * 17) * 22.,
            [0x435824, 0x5e772b, 0x213a1a][i as usize % 3],
        );
    }
    for i in 0..125 {
        let k = seed + i;
        let x = hash(k + 697) * 283.;
        let y = bank(x) * (0.01 + 0.64 * hash(17 * k));
        let p = pt(x, y);
        let tip = p + vec2(22. * (hash(k * 12) - 0.5), 7. + hash(k * 41) * 35.);
        a.poly(
            &[(p.x - 1., p.y), (p.x + 1., p.y), (tip.x, tip.y)],
            [0x4d6317, 0x879435, 0xa1ae48, 0x657722][i as usize % 4],
        );
        if i % 8 == 0 {
            let color = if i % 3 == 0 { 0xe8c241 } else { 0xfff3d5 };
            for j in 0..5 {
                let c = tip + 1.6 * Vec2::from_angle(j as f32 * TAU / 5.);
                a.oval(c.x, c.y, 1.28, 1.1, color);
            }
            a.oval(tip.x, tip.y, 1.24, 1.1, 0xe99330);
        }
    }
    (a, leaves)
}

pub(super) fn hawk() -> Art {
    let mut a = Art::default();
    for s in [-1., 1.] {
        a.arc(
            Vec2::ZERO,
            vec2(6. * s, 7.),
            vec2(17. * s, 3.),
            (3.8, 0.24),
            0x3a3028,
        );
        a.poly(&[(0., 0.), (12. * s, 3.), (3. * s, 0.)], 0x39251b);
    }
    a.oval(0., -0.45, 2.1, 2.9, 0x221a14);
    a.poly(&[(0., -1.), (-3., -5.), (3., -5.)], 0x3b2a20);
    a
}
