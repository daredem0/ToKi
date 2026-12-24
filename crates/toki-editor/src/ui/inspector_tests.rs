use super::{
    AiBehavior, AiConfig, EntityPropertyDraft, InspectorSystem, MovementProfile,
    MultiEntityBatchEdit, RuleActionKind, RuleConditionKind, RuleTriggerKind,
};
use crate::project::{Project, ProjectSettingsDraft};
use crate::ui::EditorUI;
use glam::{IVec2, UVec2};
use std::fs;
use toki_core::animation::AnimationState;
use toki_core::collision::CollisionBox;
use toki_core::entity::{
    build_decoration_entity, decoration_collision_box, AiComponent, CombatComponent, ControlRole,
    DecorationSpec, EntityKind, EntityManager, EntityRendering, EntityStats, MovementComponent,
    MovementSoundTrigger, OptionalEntityComponents, PickupDef, StaticObjectRenderDef, StoredEntity,
    ATTACK_POWER_STAT_ID, HEALTH_STAT_ID,
};
use toki_core::menu::{MenuItemDefinition, MenuScreenDefinition, UiAction};
use toki_core::rules::{
    Rule, RuleAction, RuleCondition, RuleKey, RuleSet, RuleSoundChannel, RuleSpawnEntityType,
    RuleTarget, RuleTrigger, RuleVec2IntSource,
};
use toki_core::scene::{SceneAnchor, SceneAnchorKind};
use toki_core::Scene;

fn sample_entity_with_id(id: u32) -> toki_core::entity::StoredEntity {
    let mut manager = EntityManager::new();
    let spawned_id = manager.spawn_entity(
        EntityKind::Npc,
        IVec2::new(10, 20),
        UVec2::new(16, 16),
        EntityRendering {
            visible: true,
            has_shadow: true,
            has_drop_shadow: false,
            palette_override: None,
            animation_controller: None,
            static_object_render: None,
            grounding: Default::default(),
            render_layer: 1,
        },
        true,
        true,
        OptionalEntityComponents {
            movement: Some(MovementComponent {
                speed: 3.0,
                movement_profile: MovementProfile::LegacyDefault,
                can_move: true,
            }),
            ai: Some(AiComponent {
                ai_config: AiConfig::from_legacy_behavior(AiBehavior::Wander),
            }),
            combat: Some(CombatComponent {
                health: Some(25),
                stats: EntityStats::from_legacy_health(Some(25)),
            }),
            ..Default::default()
        },
    );
    let mut stored = manager
        .stored_entity(spawned_id)
        .expect("missing spawned entity");
    stored.entity.id = id;
    stored.entity.category = "creature".to_string();
    stored.entity.control_role = ControlRole::None;
    stored.entity.collision_box = Some(CollisionBox::new(
        IVec2::new(0, 0),
        UVec2::new(16, 16),
        false,
    ));
    stored
}

fn sample_rule(id: &str) -> Rule {
    Rule {
        id: id.to_string(),
        enabled: true,
        priority: 0,
        once: false,
        log_enabled: false,
        trigger: RuleTrigger::OnUpdate,
        conditions: vec![RuleCondition::Always],
        actions: vec![RuleAction::PlaySound {
            channel: RuleSoundChannel::Movement,
            sound_id: "sfx_step".to_string(),
        }],
    }
}

#[test]
fn apply_entity_property_draft_clamps_and_sets_values() {
    let mut entity = sample_entity_with_id(1);
    let mut draft = EntityPropertyDraft::from_entity(&entity);
    draft.position_x = 100;
    draft.position_y = 200;
    draft.size_x = 0;
    draft.size_y = -5;
    draft.visible = false;
    draft.has_shadow = false;
    draft.active = false;
    draft.solid = false;
    draft.components.can_move = false;
    draft.control_role = ControlRole::PlayerCharacter;
    draft.components.ai_config = AiConfig::default();
    draft.components.movement_profile = MovementProfile::PlayerWasd;
    draft.movement_sound_trigger = MovementSoundTrigger::AnimationLoop;
    draft.footstep_trigger_distance = -5.0;
    draft.movement_sound = "sfx_custom_step".to_string();
    draft.components.has_inventory = true;
    draft.components.speed = -10.0;
    draft.render_layer = 8;
    draft.persistent_across_saves = true;
    draft.components.combat.health_enabled = true;
    draft.components.combat.health_value = -4;
    draft.components.combat.attack_power_enabled = true;
    draft.components.combat.attack_power_value = 12;
    draft.collision.enabled = true;
    draft.collision.offset_x = 3;
    draft.collision.offset_y = -2;
    draft.collision.size_x = 0;
    draft.collision.size_y = -7;
    draft.collision.trigger = true;

    let changed = InspectorSystem::apply_entity_property_draft(&mut entity, &draft);

    assert!(changed);
    assert_eq!(entity.entity.position, IVec2::new(100, 200));
    assert_eq!(entity.entity.size, UVec2::new(1, 1));
    assert!(!entity.entity.rendering.visible);
    assert!(!entity.entity.rendering.has_shadow);
    assert!(!entity.entity.active);
    assert!(!entity.entity.solid);
    assert!(
        !entity
            .components
            .movement
            .as_ref()
            .expect("movement should still exist")
            .can_move
    );
    assert_eq!(entity.entity.control_role, ControlRole::PlayerCharacter);
    assert!(
        entity.components.ai.is_some(),
        "existing AI component should be preserved when the draft still represents that capability"
    );
    assert_eq!(
        entity
            .components
            .movement
            .as_ref()
            .expect("movement should still exist")
            .movement_profile,
        MovementProfile::PlayerWasd
    );
    assert_eq!(
        entity.entity.audio.movement_sound_trigger,
        MovementSoundTrigger::AnimationLoop
    );
    assert_eq!(entity.entity.audio.footstep_trigger_distance, 0.0);
    assert_eq!(
        entity.entity.audio.movement_sound.as_deref(),
        Some("sfx_custom_step")
    );
    assert!(entity.components.inventory.is_some());
    assert_eq!(
        entity
            .components
            .movement
            .as_ref()
            .expect("movement should still exist")
            .speed,
        0.0
    );
    assert_eq!(entity.entity.rendering.render_layer, 8);
    assert!(entity.entity.persistent_across_saves);
    assert_eq!(
        entity
            .components
            .combat
            .as_ref()
            .and_then(|combat| combat.health),
        Some(0)
    );
    assert_eq!(
        entity
            .components
            .combat
            .as_ref()
            .and_then(|combat| combat.current_stat(HEALTH_STAT_ID)),
        Some(0)
    );
    assert_eq!(
        entity
            .components
            .combat
            .as_ref()
            .and_then(|combat| combat.current_stat(ATTACK_POWER_STAT_ID)),
        Some(12)
    );

    let collision = entity
        .entity
        .collision_box
        .as_ref()
        .expect("collision should be enabled");
    assert_eq!(collision.offset, IVec2::new(3, -2));
    assert_eq!(collision.size, UVec2::new(1, 1));
    assert!(collision.trigger);
}

#[test]
fn apply_entity_property_draft_to_definition_updates_has_shadow() {
    let mut definition = toki_core::entity::EntityDefinition {
        name: "shadow_test".to_string().into(),
        display_name: "Shadow Test".to_string(),
        description: String::new(),
        rendering: toki_core::entity::RenderingDef {
            size: [16, 16],
            render_layer: 0,
            visible: true,
            has_shadow: true,
            has_drop_shadow: false,
            palette_override: None,
            static_object: None,
            grounding: Default::default(),
        },
        solid: true,
        active: true,
        components: toki_core::entity::ComponentsDef {
            movement: Some(MovementComponent {
                speed: 1.0,
                movement_profile: MovementProfile::default(),
                can_move: true,
            }),
            ..Default::default()
        },
        collision: toki_core::entity::CollisionDef {
            enabled: false,
            offset: [0, 0],
            size: [16, 16],
            trigger: false,
        },
        audio: toki_core::entity::AudioDef {
            cues: None,
            footstep_trigger_distance: 0.0,
            hearing_radius: 192,
            movement_sound_trigger: MovementSoundTrigger::Distance,
            movement_sound: String::new(),
            collision_sound: None,
        },
        animations: toki_core::entity::AnimationsDef {
            atlas_name: String::new(),
            clips: vec![],
            default_state: "idle".to_string(),
        },
        category: "npc".to_string(),
        tags: vec![],
    };
    let mut draft = EntityPropertyDraft::from_entity_definition(&definition);
    draft.has_shadow = false;

    let changed =
        InspectorSystem::apply_entity_property_draft_to_definition(&mut definition, &draft);

    assert!(changed);
    assert!(!definition.rendering.has_shadow);
}

#[test]
fn apply_entity_property_draft_to_definition_updates_static_object_render() {
    let mut definition = toki_core::entity::EntityDefinition {
        name: "decor".to_string().into(),
        display_name: "Decor".to_string(),
        description: String::new(),
        rendering: toki_core::entity::RenderingDef {
            size: [16, 16],
            render_layer: 0,
            visible: true,
            has_shadow: true,
            has_drop_shadow: false,
            palette_override: None,
            static_object: None,
            grounding: Default::default(),
        },
        solid: true,
        active: true,
        components: toki_core::entity::ComponentsDef::default(),
        collision: toki_core::entity::CollisionDef {
            enabled: false,
            offset: [0, 0],
            size: [16, 16],
            trigger: false,
        },
        audio: toki_core::entity::AudioDef {
            cues: None,
            footstep_trigger_distance: 0.0,
            hearing_radius: 0,
            movement_sound_trigger: MovementSoundTrigger::Distance,
            movement_sound: String::new(),
            collision_sound: None,
        },
        animations: toki_core::entity::AnimationsDef {
            atlas_name: String::new(),
            clips: vec![],
            default_state: "idle".to_string(),
        },
        category: "decoration".to_string(),
        tags: vec![],
    };
    let mut draft = EntityPropertyDraft::from_entity_definition(&definition);
    draft.static_object_sheet = Some("fauna".to_string());
    draft.static_object_name = Some("flower".to_string());

    let changed =
        InspectorSystem::apply_entity_property_draft_to_definition(&mut definition, &draft);

    assert!(changed);
    assert_eq!(
        definition.rendering.static_object,
        Some(StaticObjectRenderDef {
            sheet: "fauna".to_string(),
            object_name: "flower".to_string(),
        })
    );
}

#[test]
fn apply_entity_property_draft_disables_health_and_collision() {
    let mut entity = sample_entity_with_id(1);
    entity
        .components
        .combat
        .as_mut()
        .expect("combat should exist")
        .stats
        .ensure_stat(ATTACK_POWER_STAT_ID, 9);
    let mut draft = EntityPropertyDraft::from_entity(&entity);
    draft.components.combat.health_enabled = false;
    draft.components.combat.attack_power_enabled = false;
    draft.collision.enabled = false;

    let changed = InspectorSystem::apply_entity_property_draft(&mut entity, &draft);

    assert!(changed);
    assert!(entity
        .components
        .combat
        .as_ref()
        .is_none_or(|combat| combat.health.is_none()));
    assert_eq!(
        entity
            .components
            .combat
            .as_ref()
            .and_then(|combat| combat.current_stat(HEALTH_STAT_ID)),
        None
    );
    assert_eq!(
        entity
            .components
            .combat
            .as_ref()
            .and_then(|combat| combat.current_stat(ATTACK_POWER_STAT_ID)),
        None
    );
    assert!(entity.entity.collision_box.is_none());
}

#[test]
fn apply_entity_property_draft_updates_static_object_render_for_decorations() {
    let mut entity = StoredEntity::new(
        build_decoration_entity(
            9,
            DecorationSpec::new(
                IVec2::new(0, 0),
                UVec2::new(16, 16),
                "objects",
                "rock_small",
            ),
        ),
        OptionalEntityComponents::default(),
    );
    entity.entity.rendering.grounding.origin = Some([8, 15]);
    let mut draft = EntityPropertyDraft::from_entity(&entity);
    draft.static_object_sheet = Some("fauna".to_string());
    draft.static_object_name = Some("tree".to_string());
    draft.size_x = 32;
    draft.size_y = 48;
    draft.solid = true;

    let changed = InspectorSystem::apply_entity_property_draft(&mut entity, &draft);

    assert!(changed);
    let static_render = entity
        .entity
        .rendering
        .static_object_render
        .as_ref()
        .expect("decoration should keep static render");
    assert_eq!(static_render.sheet, "fauna");
    assert_eq!(static_render.object_name, "tree");
    assert_eq!(entity.entity.size, UVec2::new(32, 48));
    let collision = entity
        .entity
        .collision_box
        .as_ref()
        .expect("decoration should recompute collision");
    let expected =
        decoration_collision_box(entity.entity.size, &entity.entity.rendering.grounding, true)
            .expect("expected collision");
    assert_eq!(collision.offset, expected.offset);
    assert_eq!(collision.size, expected.size);
    assert_eq!(collision.trigger, expected.trigger);
}

#[test]
fn entity_property_draft_reads_pickup_fields_from_item_entity() {
    let mut entity = sample_entity_with_id(44);
    entity.entity.entity_kind = EntityKind::Item;
    entity.entity.category = "item".to_string();
    entity.components.pickup = Some(PickupDef {
        item_id: "coin".to_string(),
        count: 3,
    });

    let draft = EntityPropertyDraft::from_entity(&entity);

    assert!(draft.components.pickup_present);
    assert_eq!(draft.components.pickup_item_id, "coin");
    assert_eq!(draft.components.pickup_count, 3);
}

#[test]
fn apply_entity_property_draft_updates_pickup_component_for_item() {
    let mut entity = sample_entity_with_id(45);
    entity.entity.entity_kind = EntityKind::Item;
    entity.entity.category = "item".to_string();
    entity.components.pickup = Some(PickupDef {
        item_id: "coin".to_string(),
        count: 1,
    });
    let mut draft = EntityPropertyDraft::from_entity(&entity);
    draft.components.pickup_present = true;
    draft.components.pickup_item_id = "gem".to_string();
    draft.components.pickup_count = 5;
    draft.collision.enabled = true;
    draft.collision.trigger = true;

    let changed = InspectorSystem::apply_entity_property_draft(&mut entity, &draft);

    assert!(changed);
    let pickup = entity
        .components
        .pickup
        .as_ref()
        .expect("pickup should remain enabled");
    assert_eq!(pickup.item_id, "gem");
    assert_eq!(pickup.count, 5);
}

#[test]
fn apply_entity_property_draft_keeps_static_render_items_on_trigger_collision_path() {
    let mut entity = sample_entity_with_id(46);
    entity.entity.entity_kind = EntityKind::Item;
    entity.entity.category = "item".to_string();
    entity.entity.rendering.static_object_render = Some(StaticObjectRenderDef {
        sheet: "items".to_string(),
        object_name: "coin".to_string(),
    });
    entity.components.pickup = Some(PickupDef {
        item_id: "coin".to_string(),
        count: 1,
    });

    let mut draft = EntityPropertyDraft::from_entity(&entity);
    draft.components.pickup_present = true;
    draft.collision.enabled = true;
    draft.collision.trigger = true;
    draft.collision.offset_x = 2;
    draft.collision.offset_y = 3;
    draft.collision.size_x = 12;
    draft.collision.size_y = 10;
    draft.solid = false;

    let changed = InspectorSystem::apply_entity_property_draft(&mut entity, &draft);

    assert!(changed);
    let collision = entity
        .entity
        .collision_box
        .as_ref()
        .expect("item pickup should keep authored collision");
    assert_eq!(collision.offset, IVec2::new(2, 3));
    assert_eq!(collision.size, UVec2::new(12, 10));
    assert!(collision.trigger);
}

#[test]
fn apply_entity_property_draft_disabling_pickup_removes_component_and_disables_collision() {
    let mut entity = sample_entity_with_id(47);
    entity.entity.entity_kind = EntityKind::Item;
    entity.entity.category = "item".to_string();
    entity.entity.rendering.static_object_render = Some(StaticObjectRenderDef {
        sheet: "items".to_string(),
        object_name: "potion".to_string(),
    });
    entity.components.pickup = Some(PickupDef {
        item_id: "potion".to_string(),
        count: 1,
    });

    let mut draft = EntityPropertyDraft::from_entity(&entity);
    draft.components.pickup_present = false;
    draft.collision.enabled = false;
    draft.collision.trigger = false;
    draft.solid = false;

    let changed = InspectorSystem::apply_entity_property_draft(&mut entity, &draft);

    assert!(changed);
    assert!(entity.components.pickup.is_none());
    assert!(entity.entity.collision_box.is_none());
}

#[test]
fn apply_project_settings_draft_updates_metadata_and_marks_project_dirty() {
    let temp_dir = tempfile::tempdir().expect("temp dir should be created");
    let mut project = Project::new("Demo".to_string(), temp_dir.path().join("Demo"));
    let original_modified = project.metadata.project.modified;
    let draft = ProjectSettingsDraft {
        name: "Renamed Demo".to_string(),
        version: "2.0.0".to_string(),
        description: "Updated description".to_string(),
        splash_duration_ms: 4500,
        scene_persistence: true,
        show_entity_health_bars: true,
        show_ground_shadows: false,
        resolution_width: 160,
        resolution_height: 144,
        zoom_percent: 100,
        viewport_mode: crate::project::ProjectViewportModeDraft::IntegerScale,
        viewport_aspect_fit_percent: 100,
        viewport_integer_scale_factor: toki_core::project_runtime::IntegerScaleFactor::Auto,
        viewport_window_fill_zoom_percent: 100,
        vsync: true,
        target_fps: 60,
        timing_mode: toki_core::TimingMode::Fixed,
        master_mix_percent: 85,
        music_mix_percent: 70,
        movement_mix_percent: 55,
        collision_mix_percent: 35,
        cue_mix: Default::default(),
        indexed_palette_override: None,
        palette_mismatch_strategy: toki_core::palette::PaletteMismatchStrategy::Lenient,
        controls: Default::default(),
        lighting: Default::default(),
        post_process_mode: toki_core::project_runtime::PostProcessMode::None,
        post_process_quantize_strategy: toki_core::project_runtime::QuantizeStrategy::Luminance,
        post_process_tint_color: [32, 64, 96, 255],
        post_process_tint_strength_percent: 35,
        post_process_brightness_percent: 0,
        post_process_saturation_percent: 100,
        post_process_quantize_palette_id: "gray".to_string(),
        post_process_gb_contrast_percent: 0,
        post_process_vignette_strength_percent: 60,
        ui_event_declarations: vec![toki_core::project_runtime::ProjectUiEventDefinition {
            id: "open_inventory".to_string(),
        }],
        transition_default_duration_ms: 420,
    };

    let changed = InspectorSystem::apply_project_settings_draft(&mut project, &draft);

    assert!(changed);
    assert_eq!(project.name, "Renamed Demo");
    assert_eq!(project.metadata.project.name, "Renamed Demo");
    assert_eq!(project.metadata.project.version, "2.0.0");
    assert_eq!(project.metadata.project.description, "Updated description");
    assert_eq!(project.metadata.runtime.splash.duration_ms, 4500);
    assert!(project.metadata.runtime.scene_persistence);
    assert!(project.metadata.runtime.display.show_entity_health_bars);
    assert!(!project.metadata.runtime.display.show_ground_shadows);
    assert_eq!(project.metadata.runtime.audio.master_percent, 85);
    assert_eq!(project.metadata.runtime.audio.music_percent, 70);
    assert!(project.metadata.runtime.flags.declarations.is_empty());
    assert_eq!(
        project.metadata.runtime.ui.event_declarations,
        draft.ui_event_declarations
    );
    assert_eq!(
        project
            .metadata
            .runtime
            .scene_transitions
            .default_duration_ms,
        420
    );
    assert_eq!(project.metadata.runtime.audio.movement_percent, 55);
    assert_eq!(project.metadata.runtime.audio.collision_percent, 35);
    assert!(project.is_dirty);
    assert!(project.metadata.project.modified >= original_modified);
}

#[test]
fn add_menu_screen_selects_new_screen_and_marks_project_dirty() {
    let temp_dir = tempfile::tempdir().expect("temp dir should be created");
    let mut project = Project::new("Demo".to_string(), temp_dir.path().join("Demo"));
    let mut ui = EditorUI::new();

    InspectorSystem::add_menu_screen(&mut ui, &mut project);

    let selected_screen_id = match ui.selection.as_ref() {
        Some(super::Selection::MenuScreen(screen_id)) => screen_id.as_str(),
        other => panic!("expected selected menu screen, got {other:?}"),
    };
    assert_eq!(selected_screen_id, "new_menu");
    assert!(project
        .metadata
        .runtime
        .menu
        .screens
        .iter()
        .any(|screen| screen.id == "new_menu"));
    assert!(project.is_dirty);
}

#[test]
fn add_menu_screen_routes_through_command_history_and_supports_undo_redo() {
    let temp_dir = tempfile::tempdir().expect("temp dir should be created");
    let mut project = Project::new("Demo".to_string(), temp_dir.path().join("Demo"));
    let initial_screens = project.metadata.runtime.menu.screens.len();
    let mut ui = EditorUI::new();

    InspectorSystem::add_menu_screen(&mut ui, &mut project);

    assert_eq!(
        project.metadata.runtime.menu.screens.len(),
        initial_screens + 1
    );
    assert!(ui.can_undo());

    assert!(ui.undo_with_project(&mut project));
    assert_eq!(project.metadata.runtime.menu.screens.len(), initial_screens);
    assert!(ui.can_redo());

    assert!(ui.redo_with_project(&mut project));
    assert_eq!(
        project.metadata.runtime.menu.screens.len(),
        initial_screens + 1
    );
}

#[test]
fn delete_menu_item_falls_back_to_screen_selection_when_last_item_removed() {
    let temp_dir = tempfile::tempdir().expect("temp dir should be created");
    let mut project = Project::new("Demo".to_string(), temp_dir.path().join("Demo"));
    project.metadata.runtime.menu.screens = vec![MenuScreenDefinition {
        id: "pause_menu".to_string(),
        title: "Paused".to_string(),
        title_border_style_override: None,
        items: vec![MenuItemDefinition::Label {
            text: "Only item".to_string(),
            border_style_override: None,
        }],
    }];
    let mut ui = EditorUI::new();
    crate::ui::editor_ui::select_menu_entry(&mut ui, "pause_menu", 0);

    InspectorSystem::delete_menu_item(&mut ui, &mut project, 0, 0);

    assert_eq!(project.metadata.runtime.menu.screens[0].items.len(), 0);
    assert_eq!(
        ui.selection,
        Some(super::Selection::MenuScreen("pause_menu".to_string()))
    );
}

#[test]
fn rewrite_ui_action_surface_targets_updates_open_surface_actions_for_screens() {
    let mut settings = toki_core::menu::MenuSettings {
        pause_root_screen_id: "pause_menu".to_string(),
        gate_gameplay_when_open: true,
        theme_override: Default::default(),
        screens: vec![MenuScreenDefinition {
            id: "pause_menu".to_string(),
            title: "Paused".to_string(),
            title_border_style_override: None,
            items: vec![MenuItemDefinition::Button {
                text: "Inventory".to_string(),
                border_style_override: None,
                action: UiAction::OpenSurface {
                    surface_id: "inventory_menu".to_string(),
                },
            }],
        }],
        dialogs: vec![],
    };

    InspectorSystem::rewrite_ui_action_surface_targets(
        &mut settings,
        "inventory_menu",
        "items_menu",
    );

    assert_eq!(
        settings.screens[0].items[0],
        MenuItemDefinition::Button {
            text: "Inventory".to_string(),
            border_style_override: None,
            action: UiAction::OpenSurface {
                surface_id: "items_menu".to_string(),
            },
        }
    );
}

#[test]
fn rewrite_ui_action_surface_targets_updates_open_surface_actions_for_dialogs() {
    let mut settings = toki_core::menu::MenuSettings {
        pause_root_screen_id: "pause_menu".to_string(),
        gate_gameplay_when_open: true,
        theme_override: Default::default(),
        screens: vec![MenuScreenDefinition {
            id: "pause_menu".to_string(),
            title: "Paused".to_string(),
            title_border_style_override: None,
            items: vec![MenuItemDefinition::Button {
                text: "Exit".to_string(),
                border_style_override: None,
                action: UiAction::OpenSurface {
                    surface_id: "exit_confirm".to_string(),
                },
            }],
        }],
        dialogs: vec![toki_core::menu::MenuDialogDefinition {
            id: "exit_confirm".to_string(),
            title: "Exit Game?".to_string(),
            body: "Unsaved progress may be lost.".to_string(),
            confirm_text: "Exit".to_string(),
            cancel_text: "Cancel".to_string(),
            confirm_action: UiAction::CloseSurface,
            cancel_action: UiAction::CloseSurface,
            hide_main_menu: false,
        }],
    };

    InspectorSystem::rewrite_ui_action_surface_targets(
        &mut settings,
        "exit_confirm",
        "quit_confirm",
    );

    assert_eq!(
        settings.screens[0].items[0],
        MenuItemDefinition::Button {
            text: "Exit".to_string(),
            border_style_override: None,
            action: UiAction::OpenSurface {
                surface_id: "quit_confirm".to_string(),
            },
        }
    );
}

#[test]
fn collect_multi_entity_common_state_reports_mixed_values() {
    let mut first = sample_entity_with_id(1);
    let mut second = sample_entity_with_id(2);

    first.entity.rendering.visible = true;
    second.entity.rendering.visible = false;
    first.entity.active = true;
    second.entity.active = true;
    first.entity.rendering.render_layer = 2;
    second.entity.rendering.render_layer = 2;
    second.entity.collision_box = None;

    let entities = vec![&first.entity, &second.entity];
    let common = InspectorSystem::collect_multi_entity_common_state(&entities);

    assert_eq!(common.visible, None);
    assert_eq!(common.active, Some(true));
    assert_eq!(common.render_layer, Some(2));
    assert_eq!(common.collision_enabled, None);
}

#[test]
fn apply_multi_entity_batch_edit_updates_all_selected_entities() {
    let mut first = sample_entity_with_id(1);
    let mut second = sample_entity_with_id(2);
    second.entity.collision_box = None;

    let edit = MultiEntityBatchEdit {
        set_visible: Some(false),
        set_active: Some(false),
        set_collision_enabled: Some(true),
        set_render_layer: Some(7),
        position_delta: Some(IVec2::new(2, -3)),
    };
    let changed = InspectorSystem::apply_multi_entity_batch_edit_to_entity(&mut first.entity, edit)
        .unwrap()
        | InspectorSystem::apply_multi_entity_batch_edit_to_entity(&mut second.entity, edit)
            .unwrap();

    assert!(changed);
    assert!(!first.entity.rendering.visible);
    assert!(!second.entity.rendering.visible);
    assert!(!first.entity.active);
    assert!(!second.entity.active);
    assert_eq!(first.entity.rendering.render_layer, 7);
    assert_eq!(second.entity.rendering.render_layer, 7);
    assert_eq!(first.entity.position, IVec2::new(12, 17));
    assert_eq!(second.entity.position, IVec2::new(12, 17));
    assert!(first.entity.collision_box.is_some());
    assert!(second.entity.collision_box.is_some());
}

#[test]
fn find_selected_scene_entity_returns_entity_from_active_scene() {
    let mut ui_state = EditorUI::new();
    let entity = sample_entity_with_id(7);
    let scene = ui_state
        .scenes
        .iter_mut()
        .find(|scene| scene.name == "Main Scene")
        .expect("missing default scene");
    scene.add_stored_entity(entity);

    let selected_entity =
        InspectorSystem::find_selected_scene_entity(&ui_state, 7).expect("entity should be found");
    assert_eq!(selected_entity.entity.id, 7);
    assert_eq!(selected_entity.entity.position, IVec2::new(10, 20));
}

#[test]
fn find_selected_scene_entity_returns_none_for_inactive_scene() {
    let mut ui_state = EditorUI::new();
    ui_state.scenes.push(Scene::new("Other".to_string()));
    ui_state.active_scene = Some("Other".to_string());

    let scene = ui_state
        .scenes
        .iter_mut()
        .find(|scene| scene.name == "Main Scene")
        .expect("missing default scene");
    scene.add_stored_entity(sample_entity_with_id(42));

    assert!(InspectorSystem::find_selected_scene_entity(&ui_state, 42).is_none());
}

#[test]
fn apply_entity_property_draft_with_undo_round_trips() {
    let mut ui_state = EditorUI::new();
    let entity = sample_entity_with_id(7);
    let scene = ui_state
        .scenes
        .iter_mut()
        .find(|scene| scene.name == "Main Scene")
        .expect("missing default scene");
    scene.add_stored_entity(entity.clone());

    let mut draft = EntityPropertyDraft::from_entity(&entity);
    draft.position_x = 99;
    draft.position_y = -8;
    draft.visible = false;

    assert!(InspectorSystem::apply_entity_property_draft_with_undo(
        &mut ui_state,
        7,
        &draft
    ));
    let edited = InspectorSystem::find_selected_scene_entity(&ui_state, 7)
        .expect("entity should still exist");
    assert_eq!(edited.entity.position, IVec2::new(99, -8));
    assert!(!edited.entity.rendering.visible);

    assert!(ui_state.undo());
    let restored = InspectorSystem::find_selected_scene_entity(&ui_state, 7)
        .expect("entity should still exist");
    assert_eq!(restored.entity.position, IVec2::new(10, 20));
    assert!(restored.entity.rendering.visible);
}

#[test]
fn apply_entity_property_draft_with_undo_enforces_single_player_character() {
    let mut ui_state = EditorUI::new();
    let mut first = sample_entity_with_id(1);
    first.entity.control_role = ControlRole::PlayerCharacter;
    let second = sample_entity_with_id(2);
    let scene = ui_state
        .scenes
        .iter_mut()
        .find(|scene| scene.name == "Main Scene")
        .expect("missing default scene");
    scene.add_stored_entity(first);
    scene.add_stored_entity(second.clone());

    let mut draft = EntityPropertyDraft::from_entity(&second);
    draft.control_role = ControlRole::PlayerCharacter;

    assert!(InspectorSystem::apply_entity_property_draft_with_undo(
        &mut ui_state,
        2,
        &draft,
    ));

    let scene = ui_state
        .scenes
        .iter()
        .find(|scene| scene.name == "Main Scene")
        .expect("missing default scene");
    let first = scene
        .entities()
        .iter()
        .find(|entity| entity.id == 1)
        .expect("first entity should exist");
    let second = scene
        .entities()
        .iter()
        .find(|entity| entity.id == 2)
        .expect("second entity should exist");

    assert_eq!(first.control_role, ControlRole::None);
    assert_eq!(second.control_role, ControlRole::PlayerCharacter);
}

#[test]
fn next_rule_id_fills_first_available_gap() {
    let rules = RuleSet {
        rules: vec![
            toki_core::rules::Rule {
                id: "rule_1".to_string(),
                enabled: true,
                priority: 0,
                once: false,
                log_enabled: false,
                trigger: RuleTrigger::OnUpdate,
                conditions: vec![RuleCondition::Always],
                actions: vec![],
            },
            toki_core::rules::Rule {
                id: "rule_3".to_string(),
                enabled: true,
                priority: 0,
                once: false,
                log_enabled: false,
                trigger: RuleTrigger::OnUpdate,
                conditions: vec![RuleCondition::Always],
                actions: vec![],
            },
        ],
    };

    let next = InspectorSystem::next_rule_id(&rules);
    assert_eq!(next, "rule_2");
}

#[test]
fn add_default_rule_appends_editable_placeholder_rule() {
    let mut rules = RuleSet::default();
    let id = InspectorSystem::add_default_rule(&mut rules);

    assert_eq!(id, "rule_1");
    assert_eq!(rules.rules.len(), 1);

    let rule = &rules.rules[0];
    assert_eq!(rule.id, "rule_1");
    assert!(rule.enabled);
    assert_eq!(rule.priority, 0);
    assert!(!rule.once);
    assert_eq!(rule.trigger, RuleTrigger::OnUpdate);
    assert_eq!(rule.conditions, vec![RuleCondition::Always]);
    assert_eq!(rule.actions.len(), 1);
    assert_eq!(
        rule.actions[0],
        RuleAction::PlaySound {
            channel: RuleSoundChannel::Movement,
            sound_id: "sfx_placeholder".to_string(),
        }
    );
}

#[test]
fn set_rule_trigger_kind_sets_expected_trigger_payload() {
    let mut rule = sample_rule("rule_1");

    InspectorSystem::set_rule_trigger_kind(&mut rule, RuleTriggerKind::Start);
    assert_eq!(rule.trigger, RuleTrigger::OnStart);

    InspectorSystem::set_rule_trigger_kind(&mut rule, RuleTriggerKind::Update);
    assert_eq!(rule.trigger, RuleTrigger::OnUpdate);

    InspectorSystem::set_rule_trigger_kind(&mut rule, RuleTriggerKind::PlayerMove);
    assert_eq!(rule.trigger, RuleTrigger::OnPlayerMove);

    InspectorSystem::set_rule_trigger_kind(&mut rule, RuleTriggerKind::Collision);
    assert_eq!(rule.trigger, RuleTrigger::OnCollision { entity: None });

    InspectorSystem::set_rule_trigger_kind(&mut rule, RuleTriggerKind::Damaged);
    assert_eq!(rule.trigger, RuleTrigger::OnDamaged { entity: None });

    InspectorSystem::set_rule_trigger_kind(&mut rule, RuleTriggerKind::Death);
    assert_eq!(rule.trigger, RuleTrigger::OnDeath { entity: None });

    InspectorSystem::set_rule_trigger_kind(&mut rule, RuleTriggerKind::Trigger);
    assert_eq!(rule.trigger, RuleTrigger::OnTrigger);

    InspectorSystem::set_rule_trigger_kind(&mut rule, RuleTriggerKind::Key);
    assert_eq!(rule.trigger, RuleTrigger::OnKey { key: RuleKey::Up });
}

#[test]
fn duplicate_rule_clones_payload_with_new_id_and_insert_position() {
    let mut rules = RuleSet {
        rules: vec![sample_rule("rule_1"), sample_rule("rule_2")],
    };

    let inserted_index =
        InspectorSystem::duplicate_rule(&mut rules, 0).expect("duplicate should succeed");

    assert_eq!(inserted_index, 1);
    assert_eq!(rules.rules.len(), 3);
    assert_eq!(rules.rules[0].id, "rule_1");
    assert_eq!(rules.rules[1].id, "rule_3");
    assert_eq!(rules.rules[2].id, "rule_2");
    assert_eq!(rules.rules[1].actions, rules.rules[0].actions);
}

#[test]
fn remove_rule_returns_next_selection_or_previous_for_last() {
    let mut rules = RuleSet {
        rules: vec![
            sample_rule("rule_1"),
            sample_rule("rule_2"),
            sample_rule("rule_3"),
        ],
    };

    let selected_after_middle =
        InspectorSystem::remove_rule(&mut rules, 1).expect("selection should stay valid");
    assert_eq!(selected_after_middle, 1);
    assert_eq!(
        rules
            .rules
            .iter()
            .map(|rule| rule.id.as_str())
            .collect::<Vec<_>>(),
        vec!["rule_1", "rule_3"]
    );

    let selected_after_last =
        InspectorSystem::remove_rule(&mut rules, 1).expect("last removal should select prev");
    assert_eq!(selected_after_last, 0);
    assert_eq!(
        rules
            .rules
            .iter()
            .map(|rule| rule.id.as_str())
            .collect::<Vec<_>>(),
        vec!["rule_1"]
    );

    let selected_after_final = InspectorSystem::remove_rule(&mut rules, 0);
    assert!(selected_after_final.is_none());
    assert!(rules.rules.is_empty());
}

#[test]
fn move_rule_up_and_down_reorders_and_handles_boundaries() {
    let mut rules = RuleSet {
        rules: vec![
            sample_rule("rule_1"),
            sample_rule("rule_2"),
            sample_rule("rule_3"),
        ],
    };

    let up_index = InspectorSystem::move_rule_up(&mut rules, 1).expect("move up should work");
    assert_eq!(up_index, 0);
    assert_eq!(
        rules
            .rules
            .iter()
            .map(|rule| rule.id.as_str())
            .collect::<Vec<_>>(),
        vec!["rule_2", "rule_1", "rule_3"]
    );

    let noop_up = InspectorSystem::move_rule_up(&mut rules, 0).expect("boundary no-op");
    assert_eq!(noop_up, 0);
    assert_eq!(
        rules
            .rules
            .iter()
            .map(|rule| rule.id.as_str())
            .collect::<Vec<_>>(),
        vec!["rule_2", "rule_1", "rule_3"]
    );

    let down_index = InspectorSystem::move_rule_down(&mut rules, 1).expect("move down should work");
    assert_eq!(down_index, 2);
    assert_eq!(
        rules
            .rules
            .iter()
            .map(|rule| rule.id.as_str())
            .collect::<Vec<_>>(),
        vec!["rule_2", "rule_3", "rule_1"]
    );

    let noop_down = InspectorSystem::move_rule_down(&mut rules, 2).expect("boundary no-op");
    assert_eq!(noop_down, 2);
}

#[test]
fn add_remove_and_switch_action_types() {
    let mut rule = sample_rule("rule_1");
    assert_eq!(rule.actions.len(), 1);

    InspectorSystem::add_action(&mut rule, RuleActionKind::PlayMusic);
    InspectorSystem::add_action(&mut rule, RuleActionKind::PlayAnimation);
    InspectorSystem::add_action(&mut rule, RuleActionKind::SetVelocity);
    InspectorSystem::add_action(&mut rule, RuleActionKind::Spawn);
    InspectorSystem::add_action(&mut rule, RuleActionKind::DestroySelf);
    InspectorSystem::add_action(&mut rule, RuleActionKind::SwitchScene);
    assert_eq!(rule.actions.len(), 7);
    assert!(matches!(
        rule.actions[1],
        RuleAction::PlayMusic { ref track_id } if track_id == "music_placeholder"
    ));
    assert!(matches!(
        rule.actions[2],
        RuleAction::PlayAnimation {
            target: RuleTarget::Player,
            state: AnimationState::Idle
        }
    ));
    assert!(matches!(
        rule.actions[3],
        RuleAction::SetVelocity {
            target: RuleTarget::Player,
            velocity: RuleVec2IntSource::Literal([0, 0])
        }
    ));
    assert!(matches!(
        rule.actions[4],
        RuleAction::Spawn {
            entity_type: RuleSpawnEntityType::Npc,
            position: RuleVec2IntSource::Literal([0, 0])
        }
    ));
    assert!(matches!(
        rule.actions[5],
        RuleAction::DestroySelf {
            target: RuleTarget::Player
        }
    ));
    assert!(matches!(
        rule.actions[6],
        RuleAction::SwitchScene {
            ref scene_name,
            ref spawn_point_id,
            ..
        } if scene_name.is_empty() && spawn_point_id.is_empty()
    ));

    InspectorSystem::switch_action_kind(&mut rule.actions[0], RuleActionKind::SetVelocity);
    assert!(matches!(
        rule.actions[0],
        RuleAction::SetVelocity {
            target: RuleTarget::Player,
            velocity: RuleVec2IntSource::Literal([0, 0])
        }
    ));
    InspectorSystem::switch_action_kind(&mut rule.actions[0], RuleActionKind::PlaySound);
    assert!(matches!(
        rule.actions[0],
        RuleAction::PlaySound {
            channel: RuleSoundChannel::Movement,
            ref sound_id,
        } if sound_id == "sfx_placeholder"
    ));
    InspectorSystem::switch_action_kind(&mut rule.actions[0], RuleActionKind::DestroySelf);
    assert!(matches!(
        rule.actions[0],
        RuleAction::DestroySelf {
            target: RuleTarget::Player
        }
    ));

    assert!(InspectorSystem::remove_action(&mut rule, 1));
    assert_eq!(rule.actions.len(), 6);
    assert!(!InspectorSystem::remove_action(&mut rule, 99));
}

#[test]
fn add_remove_and_switch_condition_types() {
    let mut rule = sample_rule("rule_1");
    assert_eq!(rule.conditions, vec![RuleCondition::Always]);

    InspectorSystem::add_condition(&mut rule, RuleConditionKind::TargetExists);
    InspectorSystem::add_condition(&mut rule, RuleConditionKind::KeyHeld);
    InspectorSystem::add_condition(&mut rule, RuleConditionKind::EntityActive);

    assert_eq!(rule.conditions.len(), 4);
    assert!(matches!(
        rule.conditions[1],
        RuleCondition::TargetExists {
            target: RuleTarget::Player
        }
    ));
    assert!(matches!(
        rule.conditions[2],
        RuleCondition::KeyHeld { key: RuleKey::Up }
    ));
    assert!(matches!(
        rule.conditions[3],
        RuleCondition::EntityActive {
            target: RuleTarget::Player,
            is_active: true
        }
    ));

    InspectorSystem::switch_condition_kind(
        &mut rule.conditions[0],
        RuleConditionKind::EntityActive,
    );
    assert!(matches!(
        rule.conditions[0],
        RuleCondition::EntityActive {
            target: RuleTarget::Player,
            is_active: true
        }
    ));

    assert!(InspectorSystem::remove_condition(&mut rule, 2));
    assert_eq!(rule.conditions.len(), 3);
    assert!(!InspectorSystem::remove_condition(&mut rule, 99));
}

#[test]
fn validate_rule_set_reports_duplicate_ids_and_invalid_action_payloads() {
    let mut first = sample_rule("dupe");
    first.conditions = vec![RuleCondition::TargetExists {
        target: RuleTarget::Entity(0),
    }];
    first.actions = vec![
        RuleAction::PlaySound {
            channel: RuleSoundChannel::Movement,
            sound_id: "   ".to_string(),
        },
        RuleAction::SetVelocity {
            target: RuleTarget::Entity(0),
            velocity: RuleVec2IntSource::Literal([1, 0]),
        },
        RuleAction::DestroySelf {
            target: RuleTarget::Entity(0),
        },
    ];

    let second = Rule {
        id: "dupe".to_string(),
        enabled: true,
        priority: 1,
        once: false,
        log_enabled: false,
        trigger: RuleTrigger::OnStart,
        conditions: vec![RuleCondition::Always],
        actions: vec![RuleAction::SwitchScene {
            scene_name: "   ".to_string().into(),
            spawn_point_id: "   ".to_string(),
            transition: None,
            duration_ms: None,
        }],
    };

    let rules = RuleSet {
        rules: vec![first, second],
    };

    let issues = crate::ui::editor_domain::ActionChoices {
        scenes: &[],
        dialogs: &Default::default(),
        flags: &[],
    }
    .validate(&rules);
    assert!(issues
        .iter()
        .any(|issue| issue.message.contains("Duplicate rule id 'dupe'")));
    assert!(issues.iter().any(|issue| issue
        .message
        .contains("PlaySound requires a non-empty sound id")));
    assert!(issues.iter().any(|issue| issue
        .message
        .contains("SetVelocity entity target must be non-zero")));
    assert!(issues.iter().any(|issue| issue
        .message
        .contains("DestroySelf entity target must be non-zero")));
    assert!(issues.iter().any(|issue| issue
        .message
        .contains("Condition 1 entity target must be non-zero")));
    assert!(issues
        .iter()
        .any(|issue| issue.message.contains("SwitchScene requires a scene name")));
    assert!(issues.iter().any(|issue| issue
        .message
        .contains("SwitchScene requires a spawn point id")));
}

#[test]
fn validate_rule_set_reports_empty_play_music_track() {
    let rules = RuleSet {
        rules: vec![Rule {
            id: "music-rule".to_string(),
            enabled: true,
            priority: 0,
            once: false,
            log_enabled: false,
            trigger: RuleTrigger::OnUpdate,
            conditions: vec![RuleCondition::Always],
            actions: vec![RuleAction::PlayMusic {
                track_id: "   ".to_string(),
            }],
        }],
    };

    let issues = crate::ui::editor_domain::ActionChoices {
        scenes: &[],
        dialogs: &Default::default(),
        flags: &[],
    }
    .validate(&rules);
    assert!(issues.iter().any(|issue| issue
        .message
        .contains("PlayMusic requires a non-empty track id")));
}

#[test]
fn validate_rule_set_for_scene_warns_for_undeclared_flags() {
    let rules = RuleSet {
        rules: vec![Rule {
            id: "flag_rule".to_string(),
            enabled: true,
            priority: 0,
            once: false,
            log_enabled: false,
            trigger: RuleTrigger::OnUpdate,
            conditions: vec![RuleCondition::FlagSet {
                flag: "missing_flag".to_string(),
            }],
            actions: vec![RuleAction::SetFlag {
                flag: "missing_flag".to_string(),
                value: toki_core::rules::RuleFlagValueSource::Literal(toki_core::FlagValue::Bool(
                    true,
                )),
            }],
        }],
    };

    let issues = crate::ui::editor_domain::ActionChoices {
        scenes: &[],
        dialogs: &Default::default(),
        flags: &[toki_core::project_runtime::ProjectFlagDefinition {
            id: "declared_flag".to_string(),
            default_value: toki_core::FlagValue::Bool(false),
        }],
    }
    .validate(&rules);

    assert!(issues.iter().any(|issue| issue
        .message
        .contains("references undeclared flag 'missing_flag'")));
    assert!(issues.iter().any(|issue| issue
        .message
        .contains("Flag action references undeclared flag 'missing_flag'")));
}

#[test]
fn validate_rule_set_for_scene_reports_invalid_switch_scene_targets() {
    let mut target_scene = Scene::new("Target Scene".to_string());
    target_scene.add_anchor(SceneAnchor {
        id: "valid_spawn".to_string(),
        kind: SceneAnchorKind::SpawnPoint,
        position: IVec2::new(64, 32),
        facing: None,
    });

    let scenes = vec![Scene::new("Main Scene".to_string()), target_scene];
    let rules = RuleSet {
        rules: vec![Rule {
            id: "switch_rule".to_string(),
            enabled: true,
            priority: 0,
            once: false,
            log_enabled: false,
            trigger: RuleTrigger::OnTrigger,
            conditions: vec![RuleCondition::Always],
            actions: vec![
                RuleAction::SwitchScene {
                    scene_name: "Missing Scene".to_string().into(),
                    spawn_point_id: "spawn_a".to_string(),
                    transition: None,
                    duration_ms: None,
                },
                RuleAction::SwitchScene {
                    scene_name: "Target Scene".to_string().into(),
                    spawn_point_id: "missing_spawn".to_string(),
                    transition: None,
                    duration_ms: None,
                },
            ],
        }],
    };

    let issues = crate::ui::editor_domain::ActionChoices {
        scenes: &scenes,
        dialogs: &Default::default(),
        flags: &[],
    }
    .validate(&rules);
    assert!(issues.iter().any(|issue| issue
        .message
        .contains("SwitchScene target scene 'Missing Scene' does not exist")));
    assert!(issues.iter().any(|issue| issue.message.contains(
        "SwitchScene target spawn point 'missing_spawn' does not exist in scene 'Target Scene'"
    )));
}

#[test]
fn scene_switch_spawn_point_ids_returns_sorted_scene_spawn_ids() {
    let mut scene = Scene::new("Target Scene".to_string());
    scene.add_anchor(SceneAnchor {
        id: "spawn_b".to_string(),
        kind: SceneAnchorKind::SpawnPoint,
        position: IVec2::new(64, 32),
        facing: None,
    });
    scene.add_anchor(SceneAnchor {
        id: "spawn_a".to_string(),
        kind: SceneAnchorKind::SpawnPoint,
        position: IVec2::new(16, 32),
        facing: None,
    });

    assert_eq!(
        crate::ui::editor_domain::scene_switch_spawn_point_ids(&[scene], "Target Scene"),
        vec!["spawn_a".to_string(), "spawn_b".to_string()]
    );
}

#[test]
fn atlas_tile_properties_readable_for_solid_and_trigger() {
    let mut tiles = std::collections::HashMap::new();
    tiles.insert(
        "grass".to_string(),
        toki_core::assets::atlas::TileInfo {
            position: UVec2::new(0, 0),
            properties: toki_core::assets::atlas::TileProperties {
                solid: true,
                trigger: false,
            },
        },
    );
    let atlas = toki_core::assets::atlas::AtlasMeta {
        image: std::path::PathBuf::from("terrain.png"),
        tile_size: UVec2::new(8, 8),
        color_mode: toki_core::assets::atlas::ColorMode::TrueColor,
        palette: None,
        palette_size: None,
        tiles,
        auto_tile_groups: std::collections::HashMap::new(),
        animated_tiles: std::collections::HashMap::new(),
        imported_auto_tiles: Vec::new(),
    };

    let props = atlas.get_tile_properties("grass").unwrap();
    assert!(props.solid);
    assert!(!props.trigger);
    assert!(atlas.get_tile_properties("missing").is_none());
}

#[test]
fn animation_state_options_include_attack_states() {
    let options = super::animation_state_options();
    assert!(options.contains(&AnimationState::Attack));
    assert!(options.contains(&AnimationState::AttackDown));
    assert!(options.contains(&AnimationState::AttackUp));
    assert!(options.contains(&AnimationState::AttackLeft));
    assert!(options.contains(&AnimationState::AttackRight));
    assert_eq!(
        super::animation_state_label(AnimationState::AttackLeft),
        "Attack Left"
    );
}

#[test]
fn save_entity_definition_persists_audio_updates() {
    let temp_dir = tempfile::tempdir().expect("temp dir should be created");
    let entity_file = temp_dir.path().join("player.json");

    let definition = toki_core::entity::EntityDefinition {
        name: "player".to_string().into(),
        display_name: "Player".to_string(),
        description: "desc".to_string(),
        rendering: toki_core::entity::RenderingDef {
            size: [16, 16],
            render_layer: 0,
            visible: true,
            has_shadow: true,
            has_drop_shadow: false,
            palette_override: None,
            static_object: None,
            grounding: Default::default(),
        },
        solid: true,
        active: true,
        components: toki_core::entity::ComponentsDef {
            movement: Some(MovementComponent {
                speed: 2.0,
                movement_profile: MovementProfile::PlayerWasd,
                can_move: true,
            }),
            combat: Some(CombatComponent {
                health: Some(100),
                stats: EntityStats {
                    base: std::collections::HashMap::from([(ATTACK_POWER_STAT_ID.to_string(), 14)]),
                    current: std::collections::HashMap::from([(
                        ATTACK_POWER_STAT_ID.to_string(),
                        14,
                    )]),
                },
            }),
            ..Default::default()
        },
        collision: toki_core::entity::CollisionDef {
            enabled: true,
            offset: [0, 0],
            size: [16, 16],
            trigger: false,
        },
        audio: toki_core::entity::AudioDef {
            cues: None,
            footstep_trigger_distance: 42.0,
            hearing_radius: 144,
            movement_sound_trigger: MovementSoundTrigger::AnimationLoop,
            movement_sound: "sfx_step".to_string(),
            collision_sound: None,
        },
        animations: toki_core::entity::AnimationsDef {
            atlas_name: "players".to_string(),
            clips: vec![],
            default_state: "idle".to_string(),
        },
        category: "human".to_string(),
        tags: vec![],
    };

    InspectorSystem::save_entity_definition(&definition, &entity_file)
        .expect("entity definition should save");

    let content =
        fs::read_to_string(&entity_file).expect("saved entity definition should be readable");
    let reloaded: toki_core::entity::EntityDefinition =
        serde_json::from_str(&content).expect("saved entity definition should parse");

    assert_eq!(reloaded.audio.footstep_trigger_distance, 42.0);
    assert_eq!(reloaded.audio.hearing_radius, 144);
    assert_eq!(
        reloaded.audio.movement_sound_trigger,
        MovementSoundTrigger::AnimationLoop
    );
    assert_eq!(reloaded.audio.movement_sound, "sfx_step");
    assert_eq!(
        reloaded
            .components
            .combat
            .as_ref()
            .and_then(|combat| combat.current_stat(ATTACK_POWER_STAT_ID)),
        Some(14)
    );
}

#[test]
fn collision_draft_groups_collision_fields() {
    use super::CollisionDraft;

    let draft = CollisionDraft {
        enabled: true,
        offset_x: 4,
        offset_y: 8,
        size_x: 12,
        size_y: 14,
        trigger: true,
    };

    assert!(draft.enabled);
    assert_eq!(draft.offset_x, 4);
    assert_eq!(draft.offset_y, 8);
    assert_eq!(draft.size_x, 12);
    assert_eq!(draft.size_y, 14);
    assert!(draft.trigger);
}

#[test]
fn entity_property_draft_uses_collision_draft() {
    let entity = sample_entity_with_id(1);
    let draft = EntityPropertyDraft::from_entity(&entity);

    // Access collision properties through the grouped struct
    assert!(draft.collision.enabled);
    assert_eq!(draft.collision.offset_x, 0);
    assert_eq!(draft.collision.offset_y, 0);
    assert_eq!(draft.collision.size_x, 16);
    assert_eq!(draft.collision.size_y, 16);
    assert!(!draft.collision.trigger);
}

#[test]
fn rule_diagnostics_keep_the_rule_and_action_locations_for_all_three_editors() {
    let rules: RuleSet = serde_json::from_str(
        r#"{"rules":[
      {"id":"start","trigger":"OnStart","actions":[{"ClearFlag":{"flag":"known"}}]},
      {"id":"route","trigger":"OnUpdate","actions":[
        {"SwitchScene":{"scene_name":"Bay","spawn_point_id":"gone","duration_ms":0}},
        {"SetFlag":{"flag":"absent","value":{"type":"int","value":2}}},
        {"StartDialog":{"dialog_id":"missing"}},
        {"RemoveInventoryItem":{"target":"Player","item_id":"","count":0}},
        {"SaveGame":{"slot":0}}
      ]}
    ]}"#,
    )
    .unwrap();
    let scenes = [Scene::new("Bay".into())];
    let dialogs = std::collections::BTreeMap::from([("post".into(), vec![])]);
    let flags = [toki_core::project_runtime::ProjectFlagDefinition {
        id: "known".into(),
        default_value: toki_core::FlagValue::Int(1),
    }];
    let issues = crate::ui::editor_domain::ActionChoices {
        scenes: &scenes,
        dialogs: &dialogs,
        flags: &flags,
    }
    .validate(&rules);
    let locations = issues
        .iter()
        .map(|issue| (issue.rule_index, issue.action_index.unwrap()))
        .collect::<Vec<_>>();
    assert_eq!(
        locations,
        [(1, 0), (1, 0), (1, 1), (1, 2), (1, 3), (1, 3), (1, 4)]
    );
    assert!(issues[0].message.contains("gone"));
    assert!(issues[2].message.contains("absent"));
    assert!(issues[3].message.contains("missing"));
    assert!(issues[6].message.contains("slot"));
}

#[path = "inspector/entity_property_tests.rs"]
mod entity_properties;

#[test]
fn actor_cues_survive_draft_apply_and_instance_reload() {
    let mut source = sample_entity_with_id(10);
    source.entity.audio.cues=Some(Box::new(serde_json::from_value(serde_json::json!({
        "hurt":"cry","death":"fall","markers":[{"state":"AttackDown","frame":0,"cue":"draw"}],"footstep":"walk","collision":"bump","weapons":[{"item":"blade","swing":"swing"}]
    })).unwrap()));
    let draft = EntityPropertyDraft::from_entity(&source);
    let mut target = sample_entity_with_id(11);
    InspectorSystem::apply_entity_property_draft(&mut target, &draft);
    let loaded: StoredEntity =
        serde_json::from_value(serde_json::to_value(target).unwrap()).unwrap();
    assert_eq!(loaded.entity.audio.cues, source.entity.audio.cues);
}
