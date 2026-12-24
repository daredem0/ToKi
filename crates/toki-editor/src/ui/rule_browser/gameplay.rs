//! Only explicit ownership can hide an executable rule under a behaviour row.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

impl Browser {
    pub(super) fn gameplay(&mut self, ui: &mut egui::Ui, editor: &mut EditorUI, scene: &str) {
        let library = editor.project.behaviors.library();
        let mut groups = BTreeMap::<u64, Vec<u64>>::new();
        let mut owned = BTreeSet::new();
        for (&key, binding) in &library.instances {
            if binding.scene != scene {
                continue;
            }
            groups.entry(binding.definition).or_default().push(key);
            owned.extend(binding.rules.values());
        }
        let rows = self.index.rows(scene);
        let mut room_rules = rows
            .iter()
            .filter(|row| !owned.contains(&row.id))
            .peekable();
        let mut action = None;
        egui::ScrollArea::vertical()
            .id_salt(("gameplay", scene))
            .show(ui, |ui| {
                for (key, ids) in groups {
                    let name = &library.definitions[&key].recipe.name;
                    let local = ids
                        .iter()
                        .filter(|id| !library.instances[id].overrides.is_empty())
                        .count();
                    let caption =
                        format!("{name} · {} instances · {local} with overrides", ids.len());
                    ui.horizontal_top(|ui| {
                        egui::CollapsingHeader::new(caption)
                            .id_salt(key)
                            .show(ui, |ui| {
                                for &id in &ids {
                                    let i = &library.instances[&id];
                                    ui.horizontal_wrapped(|ui| {
                                        if ui
                                            .button(crate::ui::behaviors::instance_label(i))
                                            .clicked()
                                        {
                                            editor.behavior_links.open_instance(id);
                                        }
                                        for name in i.rules.values() {
                                            if ui.link(name).clicked() {
                                                action = Some(name.clone());
                                            }
                                        }
                                    });
                                }
                            });
                        if ui.small_button("Shared defaults").clicked() {
                            editor.behavior_links.open_shared(key);
                        }
                    });
                }
                ui.separator();
                ui.strong(format!("{} room rules", room_rules.clone().count()));
                for row in &mut room_rules {
                    let label = format!("{}  ·  {}", row.id, row.steps[0].summary);
                    if ui
                        .add_sized(
                            [ui.available_width(), 25.],
                            egui::Button::new(label).truncate(),
                        )
                        .clicked()
                    {
                        action = Some(row.id.clone());
                    }
                }
            });
        if let Some(id) = action {
            self.change_page(editor, Page::Rules);
            self.view = View {
                selected: Some(Location::new(scene, &id, RulePart::Trigger)),
                ..Default::default()
            };
            self.reveal_row = true;
        }
    }
}
