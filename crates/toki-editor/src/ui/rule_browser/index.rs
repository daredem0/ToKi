//! Derived, read-only search data. Nothing in this cache is a project document.
use crate::{
    editor_services::rule_links::Links,
    rule_graph::RulePart,
    rule_graph_ui::{
        rule_graph_action_summary, rule_graph_condition_summary, rule_graph_trigger_summary,
        RuleGraphSummaryStyle::Compact,
    },
    ui::rule_validation::ActionChoices,
};
use std::collections::{BTreeMap, BTreeSet};
use toki_core::{
    rules::{Rule, RuleSet},
    Scene,
};

#[cfg(test)]
#[path = "index_tests.rs"]
mod tests;

#[derive(Default)]
pub(super) struct Index {
    rooms: BTreeMap<String, Room>,
    dependencies: Dependencies,
}

struct Room {
    revision: std::sync::OnceLock<String>,
    rules: RuleSet,
    rows: Vec<Row>,
}

#[derive(Default, PartialEq)]
struct Dependencies {
    destinations: BTreeMap<String, Vec<String>>,
    dialogs: Vec<String>,
    flags: Vec<String>,
}

impl From<ActionChoices<'_>> for Dependencies {
    fn from(choices: ActionChoices<'_>) -> Self {
        Self {
            destinations: choices
                .scenes
                .iter()
                .map(|s| (s.name.clone(), s.spawn_point_ids()))
                .collect(),
            dialogs: choices.dialogs.keys().cloned().collect(),
            flags: choices.flags.iter().map(|f| f.id.clone()).collect(),
        }
    }
}

impl Index {
    /// Compare borrowed rules before doing expensive expression and diagnostic work.
    /// This also catches unsaved edits from undo, import and other tools.
    pub fn refresh(&mut self, choices: ActionChoices<'_>) -> usize {
        let next = Dependencies::from(choices);
        if self.dependencies != next {
            self.dependencies = next;
            self.rooms.clear();
        }
        let mut changed = 0;
        for scene in choices.scenes {
            if self
                .rooms
                .get(&scene.name)
                .is_some_and(|room| room.rules == scene.rules)
            {
                continue;
            }
            self.rooms
                .insert(scene.name.clone(), Room::build(scene, choices));
            changed += 1;
        }
        changed
    }

    pub fn revision(&self, name: &str) -> Option<&str> {
        let room = self.rooms.get(name)?;
        Some(
            room.revision
                .get_or_init(|| toki_core::playtest::revision(&room.rules)),
        )
    }

    pub fn rows(&self, name: &str) -> &[Row] {
        self.rooms
            .get(name)
            .map_or(&[], |room| room.rows.as_slice())
    }
}

impl Room {
    fn build(scene: &Scene, choices: ActionChoices<'_>) -> Self {
        let rules = scene.rules.clone();
        let mut rows: Vec<_> = rules.rules.iter().map(Row::new).collect();
        for issue in choices.validate(&rules) {
            rows[issue.rule_index].warnings.insert(issue.message);
        }
        Self {
            rules,
            rows,
            revision: Default::default(),
        }
    }
}

pub(super) struct Row {
    pub id: String,
    lower_id: String,
    pub enabled: bool,
    pub steps: Vec<Step>,
    pub warnings: BTreeSet<String>,
}

pub(super) struct Step {
    pub part: RulePart,
    pub summary: String,
    search: String,
    pub links: Links,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Relation {
    Reads,
    Writes,
    ReadsAndWrites,
    SameTile,
}

impl Row {
    fn new(rule: &Rule) -> Self {
        let trigger = std::iter::once((
            RulePart::Trigger,
            rule_graph_trigger_summary(rule.trigger.clone(), Compact),
        ));
        let conditions = rule.conditions.iter().enumerate().map(|(i, c)| {
            (
                RulePart::Condition(i),
                rule_graph_condition_summary(c, Compact),
            )
        });
        let actions = rule
            .actions
            .iter()
            .enumerate()
            .map(|(i, a)| (RulePart::Action(i), rule_graph_action_summary(a, Compact)));
        let mut warnings = BTreeSet::new();
        let steps = trigger
            .chain(conditions)
            .chain(actions)
            .zip(Links::steps(rule))
            .map(|((part, summary), links)| {
                warnings.extend(links.warnings.iter().cloned());
                Step {
                    part,
                    search: summary.to_lowercase(),
                    summary,
                    links,
                }
            })
            .collect();
        Self {
            id: rule.id.clone(),
            lower_id: rule.id.to_lowercase(),
            enabled: rule.enabled,
            steps,
            warnings,
        }
    }

    pub fn relation(&self, id: u32, tile: Option<(u32, u32)>) -> Option<Relation> {
        let reads = self.steps.iter().any(|s| s.links.reads.contains(&id));
        let writes = self.steps.iter().any(|s| s.links.writes.contains(&id));
        match (reads, writes) {
            (true, true) => Some(Relation::ReadsAndWrites),
            (true, false) => Some(Relation::Reads),
            (false, true) => Some(Relation::Writes),
            _ if tile.is_some() && self.steps[0].links.tile == tile => Some(Relation::SameTile),
            _ => None,
        }
    }

    pub fn find(&self, filter: &Filter) -> Option<RulePart> {
        let mut part = RulePart::Trigger;
        for term in &filter.0 {
            let rule_match = match term.as_str() {
                "enabled" => Some(self.enabled),
                "disabled" => Some(!self.enabled),
                "issue" => Some(!self.warnings.is_empty()),
                _ => term
                    .strip_prefix("id:")
                    .map(|id| self.lower_id.contains(id)),
            };
            match rule_match {
                Some(true) => continue,
                Some(false) => return None,
                None if !term.contains(':')
                    && !term.starts_with('#')
                    && term != "dynamic"
                    && self.lower_id.contains(term) =>
                {
                    continue
                }
                None => {}
            }
            let step = self.steps.iter().find(|step| step.matches(term))?;
            if part == RulePart::Trigger {
                part = step.part;
            }
        }
        Some(part)
    }
}

#[derive(Default)]
pub(super) struct Filter(Vec<String>);
impl Filter {
    pub fn new(text: &str) -> Self {
        Self(text.split_whitespace().map(str::to_lowercase).collect())
    }
}

impl Step {
    fn matches(&self, term: &str) -> bool {
        let refs = &self.links;
        if let Some(id) = term.strip_prefix('#') {
            return id.parse().is_ok_and(|id| refs.mentions(id));
        }
        let (key, value) = term.split_once(':').unwrap_or(("", term));
        let has =
            |names: &BTreeSet<String>| names.iter().any(|name| name.eq_ignore_ascii_case(value));
        match key {
            "trigger" => self.part == RulePart::Trigger && self.search.contains(value),
            "action" => matches!(self.part, RulePart::Action(_)) && self.search.contains(value),
            "if" => matches!(self.part, RulePart::Condition(_)) && self.search.contains(value),
            "tile" => refs.tile.is_some_and(|(x, y)| value == format!("{x},{y}")),
            "to" => refs
                .exits
                .iter()
                .any(|(room, _)| room.eq_ignore_ascii_case(value)),
            "read" => has(&refs.flags),
            "write" => has(&refs.flag_writes),
            "flag" => has(&refs.flags) || has(&refs.flag_writes),
            "" if value == "dynamic" => refs.dynamic,
            _ => self.search.contains(term),
        }
    }
}

impl Relation {
    pub fn label(self) -> &'static str {
        match self {
            Self::Reads => "Reads",
            Self::Writes => "Writes",
            Self::ReadsAndWrites => "Reads & writes",
            Self::SameTile => "Same tile only",
        }
    }
}
