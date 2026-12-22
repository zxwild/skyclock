use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// Lightweight procedural SVG-path & Bezier 2D mesh builder.
///
/// Supports standard SVG path commands (`M`, `L`, `Q`, `C`, `Z`) for stylized silhouettes
/// (palm fronds, birds, crescent moons, banners, towers) as well as smooth horizon dunes
/// and ornamental stars — 100% programmatic with zero external image assets.
pub fn parse_svg_path_points(path_data: &str, curve_subdivisions: usize) -> Vec<Vec2> {
    let tokens = tokenize_svg_path(path_data);
    let mut points: Vec<Vec2> = Vec::new();
    let mut cursor = Vec2::ZERO;
    let mut start = Vec2::ZERO;
    let mut idx = 0;
    let mut current_cmd = 'M';
    let steps = curve_subdivisions.max(2);

    while idx < tokens.len() {
        let tok = &tokens[idx];
        if tok.len() == 1 && tok.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
            current_cmd = tok.chars().next().unwrap();
            idx += 1;
            if current_cmd == 'Z' || current_cmd == 'z' {
                if !points.is_empty() && points.last().copied() != Some(start) {
                    points.push(start);
                }
                cursor = start;
                continue;
            }
        }

        match current_cmd {
            'M' | 'L' => {
                if let (Some(x), Some(y)) = (parse_f32(&tokens, idx), parse_f32(&tokens, idx + 1)) {
                    let pt = Vec2::new(x, y);
                    if current_cmd == 'M' {
                        start = pt;
                        current_cmd = 'L';
                    }
                    points.push(pt);
                    cursor = pt;
                    idx += 2;
                } else {
                    idx += 1;
                }
            }
            'Q' => {
                if let (Some(cx), Some(cy), Some(x), Some(y)) = (
                    parse_f32(&tokens, idx),
                    parse_f32(&tokens, idx + 1),
                    parse_f32(&tokens, idx + 2),
                    parse_f32(&tokens, idx + 3),
                ) {
                    let p0 = cursor;
                    let p1 = Vec2::new(cx, cy);
                    let p2 = Vec2::new(x, y);
                    for s in 1..=steps {
                        let t = s as f32 / steps as f32;
                        let inv = 1.0 - t;
                        let pt = p0 * (inv * inv) + p1 * (2.0 * inv * t) + p2 * (t * t);
                        points.push(pt);
                    }
                    cursor = p2;
                    idx += 4;
                } else {
                    idx += 1;
                }
            }
            'C' => {
                if let (Some(c1x), Some(c1y), Some(c2x), Some(c2y), Some(x), Some(y)) = (
                    parse_f32(&tokens, idx),
                    parse_f32(&tokens, idx + 1),
                    parse_f32(&tokens, idx + 2),
                    parse_f32(&tokens, idx + 3),
                    parse_f32(&tokens, idx + 4),
                    parse_f32(&tokens, idx + 5),
                ) {
                    let p0 = cursor;
                    let p1 = Vec2::new(c1x, c1y);
                    let p2 = Vec2::new(c2x, c2y);
                    let p3 = Vec2::new(x, y);
                    for s in 1..=steps {
                        let t = s as f32 / steps as f32;
                        let inv = 1.0 - t;
                        let pt = p0 * (inv * inv * inv)
                            + p1 * (3.0 * inv * inv * t)
                            + p2 * (3.0 * inv * t * t)
                            + p3 * (t * t * t);
                        points.push(pt);
                    }
                    cursor = p3;
                    idx += 6;
                } else {
                    idx += 1;
                }
            }
            _ => {
                idx += 1;
            }
        }
    }

    // Deduplicate closing vertex if identical to first.
    if points.len() > 2 && points.first().unwrap().distance(*points.last().unwrap()) < 1e-4 {
        points.pop();
    }
    points
}

/// Builds a filled 2D Bevy `Mesh` from an SVG path string using ear-clipping triangulation
/// (supports concave silhouettes such as curved palm fronds, soaring birds, and castle battlements).
pub fn build_svg_polygon_mesh(path_data: &str, curve_subdivisions: usize) -> Mesh {
    let mut poly = parse_svg_path_points(path_data, curve_subdivisions);
    if poly.len() < 3 {
        return Mesh::from(Circle::new(1.0));
    }
    // Ensure counter-clockwise winding for consistent front-facing normals (+Z).
    if signed_area(&poly) < 0.0 {
        poly.reverse();
    }

    let indices = triangulate_ear_clip(&poly);
    let positions: Vec<[f32; 3]> = poly.iter().map(|p| [p.x, p.y, 0.0]).collect();
    let normals = vec![[0.0, 0.0, 1.0]; poly.len()];

    let (min_p, max_p) = poly.iter().fold(
        (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
        |(mn, mx), &p| (mn.min(p), mx.max(p)),
    );
    let span = (max_p - min_p).max(Vec2::splat(1e-4));
    let uvs: Vec<[f32; 2]> = poly
        .iter()
        .map(|p| [(p.x - min_p.x) / span.x, (p.y - min_p.y) / span.y])
        .collect();

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Builds a smooth rolling horizon ribbon (e.g. sweeping desert dunes) bounded at `bottom_y`.
pub fn build_horizon_ribbon_mesh(
    width: f32,
    bottom_y: f32,
    segments: usize,
    height_fn: impl Fn(f32) -> f32,
) -> Mesh {
    let segs = segments.max(4);
    let mut positions = Vec::with_capacity((segs + 1) * 2);
    let mut normals = Vec::with_capacity((segs + 1) * 2);
    let mut uvs = Vec::with_capacity((segs + 1) * 2);
    let mut indices = Vec::with_capacity(segs * 6);

    for i in 0..=segs {
        let u = i as f32 / segs as f32;
        let x = (u - 0.5) * width;
        let top_y = height_fn(u);

        positions.push([x, bottom_y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([u, 0.0]);

        positions.push([x, top_y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([u, 1.0]);
    }

    for i in 0..segs as u32 {
        let b = i * 2;
        indices.extend_from_slice(&[b, b + 2, b + 3, b, b + 3, b + 1]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Builds a crisp N-pointed star mesh (used for desert celebration particles and solar corona).
pub fn build_star_mesh(points: usize, outer_r: f32, inner_r: f32) -> Mesh {
    let n = points.max(3);
    let total = n * 2;
    let mut positions = Vec::with_capacity(total + 1);
    let mut normals = Vec::with_capacity(total + 1);
    let mut uvs = Vec::with_capacity(total + 1);
    let mut indices = Vec::with_capacity(total * 3);

    positions.push([0.0, 0.0, 0.0]);
    normals.push([0.0, 0.0, 1.0]);
    uvs.push([0.5, 0.5]);

    for i in 0..total {
        let angle = (i as f32 / total as f32) * TAU;
        let r = if i.is_multiple_of(2) {
            outer_r
        } else {
            inner_r
        };
        let x = angle.cos() * r;
        let y = angle.sin() * r;
        positions.push([x, y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([0.5 + 0.5 * angle.cos(), 0.5 + 0.5 * angle.sin()]);
    }

    for i in 0..total as u32 {
        let next = if i + 1 == total as u32 { 1 } else { i + 2 };
        indices.extend_from_slice(&[0, i + 1, next]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn tokenize_svg_path(data: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for ch in data.chars() {
        if ch.is_ascii_alphabetic() {
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
            out.push(ch.to_string());
        } else if ch == ',' || ch.is_whitespace() {
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
        } else if ch == '-'
            && !current.is_empty()
            && !current.ends_with('e')
            && !current.ends_with('E')
        {
            out.push(std::mem::take(&mut current));
            current.push(ch);
        } else {
            current.push(ch);
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

fn parse_f32(tokens: &[String], idx: usize) -> Option<f32> {
    tokens.get(idx)?.parse::<f32>().ok()
}

fn signed_area(pts: &[Vec2]) -> f32 {
    let mut area = 0.0;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        area += a.x * b.y - b.x * a.y;
    }
    area * 0.5
}

fn cross2(a: Vec2, b: Vec2, c: Vec2) -> f32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

fn point_in_triangle(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> bool {
    let c1 = cross2(a, b, p);
    let c2 = cross2(b, c, p);
    let c3 = cross2(c, a, p);
    c1 >= -1e-5 && c2 >= -1e-5 && c3 >= -1e-5
}

fn triangulate_ear_clip(pts: &[Vec2]) -> Vec<u32> {
    let mut remaining: Vec<usize> = (0..pts.len()).collect();
    let mut indices = Vec::with_capacity(pts.len().saturating_sub(2) * 3);
    let mut guard = pts.len() * pts.len() + 16;

    while remaining.len() > 3 && guard > 0 {
        guard -= 1;
        let mut ear_found = false;
        let m = remaining.len();
        for i in 0..m {
            let prev = remaining[(i + m - 1) % m];
            let curr = remaining[i];
            let next = remaining[(i + 1) % m];
            let a = pts[prev];
            let b = pts[curr];
            let c = pts[next];

            if cross2(a, b, c) <= 1e-6 {
                continue;
            }
            let mut contains_other = false;
            for &other in &remaining {
                if other == prev || other == curr || other == next {
                    continue;
                }
                if point_in_triangle(pts[other], a, b, c) {
                    contains_other = true;
                    break;
                }
            }
            if !contains_other {
                indices.extend_from_slice(&[prev as u32, curr as u32, next as u32]);
                remaining.remove(i);
                ear_found = true;
                break;
            }
        }
        if !ear_found {
            // Degenerate polygon safeguard: fall back to triangle fan from first remaining vertex.
            for i in 1..remaining.len() - 1 {
                indices.extend_from_slice(&[
                    remaining[0] as u32,
                    remaining[i] as u32,
                    remaining[i + 1] as u32,
                ]);
            }
            return indices;
        }
    }

    if remaining.len() == 3 {
        indices.extend_from_slice(&[
            remaining[0] as u32,
            remaining[1] as u32,
            remaining[2] as u32,
        ]);
    }
    indices
}
