//! Rule graph node editing inspector UI.
//!
//! This module provides the UI for editing rule graph nodes in the inspector panel.
//!
//! # Module Structure
//!
//! - `context`: Editor context and helper structs
//! - shared crate-level `rule_graph_ui`: summary generation and connection handling
//! - `shared_editors`: Common editor widgets (target, key, etc.)
//! - `trigger_editor`: Trigger node editing
//! - `condition_editor`: Condition node editing
//! - `action_editor`: Action node editing

mod action_editor;
mod condition_editor;
mod context;
mod shared_editors;
mod trigger_editor;

use super::*;
use crate::rule_graph_ui::{
    build_connectable_nodes, collect_connection_ids, process_pending_operations,
    render_connections_list, render_node_action_buttons, RuleGraphSummaryStyle,
};

use context::{NodeEditParams, NodeEditorContext};

impl InspectorSystem {
    pub(in super::super) fn render_selected_rule_graph_node_editor(
        ui: &mut egui::Ui,
        ui_state: &mut EditorUI,
        scene_name: &str,
        node_key: &str,
        flags: &[toki_core::project_runtime::ProjectFlagDefinition],
        config: Option<&EditorConfig>,
    ) -> bool {
        let Some((mut graph, ctx)) = NodeEditorContext::new(ui_state, scene_name, node_key, config)
        else {
            ui.label("Scene not found.");
            return false;
        };

        let Some(node_id) = graph.node_id_for_stable_key(node_key) else {
            ui.colored_label(
                egui::Color32::from_rgb(255, 210, 80),
                "Selected node no longer exists.",
            );
            return false;
        };

        let Some(node_kind) = graph
            .nodes
            .iter()
            .find(|n| n.id == node_id)
            .map(|n| n.kind.clone())
        else {
            ui.colored_label(
                egui::Color32::from_rgb(255, 120, 120),
                "Failed to resolve selected node.",
            );
            return false;
        };

        super::compiled_node_hints(ui, &graph, node_id);
        let params = NodeEditParams {
            flags,
            scene_name,
            node_key,
            node_id,
        };
        let mut graph_mutated = false;
        if let Some(mut log_enabled) = graph.logging_for_node(node_id) {
            if ui
                .checkbox(&mut log_enabled, "Log Rule Events")
                .on_hover_text(
                    "Emit info logs when this rule's trigger, passing conditions, and actions fire at runtime",
                )
                .changed()
            {
                if let Err(error) = graph.set_logging_for_node(node_id, log_enabled) {
                    ui.colored_label(
                        egui::Color32::from_rgb(255, 120, 120),
                        format!("Failed to update rule logging: {:?}", error),
                    );
                } else {
                    graph_mutated = true;
                }
            }
            ui.separator();
        }
        graph_mutated |=
            Self::render_node_kind_editor(ui, ui_state, &params, &node_kind, &mut graph, &ctx);

        ui.separator();
        let (outgoing_ids, incoming_ids) = collect_connection_ids(&graph, node_id);
        let connectable_to = build_connectable_nodes(
            &graph,
            &ctx.node_badges,
            node_id,
            &outgoing_ids,
            false,
            RuleGraphSummaryStyle::Detailed,
        );
        let connectable_from = build_connectable_nodes(
            &graph,
            &ctx.node_badges,
            node_id,
            &incoming_ids,
            true,
            RuleGraphSummaryStyle::Detailed,
        );

        let action_result = render_node_action_buttons(
            ui,
            scene_name,
            node_id,
            &mut graph,
            &connectable_from,
            &connectable_to,
        );

        ui.separator();
        let pending_disconnect = render_connections_list(
            ui,
            &graph,
            &ctx.node_badges,
            node_id,
            RuleGraphSummaryStyle::Detailed,
        );
        let (ops_mutated, ops_error) =
            process_pending_operations(&mut graph, node_id, &action_result, pending_disconnect);
        graph_mutated |= ops_mutated;

        if let Some(message) = ops_error {
            ui.colored_label(egui::Color32::from_rgb(255, 120, 120), message);
        }

        if !graph_mutated {
            return false;
        }

        Self::commit_graph_changes(ui, ui_state, scene_name, graph, &ctx)
    }

    fn render_node_kind_editor(
        ui: &mut egui::Ui,
        ui_state: &EditorUI,
        params: &NodeEditParams,
        node_kind: &RuleGraphNodeKind,
        graph: &mut RuleGraph,
        ctx: &NodeEditorContext,
    ) -> bool {
        match node_kind {
            RuleGraphNodeKind::Trigger(trigger) => {
                ui.label("Trigger");
                Self::edit_trigger_node(ui, ui_state, params, trigger.clone(), graph, ctx)
            }
            RuleGraphNodeKind::Condition(condition) => {
                ui.label("Condition");
                Self::edit_condition_node(ui, params, condition, graph)
            }
            RuleGraphNodeKind::Action(action) => {
                ui.label("Action");
                Self::edit_action_node(ui, ui_state, params, action, graph, ctx)
            }
        }
    }

    fn edit_trigger_node(
        ui: &mut egui::Ui,
        ui_state: &EditorUI,
        params: &NodeEditParams,
        trigger: toki_core::rules::RuleTrigger,
        graph: &mut RuleGraph,
        ctx: &NodeEditorContext,
    ) -> bool {
        let mut edited_trigger = trigger.clone();
        let map_size = Self::rule_map_size(ui_state, ctx.scene_index);
        let changed = Self::render_rule_graph_trigger_editor(
            ui,
            params.scene_name,
            params.node_key,
            &mut edited_trigger,
            &ui_state.project.available_dialog_outcomes,
            map_size,
        );

        if changed && edited_trigger != trigger {
            if let Err(error) = graph.set_trigger_for_chain(params.node_id, edited_trigger) {
                ui.colored_label(
                    egui::Color32::from_rgb(255, 120, 120),
                    format!("Failed to update trigger: {:?}", error),
                );
                return false;
            }
            return true;
        }
        false
    }

    fn edit_condition_node(
        ui: &mut egui::Ui,
        params: &NodeEditParams,
        condition: &toki_core::rules::RuleCondition,
        graph: &mut RuleGraph,
    ) -> bool {
        let mut edited_condition = condition.clone();
        let changed = Self::render_rule_graph_condition_editor(
            ui,
            params.scene_name,
            params.node_key,
            &mut edited_condition,
        );

        if changed && edited_condition != *condition {
            if let Err(error) = graph.set_condition_for_node(params.node_id, edited_condition) {
                ui.colored_label(
                    egui::Color32::from_rgb(255, 120, 120),
                    format!("Failed to update condition: {:?}", error),
                );
                return false;
            }
            return true;
        }
        false
    }

    fn edit_action_node(
        ui: &mut egui::Ui,
        ui_state: &EditorUI,
        params: &NodeEditParams,
        action: &toki_core::rules::RuleAction,
        graph: &mut RuleGraph,
        ctx: &NodeEditorContext,
    ) -> bool {
        let mut edited_action = action.clone();
        let changed = Self::render_rule_graph_action_editor(
            ui,
            &mut edited_action,
            action_editor::RuleGraphActionEditorContext {
                scene_name: params.scene_name,
                node_key: params.node_key,
                audio_choices: &ctx.audio_choices,
                choices: crate::ui::editor_domain::ActionChoices {
                    scenes: &ui_state.scenes,
                    dialogs: &ui_state.project.available_dialog_outcomes,
                    flags: params.flags,
                },
            },
        );

        if changed && edited_action != *action {
            if let Err(error) = graph.set_action_for_node(params.node_id, edited_action) {
                ui.colored_label(
                    egui::Color32::from_rgb(255, 120, 120),
                    format!("Failed to update action: {:?}", error),
                );
                return false;
            }
            return true;
        }
        false
    }

    pub(in crate::ui::inspector) fn rule_map_size(
        ui_state: &EditorUI,
        scene_index: usize,
    ) -> Option<(u32, u32)> {
        let scene = ui_state.scenes.get(scene_index)?;
        let map_name = scene.maps.first()?;
        if crate::ui::editor_context::map_state(ui_state)
            .active_map
            .as_ref()
            != Some(map_name)
        {
            return None;
        }
        crate::ui::editor_context::map_state(ui_state)
            .draft
            .as_ref()
            .map(|draft| (draft.tilemap.size.x, draft.tilemap.size.y))
            .or_else(|| {
                crate::ui::editor_context::map_state(ui_state)
                    .pending_tilemap_sync
                    .as_ref()
                    .map(|tm| (tm.size.x, tm.size.y))
            })
    }

    fn commit_graph_changes(
        ui: &mut egui::Ui,
        ui_state: &mut EditorUI,
        scene_name: &str,
        graph: RuleGraph,
        ctx: &NodeEditorContext,
    ) -> bool {
        match graph.to_rule_set() {
            Ok(updated_rules) => {
                let (zoom, pan) = crate::ui::editor_ui::graph_view_for_scene(ui_state, scene_name);
                crate::ui::editor_ui::execute_scene_rules_graph_command(
                    ui_state,
                    scene_name,
                    SceneRulesGraphCommandData {
                        before_rule_set: ctx.before_rules.clone(),
                        after_rule_set: updated_rules,
                        before_graph: ctx.before_graph.clone(),
                        after_graph: graph,
                        before_layout: ctx.before_layout.clone(),
                        zoom,
                        pan,
                    },
                )
            }
            Err(error) => {
                ui.colored_label(
                    egui::Color32::from_rgb(255, 120, 120),
                    format!("Failed to rebuild rule set from graph: {:?}", error),
                );
                false
            }
        }
    }
}
