# Adding a world to SkyClock

Each world implements [ClockScenePlugin](../crates/clock-engine/src/scene_plugin.rs). The engine handles the clock, answers and curtain transitions. A world supplies its scenery, clock theme, feedback and music.

This guide adds **Emerald Jungle** with the ID `jungle`. The existing **Mayan Jungle** uses `maya_jungle`. For complete examples, see [Sunny Beach](../crates/clock-scenes/src/beach.rs) for a shared sky material and [Golden Desert](../crates/clock-scenes/src/desert.rs) for custom shaders and effects.

## 1. Name the world

Choose a stable ID. Add the title and description to [en.ftl](../locales/en.ftl) and translate them in each of the other [language files](../locales). The [localization guide](LOCALIZATION.md) covers message IDs and testing.

```fluent
scene-jungle-title = Emerald Jungle
scene-jungle-desc = Tall palms, waterfall mist and glowing fireflies
```

## 2. Create the scene plugin

Create `crates/clock-scenes/src/jungle.rs`. This starter scene draws a sky that changes with the clock and gives the dial a green bezel. [ClockScenesCommonPlugin](../crates/clock-scenes/src/lib.rs) already registers the sky material and the particle system.

```rust
use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use clock_core::{SceneId, SceneMetadata};
use clock_engine::resources::{ClockTheme, GameClockState, SpawnSceneMessage};
use clock_engine::scene_plugin::{ClockScenePlugin, SceneRoot};
use clock_engine::viewport::{SCENE_2D_LAYER, WORLD_HEIGHT};

use crate::sky_shader::{DiurnalSkyMaterial, DiurnalSkyPalette};

pub const JUNGLE_SCENE_ID: &str = "jungle";
const SKY_WIDTH: f32 = 2400.0;

pub const JUNGLE_SKY_PALETTE: DiurnalSkyPalette = DiurnalSkyPalette {
    zenith_morning: [0.24, 0.56, 0.64],
    zenith_day: [0.14, 0.56, 0.80],
    zenith_evening: [0.26, 0.22, 0.44],
    zenith_night: [0.03, 0.08, 0.14],
    horizon_morning: [0.96, 0.78, 0.54],
    horizon_day: [0.64, 0.90, 0.84],
    horizon_evening: [0.92, 0.46, 0.30],
    horizon_night: [0.06, 0.16, 0.22],
    sun_glow_morning: [1.0, 0.84, 0.46],
    sun_glow_day: [1.0, 0.95, 0.68],
    sun_glow_evening: [1.0, 0.54, 0.26],
    star_intensity: 0.95,
    heat_shimmer: 0.15,
    cloud_density: 0.55,
};

pub struct JungleScenePlugin;

#[derive(Component)]
struct JungleSky;

impl ClockScenePlugin for JungleScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(JUNGLE_SCENE_ID),
            title_i18n_key: "scene-jungle-title".into(),
            description_i18n_key: "scene-jungle-desc".into(),
            music_profile_id: JUNGLE_SCENE_ID.into(),
            accent_rgb: [0.16, 0.68, 0.42],
        }
    }

    fn build_scene(&self, app: &mut App) {
        app.add_systems(Update, (spawn_jungle, update_sky).chain());
    }
}

fn spawn_jungle(
    mut commands: Commands,
    mut events: MessageReader<SpawnSceneMessage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut skies: ResMut<Assets<DiurnalSkyMaterial>>,
    mut theme: ResMut<ClockTheme>,
) {
    if !events.read().any(|ev| ev.0.as_str() == JUNGLE_SCENE_ID) {
        return;
    }

    *theme = ClockTheme {
        bezel_color: Color::srgb(0.16, 0.68, 0.42),
        ..default()
    };
    commands.spawn((
        SceneRoot,
        JungleSky,
        Mesh2d(meshes.add(Rectangle::new(SKY_WIDTH, WORLD_HEIGHT))),
        MeshMaterial2d(skies.add(DiurnalSkyMaterial::default())),
        Transform::from_xyz(0.0, 0.0, -10.0),
        RenderLayers::layer(SCENE_2D_LAYER),
    ));
}

fn update_sky(
    clock: Res<GameClockState>,
    time: Res<Time>,
    sky: Query<&MeshMaterial2d<DiurnalSkyMaterial>, With<JungleSky>>,
    mut skies: ResMut<Assets<DiurnalSkyMaterial>>,
) {
    if let Ok(handle) = sky.single()
        && let Some(mut material) = skies.get_mut(&handle.0)
    {
        material.data = JUNGLE_SKY_PALETTE.evaluate_uniform(
            &clock.diurnal, time.elapsed_secs(), 0.0,
            SKY_WIDTH, WORLD_HEIGHT, 345.0, 286.0, 28.0,
        );
    }
}
```

The last three arguments to [evaluate_uniform](../crates/clock-scenes/src/sky_shader.rs) are the horizontal and vertical radii of the celestial arc and the horizon height. Use the same values when positioning the sun and moon. The game clock drives daylight. Elapsed seconds drive effects such as drifting clouds.

Draw the moon as a **crescent** in every world. Children use its silhouette to distinguish night from day. Keep the sky visible between the tips and check the silhouette against the clock and profile badge with the answer panel open. For painted scenes use [crescent_moon](../crates/clock-scenes/src/art.rs) with a blended color material. For a cratered crescent use [DesertMoonMaterial](../crates/clock-scenes/src/desert_shaders.rs) on a square quad.

## 3. Register the scene and music

In [clock-scenes/src/lib.rs](../crates/clock-scenes/src/lib.rs), declare `pub mod jungle;` and add `jungle::JUNGLE_SCENE_ID` to `ALL_SCENE_IDS`. The app uses this list to choose a starting world.

In [clock-app/src/main.rs](../crates/clock-app/src/main.rs), add the following code inside `main` after the other scene registrations and before `app.run()`. The file already imports `AppClockSceneExt`.

```rust
use clock_audio::AppClockAudioExt;
use clock_scenes::jungle::{JUNGLE_SCENE_ID, JungleScenePlugin};

app.register_clock_scene(JungleScenePlugin);

let mut music = clock_audio::music::default_storybook_profile();
music.id = JUNGLE_SCENE_ID.into();
app.register_music_profile(music);
```

This gives the new world the storybook score as a starting point. To write a custom score, see [SceneMusicProfile](../crates/clock-audio/src/music.rs) and [the mountain score](../crates/clock-audio/src/music/mountains.rs). Choose instruments, background patterns, a victory cue and a correction melody. The profile ID must match `music_profile_id` in the scene metadata. The audio system falls back to the default score for an unknown ID.

## 4. Add scenery and feedback

- **Cleanup.** Mark each top-level scene entity with `SceneRoot`. Attach its decorations as children. The engine removes those trees and resets `ClockVisualExtras` when the curtain closes. Set the complete `ClockTheme` when the new scene spawns.
- **Cameras.** Put every 2D decoration on `SCENE_2D_LAYER` (0). The engine draws the 3D clock on `CLOCK_3D_LAYER` (1). See [Cameras and layout](ARCHITECTURE.md#cameras-and-layout).
- **Framing.** At a world height of 720, a width of 2400 covers ultrawide screens. Use this width for the sky and horizon ribbons. Start with tall trees and towers at `|x| ≥ 320` and low scenery below `y = −270`. For landmarks that should stay visible as the answer panel opens, adapt their positions to `LayoutState.frame.scene_viewport`.
- **Animation.** Filter queries by a scene-specific component such as `JungleSky`. For systems that operate on shared resources, check `ActiveScene.current` before doing work. Reuse meshes and materials across frames. Use `clock.diurnal` and `blend_phase_color` to shade decorations.
- **Feedback.** Read `AnswerEvaluatedMessage` in `PostUpdate` before `ParticleSpawnSet`. Check that your world is active. Send a [ParticleBurstMessage](../crates/clock-scenes/src/particles.rs) for a celebration or a gentle correction effect.

## 5. Check the result

Register the plugin in `build_all_worlds_app` and update the world count, palette and theme checks in [all_worlds_tests.rs](../crates/clock-scenes/tests/all_worlds_tests.rs). Add both translation keys to [core_tests.rs](../crates/clock-core/tests/core_tests.rs). For a new score, add coverage in [audio_tests.rs](../crates/clock-audio/tests/audio_tests.rs). Update the [world list](../README.md).

```sh
cargo test --locked --workspace
cargo run --locked -p clock-app
```

Check the world at noon and midnight, with the panel at 20% and 50%. Try both a correct and an incorrect answer. After the curtain opens again, verify that the previous world's decorations, dial and music have disappeared.
