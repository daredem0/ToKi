use super::*;
use crate::project::assets::ProjectAudioAssetKind;
use crate::ui::editor_domain::{
    default_rule_action as shared_default_rule_action,
    default_rule_condition as shared_default_rule_condition,
    default_rule_trigger as shared_default_rule_trigger,
    rule_action_kind as shared_rule_action_kind,
    rule_action_kind_label as shared_rule_action_kind_label,
    rule_condition_kind as shared_rule_condition_kind,
    rule_condition_kind_label as shared_rule_condition_kind_label,
    rule_key_label as shared_rule_key_label,
    rule_sound_channel_label as shared_rule_sound_channel_label,
    rule_spawn_entity_type_label as shared_rule_spawn_entity_type_label,
    rule_trigger_kind as shared_rule_trigger_kind,
    rule_trigger_kind_label as shared_rule_trigger_kind_label,
};
use toki_core::rules::{RuleIntSource, RuleVec2IntSource};

impl InspectorSystem {
    pub(in super::super) fn render_rule_int_source_editor(
        ui: &mut egui::Ui,
        id_salt: impl std::hash::Hash,
        label: &str,
        value: &mut RuleIntSource,
    ) -> bool {
        #[derive(Clone, Copy, PartialEq, Eq)]
        enum IntSourceMode {
            Literal,
            Expression,
        }

        let mut changed = false;
        let current_mode = match value {
            RuleIntSource::Literal(_) => IntSourceMode::Literal,
            RuleIntSource::Expression { .. } => IntSourceMode::Expression,
        };
        let mut selected_mode = current_mode;
        ui.horizontal(|ui| {
            ui.label(label);
            egui::ComboBox::from_id_salt((&id_salt, "mode"))
                .selected_text(match current_mode {
                    IntSourceMode::Literal => "Literal",
                    IntSourceMode::Expression => "Expr",
                })
                .show_ui(ui, |ui| {
                    changed |= ui
                        .selectable_value(&mut selected_mode, IntSourceMode::Literal, "Literal")
                        .changed();
                    changed |= ui
                        .selectable_value(
                            &mut selected_mode,
                            IntSourceMode::Expression,
                            "Expression",
                        )
                        .changed();
                });
        });

        if selected_mode != current_mode {
            match selected_mode {
                IntSourceMode::Literal => value.set_literal(value.as_literal().unwrap_or_default()),
                IntSourceMode::Expression => {
                    value.set_expression(value.as_literal().unwrap_or_default().to_string())
                }
            }
        }

        match value {
            RuleIntSource::Literal(literal) => {
                ui.horizontal(|ui| {
                    ui.label("Value:");
                    changed |= ui.add(egui::DragValue::new(literal).speed(1.0)).changed();
                });
            }
            RuleIntSource::Expression { expr } => {
                ui.horizontal(|ui| {
                    ui.label("Expr:");
                    changed |= ui.text_edit_singleline(expr).changed();
                });
            }
        }

        changed
    }

    pub(in super::super) fn render_rule_vec2_source_editor(
        ui: &mut egui::Ui,
        id_salt: impl std::hash::Hash,
        label: &str,
        value: &mut RuleVec2IntSource,
    ) -> bool {
        #[derive(Clone, Copy, PartialEq, Eq)]
        enum VecSourceMode {
            Literal,
            Components,
        }

        let mut changed = false;
        let current_mode = match value {
            RuleVec2IntSource::Literal(_) => VecSourceMode::Literal,
            RuleVec2IntSource::Expression { .. } => VecSourceMode::Components,
        };
        let mut selected_mode = current_mode;
        ui.horizontal(|ui| {
            ui.label(label);
            egui::ComboBox::from_id_salt((&id_salt, "mode"))
                .selected_text(match current_mode {
                    VecSourceMode::Literal => "Literal",
                    VecSourceMode::Components => "Per Axis",
                })
                .show_ui(ui, |ui| {
                    changed |= ui
                        .selectable_value(&mut selected_mode, VecSourceMode::Literal, "Literal")
                        .changed();
                    changed |= ui
                        .selectable_value(&mut selected_mode, VecSourceMode::Components, "Per Axis")
                        .changed();
                });
        });

        if selected_mode != current_mode {
            match selected_mode {
                VecSourceMode::Literal => value.set_literal(value.as_literal().unwrap_or([0, 0])),
                VecSourceMode::Components => {
                    let [x, y] = value.as_literal().unwrap_or([0, 0]);
                    value.set_expression(RuleIntSource::Literal(x), RuleIntSource::Literal(y));
                }
            }
        }

        match value {
            RuleVec2IntSource::Literal(literal) => {
                ui.horizontal(|ui| {
                    ui.label("X:");
                    changed |= ui
                        .add(egui::DragValue::new(&mut literal[0]).speed(1.0))
                        .changed();
                    ui.label("Y:");
                    changed |= ui
                        .add(egui::DragValue::new(&mut literal[1]).speed(1.0))
                        .changed();
                });
            }
            RuleVec2IntSource::Expression { x, y } => {
                changed |= Self::render_rule_int_source_editor(ui, (&id_salt, "x"), "X:", x);
                changed |= Self::render_rule_int_source_editor(ui, (&id_salt, "y"), "Y:", y);
            }
        }

        changed
    }

    pub(in super::super) fn render_save_slot_editor(ui: &mut egui::Ui, slot: &mut u8) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label("Slot:");
            let mut slot_i32 = (*slot).clamp(1, 3) as i32;
            if ui
                .add(egui::DragValue::new(&mut slot_i32).speed(1.0).range(1..=3))
                .changed()
            {
                *slot = slot_i32.clamp(1, 3) as u8;
                changed = true;
            }
        });
        changed
    }

    pub(in super::super) fn next_rule_id(rule_set: &RuleSet) -> String {
        let mut index = 1usize;
        loop {
            let candidate = format!("rule_{}", index);
            if !rule_set.rules.iter().any(|rule| rule.id == candidate) {
                return candidate;
            }
            index += 1;
        }
    }

    pub(in super::super) fn add_default_rule(rule_set: &mut RuleSet) -> String {
        let id = Self::next_rule_id(rule_set);
        let rule = Rule {
            id: id.clone(),
            enabled: true,
            priority: 0,
            once: false,
            log_enabled: false,
            trigger: RuleTrigger::OnUpdate,
            conditions: vec![RuleCondition::Always],
            actions: vec![RuleAction::PlaySound {
                channel: RuleSoundChannel::Movement,
                sound_id: "sfx_placeholder".to_string(),
            }],
        };
        rule_set.rules.push(rule);
        id
    }

    pub(in super::super) fn duplicate_rule(
        rule_set: &mut RuleSet,
        rule_index: usize,
    ) -> Option<usize> {
        let source_rule = rule_set.rules.get(rule_index)?.clone();
        let mut duplicated = source_rule;
        duplicated.id = Self::next_rule_id(rule_set);
        let insert_index = (rule_index + 1).min(rule_set.rules.len());
        rule_set.rules.insert(insert_index, duplicated);
        Some(insert_index)
    }

    pub(in super::super) fn remove_rule(
        rule_set: &mut RuleSet,
        rule_index: usize,
    ) -> Option<usize> {
        if rule_index >= rule_set.rules.len() {
            return None;
        }

        rule_set.rules.remove(rule_index);
        if rule_set.rules.is_empty() {
            None
        } else if rule_index < rule_set.rules.len() {
            Some(rule_index)
        } else {
            Some(rule_set.rules.len() - 1)
        }
    }

    pub(in super::super) fn move_rule_up(
        rule_set: &mut RuleSet,
        rule_index: usize,
    ) -> Option<usize> {
        if rule_index >= rule_set.rules.len() {
            return None;
        }
        if rule_index == 0 {
            return Some(0);
        }

        rule_set.rules.swap(rule_index - 1, rule_index);
        Some(rule_index - 1)
    }

    pub(in super::super) fn move_rule_down(
        rule_set: &mut RuleSet,
        rule_index: usize,
    ) -> Option<usize> {
        if rule_index >= rule_set.rules.len() {
            return None;
        }
        if rule_index + 1 >= rule_set.rules.len() {
            return Some(rule_index);
        }

        rule_set.rules.swap(rule_index, rule_index + 1);
        Some(rule_index + 1)
    }

    pub(in super::super) fn add_action(rule: &mut Rule, action_kind: RuleActionKind) {
        rule.actions.push(shared_default_rule_action(action_kind));
    }

    pub(in super::super) fn add_condition(rule: &mut Rule, condition_kind: RuleConditionKind) {
        rule.conditions
            .push(shared_default_rule_condition(condition_kind));
    }

    pub(in super::super) fn remove_condition(rule: &mut Rule, condition_index: usize) -> bool {
        if condition_index >= rule.conditions.len() {
            return false;
        }
        rule.conditions.remove(condition_index);
        if rule.conditions.is_empty() {
            rule.conditions.push(RuleCondition::Always);
        }
        true
    }

    pub(in super::super) fn switch_condition_kind(
        condition: &mut RuleCondition,
        condition_kind: RuleConditionKind,
    ) {
        *condition = shared_default_rule_condition(condition_kind);
    }

    pub(in super::super) fn remove_action(rule: &mut Rule, action_index: usize) -> bool {
        if action_index >= rule.actions.len() {
            return false;
        }
        rule.actions.remove(action_index);
        true
    }

    pub(in super::super) fn switch_action_kind(
        action: &mut RuleAction,
        action_kind: RuleActionKind,
    ) {
        *action = shared_default_rule_action(action_kind);
    }

    pub(in super::super) fn condition_kind(condition: &RuleCondition) -> RuleConditionKind {
        shared_rule_condition_kind(condition)
    }

    pub(in super::super) fn condition_kind_label(
        condition_kind: RuleConditionKind,
    ) -> &'static str {
        shared_rule_condition_kind_label(condition_kind)
    }

    pub(in super::super) fn action_kind(action: &RuleAction) -> RuleActionKind {
        shared_rule_action_kind(action)
    }

    pub(in super::super) fn action_kind_label(action_kind: RuleActionKind) -> &'static str {
        shared_rule_action_kind_label(action_kind)
    }

    pub(in super::super) fn spawn_entity_type_label(
        entity_type: RuleSpawnEntityType,
    ) -> &'static str {
        shared_rule_spawn_entity_type_label(entity_type)
    }

    pub(in super::super) fn sound_channel_label(channel: RuleSoundChannel) -> &'static str {
        shared_rule_sound_channel_label(channel)
    }

    pub(in super::super) fn trigger_kind(trigger: &RuleTrigger) -> RuleTriggerKind {
        shared_rule_trigger_kind(trigger)
    }

    pub(in super::super) fn trigger_kind_label(kind: RuleTriggerKind) -> &'static str {
        shared_rule_trigger_kind_label(kind)
    }

    pub(in super::super) fn set_rule_trigger_kind(rule: &mut Rule, kind: RuleTriggerKind) {
        rule.trigger = shared_default_rule_trigger(kind);
    }

    pub(in super::super) fn rule_key_label(key: RuleKey) -> &'static str {
        shared_rule_key_label(key)
    }

    pub(in super::super) fn load_rule_audio_choices(
        config: Option<&EditorConfig>,
    ) -> RuleAudioChoices {
        let Some(project_path) = config.and_then(|cfg| cfg.current_project_path()) else {
            return RuleAudioChoices::default();
        };

        RuleAudioChoices {
            sfx: crate::project::ProjectAssets::discover_project_audio_names(
                project_path,
                ProjectAudioAssetKind::Sfx,
            ),
            music: crate::project::ProjectAssets::discover_project_audio_names(
                project_path,
                ProjectAudioAssetKind::Music,
            ),
        }
    }
}
