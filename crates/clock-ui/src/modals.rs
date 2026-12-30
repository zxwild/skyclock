use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::MouseScrollUnit;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use clock_core::{
    ANSWER_PANEL_WIDTH_STEP_PERCENT, AudioCue, DEFAULT_AVATARS, MAX_ANSWER_CLOCK_SCALE_PERCENT,
    MAX_ANSWER_PANEL_WIDTH_PERCENT, MAX_SPIN_SECONDS, MIN_ANSWER_CLOCK_SCALE_PERCENT,
    MIN_ANSWER_PANEL_WIDTH_PERCENT, MIN_SPIN_SECONDS, ProfileUpdate, RenderResolution, SceneId,
    clamp_spin_seconds, snap_answer_panel_width_percent,
};
use clock_engine::resources::{
    ActiveDifficulty, AudioCueMessage, GameConfigResource, LocalizationResource,
    ProfileManagerResource, SwitchSceneRequest,
};
use clock_engine::scene_plugin::{ActiveScene, SceneRegistryResource};
use uuid::Uuid;

use crate::icons::UiIcons;
use crate::style::{palette, ui_font, ui_font_bold};

/// Active overlay screen displayed on top of the game scene and answer panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActiveModal {
    #[default]
    None,
    Settings,
    Profiles,
    ProfileEditor,
    Stats,
    Language,
    SceneSelect,
}

/// The active settings page also marks its scroll area during a rebuild.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsTab {
    #[default]
    General,
    Interface,
    Graphics,
}

/// Only installed when the platform can resize its drawing surface independently of the UI.
#[derive(Resource, Default)]
pub struct WebResolution(pub RenderResolution);

/// Editable form state for creating or editing a child profile.
#[derive(Debug, Clone)]
pub struct ProfileEditorForm {
    pub editing_id: Option<Uuid>,
    pub name: String,
    pub avatar_id: String,
    pub preferred_language: Option<String>,
    pub error_text: Option<String>,
}

impl Default for ProfileEditorForm {
    fn default() -> Self {
        Self {
            editing_id: None,
            name: String::new(),
            avatar_id: DEFAULT_AVATARS[0].to_string(),
            preferred_language: None,
            error_text: None,
        }
    }
}

/// Resource tracking which modal screen is open and triggering clean UI rebuilds when dirty.
#[derive(Resource, Debug, Default)]
pub struct UiScreenState {
    pub active_modal: ActiveModal,
    /// Kept while visiting a subpage, including Profiles opened from General.
    pub settings_tab: Option<SettingsTab>,
    pub editor: ProfileEditorForm,
    pub dirty: bool,
}

impl UiScreenState {
    pub fn open_modal(&mut self, modal: ActiveModal) {
        if modal == ActiveModal::Settings {
            self.settings_tab.get_or_insert_default();
        }
        self.active_modal = modal;
        self.dirty = true;
    }

    pub fn close(&mut self) {
        self.active_modal = ActiveModal::None;
        self.settings_tab = None;
        self.editor.error_text = None;
        self.dirty = true;
    }

    pub fn open_create_profile(&mut self) {
        self.editor = ProfileEditorForm::default();
        self.active_modal = ActiveModal::ProfileEditor;
        self.dirty = true;
    }

    pub fn open_edit_profile(
        &mut self,
        id: Uuid,
        name: String,
        avatar_id: String,
        preferred_language: Option<String>,
    ) {
        self.editor = ProfileEditorForm {
            editing_id: Some(id),
            name,
            avatar_id,
            preferred_language,
            error_text: None,
        };
        self.active_modal = ActiveModal::ProfileEditor;
        self.dirty = true;
    }
}

/// Domain command messages executed cleanly by [`ModalScreensPlugin`] (also easy to trigger in tests).
#[derive(Message, Debug, Clone)]
pub enum UiProfileAction {
    SelectProfile(Uuid),
    DeleteProfile(Uuid),
    SetStageLocked { id: Uuid, locked: bool },
    AdjustProfileStage { id: Uuid, delta: i32 },
    SaveEditorForm,
    SetLanguage(String),
    SelectScene(SceneId),
    SetAnswerClockScale(u16),
    SetAnswerPanelWidth(u16),
    SetSpinDuration(u16),
    SetResolution(RenderResolution),
    SetHintsEnabled(bool),
    SetRollerSteppersEnabled(bool),
    SetFpsCounterEnabled(bool),
}

#[derive(Component)]
struct ModalBackdropRoot;

#[derive(Component)]
struct ModalCardBody;

#[derive(Component)]
struct ProfileSelectBtn(Uuid);

#[derive(Component)]
struct ProfileStageStepBtn {
    profile_id: Uuid,
    delta: i32,
}

#[derive(Component)]
struct ProfileEditBtn(Uuid);

#[derive(Component)]
struct ProfileDeleteBtn(Uuid);

#[derive(Component)]
struct AvatarChoiceBtn(String);

#[derive(Component)]
struct QuickNameBtn(String);

#[derive(Component)]
struct LanguageChoiceBtn(String);

#[derive(Component)]
struct SceneChoiceBtn(SceneId);

#[derive(Component)]
struct SettingsMenuBtn(ActiveModal);

#[derive(Component)]
enum ValueTargetBtn {
    ClockScale(u16),
    PanelWidth(u16),
    SpinDuration(u16),
}

#[derive(Component)]
struct ModalBackTarget(ActiveModal);

#[derive(Component)]
struct ModalScrollArea;

#[derive(Component)]
pub(crate) struct ModalScrollbarTrack;

#[derive(Component)]
pub(crate) struct ModalScrollbarThumb;

/// Plugin managing Profiles (list/create/edit/delete), Statistics, Language, and Scene modals.
pub struct ModalScreensPlugin;

impl Plugin for ModalScreensPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UiScreenState>()
            .add_message::<UiProfileAction>()
            .add_systems(PostStartup, spawn_modal_shell)
            .add_systems(
                PostUpdate,
                sync_modal_scrollbar.after(bevy::ui::UiSystems::Layout),
            )
            .add_systems(
                Update,
                (
                    handle_editor_keyboard_input,
                    process_ui_profile_actions
                        .before(clock_engine::viewport::sync_viewports_and_clock_scale),
                    rebuild_modal_ui_if_dirty,
                )
                    .chain(),
            );

        #[cfg(target_arch = "wasm32")]
        app.add_systems(
            Update,
            sync_web_modal_bridge.before(rebuild_modal_ui_if_dirty),
        );
    }
}

fn spawn_modal_shell(
    mut commands: Commands,
    profiles: Option<Res<ProfileManagerResource>>,
    mut screen: ResMut<UiScreenState>,
) {
    commands
        .spawn((
            Name::new("ModalBackdropRoot"),
            ModalBackdropRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            BackgroundColor(palette::MODAL_BACKDROP),
            GlobalZIndex(500),
        ))
        .with_children(|backdrop| {
            backdrop
                .spawn((
                    Name::new("ModalCardBody"),
                    ModalCardBody,
                    Node {
                        width: Val::Percent(72.0),
                        max_width: Val::Px(820.0),
                        padding: UiRect::all(Val::Px(24.0)),
                        border: UiRect::all(Val::Px(4.0)),
                        border_radius: BorderRadius::all(Val::Px(24.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(14.0),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(palette::CREAM_BG),
                    BorderColor::all(palette::DRUM_WINDOW_BORDER),
                ))
                .observe(on_scroll_modal_card);
        });

    // If real OS storage is loaded and no child profiles exist yet, welcome the user with Create Profile.
    if let Some(pm) = profiles
        && pm.0.profiles().is_empty()
    {
        screen.open_create_profile();
    }
}

fn scroll_modal_by(
    scroll_q: &mut Query<(&mut ScrollPosition, &ComputedNode), With<ModalScrollArea>>,
    delta_y: f32,
) {
    if let Ok((mut pos, computed)) = scroll_q.single_mut() {
        let max_y =
            ((computed.content_size.y - computed.size.y) * computed.inverse_scale_factor).max(0.0);
        pos.0.y = (pos.0.y + delta_y).clamp(0.0, max_y);
    }
}

fn handle_editor_keyboard_input(
    mut keys: MessageReader<KeyboardInput>,
    mut screen: ResMut<UiScreenState>,
    mut actions: MessageWriter<UiProfileAction>,
    mut scroll_q: Query<(&mut ScrollPosition, &ComputedNode), With<ModalScrollArea>>,
) {
    if screen.active_modal == ActiveModal::None {
        return;
    }

    for ev in keys.read() {
        if ev.state != ButtonState::Pressed {
            continue;
        }
        if ev.logical_key == Key::Escape {
            screen.close();
            continue;
        }
        if screen.active_modal != ActiveModal::ProfileEditor {
            match &ev.logical_key {
                Key::ArrowDown => scroll_modal_by(&mut scroll_q, 90.0),
                Key::ArrowUp => scroll_modal_by(&mut scroll_q, -90.0),
                Key::PageDown => scroll_modal_by(&mut scroll_q, 280.0),
                Key::PageUp => scroll_modal_by(&mut scroll_q, -280.0),
                _ => {}
            }
            continue;
        }
        match &ev.logical_key {
            Key::Backspace => {
                if screen.editor.name.pop().is_some() {
                    screen.editor.error_text = None;
                    screen.dirty = true;
                }
            }
            Key::Enter => {
                actions.write(UiProfileAction::SaveEditorForm);
            }
            Key::Space => {
                if screen.editor.name.chars().count() < 40 {
                    screen.editor.name.push(' ');
                    screen.editor.error_text = None;
                    screen.dirty = true;
                }
            }
            _ => {
                if let Some(ref txt) = ev.text {
                    for ch in txt.chars() {
                        if !ch.is_control() && screen.editor.name.chars().count() < 40 {
                            screen.editor.name.push(ch);
                            screen.editor.error_text = None;
                            screen.dirty = true;
                        }
                    }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn process_ui_profile_actions(
    mut actions: MessageReader<UiProfileAction>,
    mut resolution: Option<ResMut<WebResolution>>,
    mut screen: ResMut<UiScreenState>,
    mut profiles: Option<ResMut<ProfileManagerResource>>,
    mut difficulty: ResMut<ActiveDifficulty>,
    mut i18n: ResMut<LocalizationResource>,
    mut config: ResMut<GameConfigResource>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut switch_scene: MessageWriter<SwitchSceneRequest>,
    mut audio: MessageWriter<AudioCueMessage>,
) {
    for action in actions.read() {
        match action {
            UiProfileAction::SelectProfile(id) => {
                if let Some(ref mut pm) = profiles
                    && pm.0.select_profile(*id).is_ok()
                {
                    sync_active_profile_into_runtime(
                        pm,
                        &config,
                        &mut difficulty,
                        &mut i18n,
                        &mut windows,
                    );
                    audio.write(AudioCueMessage(AudioCue::ButtonClick));
                    screen.close();
                }
            }

            UiProfileAction::DeleteProfile(id) => {
                if let Some(ref mut pm) = profiles
                    && pm.0.delete_profile(*id).is_ok()
                {
                    sync_active_profile_into_runtime(
                        pm,
                        &config,
                        &mut difficulty,
                        &mut i18n,
                        &mut windows,
                    );
                    audio.write(AudioCueMessage(AudioCue::ButtonClick));
                    screen.dirty = true;
                }
            }

            UiProfileAction::SetStageLocked { id, locked } => {
                if let Some(ref mut pm) = profiles {
                    if let Err(err) = pm.0.set_stage_locked(*id, *locked) {
                        warn!("Failed to save stage lock: {err}");
                    }
                    audio.write(AudioCueMessage(AudioCue::ButtonClick));
                    screen.dirty = true;
                }
            }

            UiProfileAction::AdjustProfileStage { id, delta } => {
                let total_stages = config.0.adaptive.stages.len();
                if let Some(ref mut pm) = profiles
                    && let Ok((_, true)) = pm.0.adjust_profile_stage(*id, *delta, total_stages)
                {
                    if pm.0.active_profile_id() == Some(*id) {
                        sync_active_profile_into_runtime(
                            pm,
                            &config,
                            &mut difficulty,
                            &mut i18n,
                            &mut windows,
                        );
                    }
                    audio.write(AudioCueMessage(AudioCue::RollerStep));
                    screen.dirty = true;
                }
            }

            UiProfileAction::SaveEditorForm => {
                if let Some(ref mut pm) = profiles {
                    let result = if let Some(edit_id) = screen.editor.editing_id {
                        pm.0.edit_profile(
                            edit_id,
                            ProfileUpdate {
                                name: Some(screen.editor.name.clone()),
                                avatar_id: Some(screen.editor.avatar_id.clone()),
                                preferred_language: Some(screen.editor.preferred_language.clone()),
                                preferred_scene: None,
                            },
                        )
                        .map(|_| ())
                    } else {
                        let created =
                            pm.0.create_profile(&screen.editor.name, &screen.editor.avatar_id)
                                .map(|p| p.id);
                        match created {
                            Ok(new_id) => {
                                if screen.editor.preferred_language.is_some() {
                                    let _ = pm.0.edit_profile(
                                        new_id,
                                        ProfileUpdate {
                                            preferred_language: Some(
                                                screen.editor.preferred_language.clone(),
                                            ),
                                            ..Default::default()
                                        },
                                    );
                                }
                                Ok(())
                            }
                            Err(e) => Err(e),
                        }
                    };

                    match result {
                        Ok(()) => {
                            sync_active_profile_into_runtime(
                                pm,
                                &config,
                                &mut difficulty,
                                &mut i18n,
                                &mut windows,
                            );
                            audio.write(AudioCueMessage(AudioCue::ButtonClick));
                            screen.close();
                        }
                        Err(err) => {
                            screen.editor.error_text = Some(err.to_string());
                            screen.dirty = true;
                        }
                    }
                } else {
                    screen.close();
                }
            }

            UiProfileAction::SetLanguage(code) => {
                if i18n.0.set_locale(code).is_ok() {
                    if let Some(ref mut pm) = profiles {
                        let _ = pm.0.set_global_language(code.clone());
                        if let Some(active_id) = pm.0.active_profile_id() {
                            let _ = pm.0.edit_profile(
                                active_id,
                                ProfileUpdate {
                                    preferred_language: Some(Some(code.clone())),
                                    ..Default::default()
                                },
                            );
                        }
                    }
                    if let Ok(mut win) = windows.single_mut() {
                        win.title = i18n.0.tr("app-title");
                    }
                    audio.write(AudioCueMessage(AudioCue::ButtonClick));
                    screen.dirty = true;
                }
            }

            UiProfileAction::SelectScene(scene_id) => {
                if let Some(ref mut pm) = profiles
                    && let Some(active_id) = pm.0.active_profile_id()
                {
                    let _ = pm.0.edit_profile(
                        active_id,
                        ProfileUpdate {
                            preferred_scene: Some(Some(scene_id.as_str().to_string())),
                            ..Default::default()
                        },
                    );
                }
                audio.write(AudioCueMessage(AudioCue::ButtonClick));
                switch_scene.write(SwitchSceneRequest(scene_id.clone()));
                screen.close();
            }

            UiProfileAction::SetResolution(value) => {
                let Some(ref mut resolution) = resolution else {
                    continue;
                };
                if resolution.0 == *value {
                    continue;
                }
                resolution.0 = *value;
                if let Some(ref mut pm) = profiles
                    && let Err(err) = pm.0.set_render_resolution(*value)
                {
                    warn!("Failed to save rendering resolution: {err}");
                }
                audio.write(AudioCueMessage(AudioCue::ButtonClick));
                screen.dirty = true;
            }
            UiProfileAction::SetHintsEnabled(enabled) => {
                config.0.hints_enabled = *enabled;
                if let Some(ref mut pm) = profiles
                    && let Err(err) = pm.0.set_hints_enabled(*enabled)
                {
                    warn!("Failed to save hints setting: {err}");
                }
                audio.write(AudioCueMessage(AudioCue::ButtonClick));
                screen.dirty = true;
            }
            UiProfileAction::SetRollerSteppersEnabled(enabled) => {
                config.0.roller_steppers_enabled = *enabled;
                if let Some(ref mut pm) = profiles
                    && let Err(err) = pm.0.set_roller_steppers_enabled(*enabled)
                {
                    warn!("Failed to save roller steppers setting: {err}");
                }
                audio.write(AudioCueMessage(AudioCue::ButtonClick));
                screen.dirty = true;
            }
            UiProfileAction::SetFpsCounterEnabled(enabled) => {
                config.0.fps_counter_enabled = *enabled;
                if let Some(ref mut pm) = profiles
                    && let Err(err) = pm.0.set_fps_counter_enabled(*enabled)
                {
                    warn!("Failed to save FPS counter setting: {err}");
                }
                audio.write(AudioCueMessage(AudioCue::ButtonClick));
                screen.dirty = true;
            }
            UiProfileAction::SetSpinDuration(seconds) => {
                let seconds = clamp_spin_seconds(*seconds);
                config.0.game_loop.spin_duration_seconds = f32::from(seconds);
                if let Some(ref mut pm) = profiles
                    && let Err(err) = pm.0.set_spin_duration_seconds(seconds)
                {
                    warn!("Failed to save spin duration: {err}");
                }
                audio.write(AudioCueMessage(AudioCue::RollerStep));
                screen.dirty = true;
            }
            UiProfileAction::SetAnswerPanelWidth(percent) => {
                let width = snap_answer_panel_width_percent(*percent);
                config.0.layout.answer_panel_width_percent = width;
                if let Some(ref mut pm) = profiles
                    && let Err(err) = pm.0.set_answer_panel_width_percent(width)
                {
                    warn!("Failed to save answer panel width: {err}");
                }
                audio.write(AudioCueMessage(AudioCue::RollerStep));
                screen.dirty = true;
            }
            UiProfileAction::SetAnswerClockScale(percent) => {
                let clamped = (*percent).clamp(
                    MIN_ANSWER_CLOCK_SCALE_PERCENT,
                    MAX_ANSWER_CLOCK_SCALE_PERCENT,
                );
                config.0.layout.answer_clock_scale_percent = clamped;
                if let Some(ref mut pm) = profiles {
                    let _ = pm.0.set_answer_clock_scale_percent(clamped);
                }
                audio.write(AudioCueMessage(AudioCue::RollerStep));
                screen.dirty = true;
            }
        }
    }
}

fn sync_active_profile_into_runtime(
    pm: &ProfileManagerResource,
    config: &GameConfigResource,
    difficulty: &mut ActiveDifficulty,
    i18n: &mut LocalizationResource,
    windows: &mut Query<&mut Window, With<PrimaryWindow>>,
) {
    let stage_idx =
        pm.0.active_profile()
            .map(|p| p.difficulty.current_stage)
            .unwrap_or(0);
    *difficulty = ActiveDifficulty::from_config(&config.0, stage_idx);

    let eff_lang = pm.0.effective_language();
    if i18n.0.active_locale() != eff_lang {
        i18n.0.set_locale_or_default(eff_lang);
    }
    if let Ok(mut win) = windows.single_mut() {
        win.title = i18n.0.tr("app-title");
    }
}

#[allow(clippy::too_many_arguments)]
fn rebuild_modal_ui_if_dirty(
    mut commands: Commands,
    mut screen: ResMut<UiScreenState>,
    profiles: Option<Res<ProfileManagerResource>>,
    i18n: Res<LocalizationResource>,
    config: Res<GameConfigResource>,
    icons: Res<UiIcons>,
    registry: Res<SceneRegistryResource>,
    active_scene: Res<ActiveScene>,
    mut backdrop_q: Query<&mut Node, (With<ModalBackdropRoot>, Without<ModalCardBody>)>,
    mut body_q: Query<(Entity, Option<&Children>, &mut Node), With<ModalCardBody>>,
    settings_scroll: Query<(&SettingsTab, &ScrollPosition)>,
    profile_scroll: Query<&ScrollPosition, With<ProfileList>>,
    resolution: Option<Res<WebResolution>>,
    mut offsets: Local<[f32; 3]>,
) {
    if !screen.dirty {
        return;
    }
    screen.dirty = false;

    let Ok(mut backdrop_node) = backdrop_q.single_mut() else {
        return;
    };
    let Ok((body_entity, children_opt, mut body_node)) = body_q.single_mut() else {
        return;
    };

    // Rebuilding after a change must keep the tapped control under the pointer.
    if let Ok((tab, position)) = settings_scroll.single() {
        offsets[*tab as usize] = position.y;
    }
    if let Some(children) = children_opt {
        for child in children.iter() {
            commands.entity(child).despawn();
        }
    }

    if screen.active_modal == ActiveModal::None {
        *offsets = default();
        backdrop_node.display = Display::None;
        return;
    }
    backdrop_node.display = Display::Flex;
    // Keep the tabs stationary when the pages have different content heights.
    (body_node.height, body_node.max_height) = if screen.active_modal == ActiveModal::Settings {
        (px(660), percent(88))
    } else {
        (Val::Auto, percent(86))
    };

    match screen.active_modal {
        ActiveModal::None => {}
        ActiveModal::Settings => {
            let tab = screen.settings_tab.unwrap_or_default();
            commands.entity(body_entity).with_children(|card| {
                spawn_modal_header(
                    card,
                    &i18n.0.tr("settings-title"),
                    &i18n.0.tr("button-back"),
                    ActiveModal::None,
                );
                spawn_settings_tabs(card, &i18n, tab);
                let area = spawn_modal_scroll_body(card, |scroll| match tab {
                    SettingsTab::General => {
                        spawn_general_settings(scroll, profiles.as_deref(), &i18n, &config, &icons)
                    }
                    SettingsTab::Interface => {
                        spawn_interface_settings(scroll, &registry, &active_scene, &i18n, &config)
                    }
                    SettingsTab::Graphics => {
                        if let Some(value) = &resolution {
                            spawn_resolution_card(scroll, &i18n, value.0);
                        }
                        spawn_fps_counter_card(scroll, &i18n, &config);
                    }
                });
                card.commands()
                    .entity(area)
                    .insert((tab, ScrollPosition(Vec2::Y * offsets[tab as usize])));
            });
        }
        ActiveModal::Profiles => build_profiles_modal(
            &mut commands,
            body_entity,
            if screen.settings_tab.is_some() {
                ActiveModal::Settings
            } else {
                ActiveModal::None
            },
            profiles.as_deref(),
            &i18n,
            &config,
            &icons,
            profile_scroll.single().cloned().unwrap_or_default(),
        ),
        ActiveModal::ProfileEditor => {
            build_profile_editor_modal(&mut commands, body_entity, &screen.editor, &i18n, &icons)
        }
        ActiveModal::Stats => build_stats_modal(
            &mut commands,
            body_entity,
            profiles.as_deref(),
            &i18n,
            &config,
            &icons,
        ),
        ActiveModal::Language => build_language_modal(&mut commands, body_entity, &i18n),
        ActiveModal::SceneSelect => {
            build_scene_select_modal(&mut commands, body_entity, &registry, &active_scene, &i18n)
        }
    }
}

fn spawn_modal_header(
    parent: &mut ChildSpawnerCommands,
    title: &str,
    back_label: &str,
    back_target: ActiveModal,
) {
    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            column_gap: Val::Px(10.0),
            ..default()
        })
        .with_children(|hdr| {
            hdr.spawn((
                Text::new(title),
                ui_font(28.0),
                TextColor(palette::INK_DARK),
            ));

            hdr.spawn((
                Name::new("ModalBackButton"),
                ModalBackTarget(back_target),
                Node {
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                    border_radius: BorderRadius::all(Val::Px(14.0)),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(palette::STEP_BTN_BG),
            ))
            .observe(on_click_modal_back)
            .with_children(|btn| {
                btn.spawn((
                    Text::new(back_label),
                    ui_font(17.0),
                    TextColor(palette::INK_DARK),
                    Pickable::IGNORE,
                ));
            });
        });
}

/// Spawns a vertically scrollable body viewport inside the modal card paired with a styled
/// proportional scrollbar track that appears automatically whenever content overflows.
fn spawn_modal_scroll_body(
    parent: &mut ChildSpawnerCommands,
    populate: impl FnOnce(&mut ChildSpawnerCommands),
) -> Entity {
    let mut area_entity = Entity::PLACEHOLDER;
    parent
        .spawn((
            Name::new("ModalScrollContainer"),
            Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                min_height: Val::Px(0.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Stretch,
                column_gap: Val::Px(8.0),
                ..default()
            },
        ))
        .with_children(|row| {
            area_entity = row
                .spawn((
                    Name::new("ModalScrollArea"),
                    ModalScrollArea,
                    ScrollPosition::default(),
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(0.0),
                        min_width: Val::Px(0.0),
                        height: Val::Percent(100.0),
                        min_height: Val::Px(0.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(12.0),
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                ))
                .observe(on_drag_modal_scroll)
                .with_children(populate)
                .id();

            row.spawn((
                Name::new("ModalScrollbarTrack"),
                ModalScrollbarTrack,
                Visibility::Hidden,
                Node {
                    width: Val::Px(10.0),
                    height: Val::Percent(100.0),
                    flex_shrink: 0.0,
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(palette::SCROLLBAR_TRACK),
            ))
            .observe(on_drag_scrollbar)
            .observe(on_hover_scrollbar)
            .observe(on_out_scrollbar)
            .with_children(|track| {
                track.spawn((
                    Name::new("ModalScrollbarThumb"),
                    ModalScrollbarThumb,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(1.0),
                        right: Val::Px(1.0),
                        top: Val::Px(2.0),
                        height: Val::Px(40.0),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(palette::SCROLLBAR_THUMB),
                    Pickable::IGNORE,
                ));
            });
        });
    area_entity
}

#[allow(clippy::type_complexity)]
fn sync_modal_scrollbar(
    area_q: Query<(&ComputedNode, &ScrollPosition), With<ModalScrollArea>>,
    mut track_q: Query<
        (&mut Visibility, &ComputedNode),
        (With<ModalScrollbarTrack>, Without<ModalScrollArea>),
    >,
    mut thumb_q: Query<&mut Node, With<ModalScrollbarThumb>>,
) {
    let Ok((area, scroll)) = area_q.single() else {
        return;
    };
    let Ok((mut track_vis, track_computed)) = track_q.single_mut() else {
        return;
    };

    let inv = area.inverse_scale_factor;
    let viewport_h = area.size.y * inv;
    let content_h = area.content_size.y * inv;
    let max_scroll = (content_h - viewport_h).max(0.0);

    if max_scroll <= 1.0 || viewport_h <= 1.0 {
        track_vis.set_if_neq(Visibility::Hidden);
        return;
    }

    track_vis.set_if_neq(Visibility::Inherited);
    let track_h = (track_computed.size.y * track_computed.inverse_scale_factor).max(viewport_h);
    let usable = (track_h - 4.0).max(16.0);
    let thumb_h = ((viewport_h / content_h) * usable).clamp(32.0, usable);
    let progress = (scroll.0.y / max_scroll).clamp(0.0, 1.0);
    let thumb_top = 2.0 + progress * (usable - thumb_h);

    if let Ok(mut thumb) = thumb_q.single_mut() {
        let target_h = px(thumb_h);
        let target_top = px(thumb_top);
        if thumb.height != target_h {
            thumb.height = target_h;
        }
        if thumb.top != target_top {
            thumb.top = target_top;
        }
    }
}

struct ToggleCardSpec {
    name: &'static str,
    badge: &'static str,
    badge_font: f32,
    title_key: &'static str,
    desc_key: &'static str,
    enabled: bool,
    on_toggle: fn(bool) -> UiProfileAction,
}

fn spawn_toggle_card(
    scroll: &mut ChildSpawnerCommands,
    i18n: &LocalizationResource,
    spec: ToggleCardSpec,
) {
    let accent = if spec.enabled {
        palette::ANSWER_BTN_BG
    } else {
        palette::INK_MUTED
    };
    let next_enabled = !spec.enabled;
    let on_toggle = spec.on_toggle;
    scroll
        .spawn((
            Name::new(spec.name),
            Node {
                width: percent(100),
                flex_shrink: 0.,
                padding: UiRect::axes(px(16), px(10)),
                border: UiRect::all(px(3)),
                border_radius: BorderRadius::all(px(16)),
                align_items: AlignItems::Center,
                column_gap: px(14),
                ..default()
            },
            BackgroundColor(palette::CARD_BG),
            BorderColor::all(if spec.enabled {
                accent
            } else {
                palette::CARD_BORDER
            }),
        ))
        .observe(
            move |_: On<PointerClick>, mut actions: MessageWriter<UiProfileAction>| {
                actions.write(on_toggle(next_enabled));
            },
        )
        .with_children(|row| {
            row.spawn((
                Node {
                    width: px(44),
                    height: px(44),
                    flex_shrink: 0.,
                    border_radius: BorderRadius::MAX,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(palette::NIGHT_ACTIVE_BG),
                Pickable::IGNORE,
            ))
            .with_child((
                Text::new(spec.badge),
                ui_font_bold(spec.badge_font),
                TextColor(palette::DAY_ACTIVE_BG),
                Pickable::IGNORE,
            ));
            row.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.,
                    flex_basis: px(0),
                    min_width: px(0),
                    row_gap: px(3),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|text| {
                text.spawn((
                    Text::new(i18n.0.tr(spec.title_key)),
                    ui_font_bold(22.),
                    TextColor(palette::INK_DARK),
                    Pickable::IGNORE,
                ));
                text.spawn((
                    Text::new(i18n.0.tr(spec.desc_key)),
                    ui_font(15.),
                    TextColor(palette::INK_MUTED),
                    Pickable::IGNORE,
                ));
            });
            row.spawn((
                Node {
                    width: px(72),
                    height: px(40),
                    flex_shrink: 0.,
                    border_radius: BorderRadius::MAX,
                    padding: UiRect::all(px(4)),
                    justify_content: if spec.enabled {
                        JustifyContent::End
                    } else {
                        JustifyContent::Start
                    },
                    ..default()
                },
                BackgroundColor(accent),
                Pickable::IGNORE,
            ))
            .with_child((
                Node {
                    width: px(32),
                    height: px(32),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(Color::WHITE),
                Pickable::IGNORE,
            ));
        });
}

struct ValueCard {
    unit: String,
    title: String,
    description: String,
    value: u16,
    min: u16,
    max: u16,
    step: u16,
    choices: &'static [u16],
    target: fn(u16) -> ValueTargetBtn,
}

fn spawn_value_card(scroll: &mut ChildSpawnerCommands, card: ValueCard) {
    let ValueCard {
        unit,
        title,
        description,
        value,
        min,
        max,
        step,
        choices,
        target,
    } = card;
    let value = value.clamp(min, max);
    let fill = 100. * f32::from(value - min) / f32::from(max - min);
    let dec_target = value.saturating_sub(step).max(min);
    let inc_target = (value + step).min(max);
    scroll
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_shrink: 0.0,
                padding: UiRect::axes(px(16), px(10)),
                border: UiRect::all(Val::Px(3.0)),
                border_radius: BorderRadius::all(Val::Px(16.0)),
                flex_direction: FlexDirection::Column,
                row_gap: px(10),
                ..default()
            },
            BackgroundColor(palette::CARD_BG),
            BorderColor::all(palette::CARD_BORDER),
        ))
        .with_children(|box_node| {
            // Header row: label + subtitle on left, − [value] + controls on right.
            box_node
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(12.0),
                    ..default()
                })
                .with_children(|top| {
                    top.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(14.0),
                        flex_shrink: 1.0,
                        ..default()
                    })
                    .with_children(|left| {
                        left.spawn((
                            Node {
                                width: Val::Px(18.0),
                                height: Val::Px(42.0),
                                border_radius: BorderRadius::all(Val::Px(9.0)),
                                flex_shrink: 0.0,
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.22, 0.56, 0.78)),
                        ));
                        left.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(3.0),
                            flex_shrink: 1.0,
                            ..default()
                        })
                        .with_children(|info| {
                            info.spawn((
                                Text::new(title),
                                ui_font(21.0),
                                TextColor(palette::INK_DARK),
                            ));
                            info.spawn((
                                Text::new(description),
                                ui_font(14.0),
                                TextColor(palette::INK_MUTED),
                            ));
                        });
                    });

                    top.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(8.0),
                        flex_shrink: 0.0,
                        ..default()
                    })
                    .with_children(|ctrl| {
                        // Decrement
                        ctrl.spawn((
                            target(dec_target),
                            Node {
                                width: Val::Px(44.0),
                                height: Val::Px(40.0),
                                border: UiRect::all(Val::Px(2.0)),
                                border_radius: BorderRadius::all(Val::Px(12.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(palette::STEP_BTN_BG),
                            BorderColor::all(palette::CARD_BORDER),
                        ))
                        .observe(on_click_value)
                        .with_children(|b| {
                            b.spawn((
                                Text::new("−"),
                                ui_font_bold(22.0),
                                TextColor(palette::INK_DARK),
                                Pickable::IGNORE,
                            ));
                        });

                        // Current value
                        ctrl.spawn((
                            Node {
                                min_width: Val::Px(78.0),
                                height: Val::Px(40.0),
                                padding: UiRect::horizontal(Val::Px(10.0)),
                                border: UiRect::all(Val::Px(2.0)),
                                border_radius: BorderRadius::all(Val::Px(12.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(palette::DRUM_BG),
                            BorderColor::all(palette::DRUM_WINDOW_BORDER),
                        ))
                        .with_children(|pill| {
                            pill.spawn((
                                Text::new(format!("{value}{unit}")),
                                ui_font_bold(20.0),
                                TextColor(palette::INK_DARK),
                            ));
                        });

                        // Increment
                        ctrl.spawn((
                            target(inc_target),
                            Node {
                                width: Val::Px(44.0),
                                height: Val::Px(40.0),
                                border: UiRect::all(Val::Px(2.0)),
                                border_radius: BorderRadius::all(Val::Px(12.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(palette::STEP_BTN_BG),
                            BorderColor::all(palette::CARD_BORDER),
                        ))
                        .observe(on_click_value)
                        .with_children(|b| {
                            b.spawn((
                                Text::new("+"),
                                ui_font_bold(22.0),
                                TextColor(palette::INK_DARK),
                                Pickable::IGNORE,
                            ));
                        });
                    });
                });

            // Progress relative to the allowed range.
            box_node
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(10.0),
                        border_radius: BorderRadius::all(Val::Px(5.0)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(palette::STEP_BTN_BG),
                ))
                .with_children(|track| {
                    track.spawn((
                        Node {
                            width: Val::Percent(fill),
                            height: Val::Percent(100.0),
                            border_radius: BorderRadius::all(Val::Px(5.0)),
                            ..default()
                        },
                        BackgroundColor(palette::PRIMARY_BTN),
                    ));
                });

            // Quick one-tap presets.
            box_node
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: Val::Px(8.0),
                    row_gap: Val::Px(8.0),
                    flex_wrap: FlexWrap::Wrap,
                    ..default()
                })
                .with_children(|presets| {
                    for &preset in choices {
                        let selected = preset == value;
                        presets
                            .spawn((
                                target(preset),
                                Node {
                                    flex_grow: 1.0,
                                    min_width: Val::Px(56.),
                                    height: Val::Px(34.0),
                                    border: UiRect::all(Val::Px(2.0)),
                                    border_radius: BorderRadius::all(Val::Px(10.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(if selected {
                                    palette::PRIMARY_BTN
                                } else {
                                    palette::DRUM_BG
                                }),
                                BorderColor::all(if selected {
                                    palette::PRIMARY_BTN
                                } else {
                                    palette::CARD_BORDER
                                }),
                            ))
                            .observe(on_click_value)
                            .with_children(|b| {
                                b.spawn((
                                    Text::new(format!("{preset}{unit}")),
                                    ui_font(15.0),
                                    TextColor(if selected {
                                        Color::WHITE
                                    } else {
                                        palette::INK_DARK
                                    }),
                                    Pickable::IGNORE,
                                ));
                            });
                    }
                });
        });
}

fn spawn_settings_tabs(
    card: &mut ChildSpawnerCommands,
    i18n: &LocalizationResource,
    selected: SettingsTab,
) {
    card.spawn(Node {
        width: percent(100),
        flex_shrink: 0.,
        column_gap: px(10),
        padding: UiRect::right(px(6)),
        ..default()
    })
    .with_children(|tabs| {
        for (tab, name, key) in [
            (
                SettingsTab::General,
                "SettingsGeneralTab",
                "settings-tab-general",
            ),
            (
                SettingsTab::Interface,
                "SettingsInterfaceTab",
                "settings-tab-interface",
            ),
            (
                SettingsTab::Graphics,
                "SettingsGraphicsTab",
                "settings-tab-graphics",
            ),
        ] {
            let active = tab == selected;
            tabs.spawn((
                Name::new(name),
                Node {
                    flex_basis: px(0),
                    flex_grow: 1.,
                    min_height: px(48),
                    padding: UiRect::axes(px(8), px(4)),
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(px(14)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(if active {
                    palette::PRIMARY_BTN
                } else {
                    palette::DRUM_BG
                }),
                BorderColor::all(if active {
                    palette::PRIMARY_BTN
                } else {
                    palette::CARD_BORDER
                }),
            ))
            .observe(
                move |_: On<PointerClick>,
                      mut screen: ResMut<UiScreenState>,
                      mut audio: MessageWriter<AudioCueMessage>| {
                    if screen.settings_tab != Some(tab) {
                        screen.settings_tab = Some(tab);
                        screen.dirty = true;
                        audio.write(AudioCueMessage(AudioCue::ButtonClick));
                    }
                },
            )
            .with_children(|button| {
                button.spawn((
                    Text::new(i18n.0.tr(key)),
                    ui_font_bold(18.),
                    TextColor(if active {
                        Color::WHITE
                    } else {
                        palette::INK_DARK
                    }),
                    Pickable::IGNORE,
                ));
            });
        }
    });
}

fn spawn_resolution_card(
    scroll: &mut ChildSpawnerCommands,
    i18n: &LocalizationResource,
    selected: RenderResolution,
) {
    use RenderResolution::*;
    scroll
        .spawn((
            Name::new("ResolutionCard"),
            Node {
                width: percent(100),
                flex_shrink: 0.,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(16)),
                row_gap: px(10),
                border: UiRect::all(px(3)),
                border_radius: BorderRadius::all(px(16)),
                ..default()
            },
            BackgroundColor(palette::CARD_BG),
            BorderColor::all(palette::CARD_BORDER),
        ))
        .with_children(|card| {
            card.spawn((
                Text::new(i18n.0.tr("settings-resolution-title")),
                ui_font_bold(22.),
                TextColor(palette::INK_DARK),
            ));
            card.spawn((
                Text::new(i18n.0.tr("settings-resolution-desc")),
                ui_font(16.),
                TextColor(palette::INK_MUTED),
            ));
            for (value, key) in [
                (Maximum, "settings-resolution-maximum"),
                (High, "settings-resolution-high"),
                (Medium, "settings-resolution-medium"),
                (Low, "settings-resolution-low"),
                (Minimum, "settings-resolution-minimum"),
            ] {
                let active = value == selected;
                let accent = if active {
                    palette::PRIMARY_BTN
                } else {
                    palette::CARD_BORDER
                };
                card.spawn((
                    Name::new(key),
                    Node {
                        width: percent(100),
                        min_height: px(54),
                        flex_shrink: 0.,
                        align_items: AlignItems::Center,
                        column_gap: px(12),
                        padding: UiRect::axes(px(16), px(8)),
                        border: UiRect::all(px(2)),
                        border_radius: BorderRadius::all(px(14)),
                        ..default()
                    },
                    BackgroundColor(if active {
                        palette::PRIMARY_BTN
                    } else {
                        palette::DRUM_BG
                    }),
                    BorderColor::all(accent),
                ))
                .observe(
                    move |_: On<PointerClick>, mut actions: MessageWriter<UiProfileAction>| {
                        actions.write(UiProfileAction::SetResolution(value));
                    },
                )
                .with_children(|row| {
                    let ink = if active {
                        Color::WHITE
                    } else {
                        palette::INK_DARK
                    };
                    row.spawn((
                        Node {
                            width: px(22),
                            height: px(22),
                            flex_shrink: 0.,
                            border_radius: BorderRadius::MAX,
                            border: UiRect::all(px(3)),
                            ..default()
                        },
                        BorderColor::all(if active {
                            Color::WHITE
                        } else {
                            palette::CARD_BORDER
                        }),
                        BackgroundColor(if active {
                            palette::DAY_ACTIVE_BG
                        } else {
                            palette::DRUM_BG
                        }),
                        Pickable::IGNORE,
                    ));
                    row.spawn((
                        Node {
                            flex_grow: 1.,
                            min_width: px(0),
                            ..default()
                        },
                        Text::new(i18n.0.tr(key)),
                        ui_font_bold(19.),
                        TextColor(ink),
                        Pickable::IGNORE,
                    ));
                    row.spawn((
                        Node {
                            flex_shrink: 0.,
                            ..default()
                        },
                        Text::new(format!("{}%", value.percent())),
                        ui_font_bold(19.),
                        TextColor(ink),
                        Pickable::IGNORE,
                    ));
                });
            }
        });
}

struct SettingsMenuItem {
    label_key: &'static str,
    subtitle: String,
    target: ActiveModal,
    accent: Color,
    icon: Option<Handle<Image>>,
}

fn spawn_settings_item(
    scroll: &mut ChildSpawnerCommands,
    i18n: &LocalizationResource,
    item: SettingsMenuItem,
) {
    let item_title = i18n.0.tr(item.label_key);
    let general = item.target != ActiveModal::SceneSelect;
    scroll
        .spawn((
            Name::new(item.label_key),
            SettingsMenuBtn(item.target),
            Node {
                width: Val::Percent(100.0),
                flex_shrink: 0.0,
                padding: UiRect::axes(px(16), px(if general { 14 } else { 10 })),
                border: UiRect::all(Val::Px(3.0)),
                border_radius: BorderRadius::all(Val::Px(16.0)),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(14.0),
                ..default()
            },
            BackgroundColor(palette::CARD_BG),
            BorderColor::all(palette::CARD_BORDER),
        ))
        .observe(on_click_settings_menu)
        .with_children(|row| {
            if let Some(icon) = item.icon {
                row.spawn((
                    ImageNode::new(icon),
                    Node {
                        width: px(48),
                        height: px(48),
                        flex_shrink: 0.,
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
            } else {
                row.spawn((
                    Node {
                        width: px(18),
                        height: px(44),
                        margin: UiRect::horizontal(px(if general { 15 } else { 0 })),
                        flex_shrink: 0.,
                        border_radius: BorderRadius::all(Val::Px(9.0)),
                        ..default()
                    },
                    BackgroundColor(item.accent),
                    Pickable::IGNORE,
                ));
            }
            row.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(3),
                    flex_grow: 1.,
                    min_width: px(0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|info| {
                info.spawn((
                    Text::new(item_title),
                    ui_font_bold(22.),
                    TextColor(palette::INK_DARK),
                    Pickable::IGNORE,
                ));
                info.spawn((
                    Text::new(item.subtitle),
                    ui_font(16.),
                    TextColor(palette::INK_MUTED),
                    Pickable::IGNORE,
                ));
            });
            row.spawn((
                Text::new("›"),
                ui_font_bold(28.),
                TextColor(palette::INK_MUTED),
                Pickable::IGNORE,
            ));
        });
}

fn spawn_general_settings(
    scroll: &mut ChildSpawnerCommands,
    profiles: Option<&ProfileManagerResource>,
    i18n: &LocalizationResource,
    config: &GameConfigResource,
    icons: &UiIcons,
) {
    let current_lang_name = i18n
        .0
        .available_locales()
        .iter()
        .find(|l| l.code == i18n.0.active_locale())
        .map(|l| l.display_name.clone())
        .unwrap_or_else(|| i18n.0.active_locale().to_string());

    let total_stages = config.0.adaptive.stages.len();
    let (stats_subtitle, profile_subtitle, avatar_id) = profiles
        .and_then(|pm| pm.0.active_profile())
        .map(|p| {
            let stats = format!(
                "{}  •  {}/{}  •  {:.0}%",
                p.name,
                p.difficulty.current_stage + 1,
                total_stages,
                p.stats.accuracy() * 100.0
            );
            (stats, p.name.clone(), p.avatar_id.clone())
        })
        .unwrap_or_else(|| {
            let fallback = i18n.0.tr("profile-create");
            (fallback.clone(), fallback, "fox".to_string())
        });

    for item in [
        SettingsMenuItem {
            label_key: "profile-language-label",
            subtitle: current_lang_name,
            target: ActiveModal::Language,
            accent: Color::srgb(0.28, 0.48, 0.80),
            icon: None,
        },
        SettingsMenuItem {
            label_key: "profile-title",
            subtitle: profile_subtitle,
            target: ActiveModal::Profiles,
            accent: Color::srgb(0.62, 0.40, 0.76),
            icon: Some(icons.avatar(&avatar_id)),
        },
        SettingsMenuItem {
            label_key: "profile-stats-title",
            subtitle: stats_subtitle,
            target: ActiveModal::Stats,
            accent: Color::srgb(0.88, 0.60, 0.18),
            icon: None,
        },
    ] {
        spawn_settings_item(scroll, i18n, item);
    }
}

fn spawn_interface_settings(
    scroll: &mut ChildSpawnerCommands,
    registry: &SceneRegistryResource,
    active_scene: &ActiveScene,
    i18n: &LocalizationResource,
    config: &GameConfigResource,
) {
    let current_scene_name = registry
        .0
        .get(&active_scene.current)
        .map(|m| i18n.0.tr(&m.title_i18n_key))
        .unwrap_or_else(|| active_scene.current.as_str().to_string());

    spawn_settings_item(
        scroll,
        i18n,
        SettingsMenuItem {
            label_key: "scene-select-title",
            subtitle: current_scene_name,
            target: ActiveModal::SceneSelect,
            accent: Color::srgb(0.24, 0.62, 0.56),
            icon: None,
        },
    );
    spawn_toggle_card(
        scroll,
        i18n,
        ToggleCardSpec {
            name: "HintsSwitch",
            badge: "?",
            badge_font: 28.,
            title_key: "settings-hints-title",
            desc_key: "settings-hints-desc",
            enabled: config.0.hints_enabled,
            on_toggle: UiProfileAction::SetHintsEnabled,
        },
    );
    spawn_toggle_card(
        scroll,
        i18n,
        ToggleCardSpec {
            name: "RollerSteppersSwitch",
            badge: "±",
            badge_font: 28.,
            title_key: "settings-steppers-title",
            desc_key: "settings-steppers-desc",
            enabled: config.0.roller_steppers_enabled,
            on_toggle: UiProfileAction::SetRollerSteppersEnabled,
        },
    );
    let layout = &config.0.layout;
    spawn_value_card(
        scroll,
        ValueCard {
            unit: "%".into(),
            title: i18n.0.tr("settings-clock-scale-title"),
            description: i18n.0.tr("settings-clock-scale-desc"),
            value: layout.answer_clock_scale_percent,
            min: MIN_ANSWER_CLOCK_SCALE_PERCENT,
            max: MAX_ANSWER_CLOCK_SCALE_PERCENT,
            step: 5,
            choices: &[50, 65, 75, 85, 100, 120],
            target: ValueTargetBtn::ClockScale,
        },
    );
    spawn_value_card(
        scroll,
        ValueCard {
            unit: "%".into(),
            title: i18n.0.tr("settings-panel-width-title"),
            description: i18n.0.tr("settings-panel-width-desc"),
            value: snap_answer_panel_width_percent(layout.answer_panel_width_percent),
            min: MIN_ANSWER_PANEL_WIDTH_PERCENT,
            max: MAX_ANSWER_PANEL_WIDTH_PERCENT,
            step: ANSWER_PANEL_WIDTH_STEP_PERCENT,
            choices: &[20, 25, 30, 35, 40, 45, 50],
            target: ValueTargetBtn::PanelWidth,
        },
    );
    spawn_value_card(
        scroll,
        ValueCard {
            title: i18n.0.tr("settings-spin-title"),
            description: i18n.0.tr("settings-spin-desc"),
            unit: format!(" {}", i18n.0.tr("roller-seconds-short")),
            value: config.0.game_loop.spin_seconds(),
            min: MIN_SPIN_SECONDS,
            max: MAX_SPIN_SECONDS,
            step: 1,
            choices: &[4, 5, 6, 7, 8, 9, 10],
            target: ValueTargetBtn::SpinDuration,
        },
    );
}

fn spawn_fps_counter_card(
    scroll: &mut ChildSpawnerCommands,
    i18n: &LocalizationResource,
    config: &GameConfigResource,
) {
    spawn_toggle_card(
        scroll,
        i18n,
        ToggleCardSpec {
            name: "FpsCounterSwitch",
            badge: "FPS",
            badge_font: 15.,
            title_key: "settings-fps-title",
            desc_key: "settings-fps-desc",
            enabled: config.0.fps_counter_enabled,
            on_toggle: UiProfileAction::SetFpsCounterEnabled,
        },
    );
}

// Keep the lock immediately to the left of Edit when narrow rows wrap.
fn spawn_profile_controls(
    parent: &mut ChildSpawnerCommands,
    profile: &clock_core::Profile,
    icons: &UiIcons,
    edit_lbl: &str,
) {
    parent
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: px(10),
            flex_shrink: 0.,
            ..default()
        })
        .with_children(|row| {
            let id = profile.id;
            let locked = profile.stage_locked;
            let icon = if locked {
                &icons.locked
            } else {
                &icons.unlocked
            };
            row.spawn((
                Name::new(format!("ProfileStageLock_{id}")),
                Node {
                    width: px(44),
                    height: px(44),
                    flex_shrink: 0.,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(px(12)),
                    ..default()
                },
                BackgroundColor(if locked {
                    palette::PRIMARY_BTN
                } else {
                    palette::STEP_BTN_BG
                }),
            ))
            .observe(
                move |_: On<PointerClick>, mut actions: MessageWriter<UiProfileAction>| {
                    actions.write(UiProfileAction::SetStageLocked {
                        id,
                        locked: !locked,
                    });
                },
            )
            .with_child((
                ImageNode::new(icon.clone()),
                Node {
                    width: px(28),
                    height: px(28),
                    ..default()
                },
                Pickable::IGNORE,
            ));

            row.spawn((
                Name::new(format!("ProfileEdit_{id}")),
                ProfileEditBtn(id),
                Node {
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                    border_radius: BorderRadius::all(Val::Px(12.0)),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(palette::PRIMARY_BTN),
            ))
            .observe(on_click_edit_profile)
            .with_children(|btn| {
                btn.spawn((
                    Text::new(edit_lbl),
                    ui_font(15.0),
                    TextColor(Color::WHITE),
                    Pickable::IGNORE,
                ));
            });
        });
}

#[derive(Component)]
struct ProfileList;

#[allow(clippy::too_many_arguments)]
fn build_profiles_modal(
    commands: &mut Commands,
    body: Entity,
    back_target: ActiveModal,
    profiles: Option<&ProfileManagerResource>,
    i18n: &LocalizationResource,
    config: &GameConfigResource,
    icons: &UiIcons,
    position: ScrollPosition,
) {
    let title = i18n.0.tr("profile-title");
    let back = i18n.0.tr("button-back");
    let new_player = i18n.0.tr("profile-create");
    let edit_lbl = i18n.0.tr("button-edit");
    let del_lbl = i18n.0.tr("button-delete");
    let total_stages = config.0.adaptive.stages.len();

    commands.entity(body).with_children(|card| {
        spawn_modal_header(card, &title, &back, back_target);

        let area = spawn_modal_scroll_body(card, |scroll| {
            scroll.spawn((
                Text::new(i18n.0.tr("profile-lock-hint")),
                ui_font(16.0),
                TextColor(palette::INK_MUTED),
                Pickable::IGNORE,
            ));
            if let Some(pm) = profiles {
                let active_id = pm.0.active_profile_id();
                for p in pm.0.profiles() {
                    let is_active = Some(p.id) == active_id;
                    let stage_idx = p.difficulty.current_stage;
                    let can_dec = !p.stage_locked && stage_idx > 0;
                    let can_inc = !p.stage_locked && stage_idx + 1 < total_stages;
                    let stage_label = format!("{}/{}", stage_idx + 1, total_stages);
                    let correct_str = i18n.0.format_correct_answers(p.stats.total_correct);

                    scroll
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                flex_shrink: 0.0,
                                padding: UiRect::all(Val::Px(12.0)),
                                border: UiRect::all(Val::Px(3.0)),
                                border_radius: BorderRadius::all(Val::Px(16.0)),
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::SpaceBetween,
                                flex_wrap: FlexWrap::Wrap,
                                row_gap: px(8),
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(10.0),
                                ..default()
                            },
                            BackgroundColor(if is_active {
                                palette::DAY_ACTIVE_BG
                            } else {
                                palette::CARD_BG
                            }),
                            BorderColor::all(if is_active {
                                palette::DAY_ACTIVE_BORDER
                            } else {
                                palette::CARD_BORDER
                            }),
                        ))
                        .with_children(|row| {
                            row.spawn((
                                ProfileSelectBtn(p.id),
                                Node {
                                    flex_grow: 1.0,
                                    flex_basis: px(172),
                                    min_width: px(172),
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(10.0),
                                    ..default()
                                },
                            ))
                            .observe(on_click_select_profile)
                            .with_children(|info| {
                                info.spawn((
                                    ImageNode::new(icons.avatar(&p.avatar_id)),
                                    Node {
                                        width: Val::Px(44.0),
                                        height: Val::Px(44.0),
                                        flex_shrink: 0.0,
                                        ..default()
                                    },
                                    Pickable::IGNORE,
                                ));
                                info.spawn((
                                    Node {
                                        flex_direction: FlexDirection::Column,
                                        min_width: Val::Px(0.0),
                                        flex_shrink: 1.0,
                                        row_gap: Val::Px(2.0),
                                        ..default()
                                    },
                                    Pickable::IGNORE,
                                ))
                                .with_children(|txt| {
                                    txt.spawn((
                                        Text::new(p.name.clone()),
                                        TextLayout::linebreak(
                                            bevy::text::LineBreak::WordOrCharacter,
                                        ),
                                        ui_font(20.0),
                                        TextColor(palette::INK_DARK),
                                        Pickable::IGNORE,
                                    ));
                                    txt.spawn((
                                        Text::new(correct_str),
                                        ui_font(14.0),
                                        TextColor(palette::INK_MUTED),
                                        Pickable::IGNORE,
                                    ));
                                });
                            });

                            // Player difficulty level stepper: [ − ] 3/20 [ + ]
                            row.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(4.0),
                                flex_shrink: 0.0,
                                ..default()
                            })
                            .with_children(|lvl| {
                                let step_btn =
                                    |parent: &mut ChildSpawnerCommands,
                                     name: String,
                                     label: &'static str,
                                     delta: i32,
                                     enabled: bool| {
                                        let bg = if enabled {
                                            palette::STEP_BTN_BG
                                        } else {
                                            Color::srgba(0.88, 0.84, 0.76, 0.55)
                                        };
                                        let ink = if enabled {
                                            palette::INK_DARK
                                        } else {
                                            Color::srgba(0.45, 0.43, 0.40, 0.55)
                                        };
                                        parent
                                            .spawn((
                                                Name::new(name),
                                                ProfileStageStepBtn {
                                                    profile_id: p.id,
                                                    delta,
                                                },
                                                Node {
                                                    width: Val::Px(34.0),
                                                    height: Val::Px(34.0),
                                                    border: UiRect::all(Val::Px(2.0)),
                                                    border_radius: BorderRadius::all(Val::Px(10.0)),
                                                    justify_content: JustifyContent::Center,
                                                    align_items: AlignItems::Center,
                                                    ..default()
                                                },
                                                BackgroundColor(bg),
                                                BorderColor::all(palette::CARD_BORDER),
                                            ))
                                            .observe(on_click_profile_stage_step)
                                            .with_children(|btn| {
                                                btn.spawn((
                                                    Text::new(label),
                                                    ui_font_bold(20.0),
                                                    TextColor(ink),
                                                    Pickable::IGNORE,
                                                ));
                                            });
                                    };

                                step_btn(
                                    lvl,
                                    format!("ProfileStageDec_{}", p.id),
                                    "−",
                                    -1,
                                    can_dec,
                                );
                                lvl.spawn((
                                    Node {
                                        min_width: Val::Px(48.0),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        padding: UiRect::axes(Val::Px(4.0), Val::Px(2.0)),
                                        ..default()
                                    },
                                    Pickable::IGNORE,
                                ))
                                .with_child((
                                    Text::new(stage_label),
                                    ui_font_bold(16.0),
                                    TextColor(palette::INK_DARK),
                                    Pickable::IGNORE,
                                ));
                                step_btn(lvl, format!("ProfileStageInc_{}", p.id), "+", 1, can_inc);
                            });

                            spawn_profile_controls(row, p, icons, &edit_lbl);
                            row.spawn((
                                ProfileDeleteBtn(p.id),
                                Node {
                                    padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                                    border_radius: BorderRadius::all(Val::Px(12.0)),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                                BackgroundColor(palette::DANGER_BTN),
                            ))
                            .observe(on_click_delete_profile)
                            .with_children(|btn| {
                                btn.spawn((
                                    Text::new(del_lbl.clone()),
                                    ui_font(15.0),
                                    TextColor(Color::WHITE),
                                    Pickable::IGNORE,
                                ));
                            });
                        });
                }
            }

            scroll
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_shrink: 0.0,
                        padding: UiRect::axes(Val::Px(20.0), Val::Px(14.0)),
                        border_radius: BorderRadius::all(Val::Px(16.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(palette::ANSWER_BTN_BG),
                ))
                .observe(|_t: On<PointerClick>, mut s: ResMut<UiScreenState>| {
                    s.open_create_profile();
                })
                .with_children(|btn| {
                    btn.spawn((
                        Text::new(format!("+ {new_player}")),
                        ui_font(20.0),
                        TextColor(Color::WHITE),
                        Pickable::IGNORE,
                    ));
                });
        });
        card.commands().entity(area).insert((ProfileList, position));
    });
}

fn build_profile_editor_modal(
    commands: &mut Commands,
    body: Entity,
    form: &ProfileEditorForm,
    i18n: &LocalizationResource,
    icons: &UiIcons,
) {
    let title = if form.editing_id.is_some() {
        i18n.0.tr("profile-edit")
    } else {
        i18n.0.tr("profile-create")
    };
    let cancel_lbl = i18n.0.tr("button-cancel");
    let save_lbl = i18n.0.tr("button-save");
    let name_lbl = i18n.0.tr("profile-name-label");
    let avatar_lbl = i18n.0.tr("profile-avatar-label");

    commands.entity(body).with_children(|card| {
        spawn_modal_header(card, &title, &cancel_lbl, ActiveModal::None);

        // Name input field (live keyboard input + cursor caret).
        card.spawn((
            Text::new(name_lbl),
            ui_font(17.0),
            TextColor(palette::INK_MUTED),
        ));
        let mut name_box = card.spawn((
            Node {
                width: Val::Percent(100.0),
                min_height: Val::Px(54.0),
                padding: UiRect::axes(Val::Px(16.0), Val::Px(12.0)),
                border: UiRect::all(Val::Px(3.0)),
                border_radius: BorderRadius::all(Val::Px(14.0)),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::WHITE),
            BorderColor::all(palette::PRIMARY_BTN),
        ));
        #[cfg(target_arch = "wasm32")]
        name_box.observe(on_click_web_name_input);
        name_box.with_children(|input_box| {
            input_box.spawn((
                Text::new(format!("{}|", form.name)),
                ui_font(24.0),
                TextColor(palette::INK_DARK),
                Pickable::IGNORE,
            ));
        });

        // Quick-pick child-friendly name chips for mouse-only creation.
        card.spawn(Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(8.0),
            row_gap: Val::Px(8.0),
            ..default()
        })
        .with_children(|chips| {
            let suggestions = i18n.0.tr("profile-name-suggestions");
            for preset in suggestions
                .split(',')
                .map(str::trim)
                .filter(|name| !name.is_empty())
            {
                chips
                    .spawn((
                        QuickNameBtn(preset.to_string()),
                        Node {
                            padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                            border_radius: BorderRadius::all(Val::Px(12.0)),
                            ..default()
                        },
                        BackgroundColor(palette::STEP_BTN_BG),
                    ))
                    .observe(on_click_quick_name)
                    .with_children(|chip| {
                        chip.spawn((
                            Text::new(preset),
                            ui_font(15.0),
                            TextColor(palette::INK_DARK),
                            Pickable::IGNORE,
                        ));
                    });
            }
        });

        // Procedural animal avatar picker.
        card.spawn((
            Text::new(avatar_lbl),
            ui_font(17.0),
            TextColor(palette::INK_MUTED),
        ));
        card.spawn(Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(12.0),
            row_gap: Val::Px(12.0),
            ..default()
        })
        .with_children(|grid| {
            for &avatar_id in DEFAULT_AVATARS {
                let selected = form.avatar_id == avatar_id;
                grid.spawn((
                    AvatarChoiceBtn(avatar_id.to_string()),
                    Node {
                        padding: UiRect::all(Val::Px(6.0)),
                        border: UiRect::all(Val::Px(if selected { 4.0 } else { 2.0 })),
                        border_radius: BorderRadius::all(Val::Px(36.0)),
                        ..default()
                    },
                    BackgroundColor(if selected {
                        palette::DAY_ACTIVE_BG
                    } else {
                        palette::CARD_BG
                    }),
                    BorderColor::all(if selected {
                        palette::DAY_ACTIVE_BORDER
                    } else {
                        palette::CARD_BORDER
                    }),
                ))
                .observe(on_click_avatar_choice)
                .with_children(|cell| {
                    cell.spawn((
                        ImageNode::new(icons.avatar(avatar_id)),
                        Node {
                            width: Val::Px(54.0),
                            height: Val::Px(54.0),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ));
                });
            }
        });

        if let Some(ref err) = form.error_text {
            card.spawn((
                Text::new(err.clone()),
                ui_font(16.0),
                TextColor(palette::DANGER_BTN),
            ));
        }

        // Save button.
        card.spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(20.0), Val::Px(14.0)),
                border_radius: BorderRadius::all(Val::Px(16.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(palette::ANSWER_BTN_BG),
        ))
        .observe(
            |_t: On<PointerClick>, mut actions: MessageWriter<UiProfileAction>| {
                actions.write(UiProfileAction::SaveEditorForm);
            },
        )
        .with_children(|btn| {
            btn.spawn((
                Text::new(save_lbl),
                ui_font(22.0),
                TextColor(Color::WHITE),
                Pickable::IGNORE,
            ));
        });
    });
}

fn build_stats_modal(
    commands: &mut Commands,
    body: Entity,
    profiles: Option<&ProfileManagerResource>,
    i18n: &LocalizationResource,
    config: &GameConfigResource,
    icons: &UiIcons,
) {
    let title = i18n.0.tr("profile-stats-title");
    let back = i18n.0.tr("button-back");
    let total_stages = config.0.adaptive.stages.len();

    commands.entity(body).with_children(|card| {
        spawn_modal_header(card, &title, &back, ActiveModal::Settings);

        let Some(profile) = profiles.and_then(|pm| pm.0.active_profile()) else {
            card.spawn((
                Text::new(i18n.0.tr("profile-create")),
                ui_font(20.0),
                TextColor(palette::INK_MUTED),
            ));
            return;
        };

        spawn_modal_scroll_body(card, |scroll| {
            scroll
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_shrink: 0.0,
                        padding: UiRect::all(Val::Px(14.0)),
                        border_radius: BorderRadius::all(Val::Px(16.0)),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(14.0),
                        ..default()
                    },
                    BackgroundColor(palette::CARD_BG),
                ))
                .with_children(|row| {
                    row.spawn((
                        ImageNode::new(icons.avatar(&profile.avatar_id)),
                        Node {
                            width: Val::Px(56.0),
                            height: Val::Px(56.0),
                            ..default()
                        },
                    ));
                    row.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        ..default()
                    })
                    .with_children(|info| {
                        info.spawn((
                            Text::new(profile.name.clone()),
                            ui_font(24.0),
                            TextColor(palette::INK_DARK),
                        ));
                        info.spawn((
                            Text::new(format!(
                                "{}/{}  •  {:.0}%",
                                profile.difficulty.current_stage + 1,
                                total_stages,
                                profile.stats.accuracy() * 100.0
                            )),
                            ui_font(17.0),
                            TextColor(palette::INK_MUTED),
                        ));
                    });
                });

            let kpis = [
                (
                    i18n.0.format_correct_answers(profile.stats.total_correct),
                    palette::SUCCESS_BG,
                    palette::SUCCESS_BORDER,
                ),
                (
                    i18n.0.format_wrong_answers(profile.stats.total_wrong),
                    palette::CORRECTION_BG,
                    palette::CORRECTION_BORDER,
                ),
                (
                    i18n.0.format_streak(u64::from(profile.stats.best_streak)),
                    palette::DAY_ACTIVE_BG,
                    palette::DAY_ACTIVE_BORDER,
                ),
            ];

            scroll
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_shrink: 0.0,
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|row| {
                    for (label, bg, border) in kpis {
                        row.spawn((
                            Node {
                                flex_grow: 1.0,
                                padding: UiRect::all(Val::Px(14.0)),
                                border: UiRect::all(Val::Px(2.0)),
                                border_radius: BorderRadius::all(Val::Px(14.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(bg),
                            BorderColor::all(border),
                        ))
                        .with_children(|cell| {
                            cell.spawn((
                                Text::new(label),
                                ui_font(17.0),
                                TextColor(palette::INK_DARK),
                            ));
                        });
                    }
                });

            for (&stage_idx, st) in &profile.stats.per_stage {
                let line = format!(
                    "#{}  ✓ {}   ✗ {}   ({:.0}%)",
                    stage_idx + 1,
                    st.correct,
                    st.wrong,
                    st.accuracy() * 100.0
                );
                scroll
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            flex_shrink: 0.0,
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                            border_radius: BorderRadius::all(Val::Px(10.0)),
                            ..default()
                        },
                        BackgroundColor(palette::CARD_BG),
                    ))
                    .with_children(|row| {
                        row.spawn((Text::new(line), ui_font(16.0), TextColor(palette::INK_DARK)));
                    });
            }
        });
    });
}

fn build_language_modal(commands: &mut Commands, body: Entity, i18n: &LocalizationResource) {
    let title = i18n.0.tr("profile-language-label");
    let back = i18n.0.tr("button-back");
    let active = i18n.0.active_locale().to_string();

    commands.entity(body).with_children(|card| {
        spawn_modal_header(card, &title, &back, ActiveModal::Settings);

        spawn_modal_scroll_body(card, |scroll| {
            scroll
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_shrink: 0.0,
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(10.0),
                    row_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|grid| {
                    for loc in i18n.0.available_locales() {
                        let selected = loc.code == active;
                        grid.spawn((
                            LanguageChoiceBtn(loc.code.clone()),
                            Node {
                                min_width: Val::Px(180.0),
                                flex_grow: 1.0,
                                padding: UiRect::axes(Val::Px(16.0), Val::Px(14.0)),
                                border: UiRect::all(Val::Px(3.0)),
                                border_radius: BorderRadius::all(Val::Px(14.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(if selected {
                                palette::DAY_ACTIVE_BG
                            } else {
                                palette::CARD_BG
                            }),
                            BorderColor::all(if selected {
                                palette::DAY_ACTIVE_BORDER
                            } else {
                                palette::CARD_BORDER
                            }),
                        ))
                        .observe(on_click_language_choice)
                        .with_children(|btn| {
                            btn.spawn((
                                Text::new(loc.display_name.clone()),
                                ui_font(20.0),
                                TextColor(palette::INK_DARK),
                                Pickable::IGNORE,
                            ));
                        });
                    }
                });
        });
    });
}

fn build_scene_select_modal(
    commands: &mut Commands,
    body: Entity,
    registry: &SceneRegistryResource,
    active_scene: &ActiveScene,
    i18n: &LocalizationResource,
) {
    let title = i18n.0.tr("scene-select-title");
    let back = i18n.0.tr("button-back");

    commands.entity(body).with_children(|card| {
        spawn_modal_header(card, &title, &back, ActiveModal::Settings);

        spawn_modal_scroll_body(card, |scroll| {
            for meta in registry.0.iter() {
                let selected = meta.id == active_scene.current;
                let scene_title = i18n.0.tr(&meta.title_i18n_key);
                let scene_desc = i18n.0.tr(&meta.description_i18n_key);
                let [r, g, b] = meta.accent_rgb;

                scroll
                    .spawn((
                        SceneChoiceBtn(meta.id.clone()),
                        Node {
                            width: Val::Percent(100.0),
                            flex_shrink: 0.0,
                            padding: UiRect::axes(Val::Px(16.0), Val::Px(13.0)),
                            border: UiRect::all(Val::Px(3.0)),
                            border_radius: BorderRadius::all(Val::Px(16.0)),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(14.0),
                            ..default()
                        },
                        BackgroundColor(if selected {
                            palette::DAY_ACTIVE_BG
                        } else {
                            palette::CARD_BG
                        }),
                        BorderColor::all(if selected {
                            palette::DAY_ACTIVE_BORDER
                        } else {
                            palette::CARD_BORDER
                        }),
                    ))
                    .observe(on_click_scene_choice)
                    .with_children(|row| {
                        row.spawn((
                            Node {
                                width: Val::Px(24.0),
                                height: Val::Px(42.0),
                                flex_shrink: 0.0,
                                border_radius: BorderRadius::all(Val::Px(10.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(r, g, b)),
                            Pickable::IGNORE,
                        ));
                        row.spawn((
                            Node {
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(3.0),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ))
                        .with_children(|info| {
                            info.spawn((
                                Text::new(scene_title),
                                ui_font(21.0),
                                TextColor(palette::INK_DARK),
                                Pickable::IGNORE,
                            ));
                            info.spawn((
                                Text::new(scene_desc),
                                ui_font(14.5),
                                TextColor(palette::INK_MUTED),
                                Pickable::IGNORE,
                            ));
                        });
                    });
            }
        });
    });
}

// ---------------------------------------------------------------------------
// Modal Click & Scroll Observers
// ---------------------------------------------------------------------------

fn on_scroll_modal_card(
    mut trigger: On<PointerScroll>,
    mut scroll_q: Query<(&mut ScrollPosition, &ComputedNode), With<ModalScrollArea>>,
) {
    trigger.propagate(false);
    let delta_px = match trigger.unit {
        MouseScrollUnit::Line => -trigger.y * 42.0,
        MouseScrollUnit::Pixel => -trigger.y,
    };
    scroll_modal_by(&mut scroll_q, delta_px);
}

fn on_drag_modal_scroll(
    trigger: On<PointerDrag>,
    mut scroll_q: Query<(&mut ScrollPosition, &ComputedNode), With<ModalScrollArea>>,
) {
    scroll_modal_by(&mut scroll_q, -trigger.delta.y);
}

fn on_drag_scrollbar(
    trigger: On<PointerDrag>,
    mut scroll_q: Query<(&mut ScrollPosition, &ComputedNode), With<ModalScrollArea>>,
) {
    if let Ok((mut pos, computed)) = scroll_q.single_mut() {
        let inv = computed.inverse_scale_factor;
        let viewport_h = (computed.size.y * inv).max(1.0);
        let content_h = computed.content_size.y * inv;
        let max_y = (content_h - viewport_h).max(0.0);
        if max_y > 1.0 {
            let usable = (viewport_h - 4.0).max(16.0);
            let thumb_h = ((viewport_h / content_h) * usable).clamp(32.0, usable);
            let travel = (usable - thumb_h).max(1.0);
            let delta_scroll = trigger.delta.y * (max_y / travel);
            pos.0.y = (pos.0.y + delta_scroll).clamp(0.0, max_y);
        }
    }
}

fn on_hover_scrollbar(
    _trigger: On<PointerOver>,
    mut thumb_q: Query<&mut BackgroundColor, With<ModalScrollbarThumb>>,
) {
    if let Ok(mut bg) = thumb_q.single_mut() {
        bg.0 = palette::SCROLLBAR_THUMB_HOVER;
    }
}

fn on_out_scrollbar(
    _trigger: On<PointerOut>,
    mut thumb_q: Query<&mut BackgroundColor, With<ModalScrollbarThumb>>,
) {
    if let Ok(mut bg) = thumb_q.single_mut() {
        bg.0 = palette::SCROLLBAR_THUMB;
    }
}

fn on_click_select_profile(
    trigger: On<PointerClick>,
    q: Query<&ProfileSelectBtn>,
    mut actions: MessageWriter<UiProfileAction>,
) {
    if let Ok(btn) = q.get(trigger.entity) {
        actions.write(UiProfileAction::SelectProfile(btn.0));
    }
}

fn on_click_edit_profile(
    trigger: On<PointerClick>,
    q: Query<&ProfileEditBtn>,
    profiles: Option<Res<ProfileManagerResource>>,
    mut screen: ResMut<UiScreenState>,
) {
    if let Ok(btn) = q.get(trigger.entity)
        && let Some(pm) = profiles
        && let Some(p) = pm.0.profiles().iter().find(|p| p.id == btn.0)
    {
        screen.open_edit_profile(
            p.id,
            p.name.clone(),
            p.avatar_id.clone(),
            p.preferred_language.clone(),
        );
    }
}

fn on_click_delete_profile(
    trigger: On<PointerClick>,
    q: Query<&ProfileDeleteBtn>,
    mut actions: MessageWriter<UiProfileAction>,
) {
    if let Ok(btn) = q.get(trigger.entity) {
        actions.write(UiProfileAction::DeleteProfile(btn.0));
    }
}

fn on_click_profile_stage_step(
    trigger: On<PointerClick>,
    q: Query<&ProfileStageStepBtn>,
    mut actions: MessageWriter<UiProfileAction>,
) {
    if let Ok(btn) = q.get(trigger.entity) {
        actions.write(UiProfileAction::AdjustProfileStage {
            id: btn.profile_id,
            delta: btn.delta,
        });
    }
}

fn on_click_avatar_choice(
    trigger: On<PointerClick>,
    q: Query<&AvatarChoiceBtn>,
    mut screen: ResMut<UiScreenState>,
) {
    if let Ok(btn) = q.get(trigger.entity) {
        screen.editor.avatar_id = btn.0.clone();
        screen.dirty = true;
    }
}

fn on_click_quick_name(
    trigger: On<PointerClick>,
    q: Query<&QuickNameBtn>,
    mut screen: ResMut<UiScreenState>,
) {
    if let Ok(btn) = q.get(trigger.entity) {
        screen.editor.name = btn.0.clone();
        screen.editor.error_text = None;
        screen.dirty = true;
    }
}

fn on_click_language_choice(
    trigger: On<PointerClick>,
    q: Query<&LanguageChoiceBtn>,
    mut actions: MessageWriter<UiProfileAction>,
) {
    if let Ok(btn) = q.get(trigger.entity) {
        actions.write(UiProfileAction::SetLanguage(btn.0.clone()));
    }
}

fn on_click_scene_choice(
    trigger: On<PointerClick>,
    q: Query<&SceneChoiceBtn>,
    mut actions: MessageWriter<UiProfileAction>,
) {
    if let Ok(btn) = q.get(trigger.entity) {
        actions.write(UiProfileAction::SelectScene(btn.0.clone()));
    }
}

fn on_click_settings_menu(
    trigger: On<PointerClick>,
    q: Query<&SettingsMenuBtn>,
    mut screen: ResMut<UiScreenState>,
    mut audio: MessageWriter<AudioCueMessage>,
) {
    if let Ok(btn) = q.get(trigger.entity) {
        audio.write(AudioCueMessage(AudioCue::ButtonClick));
        screen.open_modal(btn.0);
    }
}

fn on_click_modal_back(
    trigger: On<PointerClick>,
    q: Query<&ModalBackTarget>,
    mut screen: ResMut<UiScreenState>,
    mut audio: MessageWriter<AudioCueMessage>,
) {
    if let Ok(target) = q.get(trigger.entity) {
        audio.write(AudioCueMessage(AudioCue::ButtonClick));
        if target.0 == ActiveModal::None {
            screen.close();
        } else {
            screen.open_modal(target.0);
        }
    }
}

fn on_click_value(
    trigger: On<PointerClick>,
    q: Query<&ValueTargetBtn>,
    mut actions: MessageWriter<UiProfileAction>,
) {
    if let Ok(btn) = q.get(trigger.entity) {
        actions.write(match *btn {
            ValueTargetBtn::ClockScale(value) => UiProfileAction::SetAnswerClockScale(value),
            ValueTargetBtn::SpinDuration(seconds) => UiProfileAction::SetSpinDuration(seconds),
            ValueTargetBtn::PanelWidth(value) => UiProfileAction::SetAnswerPanelWidth(value),
        });
    }
}

#[cfg(target_arch = "wasm32")]
fn on_click_web_name_input(
    _trigger: On<PointerClick>,
    screen: Res<UiScreenState>,
    i18n: Res<LocalizationResource>,
) {
    let label = i18n.0.tr("profile-name-label");
    let done = i18n.0.tr("button-save");
    crate::web_bridge::open_name_input(&screen.editor.name, &label, &done);
}

#[cfg(target_arch = "wasm32")]
fn sync_web_modal_bridge(
    mut screen: ResMut<UiScreenState>,
    i18n: Res<LocalizationResource>,
    mut last_locale: Local<String>,
    mut was_in_editor: Local<bool>,
) {
    let active_locale = i18n.0.active_locale();
    if *last_locale != active_locale {
        *last_locale = active_locale.to_string();
        crate::web_bridge::set_html_language(active_locale);
    }

    let in_editor = screen.active_modal == ActiveModal::ProfileEditor;
    if *was_in_editor && !in_editor {
        crate::web_bridge::close_name_input();
    }
    *was_in_editor = in_editor;

    if in_editor && let Some((text, _committed)) = crate::web_bridge::consume_name_input() {
        let trimmed: String = text
            .chars()
            .filter(|ch| !ch.is_control())
            .take(40)
            .collect();
        if screen.editor.name != trimmed {
            screen.editor.name = trimmed;
            screen.editor.error_text = None;
            screen.dirty = true;
        }
    }
}
