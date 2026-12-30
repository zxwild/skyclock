use crate::{
    aquarium::AQUARIUM_SCENE_ID, beach::BEACH_SCENE_ID, castle::CASTLE_SCENE_ID,
    cozy_farm::COZY_FARM_SCENE_ID, desert::DESERT_SCENE_ID, fairy_forest::FAIRY_FOREST_SCENE_ID,
    japanese_garden::JAPANESE_GARDEN_SCENE_ID, maya_jungle::MAYA_JUNGLE_SCENE_ID,
    mountains::MOUNTAINS_SCENE_ID, north_pole::NORTH_POLE_SCENE_ID, railway::RAILWAY_SCENE_ID,
    sky_harbor::SKY_HARBOR_SCENE_ID, spaceport::SPACEPORT_SCENE_ID,
};
use bevy::{anti_alias::fxaa::Fxaa, prelude::*};
use clock_engine::{
    resources::SpawnSceneMessage,
    scene_plugin::ActiveScene,
    viewport::{Clock3dCamera, Scene2dCamera, UiOverlayCamera},
};

pub(crate) struct SamplingPlugin;
impl Plugin for SamplingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            update_sampling.run_if(on_message::<SpawnSceneMessage>),
        );
    }
}
pub(crate) fn install(app: &mut App) {
    if !app.is_plugin_added::<SamplingPlugin>() {
        app.add_plugins(SamplingPlugin);
    }
}
#[derive(Component)]
struct SavedSampling {
    previous: Msaa,
    added_fxaa: bool,
}

type GameCamera = Or<(
    With<Scene2dCamera>,
    With<Clock3dCamera>,
    With<UiOverlayCamera>,
)>;

type CameraSampling<'a> = (
    Entity,
    &'a mut Msaa,
    Has<Clock3dCamera>,
    Has<Fxaa>,
    Option<&'a SavedSampling>,
);

/// The three game cameras share the target and must agree on the sample count.
/// Filter the composed scenery and dial once, before drawing the sharp UI.
/// Restore the original settings under the curtain when leaving the detailed scenes.
fn update_sampling(
    mut commands: Commands,
    active: Res<ActiveScene>,
    mut cameras: Query<CameraSampling, GameCamera>,
) {
    let filtered = matches!(
        active.current.as_str(),
        BEACH_SCENE_ID
            | SKY_HARBOR_SCENE_ID
            | AQUARIUM_SCENE_ID
            | CASTLE_SCENE_ID
            | MAYA_JUNGLE_SCENE_ID
            | MOUNTAINS_SCENE_ID
            | DESERT_SCENE_ID
            | NORTH_POLE_SCENE_ID
            | RAILWAY_SCENE_ID
            | SPACEPORT_SCENE_ID
            | COZY_FARM_SCENE_ID
            | JAPANESE_GARDEN_SCENE_ID
            | FAIRY_FOREST_SCENE_ID
    );
    for (entity, mut msaa, dial, fxaa, saved) in &mut cameras {
        if filtered && saved.is_none() {
            let added_fxaa = dial && !fxaa;
            commands.entity(entity).insert(SavedSampling {
                previous: *msaa,
                added_fxaa,
            });
            *msaa = Msaa::Off;
            if added_fxaa {
                commands.entity(entity).insert(Fxaa::default());
            }
        } else if !filtered && let Some(saved) = saved {
            *msaa = saved.previous;
            commands.entity(entity).remove::<SavedSampling>();
            if saved.added_fxaa {
                commands.entity(entity).remove::<Fxaa>();
            }
        }
    }
}
