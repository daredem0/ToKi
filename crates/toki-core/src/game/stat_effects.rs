use crate::assets::tilemap::TileMap;
use crate::entity::{EntityId, EntityManager, HEALTH_STAT_ID};

use super::rules::{DamageEvent, DeathEvent, RuleRuntimeState};
use super::GameState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct StatChangeRequest {
    pub(super) impact: Option<crate::audio::CueId>,
    pub(super) target_entity_id: EntityId,
    pub(super) stat_id: String,
    pub(super) delta: i32,
    pub(super) source_entity_id: Option<EntityId>,
    pub(super) origin: Option<super::trace::Origin>,
}

pub(super) struct StatEffectService<'a> {
    entity_manager: &'a mut EntityManager,
    rule_runtime: &'a mut RuleRuntimeState,
    effects: &'a mut super::EffectRuntimeState,
}

impl<'a> StatEffectService<'a> {
    pub(super) fn new(
        entity_manager: &'a mut EntityManager,
        rule_runtime: &'a mut RuleRuntimeState,
        effects: &'a mut super::EffectRuntimeState,
    ) -> Self {
        Self {
            entity_manager,
            rule_runtime,
            effects,
        }
    }

    pub(super) fn queue_damage(
        &mut self,
        entity_id: EntityId,
        amount: i32,
        source_entity_id: Option<EntityId>,
    ) {
        self.queue_hit(entity_id, amount, source_entity_id, None);
    }

    pub(super) fn queue_hit(
        &mut self,
        entity_id: EntityId,
        amount: i32,
        source_entity_id: Option<EntityId>,
        impact: Option<crate::audio::CueId>,
    ) {
        self.effects.pending_stat_changes.push(StatChangeRequest {
            target_entity_id: entity_id,
            stat_id: HEALTH_STAT_ID.to_string(),
            delta: -amount,
            impact,
            origin: None,
            source_entity_id,
        });
    }

    pub(super) fn queue_capped_heal(&mut self, entity_id: EntityId, amount: i32) {
        let Some(combat) = self.entity_manager.combat(entity_id) else {
            return;
        };
        let current = combat.current_stat(HEALTH_STAT_ID).unwrap_or(0);
        let max = combat.base_stat(HEALTH_STAT_ID).unwrap_or(0);
        let capped_heal = amount.min(max - current);
        if capped_heal > 0 {
            self.effects.pending_stat_changes.push(StatChangeRequest {
                target_entity_id: entity_id,
                stat_id: HEALTH_STAT_ID.to_string(),
                delta: capped_heal,
                impact: None,
                origin: None,
                source_entity_id: None,
            });
        }
    }

    pub(super) fn add_inventory_item(&mut self, entity_id: EntityId, item_id: &str, count: u32) {
        if self.entity_manager.get_entity_mut(entity_id).is_some() {
            self.entity_manager
                .storage_mut()
                .components_mut()
                .ensure_inventory(entity_id)
                .add_item(item_id, count);
        }
    }

    pub(super) fn remove_inventory_item(&mut self, entity_id: EntityId, item_id: &str, count: u32) {
        let Some(_) = self.entity_manager.get_entity_mut(entity_id) else {
            return;
        };
        let available = self
            .entity_manager
            .storage()
            .components()
            .inventory(entity_id)
            .map(|inventory| inventory.item_count(item_id))
            .unwrap_or(0);
        let to_remove = count.min(available);
        if to_remove == 0 {
            return;
        }

        let new_count = available.saturating_sub(to_remove);
        if new_count == 0 {
            if let Some(inventory) = self
                .entity_manager
                .storage_mut()
                .components_mut()
                .inventory_mut(entity_id)
            {
                inventory.items.remove(item_id);
            }
        } else if let Some(entry) = self
            .entity_manager
            .storage_mut()
            .components_mut()
            .inventory_mut(entity_id)
            .and_then(|inventory| inventory.items.get_mut(item_id))
        {
            *entry = new_count;
        }
    }

    pub(super) fn set_entity_active(&mut self, entity_id: EntityId, active: bool) {
        self.entity_manager.set_entity_active(entity_id, active);
    }

    pub(super) fn teleport_entity_to_tile(
        &mut self,
        entity_id: EntityId,
        tile_x: u32,
        tile_y: u32,
        tilemap: &TileMap,
    ) {
        if let Some(entity) = self.entity_manager.get_entity_mut(entity_id) {
            entity.position = super::spatial::landing_position(
                glam::UVec2::new(tile_x, tile_y),
                tilemap.tile_size,
            );
        }
    }

    pub(super) fn resolve_pending_stat_changes(&mut self) {
        let pending_stat_changes = std::mem::take(&mut self.effects.pending_stat_changes);
        if pending_stat_changes.is_empty() {
            return;
        }

        let mut despawn_ids = Vec::new();
        for change in pending_stat_changes {
            let applied = self
                .entity_manager
                .combat_mut(change.target_entity_id)
                .and_then(|combat| {
                    let before = combat.current_stat(&change.stat_id);
                    combat
                        .apply_stat_delta(&change.stat_id, change.delta)
                        .map(|after| (before, after))
                });
            let Some((previous_value, new_value)) = applied else {
                if let Some(trace) = &mut self.rule_runtime.trace {
                    trace.skipped(change.origin);
                }
                continue;
            };

            if let Some(trace) = &mut self.rule_runtime.trace {
                if let Some(target) = self.entity_manager.get_entity(change.target_entity_id) {
                    trace.stat(
                        change.origin,
                        super::trace::StatChange {
                            rule: None,
                            source: change.source_entity_id,
                            target: change.target_entity_id,
                            stat: change.stat_id.clone(),
                            before: previous_value,
                            after: new_value,
                            center: super::spatial::center(target).to_array(),
                        },
                        super::trace::entity_key(target, self.entity_manager.get_player_id()),
                    );
                }
            }

            tracing::debug!(
                "Applied stat change: source={:?} target={} stat={} delta={} previous={:?} new={}",
                change.source_entity_id,
                change.target_entity_id,
                change.stat_id,
                change.delta,
                previous_value,
                new_value
            );

            if change.stat_id == HEALTH_STAT_ID
                && previous_value.is_some_and(|hp| hp > 0 && new_value < hp)
            {
                self.emit_reaction(change.target_entity_id, change.impact, new_value <= 0);
            }

            if change.stat_id == HEALTH_STAT_ID && change.delta < 0 {
                self.rule_runtime.frame_damage_events.push(DamageEvent {
                    victim: change.target_entity_id,
                    attacker: change.source_entity_id,
                });
            }

            if change.stat_id == HEALTH_STAT_ID && new_value <= 0 {
                self.rule_runtime.frame_death_events.push(DeathEvent {
                    victim: change.target_entity_id,
                    attacker: change.source_entity_id,
                });
                tracing::info!(
                    "Entity {} reached zero {} and will be deferred for despawn",
                    change.target_entity_id,
                    change.stat_id
                );
                despawn_ids.push(change.target_entity_id);
            }
        }

        despawn_ids.sort_unstable();
        despawn_ids.dedup();
        self.effects.pending_despawns.extend(despawn_ids);
    }

    fn emit_reaction(&mut self, id: EntityId, impact: Option<crate::audio::CueId>, lethal: bool) {
        let Some(target) = self.entity_manager.get_entity(id) else {
            return;
        };
        let reaction = target.audio.cues.as_ref().and_then(|c| {
            if lethal {
                c.death.clone()
            } else {
                c.hurt.clone()
            }
        });
        for cue in [impact, reaction].into_iter().flatten() {
            self.effects
                .pending_cues
                .push(crate::audio::CueRequest::global(cue).at(id, super::spatial::center(target)));
        }
    }

    pub(super) fn flush_pending_despawns(&mut self) {
        let pending_despawns = std::mem::take(&mut self.effects.pending_despawns);
        for entity_id in pending_despawns {
            self.entity_manager.despawn_entity(entity_id);
        }
    }
}

impl GameState {
    pub(super) fn stat_effect_service(&mut self) -> StatEffectService<'_> {
        StatEffectService::new(
            &mut self.world.entity_manager,
            &mut self.runtime.rules,
            &mut self.runtime.effects,
        )
    }

    pub(super) fn resolve_pending_stat_changes(&mut self) {
        self.stat_effect_service().resolve_pending_stat_changes();
    }

    pub(super) fn flush_pending_despawns(&mut self) {
        self.stat_effect_service().flush_pending_despawns();
    }
}

#[cfg(test)]
mod tests {
    use super::StatEffectService;
    use crate::entity::{
        CombatComponent, EntityManager, EntityRendering, EntityStats, OptionalEntityComponents,
    };
    use crate::game::rules::RuleRuntimeState;

    #[test]
    fn queue_capped_heal_never_exceeds_base_health() {
        let mut entity_manager = EntityManager::new();
        let entity_id = entity_manager.spawn_entity(
            crate::entity::EntityKind::Npc,
            glam::IVec2::new(0, 0),
            glam::UVec2::new(16, 16),
            EntityRendering::default(),
            true,
            true,
            OptionalEntityComponents {
                combat: Some(CombatComponent {
                    health: Some(50),
                    stats: EntityStats::from_legacy_health(Some(50)),
                }),
                ..Default::default()
            },
        );
        entity_manager
            .combat_mut(entity_id)
            .expect("entity should exist")
            .apply_stat_delta(crate::entity::HEALTH_STAT_ID, -40);

        let mut rule_runtime = RuleRuntimeState::default();
        let mut effects = crate::game::EffectRuntimeState::default();
        let mut service =
            StatEffectService::new(&mut entity_manager, &mut rule_runtime, &mut effects);

        service.queue_capped_heal(entity_id, 100);

        assert_eq!(effects.pending_stat_changes.len(), 1);
        assert_eq!(effects.pending_stat_changes[0].delta, 40);
    }

    #[test]
    fn resolve_pending_stat_changes_records_damage_and_death_and_defers_despawn() {
        let mut entity_manager = EntityManager::new();
        let entity_id = entity_manager.spawn_entity(
            crate::entity::EntityKind::Npc,
            glam::IVec2::new(0, 0),
            glam::UVec2::new(16, 16),
            EntityRendering::default(),
            true,
            true,
            OptionalEntityComponents {
                combat: Some(CombatComponent {
                    health: Some(10),
                    stats: EntityStats::from_legacy_health(Some(10)),
                }),
                ..Default::default()
            },
        );
        let mut rule_runtime = RuleRuntimeState::default();
        let mut effects = crate::game::EffectRuntimeState {
            pending_stat_changes: vec![super::StatChangeRequest {
                impact: None,
                origin: None,
                target_entity_id: entity_id,
                stat_id: crate::entity::HEALTH_STAT_ID.to_string(),
                delta: -10,
                source_entity_id: Some(99),
            }],
            ..Default::default()
        };
        let mut service =
            StatEffectService::new(&mut entity_manager, &mut rule_runtime, &mut effects);

        service.resolve_pending_stat_changes();

        assert_eq!(rule_runtime.frame_damage_events.len(), 1);
        assert_eq!(rule_runtime.frame_death_events.len(), 1);
        assert_eq!(effects.pending_despawns, vec![entity_id]);
    }
}
