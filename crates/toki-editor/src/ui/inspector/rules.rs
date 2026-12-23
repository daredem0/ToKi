use super::*;

#[path = "rules_flat.rs"]
mod rules_flat;
#[path = "rules_graph/mod.rs"]
mod rules_graph;
#[path = "rules_support.rs"]
mod rules_support;

// Re-export types needed by rules_graph submodules
use super::RuleAudioChoices;
use super::RuleValidationIssue;

pub(super) struct SceneRulesEditorParams<'a> {
    pub(super) scene_name: &'a str,
    pub(super) rule_set: &'a mut RuleSet,
    pub(super) scenes: &'a [toki_core::Scene],
    pub(super) declared_flags: &'a [toki_core::project_runtime::ProjectFlagDefinition],
    pub(super) available_dialog_outcomes: &'a std::collections::BTreeMap<String, Vec<String>>,
    pub(super) config: Option<&'a EditorConfig>,
    pub(super) map_size: Option<(u32, u32)>,
}

impl InspectorSystem {
    pub(super) fn render_scene_rules_editor(
        ui: &mut egui::Ui,
        params: SceneRulesEditorParams<'_>,
    ) -> bool {
        let SceneRulesEditorParams {
            scene_name,
            rule_set,
            scenes,
            declared_flags,
            available_dialog_outcomes,
            config,
            map_size,
        } = params;
        let mut changed = false;
        let choices = crate::ui::editor_domain::ActionChoices {
            scenes,
            dialogs: available_dialog_outcomes,
            flags: declared_flags,
        };
        let validation_issues = choices.validate(rule_set);
        let audio_choices = Self::load_rule_audio_choices(config);

        ui.label("Visual Rules");
        ui.horizontal(|ui| {
            ui.label("Count:");
            ui.label(rule_set.rules.len().to_string());
        });

        if ui.button("➕ Add Rule").clicked() {
            let rule_id = Self::add_default_rule(rule_set);
            tracing::info!("Added rule '{}' to scene '{}'", rule_id, scene_name);
            changed = true;
        }

        if !validation_issues.is_empty() {
            ui.colored_label(
                egui::Color32::from_rgb(255, 210, 80),
                format!("⚠ {} validation issues", validation_issues.len()),
            );
        }

        if rule_set.rules.is_empty() {
            ui.label("No rules configured");
            return changed;
        }

        let mut pending_command = None;
        for (rule_index, rule) in rule_set.rules.iter_mut().enumerate() {
            let outcome = Self::render_rule_editor(
                ui,
                rule,
                rules_flat::RuleEditorContext {
                    scene_name,
                    rule_index,
                    validation_issues: &validation_issues,
                    audio_choices: &audio_choices,
                    choices,
                    map_size,
                },
            );
            changed |= outcome.changed;
            if pending_command.is_none() {
                pending_command = outcome.command;
            }
        }

        if let Some(command) = pending_command {
            match command {
                RuleEditorCommand::Remove(rule_index) => {
                    if Self::remove_rule(rule_set, rule_index).is_some() {
                        changed = true;
                    }
                }
                RuleEditorCommand::Duplicate(rule_index) => {
                    if Self::duplicate_rule(rule_set, rule_index).is_some() {
                        changed = true;
                    }
                }
                RuleEditorCommand::MoveUp(rule_index) => {
                    if let Some(new_index) = Self::move_rule_up(rule_set, rule_index) {
                        changed |= new_index != rule_index;
                    }
                }
                RuleEditorCommand::MoveDown(rule_index) => {
                    if let Some(new_index) = Self::move_rule_down(rule_set, rule_index) {
                        changed |= new_index != rule_index;
                    }
                }
            }
        }

        changed
    }
}

fn rule_hints(ui: &mut egui::Ui, rule: &Rule) {
    let links = crate::editor_services::rule_links::Links::inspect(rule);
    for warning in &links.warnings {
        ui.colored_label(ui.visuals().warn_fg_color, warning);
    }
    if matches!(
        rule.trigger,
        RuleTrigger::OnKey { .. } | RuleTrigger::OnInteract { .. }
    ) || rule
        .conditions
        .iter()
        .any(|c| matches!(c, RuleCondition::KeyHeld { .. }))
    {
        ui.small("E is held for interactions. Space requests a primary attack. Use OnDamaged to react to a hit.");
    }
    if matches!(
        rule.trigger,
        RuleTrigger::OnDeath { .. } | RuleTrigger::OnDamaged { .. }
    ) {
        ui.small("Self is the victim. Other is the attacker, if one exists.");
    }
    if matches!(rule.trigger, RuleTrigger::OnInteract { .. }) {
        ui.small("Self is the interactor. Other is the object being used.");
    }
}

fn compiled_node_hints(ui: &mut egui::Ui, graph: &crate::rule_graph::RuleGraph, selected: u64) {
    use crate::rule_graph::RulePart;
    let mut hits = Vec::new();
    let Ok(rules) = graph.compile_with_origins(|i, node, part| {
        if node == selected {
            hits.push((i, part));
        }
    }) else {
        return;
    };
    hits.sort_by_key(|(i, _)| {
        let rule = &rules.rules[*i];
        (std::cmp::Reverse(rule.priority), &rule.id)
    });
    for (i, part) in hits {
        let rule = &rules.rules[i];
        let part = match part {
            RulePart::Trigger => "Trigger".into(),
            RulePart::Condition(n) => format!("Condition {} of {}", n + 1, rule.conditions.len()),
            RulePart::Action(n) => format!("Action {} of {}", n + 1, rule.actions.len()),
        };
        ui.label(format!("{} · priority {} · {part}", rule.id, rule.priority));
        rule_hints(ui, rule);
    }
    ui.small("All conditions run before actions. For each trigger, priority descends and ties use rule ID.");
}
