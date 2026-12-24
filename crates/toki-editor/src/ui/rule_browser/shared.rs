use super::*;
use editor_ui::SceneRulesGraphCommandData as Change;

pub(in crate::ui) struct SharedChange {
    scene: String,
    data: Change,
    pub(super) affected: Vec<String>,
}

impl SharedChange {
    pub(in crate::ui) fn preview(scene: &str, data: &Change) -> Option<Self> {
        let before = &data.before_rule_set.rules;
        let after = &data.after_rule_set.rules;
        if before == after {
            return None;
        }
        let lookup: std::collections::HashMap<_, _> = after.iter().map(|r| (&r.id, r)).collect();
        let affected: Vec<_> = before
            .iter()
            .filter(|r| lookup.get(&r.id).is_some_and(|new| *new != *r))
            .map(|r| r.id.clone())
            .collect();
        (affected.len() > 1).then(|| Self {
            scene: scene.into(),
            data: data.clone(),
            affected,
        })
    }

    pub(super) fn apply(self, editor: &mut EditorUI, only: Option<&str>) -> bool {
        let scene = &self.scene;
        let data = self.data;
        let rules = editor.get_scene(scene).map(|s| &s.rules);
        if rules != Some(&data.before_rule_set)
            || editor_ui::rule_graph_for_scene(editor, scene) != data.before_graph.as_ref()
        {
            editor.project.error =
                Some("The scene or graph changed during review. Repeat the edit.".into());
            return false;
        }
        let Some(id) = only else {
            return editor_ui::publish_graph_edit(editor, scene, data);
        };
        if !self.affected.iter().any(|name| name == id) {
            return false;
        }
        let mut after = data.before_rule_set.clone();
        let Some(target) = after.rules.iter_mut().find(|rule| rule.id == id) else {
            return false;
        };
        let Some(next) = data.after_rule_set.rules.iter().find(|rule| rule.id == id) else {
            return false;
        };
        target.clone_from(next);
        editor_ui::edit_scene_rules(editor, scene, data.before_rule_set, after)
    }
}

enum Choice {
    Cancel,
    One(String),
    Settings(u64),
    All,
}

pub(super) fn review(ctx: &egui::Context, editor: &mut EditorUI) -> bool {
    let Some(change) = editor.rule_browser.shared.as_ref() else {
        return false;
    };
    let library = editor.project.behaviors.library();
    let owners = change
        .affected
        .iter()
        .map(|rule| library.owner(&change.scene, rule).map(|(id, _)| id))
        .collect::<Vec<_>>();
    let modal = egui::Modal::new(egui::Id::new("shared-step"))
        .show(ctx, |ui| choose_scope(ui, change, &owners));
    let close = modal.should_close();
    if let Some(choice) = modal.inner.or_else(|| close.then_some(Choice::Cancel)) {
        let proposal = editor.rule_browser.shared.take().unwrap();
        match choice {
            Choice::Cancel => {}
            Choice::Settings(id) => editor.behavior_links.open_instance(id),
            Choice::One(id) => {
                proposal.apply(editor, Some(&id));
            }
            Choice::All => {
                proposal.apply(editor, None);
            }
        }
    }
    true
}

fn choose_scope(
    ui: &mut egui::Ui,
    change: &SharedChange,
    owners: &[Option<u64>],
) -> Option<Choice> {
    let linked = owners.iter().any(Option::is_some);
    ui.set_max_width(410.);
    ui.heading("This step is shared");
    ui.label(format!(
        "{} rules in {} use this step.",
        change.affected.len(),
        change.scene
    ));
    ui.label(if linked {
            "Choose a single independent rule to split its path. Open Settings to override or detach a linked instance. Opening Settings discards this graph edit."
        } else {
            "Choose one rule to split its path or update all of them."
        });
    let mut choice = None;
    egui::ScrollArea::vertical()
        .max_height(280.)
        .show(ui, |ui| {
            for (rule, &owner) in change.affected.iter().zip(owners) {
                if let Some(selected) = scope_button(ui, rule, owner) {
                    choice = Some(selected);
                }
            }
        });
    ui.separator();
    ui.horizontal(|ui| {
        if ui.button("Cancel").clicked() {
            choice = Some(Choice::Cancel);
        }
        if !linked
            && ui
                .button(format!("Change all {} rules", change.affected.len()))
                .clicked()
        {
            choice = Some(Choice::All);
        }
    });
    choice
}

fn scope_button(ui: &mut egui::Ui, rule: &str, owner: Option<u64>) -> Option<Choice> {
    match owner {
        Some(id) => ui
            .button(format!("Settings · {rule}"))
            .clicked()
            .then_some(Choice::Settings(id)),
        None => ui
            .button(format!("Only {rule}"))
            .clicked()
            .then(|| Choice::One(rule.into())),
    }
}
