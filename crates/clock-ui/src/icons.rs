use std::collections::BTreeMap;
use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use clock_core::DEFAULT_AVATARS;

/// Programmatically synthesized anti-aliased RGBA UI icons (Sun, Moon, and child avatars).
/// Avoids missing emoji glyphs across Linux/Windows/macOS and satisfies 100% procedural art.
#[derive(Resource, Clone)]
pub struct UiIcons {
    pub sun: Handle<Image>,
    pub moon: Handle<Image>,
    pub gear: Handle<Image>,
    pub locked: Handle<Image>,
    pub unlocked: Handle<Image>,
    pub fullscreen_enter: Handle<Image>,
    pub fullscreen_exit: Handle<Image>,
    pub avatars: BTreeMap<String, Handle<Image>>,
}

impl UiIcons {
    pub fn avatar(&self, avatar_id: &str) -> Handle<Image> {
        self.avatars
            .get(avatar_id)
            .cloned()
            .unwrap_or_else(|| self.avatars.values().next().cloned().unwrap_or_default())
    }
}

pub fn create_ui_icons(images: &mut Assets<Image>) -> UiIcons {
    let sun = images.add(build_sun_icon(64));
    let moon = images.add(build_moon_icon(64));
    let gear = images.add(build_gear_icon(64));
    let fullscreen_enter = images.add(build_fullscreen_enter_icon(64));
    let fullscreen_exit = images.add(build_fullscreen_exit_icon(64));
    let mut avatars = BTreeMap::new();
    for &avatar_id in DEFAULT_AVATARS {
        avatars.insert(
            avatar_id.to_string(),
            images.add(build_avatar_icon(avatar_id, 64)),
        );
    }
    UiIcons {
        sun,
        moon,
        gear,
        locked: images.add(stage_lock(true)),
        unlocked: images.add(stage_lock(false)),
        fullscreen_enter,
        fullscreen_exit,
        avatars,
    }
}

/// The open shackle has a gap on the right, so the state is readable without color.
fn stage_lock(locked: bool) -> Image {
    render_sdf_icon(64, |x, y| {
        let top = if locked { 0.3 } else { 0.50 };
        let bottom = if locked || x < 0. { 0. } else { 0.32 };
        let shackle = 0.09 - (x.hypot(y - y.clamp(bottom, top)) - 0.34).abs();
        let dx = (x.abs() - 0.49).max(0.);
        let dy = ((y + 0.34).abs() - 0.32).max(0.);
        let body = 0.13 - dx.hypot(dy);
        let key = (0.14 - x.hypot(y + 0.27)).max(0.07 - dist_segment(x, y, 0., -0.3, 0., -0.52));
        let alpha = smooth_edge(shackle.max(body).min(-key), 0.05);
        if locked {
            [1., 1., 1., alpha]
        } else {
            [0.29, 0.35, 0.45, alpha]
        }
    })
}

/// Renders a crisp golden Sun with glowing aura and 8 radiating rounded sunbeams.
pub fn build_sun_icon(size: u32) -> Image {
    render_sdf_icon(size, |nx, ny| {
        let r = (nx * nx + ny * ny).sqrt();
        let angle = ny.atan2(nx);

        // Soft warm aura.
        let aura = ((0.94 - r) / 0.42).clamp(0.0, 1.0).powf(2.0) * 0.35;
        let mut col = [1.0, 0.85, 0.28, aura];

        // 8 golden rays around outer ring.
        let ray_wave = (angle * 8.0).cos();
        let ray_outer = 0.72 + 0.20 * ray_wave.max(0.0).powf(1.6);
        if r >= 0.48 {
            let ray_alpha = smooth_edge(ray_outer - r, 0.05) * smooth_edge(r - 0.50, 0.04);
            col = alpha_over(col, [1.0, 0.76, 0.14, ray_alpha]);
        }

        // Core sun disc with subtle warm center gradient.
        let disc_alpha = smooth_edge(0.46 - r, 0.045);
        let core_t = (1.0 - r / 0.46).clamp(0.0, 1.0);
        let core_col = [1.0, 0.84 + 0.14 * core_t, 0.22 + 0.36 * core_t, disc_alpha];
        alpha_over(col, core_col)
    })
}

/// Renders a crisp glowing crescent Moon with two tiny stars.
pub fn build_moon_icon(size: u32) -> Image {
    render_sdf_icon(size, |nx, ny| {
        // Outer moon circle minus offset shadow circle -> smooth crescent.
        let d_outer = (nx * nx + ny * ny).sqrt();
        let cx = nx - 0.28;
        let cy = ny - 0.16;
        let d_cut = (cx * cx + cy * cy).sqrt();

        let outer_a = smooth_edge(0.72 - d_outer, 0.05);
        let cut_a = smooth_edge(d_cut - 0.60, 0.05);
        let crescent_a = outer_a * cut_a;

        let mut col = [
            0.76,
            0.86,
            1.0,
            ((0.88 - d_outer) / 0.4).clamp(0.0, 1.0) * 0.18,
        ];
        let moon_col = [0.96, 0.96, 0.80, crescent_a];
        col = alpha_over(col, moon_col);

        // Two sparkling 4-point stars nestled in the crescent hollow.
        for &(sx, sy, sr) in &[(0.34_f32, 0.34_f32, 0.16_f32), (0.56, -0.06, 0.11)] {
            let dx = (nx - sx).abs();
            let dy = (ny - sy).abs();
            let star_d = (dx.powf(0.65) + dy.powf(0.65)).powf(1.0 / 0.65);
            let sa = smooth_edge(sr - star_d, 0.04);
            col = alpha_over(col, [1.0, 0.98, 0.84, sa]);
        }
        col
    })
}

/// Renders a crisp 8-tooth mechanical gear icon for the Settings button.
pub fn build_gear_icon(size: u32) -> Image {
    render_sdf_icon(size, |nx, ny| {
        let r = (nx * nx + ny * ny).sqrt();
        let angle = ny.atan2(nx);

        // 8 crisp rounded gear teeth via sharpened cosine wave.
        let tooth_wave = ((angle * 8.0).cos() * 2.4).clamp(-1.0, 1.0);
        let outer_r = 0.69 + 0.16 * (tooth_wave * 0.5 + 0.5);

        let outer_a = smooth_edge(outer_r - r, 0.055);
        let hole_a = smooth_edge(r - 0.28, 0.05);
        let body_a = outer_a * hole_a;

        // Subtle top-left metallic sheen across the gear body.
        let shade = ((ny * 0.45 - nx * 0.25) * 0.5 + 0.5).clamp(0.0, 1.0);
        let r_c = 0.20 + 0.14 * shade;
        let g_c = 0.25 + 0.15 * shade;
        let b_c = 0.36 + 0.16 * shade;

        // Inner bevel ring highlight around center axle hole.
        let ring = smooth_edge(0.41 - r, 0.04) * smooth_edge(r - 0.30, 0.04) * 0.22;
        let base = [r_c, g_c, b_c, body_a];
        alpha_over(base, [1.0, 1.0, 1.0, ring * body_a])
    })
}

/// Renders a cute stylized circular animal avatar badge for child profiles.
pub fn build_avatar_icon(avatar_id: &str, size: u32) -> Image {
    let (bg, fur, inner, accent) = match avatar_id {
        "fox" => (
            [0.24, 0.56, 0.72],
            [0.92, 0.44, 0.16],
            [0.98, 0.94, 0.86],
            [0.20, 0.16, 0.16],
        ),
        "owl" => (
            [0.28, 0.34, 0.62],
            [0.56, 0.40, 0.28],
            [0.92, 0.84, 0.70],
            [0.96, 0.72, 0.18],
        ),
        "lion" => (
            [0.34, 0.64, 0.42],
            [0.94, 0.72, 0.26],
            [0.98, 0.88, 0.60],
            [0.64, 0.32, 0.12],
        ),
        "rabbit" => (
            [0.72, 0.46, 0.76],
            [0.95, 0.93, 0.96],
            [0.98, 0.72, 0.78],
            [0.24, 0.20, 0.26],
        ),
        "cat" => (
            [0.90, 0.60, 0.30],
            [0.44, 0.46, 0.54],
            [0.94, 0.80, 0.82],
            [0.18, 0.20, 0.24],
        ),
        "panda" => (
            [0.32, 0.66, 0.58],
            [0.96, 0.96, 0.97],
            [0.16, 0.17, 0.20],
            [0.14, 0.15, 0.18],
        ),
        _ => (
            [0.40, 0.56, 0.82],
            [0.92, 0.76, 0.42],
            [0.98, 0.94, 0.86],
            [0.20, 0.20, 0.24],
        ),
    };

    let is_lion = avatar_id == "lion";
    let is_rabbit = avatar_id == "rabbit";
    let is_panda = avatar_id == "panda";
    let is_owl = avatar_id == "owl";

    render_sdf_icon(size, |nx, ny| {
        let r = (nx * nx + ny * ny).sqrt();
        // Background circular badge.
        let badge_a = smooth_edge(0.94 - r, 0.04);
        if badge_a <= 0.001 {
            return [0.0, 0.0, 0.0, 0.0];
        }
        let mut col = [bg[0], bg[1], bg[2], badge_a];

        // Subtle inner rim highlight.
        let rim = smooth_edge(0.94 - r, 0.03) * smooth_edge(r - 0.86, 0.03) * 0.28;
        col = alpha_over(col, [1.0, 1.0, 1.0, rim]);

        // Optional scalloped lion mane behind head.
        if is_lion {
            let a = ny.atan2(nx);
            let mane_r = 0.66 + 0.09 * (a * 12.0).cos();
            let ma = smooth_edge(mane_r - r, 0.045);
            col = alpha_over(col, [accent[0], accent[1], accent[2], ma]);
        }

        // Ears.
        for sign in [-1.0_f32, 1.0_f32] {
            let (ex, ey, rx, ry) = if is_rabbit {
                (sign * 0.26, 0.52, 0.14, 0.34)
            } else {
                (sign * 0.38, 0.42, 0.20, 0.22)
            };
            let ed = (((nx - ex) / rx).powi(2) + ((ny - ey) / ry).powi(2)).sqrt();
            let ear_col = if is_panda { accent } else { fur };
            let ea = smooth_edge(1.0 - ed, 0.12);
            col = alpha_over(col, [ear_col[0], ear_col[1], ear_col[2], ea]);

            if !is_panda {
                let ia = smooth_edge(0.60 - ed, 0.12);
                col = alpha_over(col, [inner[0], inner[1], inner[2], ia]);
            }
        }

        // Head circle.
        let head_d = (nx * nx + (ny + 0.06).powi(2)).sqrt();
        let ha = smooth_edge(0.56 - head_d, 0.045);
        col = alpha_over(col, [fur[0], fur[1], fur[2], ha]);

        // Cheeks / muzzle / panda eye patches.
        if is_panda {
            for sign in [-1.0_f32, 1.0_f32] {
                let pd = ((nx - sign * 0.21).powi(2) + (ny - 0.02).powi(2)).sqrt();
                let pa = smooth_edge(0.16 - pd, 0.04);
                col = alpha_over(col, [accent[0], accent[1], accent[2], pa]);
            }
        } else {
            let md = ((nx / 0.30).powi(2) + ((ny + 0.24) / 0.20).powi(2)).sqrt();
            let ma = smooth_edge(1.0 - md, 0.12);
            col = alpha_over(col, [inner[0], inner[1], inner[2], ma]);
        }

        // Eyes + bright catchlights.
        for sign in [-1.0_f32, 1.0_f32] {
            let ex = sign * 0.20;
            let ey = 0.04;
            let ed = ((nx - ex).powi(2) + (ny - ey).powi(2)).sqrt();
            if is_owl {
                let ring_a = smooth_edge(0.15 - ed, 0.035);
                col = alpha_over(col, [1.0, 0.96, 0.86, ring_a]);
            }
            let pupil_a = smooth_edge(0.085 - ed, 0.03);
            let pupil_c = if is_panda {
                [1.0, 1.0, 1.0]
            } else {
                [0.12, 0.12, 0.16]
            };
            col = alpha_over(col, [pupil_c[0], pupil_c[1], pupil_c[2], pupil_a]);

            let glint_d = ((nx - (ex - 0.025)).powi(2) + (ny - (ey + 0.025)).powi(2)).sqrt();
            let ga = smooth_edge(0.03 - glint_d, 0.02);
            col = alpha_over(col, [1.0, 1.0, 1.0, ga]);
        }

        // Nose or owl beak.
        let nose_d = ((nx / 0.11).powi(2) + ((ny + 0.14) / 0.08).powi(2)).sqrt();
        let na = smooth_edge(1.0 - nose_d, 0.16);
        let nose_c = if is_owl { accent } else { [0.20, 0.16, 0.18] };
        col = alpha_over(col, [nose_c[0], nose_c[1], nose_c[2], na]);

        col
    })
}

fn render_sdf_icon(size: u32, shader: impl Fn(f32, f32) -> [f32; 4]) -> Image {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    let inv = 2.0 / (size as f32);
    for py in 0..size {
        // Flip Y so +1 is up, -1 is down.
        let ny = 1.0 - (py as f32 + 0.5) * inv;
        for px in 0..size {
            let nx = (px as f32 + 0.5) * inv - 1.0;
            let [r, g, b, a] = shader(nx, ny);
            data.push((r.clamp(0.0, 1.0) * 255.0).round() as u8);
            data.push((g.clamp(0.0, 1.0) * 255.0).round() as u8);
            data.push((b.clamp(0.0, 1.0) * 255.0).round() as u8);
            data.push((a.clamp(0.0, 1.0) * 255.0).round() as u8);
        }
    }
    let _ = TAU; // keep import clean if extended
    Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

fn smooth_edge(signed_dist: f32, width: f32) -> f32 {
    let t = (signed_dist / width + 0.5).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn alpha_over(dst: [f32; 4], src: [f32; 4]) -> [f32; 4] {
    let sa = src[3].clamp(0.0, 1.0);
    let da = dst[3].clamp(0.0, 1.0);
    let out_a = sa + da * (1.0 - sa);
    if out_a <= 1e-5 {
        return [0.0, 0.0, 0.0, 0.0];
    }
    let r = (src[0] * sa + dst[0] * da * (1.0 - sa)) / out_a;
    let g = (src[1] * sa + dst[1] * da * (1.0 - sa)) / out_a;
    let b = (src[2] * sa + dst[2] * da * (1.0 - sa)) / out_a;
    [r, g, b, out_a]
}

fn dist_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let vx = bx - ax;
    let vy = by - ay;
    let wx = px - ax;
    let wy = py - ay;
    let len_sq = vx * vx + vy * vy;
    let t = if len_sq > 1e-6 {
        ((wx * vx + wy * vy) / len_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let dx = wx - vx * t;
    let dy = wy - vy * t;
    (dx * dx + dy * dy).sqrt()
}

/// Renders four corner arrows pointing outward (action: enter fullscreen).
pub fn build_fullscreen_enter_icon(size: u32) -> Image {
    render_sdf_icon(size, |nx, ny| {
        let ax = nx.abs();
        let ay = ny.abs();
        let d_h = dist_segment(ax, ay, 0.34, 0.74, 0.74, 0.74);
        let d_v = dist_segment(ax, ay, 0.74, 0.34, 0.74, 0.74);
        let d_diag = dist_segment(ax, ay, 0.24, 0.24, 0.68, 0.68);
        let d = d_h.min(d_v).min(d_diag);

        let outline_a = smooth_edge(0.168 - d, 0.042) * 0.92;
        let stroke_a = smooth_edge(0.095 - d, 0.040);
        let base = [0.99, 0.98, 0.94, outline_a];
        alpha_over(base, [0.12, 0.17, 0.28, stroke_a])
    })
}

/// Renders four corner arrows pointing inward toward the center (action: exit fullscreen).
pub fn build_fullscreen_exit_icon(size: u32) -> Image {
    render_sdf_icon(size, |nx, ny| {
        let ax = nx.abs();
        let ay = ny.abs();
        let d_h = dist_segment(ax, ay, 0.26, 0.26, 0.64, 0.26);
        let d_v = dist_segment(ax, ay, 0.26, 0.26, 0.26, 0.64);
        let d_diag = dist_segment(ax, ay, 0.32, 0.32, 0.76, 0.76);
        let d = d_h.min(d_v).min(d_diag);

        let outline_a = smooth_edge(0.168 - d, 0.042) * 0.92;
        let stroke_a = smooth_edge(0.095 - d, 0.040);
        let base = [0.99, 0.98, 0.94, outline_a];
        alpha_over(base, [0.12, 0.17, 0.28, stroke_a])
    })
}
