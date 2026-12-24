use super::*;

#[derive(Default)]
pub(super) struct Results {
    rooms: Option<BTreeSet<String>>,
    scan: Option<Scan>,
    checked: BTreeSet<usize>,
}

impl Panel {
    pub(super) fn adoption(
        &mut self,
        ui: &mut egui::Ui,
        editor: &EditorUI,
        project: &Project,
        key: u64,
    ) {
        let library = editor.project.behaviors.library();
        let Some(d) = library.definitions.get(&key) else {
            ui.label("Definition removed.");
            return;
        };
        ui.heading(format!("Find copies of {}", d.recipe.name));
        ui.label("Choose rooms, then explicitly select complete matches. Different values become local overrides.");
        let changed = self.results.rooms(ui, editor, &d.recipe.source);
        if changed {
            self.results.scan = None;
        }
        if ui.button("Find matches").clicked() {
            self.error = None;
            self.results.checked.clear();
            let names: Vec<_> = self
                .results
                .rooms
                .iter()
                .flatten()
                .map(String::as_str)
                .collect();
            match behaviors::scan(editor, project, key, &names) {
                Ok(scan) => self.results.scan = Some(scan),
                Err(error) => {
                    self.results.scan = None;
                    self.error = Some(format!("{error:#}"));
                }
            }
        }
        if let Some(selected) = self.results.matches(ui, library, key) {
            self.review(Edit::Adopt {
                definition: key,
                selected,
            });
        }
    }
}

impl Results {
    fn rooms(&mut self, ui: &mut egui::Ui, editor: &EditorUI, source: &str) -> bool {
        let rooms = self.rooms.get_or_insert_with(|| {
            let mut initial = BTreeSet::from([source.to_owned()]);
            if let Some(name) = &editor.active_scene {
                initial.insert(name.clone());
            }
            if initial.len() == 1 {
                if let Some(other) = editor
                    .scenes
                    .iter()
                    .find(|s| s.name != source && !s.maps.is_empty())
                {
                    initial.insert(other.name.clone());
                }
            }
            initial
        });
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            if ui.button("All rooms").clicked() {
                *rooms = editor
                    .scenes
                    .iter()
                    .filter(|s| !s.maps.is_empty())
                    .map(|s| s.name.clone())
                    .collect();
                changed = true;
            }
            if ui.button("Clear rooms").clicked() {
                rooms.clear();
                changed = true;
            }
            ui.label(format!("{} selected", rooms.len()));
        });
        ui.horizontal_wrapped(|ui| {
            for scene in editor.scenes.iter().filter(|s| !s.maps.is_empty()) {
                let mut selected = rooms.contains(&scene.name);
                if ui.checkbox(&mut selected, &scene.name).changed() {
                    if selected {
                        rooms.insert(scene.name.clone());
                    } else {
                        rooms.remove(&scene.name);
                    }
                    changed = true;
                }
            }
        });
        changed
    }

    fn matches(&mut self, ui: &mut egui::Ui, library: &Library, key: u64) -> Option<Vec<Instance>> {
        let scan = self.scan.as_ref()?;
        let exact = scan
            .matches
            .iter()
            .filter(|i| i.overrides.is_empty())
            .count();
        ui.separator();
        ui.strong(format!(
            "{exact} exact · {} with differences · {} excluded",
            scan.matches.len() - exact,
            scan.exclusions.len()
        ));
        let mut review = false;
        ui.horizontal_wrapped(|ui| {
            if ui.button("Select exact only").clicked() {
                self.checked = scan
                    .matches
                    .iter()
                    .enumerate()
                    .filter(|(_, i)| i.overrides.is_empty())
                    .map(|(index, _)| index)
                    .collect();
            }
            if ui.button("Clear selection").clicked() {
                self.checked.clear();
            }
            review = ui
                .add_enabled(
                    !self.checked.is_empty(),
                    egui::Button::new(format!("Review {} links", self.checked.len())),
                )
                .clicked();
        });
        ui.collapsing("Excluded rooms and objects", |ui| {
            for e in &scan.exclusions {
                let suffix = e
                    .host
                    .map_or_else(String::new, |actor| format!(" #{actor}"));
                ui.label(format!("{}{suffix} · {}", e.scene, e.reason));
            }
        });
        let definition = &library.definitions[&key];
        let mut start = 0;
        // The finder emits candidates in room order. Keep the original indices
        // for explicit approval even when a group is collapsed.
        for group in scan.matches.chunk_by(|a, b| a.scene == b.scene) {
            candidate_group(ui, &mut self.checked, group, start, definition);
            start += group.len();
        }
        review.then(|| {
            self.checked
                .iter()
                .filter_map(|&index| scan.matches.get(index).cloned())
                .collect()
        })
    }
}

fn candidate_group(
    ui: &mut egui::Ui,
    checked: &mut BTreeSet<usize>,
    group: &[Instance],
    start: usize,
    definition: &Definition,
) {
    let name = &group[0].scene;
    let count = group.len();
    let exact = group.iter().filter(|i| i.overrides.is_empty()).count();
    let selected = checked.range(start..start + count).count();
    let caption = format!(
        "{name} · {exact} exact · {} different · {selected} selected",
        count - exact
    );
    egui::CollapsingHeader::new(caption)
        .id_salt(("adopt-room", name))
        .default_open(count != exact || count <= 3)
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.small_button("Select exact in room").clicked() {
                    for (n, item) in group.iter().enumerate() {
                        if item.overrides.is_empty() {
                            checked.insert(start + n);
                        }
                    }
                }
                if ui.small_button("Clear room").clicked() {
                    for n in start..start + count {
                        checked.remove(&n);
                    }
                }
            });
            for (offset, instance) in group.iter().enumerate() {
                let index = start + offset;
                let mut selected = checked.contains(&index);
                if candidate(ui, instance, &mut selected, definition) {
                    if selected {
                        checked.insert(index);
                    } else {
                        checked.remove(&index);
                    }
                }
            }
        });
}

fn candidate(
    ui: &mut egui::Ui,
    i: &Instance,
    selected: &mut bool,
    definition: &Definition,
) -> bool {
    let details = if i.overrides.is_empty() {
        "Exact"
    } else {
        "Differences"
    };
    let mut label = format!(
        "#{} · {details} · {}",
        i.host(),
        i.rules.values().cloned().collect::<Vec<_>>().join(", ")
    );
    if let Some(anchor) = &i.dock {
        label.push_str(&format!(" · Return to {anchor}"));
    }
    let changed = ui.checkbox(selected, label).changed();
    if i.overrides.is_empty() {
        return changed;
    }
    for field in definition.parameters_at(Some(i)) {
        if let Some(value) = i.overrides.get(&field.id) {
            ui.label(format!("{} · {} to {value}", field.label, field.value));
        }
    }
    changed
}
