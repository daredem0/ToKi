//! Context and helper structs for rule graph node editing.

use crate::config::EditorConfig;
use crate::project::SceneGraphLayout;
use crate::rule_graph_ui::rule_graph_node_badges;
use crate::ui::inspector::InspectorSystem;
use crate::ui::rule_graph::RuleGraph;
use crate::ui::EditorUI;

use super::super::RuleAudioChoices;

/// Parameters for node editing operations.
pub(super) struct NodeEditParams<'a> {
    pub scene_name: &'a str,
    pub node_key: &'a str,
    pub node_id: u64,
    pub flags: &'a [toki_core::project_runtime::ProjectFlagDefinition],
}

/// Context for node editor operations, captures state before modifications.
pub(super) struct NodeEditorContext {
    pub scene_index: usize,
    pub before_rules: toki_core::rules::RuleSet,
    pub before_graph: Option<RuleGraph>,
    pub before_layout: Option<SceneGraphLayout>,
    pub node_badges: std::collections::HashMap<u64, String>,
    pub audio_choices: RuleAudioChoices,
}

impl NodeEditorContext {
    /// Creates context and returns both the graph (for mutation) and the context (for read-only data).
    pub fn new(
        ui_state: &mut EditorUI,
        scene_name: &str,
        _node_key: &str,
        config: Option<&EditorConfig>,
    ) -> Option<(RuleGraph, Self)> {
        let scene_index = ui_state.scenes.iter().position(|s| s.name == scene_name)?;
        let scene_rules = ui_state.scenes[scene_index].rules.clone();
        let before_rules = scene_rules.clone();
        let before_graph =
            crate::ui::editor_ui::rule_graph_for_scene(ui_state, scene_name).cloned();
        let before_layout = crate::ui::editor_context::graph_state(ui_state)
            .layouts_by_scene
            .get(scene_name)
            .cloned();

        crate::ui::editor_ui::sync_rule_graph_with_rule_set(ui_state, scene_name, &scene_rules);

        let graph = crate::ui::editor_ui::rule_graph_for_scene(ui_state, scene_name)
            .cloned()
            .unwrap_or_else(|| RuleGraph::from_rule_set(&scene_rules));
        let node_badges = rule_graph_node_badges(&graph);
        let audio_choices = InspectorSystem::load_rule_audio_choices(config);
        let ctx = Self {
            scene_index,
            before_rules,
            before_graph,
            before_layout,
            node_badges,
            audio_choices,
        };

        Some((graph, ctx))
    }
}
