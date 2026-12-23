use super::{EditorCommand, EntityPosition, History, IndexedEntity, UndoRedoHistory};
use crate::project::{Project, SceneGraphLayout};
use crate::ui::inspector::build_delete_scene_command;
use crate::ui::rule_graph::RuleGraph;
use crate::ui::EditorUI;
use glam::IVec2;
use tempfile::tempdir;
use toki_core::entity::{
    Entity, EntityRendering, OptionalEntityComponents, PickupDef, StoredEntity,
};
use toki_core::rules::{Rule, RuleAction, RuleCondition, RuleSet, RuleSoundChannel, RuleTrigger};
use toki_core::scene::{SceneAnchor, SceneAnchorFacing, SceneAnchorKind};

fn sample_entity(id: u32, position: IVec2) -> Entity {
    Entity {
        id,
        position,
        size: glam::UVec2::new(16, 16),
        entity_kind: toki_core::entity::EntityKind::Npc,
        category: "creature".to_string(),
        definition_name: Some("npc".to_string().into()),
        persistent_across_saves: false,
        control_role: toki_core::entity::ControlRole::None,
        audio: toki_core::entity::EntityAudioSettings::default(),
        rendering: EntityRendering::default(),
        collision_box: None,
        solid: true,
        active: true,
        movement_accumulator: glam::Vec2::ZERO,
        tags: Vec::new(),
    }
}

fn sample_rule_set() -> RuleSet {
    RuleSet {
        rules: vec![Rule {
            id: "rule_1".to_string(),
            enabled: true,
            priority: 0,
            once: false,
            log_enabled: false,
            trigger: RuleTrigger::OnStart,
            conditions: vec![RuleCondition::Always],
            actions: vec![RuleAction::PlaySound {
                channel: RuleSoundChannel::Movement,
                sound_id: "sfx_start".to_string(),
            }],
        }],
    }
}

fn scene_rules(ui_state: &EditorUI) -> RuleSet {
    ui_state
        .scenes
        .iter()
        .find(|scene| scene.name == "Main Scene")
        .expect("main scene should exist")
        .rules
        .clone()
}

fn scene_graph(ui_state: &EditorUI) -> RuleGraph {
    crate::ui::editor_ui::rule_graph_for_scene(ui_state, "Main Scene")
        .cloned()
        .expect("scene graph should exist")
}

fn seed_scene_graph(ui_state: &mut EditorUI, rules: RuleSet) {
    let graph = RuleGraph::from_rule_set(&rules);
    let scene = ui_state
        .scenes
        .iter_mut()
        .find(|scene| scene.name == "Main Scene")
        .expect("main scene should exist");
    scene.rules = rules;
    crate::ui::editor_ui::set_rule_graph_for_scene(ui_state, "Main Scene".to_string(), graph);
}

fn apply_graph_transition(
    history: &mut UndoRedoHistory,
    ui_state: &mut EditorUI,
    zoom: f32,
    pan: [f32; 2],
    mutate: impl FnOnce(&mut RuleGraph),
) {
    let before_rule_set = scene_rules(ui_state);
    let before_graph = crate::ui::editor_ui::rule_graph_for_scene(ui_state, "Main Scene").cloned();
    let before_layout = crate::ui::editor_context::graph_state(ui_state)
        .layouts_by_scene
        .get("Main Scene")
        .cloned();
    let mut after_graph = before_graph
        .clone()
        .unwrap_or_else(|| RuleGraph::from_rule_set(&before_rule_set));
    mutate(&mut after_graph);
    let after_rule_set = after_graph
        .to_rule_set()
        .expect("mutated graph should remain serializable");

    let mut after_layout = before_layout.clone().unwrap_or_default();
    after_layout.node_positions.clear();
    for node in &after_graph.nodes {
        let Some(node_key) = after_graph.stable_node_key(node.id) else {
            continue;
        };
        after_layout.node_positions.insert(node_key, node.position);
    }
    after_layout.zoom = zoom;
    after_layout.pan = pan;

    assert!(history.execute(
        EditorCommand::update_scene_rules_graph(
            "Main Scene",
            before_rule_set,
            after_rule_set,
            before_graph,
            Some(after_graph),
            before_layout,
            Some(after_layout),
        ),
        ui_state,
        None
    ));
}

fn main_scene_entities(ui_state: &EditorUI) -> Vec<Entity> {
    ui_state
        .scenes
        .iter()
        .find(|scene| scene.name == "Main Scene")
        .expect("main scene should exist")
        .entities()
        .to_vec()
}

fn main_scene(ui_state: &EditorUI) -> toki_core::Scene {
    ui_state
        .scenes
        .iter()
        .find(|scene| scene.name == "Main Scene")
        .expect("main scene should exist")
        .clone()
}

fn sample_stored_item(id: u32, position: IVec2) -> StoredEntity {
    let mut entity = sample_entity(id, position);
    entity.entity_kind = toki_core::entity::EntityKind::Item;
    entity.category = "item".to_string();
    entity.solid = false;
    entity.collision_box = Some(toki_core::collision::CollisionBox {
        offset: glam::IVec2::ZERO,
        size: glam::UVec2::new(12, 12),
        trigger: true,
    });
    StoredEntity::new(
        entity,
        OptionalEntityComponents {
            pickup: Some(PickupDef {
                item_id: "coin".to_string(),
                count: 1,
            }),
            ..Default::default()
        },
    )
}

#[test]
fn delete_scene_command_round_trips_ui_and_project_metadata_with_backing_file() {
    let temp = tempdir().expect("temp dir should exist");
    let project_root = temp.path().to_path_buf();
    std::fs::create_dir_all(project_root.join("scenes")).expect("scenes dir should exist");
    let main_scene_file = project_root.join("scenes").join("Main Scene.json");
    std::fs::write(&main_scene_file, "{\n  \"name\": \"Main Scene\"\n}\n")
        .expect("scene file should exist");

    let mut project = Project::new("TestProject".to_string(), project_root.clone());
    project.metadata.scenes.insert(
        "Main Scene".to_string(),
        "scenes/Main Scene.json".to_string(),
    );
    std::fs::write(
        project.project_file_path(),
        toml::to_string_pretty(&project.metadata).expect("project metadata should serialize"),
    )
    .expect("project metadata should write");

    let mut ui_state = EditorUI::new();
    ui_state.scenes = vec![
        toki_core::Scene::new("Main Scene".to_string()),
        toki_core::Scene::new("Backup Scene".to_string()),
    ];
    ui_state.active_scene = Some("Main Scene".to_string());
    ui_state.set_selection(crate::ui::editor_ui::Selection::Scene(
        "Main Scene".to_string(),
    ));

    let command = build_delete_scene_command(&ui_state, &project, "Main Scene")
        .expect("command should build");

    let mut history = UndoRedoHistory::default();
    assert!(history.execute(command, &mut ui_state, Some(&mut project)));
    assert_eq!(
        ui_state
            .scenes
            .iter()
            .map(|scene| scene.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Backup Scene"]
    );
    assert_eq!(ui_state.active_scene.as_deref(), Some("Backup Scene"));
    assert!(!main_scene_file.exists());
    assert!(!project.metadata.scenes.contains_key("Main Scene"));

    assert!(history.undo(&mut ui_state, Some(&mut project)));
    assert_eq!(
        ui_state
            .scenes
            .iter()
            .map(|scene| scene.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Main Scene", "Backup Scene"]
    );
    assert_eq!(ui_state.active_scene.as_deref(), Some("Main Scene"));
    assert!(main_scene_file.exists());
    assert!(project.metadata.scenes.contains_key("Main Scene"));
}

#[test]
fn delete_scene_command_round_trips_ui_and_project_metadata_without_scene_file() {
    let temp = tempdir().expect("temp dir should exist");
    let project_root = temp.path().to_path_buf();
    let mut project = Project::new("TestProject".to_string(), project_root.clone());
    std::fs::write(
        project.project_file_path(),
        toml::to_string_pretty(&project.metadata).expect("project metadata should serialize"),
    )
    .expect("project metadata should write");

    let mut ui_state = EditorUI::new();
    ui_state.scenes = vec![
        toki_core::Scene::new("Scene 3".to_string()),
        toki_core::Scene::new("Backup Scene".to_string()),
    ];
    ui_state.active_scene = Some("Scene 3".to_string());
    ui_state.set_selection(crate::ui::editor_ui::Selection::Scene(
        "Scene 3".to_string(),
    ));

    let command =
        build_delete_scene_command(&ui_state, &project, "Scene 3").expect("command should build");

    let mut history = UndoRedoHistory::default();
    assert!(history.execute(command, &mut ui_state, Some(&mut project)));
    assert_eq!(
        ui_state
            .scenes
            .iter()
            .map(|scene| scene.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Backup Scene"]
    );
    assert_eq!(ui_state.active_scene.as_deref(), Some("Backup Scene"));
    assert!(!project.metadata.scenes.contains_key("Scene 3"));

    assert!(history.undo(&mut ui_state, Some(&mut project)));
    assert_eq!(
        ui_state
            .scenes
            .iter()
            .map(|scene| scene.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Scene 3", "Backup Scene"]
    );
    assert_eq!(ui_state.active_scene.as_deref(), Some("Scene 3"));
}

#[test]
fn execute_clears_redo_stack_when_new_command_is_applied() {
    let mut ui_state = EditorUI::new();
    let mut history = UndoRedoHistory::default();

    assert!(history.execute(
        EditorCommand::add_entity("Main Scene", sample_entity(1, IVec2::new(1, 1))),
        &mut ui_state,
        None
    ));
    assert!(history.can_undo());
    assert!(!history.can_redo());

    assert!(history.undo(&mut ui_state, None));
    assert!(history.can_redo());

    assert!(history.execute(
        EditorCommand::add_entity("Main Scene", sample_entity(2, IVec2::new(2, 2))),
        &mut ui_state,
        None
    ));
    assert!(history.can_undo());
    assert!(!history.can_redo());
    assert_eq!(history.undo_len(), 1);
    assert_eq!(history.redo_len(), 0);
}

#[test]
fn generic_history_pushes_trims_and_clears_redo() {
    let mut history = History::with_max_size(2);

    history.push(1);
    history.push(2);
    history.push(3);

    assert_eq!(history.undo_len(), 2);
    assert_eq!(history.undo_entry(), Some(3));
    assert_eq!(history.redo_len(), 1);

    history.push(4);
    assert_eq!(history.redo_len(), 0);
}

#[test]
fn add_entity_command_supports_undo_and_redo() {
    let mut ui_state = EditorUI::new();
    let mut history = UndoRedoHistory::default();

    let command = EditorCommand::add_entity("Main Scene", sample_entity(7, IVec2::new(4, 8)));
    assert!(history.execute(command, &mut ui_state, None));
    assert_eq!(main_scene_entities(&ui_state).len(), 1);

    assert!(history.undo(&mut ui_state, None));
    assert!(main_scene_entities(&ui_state).is_empty());

    assert!(history.redo(&mut ui_state, None));
    assert_eq!(main_scene_entities(&ui_state).len(), 1);
}

#[test]
fn add_stored_entity_command_preserves_optional_components_through_undo_redo() {
    let mut ui_state = EditorUI::new();
    let mut history = UndoRedoHistory::default();
    let stored = sample_stored_item(9, IVec2::new(12, 20));

    assert!(history.execute(
        EditorCommand::add_stored_entity("Main Scene", stored.clone()),
        &mut ui_state,
        None
    ));

    let scene = ui_state
        .scenes
        .iter()
        .find(|scene| scene.name == "Main Scene")
        .expect("main scene should exist");
    let placed = scene
        .stored_entity(9)
        .expect("stored entity should exist after add");
    assert!(placed.components.pickup.is_some());

    assert!(history.undo(&mut ui_state, None));
    let scene = ui_state
        .scenes
        .iter()
        .find(|scene| scene.name == "Main Scene")
        .expect("main scene should exist");
    assert!(scene.stored_entity(9).is_none());

    assert!(history.redo(&mut ui_state, None));
    let scene = ui_state
        .scenes
        .iter()
        .find(|scene| scene.name == "Main Scene")
        .expect("main scene should exist");
    let replaced = scene
        .stored_entity(9)
        .expect("stored entity should exist after redo");
    assert!(replaced.components.pickup.is_some());
}

#[test]
fn move_entities_command_round_trips_positions() {
    let mut ui_state = EditorUI::new();
    let mut history = UndoRedoHistory::default();

    let first = sample_entity(1, IVec2::new(10, 20));
    let second = sample_entity(2, IVec2::new(30, 40));
    ui_state
        .scenes
        .iter_mut()
        .find(|scene| scene.name == "Main Scene")
        .expect("main scene should exist")
        .add_entity(first);
    ui_state
        .scenes
        .iter_mut()
        .find(|scene| scene.name == "Main Scene")
        .expect("main scene should exist")
        .add_entity(second);

    let command = EditorCommand::move_entities(
        "Main Scene",
        vec![
            EntityPosition::new(1, IVec2::new(10, 20)),
            EntityPosition::new(2, IVec2::new(30, 40)),
        ],
        vec![
            EntityPosition::new(1, IVec2::new(15, 17)),
            EntityPosition::new(2, IVec2::new(35, 37)),
        ],
    );
    assert!(history.execute(command, &mut ui_state, None));

    let entities = main_scene_entities(&ui_state);
    assert_eq!(
        entities
            .iter()
            .find(|entity| entity.id == 1)
            .expect("first entity should exist")
            .position,
        IVec2::new(15, 17)
    );
    assert_eq!(
        entities
            .iter()
            .find(|entity| entity.id == 2)
            .expect("second entity should exist")
            .position,
        IVec2::new(35, 37)
    );

    assert!(history.undo(&mut ui_state, None));
    let entities = main_scene_entities(&ui_state);
    assert_eq!(
        entities
            .iter()
            .find(|entity| entity.id == 1)
            .expect("first entity should exist")
            .position,
        IVec2::new(10, 20)
    );
    assert_eq!(
        entities
            .iter()
            .find(|entity| entity.id == 2)
            .expect("second entity should exist")
            .position,
        IVec2::new(30, 40)
    );
}

#[test]
fn update_entities_command_restores_previous_state_on_undo() {
    let mut ui_state = EditorUI::new();
    let mut history = UndoRedoHistory::default();

    let before = sample_entity(42, IVec2::new(5, 5));
    ui_state
        .scenes
        .iter_mut()
        .find(|scene| scene.name == "Main Scene")
        .expect("main scene should exist")
        .add_entity(before.clone());

    let mut after = before.clone();
    after.rendering.visible = false;
    after.rendering.render_layer = 9;

    let command = EditorCommand::update_entities(
        "Main Scene",
        vec![StoredEntity::new(
            before.clone(),
            OptionalEntityComponents::default(),
        )],
        vec![StoredEntity::new(
            after.clone(),
            OptionalEntityComponents::default(),
        )],
    );
    assert!(history.execute(command, &mut ui_state, None));

    let entity = main_scene_entities(&ui_state)
        .into_iter()
        .find(|entity| entity.id == 42)
        .expect("entity should exist");
    assert!(!entity.rendering.visible);
    assert_eq!(entity.rendering.render_layer, 9);

    assert!(history.undo(&mut ui_state, None));
    let entity = main_scene_entities(&ui_state)
        .into_iter()
        .find(|entity| entity.id == 42)
        .expect("entity should exist");
    assert!(entity.rendering.visible);
    assert_eq!(entity.rendering.render_layer, 0);
}

#[test]
fn remove_entities_command_restores_original_order_on_undo() {
    let mut ui_state = EditorUI::new();
    let mut history = UndoRedoHistory::default();

    let entities = [
        sample_entity(1, IVec2::new(0, 0)),
        sample_entity(2, IVec2::new(16, 0)),
        sample_entity(3, IVec2::new(32, 0)),
    ];
    ui_state
        .scenes
        .iter_mut()
        .find(|scene| scene.name == "Main Scene")
        .expect("main scene should exist")
        .add_entity(entities[0].clone());
    ui_state
        .scenes
        .iter_mut()
        .find(|scene| scene.name == "Main Scene")
        .expect("main scene should exist")
        .add_entity(entities[1].clone());
    ui_state
        .scenes
        .iter_mut()
        .find(|scene| scene.name == "Main Scene")
        .expect("main scene should exist")
        .add_entity(entities[2].clone());

    let command = EditorCommand::remove_entities(
        "Main Scene",
        vec![
            IndexedEntity {
                index: 0,
                entity: toki_core::entity::StoredEntity::new(
                    entities[0].clone(),
                    Default::default(),
                ),
            },
            IndexedEntity {
                index: 2,
                entity: toki_core::entity::StoredEntity::new(
                    entities[2].clone(),
                    Default::default(),
                ),
            },
        ],
    );
    assert!(history.execute(command, &mut ui_state, None));
    let ids = main_scene_entities(&ui_state)
        .into_iter()
        .map(|entity| entity.id)
        .collect::<Vec<_>>();
    assert_eq!(ids, vec![2]);

    assert!(history.undo(&mut ui_state, None));
    let ids = main_scene_entities(&ui_state)
        .into_iter()
        .map(|entity| entity.id)
        .collect::<Vec<_>>();
    assert_eq!(ids, vec![1, 2, 3]);
}

#[test]
fn execute_noop_command_does_not_affect_history() {
    let mut ui_state = EditorUI::new();
    let mut history = UndoRedoHistory::default();

    let command = EditorCommand::add_entity("Missing Scene", sample_entity(1, IVec2::new(0, 0)));
    assert!(!history.execute(command, &mut ui_state, None));
    assert_eq!(history.undo_len(), 0);
    assert_eq!(history.redo_len(), 0);
    assert!(!history.can_undo());
    assert!(!history.can_redo());
}

#[test]
fn update_scene_rules_graph_command_round_trips_rules_graph_and_layout() {
    let mut ui_state = EditorUI::new();
    let mut history = UndoRedoHistory::default();

    let before_rule_set = RuleSet::default();
    let after_rule_set = RuleSet {
        rules: vec![Rule {
            id: "rule_1".to_string(),
            enabled: true,
            priority: 0,
            once: false,
            log_enabled: false,
            trigger: RuleTrigger::OnStart,
            conditions: vec![RuleCondition::Always],
            actions: vec![RuleAction::PlaySound {
                channel: RuleSoundChannel::Movement,
                sound_id: "sfx_start".to_string(),
            }],
        }],
    };

    let before_graph = None;
    let after_graph = Some(RuleGraph::from_rule_set(&after_rule_set));
    let before_layout = None;
    let mut after_layout = SceneGraphLayout::default();
    after_layout
        .node_positions
        .insert("rule_1::trigger".to_string(), [12.0, 34.0]);
    after_layout.zoom = 1.25;
    after_layout.pan = [32.0, 48.0];

    let command = EditorCommand::update_scene_rules_graph(
        "Main Scene",
        before_rule_set.clone(),
        after_rule_set.clone(),
        before_graph,
        after_graph.clone(),
        before_layout,
        Some(after_layout.clone()),
    );
    assert!(history.execute(command, &mut ui_state, None));

    let scene = ui_state
        .scenes
        .iter()
        .find(|scene| scene.name == "Main Scene")
        .expect("main scene should exist");
    assert_eq!(scene.rules, after_rule_set);
    assert_eq!(
        crate::ui::editor_ui::rule_graph_for_scene(&ui_state, "Main Scene"),
        after_graph.as_ref()
    );
    let layout = ui_state
        .rule_graph_context()
        .graph
        .layouts_by_scene
        .get("Main Scene")
        .expect("graph layout should exist");
    assert_eq!(layout.node_positions, after_layout.node_positions);
    assert_eq!(layout.zoom, after_layout.zoom);
    assert_eq!(layout.pan, after_layout.pan);

    assert!(history.undo(&mut ui_state, None));
    let scene = ui_state
        .scenes
        .iter()
        .find(|scene| scene.name == "Main Scene")
        .expect("main scene should exist");
    assert_eq!(scene.rules, before_rule_set);
    assert!(crate::ui::editor_ui::rule_graph_for_scene(&ui_state, "Main Scene").is_none());
    assert!(!crate::ui::editor_context::graph_state_mut(&mut ui_state)
        .layouts_by_scene
        .contains_key("Main Scene"));
}

#[test]
fn update_scene_command_round_trips_scene_metadata_and_anchors() {
    let mut ui_state = EditorUI::new();
    let mut history = UndoRedoHistory::default();

    let before = main_scene(&ui_state);
    let mut after = before.clone();
    after.background_music_track_id = Some("lavandia".to_string());
    after.anchors.push(SceneAnchor {
        id: "from_forest".to_string(),
        kind: SceneAnchorKind::SpawnPoint,
        position: IVec2::new(64, 96),
        facing: Some(SceneAnchorFacing::Left),
    });

    let command = EditorCommand::update_scene("Main Scene", before.clone(), after.clone());
    assert!(history.execute(command, &mut ui_state, None));

    let updated = main_scene(&ui_state);
    assert_eq!(
        updated.background_music_track_id,
        Some("lavandia".to_string())
    );
    assert_eq!(updated.anchors.len(), 1);
    assert_eq!(updated.anchors[0].id, "from_forest");

    assert!(history.undo(&mut ui_state, None));
    let restored = main_scene(&ui_state);
    assert_eq!(
        restored.background_music_track_id,
        before.background_music_track_id
    );
    assert!(restored.anchors.is_empty());

    assert!(history.redo(&mut ui_state, None));
    let redone = main_scene(&ui_state);
    assert_eq!(
        redone.background_music_track_id,
        Some("lavandia".to_string())
    );
    assert_eq!(redone.anchors.len(), 1);
}

#[test]
fn graph_connect_and_disconnect_operations_are_undoable() {
    let mut ui_state = EditorUI::new();
    let mut history = UndoRedoHistory::default();
    seed_scene_graph(&mut ui_state, sample_rule_set());

    let graph_before = scene_graph(&ui_state);
    let trigger = graph_before.chains[0].trigger_node_id;
    let sequence = graph_before
        .chain_node_sequence(trigger)
        .expect("chain sequence should resolve");
    let condition = sequence[1];
    let action = sequence[2];

    apply_graph_transition(&mut history, &mut ui_state, 1.0, [16.0, 16.0], |graph| {
        assert!(graph.disconnect_nodes(condition, action));
    });
    assert!(!scene_graph(&ui_state)
        .edges
        .iter()
        .any(|edge| edge.from == condition && edge.to == action));

    apply_graph_transition(&mut history, &mut ui_state, 1.0, [16.0, 16.0], |graph| {
        graph
            .connect_nodes(condition, action)
            .expect("reconnect should succeed");
    });
    assert!(scene_graph(&ui_state)
        .edges
        .iter()
        .any(|edge| edge.from == condition && edge.to == action));

    assert!(history.undo(&mut ui_state, None));
    assert!(!scene_graph(&ui_state)
        .edges
        .iter()
        .any(|edge| edge.from == condition && edge.to == action));
    assert!(history.undo(&mut ui_state, None));
    assert!(scene_graph(&ui_state)
        .edges
        .iter()
        .any(|edge| edge.from == condition && edge.to == action));
}

#[test]
fn graph_node_rule_deletion_is_undoable() {
    let mut ui_state = EditorUI::new();
    let mut history = UndoRedoHistory::default();
    let mut rules = sample_rule_set();
    rules.rules.push(Rule {
        id: "rule_2".to_string(),
        enabled: true,
        priority: 0,
        once: false,
        log_enabled: false,
        trigger: RuleTrigger::OnUpdate,
        conditions: vec![RuleCondition::Always],
        actions: vec![RuleAction::PlaySound {
            channel: RuleSoundChannel::Movement,
            sound_id: "sfx_loop".to_string(),
        }],
    });
    seed_scene_graph(&mut ui_state, rules);
    let trigger_to_remove = scene_graph(&ui_state).chains[0].trigger_node_id;

    apply_graph_transition(&mut history, &mut ui_state, 1.0, [16.0, 16.0], |graph| {
        graph
            .remove_node(trigger_to_remove)
            .expect("trigger deletion should remove full rule chain");
    });
    assert_eq!(scene_rules(&ui_state).rules.len(), 1);

    assert!(history.undo(&mut ui_state, None));
    assert_eq!(scene_rules(&ui_state).rules.len(), 2);
    assert!(history.redo(&mut ui_state, None));
    assert_eq!(scene_rules(&ui_state).rules.len(), 1);
}

#[test]
fn layout_reset_like_updates_are_undoable() {
    let mut ui_state = EditorUI::new();
    let mut history = UndoRedoHistory::default();
    seed_scene_graph(&mut ui_state, sample_rule_set());

    let mut initial_layout = SceneGraphLayout {
        zoom: 1.2,
        pan: [8.0, 12.0],
        ..SceneGraphLayout::default()
    };
    {
        let graph = scene_graph(&ui_state);
        for (index, node) in graph.nodes.iter().enumerate() {
            if let Some(key) = graph.stable_node_key(node.id) {
                initial_layout
                    .node_positions
                    .insert(key, [24.0 + index as f32 * 32.0, 48.0]);
            }
        }
    }
    ui_state
        .rule_graph_context_mut()
        .graph
        .layouts_by_scene
        .insert("Main Scene".to_string(), initial_layout.clone());

    apply_graph_transition(&mut history, &mut ui_state, 0.8, [16.0, 16.0], |graph| {
        let node_ids = graph.nodes.iter().map(|node| node.id).collect::<Vec<_>>();
        for (index, node_id) in node_ids.into_iter().enumerate() {
            graph
                .set_node_position(node_id, [100.0 + index as f32 * 40.0, 180.0])
                .expect("node position should update");
        }
    });
    let updated_layout = ui_state
        .rule_graph_context()
        .graph
        .layouts_by_scene
        .get("Main Scene")
        .expect("updated layout should exist");
    assert_eq!(updated_layout.zoom, 0.8);
    assert_eq!(updated_layout.pan, [16.0, 16.0]);

    assert!(history.undo(&mut ui_state, None));
    let restored_layout = ui_state
        .rule_graph_context()
        .graph
        .layouts_by_scene
        .get("Main Scene")
        .expect("restored layout should exist");
    assert_eq!(restored_layout.zoom, initial_layout.zoom);
    assert_eq!(restored_layout.pan, initial_layout.pan);
    assert_eq!(
        restored_layout.node_positions,
        initial_layout.node_positions
    );
}

#[test]
fn inspector_like_node_edit_updates_are_undoable() {
    let mut ui_state = EditorUI::new();
    let mut history = UndoRedoHistory::default();
    seed_scene_graph(&mut ui_state, sample_rule_set());

    let graph = scene_graph(&ui_state);
    let trigger = graph.chains[0].trigger_node_id;
    let sequence = graph
        .chain_node_sequence(trigger)
        .expect("chain sequence should resolve");
    let action_node = sequence[2];

    apply_graph_transition(&mut history, &mut ui_state, 1.0, [16.0, 16.0], |graph| {
        graph
            .set_action_for_node(
                action_node,
                RuleAction::PlayMusic {
                    track_id: "lavandia".to_string(),
                },
            )
            .expect("action update should succeed");
    });
    assert!(matches!(
        &scene_rules(&ui_state).rules[0].actions[0],
        RuleAction::PlayMusic { track_id } if track_id == "lavandia"
    ));

    assert!(history.undo(&mut ui_state, None));
    assert!(matches!(
        &scene_rules(&ui_state).rules[0].actions[0],
        RuleAction::PlaySound { .. }
    ));
}

#[test]
fn ui_rule_mutation_paths_route_through_command_history_layer() {
    let panels_src = include_str!("panels.rs");
    let inspector_src = include_str!("inspector.rs");
    assert!(
        !panels_src.contains("scenes[scene_index].rules ="),
        "panels should not write scene rules directly"
    );
    assert!(
        !inspector_src.contains("scenes[scene_index].rules ="),
        "inspector should not write scene rules directly"
    );
}

#[test]
fn default_history_evicts_only_the_oldest_of_257_edits() {
    let mut history = History::default();
    for edit in 0..257 {
        history.push(edit);
    }
    for edit in (1..257).rev() {
        assert_eq!(history.undo_entry(), Some(edit));
    }
    assert_eq!(history.undo_entry(), None);
    assert_eq!(history.redo_len(), 256);
}

#[test]
fn rejected_scene_deletion_preserves_scene_and_history_until_retry() {
    let root = tempdir().unwrap();
    let mut project = Project::new("Project".into(), root.path().into());
    std::fs::create_dir(root.path().join("scenes")).unwrap();
    let path = root.path().join("scenes/pond.json");
    std::fs::write(&path, "{}").unwrap();
    project
        .metadata
        .scenes
        .insert("pond".into(), "scenes/pond.json".into());
    let file = project.project_file_path();
    project.save_metadata().unwrap();
    let mut editor = EditorUI::new();
    editor.scenes = vec![
        toki_core::Scene::new("pond".into()),
        toki_core::Scene::new("town".into()),
    ];
    editor.active_scene = Some("pond".into());
    let cmd = build_delete_scene_command(&editor, &project, "pond").unwrap();
    let original = root.path().join("original");
    std::fs::rename(&file, &original).unwrap();
    std::fs::create_dir(&file).unwrap();
    let mut history = UndoRedoHistory::default();
    assert!(!history.execute(cmd.clone(), &mut editor, Some(&mut project)));
    assert_eq!(
        (editor.scenes.len(), path.exists(), history.can_undo()),
        (2, true, false)
    );
    assert_eq!(editor.active_scene.as_deref(), Some("pond"));
    assert!(project.metadata.scenes.contains_key("pond"));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{}");
    std::fs::remove_dir(&file).unwrap();
    std::fs::rename(original, &file).unwrap();
    assert!(history.execute(cmd, &mut editor, Some(&mut project)));
    assert_eq!(history.undo_len(), 1);
    assert!(!path.exists());
}

#[test]
fn refused_undo_and_redo_preserve_selection_files_and_retryable_history() {
    use crate::ui::editor_ui::Selection;
    use std::fs;
    let root = tempdir().unwrap();
    let mut project = Project::new("project".into(), root.path().into());
    project.save_metadata().unwrap();
    let path = root.path().join("scenes/main.json");
    fs::create_dir(path.parent().unwrap()).unwrap();
    fs::write(&path, "original scene").unwrap();
    let mut editor = EditorUI::new();
    editor.scenes = vec![
        toki_core::Scene::new("main".into()),
        toki_core::Scene::new("backup".into()),
    ];
    editor.active_scene = Some("main".into());
    editor.set_selection(Selection::Scene("main".into()));
    let mut history = UndoRedoHistory::default();
    let cmd = build_delete_scene_command(&editor, &project, "main").unwrap();
    assert!(history.execute(cmd, &mut editor, Some(&mut project)));
    let deleted = fs::read(project.project_file_path()).unwrap();
    fs::create_dir(&path).unwrap();
    assert!(!history.undo(&mut editor, Some(&mut project)));
    assert_eq!(editor.scenes.len(), 1);
    assert_eq!(editor.active_scene.as_deref(), Some("backup"));
    assert_eq!(editor.selection, Some(Selection::Scene("backup".into())));
    assert_eq!(fs::read(project.project_file_path()).unwrap(), deleted);
    assert_eq!((history.undo_len(), history.redo_len()), (1, 0));
    fs::remove_dir(&path).unwrap();
    assert!(history.undo(&mut editor, Some(&mut project)));
    fs::write(&path, "intervening edit").unwrap();
    assert!(!history.redo(&mut editor, Some(&mut project)));
    assert_eq!(editor.scenes.len(), 2);
    assert_eq!(editor.selection, Some(Selection::Scene("main".into())));
    assert_eq!(fs::read_to_string(&path).unwrap(), "intervening edit");
    assert_eq!((history.undo_len(), history.redo_len()), (0, 1));
    fs::write(&path, "original scene").unwrap();
    assert!(history.redo(&mut editor, Some(&mut project)));
    assert_eq!(editor.scenes.len(), 1);
    assert!(!path.exists());
}

#[test]
fn delete_restores_only_the_removed_scenes_graph_and_layout_on_undo() {
    let dir = tempdir().unwrap();
    let mut project = Project::new("pond".into(), dir.path().into());
    project.save_metadata().unwrap();
    let mut ui = EditorUI::new();
    let mut graph = RuleGraph::from_rule_set(&ui.scenes[0].rules);
    graph.add_condition_node(RuleCondition::Always).unwrap();
    let state = crate::ui::editor_context::graph_state_mut(&mut ui);
    state
        .rule_graphs_by_scene
        .insert("Main Scene".into(), graph.clone());
    state.layouts_by_scene.insert(
        "Main Scene".into(),
        SceneGraphLayout {
            zoom: 1.8,
            ..Default::default()
        },
    );
    let cmd = build_delete_scene_command(&ui, &project, "Main Scene").unwrap();
    let mut history = UndoRedoHistory::default();
    assert!(history.execute(cmd, &mut ui, Some(&mut project)));
    let state = crate::ui::editor_context::graph_state(&ui);
    assert!(!state.rule_graphs_by_scene.contains_key("Main Scene"));
    assert!(!state.layouts_by_scene.contains_key("Main Scene"));
    assert!(history.undo(&mut ui, Some(&mut project)));
    let state = crate::ui::editor_context::graph_state(&ui);
    assert_eq!(state.rule_graphs_by_scene["Main Scene"], graph);
    assert_eq!(state.layouts_by_scene["Main Scene"].zoom, 1.8);
}
