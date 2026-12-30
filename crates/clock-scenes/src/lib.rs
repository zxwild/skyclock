//! Themed scene plugins, WGSL diurnal sky shader, SVG/procedural 2D geometry, and particle system.
//!
//! All 13 worlds implement [`clock_engine::scene_plugin::ClockScenePlugin`] independently
//! without modifying `clock-core` or `clock-engine`.

pub mod aquarium;
pub mod aquarium_shaders;
mod art;
pub mod beach;
mod botany;
pub mod castle;
pub mod castle_shaders;
pub mod cozy_farm;
pub mod desert;
pub mod desert_shaders;
pub mod fairy_forest;
pub mod forest_shaders;
pub mod japanese_garden;
pub mod maya_jungle;
pub mod maya_shaders;
pub mod mountains;
pub mod north_pole;
pub mod north_pole_shaders;
mod ocean;
mod orbit;
pub mod particles;
pub mod railway;
mod sampling;
pub mod sky_harbor;
pub mod sky_harbor_shaders;
pub mod sky_shader;
pub mod spaceport;
pub mod svg_geometry;
mod weather;

use bevy::prelude::*;

use crate::aquarium_shaders::AquariumShadersPlugin;
use crate::castle_shaders::CastleShadersPlugin;
use crate::desert_shaders::DesertShadersPlugin;
use crate::forest_shaders::ForestShadersPlugin;
use crate::maya_shaders::MayaShadersPlugin;
use crate::north_pole_shaders::NorthPoleShadersPlugin;
use crate::particles::SceneParticlesPlugin;
use crate::sky_harbor_shaders::SkyHarborShadersPlugin;
use crate::sky_shader::DiurnalSkyShaderPlugin;

/// All 13 built-in world scene IDs registered by default in the game.
pub const ALL_SCENE_IDS: &[&str] = &[
    desert::DESERT_SCENE_ID,
    castle::CASTLE_SCENE_ID,
    maya_jungle::MAYA_JUNGLE_SCENE_ID,
    aquarium::AQUARIUM_SCENE_ID,
    beach::BEACH_SCENE_ID,
    mountains::MOUNTAINS_SCENE_ID,
    north_pole::NORTH_POLE_SCENE_ID,
    railway::RAILWAY_SCENE_ID,
    sky_harbor::SKY_HARBOR_SCENE_ID,
    japanese_garden::JAPANESE_GARDEN_SCENE_ID,
    fairy_forest::FAIRY_FOREST_SCENE_ID,
    cozy_farm::COZY_FARM_SCENE_ID,
    spaceport::SPACEPORT_SCENE_ID,
];

/// Shared rendering infrastructure plugin used by all themed scene plugins
/// (embedded WGSL diurnal sky, desert, woodland, aquarium, castle, sky-harbor & north-pole materials + 2D particles).
pub struct ClockScenesCommonPlugin;

impl Plugin for ClockScenesCommonPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            DiurnalSkyShaderPlugin,
            DesertShadersPlugin,
            ForestShadersPlugin,
            MayaShadersPlugin,
            mountains::AlpineShaders,
            beach::BeachShaders,
            railway::RailwayShaders,
            spaceport::SpaceportShaders,
            japanese_garden::GardenShaders,
            cozy_farm::FarmShaders,
            AquariumShadersPlugin,
            CastleShadersPlugin,
            SkyHarborShadersPlugin,
            NorthPoleShadersPlugin,
            SceneParticlesPlugin,
        ));
    }
}
