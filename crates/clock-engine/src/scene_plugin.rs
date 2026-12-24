use bevy::prelude::*;
use clock_core::{SceneId, SceneMetadata, SceneRegistry};

use crate::resources::{ClockVisualExtras, SpawnSceneMessage};

/// Marker placed on every root entity owned by the currently active scene so it is
/// cleanly despawned while the transition curtain is closed.
#[derive(Component, Debug, Default)]
pub struct SceneRoot;

/// Unscaled radius of a sun or moon on the 2D scene layer, excluding its glow.
/// The profile HUD can make room for these discs when the hands stop.
#[derive(Component)]
pub struct CelestialDisc(pub f32);

/// Bevy resource holding metadata for all registered scene plugins.
#[derive(Resource, Debug, Default)]
pub struct SceneRegistryResource(pub SceneRegistry);

/// Tracks the currently active scene and any scene queued for transition behind the curtain.
#[derive(Resource, Debug, Clone)]
pub struct ActiveScene {
    pub current: SceneId,
    pub pending: Option<SceneId>,
    pub has_spawned_once: bool,
}

impl ActiveScene {
    pub fn new(initial: SceneId) -> Self {
        Self {
            current: initial,
            pending: None,
            has_spawned_once: false,
        }
    }
}

/// Extension trait implemented by independent scene modules (Desert, Medieval Castle, Jungle, etc.).
///
/// New scenes register themselves via [`AppClockSceneExt::register_clock_scene`] without
/// modifying `clock-core` or `clock-engine`.
pub trait ClockScenePlugin: Send + Sync + 'static {
    /// Pure metadata describing the scene's ID, i18n keys, music profile, and UI accent.
    fn metadata(&self) -> SceneMetadata;

    /// Registers scene-specific Bevy systems (responding to [`SpawnSceneMessage`], animating
    /// diurnal decorations, celebration/correction feedback, etc.).
    fn build_scene(&self, app: &mut App);
}

/// Ergonomic `App` extension for registering [`ClockScenePlugin`] implementations.
pub trait AppClockSceneExt {
    fn register_clock_scene<S: ClockScenePlugin>(&mut self, scene: S) -> &mut Self;
}

impl AppClockSceneExt for App {
    fn register_clock_scene<S: ClockScenePlugin>(&mut self, scene: S) -> &mut Self {
        if !self.world().contains_resource::<SceneRegistryResource>() {
            self.insert_resource(SceneRegistryResource::default());
        }
        let meta = scene.metadata();
        {
            let mut reg = self.world_mut().resource_mut::<SceneRegistryResource>();
            if let Err(err) = reg.0.register_metadata(meta) {
                warn!("Scene registration skipped: {err}");
                return self;
            }
        }
        scene.build_scene(self);
        self
    }
}

/// Despawns all [`SceneRoot`] entities belonging to the outgoing scene and emits [`SpawnSceneMessage`]
/// for the incoming scene. Called by the game loop when the curtain reaches full coverage.
pub fn swap_active_scene_behind_curtain(
    commands: &mut Commands,
    active_scene: &mut ActiveScene,
    scene_roots: &Query<Entity, With<SceneRoot>>,
) {
    for entity in scene_roots.iter() {
        commands.entity(entity).despawn();
    }
    if let Some(next_id) = active_scene.pending.take() {
        active_scene.current = next_id;
    }
    active_scene.has_spawned_once = true;
    commands.insert_resource(ClockVisualExtras::default());
    // Publish only after the queued reset. Otherwise a scene running in this same
    // Update may set its custom dial before the deferred reset overwrites it.
    commands.write_message(SpawnSceneMessage(active_scene.current.clone()));
}
