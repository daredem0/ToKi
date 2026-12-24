//! Validate rule data independently of the widget used to edit it.
use std::collections::BTreeMap;
use toki_core::rules::{
    Rule, RuleAction, RuleCondition, RuleIntSource, RuleSet, RuleTarget, RuleTrigger,
    RuleVec2IntSource,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuleValidationIssue {
    pub rule_index: usize,
    pub action_index: Option<usize>,
    pub message: String,
}

#[derive(Clone, Copy)]
pub(crate) struct ActionChoices<'a> {
    pub scenes: &'a [toki_core::Scene],
    pub dialogs: &'a std::collections::BTreeMap<String, Vec<String>>,
    pub flags: &'a [toki_core::project_runtime::ProjectFlagDefinition],
}

impl ActionChoices<'_> {
    pub fn validate(self, rules: &RuleSet) -> Vec<RuleValidationIssue> {
        let mut counts = BTreeMap::new();
        for rule in &rules.rules {
            *counts.entry(&rule.id).or_insert(0) += 1;
        }
        let mut issues = Vec::new();
        for (rule_index, rule) in rules.rules.iter().enumerate() {
            let mut messages = self.rule_issues(rule);
            if counts[&rule.id] > 1 {
                messages.push(format!("Duplicate rule id '{}'", rule.id));
            }
            issues.extend(messages.into_iter().map(|message| RuleValidationIssue {
                rule_index,
                action_index: None,
                message,
            }));
            for (index, action) in rule.actions.iter().enumerate() {
                issues.extend(
                    self.issues(action)
                        .into_iter()
                        .map(|message| RuleValidationIssue {
                            rule_index,
                            action_index: Some(index),
                            message,
                        }),
                );
            }
        }
        issues
    }

    fn rule_issues(self, rule: &Rule) -> Vec<String> {
        let mut issues = Vec::new();
        require_text(&mut issues, &rule.id, "Rule id must not be empty");
        if let RuleTrigger::OnDialogComplete {
            dialog_id,
            outcome_id,
        } = &rule.trigger
        {
            require_text(
                &mut issues,
                dialog_id,
                "OnDialogComplete requires a dialog id",
            );
            require_text(
                &mut issues,
                outcome_id,
                "OnDialogComplete requires an outcome id",
            );
        }
        for (index, condition) in rule.conditions.iter().enumerate() {
            if let Some(message) = self.condition_issue(condition) {
                issues.push(format!("Condition {} {message}", index + 1));
            }
        }
        issues
    }

    fn condition_issue(self, condition: &RuleCondition) -> Option<String> {
        use RuleCondition::*;
        match condition {
            Always
            | KeyHeld { .. }
            | TriggerOtherIsPlayer
            | TriggerOtherIsKind { .. }
            | TriggerOtherHasTag { .. } => None,
            EntryReason { any_of } => any_of.is_empty().then(|| "needs an entry reason".into()),
            Expression { expression } if expression.trim().is_empty() => {
                Some("expression must not be empty".into())
            }
            Expression { expression } => expression_issue(expression),
            TargetExists { target }
            | InteractionFocus { target, .. }
            | WithinRange { target, .. }
            | EntityActive { target, .. }
            | HealthBelow { target, .. }
            | HealthAbove { target, .. }
            | EntityIsKind { target, .. }
            | EntityHasTag { target, .. }
            | HasInventoryItem { target, .. } => invalid_target(target),
            FlagEquals { flag, .. } | FlagSet { flag } | FlagGreaterThan { flag, .. } => {
                let name = flag.trim();
                if name.is_empty() {
                    return Some("flag name must not be empty".into());
                }
                self.undeclared(name)
                    .then(|| format!("references undeclared flag '{name}'"))
            }
        }
    }

    fn undeclared(self, flag: &str) -> bool {
        let mut declared = self
            .flags
            .iter()
            .map(|f| f.id.trim())
            .filter(|id| !id.is_empty())
            .peekable();
        declared.peek().is_some() && !declared.any(|id| id == flag)
    }

    /// The caller attaches rule indices or graph node locations.
    pub fn issues(self, action: &RuleAction) -> Vec<String> {
        use RuleAction::*;
        let mut issues = Vec::new();
        let out = &mut issues;
        match action {
            Atmosphere(cmd) => {
                if let Err(e) = cmd.validate() {
                    out.push(e.to_string());
                }
            }
            Lighting {
                target, command, ..
            } => {
                use toki_core::lighting::LightCommand::*;
                if let Some(t) = target {
                    check_target(out, "Lighting", t);
                }
                match command {
                    SetEntityLight { .. } if target.is_none() => {
                        out.push("An entity light needs a target".into())
                    }
                    PlayTimeline {
                        timeline, channel, ..
                    } => {
                        require_text(out, timeline, "Choose a timeline");
                        require_text(out, channel, "Choose an effect channel");
                    }
                    SetLightGroup { group, .. } => require_text(out, group, "Choose a light group"),
                    PlayEffect { channel, .. } | StopEffect { channel } => {
                        require_text(out, channel, "Choose an effect channel")
                    }
                    _ => {}
                }
            }
            CancelCueGroup { group } => {
                if !toki_core::audio::valid_id(group) {
                    out.push("Choose a valid cancel group".into());
                }
            }
            PlayCue(c) => {
                if c.cancel_group
                    .as_ref()
                    .is_some_and(|id| !toki_core::audio::valid_id(id))
                {
                    out.push("Choose a valid cancel group".into());
                }
                if !toki_core::audio::valid_id(&c.cue) {
                    out.push("Choose a sound cue".into());
                }
                if c.gain > 100 {
                    out.push("Gain cannot exceed 100%".into());
                }
                if let Some(t) = &c.target {
                    check_target(out, "PlayCue", t);
                }
            }
            PlaySound { sound_id, .. } => {
                require_text(out, sound_id, "PlaySound requires a non-empty sound id")
            }
            PlayMusic { track_id } => {
                require_text(out, track_id, "PlayMusic requires a non-empty track id")
            }
            PlayAnimation { .. } | SetEntityActive { .. } => {}
            SetVelocity { target, velocity } => {
                check_target(out, "SetVelocity", target);
                check_vector(out, velocity, ["SetVelocity x", "SetVelocity y"]);
            }
            DestroySelf { target } => check_target(out, "DestroySelf", target),
            Spawn { position, .. } => check_vector(out, position, ["Spawn position"; 2]),
            SwitchScene {
                scene_name,
                spawn_point_id,
                duration_ms,
                ..
            } => {
                self.check_destination(out, scene_name.trim(), spawn_point_id.trim());
                if *duration_ms == Some(0) {
                    out.push("SwitchScene override duration must be positive".into());
                }
            }
            StartDialog { dialog_id } => self.check_dialog(out, dialog_id.trim()),
            SetFlag { flag, value } => {
                self.check_flag(out, flag);
                check_expression(out, "SetFlag value", value.expression());
            }
            IncrementFlag { flag, amount } => {
                self.check_flag(out, flag);
                check_expression(out, "IncrementFlag amount", amount.expression());
            }
            ClearFlag { flag } => self.check_flag(out, flag),
            DamageEntity { amount, .. } => check_amount(out, "DamageEntity", amount),
            HealEntity { amount, .. } => check_amount(out, "HealEntity", amount),
            TeleportEntity { tile_x, tile_y, .. } => {
                check_expression(out, "TeleportEntity tile_x", tile_x.expression());
                check_expression(out, "TeleportEntity tile_y", tile_y.expression());
            }
            AddInventoryItem { item_id, count, .. } => {
                check_item(out, "AddInventoryItem", item_id, *count)
            }
            RemoveInventoryItem { item_id, count, .. } => {
                check_item(out, "RemoveInventoryItem", item_id, *count)
            }
            SaveGame { slot } | LoadGame { slot } => {
                if !(1..=3).contains(slot) {
                    out.push("Save/load slot must be between 1 and 3".into());
                }
            }
            ShowUi { ui_id } | HideUi { ui_id } => check_ui_id(out, ui_id.as_str()),
            UpdateUiBinding {
                ui_id,
                binding_key,
                value,
            } => {
                check_ui_id(out, ui_id.as_str());
                require_text(
                    out,
                    binding_key,
                    "UpdateUiBinding requires a non-empty binding key",
                );
                check_expression(out, "UpdateUiBinding value", value.expression());
            }
        }
        issues
    }

    fn check_dialog(self, issues: &mut Vec<String>, id: &str) {
        if id.is_empty() {
            issues.push("StartDialog requires a dialog id".into());
        } else if !self.dialogs.is_empty() && !self.dialogs.contains_key(id) {
            issues.push(format!("StartDialog target '{id}' does not exist"));
        }
    }

    fn check_destination(self, issues: &mut Vec<String>, name: &str, spawn: &str) {
        if name.is_empty() {
            issues.push("SwitchScene requires a scene name".into());
        }
        if spawn.is_empty() {
            issues.push("SwitchScene requires a spawn point id".into());
        }
        if name.is_empty() || self.scenes.is_empty() {
            return;
        }
        let Some(scene) = self.scenes.iter().find(|scene| scene.name == name) else {
            issues.push(format!("SwitchScene target scene '{name}' does not exist"));
            return;
        };
        if !spawn.is_empty() && !scene.spawn_point_ids().iter().any(|id| id == spawn) {
            issues.push(format!(
                "SwitchScene target spawn point '{spawn}' does not exist in scene '{name}'"
            ));
        }
    }

    fn check_flag(self, issues: &mut Vec<String>, flag: &str) {
        let flag = flag.trim();
        if flag.is_empty() {
            issues.push("Flag actions require a non-empty flag name".into());
        } else if self.undeclared(flag) {
            issues.push(format!("Flag action references undeclared flag '{flag}'"));
        }
    }
}

fn require_text(issues: &mut Vec<String>, text: &str, message: &str) {
    if text.trim().is_empty() {
        issues.push(message.into());
    }
}

fn check_ui_id(issues: &mut Vec<String>, id: &str) {
    require_text(issues, id, "UI actions require a non-empty UI id");
}

fn invalid_target(target: &RuleTarget) -> Option<String> {
    matches!(target, RuleTarget::Entity(0)).then(|| "entity target must be non-zero".into())
}

fn check_target(issues: &mut Vec<String>, label: &str, target: &RuleTarget) {
    if let Some(problem) = invalid_target(target) {
        issues.push(format!("{label} {problem}"));
    }
}

fn expression_issue(expression: &str) -> Option<String> {
    toki_core::expression::Expression::parse(expression)
        .err()
        .map(|error| format!("has invalid expression: {error}"))
}

fn check_expression(issues: &mut Vec<String>, label: &str, expression: Option<&str>) {
    if let Some(problem) = expression.and_then(expression_issue) {
        issues.push(format!("{label} {problem}"));
    }
}

fn check_vector(issues: &mut Vec<String>, source: &RuleVec2IntSource, labels: [&str; 2]) {
    if let RuleVec2IntSource::Expression { x, y } = source {
        check_expression(issues, labels[0], x.expression());
        check_expression(issues, labels[1], y.expression());
    }
}

fn check_amount(issues: &mut Vec<String>, action: &str, amount: &RuleIntSource) {
    if amount.as_literal().is_some_and(|value| value <= 0) {
        issues.push(format!("{action} amount must be positive"));
    }
    if let Some(problem) = amount.expression().and_then(expression_issue) {
        issues.push(format!("{action} amount {problem}"));
    }
}

fn check_item(issues: &mut Vec<String>, action: &str, item_id: &str, count: u32) {
    if item_id.trim().is_empty() {
        issues.push(format!("{action} requires a non-empty item id"));
    }
    if count == 0 {
        issues.push(format!("{action} count must be at least 1"));
    }
}
