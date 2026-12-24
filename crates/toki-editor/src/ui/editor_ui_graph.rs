use super::EditorUI;
use crate::editor_services::commands as editor_commands;
use crate::project::SceneGraphLayout;
use crate::ui::rule_graph::RuleGraph;
use crate::ui::undo_redo::EditorCommand;
use std::collections::HashMap;
use toki_core::rules::RuleSet;

#[derive(Debug, Clone)]
pub struct SceneRulesGraphCommandData {
    pub before_rule_set: RuleSet,
    pub after_rule_set: RuleSet,
    pub before_graph: Option<RuleGraph>,
    pub after_graph: RuleGraph,
    pub before_layout: Option<SceneGraphLayout>,
    pub zoom: f32,
    pub pan: [f32; 2],
}

pub(crate) fn load_graph_layouts_from_project(
    ui_state: &mut EditorUI,
    graph_layouts: &HashMap<String, SceneGraphLayout>,
) {
    crate::ui::editor_context::graph_state_mut(ui_state).layouts_by_scene = graph_layouts.clone();
    let state = crate::ui::editor_context::graph_state_mut(ui_state);
    state.layout_dirty = false;
    state.awaiting_scene_save.clear();
}

pub(crate) fn load_rule_graph_drafts_from_project(
    ui_state: &mut EditorUI,
    drafts: &HashMap<String, RuleGraph>,
) {
    crate::ui::editor_context::graph_state_mut(ui_state).rule_graphs_by_scene = drafts.clone();
}

pub(crate) fn export_graph_layouts_for_project(
    ui_state: &EditorUI,
) -> HashMap<String, SceneGraphLayout> {
    crate::ui::editor_context::graph_state(ui_state)
        .layouts_by_scene
        .clone()
}

pub(crate) fn is_graph_layout_dirty(ui_state: &EditorUI) -> bool {
    crate::ui::editor_context::graph_state(ui_state).layout_dirty
}

pub(crate) fn clear_graph_layout_dirty(ui_state: &mut EditorUI) {
    crate::ui::editor_context::graph_state_mut(ui_state).layout_dirty = false;
}

pub(crate) fn graph_layout_position(
    ui_state: &EditorUI,
    scene_name: &str,
    node_key: &str,
) -> Option<[f32; 2]> {
    crate::ui::editor_context::graph_state(ui_state)
        .layouts_by_scene
        .get(scene_name)
        .and_then(|layout| layout.node_positions.get(node_key).copied())
}

pub(crate) fn graph_view_for_scene(ui_state: &EditorUI, scene_name: &str) -> (f32, [f32; 2]) {
    if let Some(layout) = crate::ui::editor_context::graph_state(ui_state)
        .layouts_by_scene
        .get(scene_name)
    {
        (layout.zoom, layout.pan)
    } else {
        (1.0, [16.0, 16.0])
    }
}

pub(crate) fn set_graph_view_for_scene(
    ui_state: &mut EditorUI,
    scene_name: &str,
    zoom: f32,
    pan: [f32; 2],
) {
    let layout = crate::ui::editor_context::graph_state_mut(ui_state)
        .layouts_by_scene
        .entry(scene_name.to_string())
        .or_default();
    if (layout.zoom - zoom).abs() > f32::EPSILON || layout.pan != pan {
        layout.zoom = zoom;
        layout.pan = pan;
        crate::ui::editor_context::graph_state_mut(ui_state).layout_dirty = true;
    }
}

pub(crate) fn build_scene_graph_layout_snapshot(
    ui_state: &EditorUI,
    scene_name: &str,
    graph: &RuleGraph,
    zoom: f32,
    pan: [f32; 2],
    base_layout: Option<SceneGraphLayout>,
) -> SceneGraphLayout {
    let mut layout = base_layout.unwrap_or_else(|| {
        crate::ui::editor_context::graph_state(ui_state)
            .layouts_by_scene
            .get(scene_name)
            .cloned()
            .unwrap_or_default()
    });
    layout.node_positions.clear();
    for node in &graph.nodes {
        let Some(node_key) = graph.stable_node_key(node.id) else {
            continue;
        };
        layout.node_positions.insert(node_key, node.position);
    }
    layout.zoom = zoom;
    layout.pan = pan;
    layout
}

pub(crate) fn edit_scene_rules(
    ui: &mut EditorUI,
    scene_name: &str,
    before_rules: RuleSet,
    edited_rules: RuleSet,
) -> bool {
    if before_rules == edited_rules {
        return false;
    }
    let before_graph = rule_graph_for_scene(ui, scene_name).cloned();
    let mut after_graph = before_graph
        .clone()
        .unwrap_or_else(|| RuleGraph::from_rule_set(&before_rules));
    if let Err(message) = after_graph.apply_rule_edits(&before_rules, &edited_rules) {
        ui.project.error = Some(message);
        return false;
    }
    let before_layout = crate::ui::editor_context::graph_state(ui)
        .layouts_by_scene
        .get(scene_name)
        .cloned();
    let (zoom, pan) = graph_view_for_scene(ui, scene_name);
    execute_scene_rules_graph_command(
        ui,
        scene_name,
        SceneRulesGraphCommandData {
            before_rule_set: before_rules,
            after_rule_set: edited_rules,
            before_graph,
            after_graph,
            before_layout,
            zoom,
            pan,
        },
    )
}

pub(crate) fn execute_scene_rules_graph_command(
    ui_state: &mut EditorUI,
    scene_name: &str,
    data: SceneRulesGraphCommandData,
) -> bool {
    let Some(scene) = ui_state
        .scenes
        .iter()
        .find(|scene| scene.name == scene_name)
    else {
        return false;
    };
    if scene.rules != data.before_rule_set {
        ui_state.project.error = Some(format!(
            "Rules in '{scene_name}' changed. Reopen the rule and retry."
        ));
        return false;
    }
    if let Some(review) = crate::ui::rule_browser::SharedChange::preview(scene_name, &data) {
        ui_state.rule_browser.shared = Some(review);
        return false;
    }
    publish_graph_edit(ui_state, scene_name, data)
}

pub(crate) fn publish_graph_edit(
    ui_state: &mut EditorUI,
    scene_name: &str,
    data: SceneRulesGraphCommandData,
) -> bool {
    let after_layout = build_scene_graph_layout_snapshot(
        ui_state,
        scene_name,
        &data.after_graph,
        data.zoom,
        data.pan,
        data.before_layout.clone(),
    );
    editor_commands::execute(
        ui_state,
        EditorCommand::update_scene_rules_graph(
            scene_name.to_string(),
            data.before_rule_set,
            data.after_rule_set,
            data.before_graph,
            Some(data.after_graph),
            data.before_layout,
            Some(after_layout),
        ),
    )
}

#[cfg(test)]
pub(crate) fn sync_rule_graph_with_rule_set(
    ui_state: &mut EditorUI,
    scene_name: &str,
    rule_set: &RuleSet,
) {
    let graph = crate::ui::editor_context::graph_state_mut(ui_state)
        .rule_graphs_by_scene
        .entry(scene_name.to_owned())
        .or_insert_with(|| RuleGraph::from_rule_set(rule_set));
    let Ok(before) = graph.to_rule_set() else {
        // A branching or unfinished draft is still the user's working graph.
        return;
    };
    if before == *rule_set {
        return;
    }
    if let Err(error) = graph.apply_rule_edits(&before, rule_set) {
        ui_state.project.error = Some(format!(
            "Graph '{scene_name}' could not be updated. {error}"
        ));
    }
}

pub(crate) fn rule_graph_for_scene<'a>(
    ui_state: &'a EditorUI,
    scene_name: &str,
) -> Option<&'a RuleGraph> {
    crate::ui::editor_context::graph_state(ui_state)
        .rule_graphs_by_scene
        .get(scene_name)
}

pub(crate) fn set_rule_graph_for_scene(
    ui_state: &mut EditorUI,
    scene_name: String,
    graph: RuleGraph,
) {
    crate::ui::editor_context::graph_state_mut(ui_state)
        .rule_graphs_by_scene
        .insert(scene_name, graph);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::{editor_ui, rule_graph::RuleGraph, EditorUI};
    use toki_core::rules::RuleCondition;

    #[test]
    fn unchanged_rules_do_not_create_a_graph_or_history() {
        let mut editor = EditorUI::new();
        editor.scenes = vec![toki_core::Scene::new("pond".into())];
        assert!(!edit_scene_rules(
            &mut editor,
            "pond",
            Default::default(),
            Default::default()
        ));
        assert!(editor_ui::rule_graph_for_scene(&editor, "pond").is_none());
        assert!(!editor_commands::can_undo(&editor));
    }

    #[test]
    fn stale_rule_edit_does_not_replace_a_more_recent_scene_edit() {
        let mut editor = EditorUI::new();
        let mut scene = toki_core::Scene::new("pond".into());
        scene.rules =
            serde_json::from_str(r#"{"rules":[{"id":"intervening","trigger":"OnStart"}]}"#)
                .unwrap();
        let current = scene.rules.clone();
        let mut edited = current.clone();
        edited.rules[0].id = "stale".into();
        editor.scenes = vec![scene];
        assert!(!edit_scene_rules(
            &mut editor,
            "pond",
            Default::default(),
            edited
        ));
        assert_eq!(editor.scenes[0].rules, current);
        assert!(editor_ui::rule_graph_for_scene(&editor, "pond").is_none());
        assert!(!editor_commands::can_undo(&editor));
    }

    #[test]
    fn flat_priority_edit_preserves_detached_work_through_undo_redo() {
        let mut editor = EditorUI::new();
        let mut scene = toki_core::Scene::new("pond".into());
        scene.rules = serde_json::from_str(
            r#"{"rules":[{
            "id":"visit","trigger":"OnStart","actions":[{"ClearFlag":{"flag":"C"}}]
        }]}"#,
        )
        .unwrap();
        let before = scene.rules.clone();
        let mut graph = RuleGraph::from_rule_set(&before);
        let id = graph.add_condition_node(RuleCondition::Always).unwrap();
        graph.set_node_position(id, [77., 545.]).unwrap();
        editor_ui::set_rule_graph_for_scene(&mut editor, "pond".into(), graph);
        editor.scenes = vec![scene];
        let mut edited = before.clone();
        edited.rules[0].priority += 1;
        edit_scene_rules(&mut editor, "pond", before.clone(), edited.clone());
        let check = |editor: &EditorUI, rules: &toki_core::rules::RuleSet| {
            assert_eq!(&editor.scenes[0].rules, rules);
            let graph = editor_ui::rule_graph_for_scene(editor, "pond").unwrap();
            assert!(graph
                .nodes
                .iter()
                .any(|n| n.id == id && n.position == [77., 545.]));
        };
        check(&editor, &edited);
        assert!(editor_commands::undo(&mut editor, None));
        check(&editor, &before);
        assert!(editor_commands::redo(&mut editor, None));
        check(&editor, &edited);
    }
}
