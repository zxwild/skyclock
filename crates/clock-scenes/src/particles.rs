use std::f32::consts::TAU;

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use clock_engine::scene_plugin::SceneRoot;
use clock_engine::viewport::SCENE_2D_LAYER;

use crate::svg_geometry::build_star_mesh;

/// Maximum active particles across a scene so frame rate stays locked on every device.
pub const MAX_SCENE_PARTICLES: usize = 220;

/// Shape of a procedural 2D particle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleShape {
    Circle,
    Star,
    Diamond,
}

/// Request emitted by any scene plugin to burst themed particles (celebration, sad feedback, sparkles).
#[derive(Message, Debug, Clone)]
pub struct ParticleBurstMessage {
    pub origin: Vec2,
    pub spread: Vec2,
    pub count: usize,
    pub shape: ParticleShape,
    pub colors: Vec<Color>,
    pub speed_min: f32,
    pub speed_max: f32,
    pub angle_min_rad: f32,
    pub angle_max_rad: f32,
    pub gravity: Vec2,
    pub lifetime_min: f32,
    pub lifetime_max: f32,
    pub start_scale: f32,
    pub end_scale: f32,
    pub z_depth: f32,
}

/// Live 2D particle simulated by [`SceneParticlesPlugin`].
#[derive(Component, Debug)]
pub struct SceneParticle {
    pub velocity: Vec2,
    pub gravity: Vec2,
    pub age: f32,
    pub lifetime: f32,
    pub start_scale: f32,
    pub end_scale: f32,
    pub spin_speed: f32,
    pub base_color: Color,
}

#[derive(Resource)]
struct ParticleMeshes {
    circle: Handle<Mesh>,
    star: Handle<Mesh>,
    diamond: Handle<Mesh>,
    prng: u32,
}

impl ParticleMeshes {
    fn next_f32(&mut self) -> f32 {
        let mut x = self.prng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.prng = if x == 0 { 0xCAFE_BABE } else { x };
        (self.prng as f32) / (u32::MAX as f32)
    }

    fn range(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.next_f32()
    }
}

/// System set in `PostUpdate` during which queued [`ParticleBurstMessage`] bursts are spawned.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ParticleSpawnSet;

/// Reusable GPU-accelerated 2D particle system shared by all scene plugins.
pub struct SceneParticlesPlugin;

impl Plugin for SceneParticlesPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<ParticleBurstMessage>()
            .add_systems(Startup, init_particle_meshes)
            .add_systems(
                PostUpdate,
                (
                    spawn_particle_bursts.in_set(ParticleSpawnSet),
                    update_scene_particles,
                )
                    .chain(),
            );
    }
}

fn init_particle_meshes(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    let circle = meshes.add(Circle::new(6.0));
    let star = meshes.add(build_star_mesh(5, 10.0, 4.5));
    let diamond = meshes.add(build_star_mesh(4, 9.0, 3.8));
    commands.insert_resource(ParticleMeshes {
        circle,
        star,
        diamond,
        prng: 0x1337_D35E,
    });
}

fn spawn_particle_bursts(
    mut commands: Commands,
    mut bursts: MessageReader<ParticleBurstMessage>,
    mut p_meshes: ResMut<ParticleMeshes>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    existing: Query<(), With<SceneParticle>>,
) {
    let mut current_count = existing.iter().count();
    let layer = RenderLayers::layer(SCENE_2D_LAYER);

    for burst in bursts.read() {
        let mesh = match burst.shape {
            ParticleShape::Circle => p_meshes.circle.clone(),
            ParticleShape::Star => p_meshes.star.clone(),
            ParticleShape::Diamond => p_meshes.diamond.clone(),
        };

        for _ in 0..burst.count {
            if current_count >= MAX_SCENE_PARTICLES {
                break;
            }
            current_count += 1;

            let ox = burst.origin.x + p_meshes.range(-burst.spread.x, burst.spread.x);
            let oy = burst.origin.y + p_meshes.range(-burst.spread.y, burst.spread.y);
            let angle = p_meshes.range(burst.angle_min_rad, burst.angle_max_rad);
            let speed = p_meshes.range(burst.speed_min, burst.speed_max);
            let vel = Vec2::new(angle.cos() * speed, angle.sin() * speed);
            let lifetime = p_meshes
                .range(burst.lifetime_min, burst.lifetime_max)
                .max(0.1);
            let spin = p_meshes.range(-4.5, 4.5);
            let color = if burst.colors.is_empty() {
                Color::srgb(1.0, 0.88, 0.40)
            } else {
                let ci =
                    (p_meshes.next_f32() * burst.colors.len() as f32) as usize % burst.colors.len();
                burst.colors[ci]
            };

            let mat = materials.add(ColorMaterial::from_color(color));
            commands.spawn((
                SceneRoot,
                SceneParticle {
                    velocity: vel,
                    gravity: burst.gravity,
                    age: 0.0,
                    lifetime,
                    start_scale: burst.start_scale,
                    end_scale: burst.end_scale,
                    spin_speed: spin,
                    base_color: color,
                },
                Mesh2d(mesh.clone()),
                MeshMaterial2d(mat),
                Transform::from_xyz(ox, oy, burst.z_depth)
                    .with_scale(Vec3::splat(burst.start_scale))
                    .with_rotation(Quat::from_rotation_z(p_meshes.range(0.0, TAU))),
                layer.clone(),
            ));
        }
    }
}

fn update_scene_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut query: Query<(
        Entity,
        &mut SceneParticle,
        &mut Transform,
        &MeshMaterial2d<ColorMaterial>,
    )>,
) {
    let dt = time.delta_secs();
    for (entity, mut p, mut tr, mat_h) in &mut query {
        p.age += dt;
        if p.age >= p.lifetime {
            commands.entity(entity).despawn();
            continue;
        }
        let u = (p.age / p.lifetime).clamp(0.0, 1.0);
        let gravity = p.gravity;
        p.velocity += gravity * dt;
        tr.translation.x += p.velocity.x * dt;
        tr.translation.y += p.velocity.y * dt;
        tr.rotate_z(p.spin_speed * dt);
        let scale = p.start_scale + (p.end_scale - p.start_scale) * u;
        tr.scale = Vec3::splat(scale.max(0.01));

        // Smooth fade-in (first 15%) and fade-out (last 40%).
        let alpha_env = if u < 0.15 {
            u / 0.15
        } else if u > 0.60 {
            (1.0 - u) / 0.40
        } else {
            1.0
        };
        if let Some(mut mat) = materials.get_mut(&mat_h.0) {
            let s = p.base_color.to_srgba();
            mat.color = Color::srgba(s.red, s.green, s.blue, s.alpha * alpha_env.clamp(0.0, 1.0));
        }
    }
}
