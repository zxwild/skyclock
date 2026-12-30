# SkyClock architecture

SkyClock is a Rust 2024 workspace with six crates. The game rules live in [clock-core](../crates/clock-core/src/lib.rs), which runs without Bevy, a window, a GPU or an audio device. The other crates turn those rules into a playable desktop game.

## Workspace

Each arrow points from a crate to a workspace dependency.

```mermaid
graph TD
    APP[clock-app] --> ENGINE[clock-engine]
    APP --> UI[clock-ui]
    APP --> AUDIO[clock-audio]
    APP --> SCENES[clock-scenes]
    APP --> CORE[clock-core]
    UI --> ENGINE
    UI --> CORE
    AUDIO --> ENGINE
    AUDIO --> CORE
    SCENES --> ENGINE
    SCENES --> CORE
    ENGINE --> CORE
```

| Crate | Responsibilities |
| --- | --- |
| [clock-core](../crates/clock-core/src) | Time, hand angles, answer checking, difficulty, configuration, profiles, storage, Fluent translations and the scene registry |
| [clock-engine](../crates/clock-engine/src) | Bevy systems, window and cameras, 3D clock, curtain, scene lifecycle and game loop |
| [clock-ui](../crates/clock-ui/src) | Answer panel, cylindrical number wheels, embedded Nunito font (plus lazy CJK on Web), icons, profile button and settings dialogs |
| [clock-audio](../crates/clock-audio/src) | Procedural instruments, music profiles, effects, mixing and platform audio backends (`cpal` on desktop, `AudioWorklet` on Web) |
| [clock-scenes](../crates/clock-scenes/src) | World plugins, shared sky and material shaders, indexed geometry, SVG tessellation and particles |
| [clock-app](../crates/clock-app/src) | Shared `build_app` assembly plus `platform/{native,web}` startup, configuration/profile loading and plugin registration |

## Startup and saved preferences

On desktop, `clock-app` checks for a user-supplied `game_config.toml`, then [config/default_config.toml](../config/default_config.toml), then the embedded TOML defaults. On WebAssembly (`web/`), the embedded configuration and translations are used directly, profiles persist in `window.localStorage` (`LocalStorageProfileStorage`, with `InMemoryStorage` fallback), and `ProfileManagerResource` dispatches through `BoxedProfileStorage`.

English (`en`) is the initial language and the translation fallback. On a new installation, `default_language` (or the browser language on Web) initializes the global preference. A saved profile can override that preference. The app resolves the language before setting the window title. See [Localization](LOCALIZATION.md) for the lookup order and how to add translations.

`ProfileManager` restores the active player's progress. Each profile has a `stage_locked` flag, off by default. While locked, both manual changes and adaptive transitions pause. Attempts still count towards statistics. Unlocking resumes the previous adaptive history. The clock scale, panel width and last window size (desktop) are shared across profiles. The app chooses the starting world from `ALL_SCENE_IDS` and registers each scene with the engine.

## WebAssembly (WebGPU) shell

The `web/` directory contains the [Trunk](https://trunkrs.dev/) entry page (`index.html`, `Trunk.toml`, `style.css`, `audio-worklet.js`, `manifest.json`). Before launching Bevy, the shell checks WebGPU support, shows a localized loading and **Start** overlay (to unlock `AudioContext` and optionally enter fullscreen on touch tablets), displays a landscape hint below 4:3, and bridges profile name taps to a top-of-screen HTML `<input>` bar above Android virtual keyboards.

## One clock for visuals and sound

[GameClockState](../crates/clock-engine/src/resources.rs) holds the target time and the current `ContinuousGameTime`. The latter counts seconds as an `f64` and can exceed 86,400 while `SpinTrajectory` turns the hands through multiple days. The spin peaks at one quarter of its duration. The normalized distance covered at progress `u` is `1 − (1 − u)⁴ × (1 + 4u)`. This gives the child time to follow the changing light as the hands slow to a stop. The engine lands exactly on the target.

Each sample drives four parts of the game.

- `HandAngles::from_continuous` computes the hour, minute and second hand angles. Their angular speeds have a ratio of 1 to 12 to 720.
- `HourSector::from_continuous` identifies the current hour. At 11:55, for example, the hint still highlights the sector starting at 11.
- `DiurnalState` supplies the morning, day, evening and night phases, sun and moon positions, and `daylight_factor`. The four smooth `PhaseWeights` sum to 1.
- The clock lighting and audio systems use the same daylight and phase values to adjust colors, timbre and tempo.

The two 12-hour answer periods and the continuous lighting transitions are independent of the four teaching intervals. `GameTime::task_phase` defines night from 00:00, morning from 06:00, day from 12:00 and evening from 18:00. The generator selects uniformly from the legal hours outside the current interval, then picks minutes and seconds at the stage precision.

## A round of play

[GameLoopPhase](../crates/clock-core/src/scene.rs) defines nine states. [The engine](../crates/clock-engine/src/game_loop.rs) advances them and sends messages to the UI, scene and audio systems.

```mermaid
stateDiagram-v2
    [*] --> CurtainClosing
    CurtainClosing --> CurtainOpening : Swap worlds behind the curtain
    CurtainOpening --> Spinning : Reveal the world
    Spinning --> PostStopPause : Reach the target time
    PostStopPause --> PanelSlidingIn : Finish the observation pause
    PanelSlidingIn --> AwaitingAnswer : Open the answer panel
    AwaitingAnswer --> Celebrating : Correct answer
    AwaitingAnswer --> ShowingCorrection : Show the correct time
    Celebrating --> PanelSlidingOut
    ShowingCorrection --> PanelSlidingOut : Press Next
    PanelSlidingOut --> CurtainClosing : Choose the next world
```

After a mistake, the [correction dialog](../crates/clock-ui/src/answer_panel/correction.rs) displays the expected time and teaching interval over the rollers. The recorded `AnswerEvaluation` supplies the format and seconds visibility, even if that attempt changed the level. Only `ContinueAfterCorrection` advances the round. Older configuration files may contain `correction_display_seconds`, which is now ignored.

The engine avoids repeating the current world when another is available. Once the curtain closes, it removes outgoing `SceneRoot` entities, resets `ClockVisualExtras` and queues `SpawnSceneMessage` for the incoming scene. See [Adding a world](ADDING_SCENES.md).

## Cameras and layout

The [viewport systems](../crates/clock-engine/src/viewport.rs) keep the clock centered as the answer panel opens. If the panel occupies N% of the window, the visible scene narrows from 100% to (100 − N)%. The default split is 60% scene and 40% panel.

| Camera | Layer and order | Projection and coverage |
| --- | --- | --- |
| `Scene2dCamera` | 0 | Orthographic, fixed vertical span of 720 world units. Narrowing the viewport crops the same amount on both sides. |
| `Clock3dCamera` | 1 | Perspective, 34° vertical field of view. Its span at `z = 0` is also 720 units. It shares the scene viewport and preserves the background with `ClearColorConfig::None`. |
| `UiOverlayCamera` | 2 | Full window. `IsDefaultUiCamera` routes the panel, profile button, dialogs and curtain here. The curtain uses `GlobalZIndex(1000)`. |

### Panel width and clock size

`LayoutState` tracks the panel's full width separately from how far it has slid into view. The visible fraction is `panel_width_ratio × panel_reveal`. Startup uses the saved width immediately. Changing the width while the panel is open interpolates the ratio over 0.25 seconds. The panel, scene cameras and clock use the same intermediate value.

[FrameLayout](../crates/clock-core/src/layout.rs) multiplies the shorter side of the fully open scene by `clock_diameter_margin_ratio`. `compute_clock_world_scale` converts the resulting diameter to world units. This base size stays fixed during an ordinary slide. A separate answer-mode scale ranges from 50% to 120% and defaults to 100%.

Window constraints set a minimum of 800×600. `enforce_min_aspect_ratio` maintains at least 4:3. Camera viewports use physical pixels for HiDPI displays. UI calculations use logical window width `w` and height `h`.

```text
UiScale = min(h / 720, w / 1060).clamp(0.76, 1.45)
panel width in UI units  = w × panel_width_ratio / UiScale
panel height in UI units = h / UiScale
```

`LayoutState::panel_size_ui()` uses the full panel size, so sliding the panel does not reflow its contents. [AnswerPanelMetrics](../crates/clock-ui/src/panel_metrics.rs) selects a mode before subtracting padding.

| Full width in UI units | Mode | Period buttons | Settings |
| --- | --- | --- | --- |
| Below 300 | `Narrow` | Stacked | Gear icon |
| 300 to under 422 | `Compact` | Side by side | Gear icon |
| 422 or more | `Regular` | Side by side | Gear icon and label |

Content width is capped at 540 units. Two or three wheels share the row equally and use localized short labels when necessary. The drum radius controls both number projection and drag sensitivity. The profile button occupies at most 46% of the window width and wraps long names.

### Settings

The [settings dialog](../crates/clock-ui/src/modals.rs) opens on **General** for language, profiles and progress. **Interface** contains world selection, hints, roller buttons, clock size, answer panel width and clock spin duration. The duration ranges from 4 to 10 seconds in whole seconds and defaults to 6. A saved choice applies to all profiles starting with the next spin. The web app adds **Graphics** for resolution. The header and tabs stay in place while the list scrolls. Each tab retains its scroll position across setting changes and visits to subpages until the dialog closes.

On the web, [the platform layer](../crates/clock-app/src/platform/mod.rs) computes the effective pixel ratio as `min(browser DPR, 1.75) × preset / 100`. Existing saves default to Maximum (100%). All three cameras share the smaller drawing surface. The [HTML shell](../web/index.html) scales the canvas host back to the original display area with the inverse transform, keeping layout and pointer coordinates in the same logical space. The selection is shared across profiles in browser storage. Native windows retain their original resolution.

### Optional hand hints

When the hands stop, [DifficultyStage::missing_dial_labels](../crates/clock-core/src/difficulty.rs) checks the current hour on the 12-hour dial and the minute and second values on the outer scale. A hidden second hand never gets a hint. If the hour label is missing, the hint uses the answer format. For example, a 24-hour question at 23:59 reveals 23 for the hour even though the short hand is almost at 12.

The [hint overlay](../crates/clock-ui/src/hints.rs) places up to three buttons just outside the bezel. Their positions follow the actual hand angles and the current scene viewport. The layout reserves space for the larger revealed bubbles and moves them along the rim to clear the profile button, window edges and one another. Every revealed value shows the same short localized unit as the compact answer panel. Nearby or displaced bubbles also show their units before reveal.

The [bubble shader](../crates/clock-ui/src/hint.wgsl) tints each bubble with the world's accent color and the corresponding hand color. The sky reflection follows the four daylight weights. Before a tap, only the translucent fill changes slightly. Tapping reveals the number, lights the rim and briefly expands the same UI quad to draw sparks. The rim lights and number remain visible through feedback. The hints disappear as the panel slides out. Revealing a value leaves the wheels, scoring and adaptive progression unchanged.

The top-level `hints_enabled` option defaults to `false`. A choice in Settings overrides the configuration for all players in `profiles.json`. Older saves use the configured default.

### Golden Desert

[Framing](../crates/clock-scenes/src/desert.rs) keeps the pyramids and village on opposite sides of the dial. The rocky horizon and dunes stretch with the viewport. The caravan, date palms and village keep their proportions. The small oasis shares the village transform, so the reflected window lights stay beneath the buildings.

The sun and crescent moon follow the same clockwise orbit around the dial, 12 game hours apart. Both rise on the left, pass above the dial and set on the right. The sky shader uses the same projection as the discs to keep their halos aligned. The moving light illuminates the pyramids and dunes and reflects in the oasis. If the profile would cover a visible `CelestialDisc` after the hands stop, the HUD temporarily shows just the avatar and stage.

The scene caches its meshes on the first visit. The [relief shader](../crates/clock-scenes/src/desert_relief.wgsl) uses local coordinates so the rock strata stay in place as the panel slides. The gold and turquoise lotus inlays use two meshes shared across the entire rim.

### Alpine Mountains

[Framing](../crates/clock-scenes/src/mountains.rs) converts the viewport to scene coordinates. The ridges and lake shore compress horizontally as the panel opens. The chalet and waterfall keep their proportions. The clock radius constrains the chalet size and cable height. The gondola follows the same curve as the cable.

`AlpineState` caches geometry and materials on the first visit. [alpine.wgsl](../crates/clock-scenes/src/mountains/alpine.wgsl) shades snow, water, forest, falls and fog within their respective meshes. In Golden Desert, Alpine Mountains, Mayan Jungle, Sunny Beach, Aquarium View, Sky Harbor, Railway Viaduct, Spaceport, Japanese Garden, North Pole, Medieval Castle, Fairy Forest and Cozy Farm, all three cameras disable MSAA. The clock camera applies FXAA before the UI is drawn. [The sampling plugin](../crates/clock-scenes/src/sampling.rs) restores the original camera settings on exit.

### Sunny Beach

[Sunny Beach](../crates/clock-scenes/src/beach.rs) fits the limestone headlands, palms, sailboat and dolphin jumps to the current viewport and clock radius. The lighthouse and the village windows use the same positions for their daytime and nighttime geometry. The sea shader samples the [same periodic wave pattern](../crates/clock-scenes/src/ocean.rs) as Aquarium View. A narrow strip drawn with the same material hides the submerged part of each dolphin. A correct answer triggers a pair of jumps with sea spray. A missed answer sends a single swell towards the sand.

### Sky Harbor

[Sky Harbor](../crates/clock-scenes/src/sky_harbor.rs) positions the two landings and the aircraft relative to the visible space around the dial. The Sun and crescent follow the coastal orbit behind the peaks and towers. On the first visit, the scene builds indexed meshes and a four-part cloud atlas. Each cloud sample supplies the surface slope, thickness and opacity for the current light direction. The five balloons share one envelope mesh and use separate fabric patterns and burner intensities. A correct answer lights the burners together and reveals a rainbow. A missed answer lifts a bank of mist between the islands.

### Aquarium View

[Aquarium View](../crates/clock-scenes/src/aquarium.rs) frames a shallow reef on both sides of the dial. The Sun and crescent follow the coastal orbit behind the islands. A single periodic texture supplies the light patterns on the water, sand, corals and swimmers. The scene caches this texture, its indexed geometry and material handles on the first visit. Each fish and its tail share a moving pivot at the tail stock. A correct answer releases two streams of bubbles. A missed answer sends a soft wave down through the water.

### Medieval Castle

[Medieval Castle](../crates/clock-scenes/src/castle.rs) caches the keep, gatehouse, valley and river meshes on first entry. Each bank follows its own viewport anchor while the bridge and its reflection share a fixed span. The Sun, crescent and sky halos use the [same orbital projection as Sunny Beach](../crates/clock-scenes/src/orbit.rs), with clearance above the pennant and the clock rim. Daylight controls masonry shadows, windows and reflections. A correct answer lights the towers and launches two bursts of stars. A missed answer briefly raises mist above the river.

### Fairy Forest

[Fairy Forest](../crates/clock-scenes/src/fairy_forest.rs) caches the two distant groves, framing trees, spring, roe deer and near banks on first entry. The branches follow the same smooth splines as Japanese Garden. Bark coordinates follow each limb. A shared botanical atlas supplies the leaf clusters, oak twigs, grasses and fern fronds. The [forest shader](../crates/clock-scenes/src/forest.wgsl) uses a periodic noise tile for drifting mist, moving sunlight and ripples.

The spring and the deer move inward as the viewport narrows. The deer raises her head on a correct answer while fireflies rise from the spring. On a correction the falling oak leaf and the two ripples share a landing point and a contact time. Both celestial bodies follow the shared orbit.

### North Pole

In [North Pole](../crates/clock-scenes/src/north_pole.rs), the pack ice, expedition camp and animals use cached, indexed layers. A small shared texture supplies the aurora, water and snow with their fine detail. The curtain follows a curved strip and is hidden by day. Its reflection uses the same travelling wave. A reusable mesh carries spindrift, and only a correct answer emits a short spray of ice crystals.

The [polar shader](../crates/clock-scenes/src/north_pole.wgsl) clips the swimming narwhal at the waterline. The camp and the bears move into the lower corners when the answer panel opens. The Sun and crescent Moon use the same orbit as Golden Desert. Two meshes form the frosted rim and its twelve snowflakes. The cub looks up on a win and lowers its muzzle towards the tracks on a correction.

### Railway Viaduct

[The railway](../crates/clock-scenes/src/railway.rs) builds the valley, masonry, locomotive and station once. The forest bands meet along shared ridgelines. A single 128×128 tile supplies canopy relief, stone grain and steam texture. The [relief shader](../crates/clock-scenes/src/railway/relief.wgsl) samples each surface in local coordinates. The Sun and crescent Moon share the [same projection](../crates/clock-scenes/src/orbit.rs) as Golden Desert.

The train travels between two points outside the viewport. Its normalized position survives panel motion. Distance along the track drives wheel angles and the connecting rods. Eight reusable puffs follow the smokestack. A correct answer briefly accelerates the train. A correction lowers the signal and slows the train.

### Spaceport

[Spaceport](../crates/clock-scenes/src/spaceport.rs) anchors the launch pad and mission control to opposite edges of the scene viewport. Both move down and scale into the free corners as the panel opens. The orbit projection shared with Golden Desert also drives the halos in the [sky shader](../crates/clock-scenes/src/spaceport/port.wgsl). A single 256×256 two-channel texture supplies cloud cover, surface grain and the eight reusable steam plumes.

On success the service arms withdraw before the rocket accelerates. On a correction the vehicle stays on the pad while the amber lights pulse and the valves vent. The dial uses a segmented steel bezel and two illuminated inserts. The normal difficulty settings still govern the numerals, ticks and learning overlays.

### Japanese Garden

[Japanese Garden](../crates/clock-scenes/src/japanese_garden.rs) frames a bridge and a stone lantern on opposite banks. The cherry and pine trunks follow quadratic splines. The garden caches these meshes and stamps the foliage from a small atlas. [The shader](../crates/clock-scenes/src/japanese_garden/garden.wgsl) shares a weather texture generator with Spaceport. Only the pond mesh evaluates the reflected arch, lamps and moving celestial light. The dial combines a paper face with a lacquer rim and shell inlays.

The golden koi leaps on a correct answer and turns near the surface in a narrow viewport. Droplets and waves start at its landing point. On a correction the white koi dives and a single petal touches the pond. The fish, ripples and foliage reuse their meshes across rounds.

### Cozy Farm

[Cozy Farm](../crates/clock-scenes/src/cozy_farm.rs) caches the mill, barn, fence and pasture on first entry. The orchard and Japanese Garden share [spline trunks and foliage brushes](../crates/clock-scenes/src/botany.rs). The harvest dial uses turned oak with brass wheat inlays. The camera framing reserves a full revolution for the sails. The mare grazes by rotating the neck, head, ear and jaw about separate pivots while the hooves stay planted.

[The field shader](../crates/clock-scenes/src/cozy_farm/farm.wgsl) places the wheel tracks and shadows relative to the buildings. A gust travels across the wheat on a correct answer. The foreground sheaves sway in small groups and the rotor responds with inertia. A correction calms the wind and drops one straw onto the track.

## Configuration and difficulty

The [default configuration](../config/default_config.toml) defines `day_periods`, `diurnal`, `layout`, `game_loop`, `audio`, `adaptive.thresholds` and 20 entries in `adaptive.stages`.

- `layout.answer_panel_width_percent` accepts 20 through 50 in increments of 5. The TOML loader rounds the legacy `answer_panel_width_ratio` to the nearest supported percentage. An explicit percentage takes precedence. Older saves without the field use 40% with the same schema version.
- `GameConfig::validate()` requires two 12-hour periods. With 12 tick marks, minute and second precision must be multiples of five. The hour step must divide the hour cycle. Each minute or second step must divide both its precision and 60, so the player can enter every generated answer.
- By default, three consecutive correct answers or at least 80% accuracy over the last six attempts move the player up a stage. Two consecutive errors or at most 40% accuracy over six attempts move the player down. [DifficultyProgress](../crates/clock-core/src/difficulty.rs) tracks these outcomes per player.

## Procedural audio

The Bevy systems send `AudioCommand` messages through a bounded `crossbeam-channel` to the `cpal` audio callback. If no output device is available, the game runs silently.

The synthesizer shares 64 voices and reuses a quiet voice when the pool fills. Voices use ADSR envelopes, state-variable filters and equal-power stereo panning. The mix includes Schroeder reverb, a stereo ping-pong delay, daylight filtering and a `tanh` soft limiter. Victory and correction cues briefly lower the background music to 18% before it recovers.

[Echoes of the Valley](../crates/clock-audio/src/music/mountains.rs) is a D major waltz. Its eight bars of three beats take 18 seconds at 80 BPM and 20 seconds at night. `SetTwilight` sends the morning weight minus the evening weight so dawn and dusk sound different at the same daylight level. The sequencer adjusts new notes without restarting the score.

[The Mail Express](../crates/clock-audio/src/music/railway.rs) runs for 16 bars in 6/8 at 80 dotted quarters per minute. Piano, accordion and strings pass the melody between them over a 24-second daytime loop. Dawn adds flute, dusk brings out the strings and night adds celesta. Only a correct answer triggers the double steam whistle.

[Transfer Orbit](../crates/clock-audio/src/music/spaceport.rs) uses a 16-bar electronic score in D major. A half-time bass pulse supports a repeating 3+3+2 figure. The 24-second daytime loop adds celesta at dawn, sustained strings at dusk and vibraphone at night. Launch and hold each have a separate musical cue.

[Across the Red Bridge](../crates/clock-audio/src/music/japanese_garden.rs) uses the Japanese yō scale on D (D, E, G, A, B). Its 16 bars of 6/8 at 80 dotted-quarter beats per minute last 24 seconds by day. The shakuhachi introduces a two-bar call. The koto repeats it with a new ending. After the flute reaches its high D, the call returns and the koto brings it home. Morning adds a lower flute, daylight brings out plucked strings, dusk highlights the bowed line and night adds celesta. The victory cue quotes the opening ascent during the koi jump. Two descending plucks and a quiet gong accompany a correction.

[Clover Lane](../crates/clock-audio/src/music/cozy_farm.rs) is a 16-bar guitar tune in G major, in 6/8 at 80 dotted quarter notes per minute. The opening four notes return in bars 5 and 13. The nylon-string guitar carries the tune throughout the day. A muted banjo answers by day and a second guitar takes its place at night. Flute and low strings color dawn and dusk. The victory cue develops the opening motif. A descending guitar phrase accompanies a correction.
