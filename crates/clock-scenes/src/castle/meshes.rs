use super::*;
/// Builds a smooth feathered radial glow disc mesh (zero hard circular edges).
pub fn build_radial_glow_mesh(radius: f32, segments: usize) -> Mesh {
    let seg = segments.max(16);
    let mut positions = Vec::with_capacity(seg + 1);
    let mut normals = Vec::with_capacity(seg + 1);
    let mut uvs = Vec::with_capacity(seg + 1);
    let mut colors = Vec::with_capacity(seg + 1);
    let mut indices = Vec::with_capacity(seg * 3);

    positions.push([0.0, 0.0, 0.0]);
    normals.push([0.0, 0.0, 1.0]);
    uvs.push([0.5, 0.5]);
    colors.push([1.0, 1.0, 1.0, 1.0]);

    for i in 0..seg {
        let a = (i as f32 / seg as f32) * TAU;
        let x = a.cos() * radius;
        let y = a.sin() * radius;
        positions.push([x, y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([0.5 + 0.5 * a.cos(), 0.5 - 0.5 * a.sin()]);
        colors.push([1.0, 1.0, 1.0, 0.0]);

        let next = if i + 1 == seg { 1 } else { i + 2 };
        indices.push(0);
        indices.push((i + 1) as u32);
        indices.push(next as u32);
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

/// Builds a UV-mapped tapered castle tower silhouette (narrower upward or straight) for WGSL masonry.
pub fn build_castle_tower_mesh(base_width: f32, top_width: f32, height: f32, seg_y: usize) -> Mesh {
    let rows = seg_y.max(2);
    let mut positions = Vec::with_capacity((rows + 1) * 2);
    let mut normals = Vec::with_capacity((rows + 1) * 2);
    let mut uvs = Vec::with_capacity((rows + 1) * 2);
    let mut indices = Vec::with_capacity(rows * 6);

    for r in 0..=rows {
        let t = r as f32 / rows as f32;
        let y = t * height;
        // Subtle historic batter flair near the foundation.
        let batter = (1.0 - t) * (1.0 - t) * 0.06;
        let hw = 0.5 * (base_width + (top_width - base_width) * t) * (1.0 + batter);
        // Bevy 2D UV: y=0 at top, y=1 at bottom.
        let uv_y = 1.0 - t;
        positions.push([-hw, y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([0.0, uv_y]);

        positions.push([hw, y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([1.0, uv_y]);
    }

    for r in 0..rows {
        let b = (r * 2) as u32;
        indices.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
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

/// Builds a UV-mapped slightly curved conical medieval turret roof mesh for WGSL slate shingles.
pub fn build_turret_roof_mesh(base_width: f32, height: f32, curve: f32, seg_y: usize) -> Mesh {
    let rows = seg_y.max(4);
    let mut positions = Vec::with_capacity((rows + 1) * 2);
    let mut normals = Vec::with_capacity((rows + 1) * 2);
    let mut uvs = Vec::with_capacity((rows + 1) * 2);
    let mut indices = Vec::with_capacity(rows * 6);

    for r in 0..=rows {
        let t = r as f32 / rows as f32;
        let y = t * height;
        let pinch = (1.0 - t) * (1.0 - curve * t);
        let hw = (base_width * 0.5 * pinch).max(1.2);
        let uv_y = 1.0 - t;

        positions.push([-hw, y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([0.0, uv_y]);

        positions.push([hw, y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([1.0, uv_y]);
    }

    for r in 0..rows {
        let b = (r * 2) as u32;
        indices.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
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
