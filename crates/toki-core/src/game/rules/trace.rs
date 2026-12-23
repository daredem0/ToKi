//! An opt-in observer of the simulation. None of these records are part of a game save.
use super::{
    EntityCommand, GameState, InventoryCommand, ProgressCommand, RuleCommand, RuleEngine,
    RuleSystem,
};
use crate::{
    entity::{EntityId, EntityManager},
    flags::GameFlags,
    rules::{Rule, RuleCondition, RuleSet, TriggerContext},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet, VecDeque};

/// Stable names shared by actual command writes and state comparisons.
pub(crate) fn entity_key(
    entity: &crate::entity::Entity,
    player: Option<crate::entity::EntityId>,
) -> String {
    if Some(entity.id) == player {
        "player".to_owned()
    } else {
        format!("{} #{}", entity.category, entity.id)
    }
}

/// Identify the compiled rules behind a tick independently of the editor layout.
pub fn revision(rules: &RuleSet) -> String {
    blake3::hash(&serde_json::to_vec(rules).expect("serializable rule set"))
        .to_hex()
        .to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tick {
    pub number: u64,
    pub scene: String,
    pub revision: String,
    pub entry: crate::rules::EntryReason,
    pub rules: Vec<Evaluation>,
    pub stats: Vec<StatChange>,
    /// Independent of condition reads. A skipped check has no reads, but a
    /// creator can still see the state of a linked object at tick start.
    #[serde(default)]
    pub activity: BTreeMap<EntityId, bool>,
    pub spent: Vec<String>,
    pub truncated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatChange {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    pub source: Option<EntityId>,
    pub target: EntityId,
    pub stat: String,
    pub before: Option<i32>,
    pub after: i32,
    pub center: [i32; 2],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Evaluation {
    pub id: String,
    pub reactive: bool,
    pub subject: Option<EntityId>,
    pub other: Option<EntityId>,
    pub conditions: Vec<Check>,
    pub actions: Vec<Effect>,
}

impl Evaluation {
    pub fn fired(&self) -> bool {
        self.conditions.iter().all(|c| c.passed == Some(true))
    }
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Check {
    /// None means an earlier condition already failed.
    pub passed: Option<bool>,
    pub reads: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Effect {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reads: Vec<String>,
    pub order: Option<usize>,
    pub command: String,
    pub result: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub write: Option<String>,
}

impl Tick {
    /// Only point to an observed write. No inference from command text.
    pub fn writer(&self, key: &str) -> Option<(&str, usize)> {
        self.rules.iter().rev().find_map(|rule| {
            rule.actions
                .iter()
                .rposition(|a| a.write.as_deref() == Some(key))
                .map(|index| (rule.id.as_str(), index))
        })
    }
}

impl RuleSystem {
    pub fn start_trace(state: &mut GameState, capacity: usize) {
        // Old requests may still be waiting for the next stat pass. Their
        // indices belong to a different history, even if the tick numbers match.
        for change in &mut state.runtime.effects.pending_stat_changes {
            change.origin = None;
        }
        state.runtime.rules.trace = Some(Box::new(Recorder {
            capacity: capacity.clamp(1, 120),
            ..Default::default()
        }));
    }
    pub fn trace(state: &GameState) -> Option<&VecDeque<Tick>> {
        state.runtime.rules.trace.as_ref().map(|t| &t.history)
    }
    pub fn stop_trace(state: &mut GameState) {
        state.runtime.rules.trace = None;
    }
}

#[derive(Debug, Default)]
pub(in crate::game) struct Recorder {
    history: VecDeque<Tick>,
    pub(super) revision: Option<String>,
    capacity: usize,
    // Apply commands in their original batch order, even when one rule emits several.
    pending: Vec<(usize, usize)>,
    reactive: bool,
    command_count: usize,
}

/// Correlate a deferred stat request with the command that actually queued it.
/// Reactions can resolve on a later tick and several hits can use the same target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::game) struct Origin {
    tick: u64,
    evaluation: usize,
    action: usize,
}

impl Recorder {
    pub(super) fn origin(&self, index: usize) -> Option<Origin> {
        let &(evaluation, action) = self.pending.get(index)?;
        Some(Origin {
            tick: self.history.back()?.number,
            evaluation,
            action,
        })
    }

    fn effect(&mut self, origin: Origin) -> Option<(&str, &mut Effect)> {
        let tick = self
            .history
            .iter_mut()
            .rev()
            .find(|t| t.number == origin.tick)?;
        let rule = tick.rules.get_mut(origin.evaluation)?;
        Some((&rule.id, rule.actions.get_mut(origin.action)?))
    }

    pub(in crate::game) fn skipped(&mut self, origin: Option<Origin>) {
        if let Some((_, effect)) = origin.and_then(|o| self.effect(o)) {
            effect.result = "Skipped · target or health stat unavailable".into();
        }
    }

    pub(in crate::game) fn stat(
        &mut self,
        origin: Option<Origin>,
        mut change: StatChange,
        key: String,
    ) {
        if let Some(origin) = origin {
            let at = self.history.back().map(|t| t.number).unwrap_or_default();
            if let Some((id, effect)) = self.effect(origin) {
                change.rule = Some(format!(
                    "{id} · action {} · tick {}",
                    origin.action + 1,
                    origin.tick
                ));
                effect.result = format!(
                    "{} {} to {} on tick {at}",
                    change.stat,
                    change.before.unwrap_or_default(),
                    change.after
                );
                if change.before != Some(change.after) {
                    effect.write = Some(key);
                }
            }
        }
        if let Some(tick) = self.history.back_mut() {
            if tick.stats.len() < 1024 {
                tick.stats.push(change);
            } else {
                tick.truncated = true;
            }
        }
    }

    pub(super) fn begin(
        &mut self,
        scene: String,
        rules: &RuleSet,
        fired: &HashSet<String>,
        entities: &EntityManager,
        entry: crate::rules::EntryReason,
    ) {
        let number = self.history.back().map_or(1, |tick| tick.number + 1);
        if self.history.len() >= self.capacity {
            self.history.pop_front();
        }
        self.history.push_back(Tick {
            number,
            scene,
            entry,
            revision: self.revision.get_or_insert_with(|| revision(rules)).clone(),
            rules: Vec::new(),
            stats: Vec::new(),
            activity: entities
                .entity_ids_iter()
                .take(1024)
                .filter_map(|id| entities.get_entity(id).map(|e| (id, e.active)))
                .collect(),
            spent: rules
                .rules
                .iter()
                .filter(|r| r.once && fired.contains(&r.id))
                .map(|r| r.id.clone())
                .collect(),
            truncated: false,
        });
        self.reactive = false;
        self.pending.clear();
        self.command_count = 0;
    }
    pub(super) fn reactions(&mut self) {
        self.reactive = true;
        self.pending.clear();
    }

    pub(super) fn evaluation(
        &mut self,
        rule: &Rule,
        ctx: &TriggerContext,
    ) -> Option<&mut Evaluation> {
        let tick = self.history.back_mut()?;
        if tick.rules.len() >= 1024 {
            tick.truncated = true;
            return None;
        }
        tick.rules.push(Evaluation {
            id: rule.id.clone(),
            reactive: self.reactive,
            subject: ctx.trigger_self,
            other: ctx.trigger_other,
            conditions: vec![Check::default(); rule.conditions.len()],
            actions: Vec::new(),
        });
        tick.rules.last_mut()
    }

    pub(super) fn buffered(
        &mut self,
        command: Option<&RuleCommand>,
        entities: &EntityManager,
        reads: Vec<String>,
    ) {
        let Some(tick) = self.history.back_mut().filter(|tick| !tick.truncated) else {
            return;
        };
        let Some(index) = tick.rules.len().checked_sub(1) else {
            return;
        };
        let actions = &mut tick.rules[index].actions;
        let effect = if let Some(cmd) = command {
            self.pending.push((index, actions.len()));
            self.command_count += 1;
            Effect {
                reads,
                order: Some(self.command_count),
                command: format!("{cmd:?}"),
                write: written_key(cmd, entities),
                result: "Queued".into(),
            }
        } else {
            Effect {
                reads,
                order: None,
                command: String::new(),
                write: None,
                result: "Skipped • unresolved target or invalid argument".into(),
            }
        };
        actions.push(effect);
    }

    pub(super) fn applied(&mut self, index: usize, detail: String, changed: bool) {
        if let Some(&(rule, action)) = self.pending.get(index) {
            if let Some(tick) = self.history.back_mut() {
                let effect = &mut tick.rules[rule].actions[action];
                effect.result = detail;
                if !changed {
                    effect.write = None;
                }
            }
        }
    }
}

impl RuleEngine<'_> {
    /// Read only the value behind a simple condition. Expression inputs are
    /// captured by the evaluator itself, so random calls are never repeated.
    pub(super) fn describe_check(
        &self,
        condition: &RuleCondition,
        ctx: &TriggerContext,
        reads: &mut Vec<String>,
    ) {
        use RuleCondition::*;
        match condition {
            FlagEquals { flag, .. } | FlagSet { flag } | FlagGreaterThan { flag, .. } => {
                let value = self
                    .game_flags
                    .get(flag)
                    .map_or_else(|| "unset".into(), |v| format!("{v:?}"));
                reads.push(format!("flags.{flag} = {value}"));
            }
            KeyHeld { .. } => reads.push(format!("Held {:?}", self.held_keys)),
            TargetExists { target }
            | EntityActive { target, .. }
            | HealthAbove { target, .. }
            | HealthBelow { target, .. }
            | EntityIsKind { target, .. }
            | EntityHasTag { target, .. }
            | HasInventoryItem { target, .. } => {
                let Some(e) = self.resolve_entity(*target, ctx) else {
                    reads.push(format!("{target:?} unresolved"));
                    return;
                };
                let value = match condition {
                    TargetExists { .. } => "present".into(),
                    EntityActive { .. } => format!("active = {}", e.active),
                    HealthAbove { .. } | HealthBelow { .. } => format!(
                        "health = {:?}",
                        self.entity_manager
                            .combat(e.id)
                            .and_then(|c| c.current_stat("health"))
                    ),
                    EntityIsKind { .. } => format!("{:?}", e.entity_kind),
                    EntityHasTag { .. } => format!("{:?}", e.tags),
                    HasInventoryItem { item_id, .. } => format!(
                        "{item_id} = {:?}",
                        self.entity_manager
                            .storage()
                            .components()
                            .inventory(e.id)
                            .map(|i| i.item_count(item_id))
                    ),
                    _ => unreachable!(),
                };
                reads.push(format!("{} #{} • {value}", e.category, e.id));
            }
            TriggerOtherIsPlayer | TriggerOtherIsKind { .. } | TriggerOtherHasTag { .. } => {
                let other = ctx
                    .trigger_other
                    .and_then(|id| self.entity_manager.get_entity(id));
                reads.push(other.map_or_else(
                    || "Other unresolved".to_string(),
                    |e| format!("#{} {:?} {:?}", e.id, e.entity_kind, e.tags),
                ));
            }
            EntryReason { .. } => reads.push(format!("Entry · {:?}", self.rule_runtime.entry)),
            Always | Expression { .. } | WithinRange { .. } | InteractionFocus { .. } => {}
        }
    }
}

mod observation;
use observation::written_key;
pub(super) use observation::Observation;
