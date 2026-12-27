use bevy::prelude::*;
use clock_core::{
    AnswerEvaluation, AudioCue, BoxedProfileStorage, ContinuousGameTime, DifficultyStage,
    DifficultyTransition, DiurnalState, GameConfig, GameTime, HandAngles, HourSector,
    LocalizationManager, PlayerAnswer, ProfileManager, ProfileStorage, SceneId,
};

/// Bevy resource wrapping the centralized validated [`GameConfig`].
#[derive(Resource, Debug, Clone)]
pub struct GameConfigResource(pub GameConfig);

/// Bevy resource wrapping the Fluent [`LocalizationManager`].
#[derive(Resource)]
pub struct LocalizationResource(pub LocalizationManager);

/// Bevy resource wrapping the auto-saving [`ProfileManager`].
#[derive(Resource)]
pub struct ProfileManagerResource(pub ProfileManager<BoxedProfileStorage>);

impl ProfileManagerResource {
    /// Wraps any concrete [`ProfileManager`] by boxing its storage backend.
    pub fn new<S: ProfileStorage + Send + Sync + 'static>(manager: ProfileManager<S>) -> Self {
        Self(manager.into_boxed())
    }
}

/// Single source of truth for synchronized game time, hand angles, and diurnal state across all plugins.
#[derive(Resource, Debug, Clone)]
pub struct GameClockState {
    pub current: ContinuousGameTime,
    pub target: GameTime,
    pub diurnal: DiurnalState,
    pub angles: HandAngles,
    pub hour_sector: HourSector,
    /// Normalized spin speed intensity `0.0..=1.0` for 2D/3D tilt, glint, and audio pitch.
    pub spin_speed_intensity: f32,
}

impl GameClockState {
    pub fn from_time(time: GameTime, config: &GameConfig) -> Self {
        let current = time.to_continuous();
        Self {
            current,
            target: time,
            diurnal: current.diurnal_state(&config.diurnal),
            angles: HandAngles::from_continuous(current),
            hour_sector: HourSector::from_continuous(current),
            spin_speed_intensity: 0.0,
        }
    }

    pub fn set_continuous(&mut self, current: ContinuousGameTime, config: &GameConfig) {
        self.current = current;
        self.diurnal = current.diurnal_state(&config.diurnal);
        self.angles = HandAngles::from_continuous(current);
        self.hour_sector = HourSector::from_continuous(current);
    }
}

/// Active adaptive difficulty stage driving dial readability, task generation, and answer UI.
#[derive(Resource, Debug, Clone)]
pub struct ActiveDifficulty {
    pub stage_index: usize,
    pub stage: DifficultyStage,
}

impl ActiveDifficulty {
    pub fn from_config(config: &GameConfig, stage_index: usize) -> Self {
        let clamped = stage_index.min(config.adaptive.stages.len().saturating_sub(1));
        Self {
            stage_index: clamped,
            stage: config.adaptive.stage(clamped).clone(),
        }
    }
}

/// Customizable visual palette for the procedural 3D clock face, overridden per scene.
#[derive(Resource, Debug, Clone)]
pub struct ClockTheme {
    pub bezel_color: Color,
    pub bezel_metallic: f32,
    pub face_color: Color,
    pub inner_ring_color: Color,
    pub major_tick_color: Color,
    pub minor_tick_color: Color,
    pub hour_numeral_color: Color,
    pub minute_numeral_color: Color,
    pub hour_hand_color: Color,
    pub minute_hand_color: Color,
    pub second_hand_color: Color,
    pub hour_hand_hint_color: Color,
    pub minute_hand_hint_color: Color,
    pub second_hand_hint_color: Color,
    pub center_cap_color: Color,
    pub hour_sector_color: Color,
    pub minute_arc_color: Color,
    pub spin_glint_color: Color,
}

impl Default for ClockTheme {
    fn default() -> Self {
        Self {
            bezel_color: Color::srgb(0.84, 0.64, 0.28),
            bezel_metallic: 0.55,
            face_color: Color::srgb(0.99, 0.97, 0.91),
            inner_ring_color: Color::srgb(0.91, 0.86, 0.75),
            major_tick_color: Color::srgb(0.18, 0.21, 0.30),
            minor_tick_color: Color::srgb(0.48, 0.50, 0.56),
            hour_numeral_color: Color::srgb(0.15, 0.18, 0.28),
            minute_numeral_color: Color::srgb(0.32, 0.44, 0.66),
            hour_hand_color: Color::srgb(0.16, 0.20, 0.30),
            minute_hand_color: Color::srgb(0.24, 0.30, 0.42),
            second_hand_color: Color::srgb(0.86, 0.24, 0.20),
            hour_hand_hint_color: Color::srgb(0.88, 0.30, 0.24),
            minute_hand_hint_color: Color::srgb(0.16, 0.48, 0.86),
            second_hand_hint_color: Color::srgb(0.18, 0.68, 0.42),
            center_cap_color: Color::srgb(0.90, 0.72, 0.32),
            hour_sector_color: Color::srgba(0.98, 0.74, 0.20, 0.34),
            minute_arc_color: Color::srgba(0.20, 0.56, 0.92, 0.42),
            spin_glint_color: Color::srgba(1.0, 0.92, 0.56, 0.72),
        }
    }
}

/// Optional bespoke 3D clock hand silhouettes selectable per scene plugin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ClockHandStyle {
    #[default]
    Classic,
    /// Desert sandstone & gold clock: lotus/solar-disc counterweight hour hand,
    /// lapis-with-gold-trim minute hand, and terracotta needle second hand with sphere tip.
    Desert,
    /// Classic railway station clock hands with spade/lollipop tip and counterbalance.
    Railway,
    /// Aviation propeller-blade hour hand and swept-wing minute hand.
    Aviation,
    /// Minimalist Japanese ink brushstroke tapered hands.
    Brushstroke,
    /// Woodland oak-leaf hour hand and acorn-tipped minute hand.
    OakLeaf,
    /// Chunky carved wooden farmhouse hands.
    WoodFarm,
    /// Amber and cyan blades with illuminated inserts.
    Spaceport,
    /// Nautical sea-porthole hands: anchor-tail ocean-navy hour hand and sleek sea-teal minute blade.
    Nautical,
    /// Royal medieval castle hands: scepter/sword-style forged-iron & gold hour hand,
    /// sapphire-silver tapered minute blade, and ruby needle second hand with gold orb tip.
    Royal,
    /// Arctic ice-crystal hands: faceted snowflake-scepter hour hand, sleek icicle-arrow
    /// minute blade, and festive ruby needle second hand with golden star tip.
    FrostCrystal,
    /// Jade blade and quetzal feather with a gold second-hand counterweight.
    Maya,
    /// Broad spruce hour hand and a slender blued-steel minute lance.
    Alpine,
}

/// Optional bespoke 3D bezel/dial ornamentation style selectable per scene plugin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ClockDialStyle {
    #[default]
    Classic,
    /// Carved Egyptian sandstone bezel with geometric chevron/lotus reliefs, brushed-gold
    /// beveled inner rim, recessed dial shadow, alabaster vignette, and gold 12/3/6/9 inlays.
    DesertCarved,
    /// Cross-section of an ancient woodland oak: rough dark-bark outer step, pale sapwood collar,
    /// concentric annual growth rings, emerald moss & glowing amber resin accents, and amber 12/3/6/9 inlays.
    OakWoodland,
    /// Mother-of-pearl & turquoise-brass aquarium porthole: stepped sea-glass bezel, pearlescent inner
    /// collar, pearl rivets between minute numerals, oceanic sheen vignette, and sea-gold 12/3/6/9 inlays.
    AquariumPearl,
    /// Forged wrought-iron & royal-gold castle tower clock: stepped pewter bezel with gilded inner
    /// chamfer, 12 royal brass studs, parchment sheen vignette, and sapphire-gold 12/3/6/9 inlays.
    CastleRoyal,
    /// Aviator brass & sky-enamel compass dial: stepped sky-blue enamel outer rim, polished brass
    /// inner chamfer, 12 riveted compass studs, soft sky-porcelain vignette, and compass-rose 12/3/6/9 inlays.
    SkyHarborBrass,
    /// Arctic sapphire & frost-silver crystal clock: stepped glacier-sapphire bezel, frosted silver
    /// inner chamfer, 12 silver-set ice crystal studs, frost vignette, and aurora-silver 12/3/6/9 inlays.
    FrostCrystal,
    /// Stepped jade molding, gold fretwork and raised solar medallions.
    MayaJade,
    /// Turned walnut with brass ridges and edelweiss inlays.
    AlpineWalnut,
    /// Glazed Mediterranean azure ceramic bezel with brushed brass chamfers,
    /// 12 maritime sea-star/compass medallions, and warm limestone dial shadow.
    RivieraAzure,
    /// Cast iron station clock with a turned brass lip and slotted screws.
    RailwayIron,
    /// Segmented metal chronometer with an illuminated outer track.
    Orbital,
    /// Lacquer, brass and shell inlays around a washi paper face.
    Sakura,
    /// Turned oak with paired wheat inlays.
    Harvest,
}

/// Optional per-scene visual extensions (custom 3D hand geometry, carved bezel relief,
/// luminous/neon emissive glows, and automatic nighttime face readability glow).
/// Automatically reset to defaults on scene change before the incoming scene spawns.
#[derive(Resource, Debug, Clone)]
pub struct ClockVisualExtras {
    pub hand_style: ClockHandStyle,
    pub dial_style: ClockDialStyle,
    /// Emissive neon glow on the outer bezel ring (e.g. Spaceport diurnal neon!).
    pub bezel_emissive: LinearRgba,
    /// Emissive glow on major ticks & hour numerals (e.g. Sky Harbor aviation gauge!).
    pub luminous_dial: LinearRgba,
    /// Emissive glow on the inner decorative ring.
    pub inner_ring_emissive: LinearRgba,
    /// Soft warm inner dial illumination smoothly blended in as `daylight_factor -> 0`
    /// so light faces stay high-contrast and readable for children at night.
    pub night_face_backlight: LinearRgba,
}

impl Default for ClockVisualExtras {
    fn default() -> Self {
        Self {
            hand_style: ClockHandStyle::Classic,
            dial_style: ClockDialStyle::Classic,
            bezel_emissive: LinearRgba::BLACK,
            luminous_dial: LinearRgba::BLACK,
            inner_ring_emissive: LinearRgba::BLACK,
            night_face_backlight: LinearRgba::BLACK,
        }
    }
}

/// Request to transition to another registered scene via the shared animated curtain.
#[derive(Message, Debug, Clone)]
pub struct SwitchSceneRequest(pub SceneId);

/// Request emitted by the answer UI when the child presses "Answer".
#[derive(Message, Debug, Clone)]
pub struct SubmitAnswerRequest(pub PlayerAnswer);

/// Broadcast after an answer is validated and recorded on the active profile.
#[derive(Message, Debug, Clone)]
pub struct AnswerEvaluatedMessage {
    pub evaluation: AnswerEvaluation,
    pub transition: Option<DifficultyTransition>,
}

/// Decoupled procedural audio cue stream consumed by the Stage 4 audio synthesizer.
#[derive(Message, Debug, Clone, Copy)]
pub struct AudioCueMessage(pub AudioCue);

/// Broadcast while the curtain is fully closed and the new scene should spawn its entities.
#[derive(Message, Debug, Clone)]
pub struct SpawnSceneMessage(pub SceneId);
