//! Independent Bevy UI plugin crate for the children's analog clock learning game.
//!
//! Provides:
//! - Procedural anti-aliased RGBA icons for Sun, Moon, and child animal avatars ([`icons`])
//! - Pure cyclic 3D volumetric digital roller kinematics ([`roller_model`])
//! - Adjustable right-hand Answer Panel with 2/3 volumetric rollers, `+`/`−` buttons, scroll wheel,
//!   cursor drag-and-snap, stylized 12h Day/Night switch, and 24h input ([`answer_panel`])
//! - Top HUD bar and full Profiles / Statistics / Language / Scene selection modals ([`hud`], [`modals`])

pub mod answer_panel;
pub mod fonts;
mod hints;
pub mod hud;
pub mod icons;
pub mod modals;
pub mod panel_metrics;
pub mod roller_model;
pub mod style;
#[cfg(target_arch = "wasm32")]
pub mod web_bridge;

use bevy::prelude::*;

use crate::answer_panel::AnswerPanelUiPlugin;
use crate::fonts::{LoadedUiFonts, register_embedded_ui_fonts};
use crate::hud::HudPlugin;
use crate::icons::create_ui_icons;
use crate::modals::ModalScreensPlugin;

/// Master UI plugin wiring procedural icons, embedded fonts, volumetric answer panel, HUD, and management modals.
pub struct ClockUiPlugin;

impl Plugin for ClockUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LoadedUiFonts>()
            .add_systems(Startup, (init_ui_icons, register_embedded_ui_fonts))
            .add_plugins((
                AnswerPanelUiPlugin,
                HudPlugin,
                hints::HintsPlugin,
                ModalScreensPlugin,
            ));

        #[cfg(target_arch = "wasm32")]
        app.add_systems(Update, crate::fonts::sync_web_cjk_fonts);
    }
}

fn init_ui_icons(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let icons = create_ui_icons(&mut images);
    commands.insert_resource(icons);
}
