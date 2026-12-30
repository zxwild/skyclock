use super::*;
/// Builds a smooth teardrop hot-air balloon envelope mesh (`y = 0` at mouth, `y = height` at crown)
/// with top-down UVs (`v = 0` at crown, `v = 1` at mouth) matching `sky_harbor_balloon.wgsl`.
pub fn build_balloon_envelope_mesh(width: f32, height: f32, cols: usize, rows: usize) -> Mesh {
    let cols = cols.max(6);
    let rows = rows.max(6);
    let half_w = width * 0.5;
    let mut positions = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut normals = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut uvs = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut indices = Vec::with_capacity(cols * rows * 6);

    for r in 0..=rows {
        let v = r as f32 / rows as f32; // 0 = crown top, 1 = mouth bottom
        let t = 1.0 - v; // 1 = top, 0 = bottom
        // Balloon profile:
        // tapered lower skirt (t < 0.45), full plump upper dome (t ≈ 0.68), rounded top crown.
        let radius_factor = if t >= 0.62 {
            let u_top = ((t - 0.62) / 0.38).clamp(0.0, 1.0);
            (1.0 - u_top * u_top).max(0.).sqrt()
        } else {
            let u_bot = (t / 0.62).clamp(0.0, 1.0);
            let smooth = u_bot * u_bot * (3.0 - 2.0 * u_bot);
            0.22 + 0.78 * (0.42 * u_bot + 0.58 * smooth)
        };
        let y = t * height;
        let row_hw = half_w * radius_factor;
        for c in 0..=cols {
            let u = c as f32 / cols as f32;
            let x = (u * 2.0 - 1.0) * row_hw;
            positions.push([x, y, 0.0]);
            normals.push([0.0, 0.0, 1.0]);
            uvs.push([u, v]);
        }
    }

    let stride = cols + 1;
    for r in 0..rows {
        for c in 0..cols {
            let i0 = (r * stride + c) as u32;
            let i1 = i0 + 1;
            let i2 = i0 + stride as u32;
            let i3 = i2 + 1;
            indices.extend_from_slice(&[i0, i2, i1, i1, i2, i3]);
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

/// Builds a sleek, rounded airship (zeppelin) hull mesh centered at `(0, 0)`
/// with top-down UVs (`u = 0..1` tail to nose, `v = 0..1` top to bottom).
pub fn build_airship_hull_mesh(length: f32, height: f32, cols: usize, rows: usize) -> Mesh {
    let cols = cols.max(8);
    let rows = rows.max(6);
    let half_l = length * 0.5;
    let half_h = height * 0.5;
    let mut positions = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut normals = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut uvs = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut indices = Vec::with_capacity(cols * rows * 6);

    for r in 0..=rows {
        let v = r as f32 / rows as f32;
        let ny = 1.0 - 2.0 * v; // +1 top, -1 bottom
        for c in 0..=cols {
            let u = c as f32 / cols as f32;
            let nx = u * 2.0 - 1.0; // -1 tail, +1 nose
            // Slightly fuller nose (+x) and tapered stern (-x).
            let taper = 1.0 - 0.12 * (-nx).max(0.0);
            let env = (1.0 - nx * nx).max(0.).sqrt() * taper;
            let x = nx * half_l;
            let y = ny * half_h * env;
            positions.push([x, y, 0.0]);
            normals.push([0.0, 0.0, 1.0]);
            uvs.push([u, v]);
        }
    }

    let stride = cols + 1;
    for r in 0..rows {
        for c in 0..cols {
            let i0 = (r * stride + c) as u32;
            let i1 = i0 + 1;
            let i2 = i0 + stride as u32;
            let i3 = i2 + 1;
            indices.extend_from_slice(&[i0, i2, i1, i1, i2, i3]);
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

/// Builds a sculpted floating sky-island rocky underside (`y = 0` top grassy lip down to `-depth`)
/// with top-down UVs (`v = 0` top rim, `v = 1` bottom floating spire).
pub fn build_floating_island_mesh(
    width: f32,
    depth: f32,
    cols: usize,
    rows: usize,
    seed: f32,
) -> Mesh {
    let cols = cols.max(6);
    let rows = rows.max(5);
    let half_w = width * 0.5;
    let mut positions = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut normals = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut uvs = Vec::with_capacity((cols + 1) * (rows + 1));
    let mut indices = Vec::with_capacity(cols * rows * 6);

    for r in 0..=rows {
        let v = r as f32 / rows as f32; // 0 = top rim, 1 = bottom crag
        let taper = (1.0 - v).max(0.0);
        let width_scale = 0.08 + 0.92 * (0.45 * taper + 0.55 * taper.sqrt());
        let crag_wobble = (v * 9.0 + seed).sin() * 0.06 * v * (1.0 - v * 0.5);
        let row_hw = half_w * (width_scale + crag_wobble).max(0.06);
        let y_base = -v * depth;

        for c in 0..=cols {
            let u = c as f32 / cols as f32;
            let x = (u * 2.0 - 1.0) * row_hw;
            // Gentle grassy dome on top rim and stepped craggy bottom point.
            let top_arch = (1.0 - v) * (1.0 - (u * 2.0 - 1.0).powi(2)) * 8.0;
            let bot_crag = v * (u * 7.0 + seed * 1.7).sin() * 7.5;
            positions.push([x, y_base + top_arch + bot_crag, 0.0]);
            normals.push([0.0, 0.0, 1.0]);
            uvs.push([u, v]);
        }
    }

    let stride = cols + 1;
    for r in 0..rows {
        for c in 0..cols {
            let i0 = (r * stride + c) as u32;
            let i1 = i0 + 1;
            let i2 = i0 + stride as u32;
            let i3 = i2 + 1;
            indices.extend_from_slice(&[i0, i2, i1, i1, i2, i3]);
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

/// Builds a soft radial gradient disc (opaque white center -> transparent outer rim) for glows.
pub fn build_radial_glow_mesh(radius: f32, segments: usize) -> Mesh {
    let segs = segments.max(12);
    let mut positions = Vec::with_capacity(segs + 2);
    let mut normals = Vec::with_capacity(segs + 2);
    let mut uvs = Vec::with_capacity(segs + 2);
    let mut colors = Vec::with_capacity(segs + 2);
    let mut indices = Vec::with_capacity(segs * 3);

    positions.push([0.0, 0.0, 0.0]);
    normals.push([0.0, 0.0, 1.0]);
    uvs.push([0.5, 0.5]);
    colors.push([1.0, 1.0, 1.0, 1.0]);

    for i in 0..=segs {
        let a = (i as f32 / segs as f32) * TAU;
        let (s, c) = a.sin_cos();
        positions.push([c * radius, s * radius, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([0.5 + 0.5 * c, 0.5 - 0.5 * s]);
        colors.push([1.0, 1.0, 1.0, 0.0]);
    }

    for i in 0..segs as u32 {
        indices.extend_from_slice(&[0, i + 1, i + 2]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Builds a graceful upper-sky rainbow band arc with soft faded horizon ends.
pub fn build_rainbow_arc_mesh(inner_r: f32, outer_r: f32, segments: usize) -> Mesh {
    let segs = segments.max(16);
    let mut positions = Vec::with_capacity((segs + 1) * 2);
    let mut normals = Vec::with_capacity((segs + 1) * 2);
    let mut uvs = Vec::with_capacity((segs + 1) * 2);
    let mut colors = Vec::with_capacity((segs + 1) * 2);
    let mut indices = Vec::with_capacity(segs * 6);

    for i in 0..=segs {
        let u = i as f32 / segs as f32;
        let angle = PI * (0.06 + 0.88 * u); // 10 deg to 170 deg arch
        let (s, c) = angle.sin_cos();
        // Smooth fade out toward the cloud horizon on both ends.
        let end_fade = (u * PI).sin().clamp(0.0, 1.0);
        let alpha = end_fade * end_fade;

        positions.push([c * inner_r, s * inner_r, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([u, 1.0]);
        colors.push([1.0, 1.0, 1.0, alpha * 0.85]);

        positions.push([c * outer_r, s * outer_r, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([u, 0.0]);
        colors.push([1.0, 1.0, 1.0, alpha * 0.85]);
    }

    for i in 0..segs as u32 {
        let b = i * 2;
        indices.extend_from_slice(&[b, b + 2, b + 1, b + 1, b + 2, b + 3]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}
