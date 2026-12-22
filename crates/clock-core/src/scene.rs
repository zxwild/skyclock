use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, CoreResult};

/// Stable unique identifier for a game scene (e.g. `"desert"`, `"castle"`, `"jungle"`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SceneId(pub String);

impl SceneId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Pure rendering-agnostic metadata describing a registered scene plugin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneMetadata {
    pub id: SceneId,
    /// Fluent i18n key for the localized scene title.
    pub title_i18n_key: String,
    /// Fluent i18n key for the localized scene subtitle/description.
    pub description_i18n_key: String,
    /// Identifier of the procedural music profile associated with this scene.
    pub music_profile_id: String,
    /// Thematic accent color in linear RGB `[0..1]` for UI badges and scene cards.
    pub accent_rgb: [f32; 3],
}

/// Extension trait implemented by every scene module so new scenes can be registered
/// without modifying `clock-core`.
pub trait SceneDescriptor: Send + Sync {
    fn metadata(&self) -> SceneMetadata;
}

/// Registry holding all scenes plugged into the application.
#[derive(Debug, Default)]
pub struct SceneRegistry {
    order: Vec<SceneId>,
    scenes: BTreeMap<SceneId, SceneMetadata>,
}

impl SceneRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<D: SceneDescriptor>(&mut self, descriptor: &D) -> CoreResult<()> {
        self.register_metadata(descriptor.metadata())
    }

    pub fn register_metadata(&mut self, metadata: SceneMetadata) -> CoreResult<()> {
        if self.scenes.contains_key(&metadata.id) {
            return Err(CoreError::DuplicateScene(metadata.id.0));
        }
        let id = metadata.id.clone();
        self.order.push(id.clone());
        self.scenes.insert(id, metadata);
        Ok(())
    }

    pub fn get(&self, id: &SceneId) -> Option<&SceneMetadata> {
        self.scenes.get(id)
    }

    pub fn contains(&self, id: &SceneId) -> bool {
        self.scenes.contains_key(id)
    }

    pub fn len(&self) -> usize {
        self.scenes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.scenes.is_empty()
    }

    /// Returns registered scenes in deterministic registration order.
    pub fn iter(&self) -> impl Iterator<Item = &SceneMetadata> {
        self.order.iter().filter_map(|id| self.scenes.get(id))
    }
}

/// Pure 9-step game loop state machine shared between `clock-core` and Bevy runtime crates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameLoopPhase {
    /// Step 1a: Shared animated curtain lowers before switching scene.
    CurtainClosing,
    /// Step 1b: Shared animated curtain rises to reveal the active scene.
    CurtainOpening,
    /// Step 2-3: Clock hands spin dramatically while diurnal sky & lighting accelerate in sync.
    Spinning,
    /// Step 4: Clock stops, game time locks, brief pause so the child observes the scene.
    PostStopPause,
    /// Step 5: Right answer panel slides in (40% width) as scene viewport crops symmetrically to 60%.
    PanelSlidingIn,
    /// Step 6: Child dials time on rollers and presses "Answer".
    AwaitingAnswer,
    /// Step 7: Correct answer — festive scene animation, particles, and procedural victory march.
    Celebrating,
    /// Step 8: Wrong answer — gentle sad animation, sad melody, and clear display of right answer.
    ShowingCorrection,
    /// Step 9: Panel slides out, scene restores 100% width, preparing the next round.
    PanelSlidingOut,
}

impl GameLoopPhase {
    /// Returns the next sequential phase in the standard loop for a given answer outcome
    /// (when transitioning out of [`Self::AwaitingAnswer`]).
    pub fn next_phase(self, answer_was_correct: Option<bool>) -> Self {
        match self {
            Self::CurtainClosing => Self::CurtainOpening,
            Self::CurtainOpening => Self::Spinning,
            Self::Spinning => Self::PostStopPause,
            Self::PostStopPause => Self::PanelSlidingIn,
            Self::PanelSlidingIn => Self::AwaitingAnswer,
            Self::AwaitingAnswer => match answer_was_correct {
                Some(true) => Self::Celebrating,
                Some(false) => Self::ShowingCorrection,
                None => Self::AwaitingAnswer,
            },
            Self::Celebrating | Self::ShowingCorrection => Self::PanelSlidingOut,
            Self::PanelSlidingOut => Self::CurtainClosing,
        }
    }
}

/// Domain-level procedural audio cues triggered by gameplay transitions and UI interactions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AudioCue {
    CurtainWhoosh,
    ClockTick,
    SpinTick,
    RollerStep,
    PeriodToggle,
    ButtonClick,
    VictoryMarch,
    SadMelody,
    StagePromoted,
}
