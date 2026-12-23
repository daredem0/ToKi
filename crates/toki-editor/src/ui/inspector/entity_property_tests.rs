use super::*;
use crate::{editor_services::commands, ui::editor_ui::create_default_definition};
use toki_core::entity::{EntityDefinition, Inventory};

fn paired() -> (EntityDefinition, StoredEntity) {
    let mut def = create_default_definition("fruit", "Fruit", "item");
    def.components.pickup = Some(PickupDef {
        item_id: "pear".into(),
        count: 3,
    });
    let mut stats = EntityStats::from_legacy_health(Some(13));
    stats.ensure_stat(ATTACK_POWER_STAT_ID, 9);
    def.components.combat = Some(CombatComponent {
        health: Some(13),
        stats,
    });
    let mut inventory = Inventory::default();
    inventory.add_item("stone", 2);
    def.components.inventory = Some(inventory);
    def.rendering.visible = false;
    def.rendering.grounding.footprint = None;
    def.collision.enabled = true;
    def.collision.offset = [1, 2];
    def.collision.size = [7, 5];
    def.collision.trigger = true;
    let bundle = def.create_spawn_bundle(IVec2::new(4, 8), 3).unwrap();
    let mut instance = StoredEntity::new(bundle.entity, bundle.optional_components);
    instance.entity.control_role = ControlRole::None;
    instance.entity.persistent_across_saves = true;
    (def, instance)
}

#[test]
fn definition_and_spawn_share_properties_but_keep_their_own_defaults() {
    let (def, mut stored) = paired();
    let definition = EntityPropertyDraft::from_entity_definition(&def);
    let instance = EntityPropertyDraft::from_entity(&stored);
    for draft in [&definition, &instance] {
        assert!(
            draft.components.pickup_present
                && draft.components.combat.health_enabled
                && draft.components.combat.attack_power_enabled
        );
        assert_eq!(
            (
                draft.components.pickup_item_id.as_str(),
                draft.components.pickup_count
            ),
            ("pear", 3)
        );
        assert_eq!(
            (
                draft.components.combat.health_value,
                draft.components.combat.attack_power_value
            ),
            (13, 9)
        );
        assert!(draft.collision.enabled && draft.collision.trigger && !draft.visible);
        assert_eq!((draft.collision.offset_x, draft.collision.offset_y), (1, 2));
        assert_eq!((draft.collision.size_x, draft.collision.size_y), (7, 5));
    }
    assert_eq!((definition.position_x, definition.position_y), (0, 0));
    assert_eq!(definition.control_role, ControlRole::PlayerCharacter);
    assert!(!definition.persistent_across_saves && instance.persistent_across_saves);
    assert_eq!((instance.position_x, instance.position_y), (4, 8));
    assert_eq!(instance.control_role, ControlRole::None);
    stored.entity.rendering.visible = true;
    stored.components.pickup.as_mut().unwrap().count = 8;
    let instance = EntityPropertyDraft::from_entity(&stored);
    assert!(instance.visible && !definition.visible);
    assert_eq!(
        (
            instance.components.pickup_count,
            definition.components.pickup_count
        ),
        (8, 3)
    );
}

#[test]
fn no_op_definition_preserves_inventory_and_disabled_collision_metadata() {
    let (mut def, _) = paired();
    def.collision.enabled = false;
    let draft = EntityPropertyDraft::from_entity_definition(&def);
    assert_eq!(draft.collision.size_x, i64::from(def.rendering.size[0]));
    let before = serde_json::to_value(&def).unwrap();
    assert!(!InspectorSystem::apply_entity_property_draft_to_definition(
        &mut def, &draft
    ));
    assert_eq!(serde_json::to_value(&def).unwrap(), before);
}

#[test]
fn visibility_does_not_replace_authored_inventory_or_base_stats() {
    let (mut def, mut stored) = paired();
    for components in [&mut def.components.combat, &mut stored.components.combat] {
        let combat = components.as_mut().unwrap();
        combat.apply_stat_delta(ATTACK_POWER_STAT_ID, -4);
        combat.apply_stat_delta(HEALTH_STAT_ID, -2);
    }
    let before = serde_json::to_value(&def.components).unwrap();
    let before_instance = stored.components.clone();
    let mut draft = EntityPropertyDraft::from_entity_definition(&def);
    draft.visible = true;
    assert!(InspectorSystem::apply_entity_property_draft_to_definition(
        &mut def, &draft
    ));
    assert_eq!(serde_json::to_value(&def.components).unwrap(), before);
    let mut draft = EntityPropertyDraft::from_entity(&stored);
    draft.visible = true;
    assert!(InspectorSystem::apply_entity_property_draft(
        &mut stored,
        &draft
    ));
    assert_eq!(stored.components, before_instance);
}

#[test]
fn definition_stat_edits_survive_spawning_and_wire_round_trip() {
    let (mut def, _) = paired();
    let mut draft = EntityPropertyDraft::from_entity_definition(&def);
    draft.components.combat.health_value = 41;
    draft.components.combat.attack_power_value = 19;
    assert!(InspectorSystem::apply_entity_property_draft_to_definition(
        &mut def, &draft
    ));
    let def: EntityDefinition =
        serde_json::from_value(serde_json::to_value(&def).unwrap()).unwrap();
    let combat = def
        .create_spawn_bundle(IVec2::ZERO, 1)
        .unwrap()
        .optional_components
        .combat
        .unwrap();
    assert_eq!(combat.health, Some(41));
    assert_eq!(combat.current_stat(HEALTH_STAT_ID), Some(41));
    assert_eq!(combat.current_stat(ATTACK_POWER_STAT_ID), Some(19));
}

fn decoration() -> StoredEntity {
    StoredEntity::new(
        build_decoration_entity(
            8,
            DecorationSpec::new(IVec2::new(5, 6), UVec2::new(16, 16), "trees", "oak"),
        ),
        Default::default(),
    )
}

#[test]
fn no_op_decoration_keeps_absent_components_absent() {
    let mut tree = decoration();
    let draft = EntityPropertyDraft::from_entity(&tree);
    let before = serde_json::to_value(&tree).unwrap();
    assert!(!InspectorSystem::apply_entity_property_draft(
        &mut tree, &draft
    ));
    assert!(tree.components.is_empty());
    assert_eq!(serde_json::to_value(&tree).unwrap(), before);
}

fn mixed() -> EditorUI {
    let mut editor = EditorUI::new();
    let mut scene = Scene::new("pond".into());
    scene.add_stored_entity(sample_entity_with_id(1));
    scene.add_stored_entity(decoration());
    editor.scenes = vec![scene];
    editor
}

fn batch(editor: &mut EditorUI, ids: &[u32]) -> bool {
    InspectorSystem::apply_multi_entity_batch_edit_with_undo(
        editor,
        "pond",
        &ids.iter().copied().collect(),
        MultiEntityBatchEdit {
            set_render_layer: Some(7),
            position_delta: Some(IVec2::ONE),
            ..Default::default()
        },
    )
}

#[test]
fn invalid_batch_rejects_missing_entity_and_never_mutates_a_prefix() {
    let mut editor = mixed();
    let before = serde_json::to_value(&editor.scenes).unwrap();
    assert!(!batch(&mut editor, &[1, 8, 42]));
    assert_eq!(serde_json::to_value(&editor.scenes).unwrap(), before);
    assert!(!commands::can_undo(&editor));
}

#[test]
fn invalid_batch_rejects_position_overflow_before_editing_any_entity() {
    let mut editor = mixed();
    editor.scenes[0].entity_mut(8).unwrap().position.x = i32::MAX;
    let before = serde_json::to_value(&editor.scenes).unwrap();
    assert!(!batch(&mut editor, &[1, 8]));
    assert_eq!(serde_json::to_value(&editor.scenes).unwrap(), before);
    assert!(!commands::can_undo(&editor));
}

#[test]
fn mixed_batch_is_one_step_and_a_failed_undo_remains_retryable() {
    let mut editor = mixed();
    let before = serde_json::to_value(&editor.scenes).unwrap();
    assert!(batch(&mut editor, &[1, 8]));
    assert_eq!(editor.command_history.undo_len(), 1);
    let scene = &mut editor.scenes[0];
    assert_eq!(scene.entity(1).unwrap().rendering.render_layer, 7);
    let tree = scene.stored_entity(8).unwrap();
    assert!(tree.components.is_empty());
    assert_eq!(tree.entity.position, IVec2::new(6, 7));
    scene.remove_entity(8);
    assert!(!commands::undo(&mut editor, None));
    assert_eq!(
        editor.scenes[0].entity(1).unwrap().rendering.render_layer,
        7
    );
    editor.scenes[0].add_stored_entity(tree);
    assert!(commands::undo(&mut editor, None));
    assert_eq!(serde_json::to_value(&editor.scenes).unwrap(), before);
    assert!(commands::redo(&mut editor, None));
}

#[test]
fn explicit_footprint_drives_collision_and_does_not_replace_the_legacy_fallback() {
    let (mut def, _) = paired();
    def.rendering.grounding.footprint =
        Some(toki_core::entity::EntityFootprint::new([2, 4], [12, 7]));
    let mut draft = EntityPropertyDraft::from_entity_definition(&def);
    assert_eq!((draft.collision.offset_y, draft.collision.size_x), (4, 12));
    draft.collision.offset_y = 9;
    draft.collision.size_x = 15;
    assert!(InspectorSystem::apply_entity_property_draft_to_definition(
        &mut def, &draft
    ));
    assert_eq!(def.collision.offset, [1, 2]);
    assert_eq!(def.collision.size, [7, 5]);
    let spawned = def.create_entity(IVec2::ZERO, 12).unwrap();
    let collision = spawned.collision_box.unwrap();
    assert_eq!((collision.offset.y, collision.size.x), (9, 15));
}

#[test]
fn quick_health_and_full_inspector_agree_above_the_signed_stat_limit() {
    use crate::{
        config::EditorConfig,
        test_support::{click_label, draw_panel},
    };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("entities/fruit.json");
    fs::create_dir(path.parent().unwrap()).unwrap();
    let (mut full, _) = paired();
    InspectorSystem::save_entity_definition(&full, &path).unwrap();
    let mut config = EditorConfig::default();
    config.set_project_path(dir.path().into());
    let ctx = egui::Context::default();
    let panel = |ui: &mut egui::Ui| {
        InspectorSystem::render_entity_definition_details(ui, "fruit", Some(&config));
    };
    let observed = click_label(&ctx, "13", panel);
    assert!(ctx.wants_keyboard_input(), "{observed:?}");
    let observed = draw_panel(&ctx, vec![egui::Event::Text(u32::MAX.to_string())], panel);
    assert!(observed.contains_key(&u32::MAX.to_string()));
    draw_panel(
        &ctx,
        vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
        panel,
    );
    let quick: EntityDefinition = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    let mut draft = EntityPropertyDraft::from_entity_definition(&full);
    draft.components.combat.health_value = i64::from(u32::MAX);
    assert!(InspectorSystem::apply_entity_property_draft_to_definition(
        &mut full, &draft
    ));
    for def in [quick, full] {
        let combat = def.components.combat.unwrap();
        assert_eq!(combat.health, Some(u32::MAX));
        assert_eq!(combat.base_stat(HEALTH_STAT_ID), Some(i32::MAX));
        assert_eq!(combat.current_stat(HEALTH_STAT_ID), Some(i32::MAX));
        assert_eq!(combat.base_stat(ATTACK_POWER_STAT_ID), Some(9));
    }
}
