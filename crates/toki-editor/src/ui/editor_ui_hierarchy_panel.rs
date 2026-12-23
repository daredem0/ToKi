use super::EditorUI;
use crate::ui::editor_ui::{sync_dialog_registry, sync_ui_layout_registry, CenterPanelTab};
use crate::ui::panel_layout::SIDE_PANEL_DEFAULT_WIDTH;
impl EditorUI {
    fn next_scene_name(&self) -> String {
        let mut number = self.scenes.len() + 1;
        loop {
            let name = format!("Scene {number}");
            if self.get_scene(&name).is_none() {
                return name;
            }
            number += 1;
        }
    }

    pub fn render_hierarchy_and_maps_combined_panel(
        &mut self,
        ctx: &egui::Context,
        game_state: Option<&toki_core::GameState>,
        project_assets: Option<&mut crate::project::ProjectAssets>,
        config: Option<&crate::config::EditorConfig>,
    ) {
        egui::SidePanel::left("hierarchy_panel")
            .resizable(true)
            .default_width(SIDE_PANEL_DEFAULT_WIDTH)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("Scene Hierarchy");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("+ Add Scene").clicked() {
                            let new_scene_name = self.next_scene_name();
                            self.add_scene(new_scene_name.clone());
                            tracing::info!("Created new scene: {}", new_scene_name);
                        }
                    });
                });
                ui.separator();

                egui::ScrollArea::vertical()
                    .id_salt("hierarchy_scroll")
                    .show(ui, |ui| {
                        self.render_scene_hierarchy_section(ui, game_state);

                        ui.add_space(10.0);
                        ui.heading("Assets");
                        ui.separator();

                        if self.visibility.show_maps {
                            self.render_standalone_maps_section(ui, config);
                        }

                        if let Some(project_assets) = project_assets {
                            sync_dialog_registry(self, project_assets);
                            sync_ui_layout_registry(self, project_assets);
                            self.render_dialog_assets_section(ui, project_assets);
                            self.render_ui_assets_section(ui, project_assets);
                        }

                        self.render_entity_palette_section(ui, config);
                        self.render_palette_assets_section(ui);
                    });
            });
    }

    fn render_dialog_assets_section(
        &mut self,
        ui: &mut egui::Ui,
        project_assets: &mut crate::project::ProjectAssets,
    ) {
        ui.add_space(8.0);
        egui::CollapsingHeader::new("Dialogs")
            .id_salt("asset_palette_dialogs_section")
            .default_open(false)
            .show(ui, |ui| {
                ui.separator();
                if ui.button("+ New Dialog").clicked() {
                    if self.dialog_editor_context_mut().dialog.dirty {
                        self.dialog_editor_context_mut().dialog.status_message =
                            Some("Save changes before creating a new dialog.".into());
                        return;
                    }
                    let existing = project_assets.get_dialog_names();
                    self.dialog_editor_context_mut()
                        .dialog
                        .begin_new_dialog(&existing);
                    self.workspace.center_panel_tab = CenterPanelTab::DialogEditor;
                }

                if let Some(status) = &self.dialog_editor_context().dialog.status_message {
                    ui.small(status);
                }

                for dialog_id in project_assets.get_dialog_names() {
                    let selected = self
                        .dialog_editor_context()
                        .dialog
                        .selected_dialog_id
                        .as_deref()
                        == Some(dialog_id.as_str());
                    if ui.selectable_label(selected, &dialog_id).clicked() {
                        match crate::editor_services::documents::open_dialog(
                            self,
                            project_assets,
                            &dialog_id,
                        ) {
                            Ok(()) => {
                                self.workspace.center_panel_tab = CenterPanelTab::DialogEditor
                            }
                            Err(error) => {
                                self.dialog_editor_context_mut().dialog.status_message =
                                    Some(error.to_string())
                            }
                        }
                    }
                }
            });
    }

    fn render_ui_assets_section(
        &mut self,
        ui: &mut egui::Ui,
        project_assets: &mut crate::project::ProjectAssets,
    ) {
        ui.add_space(8.0);
        egui::CollapsingHeader::new("UI")
            .id_salt("asset_palette_ui_section")
            .default_open(false)
            .show(ui, |ui| {
                ui.separator();
                if ui.button("+ New UI Layout").clicked() {
                    if self.ui_editor_context_mut().ui.dirty {
                        self.ui_editor_context_mut().ui.status_message =
                            Some("Save changes before creating a new layout.".into());
                        return;
                    }
                    let existing = project_assets.get_ui_layout_names();
                    self.ui_editor_context_mut().ui.begin_new_layout(&existing);
                    self.workspace.center_panel_tab = CenterPanelTab::UiEditor;
                }

                if let Some(status) = &self.ui_editor_context().ui.status_message {
                    ui.small(status);
                }

                for layout_id in project_assets.get_ui_layout_names() {
                    let selected = self.ui_editor_context().ui.selected_layout_id.as_deref()
                        == Some(layout_id.as_str());
                    if ui.selectable_label(selected, &layout_id).clicked() {
                        match crate::editor_services::documents::open_layout(
                            self,
                            project_assets,
                            &layout_id,
                        ) {
                            Ok(()) => self.workspace.center_panel_tab = CenterPanelTab::UiEditor,
                            Err(error) => {
                                self.ui_editor_context_mut().ui.status_message =
                                    Some(error.to_string())
                            }
                        }
                    }
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{project::ProjectAssets, test_support::click_label, ui::editor_context as context};

    #[test]
    fn new_dialog_preserves_the_other_dialog_views() {
        let temp = tempfile::tempdir().unwrap();
        let mut assets = ProjectAssets::new(temp.path().to_owned());
        let mut editor = EditorUI::new();
        let dialog = context::dialog_state_mut(&mut editor);
        dialog.selected_dialog_id = Some("post".into());
        dialog.graph_canvas.zoom = 1.75;
        dialog.persist_active_graph_view_into_layout();
        dialog.ensure_layout_for_dialog("smith").pan = [45., 20.];
        let ctx = egui::Context::default();
        ctx.style_mut(|style| style.animation_time = 0.);
        for label in ["Dialogs", "+ New Dialog"] {
            click_label(&ctx, label, |ui| {
                editor.render_dialog_assets_section(ui, &mut assets)
            });
        }
        let dialog = context::dialog_state(&editor);
        assert!(dialog.dirty && dialog.draft.is_some());
        assert_eq!(dialog.layouts_by_dialog["post"].zoom, 1.75);
        assert_eq!(dialog.layouts_by_dialog["smith"].pan, [45., 20.]);
        assert!(dialog.layout_dirty);
    }

    #[test]
    fn new_layout_preserves_the_other_widget_selections_and_views() {
        let temp = tempfile::tempdir().unwrap();
        let mut assets = ProjectAssets::new(temp.path().to_owned());
        let mut editor = EditorUI::new();
        let layout = &mut context::ui_editor_state_mut(&mut editor).ui;
        layout.selected_layout_id = Some("vitals".into());
        layout.zoom = 1.75;
        layout.select_widget("hearts".into());
        layout.persist_active_view_into_layout();
        layout
            .views_by_layout
            .entry("pause".into())
            .or_default()
            .pan = [21., 12.];
        let ctx = egui::Context::default();
        ctx.style_mut(|style| style.animation_time = 0.);
        for label in ["UI", "+ New UI Layout"] {
            click_label(&ctx, label, |ui| {
                editor.render_ui_assets_section(ui, &mut assets)
            });
        }
        let layout = &context::ui_editor_state(&editor).ui;
        assert!(layout.dirty && layout.draft.is_some());
        assert_eq!(layout.views_by_layout["vitals"].zoom, 1.75);
        assert_eq!(
            layout.views_by_layout["vitals"]
                .selected_widget_id
                .as_deref(),
            Some("hearts")
        );
        assert_eq!(layout.views_by_layout["pause"].pan, [21., 12.]);
        assert!(layout.view_dirty);
    }
}
