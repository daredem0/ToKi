//! Focus keeps its own camera. Only the inspector can modify the real graph here.
use super::*;
use crate::rule_graph_ui::rule_graph_node_badges;
use crate::ui::{graph_canvas::GraphCanvasAction, panels::PanelSystem};

impl Browser {
    pub(super) fn chain_canvas(&mut self, ui: &mut egui::Ui, editor: &mut EditorUI) {
        let Some(loc) = self.view.selected.clone() else {
            return;
        };
        let Some((mut graph, node)) = self.project_chain(editor, &loc) else {
            follow_selection(editor, &loc, None);
            ui.label("The selected path has changed. Reopen the rule or inspect the draft.");
            if ui.button("Full graph").clicked() {
                self.change_page(editor, Page::Graph);
            }
            return;
        };
        follow_selection(editor, &loc, Some(node));
        let fit = self.chain_toolbar(ui, editor, &loc, node);
        if self.view.selected.as_ref() != Some(&loc) || !self.view.focused {
            return;
        }
        ui.small(
            "Select a step to edit in the Inspector. Use Full graph to move or connect nodes.",
        );
        let focus = crate::ui::playtest::take_graph_focus(ui.ctx(), &loc.scene);
        if focus.is_some() {
            self.view.canvas.zoom = 1.;
            self.view.fitted = false;
        }
        self.view.fitted |= fit;
        layout::arrange(ui, &mut graph, &mut self.view.canvas, self.view.fitted, fit);
        let badges = rule_graph_node_badges(&graph);
        let actions = PanelSystem::render_graph_canvas(
            ui,
            &graph,
            &badges,
            &mut self.view.canvas,
            Some(node),
            focus,
        );
        self.view.canvas.connecting_from = None;
        for action in actions {
            if let GraphCanvasAction::SelectNode(Some(key)) = action {
                if let Ok(id) = key.parse() {
                    self.select_step(editor, &loc, id);
                }
            }
        }
    }

    fn chain_toolbar(
        &mut self,
        ui: &mut egui::Ui,
        editor: &mut EditorUI,
        loc: &Location,
        node: u64,
    ) -> bool {
        ui.horizontal_wrapped(|ui| {
            ui.strong(&loc.id);
            if !super::detail::instance_button(ui, editor, loc) && ui.button("Edit rule").clicked()
            {
                self.change_page(editor, Page::Rules);
                self.view.editing = true;
                ui.ctx().data_mut(|d| {
                    d.insert_temp(crate::ui::playtest::focus_id(&loc.scene, &loc.id), loc.part)
                });
            }
            let fit = ui.button("Fit chain").clicked();
            if ui.button("Full graph").clicked() {
                self.change_page(editor, Page::Graph);
            }
            let consumers = self.origins(editor, &loc.scene).consumers(node);
            if let Some(target) = shared_menu(ui, loc, consumers) {
                self.open_graph(ui, editor, &target);
            }
            fit
        })
        .inner
    }

    fn project_chain(&mut self, editor: &EditorUI, loc: &Location) -> Option<(RuleGraph, u64)> {
        loc.resolve(editor).ok()?;
        let graph = editor_ui::rule_graph_for_scene(editor, &loc.scene)?;
        let origins = self.origins(editor, &loc.scene);
        if origins.compiled.as_ref()? != &editor.get_scene(&loc.scene)?.rules {
            return None;
        }
        Some((
            origins.focus(graph, &loc.id)?,
            origins.node(&loc.id, loc.part)?,
        ))
    }

    fn select_step(&mut self, editor: &mut EditorUI, loc: &Location, id: u64) {
        let Some(step) = self
            .origins(editor, &loc.scene)
            .consumers(id)
            .iter()
            .find(|c| c.id == loc.id)
        else {
            return;
        };
        self.view.selected = Some(step.clone());
        editor.set_selection(Selection::RuleGraphNode {
            scene_name: loc.scene.clone(),
            node_key: format!("node:{id}"),
        });
        editor.visibility.show_inspector = true;
        editor.workspace.right_panel_tab = editor_ui::RightPanelTab::Inspector;
    }
}

/// A split, undo or redo may assign this step a new graph node. Follow the
/// stable rule and step, but leave an independent inspector selection alone.
fn follow_selection(editor: &mut EditorUI, loc: &Location, node: Option<u64>) {
    if !matches!(&editor.selection, Some(Selection::RuleGraphNode { scene_name, .. }) if scene_name == &loc.scene)
    {
        return;
    }
    let Some(node) = node else {
        editor.clear_selection();
        return;
    };
    let focus = Selection::RuleGraphNode {
        scene_name: loc.scene.clone(),
        node_key: format!("node:{node}"),
    };
    if editor.selection.as_ref() != Some(&focus) {
        editor.set_selection(focus);
    }
}

fn shared_menu(ui: &mut egui::Ui, loc: &Location, consumers: &[Location]) -> Option<Location> {
    if consumers.len() <= 1 {
        return None;
    }
    let mut selected = None;
    ui.menu_button(format!("Shared by {} rules", consumers.len()), |ui| {
        ui.label("The other paths are hidden in this view.");
        egui::ScrollArea::vertical()
            .max_height(280.)
            .show(ui, |ui| {
                for target in consumers {
                    if ui.selectable_label(target == loc, &target.id).clicked() {
                        selected = Some(target.clone());
                        ui.close();
                    }
                }
            });
    });
    selected
}

mod layout;
