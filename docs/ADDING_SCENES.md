# Руководство по добавлению новых сцен

Архитектура игры позволяет добавлять новые миры (**Джунгли**, **Горы**, **Пляж**, **Космос** и любые другие) как полностью независимые плагины **без изменения `clock-core`, `clock-engine`, `clock-ui` и `clock-audio`**.

В качестве эталонных реализаций можно использовать:
- `crates/clock-scenes/src/desert.rs` (Золотая пустыня)
- `crates/clock-scenes/src/castle.rs` (Средневековый замок)

---

## Пошаговое добавление новой сцены (пример: `jungle`)

### Шаг 1. Добавьте локализованные названия в `locales/*.ftl`

В каждый языковой файл (`locales/en.ftl`, `locales/ru.ftl` и остальные) добавьте ключи названия и описания:

```fluent
scene-jungle-title = Emerald Jungle
scene-jungle-desc = Tall palms, waterfall mist, and glowing fireflies
```

### Шаг 2. Создайте модуль сцены, реализующий `ClockScenePlugin`

Создайте файл `crates/clock-scenes/src/jungle.rs` (или отдельный крейт, зависящий от `clock-core`, `clock-engine`, `clock-scenes`, `clock-audio`):

```rust
use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use clock_core::{SceneId, SceneMetadata};
use clock_engine::resources::{
    AnswerEvaluatedMessage, ClockTheme, GameClockState, SpawnSceneMessage,
};
use clock_engine::scene_plugin::{ActiveScene, ClockScenePlugin, SceneRoot};
use clock_engine::viewport::SCENE_2D_LAYER;

use crate::particles::{ParticleBurstMessage, ParticleShape, ParticleSpawnSet};
use crate::sky_shader::{DiurnalSkyMaterial, DiurnalSkyPalette};

pub const JUNGLE_SCENE_ID: &str = "jungle";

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

impl ClockScenePlugin for JungleScenePlugin {
    fn metadata(&self) -> SceneMetadata {
        SceneMetadata {
            id: SceneId::new(JUNGLE_SCENE_ID),
            title_i18n_key: "scene-jungle-title".to_string(),
            description_i18n_key: "scene-jungle-desc".to_string(),
            music_profile_id: "jungle".to_string(),
            accent_rgb: [0.16, 0.68, 0.42],
        }
    }

    fn build_scene(&self, app: &mut App) {
        app.add_systems(Update, (spawn_jungle_scene, animate_jungle))
            .add_systems(
                PostUpdate,
                emit_jungle_feedback.before(ParticleSpawnSet),
            );
    }
}
```

### Важные правила при спавне и анимации сцены

1. **Корневой компонент `SceneRoot`:** все сущности сцены спавните дочерними элементами корня с маркером `SceneRoot` — движок автоматически удалит их за закрытой шторкой при переключении на другой мир.
2. **Слой рендеринга `RenderLayers::layer(SCENE_2D_LAYER)`:** все 2D-декорации, небо и светила должны находиться на слое `SCENE_2D_LAYER` (`0`), а часы автоматически рендерятся поверх них на 3D-слое `CLOCK_3D_LAYER` (`1`).
3. **Запас ширины под 21:9:** фон неба (`DiurnalSkyMaterial`) и горизонтные ленты (`build_horizon_ribbon_mesh`) делайте шириной не менее `2400.0` мировых единиц при `WORLD_HEIGHT = 720.0`.
4. **Читаемость часов:** размещайте крупные вертикальные декорации (деревья, башни, скалы) ближе к краям (`|x| >= 320.0`), а низкие элементы (водоёмы, стены) — ниже `y = -270.0`, чтобы не перекрывать циферблат в центре.
5. **Синхронизация со временем суток:** используйте `clock.diurnal` (`Res<GameClockState>`) для `JUNGLE_SKY_PALETTE.evaluate_uniform(...)`, положения Солнца/Луны и палитры декораций (`blend_phase_color`).
6. **Стилизация часов:** при получении `SpawnSceneMessage` для вашей сцены запишите тематическую палитру в ресурс `ResMut<ClockTheme>`.
7. **Обратная связь и частицы:** слушайте `MessageReader<AnswerEvaluatedMessage>` в `PostUpdate` перед `ParticleSpawnSet` и отправляйте `ParticleBurstMessage` для праздничного салюта (`is_correct == true`) или мягкой грустной анимации (`is_correct == false`).

### Шаг 3. Зарегистрируйте тематический музыкальный профиль

Создайте `SceneMusicProfile` (см. примеры в `crates/clock-audio/src/music.rs`) с собственным ладом, инструментами (`Timbre`), фоновым рисунком, весёлым маршем победы и грустной мелодией, и зарегистрируйте его при старте приложения через `AppClockAudioExt`:

```rust
use clock_audio::AppClockAudioExt;

app.register_music_profile(jungle_music_profile());
```

`ClockAudioPlugin` автоматически переключится на профиль с `id == metadata().music_profile_id` при входе в сцену.

### Шаг 4. Подключите плагин в `clock-app`

В `crates/clock-app/src/main.rs` добавьте одну строку регистрации:

```rust
app.register_clock_scene(DesertScenePlugin)
   .register_clock_scene(CastleScenePlugin)
   .register_clock_scene(JungleScenePlugin);
```

Новая сцена автоматически появится в окне «Выбери мир» с переходом через общую анимированную шторку, собственным циферблатом, шейдером неба, частицами и процедурной музыкой.
