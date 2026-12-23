//! Rule command collection.
//!
//! Contains functions for collecting rule commands based on different triggers.

use tracing::{debug, info};

use crate::entity::EntityId;
use crate::rules::{RuleAction, RuleTarget, RuleTrigger, TriggerContext};

use super::events::{
    CollisionEvent, DamageEvent, DeathEvent, DialogCompletionEvent, InteractionEvent,
};
#[cfg(test)]
use super::GameState;
use super::{RuleCommand, RuleEngine, RuleEvaluationService};

impl RuleEngine<'_> {
    pub(in crate::game::rules) fn rule_is_collectible(&self, rule: &crate::rules::Rule) -> bool {
        rule.enabled
            && !(rule.once
                && self
                    .rule_runtime
                    .fired_once_rules
                    .contains(rule.id.as_str()))
    }

    pub(in crate::game::rules) fn sort_rule_indices(&self, indices: &mut [usize]) {
        indices.sort_by(|&a, &b| {
            let rule_a = &self.rules.rules[a];
            let rule_b = &self.rules.rules[b];
            rule_b
                .priority
                .cmp(&rule_a.priority)
                .then_with(|| rule_a.id.cmp(&rule_b.id))
        });
    }

    pub(in crate::game::rules) fn execute_sorted_rule_indices<LogRule, LogAction>(
        &mut self,
        sorted_indices: &[usize],
        context: &TriggerContext,
        command_buffer: &mut Vec<RuleCommand>,
        mut log_rule: LogRule,
        mut log_action: LogAction,
    ) where
        LogRule: FnMut(&crate::rules::Rule, bool),
        LogAction: FnMut(&str, &RuleAction),
    {
        let mut fired_once_ids = Vec::new();

        for &idx in sorted_indices {
            // Extract owned data in a block to release the borrow on self.rules
            // before calling self.buffer_rule_action below.
            let Some((actions, rule_id, rule_once, log_enabled)) = ({
                let rule = &self.rules.rules[idx];
                if rule.log_enabled {
                    info!(rule_id = %rule.id, trigger = ?rule.trigger, "Rule trigger passed");
                }
                let mut observer = self.rule_runtime.trace.take();
                let observed = observer.as_mut().and_then(|t| t.evaluation(rule, context));
                let conditions_result = self.check_conditions(
                    &rule.id,
                    rule.log_enabled,
                    &rule.conditions,
                    context,
                    observed,
                );
                self.rule_runtime.trace = observer;
                log_rule(rule, conditions_result);
                if !conditions_result {
                    None
                } else {
                    Some((
                        rule.actions.clone(),
                        rule.id.clone(),
                        rule.once,
                        rule.log_enabled,
                    ))
                }
            }) else {
                continue;
            };

            for action in &actions {
                log_action(&rule_id, action);
                let previous = command_buffer.len();
                let mut reads = self.rule_runtime.trace.as_ref().map(|_| Vec::new());
                self.buffer_rule_action(
                    &rule_id,
                    log_enabled,
                    action,
                    context,
                    command_buffer,
                    reads.as_mut(),
                );
                if let (Some(trace), Some(reads)) = (&mut self.rule_runtime.trace, reads) {
                    trace.buffered(command_buffer.get(previous), self.entity_manager, reads);
                }
            }

            if rule_once {
                fired_once_ids.push(rule_id);
            }
        }

        self.rule_runtime.fired_once_rules.extend(fired_once_ids);
    }

    fn collect_rules_for_event<MatchRule, LogRule, LogAction>(
        &mut self,
        context: TriggerContext,
        command_buffer: &mut Vec<RuleCommand>,
        mut matches_rule: MatchRule,
        log_rule: LogRule,
        log_action: LogAction,
    ) where
        MatchRule: FnMut(&Self, &crate::rules::Rule, &TriggerContext) -> bool,
        LogRule: FnMut(&crate::rules::Rule, bool),
        LogAction: FnMut(&str, &RuleAction),
    {
        let mut sorted_indices = self
            .rules
            .rules
            .iter()
            .enumerate()
            .filter(|(_, rule)| {
                self.rule_is_collectible(rule) && matches_rule(self, rule, &context)
            })
            .map(|(idx, _)| idx)
            .collect::<Vec<_>>();
        self.sort_rule_indices(&mut sorted_indices);
        self.execute_sorted_rule_indices(
            &sorted_indices,
            &context,
            command_buffer,
            log_rule,
            log_action,
        );
    }

    /// Collects rule commands for a trigger without context.
    pub(in crate::game) fn collect_rule_commands_for_trigger(
        &mut self,
        trigger: RuleTrigger,
        command_buffer: &mut Vec<RuleCommand>,
    ) {
        self.collect_rule_commands_for_trigger_with_context(
            trigger,
            TriggerContext::empty(),
            command_buffer,
        );
    }

    /// Collects rule commands for a trigger with entity context.
    pub(in crate::game) fn collect_rule_commands_for_trigger_with_context(
        &mut self,
        trigger: RuleTrigger,
        context: TriggerContext,
        command_buffer: &mut Vec<RuleCommand>,
    ) {
        self.collect_rules_for_event(
            context,
            command_buffer,
            |_, rule, _| rule.trigger == trigger,
            |rule, conditions_result| {
                debug!(
                    rule_id = %rule.id,
                    trigger = ?trigger,
                    conditions_passed = conditions_result,
                    "Rule evaluated"
                );
            },
            |rule_id, action| {
                debug!(rule_id = %rule_id, action = ?action, "Executing action");
            },
        );
    }

    /// Collects rule commands for OnInteract triggers.
    pub(in crate::game) fn collect_rule_commands_for_interaction(
        &mut self,
        event: &InteractionEvent,
        command_buffer: &mut Vec<RuleCommand>,
    ) {
        let context = TriggerContext::with_pair(event.interactor, event.interactable);

        self.collect_rules_for_event(
            context,
            command_buffer,
            |state, rule, context| {
                if !matches!(rule.trigger, RuleTrigger::OnInteract { .. }) {
                    return false;
                }
                let mode = rule.trigger.interaction_mode().unwrap_or_default();
                event.spatial.accepts(mode)
                    && state.entity_filter_matches(
                        rule.trigger.interact_entity_filter(),
                        event.interactable,
                        context,
                    )
            },
            |rule, conditions_result| {
                debug!(
                    rule_id = %rule.id,
                    trigger = ?rule.trigger,
                    interactor = ?event.interactor,
                    interactable = ?event.interactable,
                    spatial = ?event.spatial,
                    conditions_passed = conditions_result,
                    "Interaction rule evaluated"
                );
            },
            |rule_id, action| {
                debug!(rule_id = %rule_id, action = ?action, "Executing action");
            },
        );
    }

    pub(in crate::game) fn collect_rule_commands_for_dialog_completion(
        &mut self,
        event: &DialogCompletionEvent,
        command_buffer: &mut Vec<RuleCommand>,
    ) {
        self.collect_rule_commands_for_trigger(
            RuleTrigger::OnDialogComplete {
                dialog_id: event.dialog_id.clone(),
                outcome_id: event.outcome_id.clone(),
            },
            command_buffer,
        );
    }

    /// Collects rule commands for OnCollision triggers.
    pub(in crate::game) fn collect_rule_commands_for_collision(
        &mut self,
        event: &CollisionEvent,
        command_buffer: &mut Vec<RuleCommand>,
    ) {
        let context = if let Some(entity_b) = event.entity_b {
            TriggerContext::with_pair(event.entity_a, entity_b)
        } else {
            TriggerContext::with_self_only(event.entity_a)
        };

        self.collect_rules_for_event(
            context,
            command_buffer,
            |state, rule, context| {
                matches!(rule.trigger, RuleTrigger::OnCollision { .. })
                    && state.entity_filter_matches(
                        rule.trigger.collision_entity_filter(),
                        event.entity_a,
                        context,
                    )
            },
            |rule, conditions_result| {
                if event.entity_b.is_some() {
                    debug!(
                        rule_id = %rule.id,
                        trigger = ?rule.trigger,
                        entity_a = ?event.entity_a,
                        entity_b = ?event.entity_b,
                        conditions_passed = conditions_result,
                        "Collision rule evaluated"
                    );
                } else {
                    tracing::trace!(
                        rule_id = %rule.id,
                        trigger = ?rule.trigger,
                        entity_a = ?event.entity_a,
                        conditions_passed = conditions_result,
                        "Wall collision rule evaluated"
                    );
                }
            },
            |rule_id, action| {
                if event.entity_b.is_some() {
                    debug!(rule_id = %rule_id, action = ?action, "Executing action");
                } else {
                    tracing::trace!(rule_id = %rule_id, action = ?action, "Executing wall collision action");
                }
            },
        );
    }

    /// Collects rule commands for OnDamaged triggers.
    pub(in crate::game) fn collect_rule_commands_for_damage(
        &mut self,
        event: &DamageEvent,
        command_buffer: &mut Vec<RuleCommand>,
    ) {
        let context = if let Some(attacker) = event.attacker {
            TriggerContext::with_pair(event.victim, attacker)
        } else {
            TriggerContext::with_self_only(event.victim)
        };

        self.collect_rules_for_event(
            context,
            command_buffer,
            |state, rule, context| {
                matches!(rule.trigger, RuleTrigger::OnDamaged { .. })
                    && state.entity_filter_matches(
                        rule.trigger.damaged_entity_filter(),
                        event.victim,
                        context,
                    )
            },
            |rule, conditions_result| {
                debug!(
                    rule_id = %rule.id,
                    trigger = ?rule.trigger,
                    victim = ?event.victim,
                    attacker = ?event.attacker,
                    conditions_passed = conditions_result,
                    "Damage rule evaluated"
                );
            },
            |rule_id, action| {
                debug!(rule_id = %rule_id, action = ?action, "Executing action");
            },
        );
    }

    /// Checks if an entity filter matches a target entity.
    fn entity_filter_matches(
        &self,
        filter: Option<RuleTarget>,
        event_entity: EntityId,
        context: &TriggerContext,
    ) -> bool {
        match filter {
            None => true,
            Some(target) => self
                .resolve_rule_target(target, context)
                .is_some_and(|id| id == event_entity),
        }
    }

    /// Collects rule commands for OnDeath triggers.
    pub(in crate::game) fn collect_rule_commands_for_death(
        &mut self,
        event: &DeathEvent,
        command_buffer: &mut Vec<RuleCommand>,
    ) {
        let context = if let Some(attacker) = event.attacker {
            TriggerContext::with_pair(event.victim, attacker)
        } else {
            TriggerContext::with_self_only(event.victim)
        };

        self.collect_rules_for_event(
            context,
            command_buffer,
            |state, rule, context| {
                matches!(rule.trigger, RuleTrigger::OnDeath { .. })
                    && state.entity_filter_matches(
                        rule.trigger.death_entity_filter(),
                        event.victim,
                        context,
                    )
            },
            |rule, conditions_result| {
                tracing::info!(
                    rule_id = %rule.id,
                    trigger = ?rule.trigger,
                    victim = ?event.victim,
                    attacker = ?event.attacker,
                    conditions_passed = conditions_result,
                    "Death rule evaluated"
                );
            },
            |rule_id, action| {
                tracing::info!(rule_id = %rule_id, action = ?action, "Executing death action");
            },
        );
    }

    pub(in crate::game) fn collect_rule_commands_for_key_triggers(
        &mut self,
        command_buffer: &mut Vec<RuleCommand>,
    ) {
        for &input_key in self.held_keys {
            let trigger = RuleTrigger::OnKey {
                key: crate::game::GameState::to_rule_key(input_key),
            };
            self.collect_rule_commands_for_trigger(trigger, command_buffer);
        }
    }
}

impl RuleEvaluationService<'_> {
    pub(in crate::game) fn collect_rule_commands_for_trigger(
        &mut self,
        trigger: RuleTrigger,
        command_buffer: &mut Vec<RuleCommand>,
    ) {
        self.with_rule_engine(|engine| {
            engine.collect_rule_commands_for_trigger(trigger, command_buffer);
        });
    }

    pub(in crate::game) fn collect_rule_commands_for_interaction(
        &mut self,
        event: &InteractionEvent,
        command_buffer: &mut Vec<RuleCommand>,
    ) {
        self.with_rule_engine(|engine| {
            engine.collect_rule_commands_for_interaction(event, command_buffer);
        });
    }

    pub(in crate::game) fn collect_rule_commands_for_dialog_completion(
        &mut self,
        event: &DialogCompletionEvent,
        command_buffer: &mut Vec<RuleCommand>,
    ) {
        self.with_rule_engine(|engine| {
            engine.collect_rule_commands_for_dialog_completion(event, command_buffer);
        });
    }

    pub(in crate::game) fn collect_rule_commands_for_collision(
        &mut self,
        event: &CollisionEvent,
        command_buffer: &mut Vec<RuleCommand>,
    ) {
        self.with_rule_engine(|engine| {
            engine.collect_rule_commands_for_collision(event, command_buffer);
        });
    }

    pub(in crate::game) fn collect_rule_commands_for_damage(
        &mut self,
        event: &DamageEvent,
        command_buffer: &mut Vec<RuleCommand>,
    ) {
        self.with_rule_engine(|engine| {
            engine.collect_rule_commands_for_damage(event, command_buffer);
        });
    }

    pub(in crate::game) fn collect_rule_commands_for_death(
        &mut self,
        event: &DeathEvent,
        command_buffer: &mut Vec<RuleCommand>,
    ) {
        self.with_rule_engine(|engine| {
            engine.collect_rule_commands_for_death(event, command_buffer);
        });
    }

    pub(in crate::game) fn collect_rule_commands_for_key_triggers(
        &mut self,
        command_buffer: &mut Vec<RuleCommand>,
    ) {
        self.with_rule_engine(|engine| {
            engine.collect_rule_commands_for_key_triggers(command_buffer);
        });
    }
}

#[cfg(test)]
#[allow(dead_code)]
impl GameState {
    pub(in crate::game) fn collect_rule_commands_for_trigger(
        &mut self,
        trigger: RuleTrigger,
        command_buffer: &mut Vec<RuleCommand>,
    ) {
        self.rule_evaluation_service()
            .collect_rule_commands_for_trigger(trigger, command_buffer);
    }

    pub(in crate::game) fn collect_rule_commands_for_interaction(
        &mut self,
        event: &InteractionEvent,
        command_buffer: &mut Vec<RuleCommand>,
    ) {
        self.rule_evaluation_service()
            .collect_rule_commands_for_interaction(event, command_buffer);
    }

    pub(in crate::game) fn collect_rule_commands_for_dialog_completion(
        &mut self,
        event: &DialogCompletionEvent,
        command_buffer: &mut Vec<RuleCommand>,
    ) {
        self.rule_evaluation_service()
            .collect_rule_commands_for_dialog_completion(event, command_buffer);
    }

    pub(in crate::game) fn collect_rule_commands_for_collision(
        &mut self,
        event: &CollisionEvent,
        command_buffer: &mut Vec<RuleCommand>,
    ) {
        self.rule_evaluation_service()
            .collect_rule_commands_for_collision(event, command_buffer);
    }

    pub(in crate::game) fn collect_rule_commands_for_damage(
        &mut self,
        event: &DamageEvent,
        command_buffer: &mut Vec<RuleCommand>,
    ) {
        self.rule_evaluation_service()
            .collect_rule_commands_for_damage(event, command_buffer);
    }

    pub(in crate::game) fn collect_rule_commands_for_death(
        &mut self,
        event: &DeathEvent,
        command_buffer: &mut Vec<RuleCommand>,
    ) {
        self.rule_evaluation_service()
            .collect_rule_commands_for_death(event, command_buffer);
    }

    pub(in crate::game) fn collect_rule_commands_for_key_triggers(
        &mut self,
        command_buffer: &mut Vec<RuleCommand>,
    ) {
        self.rule_evaluation_service()
            .collect_rule_commands_for_key_triggers(command_buffer);
    }
}

#[cfg(test)]
mod tests {
    use super::super::engine::{RuleEngine, RuleEngineContext};
    use super::RuleCommand;
    use crate::entity::EntityManager;
    use crate::flags::GameFlags;
    use crate::game::RuleRuntimeState;
    use crate::rules::{Rule, RuleAction, RuleSet, RuleTrigger};

    fn make_rule(id: &str, priority: i32, once: bool, enabled: bool) -> Rule {
        Rule {
            id: id.to_string(),
            enabled,
            priority,
            once,
            log_enabled: false,
            trigger: RuleTrigger::OnStart,
            conditions: vec![],
            actions: vec![RuleAction::StartDialog {
                dialog_id: id.into(),
            }],
        }
    }

    fn make_engine_with_rules<'a>(
        rules: &'a RuleSet,
        manager: &'a EntityManager,
        flags: &'a GameFlags,
        runtime: &'a mut RuleRuntimeState,
    ) -> RuleEngine<'a> {
        RuleEngine::new(
            RuleEngineContext {
                entity_manager: manager,
                player_id: None,
                held_keys: &[],
                game_flags: flags,
                rules,
            },
            runtime,
        )
    }

    // --- rule_is_collectible ---

    #[test]
    fn rule_is_collectible_false_for_disabled_rule() {
        let rules = RuleSet::default();
        let manager = EntityManager::new();
        let flags = GameFlags::default();
        let mut runtime = RuleRuntimeState::default();
        let engine = make_engine_with_rules(&rules, &manager, &flags, &mut runtime);
        let rule = make_rule("r", 0, false, false); // enabled = false
        assert!(!engine.rule_is_collectible(&rule));
    }

    #[test]
    fn rule_is_collectible_true_for_enabled_rule_not_yet_fired() {
        let rules = RuleSet::default();
        let manager = EntityManager::new();
        let flags = GameFlags::default();
        let mut runtime = RuleRuntimeState::default();
        let engine = make_engine_with_rules(&rules, &manager, &flags, &mut runtime);
        let rule = make_rule("r", 0, true, true);
        assert!(engine.rule_is_collectible(&rule));
    }

    #[test]
    fn rule_is_collectible_false_for_once_rule_already_fired() {
        let rules = RuleSet::default();
        let manager = EntityManager::new();
        let flags = GameFlags::default();
        let mut runtime = RuleRuntimeState::default();
        runtime.fired_once_rules.insert("r".to_string());
        let engine = make_engine_with_rules(&rules, &manager, &flags, &mut runtime);
        let rule = make_rule("r", 0, true, true);
        assert!(!engine.rule_is_collectible(&rule));
    }

    // --- sort_rule_indices ---

    #[test]
    fn sort_rule_indices_higher_priority_first() {
        let rules = RuleSet {
            rules: vec![
                make_rule("low", 1, false, true),
                make_rule("high", 10, false, true),
            ],
        };
        let manager = EntityManager::new();
        let flags = GameFlags::default();
        let mut runtime = RuleRuntimeState::default();
        let engine = make_engine_with_rules(&rules, &manager, &flags, &mut runtime);
        let mut indices = vec![0, 1]; // [low, high]
        engine.sort_rule_indices(&mut indices);
        assert_eq!(indices, vec![1, 0]); // high comes first
    }

    #[test]
    fn sort_rule_indices_ties_broken_by_id_ascending() {
        let rules = RuleSet {
            rules: vec![
                make_rule("b", 5, false, true),
                make_rule("a", 5, false, true),
            ],
        };
        let manager = EntityManager::new();
        let flags = GameFlags::default();
        let mut runtime = RuleRuntimeState::default();
        let engine = make_engine_with_rules(&rules, &manager, &flags, &mut runtime);
        let mut indices = vec![0, 1]; // [b, a]
        engine.sort_rule_indices(&mut indices);
        assert_eq!(indices, vec![1, 0]); // "a" before "b"
    }

    // --- once-fired tracking ---

    #[test]
    fn once_rule_fires_only_on_first_collect() {
        let rules = RuleSet {
            rules: vec![make_rule("once_rule", 0, true, true)],
        };
        let manager = EntityManager::new();
        let flags = GameFlags::default();
        let mut runtime = RuleRuntimeState::default();

        // First collection: commands generated.
        {
            let mut engine = make_engine_with_rules(&rules, &manager, &flags, &mut runtime);
            let mut commands: Vec<RuleCommand> = Vec::new();
            engine.collect_rule_commands_for_trigger(RuleTrigger::OnStart, &mut commands);
            assert_eq!(commands.len(), 1);
        }

        // Second collection: once rule already fired, no commands.
        {
            let mut engine = make_engine_with_rules(&rules, &manager, &flags, &mut runtime);
            let mut commands: Vec<RuleCommand> = Vec::new();
            engine.collect_rule_commands_for_trigger(RuleTrigger::OnStart, &mut commands);
            assert!(commands.is_empty());
        }
    }

    #[test]
    fn non_once_rule_fires_on_every_collect() {
        let rules = RuleSet {
            rules: vec![make_rule("repeat_rule", 0, false, true)],
        };
        let manager = EntityManager::new();
        let flags = GameFlags::default();
        let mut runtime = RuleRuntimeState::default();

        for _ in 0..3 {
            let mut engine = make_engine_with_rules(&rules, &manager, &flags, &mut runtime);
            let mut commands: Vec<RuleCommand> = Vec::new();
            engine.collect_rule_commands_for_trigger(RuleTrigger::OnStart, &mut commands);
            assert_eq!(commands.len(), 1);
        }
    }
}
