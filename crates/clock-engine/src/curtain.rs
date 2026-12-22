use bevy::prelude::*;

/// Live state of the shared animated transition curtain covering 100% of the window.
#[derive(Resource, Debug, Clone, Copy)]
pub struct CurtainState {
    /// `0.0` = completely raised above the top edge; `1.0` = fully lowered covering the screen.
    pub coverage: f32,
}

impl Default for CurtainState {
    fn default() -> Self {
        Self { coverage: 1.0 }
    }
}

/// Root UI node for the theatrical transition curtain.
#[derive(Component, Debug)]
pub struct CurtainOverlayRoot;

/// Plugin spawning and animating the shared scene-transition curtain.
pub struct CurtainPlugin;

impl Plugin for CurtainPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CurtainState>()
            .add_systems(Startup, spawn_curtain_overlay)
            .add_systems(Update, sync_curtain_visuals);
    }
}

fn spawn_curtain_overlay(mut commands: Commands) {
    const PLEAT_COUNT: usize = 12;

    commands
        .spawn((
            Name::new("CurtainOverlayRoot"),
            CurtainOverlayRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(0.0),
                top: Val::Percent(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::FlexEnd,
                ..default()
            },
            BackgroundColor(Color::srgb(0.46, 0.08, 0.14)),
            GlobalZIndex(1000),
            Visibility::Visible,
        ))
        .with_children(|parent| {
            // Vertical pleated theatrical drapery panels.
            parent
                .spawn((
                    Name::new("CurtainPleats"),
                    Node {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0,
                        flex_direction: FlexDirection::Row,
                        ..default()
                    },
                ))
                .with_children(|row| {
                    for i in 0..PLEAT_COUNT {
                        let color = if i % 2 == 0 {
                            Color::srgb(0.56, 0.10, 0.17)
                        } else {
                            Color::srgb(0.40, 0.06, 0.12)
                        };
                        row.spawn((
                            Node {
                                flex_grow: 1.0,
                                height: Val::Percent(100.0),
                                border: UiRect::right(Val::Px(2.0)),
                                ..default()
                            },
                            BackgroundColor(color),
                            BorderColor::all(Color::srgba(0.18, 0.02, 0.05, 0.55)),
                        ));
                    }
                });

            // Ornate golden velvet trim along the bottom edge of the curtain.
            parent.spawn((
                Name::new("CurtainGoldTrim"),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(22.0),
                    border: UiRect::vertical(Val::Px(3.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.88, 0.69, 0.24)),
                BorderColor::all(Color::srgb(0.64, 0.45, 0.12)),
            ));
        });
}

fn sync_curtain_visuals(
    curtain: Res<CurtainState>,
    mut query: Query<(&mut Node, &mut Visibility), With<CurtainOverlayRoot>>,
) {
    let Ok((mut node, mut visibility)) = query.single_mut() else {
        return;
    };

    let c = curtain.coverage.clamp(0.0, 1.0);
    // At coverage = 0.0 -> top = -102% (hidden above screen); at coverage = 1.0 -> top = 0%.
    node.top = Val::Percent((c - 1.0) * 102.0);
    *visibility = if c <= 0.002 {
        Visibility::Hidden
    } else {
        Visibility::Visible
    };
}

/// Smooth ease-out with subtle theatrical settle for lowering the curtain (`0 -> 1`).
pub fn ease_curtain_close(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0);
    if u < 0.85 {
        let k = u / 0.85;
        1.0 - (1.0 - k) * (1.0 - k)
    } else {
        // Gentle damped settle at the bottom hem.
        let k = (u - 0.85) / 0.15;
        1.0 - 0.015 * (k * std::f32::consts::PI).sin()
    }
}

/// Smooth cubic ease-in-out for raising the curtain (`1 -> 0`).
pub fn ease_curtain_open(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0);
    let smooth = u * u * (3.0 - 2.0 * u);
    1.0 - smooth
}
