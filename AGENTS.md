# SkyClock project guidelines

Apply these rules across the repository. The latest explicit user request takes priority. Preserve the following review decisions when updating older code.

## Corrections to preserve

| Area | Expected behavior |
| --- | --- |
| Hints | Use translucent bubbles tinted by the world and time of day. Avoid grey discs. Before reveal show `?` with a faint inner shimmer and no moving rim lights. On tap, add sparks, enlarge the bubble slightly and keep the exact value glowing for the round. Only revealed bubbles may have orbiting lights. |
| Settings | **General** groups Language, Profiles and Progress. **Interface** groups World, Hints, Roller Buttons, Clock Size and Answer Panel Width. On the web, **Graphics** contains Resolution. Keep all tabs reachable. Scroll each tab independently with the wheel, drag or touch. |
| Golden Desert | Dunes dominate. Limit water to a small oasis by the settlement. Match Alpine Mountains in detail. Favor natural proportions, wind-shaped sand, weathered rock, directional shadows and atmospheric depth. Avoid cartoon exaggeration. |
| Moon | Whenever visible, the moon must read as a crescent in **every world**, even at small sizes. |
| 12-hour mode | Clear both period choices **every question**. Keep Answer light grey until the child chooses. An early tap only prompts for a choice, with no submission or penalty. In 24-hour mode omit the selector and allow immediate submission. |
| Reminder | On an early tap, show one soft iridescent halo around **both** options. Keep the colored edge and a faint background tint (currently 14% peak shadow opacity). Preserve contrast and input. Fade out and clear on selection. Never suggest the correct option. |

## Workflow

- Before a world redesign or major feature, present a short plan and wait for approval. Cover the clock, shaders, composition and music for a world. Work on one world at a time. Separate graphics and audio for complex worlds. Leave music untouched on graphics-only tasks.
- Read relevant code and tests first. Keep changes focused. Give concise, evidence-based reports in the user's language and identify unverified claims.

## Language and documentation

- Write comments, README and `docs/` in English. Default and fall back to `en`. Preserve saved preferences. Update [all locales](docs/LOCALIZATION.md) together (en, ru, es, de, fr, zh-CN, ja).
- Keep the README brief. List worlds and maintain platform build instructions. Retain five screenshots up to 600 px wide showing Alpine Mountains, Sky Harbor and Golden Desert at different times of day.

## Answer panel

- Persist width (20–50%, step 5%, default 40%) and clock scale (50–120%, default 100%) globally. Support legacy ratios and saves. Apply saved values immediately at startup.
- Animate width changes, viewports and clock scale together over ~0.25 s. Keep clock size and content layout stable during panel entry. Compute `AnswerPanelMetrics` from logical window size, target width and unchanged global `UiScale`. Update layout only when metrics change.
- Keep roller columns equal and scale drag sensitivity with drum geometry. Reduce padding and gaps first. Use localized abbreviations, icon-only Settings and stacked controls when needed. Prevent overlap and clipping, including feedback and HUD.
- Before scaling, keep +/− at least 48×40 and Settings 40×40. Minimum heights are 110 for drums, 44 for period buttons and 52 for Answer. Minimum font sizes are 24 for digits and 13 for other labels.
- Hints default to off. For each visible hand missing its numeral, place a bubble just beyond the rim along the hand's direction. Keep up to three clear of each other and the HUD. Reveal the corresponding hour, minute or second.

## Worlds and performance

- Reuse [scene patterns](docs/ADDING_SCENES.md) from Mayan Jungle and Alpine Mountains. Give each world distinct scenery, colors and lighting. Keep scenes welcoming for children. Preserve complete silhouettes, natural placement and separation. Place aquatic animals in open water and add foam where they break the surface.
- Use the real world as the visual reference for every scene. Keep proportions, perspective, anatomy, movement and materials believable across the foreground, middle distance and background. Build depth with directional light, contact shadows, reflections and atmospheric perspective. Avoid cartoon exaggeration, visible grain, artificial noise, canvas texture, brush strokes and paint-like filters. Check the result at native resolution.
- Favor flanks (`|x| ≈ 310–620`), upper sky (`y > 200`) and horizon (`y < −210`). Check full width and answering viewports (50–80%, default 60%) across clock scales.
- In every world, the Sun and crescent Moon move clockwise around the dial, always 180° apart, completing one orbit per 24 in-game hours. As in [Alpine Mountains](crates/clock-scenes/src/mountains.rs), use `GameClockState::diurnal` to project their circular path onto an ellipse. The Sun rises on the left at 06:00, reaches its highest point above the dial at noon and sets on the right at 18:00. The Moon follows the same arc 12 hours later. Fade both smoothly at the horizon.
- Respect real-world depth. Buildings, trees, terrain and other objects may partially or fully hide the Sun or Moon as they pass behind them. Keep the orbit continuous through occlusion. Never move a light around an obstacle or draw its disc through opaque scenery.
- Use `DesertMoonMaterial` for shader crescents. Preserve the crescent silhouette in SVG scenes. Synchronize sky, lights and reflections with game time. Use `night_face_backlight` and avoid static `emissive` on base clock materials.
- Preserve frame rate. Reuse meshes and materials. Avoid per-frame rebuilds and allocations. Measure performance before claiming hardware support.

## Architecture and rendering

- Keep [shared logic](docs/ARCHITECTURE.md) in `clock-core`, `clock-engine`, `clock-ui`, `clock-scenes` and DSP in `clock-audio`. Isolate storage, audio backends and window startup. Preserve macOS, Windows and Linux support and portability to Android and single-threaded WASM.
- Gate `std::fs`, `directories`, `std::time::SystemTime`, `system_font_discovery` and `cpal` behind `#[cfg]` or traits. Support touch via Bevy Picking. Keep 2D shaders compatible with WebGL2/WebGPU without compute or storage buffers.
- For Bevy 0.20 and Metal, declare `VertexOutput` explicitly in custom `Material2d` shaders. Never use `#import` there or `pow` in WGSL. Require `lo < hi` in `smoothstep(lo, hi, x)`. Invert with `1.0 - smoothstep(lo, hi, x)`.
- Use top-down procedural UVs (`v = 0` at top, `1` at bottom). Correct spark and texture grids for mesh aspect ratio. Use `fract` and `length` for circular masks.

## Audio

- Keep the second hand silent at every difficulty. Never play a repeating tick while waiting for an answer. Preserve the single click when the hands stop, spin sounds and roller feedback.
- Exclude white noise from wind and tonal instruments. Keep the high-frequency noise test below 0.002.
- For redesigned music, use 15–30 s loops (typically 24 s, 16 bars, `A / A' / B / C`), all six core `LoopVoiceRole` parts and ≥280 notes. Avoid semitone clashes in chords. Give each world distinct success and error cues. Preserve approved forms such as the Alpine eight-bar waltz.

## Verification

Add regression tests for affected shaders, scenes, UI metrics, behavior and audio loops. Run these checks before reporting completion. Resolve failures and warnings.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
```

For UI changes test all seven widths at 800×600 through 3440×1440, HiDPI, 12/24-hour modes, seconds on/off and long German or French labels. Inspect 20% and 50% at both extreme resolutions. Check touch targets, scrolling, clock and HUD clearance. Report visual checks separately from automated tests.
