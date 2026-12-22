use bevy::app::AppExit;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::{ClearColorConfig, Projection, ScalingMode, Viewport};
use bevy::prelude::*;
use bevy::window::{
    MonitorSelection, PrimaryWindow, WindowCloseRequested, WindowPosition, WindowResizeConstraints,
    WindowResolution,
};
use clock_core::{FrameLayout, LayoutConfig, SavedWindowSize};

use crate::clock_face::ClockRigRoot;
use crate::resources::{GameConfigResource, ProfileManagerResource};

/// Reference vertical world height shared by both the 2D scene camera and 3D clock camera.
pub const WORLD_HEIGHT: f32 = 720.0;

/// Base outer diameter of the procedural 3D clock in world units at `scale = 1.0`.
pub const BASE_CLOCK_DIAMETER: f32 = 560.0;

/// Render layers cleanly separating 2D world, 3D clock overlay, and full-window UI.
pub const SCENE_2D_LAYER: usize = 0;
pub const CLOCK_3D_LAYER: usize = 1;
pub const UI_OVERLAY_LAYER: usize = 2;

/// Vertical field of view for the 3D clock overlay camera.
const CLOCK_3D_FOV_DEG: f32 = 34.0;

/// Marker for the primary 2D scene camera (sky, sun/moon, decorations, 2D particles).
#[derive(Component, Debug)]
pub struct Scene2dCamera;

/// Marker for the transparent 3D overlay camera rendering the procedural 3D clock & 3D spin.
#[derive(Component, Debug)]
pub struct Clock3dCamera;

/// Marker for the full-window UI overlay camera rendering the 40% panel, HUD, and curtain.
#[derive(Component, Debug)]
pub struct UiOverlayCamera;

/// Live viewport & panel-reveal state driving camera `Viewport` cropping and clock sizing.
#[derive(Resource, Debug, Clone)]
pub struct LayoutState {
    /// Animated panel reveal fraction in `[0.0, 1.0]` (`0.0` = closed, `1.0` = 40% panel open).
    pub panel_reveal: f32,
    /// Latest computed logical [`FrameLayout`].
    pub frame: FrameLayout,
    /// Uniform world scale applied to [`ClockRigRoot`] so the clock fits the 60% viewport cleanly.
    pub clock_world_scale: f32,
}

impl LayoutState {
    pub fn initial(config: &LayoutConfig) -> Self {
        let initial_w = 1280.0;
        let initial_h = 720.0;
        let frame = FrameLayout::compute(initial_w, initial_h, 0.0, config);
        let clock_world_scale = compute_clock_world_scale(initial_w, initial_h, config);
        Self {
            panel_reveal: 0.0,
            frame,
            clock_world_scale,
        }
    }
}

/// Computes the baseline (100%) world-space uniform scale for the procedural clock based on the
/// smallest side of the 60% scene area. During spinning (`panel_reveal == 0.0`) the clock uses
/// this exact 100% scale; as the answer panel slides in it interpolates smoothly to
/// `config.answer_clock_scale_ratio()` (`50%..=120%`).
pub fn compute_clock_world_scale(window_w: f32, window_h: f32, config: &LayoutConfig) -> f32 {
    let w = window_w.max(1.0);
    let h = window_h.max(1.0);
    let aspect = w / h;
    let final_scene_ratio = 1.0 - config.answer_panel_width_ratio.clamp(0.1, 0.5);
    let final_scene_world_w = WORLD_HEIGHT * aspect * final_scene_ratio;
    let limiting_world_side = final_scene_world_w.min(WORLD_HEIGHT);
    let max_world_diameter = limiting_world_side * config.clock_diameter_margin_ratio;
    (max_world_diameter / BASE_CLOCK_DIAMETER).max(0.2)
}

/// Computes the effective clock world scale at a given `panel_reveal` (`0.0` = spinning / full
/// screen at 100% baseline scale, `1.0` = answer mode at `config.answer_clock_scale_percent`%).
pub fn compute_effective_clock_scale(
    base_scale: f32,
    panel_reveal: f32,
    config: &LayoutConfig,
) -> f32 {
    let reveal = panel_reveal.clamp(0.0, 1.0);
    let target_ratio = config.answer_clock_scale_ratio();
    let multiplier = 1.0 + (target_ratio - 1.0) * reveal;
    (base_scale * multiplier).max(0.1)
}

/// Builds the primary [`Window`] configuration with optimal 16:9 size and 4:3 minimum constraints.
pub fn primary_window_config(title: impl Into<String>, config: &LayoutConfig) -> Window {
    primary_window_config_with_saved_size(title, config, None)
}

/// Builds the primary [`Window`] configuration, restoring a previously saved logical size if
/// available (clamped safely to `config.min_window_width/height` and the 4:3 minimum aspect ratio).
pub fn primary_window_config_with_saved_size(
    title: impl Into<String>,
    config: &LayoutConfig,
    saved_size: Option<SavedWindowSize>,
) -> Window {
    let (init_w, init_h) = if let Some(saved) = saved_size {
        let raw_w = (saved.width as f32).clamp(config.min_window_width, 8192.0);
        let raw_h = (saved.height as f32).clamp(config.min_window_height, 8192.0);
        let (cw, ch) = FrameLayout::clamp_window_to_min_aspect(raw_w, raw_h, config);
        (cw.round() as u32, ch.round() as u32)
    } else {
        let opt_h = 720_u32;
        let opt_w = (opt_h as f32 * config.optimal_aspect_ratio).round() as u32;
        (opt_w, opt_h)
    };

    Window {
        title: title.into(),
        resolution: WindowResolution::new(init_w, init_h),
        position: WindowPosition::Centered(MonitorSelection::Primary),
        resize_constraints: WindowResizeConstraints {
            min_width: config.min_window_width,
            min_height: config.min_window_height,
            max_width: f32::INFINITY,
            max_height: f32::INFINITY,
        },
        resizable: true,
        ..default()
    }
}

/// Tracks debounced logical window-size updates so resizing is auto-saved smoothly without disk churn.
#[derive(Resource, Debug, Default)]
struct WindowSizePersistenceState {
    initialized: bool,
    last_saved: Option<SavedWindowSize>,
    pending: Option<SavedWindowSize>,
    debounce_secs: f32,
}

/// Plugin managing the 3-camera composition, 4:3 minimum aspect enforcement, 60%/40% viewport split,
/// and automatic persistence of the user's window size across launches.
pub struct ViewportLayoutPlugin;

impl Plugin for ViewportLayoutPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<WindowCloseRequested>()
            .init_resource::<WindowSizePersistenceState>()
            .add_systems(Startup, spawn_cameras)
            .add_systems(
                Update,
                (
                    enforce_min_aspect_ratio,
                    sync_viewports_and_clock_scale,
                    persist_window_size_on_resize,
                )
                    .chain(),
            );
    }
}

fn spawn_cameras(mut commands: Commands) {
    // 1. 2D Scene Camera (order 0): FixedVertical(720) preserves exact world vertical scale while
    // narrowing Viewport.physical_size.x from 100% to 60%, cropping left and right symmetrically.
    commands.spawn((
        Name::new("Scene2dCamera"),
        Scene2dCamera,
        Camera2d,
        Camera {
            order: 0,
            ..default()
        },
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: WORLD_HEIGHT,
            },
            ..OrthographicProjection::default_2d()
        }),
        RenderLayers::layer(SCENE_2D_LAYER),
    ));

    // 2. 3D Clock Overlay Camera (order 1): transparent clear, identical Viewport to Scene2dCamera.
    // Positioned so vertical world span at z=0 is exactly WORLD_HEIGHT (720.0).
    let fov_rad = CLOCK_3D_FOV_DEG.to_radians();
    let cam_z = (WORLD_HEIGHT * 0.5) / (fov_rad * 0.5).tan();

    commands.spawn((
        Name::new("Clock3dCamera"),
        Clock3dCamera,
        Camera3d::default(),
        bevy::render::view::Tonemapping::None,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        Projection::Perspective(PerspectiveProjection {
            fov: fov_rad,
            near: 10.0,
            far: 4000.0,
            ..default()
        }),
        Transform::from_xyz(0.0, 0.0, cam_z).looking_at(Vec3::ZERO, Vec3::Y),
        RenderLayers::layer(CLOCK_3D_LAYER),
    ));

    // 3. Full-Window UI Overlay Camera (order 2): never cropped so 40% panel and curtain span 100%.
    commands.spawn((
        Name::new("UiOverlayCamera"),
        UiOverlayCamera,
        Camera2d,
        IsDefaultUiCamera,
        Camera {
            order: 2,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        RenderLayers::layer(UI_OVERLAY_LAYER),
    ));
}

/// Enforces the minimum 4:3 aspect ratio dynamically if the user drags the window narrower.
pub fn enforce_min_aspect_ratio(
    config: Res<GameConfigResource>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    let Ok(mut window) = windows.single_mut() else {
        return;
    };
    let w = window.resolution.width();
    let h = window.resolution.height();
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let min_aspect = config.0.layout.min_aspect_ratio;
    if w / h + 1e-3 < min_aspect {
        let (clamped_w, clamped_h) =
            FrameLayout::clamp_window_to_min_aspect(w, h, &config.0.layout);
        window.resolution.set(clamped_w, clamped_h);
    }
}

/// Computes a smooth, child-friendly `UiScale` so controls stay spacious and unclipped
/// across every supported resolution from 4:3 (`800×600`) through 21:9 (`3440×1440`).
pub fn compute_responsive_ui_scale(window_w: f32, window_h: f32) -> f32 {
    let w = window_w.max(1.0);
    let h = window_h.max(1.0);
    (h / 720.0).min(w / 1060.0).clamp(0.76, 1.45)
}

type SceneCameraFilter = Or<(With<Scene2dCamera>, With<Clock3dCamera>)>;

/// Synchronizes both scene camera `Viewport` rectangles (100% -> 60% width),
/// safe constant clock world scale, and responsive `UiScale`.
pub fn sync_viewports_and_clock_scale(
    config: Res<GameConfigResource>,
    mut layout: ResMut<LayoutState>,
    mut ui_scale: Option<ResMut<UiScale>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut scene_cameras: Query<&mut Camera, SceneCameraFilter>,
    mut clock_rig: Query<&mut Transform, With<ClockRigRoot>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };

    let logical_w = window.resolution.width().max(1.0);
    let logical_h = window.resolution.height().max(1.0);
    let phys_size = window.resolution.physical_size();
    if phys_size.x == 0 || phys_size.y == 0 {
        return;
    }

    let frame = FrameLayout::compute(logical_w, logical_h, layout.panel_reveal, &config.0.layout);
    let base_clock_scale = compute_clock_world_scale(logical_w, logical_h, &config.0.layout);
    let clock_scale =
        compute_effective_clock_scale(base_clock_scale, layout.panel_reveal, &config.0.layout);
    layout.frame = frame;
    layout.clock_world_scale = clock_scale;

    if let Some(ref mut scale) = ui_scale {
        let target = compute_responsive_ui_scale(logical_w, logical_h);
        if (scale.0 - target).abs() > 1e-3 {
            scale.0 = target;
        }
    }

    // Physical viewport width scales smoothly from 100% (reveal=0) to 60% (reveal=1).
    let scene_width_ratio = (frame.scene_viewport.width / frame.window_width).clamp(0.1, 1.0);
    let scene_phys_w = ((phys_size.x as f32) * scene_width_ratio)
        .round()
        .clamp(1.0, phys_size.x as f32) as u32;

    let viewport = Viewport {
        physical_position: UVec2::ZERO,
        physical_size: UVec2::new(scene_phys_w, phys_size.y),
        depth: 0.0..1.0,
    };

    for mut camera in &mut scene_cameras {
        camera.viewport = Some(viewport.clone());
    }

    for mut transform in &mut clock_rig {
        transform.scale = Vec3::splat(clock_scale);
    }
}

/// Auto-saves the user's logical desktop window size when resized (debounced to avoid disk churn
/// during live drag-resize, and flushed immediately on window close or app exit).
fn persist_window_size_on_resize(
    time: Res<Time>,
    config: Res<GameConfigResource>,
    mut state: ResMut<WindowSizePersistenceState>,
    mut profile_mgr: Option<ResMut<ProfileManagerResource>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut close_events: MessageReader<WindowCloseRequested>,
    mut exit_events: MessageReader<AppExit>,
) {
    let Some(ref mut pm) = profile_mgr else {
        return;
    };
    let Ok(window) = windows.single() else {
        return;
    };

    let logical_w = window.resolution.width();
    let logical_h = window.resolution.height();
    let min_w = config.0.layout.min_window_width;
    let min_h = config.0.layout.min_window_height;

    let valid_current = if logical_w >= min_w - 1.0
        && logical_h >= min_h - 1.0
        && logical_w <= 8192.0
        && logical_h <= 8192.0
    {
        Some(SavedWindowSize {
            width: logical_w.round() as u32,
            height: logical_h.round() as u32,
        })
    } else {
        None
    };

    if !state.initialized {
        state.initialized = true;
        state.last_saved = pm.0.saved_window_size().or(valid_current);
        return;
    }

    if let Some(cur) = valid_current
        && state.last_saved != Some(cur)
        && state.pending != Some(cur)
    {
        state.pending = Some(cur);
        state.debounce_secs = 0.35;
    }

    let closing = !close_events.is_empty() || !exit_events.is_empty();
    close_events.clear();
    exit_events.clear();

    if let Some(pending) = state.pending {
        if closing {
            state.debounce_secs = 0.0;
        } else {
            state.debounce_secs = (state.debounce_secs - time.delta_secs()).max(0.0);
        }

        if state.debounce_secs <= 0.0 {
            if let Ok(saved) = pm.0.set_saved_window_size(pending.width, pending.height) {
                state.last_saved = Some(saved);
            }
            state.pending = None;
        }
    }
}

