//! Project three height fields into a single cached map. The GPU only needs
//! one bilinear sample per fragment, even during the rapid day/night cycle.
use super::{SKY_W, hash};
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

const WIDTH: usize = SKY_W as usize;
const TOP: f32 = -28.;
const BOTTOM: f32 = -220.;
const HEIGHT: usize = (TOP - BOTTOM) as usize;
pub(super) const CENTER: f32 = (TOP + BOTTOM) * 0.5;
pub(super) const SIZE: f32 = TOP - BOTTOM;

fn profile(x: f32, seed: i32) -> f32 {
    let i = x.floor() as i32;
    let t = x - i as f32;
    hash(i + seed).lerp(hash(i + 1 + seed), t) - 0.5
}

// Ridge noise on a rotated lattice. The channels cut across the face of
// the mountain rather than extruding the skyline straight down.
fn ridge(x: f32, z: f32, seed: i32) -> f32 {
    let ix = x.floor() as i32;
    let iz = z.floor() as i32;
    let local = |row| {
        let i = seed + ix + (iz + row) * 1543;
        hash(i).lerp(hash(i + 1), x - ix as f32)
    };
    (local(0).lerp(local(1), z - iz as f32) - 0.5).abs()
}

fn project(map: &mut [[u8; 4]], layer: usize) {
    let (peak, foot, rows, seed) = [
        (-80., -195., 85, 22),
        (-122., -209., 64, 577),
        (-162., -217., 36, 774),
    ][layer];
    let mut prev = vec![TOP; WIDTH];
    let mut heights = vec![foot; WIDTH];
    let skyline: Vec<_> = (0..WIDTH)
        .map(|i| {
            let x = i as f32 - SKY_W * 0.5;
            peak + 15. * (x * 0.019 + layer as f32 * 1.3).sin() + 28. * profile(x / 73., seed)
        })
        .collect();
    for row in 0..=rows {
        let t = row as f32 / rows as f32;
        let z = row as f32 * 1.14;
        for (i, y) in heights.iter_mut().enumerate() {
            let x = i as f32;
            let q = x * 0.8 + z * 0.6;
            let r = z * 0.8 - x * 0.6;
            let large = ridge(q / 57., r / 53., seed);
            let middle = ridge(x / 24., z / 18., seed + 11);
            let small = ridge(q / 9., r / 8., seed + 31);
            let rock = ridge((x + 0.47 * z) / 3., (z - 0.47 * x) / 3., seed + 41);
            let relief = large * 67. + middle * 29. + small * 12. + rock * 4.;
            *y = (skyline[i] - relief).max(foot + 3.).lerp(foot, t);
        }
        for (i, &y) in heights.iter().enumerate() {
            // A nearer spur can rise above an earlier one. It will cover
            // the hidden pixels as subsequent scan lines descend again.
            let top = if row == 0 { y } else { prev[i].max(y) };
            let row0 = (TOP - top).round() as usize;
            let row1 = ((TOP - y).round() as usize + 1).min(HEIGHT);
            let dx = heights[i.saturating_sub(1)] - heights[(i + 1).min(WIDTH - 1)];
            let dy = if row == 0 { 1. } else { prev[i] - y };
            let inv = (dx * dx + dy * dy + 3.).sqrt().recip();
            let exposure = (0.94 - 0.64 * dy * inv).clamp(0., 1.);
            let sample = [
                (127.5 + dx * inv * 127.5) as u8,
                (255. * exposure) as u8,
                [0, 85, 170][layer],
                255,
            ];
            for r in row0..row1 {
                map[r * WIDTH + i] = sample;
            }
            prev[i] = y;
        }
    }
}

// Store the two forest edges in the same texture. A crown's lit face
// changes with azimuth, but no individual tree meshes are required.
fn tree_line(map: &mut [[u8; 4]]) {
    for (row, y) in [(0, -193.), (1, -204.)] {
        for i in 0..WIDTH {
            let x = i as f32;
            let offset = x + row as f32 * 94.;
            let h = y
                + 12. * profile(offset / 32., 481)
                + 7. * profile(offset / 9., 765)
                + 4. * profile(offset / 3., 86)
                + hash(i as i32) * 2.;
            let start = (TOP - h).round() as usize;
            let face = 0.5 + profile(offset / 5., 904);
            for r in start..HEIGHT - 2 {
                let depth = (r - start) as f32;
                let canopy = 0.66 - 0.28 * row as f32
                    + 0.56 * profile((x + depth * 0.32) / 7., 346)
                    + 0.21 * profile(depth / 3., i as i32)
                    - 0.011 * depth;
                map[r * WIDTH + i] = [(face * 255.) as u8, (canopy * 255.) as u8, 255, 255];
            }
        }
    }
}

pub(super) fn landscape() -> Image {
    let mut data = vec![[0; 4]; WIDTH * HEIGHT];
    for i in 0..3 {
        project(&mut data, i);
    }
    tree_line(&mut data);
    let mut image = Image::new(
        Extent3d {
            width: WIDTH as u32,
            height: HEIGHT as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data.into_flattened(),
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projected_ranges_remain_visible_without_sky_leaks() {
        let image = landscape();
        assert_eq!(image.width() as usize, WIDTH);
        assert_eq!(image.height() as usize, HEIGHT);
        let data = image.data.unwrap();
        let mut coverage = [0usize; 4];
        for x in 0..WIDTH {
            let mut on_land = false;
            for row in 0..HEIGHT - 3 {
                let start = 4 * (row * WIDTH + x);
                let alpha = data[start + 3];
                if alpha == 0 {
                    assert!(!on_land, "hole in column {x} at {row}");
                    continue;
                }
                assert!(row > 0);
                on_land = true;
                let layer = match data[start + 2] {
                    0 => 0,
                    85 => 1,
                    170 => 2,
                    255 => 3,
                    _ => panic!("invalid depth"),
                };
                coverage[layer] += 1;
            }
            assert!(on_land);
        }
        for count in coverage {
            assert!(count > WIDTH * 8, "mountain layer reduced to a thin band");
        }
    }
}
