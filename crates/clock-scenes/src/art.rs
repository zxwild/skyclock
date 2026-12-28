//! Small indexed illustrations. All the shapes in one independently moving layer
//! share a mesh. The painter only runs on the first visit to each scene.
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use std::f32::consts::TAU;

#[derive(Default)]
pub(super) struct Art {
    points: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    uv: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

fn rgba(hex: u32, a: f32) -> [f32; 4] {
    let c = Srgba::rgb_u8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8);
    let c = LinearRgba::from(c);
    [c.red, c.green, c.blue, a]
}

impl Art {
    pub fn mesh(self) -> Mesh {
        let normals = vec![[0., 0., 1.]; self.points.len()];
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }

    pub(super) fn vertex(&mut self, p: Vec2, uv: Vec2, c: [f32; 4]) -> u32 {
        let index = self.points.len() as u32;
        self.points.push([p.x, p.y, 0.]);
        self.uv.push(uv.to_array());
        self.colors.push(c);
        index
    }

    fn triangle(&mut self, a: u32, b: u32, c: u32) {
        let pos = |i: u32| Vec3::from(self.points[i as usize]).truncate();
        if (pos(b) - pos(a)).perp_dot(pos(c) - pos(a)) >= 0. {
            self.indices.extend([a, b, c]);
        } else {
            self.indices.extend([a, c, b]);
        }
    }

    pub fn poly(&mut self, points: &[(f32, f32)], color: u32) {
        let ink = rgba(color, 1.);
        let start = self.points.len() as u32;
        for &(x, y) in points {
            let p = vec2(x, y);
            let end = self.vertex(p, p, ink);
            if end >= start + 2 {
                self.triangle(start, end - 1, end);
            }
        }
    }

    /// Two pairs of vertices along a band, with independently shaded edges.
    pub fn band(&mut self, top: [Vec2; 2], bottom: [Vec2; 2], upper: u32, lower: u32) {
        for (i, (p, q)) in top.into_iter().zip(bottom).enumerate() {
            self.vertex(p, p, rgba(upper, 1.));
            let end = self.vertex(q, q, rgba(lower, 1.));
            if i != 0 {
                self.strip(end);
            }
        }
    }

    /// A connected band shares both vertices along each interior edge.
    pub fn ribbon(&mut self, edges: impl Iterator<Item = (Vec2, Vec2)>, top: u32, bottom: u32) {
        let upper = rgba(top, 1.);
        let lower = rgba(bottom, 1.);
        for (i, (p, q)) in edges.enumerate() {
            self.vertex(p, p, upper);
            let end = self.vertex(q, q, lower);
            if i > 0 {
                self.strip(end);
            }
        }
    }

    /// Quad with a top-down sub-rectangle of a texture atlas.
    pub fn stamp(&mut self, center: Vec2, size: Vec2, tilt: f32, uv: Rect, color: u32) {
        let ink = rgba(color, 1.);
        let axis = Vec2::from_angle(tilt);
        for x in [0., 1.] {
            for y in [0., 1.] {
                let p = center + axis * ((x - 0.5) * size.x) + axis.perp() * ((0.5 - y) * size.y);
                self.vertex(p, uv.min + uv.size() * vec2(x, y), ink);
            }
        }
        self.strip(self.points.len() as u32 - 1);
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: u32) {
        self.poly(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], color);
    }

    pub fn oval(&mut self, x: f32, y: f32, rx: f32, ry: f32, color: u32) {
        self.disc(vec2(x, y), vec2(rx, ry), color, 1., 1.);
    }

    pub fn disc(&mut self, center: Vec2, radius: Vec2, color: u32, alpha: f32, edge: f32) {
        let origin = self.vertex(center, center, rgba(color, alpha));
        let r = radius.max_element();
        let segments = if r < 5. {
            8
        } else if r < 24. {
            12
        } else if r < 60. {
            16
        } else {
            24
        };
        let ink = rgba(color, edge);
        for i in 0..segments {
            let p = center + radius * Vec2::from_angle(i as f32 * TAU / segments as f32);
            let end = self.vertex(p, p, ink);
            if i > 0 {
                self.triangle(origin, end - 1, end);
            }
        }
        self.triangle(origin, origin + segments, origin + 1);
    }

    pub fn shaft(&mut self, a: Vec2, b: Vec2, width: f32) {
        for (p, w, opacity) in [(a, width * 0.32, 0.19), (b, width, 0.)] {
            for x in [-1., 0., 1.] {
                let pos = p + vec2(w * x, 0.);
                let i = self.vertex(pos, pos, rgba(0xfff6b5, opacity * (1. - x.abs())));
                if p == b && x > -1. {
                    self.triangle(i - 4, i - 3, i);
                    self.triangle(i - 4, i, i - 1);
                }
            }
        }
    }

    pub(super) fn strip(&mut self, i: u32) {
        self.triangle(i - 3, i - 2, i);
        self.triangle(i - 3, i, i - 1);
    }

    /// Tapered quadratic stroke, useful for fingers, roots and drooping vines.
    pub fn arc(&mut self, a: Vec2, control: Vec2, b: Vec2, width: (f32, f32), color: u32) {
        let c = rgba(color, 1.);
        let steps = if a.distance_squared(b) < 50. * 50. {
            5
        } else {
            9
        };
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let (l, r) = (a.lerp(control, t), control.lerp(b, t));
            let axis =
                (r - l).normalize_or_zero().perp() * (width.0 + (width.1 - width.0) * t) * 0.5;
            let p = l.lerp(r, t);
            self.vertex(p - axis, p - axis, c);
            let j = self.vertex(p + axis, p + axis, c);
            if i > 0 {
                self.strip(j);
            }
        }
    }

    /// UVs follow the curved midrib so the shader veins move with the blade.
    pub fn leaf(
        &mut self,
        base: Vec2,
        reach: Vec2,
        radius: f32,
        curl: f32,
        split: bool,
        color: u32,
    ) {
        let n = reach.normalize_or_zero().perp();
        let steps = if split {
            16
        } else if reach.length_squared() < 75. * 75. {
            5
        } else {
            8
        };
        let c = rgba(color, 1.);
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let bulge = 4. * t * (1. - t);
            let p = base + reach * t + n * curl * bulge;
            let cut = if split && i % 4 == 2 { 0.33 } else { 1. };
            let w = radius * bulge * (1.24 - 0.53 * t) * cut;
            self.vertex(p - n * w, vec2(t, -1.), c);
            self.vertex(p, vec2(t, 0.), c);
            let j = self.vertex(p + n * w, vec2(t, 1.), c);
            if i > 0 {
                for k in [j - 1, j] {
                    self.triangle(k - 4, k - 3, k);
                    self.triangle(k - 4, k, k - 1);
                }
            }
        }
    }
}

/// A strip between two circular arcs leaves the sky visible between the horns.
/// Both arcs share their endpoints. Offset the inner circle towards the light.
pub(super) fn crescent_moon(radius: f32) -> Mesh {
    let mut a = Art::default();
    for (size, alpha) in [(2.6, 0.09), (1.65, 0.18)] {
        a.disc(
            vec2(-radius * 0.35, 0.),
            Vec2::splat(radius * size),
            0xc2efff,
            alpha,
            0.,
        );
    }
    let angle = 1.94_f32;
    let tip = vec2(-angle.cos(), angle.sin());
    let offset = 0.55;
    let inner = tip - Vec2::X * offset;
    let sweep = inner.y.atan2(-inner.x);
    for i in 0..=48 {
        let t = i as f32 / 24. - 1.;
        let point = |angle: f32| vec2(-(angle * t).cos(), (angle * t).sin());
        let outside = point(angle) * radius;
        let inside = (point(sweep) * inner.length() + Vec2::X * offset) * radius;
        a.vertex(outside, outside, rgba(0xfffee5, 1.));
        let j = a.vertex(inside, inside, rgba(0xcceaff, 1.));
        if i > 0 {
            a.strip(j);
        }
    }
    a.mesh()
}

pub(super) fn hash(i: i32) -> f32 {
    let n = (i as u32).wrapping_mul(0x9e3779b9);
    ((n ^ (n >> 16)).wrapping_mul(0x85ebca6b) >> 8) as f32 / 16777216.
}

pub(super) fn band(a: &mut Art, x: f32, y: f32, w: f32, h: f32, top: u32, bottom: u32) {
    a.band(
        [vec2(x, y + h), vec2(x + w, y + h)],
        [vec2(x, y), vec2(x + w, y)],
        top,
        bottom,
    );
}

pub(super) fn line(a: &mut Art, p: Vec2, q: Vec2, w: f32, c: u32) {
    let n = (q - p).normalize_or_zero().perp() * (w * 0.5);
    a.band([p + n, q + n], [p - n, q - n], c, c);
}

pub(super) const SUN_RADIUS: f32 = 20.;

pub(super) fn sun() -> Mesh {
    let mut a = Art::default();
    for (r, alpha) in [(96., 0.11), (51., 0.24), (29., 0.5)] {
        a.disc(Vec2::ZERO, Vec2::splat(r), 0xffdc98, alpha, 0.);
    }
    let outline: [(f32, f32); 48] = std::array::from_fn(|i| {
        let p = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 48.) * SUN_RADIUS;
        (p.x, p.y)
    });
    a.poly(&outline, 0xfffee8);
    a.mesh()
}

// Interpolate the two contours together. A separate strip above the muscle
// line carries the highlight over the croup, withers and cheek.
pub(super) fn coat(a: &mut Art, points: &[(f32, f32, f32)], colors: [u32; 3]) {
    let last = points.len() - 1;
    let knot = |i: usize| {
        let (x, y, z) = points[i.min(last)];
        vec3(x, y, z)
    };
    let sample = |j: usize| {
        let i = j / 5;
        let t = (j % 5) as f32 * 0.2;
        let (p, q, r, s) = (knot(i.saturating_sub(1)), knot(i), knot(i + 1), knot(i + 2));
        q + (r - p + ((2. * p - 5. * q + 4. * r - s) + (3. * (q - r) + s - p) * t) * t) * (0.5 * t)
    };
    for k in 0..2 {
        a.ribbon(
            (0..=5 * last).map(|j| {
                let v = sample(j);
                let p = vec2(v.x, v.y);
                let q = vec2(v.x, v.z);
                let ridge = p.lerp(q, 0.29);
                if k == 0 { (p, ridge) } else { (ridge, q) }
            }),
            colors[k],
            colors[k + 1],
        );
    }
}
