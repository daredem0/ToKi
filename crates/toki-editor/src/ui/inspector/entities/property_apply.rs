//! Functions for applying entity property drafts to definitions and entities.

use super::super::{
    CollisionDraft, CombatDraft, ComponentDraft, EntityPropertyDraft, InspectorSystem,
};
use crate::editor_services::commands as editor_commands;
use crate::ui::{
    editor_ui::EditorUI,
    entity_kind_policy::{effective_kind_for_category, uses_decoration_collision_policy},
    undo_redo::EditorCommand,
};
use glam::{IVec2, UVec2};
use toki_core::{
    collision::CollisionBox,
    entity::{
        decoration_collision_box, AiComponent, CombatComponent, ControlRole, EntityDefinition,
        EntityId, InteractionComponent, Inventory, MovementComponent, MovementProfile, PickupDef,
        StaticObjectRenderDef, StoredEntity, ATTACK_POWER_STAT_ID, HEALTH_STAT_ID,
    },
};

fn update<T: PartialEq>(current: &mut T, value: T) -> bool {
    if *current == value {
        return false;
    }
    *current = value;
    true
}

impl InspectorSystem {
    pub(in super::super) fn find_selected_scene_entity(
        ui_state: &EditorUI,
        entity_id: EntityId,
    ) -> Option<StoredEntity> {
        let active_scene_name = ui_state.active_scene.clone()?;
        let scene = ui_state
            .scenes
            .iter()
            .find(|scene| scene.name == active_scene_name)?;
        scene.stored_entity(entity_id)
    }

    pub(in super::super) fn apply_entity_property_draft_with_undo(
        ui_state: &mut EditorUI,
        entity_id: EntityId,
        draft: &EntityPropertyDraft,
    ) -> bool {
        let Some(active_scene_name) = ui_state.active_scene.clone() else {
            return false;
        };
        let Some(scene_index) = ui_state
            .scenes
            .iter()
            .position(|scene| scene.name == active_scene_name)
        else {
            return false;
        };
        let scene = &ui_state.scenes[scene_index];
        let Some(before) = scene.stored_entity(entity_id) else {
            return false;
        };
        let mut after = before.clone();
        let mut changed = Self::apply_entity_property_draft(&mut after, draft);

        let mut before_entities = vec![before];
        let mut after_entities = vec![after.clone()];

        if matches!(after.entity.control_role, ControlRole::PlayerCharacter) {
            for other in scene.entities() {
                if other.id == entity_id {
                    continue;
                }
                if matches!(other.effective_control_role(), ControlRole::PlayerCharacter) {
                    let Some(mut demoted) = scene.stored_entity(other.id) else {
                        continue;
                    };
                    demoted.entity.control_role = ControlRole::None;
                    let Some(original) = scene.stored_entity(other.id) else {
                        continue;
                    };
                    before_entities.push(original);
                    after_entities.push(demoted);
                    changed = true;
                }
            }
        }

        if !changed {
            return false;
        }

        editor_commands::execute(
            ui_state,
            EditorCommand::update_entities(active_scene_name, before_entities, after_entities),
        )
    }

    pub(in crate::ui::inspector) fn apply_entity_property_draft_to_definition(
        definition: &mut EntityDefinition,
        draft: &EntityPropertyDraft,
    ) -> bool {
        let c = &mut definition.components;
        let mut changed = draft.components.apply(
            &mut c.movement,
            &mut c.ai,
            &mut c.interaction,
            &mut c.pickup,
            &mut c.combat,
            &mut c.inventory,
        );
        let render = &mut definition.rendering;
        changed |= update(&mut render.size, draft.size().to_array());
        changed |= update(&mut render.static_object, draft.static_object());
        changed |= update(&mut render.visible, draft.visible);
        changed |= update(&mut render.has_shadow, draft.has_shadow);
        changed |= update(&mut render.has_drop_shadow, draft.has_drop_shadow);
        changed |= update(
            &mut render.palette_override,
            optional_text(&draft.palette_override),
        );
        changed |= update(&mut render.render_layer, draft.render_layer);
        changed |= update(&mut definition.active, draft.active);
        changed |= update(&mut definition.solid, draft.solid);
        let audio = &mut definition.audio;
        changed |= update(&mut audio.cues, draft.cues.clone());
        changed |= update(
            &mut audio.movement_sound_trigger,
            draft.movement_sound_trigger,
        );
        changed |= update(
            &mut audio.footstep_trigger_distance,
            draft.footstep_trigger_distance.max(0.),
        );
        changed |= update(&mut audio.hearing_radius, draft.hearing_radius);
        changed |= update(
            &mut audio.movement_sound,
            draft.movement_sound.trim().to_owned(),
        );
        changed |= draft.apply_definition_collision(definition);
        changed
    }

    pub(in crate::ui::inspector) fn apply_entity_property_draft(
        stored: &mut StoredEntity,
        draft: &EntityPropertyDraft,
    ) -> bool {
        let c = &mut stored.components;
        let mut changed = draft.components.apply(
            &mut c.movement,
            &mut c.ai,
            &mut c.interaction,
            &mut c.pickup,
            &mut c.combat,
            &mut c.inventory,
        );
        let entity = &mut stored.entity;
        changed |= update(
            &mut entity.position,
            IVec2::new(draft.position_x, draft.position_y),
        );
        changed |= update(&mut entity.size, draft.size());
        changed |= update(&mut entity.control_role, draft.control_role);
        changed |= update(
            &mut entity.persistent_across_saves,
            draft.persistent_across_saves,
        );
        changed |= update(&mut entity.active, draft.active);
        changed |= update(&mut entity.solid, draft.solid);
        let render = &mut entity.rendering;
        changed |= update(&mut render.static_object_render, draft.static_object());
        changed |= update(&mut render.visible, draft.visible);
        changed |= update(&mut render.has_shadow, draft.has_shadow);
        changed |= update(&mut render.has_drop_shadow, draft.has_drop_shadow);
        changed |= update(
            &mut render.palette_override,
            optional_text(&draft.palette_override),
        );
        changed |= update(&mut render.render_layer, draft.render_layer);
        let audio = &mut entity.audio;
        changed |= update(&mut audio.cues, draft.cues.clone());
        changed |= update(
            &mut audio.movement_sound_trigger,
            draft.movement_sound_trigger,
        );
        changed |= update(
            &mut audio.footstep_trigger_distance,
            draft.footstep_trigger_distance.max(0.),
        );
        changed |= update(&mut audio.hearing_radius, draft.hearing_radius);
        changed |= update(
            &mut audio.movement_sound,
            optional_text(&draft.movement_sound),
        );
        let collision = if draft.is_decoration() {
            decoration_collision_box(entity.size, &render.grounding, draft.solid)
        } else {
            draft.collision.as_box()
        };
        changed |= replace_collision(&mut entity.collision_box, collision);
        changed
    }
}

fn optional_text(input: &str) -> Option<String> {
    let trimmed = input.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn dimensions(x: i64, y: i64) -> UVec2 {
    let positive = |value: i64| value.clamp(1, u32::MAX.into()) as u32;
    UVec2::new(positive(x), positive(y))
}

impl EntityPropertyDraft {
    fn size(&self) -> UVec2 {
        dimensions(self.size_x, self.size_y)
    }

    fn static_object(&self) -> Option<StaticObjectRenderDef> {
        Some(StaticObjectRenderDef {
            sheet: self.static_object_sheet.clone()?,
            object_name: self.static_object_name.clone()?,
        })
    }

    fn is_decoration(&self) -> bool {
        uses_decoration_collision_policy(effective_kind_for_category(&self.category))
    }

    fn apply_definition_collision(&self, definition: &mut EntityDefinition) -> bool {
        let collision = &mut definition.collision;
        if self.is_decoration() {
            let mut changed = update(&mut collision.enabled, self.solid);
            changed |= update(&mut collision.trigger, false);
            changed |= update(&mut collision.offset, [0, 0]);
            changed |= update(&mut collision.size, definition.rendering.size);
            return changed;
        }
        let mut changed = update(&mut collision.enabled, self.collision.enabled);
        let Some(bounds) = self.collision.as_box() else {
            // An unselected checkbox hides these fields. Preserve their authored values.
            return changed;
        };
        changed |= update(&mut collision.trigger, bounds.trigger);
        // Match EntityDefinition::get_collision_box, including explicit footprints.
        let (offset, size) = match &mut definition.rendering.grounding.footprint {
            Some(rect) => (&mut rect.offset, &mut rect.size),
            None => (&mut collision.offset, &mut collision.size),
        };
        changed |= update(offset, bounds.offset.to_array());
        changed |= update(size, bounds.size.to_array());
        changed
    }
}

impl CollisionDraft {
    fn as_box(&self) -> Option<CollisionBox> {
        self.enabled.then(|| {
            CollisionBox::new(
                IVec2::new(self.offset_x, self.offset_y),
                dimensions(self.size_x, self.size_y),
                self.trigger,
            )
        })
    }
}

fn replace_collision(current: &mut Option<CollisionBox>, next: Option<CollisionBox>) -> bool {
    let key = |c: &CollisionBox| (c.offset, c.size, c.trigger);
    if current.as_ref().map(key) == next.as_ref().map(key) {
        return false;
    }
    *current = next;
    true
}

impl ComponentDraft {
    fn apply(
        &self,
        movement: &mut Option<MovementComponent>,
        ai: &mut Option<AiComponent>,
        interaction: &mut Option<InteractionComponent>,
        pickup: &mut Option<PickupDef>,
        combat: &mut Option<CombatComponent>,
        inventory: &mut Option<Inventory>,
    ) -> bool {
        let mut changed = update(movement, self.movement());
        let has_ai = self.ai_component_present || self.ai_config != Default::default();
        changed |= update(
            ai,
            has_ai.then_some(AiComponent {
                ai_config: self.ai_config,
            }),
        );
        changed |= update(
            interaction,
            self.interactable.then_some(InteractionComponent {
                interaction_reach: self.interaction_reach,
            }),
        );
        changed |= update(
            pickup,
            self.pickup_present.then(|| PickupDef {
                item_id: self.pickup_item_id.trim().to_owned(),
                count: self.pickup_count.max(1),
            }),
        );
        // The inspector owns the presence of the component, not its contents.
        if self.has_inventory != inventory.is_some() {
            *inventory = self.has_inventory.then(Default::default);
            changed = true;
        }
        changed |= self.combat.apply_combat(combat);
        changed
    }

    fn movement(&self) -> Option<MovementComponent> {
        let present = self.movement_component_present
            || self.can_move
            || self.speed > 0.
            || self.movement_profile != MovementProfile::LegacyDefault;
        present.then_some(MovementComponent {
            speed: self.speed.max(0.) as f32,
            movement_profile: self.movement_profile,
            can_move: self.can_move,
        })
    }
}

impl CombatDraft {
    pub(in crate::ui::inspector) fn apply_combat(
        &self,
        slot: &mut Option<CombatComponent>,
    ) -> bool {
        if !(self.present || self.health_enabled || self.attack_power_enabled) {
            return slot.take().is_some();
        }
        let mut changed = slot.is_none();
        let combat = slot.get_or_insert_with(Default::default);
        let health = self
            .health_enabled
            .then(|| self.health_value.clamp(0, u32::MAX.into()) as u32);
        if update(&mut combat.health, health) {
            set_stat(
                combat,
                HEALTH_STAT_ID,
                health.map(|h| i32::try_from(h).unwrap_or(i32::MAX)),
            );
            changed = true;
        }
        let attack = self
            .attack_power_enabled
            .then(|| self.attack_power_value.clamp(0, i32::MAX.into()) as i32);
        if combat.current_stat(ATTACK_POWER_STAT_ID) != attack {
            changed |= set_stat(combat, ATTACK_POWER_STAT_ID, attack);
        }
        changed
    }
}

fn set_stat(combat: &mut CombatComponent, id: &str, value: Option<i32>) -> bool {
    let mut changed = false;
    for stats in [&mut combat.stats.base, &mut combat.stats.current] {
        match value {
            Some(value) => changed |= stats.insert(id.to_owned(), value) != Some(value),
            None => changed |= stats.remove(id).is_some(),
        }
    }
    changed
}
