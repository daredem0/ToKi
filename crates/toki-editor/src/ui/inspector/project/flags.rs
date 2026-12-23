use super::*;
use crate::editor_services::flags::{self as edits, FlagOperation};
use crate::ui::editor_ui::FlagPanel;
use toki_core::project_runtime::ProjectFlagDefinition;

pub(super) fn render_flags_section(
    ui: &mut egui::Ui,
    editor: &mut EditorUI,
    project: &mut Project,
) {
    ui.collapsing("Flags", |ui| {
        let mut panel = std::mem::take(&mut editor.project.flag_panel);
        if panel.draft.is_none() {
            panel.draft = choose_operation(ui, &project.metadata.runtime.flags.declarations);
        }
        let action = edit_operation(ui, &mut panel);
        if let Err(error) = panel.apply_action(action, editor, project) {
            panel.preview = None;
            panel.error = Some(format!("{error:#}"));
        }
        if let Some(error) = &panel.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        editor.project.flag_panel = panel;
    });
}

fn choose_operation(
    ui: &mut egui::Ui,
    declarations: &[ProjectFlagDefinition],
) -> Option<FlagOperation> {
    let mut operation = None;
    for declaration in declarations {
        let id = &declaration.id;
        ui.group(|ui| {
            ui.strong(id);
            ui.label(format!("Default  {:?}", declaration.default_value));
            ui.horizontal_wrapped(|ui| {
                if ui.small_button("Rename").clicked() {
                    operation = Some(FlagOperation::Rename {
                        from: id.clone(),
                        to: id.clone(),
                    });
                }
                if ui.small_button("Edit default").clicked() {
                    operation = Some(FlagOperation::Default {
                        id: id.clone(),
                        value: declaration.default_value.clone(),
                    });
                }
                if ui.small_button("Delete").clicked() {
                    operation = Some(FlagOperation::Delete(id.clone()));
                }
            });
        });
    }
    if ui.button("+ Add Flag").clicked() {
        operation = Some(FlagOperation::Add(ProjectFlagDefinition::default()));
    }
    operation
}

enum Action {
    Preview,
    Edit,
    Confirm,
    Cancel,
    None,
}

fn edit_operation(ui: &mut egui::Ui, panel: &mut FlagPanel) -> Action {
    let Some(operation) = &mut panel.draft else {
        return Action::None;
    };
    let changing_id = matches!(
        operation,
        FlagOperation::Delete(_) | FlagOperation::Rename { .. }
    );
    if let Some(preview) = &panel.preview {
        render_preview(ui, preview, changing_id);
    } else {
        render_input(ui, operation);
    }
    if changing_id {
        ui.label("Player saves and recorded starting flags keep their original names.");
    }
    ui.horizontal(|ui| {
        if ui.button("Cancel").clicked() {
            return Action::Cancel;
        }
        if panel.preview.is_some() {
            if ui.button("Edit").clicked() {
                return Action::Edit;
            }
            if ui.button("Confirm").clicked() {
                return Action::Confirm;
            }
        } else if ui.button("Preview").clicked() {
            return Action::Preview;
        }
        Action::None
    })
    .inner
}

fn render_preview(ui: &mut egui::Ui, preview: &edits::Preview, changing_id: bool) {
    ui.strong(operation_summary(&preview.operation));
    if changing_id {
        ui.label(format!("{} references", preview.sites.len()));
    }
    egui::ScrollArea::vertical()
        .max_height(240.)
        .show(ui, |ui| {
            for location in &preview.sites {
                ui.small(location);
            }
        });
}

fn operation_summary(operation: &FlagOperation) -> String {
    match operation {
        FlagOperation::Add(flag) => {
            format!("Add '{}' with default {:?}", flag.id, flag.default_value)
        }
        FlagOperation::Delete(id) => format!("Delete '{id}'"),
        FlagOperation::Rename { from, to } => format!("Rename '{from}' to '{to}'"),
        FlagOperation::Default { id, value } => format!("Set the default for '{id}' to {value:?}"),
    }
}

fn render_input(ui: &mut egui::Ui, operation: &mut FlagOperation) {
    match operation {
        FlagOperation::Add(flag) => {
            ui.label("New flag ID");
            ui.text_edit_singleline(&mut flag.id);
            crate::ui::action_editor::flag_value(ui, "new_flag", &mut flag.default_value);
        }
        FlagOperation::Delete(id) => {
            ui.label(format!("Delete '{id}'?"));
        }
        FlagOperation::Rename { from, to } => {
            ui.label(format!("Rename '{from}' to"));
            ui.text_edit_singleline(to);
        }
        FlagOperation::Default { id, value } => {
            ui.label(format!("Default for '{id}'"));
            crate::ui::action_editor::flag_value(ui, "edit_flag", value);
        }
    }
}

impl FlagPanel {
    fn apply_action(
        &mut self,
        action: Action,
        editor: &mut EditorUI,
        project: &mut Project,
    ) -> anyhow::Result<()> {
        match action {
            Action::None => (),
            Action::Cancel => *self = Self::default(),
            Action::Edit => self.preview = None,
            Action::Preview => {
                let edit = self.draft.clone().expect("visible edit");
                self.preview = Some(Box::new(edits::preview(editor, project, edit)?));
                self.error = None;
            }
            Action::Confirm => {
                let plan = self.preview.take().expect("visible preview");
                edits::confirm(editor, project, *plan)?;
                *self = Self::default();
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use toki_core::FlagValue;

    #[test]
    fn typing_previewing_and_cancelling_a_rename_does_not_create_history() {
        let root = tempfile::tempdir().unwrap();
        let mut project = Project::new("pond".into(), root.path().into());
        let mut editor = EditorUI::new();
        editor.project.session = Some(project.session);
        let before = vec![ProjectFlagDefinition {
            id: "B".into(),
            default_value: FlagValue::Int(7),
        }];
        project.metadata.runtime.flags.declarations = before.clone();
        let mut panel = FlagPanel::default();
        for typed in ["g", "gate", "gate_open"] {
            panel.draft = Some(FlagOperation::Rename {
                from: "B".into(),
                to: typed.into(),
            });
            panel
                .apply_action(Action::None, &mut editor, &mut project)
                .unwrap();
        }
        panel
            .apply_action(Action::Preview, &mut editor, &mut project)
            .unwrap();
        let preview = panel.preview.as_ref().unwrap();
        assert_eq!(
            operation_summary(&preview.operation),
            "Rename 'B' to 'gate_open'"
        );
        panel
            .apply_action(Action::Edit, &mut editor, &mut project)
            .unwrap();
        assert!(panel.preview.is_none() && panel.draft.is_some());
        panel
            .apply_action(Action::Cancel, &mut editor, &mut project)
            .unwrap();
        assert!(panel.draft.is_none() && panel.preview.is_none());
        assert_eq!(project.metadata.runtime.flags.declarations, before);
        assert_eq!(editor.command_history.undo_len(), 0);
        assert_eq!(editor.command_history.redo_len(), 0);
    }
}
