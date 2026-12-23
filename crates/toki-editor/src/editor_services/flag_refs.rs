//! Typed flag fields outside executable rules.
use super::rule_links::FlagReferences;
use crate::rule_graph::{RuleGraph, RuleGraphNodeKind};
use anyhow::Result;
use toki_core::{
    dialog::{DialogCondition, DialogNodeKind, DialogTree},
    rules::Rule,
    ui_layout::{UiBinding, UiProgressBinding, UiTextSegment, UiWidgetKind, UiWidgetNode},
};

impl FlagReferences {
    /// An identity scan checks that a deletion leaves no unresolved reads or writes.
    pub fn finish(mut self) -> Result<Vec<String>> {
        self.sites.sort();
        anyhow::ensure!(
            self.from != self.to || self.sites.is_empty(),
            "'{}' is still used in\n{}",
            self.from,
            self.sites.join("\n")
        );
        Ok(self.sites)
    }

    pub fn rules(&mut self, document: &str, rules: &mut [Rule]) -> Result<()> {
        for rule in rules {
            let path = format!("{document} / {}", rule.id);
            for (index, condition) in rule.conditions.iter_mut().enumerate() {
                self.condition(format!("{path}.conditions[{index}]"), condition)?;
            }
            for (index, action) in rule.actions.iter_mut().enumerate() {
                self.action(format!("{path}.actions[{index}]"), action)?;
            }
        }
        Ok(())
    }

    pub fn graph(&mut self, scene: &str, graph: &mut RuleGraph) -> Result<()> {
        for node in &mut graph.nodes {
            let path = format!("{scene} / graph node {}", node.id);
            match &mut node.kind {
                RuleGraphNodeKind::Trigger(_) => (),
                RuleGraphNodeKind::Condition(c) => self.condition(path, c)?,
                RuleGraphNodeKind::Action(a) => self.action(path, a)?,
            }
        }
        Ok(())
    }

    pub fn dialog(&mut self, file: &str, dialog: &mut DialogTree) {
        for node in &mut dialog.nodes {
            let path = format!("{file} / {}", node.id);
            self.dialog_conditions(&path, &mut node.conditions);
            match &mut node.kind {
                DialogNodeKind::Choice { choices, .. } => {
                    for choice in choices {
                        self.dialog_conditions(
                            &format!("{path}.choices[{}]", choice.id),
                            &mut choice.conditions,
                        );
                    }
                }
                DialogNodeKind::Branch { branches, .. } => {
                    for (i, branch) in branches.iter_mut().enumerate() {
                        self.dialog_conditions(
                            &format!("{path}.branches[{i}]"),
                            &mut branch.conditions,
                        );
                    }
                }
                DialogNodeKind::Line { .. } | DialogNodeKind::End { .. } => (),
            }
        }
    }

    fn dialog_conditions(&mut self, path: &str, conditions: &mut [DialogCondition]) {
        use DialogCondition::*;
        for (i, condition) in conditions.iter_mut().enumerate() {
            match condition {
                FlagEquals { flag, .. } | FlagSet { flag } | FlagGreaterThan { flag, .. } => {
                    self.field(format!("{path}.conditions[{i}]"), flag)
                }
                HealthBelow { .. }
                | HealthAbove { .. }
                | HasInventoryItem { .. }
                | EntityHasTag { .. }
                | EntityIsKind { .. } => (),
            }
        }
    }

    pub fn widget(&mut self, file: &str, node: &mut UiWidgetNode) -> Result<()> {
        use UiWidgetKind::*;
        let path = format!("{file} / {}", node.id);
        if let Some(source) = &mut node.visible_if {
            self.expression(format!("{path}.visible_if"), source)?;
        }
        if let Some(source) = &mut node.enabled_if {
            self.expression(format!("{path}.enabled_if"), source)?;
        }
        match &mut node.kind {
            Image {
                index: Some(index), ..
            } => self.binding(format!("{path}.index"), index)?,
            IconMeter { value, .. } => self.binding(format!("{path}.value"), value)?,
            Label { content } | Button { label: content } => {
                for (i, segment) in content.segments.iter_mut().enumerate() {
                    if let UiTextSegment::Binding { binding } = segment {
                        self.binding(format!("{path}.segments[{i}]"), binding)?;
                    }
                }
            }
            ProgressBar { value } | Slider { value, .. } => self.progress(&path, value)?,
            Image { index: None, .. } | GridContainer { .. } => (),
        }
        for child in &mut node.children {
            self.widget(file, child)?;
        }
        Ok(())
    }

    fn progress(&mut self, path: &str, value: &mut UiProgressBinding) -> Result<()> {
        match value {
            UiProgressBinding::CurrentMax { current, max } => {
                self.binding(format!("{path}.current"), current)?;
                self.binding(format!("{path}.max"), max)
            }
            UiProgressBinding::Percent { percent } => {
                self.binding(format!("{path}.percent"), percent)
            }
        }
    }

    fn binding(&mut self, scope: String, binding: &mut UiBinding) -> Result<()> {
        match binding {
            UiBinding::ValuePath { path, .. } => self.path(scope, path),
            UiBinding::Expression { expression, .. } => self.expression(scope, expression),
        }
    }
}
