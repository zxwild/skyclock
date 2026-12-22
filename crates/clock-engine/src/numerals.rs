use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// Atlas grid metadata and generated procedural RGBA8 textures for crisp, smooth SDF numerals
/// with a subtle embossed relief illusion and matching Gaussian-soft drop shadows.
pub struct NumeralAtlasTextures {
    pub face_image: Image,
    pub shadow_image: Image,
    pub cols: u32,
    pub rows: u32,
    pub cell_w: u32,
    pub cell_h: u32,
}

/// Builds a 4x3 procedural SDF texture atlas for up to 12 numeric labels (e.g. `"1"`..`"12"` or
/// `"00"`..`"55"`), returning both the subtle-embossed white face atlas and soft-feathered shadow atlas.
///
/// Using an exact minimum Euclidean SDF across smooth high-resolution strokes eliminates all
/// overlapping-segment artifacts and produces ultra-clean anti-aliased edges with only 2 triangles per glyph.
pub fn build_numeral_atlas(
    labels: &[&str],
    cell_w: u32,
    cell_h: u32,
    stroke_ratio: f32,
) -> NumeralAtlasTextures {
    let cols = 4_u32;
    let rows = (labels.len() as u32).div_ceil(cols).max(1);
    let atlas_w = cols * cell_w;
    let atlas_h = rows * cell_h;

    let pixel_count = (atlas_w * atlas_h) as usize;
    // Pre-fill transparent texels with matching RGB (alpha = 0) so GPU bilinear filtering
    // never bleeds dark fringes into anti-aliased glyph or shadow edges.
    let mut face_rgba = Vec::with_capacity(pixel_count * 4);
    for _ in 0..pixel_count {
        face_rgba.extend_from_slice(&[232, 232, 232, 0]);
    }
    let mut shadow_rgba = Vec::with_capacity(pixel_count * 4);
    for _ in 0..pixel_count {
        shadow_rgba.extend_from_slice(&[255, 255, 255, 0]);
    }

    let aspect = cell_w as f32 / cell_h.max(1) as f32;
    // Normalized cell height = 1.0 (y in [0..1]), cell width = aspect (x in [0..aspect]).
    // Reserve generous transparent margin for soft shadow blur & bilinear filtering safety.
    let glyph_h = 0.68_f32;
    let digit_w = glyph_h * 0.56;
    let spacing = glyph_h * 0.14;
    let stroke_r = (glyph_h * stroke_ratio).max(0.02);
    let px_size = 1.0 / cell_h.max(1) as f32;
    let aa_half = px_size * 1.10;
    let grad_eps = px_size * 0.85;
    let blur_inner = stroke_r * 0.25;
    let blur_outer = glyph_h * 0.135;

    // Top-left studio relief light direction for subtle embossed tactile illusion.
    let light_dir = Vec3::new(-0.55, 0.68, 0.72).normalize();

    for (idx, &label) in labels.iter().enumerate() {
        let col = (idx as u32) % cols;
        let row = (idx as u32) / cols;

        let segs = build_label_segments(label, aspect, glyph_h, digit_w, spacing);
        if segs.is_empty() {
            continue;
        }

        // Compute tight bounding box around the label + blur margin so empty pixels skip fast.
        let pad = stroke_r + blur_outer + px_size * 3.0;
        let mut min_x = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for &(a, b) in &segs {
            min_x = min_x.min(a.x).min(b.x);
            max_x = max_x.max(a.x).max(b.x);
            min_y = min_y.min(a.y).min(b.y);
            max_y = max_y.max(a.y).max(b.y);
        }
        min_x -= pad;
        max_x += pad;
        min_y -= pad;
        max_y += pad;

        for ly in 0..cell_h {
            // Flip Y so y = 1.0 is top of glyph and y = 0.0 is bottom.
            let ny = 1.0 - (ly as f32 + 0.5) * px_size;
            if ny < min_y || ny > max_y {
                continue;
            }
            let ay = row * cell_h + ly;
            for lx in 0..cell_w {
                let nx = (lx as f32 + 0.5) * px_size;
                if nx < min_x || nx > max_x {
                    continue;
                }
                let p = Vec2::new(nx, ny);
                let sdf = eval_segments_sdf(p, &segs) - stroke_r;

                let dst_idx = ((ay * atlas_w + col * cell_w + lx) * 4) as usize;

                // 1. Crisp anti-aliased glyph with subtle sculpted embossed bevel highlight.
                //    Extend RGB computation by 1.5px past alpha=0 for seamless bilinear filtering.
                if sdf < aa_half + px_size * 1.5 {
                    let alpha = 1.0 - smoothstep_f32(-aa_half, aa_half, sdf);
                    // Compute analytical-gradient pillow normal near stroke edges for subtle relief.
                    let gx = (eval_segments_sdf(p + Vec2::new(grad_eps, 0.0), &segs)
                        - eval_segments_sdf(p - Vec2::new(grad_eps, 0.0), &segs))
                        / (2.0 * grad_eps);
                    let gy = (eval_segments_sdf(p + Vec2::new(0.0, grad_eps), &segs)
                        - eval_segments_sdf(p - Vec2::new(0.0, grad_eps), &segs))
                        / (2.0 * grad_eps);
                    let edge_t = ((sdf + stroke_r) / stroke_r).clamp(0.0, 1.0);
                    let slope = edge_t.powf(1.55) * 0.72;
                    let nrm = Vec3::new(gx * slope, gy * slope, 1.0).normalize();
                    let ndl = nrm.dot(light_dir).clamp(0.0, 1.0);
                    // Gentle luminous top-left rim (1.0) -> clean plateau (~0.94) -> subtle bevel shadow (~0.76).
                    let relief = (0.74 + 0.28 * ndl).clamp(0.0, 1.0);
                    let rgb = (relief * 255.0).round() as u8;
                    let a_u8 = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
                    face_rgba[dst_idx] = rgb;
                    face_rgba[dst_idx + 1] = rgb;
                    face_rgba[dst_idx + 2] = rgb;
                    face_rgba[dst_idx + 3] = a_u8;
                }

                // 2. Smooth uniform Gaussian-feathered drop shadow (zero overlap beads!).
                if sdf < blur_outer {
                    let s_t = 1.0 - smoothstep_f32(-blur_inner, blur_outer, sdf);
                    let s_alpha = s_t.powf(1.65);
                    let a_u8 = (s_alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
                    shadow_rgba[dst_idx] = 255;
                    shadow_rgba[dst_idx + 1] = 255;
                    shadow_rgba[dst_idx + 2] = 255;
                    shadow_rgba[dst_idx + 3] = a_u8;
                }
            }
        }
    }

    let make_img = |data: Vec<u8>| {
        Image::new(
            Extent3d {
                width: atlas_w,
                height: atlas_h,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        )
    };

    NumeralAtlasTextures {
        face_image: make_img(face_rgba),
        shadow_image: make_img(shadow_rgba),
        cols,
        rows,
        cell_w,
        cell_h,
    }
}

/// Builds a 2-triangle front-facing quad mesh whose UVs map cleanly to cell `(col, row)` of an atlas
/// with a 0.5-texel inset so bilinear sampling never bleeds from neighboring cells.
#[allow(clippy::too_many_arguments)]
pub fn build_atlas_quad_mesh(
    world_w: f32,
    world_h: f32,
    col: u32,
    row: u32,
    cols: u32,
    rows: u32,
    cell_w: u32,
    cell_h: u32,
) -> Mesh {
    let hw = world_w * 0.5;
    let hh = world_h * 0.5;

    let atlas_w = (cols * cell_w).max(1) as f32;
    let atlas_h = (rows * cell_h).max(1) as f32;
    let inset_u = 0.5 / atlas_w;
    let inset_v = 0.5 / atlas_h;

    let u0 = (col * cell_w) as f32 / atlas_w + inset_u;
    let u1 = ((col + 1) * cell_w) as f32 / atlas_w - inset_u;
    let v0 = (row * cell_h) as f32 / atlas_h + inset_v;
    let v1 = ((row + 1) * cell_h) as f32 / atlas_h - inset_v;

    let positions = vec![
        [-hw, -hh, 0.0],
        [hw, -hh, 0.0],
        [hw, hh, 0.0],
        [-hw, hh, 0.0],
    ];
    let normals = vec![[0.0, 0.0, 1.0]; 4];
    // Image UV: v = 0 at top, v = 1 at bottom.
    let uvs = vec![[u0, v1], [u1, v1], [u1, v0], [u0, v0]];
    let indices = vec![0_u32, 1, 2, 0, 2, 3];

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

fn build_label_segments(
    label: &str,
    cell_aspect: f32,
    glyph_h: f32,
    digit_w: f32,
    spacing: f32,
) -> Vec<(Vec2, Vec2)> {
    let chars: Vec<char> = label.chars().collect();
    if chars.is_empty() {
        return Vec::new();
    }
    let total_w = chars.len() as f32 * digit_w + (chars.len() - 1) as f32 * spacing;
    let start_x = (cell_aspect - total_w) * 0.5;
    let start_y = (1.0 - glyph_h) * 0.5;

    let mut segs = Vec::with_capacity(64);
    for (i, ch) in chars.iter().enumerate() {
        let ox = start_x + i as f32 * (digit_w + spacing);
        for polyline in digit_strokes_smooth(*ch) {
            let pts: Vec<Vec2> = polyline
                .into_iter()
                .map(|(nx, ny)| Vec2::new(ox + nx * digit_w, start_y + ny * glyph_h))
                .collect();
            for pair in pts.windows(2) {
                if pair[0].distance_squared(pair[1]) > 1e-8 {
                    segs.push((pair[0], pair[1]));
                }
            }
        }
    }
    segs
}

#[inline]
fn eval_segments_sdf(p: Vec2, segs: &[(Vec2, Vec2)]) -> f32 {
    let mut min_d2 = f32::INFINITY;
    for &(a, b) in segs {
        let ab = b - a;
        let len2 = ab.length_squared();
        let t = if len2 > 1e-10 {
            ((p - a).dot(ab) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let d2 = p.distance_squared(a + ab * t);
        if d2 < min_d2 {
            min_d2 = d2;
        }
    }
    min_d2.sqrt()
}

#[inline]
fn smoothstep_f32(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0).max(1e-6)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// High-resolution smooth stroke polylines (32–40 arc steps) for artifact-free SDF rasterization.
fn digit_strokes_smooth(ch: char) -> Vec<Vec<(f32, f32)>> {
    match ch {
        '0' => vec![sample_arc(0.50, 0.50, 0.40, 0.48, 0.0, TAU, 40)],
        '1' => vec![
            vec![(0.24, 0.78), (0.54, 0.98), (0.54, 0.02)],
            vec![(0.24, 0.02), (0.82, 0.02)],
        ],
        '2' => {
            let mut top = sample_arc(0.50, 0.72, 0.38, 0.26, PI * 0.92, -0.18, 28);
            top.push((0.12, 0.02));
            top.push((0.88, 0.02));
            vec![top]
        }
        '3' => vec![
            sample_arc(0.48, 0.74, 0.36, 0.24, PI * 0.85, -FRAC_PI_2, 28),
            sample_arc(0.48, 0.26, 0.38, 0.25, FRAC_PI_2, -PI * 0.88, 30),
        ],
        '4' => vec![vec![(0.72, 0.02), (0.72, 0.98), (0.10, 0.34), (0.90, 0.34)]],
        '5' => {
            let mut s = vec![(0.84, 0.98), (0.18, 0.98), (0.16, 0.56)];
            s.extend(sample_arc(
                0.48,
                0.30,
                0.38,
                0.28,
                PI * 0.65,
                -PI * 0.85,
                30,
            ));
            vec![s]
        }
        '6' => {
            let mut outer = sample_arc(0.52, 0.52, 0.38, 0.46, PI * 0.22, PI * 1.12, 26);
            outer.extend(sample_arc(0.50, 0.30, 0.38, 0.28, PI, -PI, 36));
            vec![outer]
        }
        '7' => vec![vec![(0.14, 0.98), (0.88, 0.98), (0.36, 0.02)]],
        '8' => vec![
            sample_arc(0.50, 0.74, 0.34, 0.24, 0.0, TAU, 36),
            sample_arc(0.50, 0.26, 0.38, 0.26, 0.0, TAU, 36),
        ],
        '9' => {
            let mut s = sample_arc(0.50, 0.70, 0.38, 0.28, 0.0, TAU, 36);
            s.extend(sample_arc(0.48, 0.48, 0.38, 0.46, -0.12, -PI * 0.78, 26));
            vec![s]
        }
        _ => Vec::new(),
    }
}

/// Builds a resolution-independent procedural 3D extruded rounded-stroke mesh for a numeric
/// string (e.g. `"1"`..`"12"`, `"00"`..`"55"`), centered at `(0, 0, 0)` on the XY plane.
pub fn build_number_mesh(text: &str, digit_height: f32, stroke_width: f32, depth: f32) -> Mesh {
    let chars: Vec<char> = text.chars().collect();
    let digit_w = digit_height * 0.56;
    let spacing = digit_height * 0.16;
    let total_w = if chars.is_empty() {
        0.0
    } else {
        chars.len() as f32 * digit_w + (chars.len() - 1) as f32 * spacing
    };

    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let half_r = stroke_width * 0.5;
    let half_d = depth * 0.5;
    let start_x = -total_w * 0.5;
    let start_y = -digit_height * 0.5;

    for (i, ch) in chars.iter().enumerate() {
        let ox = start_x + i as f32 * (digit_w + spacing);
        let strokes = digit_strokes(*ch);

        for polyline in strokes {
            let pts: Vec<Vec2> = polyline
                .into_iter()
                .map(|(nx, ny)| Vec2::new(ox + nx * digit_w, start_y + ny * digit_height))
                .collect();

            for pair in pts.windows(2) {
                push_capsule_segment(
                    &mut positions,
                    &mut normals,
                    &mut uvs,
                    &mut indices,
                    pair[0],
                    pair[1],
                    half_r,
                    half_d,
                );
            }
            for pt in pts {
                push_disc_cap(
                    &mut positions,
                    &mut normals,
                    &mut uvs,
                    &mut indices,
                    pt,
                    half_r,
                    half_d,
                    10,
                );
            }
        }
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

fn sample_arc(
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    start: f32,
    end: f32,
    steps: usize,
) -> Vec<(f32, f32)> {
    (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let a = start + (end - start) * t;
            (cx + rx * a.cos(), cy + ry * a.sin())
        })
        .collect()
}

/// Clean rounded geometric stroke polylines in normalized `[0, 1] x [0, 1]` coordinates.
fn digit_strokes(ch: char) -> Vec<Vec<(f32, f32)>> {
    match ch {
        '0' => vec![sample_arc(0.5, 0.5, 0.40, 0.48, 0.0, TAU, 20)],
        '1' => vec![
            vec![(0.24, 0.78), (0.54, 0.98), (0.54, 0.02)],
            vec![(0.24, 0.02), (0.82, 0.02)],
        ],
        '2' => {
            let mut top = sample_arc(0.50, 0.72, 0.38, 0.26, PI * 0.92, -0.18, 12);
            top.push((0.12, 0.02));
            top.push((0.88, 0.02));
            vec![top]
        }
        '3' => vec![
            sample_arc(0.48, 0.74, 0.36, 0.24, PI * 0.85, -FRAC_PI_2, 12),
            sample_arc(0.48, 0.26, 0.38, 0.25, FRAC_PI_2, -PI * 0.88, 14),
        ],
        '4' => vec![vec![(0.72, 0.02), (0.72, 0.98), (0.10, 0.34), (0.90, 0.34)]],
        '5' => {
            let mut s = vec![(0.84, 0.98), (0.18, 0.98), (0.16, 0.56)];
            let belly = sample_arc(0.48, 0.30, 0.38, 0.28, PI * 0.65, -PI * 0.85, 14);
            s.extend(belly);
            vec![s]
        }
        '6' => {
            let mut outer = sample_arc(0.52, 0.52, 0.38, 0.46, PI * 0.22, PI * 1.12, 12);
            outer.extend(sample_arc(0.50, 0.30, 0.38, 0.28, PI, -PI, 16));
            vec![outer]
        }
        '7' => vec![vec![(0.14, 0.98), (0.88, 0.98), (0.36, 0.02)]],
        '8' => vec![
            sample_arc(0.50, 0.74, 0.34, 0.24, 0.0, TAU, 16),
            sample_arc(0.50, 0.26, 0.38, 0.26, 0.0, TAU, 16),
        ],
        '9' => {
            let mut s = sample_arc(0.50, 0.70, 0.38, 0.28, 0.0, TAU, 16);
            s.extend(sample_arc(0.48, 0.48, 0.38, 0.46, -0.12, -PI * 0.78, 10));
            vec![s]
        }
        _ => Vec::new(),
    }
}

#[allow(clippy::too_many_arguments)]
fn push_capsule_segment(
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
    indices: &mut Vec<u32>,
    a: Vec2,
    b: Vec2,
    half_w: f32,
    half_d: f32,
) {
    let dir = b - a;
    let len = dir.length();
    if len < 1e-4 {
        return;
    }
    let perp = Vec2::new(-dir.y, dir.x) / len * half_w;

    let p0 = a - perp;
    let p1 = a + perp;
    let p2 = b + perp;
    let p3 = b - perp;

    // Front face (+Z).
    push_quad(
        positions,
        normals,
        uvs,
        indices,
        [p0.x, p0.y, half_d],
        [p3.x, p3.y, half_d],
        [p2.x, p2.y, half_d],
        [p1.x, p1.y, half_d],
        [0.0, 0.0, 1.0],
    );

    // Side extrusion walls for crisp 3D depth during clock tilt/spin.
    let n_right = (p0 - p1).normalize_or_zero();
    push_quad(
        positions,
        normals,
        uvs,
        indices,
        [p0.x, p0.y, -half_d],
        [p3.x, p3.y, -half_d],
        [p3.x, p3.y, half_d],
        [p0.x, p0.y, half_d],
        [n_right.x, n_right.y, 0.0],
    );
    let n_left = -n_right;
    push_quad(
        positions,
        normals,
        uvs,
        indices,
        [p2.x, p2.y, -half_d],
        [p1.x, p1.y, -half_d],
        [p1.x, p1.y, half_d],
        [p2.x, p2.y, half_d],
        [n_left.x, n_left.y, 0.0],
    );
}

#[allow(clippy::too_many_arguments)]
fn push_disc_cap(
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
    indices: &mut Vec<u32>,
    center: Vec2,
    radius: f32,
    half_d: f32,
    segments: usize,
) {
    let base = positions.len() as u32;
    positions.push([center.x, center.y, half_d]);
    normals.push([0.0, 0.0, 1.0]);
    uvs.push([0.5, 0.5]);

    for i in 0..=segments {
        let angle = (i as f32 / segments as f32) * TAU;
        let x = center.x + radius * angle.cos();
        let y = center.y + radius * angle.sin();
        positions.push([x, y, half_d]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([0.5 + 0.5 * angle.cos(), 0.5 + 0.5 * angle.sin()]);
    }

    for i in 0..segments as u32 {
        indices.push(base);
        indices.push(base + 1 + i);
        indices.push(base + 2 + i);
    }
}

#[allow(clippy::too_many_arguments)]
fn push_quad(
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
    indices: &mut Vec<u32>,
    v0: [f32; 3],
    v1: [f32; 3],
    v2: [f32; 3],
    v3: [f32; 3],
    normal: [f32; 3],
) {
    let base = positions.len() as u32;
    positions.extend_from_slice(&[v0, v1, v2, v3]);
    normals.extend_from_slice(&[normal; 4]);
    uvs.extend_from_slice(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
    indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}
