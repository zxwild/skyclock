use super::*;

pub(super) fn bank(index: usize) -> Mesh {
    let mut a = Art::default();
    let front = index == 1;
    for i in 0..=144 {
        let u = i as f32 / 144.;
        let x = WIDTH * (u - 0.5);
        let y = if front {
            -273. + 14. * (x * 0.009).cos() + 7. * (x * 0.024).sin()
        } else {
            -212. + 21. * (x * 0.012).sin() + 6. * (x * 0.029).cos()
        };
        a.vertex(vec2(x, y), vec2(u, 0.), [1.; 4]);
        let j = a.vertex(
            vec2(x, if front { -364. } else { -299. }),
            vec2(u, 1.),
            [1.; 4],
        );
        if i > 0 {
            a.strip(j);
        }
    }
    a.mesh()
}
