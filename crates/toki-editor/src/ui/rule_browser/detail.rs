use super::*;

impl Browser {
    pub(super) fn detail(
        &mut self,
        ui: &mut egui::Ui,
        editor: &mut EditorUI,
        flags: &[Flag],
        config: Option<&EditorConfig>,
    ) {
        ui.vertical(|ui| {
            ui.set_width(ui.available_width());
            let toggle = if self.view.collapsed {
                "Show list"
            } else {
                "Hide list"
            };
            if ui.small_button(toggle).clicked() {
                self.view.collapsed = !self.view.collapsed;
            }
            let Some(loc) = self.view.selected.clone() else {
                ui.label("Choose a rule to inspect its steps.");
                return;
            };
            let index = match loc.resolve(editor) {
                Ok(i) => i,
                Err(error) => {
                    ui.colored_label(ui.visuals().warn_fg_color, error);
                    return;
                }
            };
            let rule = &editor.get_scene(&loc.scene).unwrap().rules.rules[index];
            ui.heading(&loc.id);
            let once = if rule.once { " · Once" } else { "" };
            let disabled = if rule.enabled { "" } else { " · Disabled" };
            let priority = format!("{} · Priority {}{once}{disabled}", loc.scene, rule.priority);
            ui.small(priority)
                .on_hover_text("Within a trigger, higher priorities run first. Ties use rule ID.");
            self.detail_controls(ui, editor, &loc);
            self.observation(ui, editor, &loc);
            ui.separator();
            egui::ScrollArea::vertical()
                .id_salt(("rule_detail", &loc.scene, &loc.id, self.view.editing))
                .show(ui, |ui| {
                    if !self.view.editing {
                        self.summary(ui, &loc, index);
                        return;
                    }
                    let next = InspectorSystem::edit_one_rule(
                        ui, editor, &loc.scene, index, flags, config,
                    );
                    if next.as_ref() != Some(&loc.id) {
                        self.view.selected =
                            next.map(|id| Location::new(&loc.scene, &id, RulePart::Trigger));
                        self.reveal_row = true;
                    }
                });
        });
    }

    fn observation(&self, ui: &mut egui::Ui, editor: &mut EditorUI, loc: &Location) {
        let panel = &mut editor.playtest;
        let Some((tick, fired)) = panel.last_observation(&loc.scene, &loc.id) else {
            return;
        };
        if self.index.revision(&loc.scene) != Some(tick.revision.as_str()) {
            return;
        }
        let number = tick.number;
        let label = if fired { "Last fired" } else { "Last blocked" };
        if ui.link(format!("{label} · tick {number}"))
            .on_hover_text("Inspect the recorded checks and effects for this rule. Only recent ticks are retained.")
            .clicked()
        {
            panel.inspect_observation(&loc.id, number, fired);
        }
    }

    fn detail_controls(&mut self, ui: &mut egui::Ui, editor: &mut EditorUI, loc: &Location) {
        ui.horizontal_wrapped(|ui| {
            if instance_button(ui, editor, loc) {
                self.view.editing = false;
            } else {
                let label = if self.view.editing {
                    "Done"
                } else {
                    "Edit rule"
                };
                if ui.selectable_label(self.view.editing, label).clicked() {
                    self.view.editing = !self.view.editing;
                    let key = crate::ui::playtest::focus_id(&loc.scene, &loc.id);
                    ui.ctx().data_mut(|d| d.insert_temp(key, loc.part));
                }
            }
            if ui.button("Focus graph").clicked() {
                self.open_graph(ui, editor, loc);
            }
            if let Some(id) = self.view.subject.as_ref().map(|s| s.id) {
                if ui.button("Locate object").clicked() {
                    self.remember(editor);
                    editor.set_selection(Selection::Entity(id));
                    self.pending_tab = Some(CenterPanelTab::SceneViewport);
                }
            }
        });
    }

    pub(super) fn open_graph(&mut self, ui: &egui::Ui, editor: &mut EditorUI, loc: &Location) {
        let Some(scene) = editor.get_scene(&loc.scene) else {
            return;
        };
        let revision = toki_core::playtest::revision(&scene.rules);
        if let Err(message) = self.reveal(editor, loc, &revision, true, ui.ctx()) {
            self.error = Some(message);
        }
    }

    fn summary(&mut self, ui: &mut egui::Ui, loc: &Location, idx: usize) {
        let Some(row) = self.index.rows(&loc.scene).get(idx) else {
            return;
        };
        for warning in &row.warnings {
            ui.colored_label(ui.visuals().warn_fg_color, warning);
        }
        let reveal = ui.ctx().data_mut(|d| {
            d.remove_temp::<RulePart>(crate::ui::playtest::focus_id(&loc.scene, &loc.id))
        });
        for step in &row.steps {
            let (label, color) = match step.part {
                RulePart::Trigger => ("WHEN", egui::Color32::from_rgb(112, 185, 253)),
                RulePart::Condition(_) => ("IF", egui::Color32::from_rgb(245, 189, 116)),
                RulePart::Action(0) => ("DO", egui::Color32::from_rgb(94, 206, 169)),
                RulePart::Action(_) => ("THEN", egui::Color32::from_rgb(94, 206, 169)),
            };
            ui.horizontal_top(|ui| {
                ui.add_sized(
                    [48., 20.],
                    egui::Label::new(egui::RichText::new(label).color(color).strong()),
                );
                let response =
                    ui.add(egui::Button::selectable(step.part == loc.part, &step.summary).wrap());
                if reveal == Some(step.part) {
                    response.scroll_to_me(Some(egui::Align::Center));
                }
                if response.clicked() {
                    self.view.selected = Some(Location::new(&loc.scene, &loc.id, step.part));
                }
            });
        }
    }
}

pub(super) fn instance_button(ui: &mut egui::Ui, editor: &mut EditorUI, loc: &Location) -> bool {
    let library = editor.project.behaviors.library();
    let Some((id, i)) = library.owner(&loc.scene, &loc.id) else {
        return false;
    };
    let label = format!(
        "{} · #{}",
        library.definitions[&i.definition].recipe.name,
        i.host()
    );
    if ui
        .button(label)
        .on_hover_text("Override settings or detach to edit this rule")
        .clicked()
    {
        editor.behavior_links.open_instance(id);
    }
    true
}
