//! Bevy ECS engine framework for the children's analog clock learning game.
//!
//! Provides:
//! - Window configuration with enforced minimum 4:3 aspect ratio ([`viewport`])
//! - 3-camera composition (2D scene, 3D clock overlay, full-window UI) with adjustable symmetric
//!   `Viewport` cropping and constant safe clock sizing
//! - Extensible scene plugin trait & registry ([`scene_plugin`])
//! - Shared animated theatrical transition curtain ([`curtain`])
//! - Procedural 3D analog clock with extruded numerals, teaching hints, and 2D/3D spin ([`clock_face`])
//! - Full 9-step gameplay loop state machine ([`game_loop`])

pub mod base_scene;
pub mod clock_face;
pub mod curtain;
pub mod game_loop;
pub mod numerals;
pub mod resources;
pub mod scene_plugin;
pub mod viewport;

use std::sync::Mutex;

use bevy::prelude::*;
use clock_core::{GameConfig, GameTime, LocalizationManager, SceneId};

use crate::base_scene::{BASE_SKY_SCENE_ID, BaseDiurnalScenePlugin};
use crate::clock_face::ProceduralClockPlugin;
use crate::curtain::CurtainPlugin;
use crate::game_loop::{GameLoopPlugin, GameLoopState};
use crate::resources::{
    ActiveDifficulty, AnswerEvaluatedMessage, AudioCueMessage, GameClockState, GameConfigResource,
    LocalizationResource, SpawnSceneMessage, SubmitAnswerRequest, SwitchSceneRequest,
};
use crate::scene_plugin::{ActiveScene, AppClockSceneExt, SceneRegistryResource};
use crate::viewport::{LayoutState, ViewportLayoutPlugin};

/// Master Bevy plugin wiring core resources, messages, cameras, curtain, procedural clock,
/// and the 9-step game loop.
pub struct ClockEnginePlugin {
    pub config: GameConfig,
    localization: Mutex<Option<LocalizationManager>>,
    pub initial_scene: SceneId,
    pub initial_stage_index: usize,
    pub rng_seed: Option<u64>,
    pub register_base_scene: bool,
}

impl ClockEnginePlugin {
    pub fn new(config: GameConfig, localization: LocalizationManager) -> Self {
        Self {
            config,
            localization: Mutex::new(Some(localization)),
            initial_scene: SceneId::new(BASE_SKY_SCENE_ID),
            initial_stage_index: 0,
            rng_seed: None,
            register_base_scene: true,
        }
    }

    pub fn with_initial_scene(mut self, scene_id: SceneId) -> Self {
        self.initial_scene = scene_id;
        self
    }

    pub fn with_initial_stage(mut self, stage_index: usize) -> Self {
        self.initial_stage_index = stage_index;
        self
    }

    pub fn with_seed(mut self, seed: u64) -> Self {
        self.rng_seed = Some(seed);
        self
    }

    pub fn without_base_scene(mut self) -> Self {
        self.register_base_scene = false;
        self
    }
}

impl Plugin for ClockEnginePlugin {
    fn build(&self, app: &mut App) {
        let initial_time = GameTime::new(10, 10, 0).expect("10:10:00 is valid");
        let clock_state = GameClockState::from_time(initial_time, &self.config);
        let active_difficulty =
            ActiveDifficulty::from_config(&self.config, self.initial_stage_index);
        let layout_state = LayoutState::initial(&self.config.layout);
        let loop_state = GameLoopState::new(&self.config, self.rng_seed);

        let localization = self
            .localization
            .lock()
            .expect("localization lock poisoned")
            .take()
            .expect("ClockEnginePlugin::build called more than once");

        app.insert_resource(GameConfigResource(self.config.clone()))
            .insert_resource(LocalizationResource(localization))
            .insert_resource(clock_state)
            .insert_resource(active_difficulty)
            .insert_resource(layout_state)
            .insert_resource(loop_state)
            .insert_resource(ActiveScene::new(self.initial_scene.clone()))
            .init_resource::<SceneRegistryResource>()
            .add_message::<SwitchSceneRequest>()
            .add_message::<SubmitAnswerRequest>()
            .add_message::<AnswerEvaluatedMessage>()
            .add_message::<AudioCueMessage>()
            .add_message::<SpawnSceneMessage>()
            .add_plugins((
                ViewportLayoutPlugin,
                CurtainPlugin,
                ProceduralClockPlugin,
                GameLoopPlugin,
            ));

        if self.register_base_scene {
            app.register_clock_scene(BaseDiurnalScenePlugin);
        }
    }
}
