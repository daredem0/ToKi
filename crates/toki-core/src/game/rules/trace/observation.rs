//! Observe commands at the point of application. A target that was valid when
//! collecting the command may already be gone when its turn arrives.
use super::super::{AnimationCommand, MotionCommand, RuleEvaluationService, SceneCommand};
use super::{
    EntityCommand, EntityId, EntityManager, GameFlags, InventoryCommand, ProgressCommand,
    RuleCommand,
};

pub(in crate::game::rules) struct Observation {
    stat_index: usize,
    value: Option<String>,
    missing: Option<EntityId>,
}

impl Observation {
    pub(in crate::game::rules) fn before(
        service: &RuleEvaluationService<'_>,
        command: &RuleCommand,
    ) -> Self {
        let entities = &service.world.entity_manager;
        let missing = target(command).filter(|id| entities.get_entity(*id).is_none());
        Self {
            stat_index: service.runtime.effects.pending_stat_changes.len(),
            value: observe_value(command, &service.progress.game_flags, entities),
            missing,
        }
    }

    pub(in crate::game::rules) fn finish(
        self,
        service: &mut RuleEvaluationService<'_>,
        command: &RuleCommand,
        index: usize,
        superseded: bool,
    ) {
        let Some(trace) = &mut service.runtime.rules.trace else {
            return;
        };
        let mut changed = false;
        let result = if superseded {
            "Skipped • earlier command won".into()
        } else if let Some(id) = self.missing {
            format!("Skipped • unresolved target #{id}")
        } else if matches!(
            command,
            RuleCommand::Lighting(..) | RuleCommand::Atmosphere(_)
        ) {
            service.runtime.visuals.inspection()
        } else if let Some(old) = self.value {
            let new = observe_value(
                command,
                &service.progress.game_flags,
                &service.world.entity_manager,
            )
            .unwrap_or_default();
            changed = old != new;
            format!("{old} to {new}")
        } else {
            match command {
                RuleCommand::Entity(
                    EntityCommand::DamageEntity { .. } | EntityCommand::HealEntity { .. },
                ) => {
                    if let Some(request) = service
                        .runtime
                        .effects
                        .pending_stat_changes
                        .get_mut(self.stat_index)
                    {
                        request.origin = trace.origin(index);
                        "Deferred to the next health update"
                    } else {
                        "Skipped · no health to restore"
                    }
                }
                RuleCommand::Scene(SceneCommand::SwitchScene {
                    scene_name,
                    spawn_point_id,
                    ..
                }) if scene_name.trim().is_empty() || spawn_point_id.trim().is_empty() => {
                    "Skipped · missing scene or spawn point"
                }
                RuleCommand::Scene(_)
                | RuleCommand::Progress(
                    ProgressCommand::SaveGame { .. } | ProgressCommand::LoadGame { .. },
                )
                | RuleCommand::Ui(_) => "Deferred to the runtime",
                RuleCommand::Animation(_) | RuleCommand::Motion(_) => {
                    "Deferred to movement or animation"
                }
                _ => "Applied",
            }
            .into()
        };
        trace.applied(index, result, changed);
    }
}

fn target(command: &RuleCommand) -> Option<EntityId> {
    match command {
        RuleCommand::Lighting(owner, _, action)
            if !matches!(action, crate::lighting::LightCommand::StopEffect { .. }) =>
        {
            *owner
        }
        RuleCommand::Entity(
            EntityCommand::SetEntityActive { entity_id, .. }
            | EntityCommand::DestroySelf { entity_id }
            | EntityCommand::DamageEntity { entity_id, .. }
            | EntityCommand::HealEntity { entity_id, .. }
            | EntityCommand::TeleportEntity { entity_id, .. },
        )
        | RuleCommand::Inventory(
            InventoryCommand::AddInventoryItem { entity_id, .. }
            | InventoryCommand::RemoveInventoryItem { entity_id, .. },
        )
        | RuleCommand::Motion(MotionCommand::SetVelocity { entity_id, .. })
        | RuleCommand::Animation(AnimationCommand::PlayAnimation { entity_id, .. }) => {
            Some(*entity_id)
        }
        _ => None,
    }
}

pub(super) fn written_key(command: &RuleCommand, entities: &EntityManager) -> Option<String> {
    match command {
        RuleCommand::Inventory(
            InventoryCommand::AddInventoryItem {
                entity_id, item_id, ..
            }
            | InventoryCommand::RemoveInventoryItem {
                entity_id, item_id, ..
            },
        ) if Some(*entity_id) == entities.get_player_id() => Some(format!("bag.{item_id}")),
        RuleCommand::Progress(
            ProgressCommand::SetFlag { flag, .. }
            | ProgressCommand::IncrementFlag { flag, .. }
            | ProgressCommand::ClearFlag { flag },
        ) => Some(format!("flags.{flag}")),
        RuleCommand::Entity(
            EntityCommand::TeleportEntity { entity_id, .. }
            | EntityCommand::SetEntityActive { entity_id, .. }
            | EntityCommand::DestroySelf { entity_id },
        ) => entities
            .get_entity(*entity_id)
            .map(|e| super::entity_key(e, entities.get_player_id())),
        _ => None,
    }
}

fn observe_value(cmd: &RuleCommand, flags: &GameFlags, entities: &EntityManager) -> Option<String> {
    match cmd {
        RuleCommand::Progress(
            ProgressCommand::SetFlag { flag, .. }
            | ProgressCommand::ClearFlag { flag }
            | ProgressCommand::IncrementFlag { flag, .. },
        ) => Some(
            flags
                .get(flag)
                .map_or_else(|| "unset".into(), |v| format!("{v:?}")),
        ),
        RuleCommand::Inventory(
            InventoryCommand::AddInventoryItem {
                entity_id, item_id, ..
            }
            | InventoryCommand::RemoveInventoryItem {
                entity_id, item_id, ..
            },
        ) => Some(
            entities
                .storage()
                .components()
                .inventory(*entity_id)
                .map_or_else(
                    || "no inventory".into(),
                    |i| i.item_count(item_id).to_string(),
                ),
        ),
        RuleCommand::Entity(
            EntityCommand::SetEntityActive { entity_id, .. }
            | EntityCommand::DestroySelf { entity_id },
        ) => Some(
            entities
                .get_entity(*entity_id)
                .map_or_else(|| "absent".into(), |e| format!("active {}", e.active)),
        ),
        RuleCommand::Entity(EntityCommand::TeleportEntity { entity_id, .. }) => Some(
            entities
                .get_entity(*entity_id)
                .map_or_else(|| "absent".into(), |e| e.position.to_string()),
        ),
        _ => None,
    }
}
