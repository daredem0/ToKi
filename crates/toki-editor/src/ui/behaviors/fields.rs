use super::*;

impl Panel {
    pub(super) fn parameters(
        &mut self,
        ui: &mut egui::Ui,
        d: &Definition,
        local: Option<(u64, &Instance)>,
        project: &Project,
    ) {
        let parameters = d.parameters_at(local.map(|(_, i)| i));
        if parameters.is_empty() {
            ui.small("No exposed values. Detach an instance to change its structure.");
        }
        for param in parameters {
            ui.push_id(param.id, |ui| {
                self.parameter(ui, local, project, param);
            });
        }
    }

    fn parameter(
        &mut self,
        ui: &mut egui::Ui,
        local: Option<(u64, &Instance)>,
        project: &Project,
        param: Parameter,
    ) {
        let field = param.id;
        let overridden = local.and_then(|(_, i)| i.overrides.get(&field));
        let current = overridden.unwrap_or(&param.value);
        ui.strong(&param.label);
        ui.horizontal_wrapped(|ui| {
            if local.is_some() {
                if overridden.is_some() {
                    ui.label(format!("Local · {current}"))
                        .on_hover_text(format!("Default · {}", param.value));
                } else {
                    ui.label(format!("Inherited · {current}"));
                }
            } else {
                ui.label(format!("Default · {current}"));
            }
            let label = match (local.is_some(), overridden.is_some()) {
                (false, _) => "Edit default",
                (true, false) => "Override",
                (true, true) => "Edit override",
            };
            if ui.button(label).clicked() {
                self.field = Some((field, current.clone()));
            }
            if let Some((id, _)) = local.filter(|_| overridden.is_some()) {
                if ui.button("Reset to default").clicked() {
                    self.review(Edit::Override {
                        instance: id,
                        field,
                        value: None,
                    });
                }
            }
        });
        if self.field.as_ref().is_some_and(|(key, _)| *key == field) {
            self.edit_value(ui, local.map(|(id, _)| id), project);
        }
        ui.add_space(6.);
    }

    fn edit_value(&mut self, ui: &mut egui::Ui, local: Option<u64>, project: &Project) {
        let Some((field, value)) = &mut self.field else {
            return;
        };
        let field = *field;
        ui.group(|ui| {
            value_input(ui, value, project);
            if local.is_some() {
                ui.small("An override stays local even if it equals the default.");
            }
        });
        let value = value.clone();
        ui.horizontal(|ui| {
            let label = if local.is_some() {
                "Review override"
            } else {
                "Review shared change"
            };
            if ui.button(label).clicked() {
                if let Some(instance) = local {
                    self.review(Edit::Override {
                        instance,
                        field,
                        value: Some(value),
                    });
                } else if let Page::Shared(definition) = self.page {
                    self.review(Edit::Default {
                        definition,
                        field,
                        value,
                    });
                }
            }
            if ui.button("Discard").clicked() {
                self.field = None;
            }
        });
    }
}

fn value_input(ui: &mut egui::Ui, value: &mut Value, project: &Project) {
    match value {
        Value::Sound(sound) => {
            egui::ComboBox::from_id_salt("sound")
                .selected_text(sound.as_str())
                .show_ui(ui, |ui| {
                    let names = ProjectAssets::discover_project_audio_names(
                        &project.path,
                        ProjectAudioAssetKind::Sfx,
                    );
                    if names.is_empty() {
                        ui.label("No sound effects in this project.");
                    }
                    for name in names {
                        ui.selectable_value(sound, name.clone(), name);
                    }
                });
        }
        Value::Integer(n) => {
            let expression = ui
                .horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut *n));
                    ui.button("Expression").clicked()
                })
                .inner;
            if expression {
                *value = Value::Formula(n.to_string());
            }
        }
        Value::Formula(formula) => {
            ui.text_edit_singleline(formula);
            if ui.button("Use a number").clicked() {
                *value = Value::Integer(formula.parse().unwrap_or(1));
            }
        }
        Value::Item(name) => {
            ui.text_edit_singleline(name);
        }
        Value::Count(count) => {
            ui.add(egui::DragValue::new(count).range(1..=u32::MAX));
        }
    }
}
