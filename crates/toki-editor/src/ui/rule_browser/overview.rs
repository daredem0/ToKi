use super::{index::Row, *};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Grouping {
    #[default]
    Triggers,
    Entities,
    Flags,
    Problems,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct GroupFilter {
    pub scene: String,
    pub group: Grouping,
    pub label: String,
}

pub(super) struct Groups(pub BTreeMap<String, Vec<usize>>);

impl Groups {
    pub fn build(rows: &[Row], by: Grouping) -> Self {
        let mut groups = BTreeMap::<String, Vec<usize>>::new();
        for (i, row) in rows.iter().enumerate() {
            for label in by.labels(row) {
                groups.entry(label).or_default().push(i);
            }
        }
        Self(groups)
    }
}

impl GroupFilter {
    pub(super) fn matched_part(&self, row: &Row) -> Option<RulePart> {
        row.steps
            .iter()
            .find(|step| self.group.step_labels(step).contains(&self.label))
            .map(|step| step.part)
    }
}

impl Grouping {
    fn step_labels(self, step: &index::Step) -> BTreeSet<String> {
        let refs = &step.links;
        let mut names = BTreeSet::new();
        match self {
            Self::Triggers if step.part == RulePart::Trigger => {
                let name = step.summary.split('(').next().unwrap_or_default();
                names.insert(name.to_owned());
            }
            Self::Entities => {
                names.extend(refs.reads.union(&refs.writes).map(|id| format!("#{id}")));
                if refs.dynamic {
                    names.insert("Trigger participants".to_string());
                }
            }
            Self::Flags => {
                names.extend(refs.flags.iter().map(|name| format!("Reads · {name}")));
                names.extend(
                    refs.flag_writes
                        .iter()
                        .map(|name| format!("Writes · {name}")),
                );
            }
            _ => {}
        }
        names
    }

    pub fn labels(self, row: &Row) -> BTreeSet<String> {
        let mut names: BTreeSet<_> = row
            .steps
            .iter()
            .flat_map(|step| self.step_labels(step))
            .collect();
        if self == Self::Problems {
            if !row.warnings.is_empty() {
                names.insert("Warnings".into());
            }
            if !row.enabled {
                names.insert("Disabled".into());
            }
            if names.is_empty() {
                names.insert("No issues".into());
            }
        } else if names.is_empty() {
            names.insert("Scene logic".into());
        }
        names
    }
}

impl Browser {
    pub(super) fn overview(&mut self, ui: &mut egui::Ui, editor: &mut EditorUI, name: &str) {
        let count = self.index.rows(name).len();
        ui.horizontal_wrapped(|ui| {
            ui.heading(name);
            ui.label(format!("{count} rules"));
            if ui.button("Search rules").clicked() {
                self.change_page(editor, Page::Rules);
                self.focus_search = true;
            }
            if ui.button("+ Rule").clicked() {
                self.add_rule(editor, name);
            }
        });
        let linked = editor.project.behaviors.library().has_instances(name);
        ui.horizontal_wrapped(|ui| {
            ui.label("Group by");
            if linked
                && ui
                    .selectable_label(!self.view.prefer_groups, "Behaviour")
                    .clicked()
            {
                self.view.prefer_groups = false;
            }
            for (group, text) in [
                (Grouping::Triggers, "Trigger"),
                (Grouping::Entities, "Object"),
                (Grouping::Flags, "Flag"),
                (Grouping::Problems, "Problems"),
            ] {
                let active = (!linked || self.view.prefer_groups) && self.view.grouping == group;
                if ui.selectable_label(active, text).clicked() {
                    self.view.grouping = group;
                    self.view.prefer_groups = true;
                }
            }
        });
        if linked && !self.view.prefer_groups {
            self.drafts(ui, editor, name);
            self.gameplay(ui, editor, name);
            return;
        }
        ui.small("A rule can belong to several groups. The total counts each rule once.");
        self.drafts(ui, editor, name);
        let rows = self.index.rows(name);
        let groups = Groups::build(rows, self.view.grouping);
        let mut request = None;
        egui::ScrollArea::vertical()
            .id_salt(("groups", name))
            .show(ui, |ui| {
                for (label, ids) in groups.0 {
                    let caption = group_caption(editor, name, &label);
                    if group_button(ui, rows, &ids, &caption) {
                        request = Some(label);
                    }
                }
            });
        if let Some(label) = request {
            self.change_page(editor, Page::Rules);
            let group = self.view.grouping;
            self.view = View {
                grouping: group,
                filter: Some(GroupFilter {
                    scene: name.into(),
                    group,
                    label,
                }),
                ..Default::default()
            };
        }
    }

    pub(super) fn drafts(&mut self, ui: &mut egui::Ui, editor: &mut EditorUI, name: &str) {
        let Some(graph) = editor_ui::rule_graph_for_scene(editor, name) else {
            return;
        };
        let origins = self.origins(editor, name);
        if let Some(error) = &origins.error {
            ui.colored_label(ui.visuals().warn_fg_color, error);
        } else if origins.compiled.as_ref() != editor.get_scene(name).map(|s| &s.rules) {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                "This graph draft differs from the active rules. Open Graph to inspect it.",
            );
        }
        if origins.drafts.is_empty() {
            return;
        }
        let mut picked = None;
        ui.collapsing(format!("Draft nodes ({})", origins.drafts.len()), |ui| {
            let badges = crate::rule_graph_ui::rule_graph_node_badges(graph);
            for &id in &origins.drafts {
                let label = crate::rule_graph_ui::rule_graph_node_label(
                    graph,
                    &badges,
                    id,
                    crate::rule_graph_ui::RuleGraphSummaryStyle::Compact,
                )
                .unwrap_or_else(|| format!("Node {id}"));
                if ui.selectable_label(false, label).clicked() {
                    picked = Some(id);
                }
            }
        });
        if let Some(id) = picked {
            self.change_page(editor, Page::Graph);
            editor.set_selection(Selection::RuleGraphNode {
                scene_name: name.into(),
                node_key: format!("node:{id}"),
            });
            ui.ctx()
                .data_mut(|d| d.insert_temp(egui::Id::new(("inspect-graph", name)), id));
        }
    }
}

fn group_caption(editor: &EditorUI, scene: &str, label: &str) -> String {
    let entity = label
        .strip_prefix('#')
        .and_then(|v| v.parse().ok())
        .and_then(|id| editor.get_scene(scene)?.entity(id));
    entity.map_or_else(|| label.to_owned(), |e| format!("{} {label}", e.category))
}

fn group_button(ui: &mut egui::Ui, rows: &[Row], ids: &[usize], label: &str) -> bool {
    let mut sample = ids
        .iter()
        .take(4)
        .map(|i| rows[*i].id.as_str())
        .collect::<Vec<_>>()
        .join("   ·   ");
    if ids.len() > 4 {
        sample.push_str("   …");
    }
    rows::two_lines(
        ui,
        &format!("{label}    ({})", ids.len()),
        &sample,
        false,
        45.,
    )
    .clicked()
}
