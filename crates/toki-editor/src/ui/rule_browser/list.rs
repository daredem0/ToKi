use super::{
    index::{Filter, Relation},
    *,
};

const ROW: f32 = 39.;

#[derive(Clone, Copy)]
pub(super) struct Hit {
    scene: usize,
    row: usize,
    part: RulePart,
    relation: Option<Relation>,
}

impl Browser {
    pub(super) fn list_view(
        &mut self,
        ui: &mut egui::Ui,
        editor: &mut EditorUI,
        scene: &str,
        flags: &[Flag],
        config: Option<&EditorConfig>,
    ) {
        let query_changed = self.search(ui, editor, scene);
        self.drafts(ui, editor, scene);
        let hits = self.results(editor, scene);
        let mut selected = self.selected_index(editor, &hits);
        if selected.is_none() && !hits.is_empty() && !self.view.project {
            selected = Some(0);
        }
        if let Some(i) = selected {
            let hit = hits[i];
            if query_changed && (!self.view.query.is_empty() || self.view.subject.is_some()) {
                let scene = &editor.scenes[hit.scene].name;
                let id = &self.index.rows(scene)[hit.row].id;
                self.view.selected = Some(Location::new(scene, id, hit.part));
                self.reveal_row = true;
                ui.ctx().data_mut(|d| {
                    d.insert_temp(crate::ui::playtest::focus_id(scene, id), hit.part)
                });
            } else {
                self.select_row(editor, hit, false, false);
            }
        }
        let narrow = ui.available_width() < 550.;
        let show_list = !self.view.collapsed || selected.is_none();
        let width = if narrow {
            ui.available_width()
        } else {
            (ui.available_width() * 0.36).clamp(210., 350.)
        };
        let height = ui.available_height();
        ui.horizontal_top(|ui| {
            if show_list {
                ui.allocate_ui_with_layout(
                    egui::vec2(width, height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(width);
                        self.rows(ui, editor, &hits, &mut selected, narrow);
                    },
                );
                if !narrow {
                    ui.separator();
                }
            }
            if !narrow || !show_list {
                if selected.is_some() {
                    self.detail(ui, editor, flags, config);
                } else {
                    ui.label("Choose a matching rule to inspect its steps.");
                }
            }
        });
    }

    pub(super) fn add_rule(&mut self, editor: &mut EditorUI, name: &str) {
        let Some(id) = InspectorSystem::append_rule(editor, name) else {
            return;
        };
        self.remember(editor);
        graph_state_mut(editor).sub_view = Page::Rules;
        self.view = View {
            selected: Some(Location::new(name, &id, RulePart::Trigger)),
            editing: true,
            ..Default::default()
        };
        self.reveal_row = true;
        self.index = Default::default();
    }

    pub(super) fn results(&self, editor: &EditorUI, scene: &str) -> Vec<Hit> {
        let filter = Filter::new(&self.view.query);
        let mut hits = Vec::new();
        for (i, s) in editor.scenes.iter().enumerate() {
            if !self.view.project && s.name != scene {
                continue;
            }
            let rows = self.index.rows(&s.name);
            hits.extend(rows.iter().enumerate().filter_map(|(j, row)| {
                if self
                    .view
                    .filter
                    .as_ref()
                    .is_some_and(|g| !g.group.labels(row).contains(&g.label))
                {
                    return None;
                }
                let mut part = row.find(&filter)?;
                if self.view.query.is_empty() {
                    if let Some(group) = &self.view.filter {
                        part = group.matched_part(row).unwrap_or(part);
                    }
                }
                let mut relation = None;
                if let Some(subject) = &self.view.subject {
                    relation = Some(row.relation(subject.id, subject.tile)?);
                    if self.view.query.is_empty() {
                        part = row
                            .steps
                            .iter()
                            .find(|step| step.links.mentions(subject.id))
                            .map_or(part, |step| step.part);
                    }
                }
                Some(Hit {
                    scene: i,
                    row: j,
                    part,
                    relation,
                })
            }));
        }
        hits
    }

    fn selected_index(&self, editor: &EditorUI, hits: &[Hit]) -> Option<usize> {
        let target = self.view.selected.as_ref()?;
        hits.iter().position(|hit| {
            let room = &editor.scenes[hit.scene];
            room.name == target.scene && room.rules.rules[hit.row].id == target.id
        })
    }

    fn rows(
        &mut self,
        ui: &mut egui::Ui,
        editor: &mut EditorUI,
        hits: &[Hit],
        selected: &mut Option<usize>,
        narrow: bool,
    ) {
        if let Some(g) = &self.view.filter {
            ui.label(&g.label);
        }
        if let Some(s) = &self.view.subject {
            ui.label(format!("Pinned · #{} in {}", s.id, s.scene))
                .on_hover_text("Choose Scene to unpin this object.");
        }
        let total: usize = editor
            .scenes
            .iter()
            .filter(|s| self.view.project || editor.active_scene.as_ref() == Some(&s.name))
            .map(|s| s.rules.rules.len())
            .sum();
        ui.small(format!("{} of {total} rules", hits.len()));
        if hits.is_empty() {
            ui.label("No matching rules.");
            return;
        }
        let key = self.keys(ui, *selected, hits.len());
        if let Some(i) = key {
            *selected = Some(i);
            self.reveal_row = true;
        }
        let stride = ROW + ui.spacing().item_spacing.y;
        let mut scroll = egui::ScrollArea::vertical()
            .id_salt("rule_results")
            .auto_shrink([false, false]);
        if std::mem::take(&mut self.reveal_row) {
            self.view.scroll =
                (selected.unwrap_or(0) as f32 * stride - ui.available_height() / 2.).max(0.);
        }
        scroll = scroll.vertical_scroll_offset(self.view.scroll);
        let mut clicked = None;
        let output = scroll.show_rows(ui, ROW, hits.len(), |ui, range| {
            for i in range {
                if self.row_button(ui, editor, &hits[i], *selected == Some(i)) {
                    clicked = Some(i);
                }
            }
        });
        self.view.scroll = output.state.offset.y;
        if let Some(i) = clicked.or(key) {
            *selected = Some(i);
            self.select_row(editor, hits[i], true, narrow);
        }
    }

    fn row_button(&self, ui: &mut egui::Ui, editor: &EditorUI, hit: &Hit, selected: bool) -> bool {
        let scene = &editor.scenes[hit.scene].name;
        let row = &self.index.rows(scene)[hit.row];
        let status = if !row.warnings.is_empty() {
            "Warning · "
        } else if !row.enabled {
            "Off · "
        } else {
            ""
        };
        let label = match hit.relation {
            Some(relation) => relation.label(),
            None if self.view.project => scene.as_str(),
            None => "",
        };
        let trigger = &row.steps[0].summary;
        let sub = if label.is_empty() {
            trigger.clone()
        } else {
            format!("{label} · {trigger}")
        };
        rows::two_lines(ui, &format!("{status}{}", row.id), &sub, selected, ROW).clicked()
    }

    fn select_row(&mut self, editor: &mut EditorUI, hit: Hit, explicit: bool, narrow: bool) {
        let scene = &editor.scenes[hit.scene].name;
        let row = &self.index.rows(scene)[hit.row];
        let same = self
            .view
            .selected
            .as_ref()
            .is_some_and(|loc| loc.scene == *scene && loc.id == row.id);
        if !explicit && (same || self.view.project) {
            return;
        }
        let location = Location::new(scene, &row.id, hit.part);
        if explicit {
            self.remember(editor);
            if self.view.subject.is_none() {
                editor.clear_selection();
            }
            editor.active_scene = Some(location.scene.clone());
            self.view.collapsed = narrow;
        }
        self.view.selected = Some(location);
        self.view.editing = false;
    }

    fn keys(&self, ui: &egui::Ui, current: Option<usize>, len: usize) -> Option<usize> {
        if self.view.editing
            || (ui.ctx().wants_keyboard_input()
                && !ui.memory(|m| m.has_focus(egui::Id::new("rule_search"))))
        {
            return None;
        }
        ui.input_mut(|input| {
            if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown) {
                Some(current.map_or(0, |i| (i + 1).min(len - 1)))
            } else if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp) {
                Some(current.unwrap_or(0).saturating_sub(1))
            } else if input.consume_key(egui::Modifiers::NONE, egui::Key::Enter) {
                current.or(Some(0))
            } else {
                None
            }
        })
    }
}
