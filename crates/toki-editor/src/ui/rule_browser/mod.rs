//! One transient navigator for the viewport, the list, Inspect play and the graph.
mod entry;
mod gameplay;
mod graph;
pub(super) use entry::{inspector, open_scene, open_subject, tile};
mod index;
mod navigation;
mod origins;
mod overview;
mod rows;
mod search;
mod shared;
pub(super) use shared::SharedChange;

use super::{
    editor_ui::{self, CenterPanelTab, SceneEditorSubView as Page, Selection},
    EditorUI,
};
use crate::rule_graph::{RuleGraph, RulePart};
use navigation::{Location, Place, View};
use origins::Origins;
use std::collections::VecDeque;

#[derive(Default)]
pub(crate) struct Browser {
    pub(super) grid: Option<crate::editor_services::behavior::Grid>,
    pub(super) shared: Option<SharedChange>,
    view: View,
    index: index::Index,
    paths: Option<origins::Cached>,
    history: VecDeque<Place>,
    forward: Vec<Place>,
    pending_tab: Option<CenterPanelTab>,
    error: Option<String>,
    focus_search: bool,
    reveal_row: bool,
}

#[cfg(test)]
mod navigation_tests;

mod detail;
mod list;
use super::{
    editor_context::{graph_state, graph_state_mut},
    inspector::InspectorSystem,
    rule_validation::ActionChoices,
};
use crate::config::EditorConfig;
use toki_core::project_runtime::ProjectFlagDefinition as Flag;

pub(super) fn finish_navigation(editor: &mut EditorUI) {
    // Defer tab changes until the active context has returned its borrow.
    if let Some(tab) = editor.rule_browser.pending_tab.take() {
        editor.set_active_tab(tab);
    }
}

fn with_browser<T>(
    editor: &mut EditorUI,
    edit: impl FnOnce(&mut Browser, &mut EditorUI) -> T,
) -> T {
    let mut browser = std::mem::take(&mut editor.rule_browser);
    let result = edit(&mut browser, editor);
    editor.rule_browser = browser;
    result
}

pub(super) fn shortcuts(ctx: &egui::Context, editor: &mut EditorUI) {
    finish_navigation(editor);
    if shared::review(ctx, editor) {
        return;
    }
    let project = ctx.input_mut(|i| {
        i.consume_key(
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            egui::Key::F,
        )
    });
    let local = editor.active_tab() == CenterPanelTab::SceneGraph
        && ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F));
    if project || local {
        with_browser(editor, |browser, editor| {
            browser.remember(editor);
            if project {
                browser.view = View {
                    project: true,
                    ..Default::default()
                };
            }
            browser.focus_search = true;
            browser.view.collapsed = false;
            editor.set_active_tab(CenterPanelTab::SceneGraph);
            graph_state_mut(editor).sub_view = Page::Rules;
        });
    }
}

/// Returns true for pages that need no full graph canvas.
pub(super) fn show(
    ui: &mut egui::Ui,
    editor: &mut EditorUI,
    flags: &[Flag],
    config: Option<&EditorConfig>,
) -> bool {
    with_browser(editor, |browser, editor| {
        browser.toolbar(ui, editor);
        let page = graph_state(editor).sub_view;
        if page == Page::Graph
            && browser.view.focused
            && browser
                .view
                .selected
                .as_ref()
                .is_some_and(|loc| editor.active_scene.as_ref() == Some(&loc.scene))
        {
            browser.chain_canvas(ui, editor);
            return true;
        }
        if !matches!(page, Page::Rules | Page::Overview) {
            return false;
        }
        let Some(scene) = editor.active_scene.clone() else {
            ui.label("Choose a scene in the hierarchy.");
            return true;
        };
        browser.index.refresh(ActionChoices {
            scenes: &editor.scenes,
            flags,
            dialogs: &editor.project.available_dialog_outcomes,
        });
        if page == Page::Overview {
            browser.overview(ui, editor, &scene);
        } else {
            browser.list_view(ui, editor, &scene, flags, config);
        }
        true
    })
}

impl Browser {
    fn toolbar(&mut self, ui: &mut egui::Ui, editor: &mut EditorUI) {
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(!self.history.is_empty(), egui::Button::new("Back"))
                .clicked()
            {
                self.back(editor);
            }
            if ui
                .add_enabled(!self.forward.is_empty(), egui::Button::new("Forward"))
                .on_hover_text("Forward")
                .clicked()
            {
                self.next(editor);
            }
            ui.separator();
            for (page, label) in [
                (Page::Overview, "Overview"),
                (Page::Rules, "Rules"),
                (Page::Graph, "Graph"),
                (Page::Chains, "All chains"),
            ] {
                let active = graph_state(editor).sub_view == page;
                if ui.selectable_label(active, label).clicked() && !active {
                    self.change_page(editor, page);
                }
            }
            if ui.button("Behaviours").clicked() {
                editor.behavior_links.open_library();
            }
        });
        if let Some(error) = editor.project.behaviors.error() {
            ui.colored_label(ui.visuals().warn_fg_color, error);
        }
        if let Some(message) = &self.error {
            ui.colored_label(ui.visuals().warn_fg_color, message);
            if ui.small_button("Dismiss").clicked() {
                self.error = None;
            }
        }
        ui.separator();
    }

    fn change_page(&mut self, editor: &mut EditorUI, page: Page) {
        self.remember(editor);
        graph_state_mut(editor).sub_view = page;
        self.view.focused = false;
        self.view.editing = false;
        self.view.collapsed = false;
        self.view.scroll = 0.;
        self.reveal_row = true;
        if !matches!(page, Page::Graph | Page::Chains)
            && matches!(editor.selection, Some(Selection::RuleGraphNode { .. }))
        {
            editor.clear_selection();
        }
    }
}

pub(super) fn reveal_trace(
    ctx: &egui::Context,
    editor: &mut EditorUI,
    scene: &str,
    revision: &str,
    id: &str,
    part: RulePart,
    graph: bool,
) -> Result<(), String> {
    let target = Location::new(scene, id, part);
    with_browser(editor, |browser, editor| {
        browser.reveal(editor, &target, revision, graph, ctx)
    })
}

#[cfg(test)]
mod workflow_tests;
