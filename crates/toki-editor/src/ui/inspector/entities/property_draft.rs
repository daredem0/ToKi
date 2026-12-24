//! Translate the two authoring sources into the values the inspector can edit.
use super::super::{CollisionDraft, CombatDraft, ComponentDraft, EntityPropertyDraft};
use toki_core::{
    collision::CollisionBox,
    entity::{
        AiComponent, CombatComponent, ControlRole, EntityDefinition, InteractionComponent,
        MovementComponent, PickupDef, StoredEntity, ATTACK_POWER_STAT_ID,
    },
};

impl CollisionDraft {
    fn new(collision: Option<&CollisionBox>, size: [u32; 2]) -> Self {
        let [x, y] = collision.map(|c| c.size.to_array()).unwrap_or(size);
        let offset = collision.map(|c| c.offset).unwrap_or_default();
        Self {
            enabled: collision.is_some(),
            offset_x: offset.x,
            offset_y: offset.y,
            size_x: x.into(),
            size_y: y.into(),
            trigger: collision.is_some_and(|c| c.trigger),
        }
    }
}

impl ComponentDraft {
    fn new(
        movement: Option<MovementComponent>,
        ai: Option<AiComponent>,
        interaction: Option<InteractionComponent>,
        pickup: Option<&PickupDef>,
        combat: Option<&CombatComponent>,
        has_inventory: bool,
    ) -> Self {
        Self {
            interactable: interaction.is_some(),
            interaction_reach: interaction.map_or(0, |i| i.interaction_reach),
            pickup_present: pickup.is_some(),
            pickup_item_id: pickup.map(|p| p.item_id.clone()).unwrap_or_default(),
            pickup_count: pickup.map_or(1, |p| p.count),
            movement_component_present: movement.is_some(),
            can_move: movement.is_some_and(|m| m.can_move),
            speed: movement.map_or(0., |m| m.speed.into()),
            movement_profile: movement.map(|m| m.movement_profile).unwrap_or_default(),
            ai_component_present: ai.is_some(),
            ai_config: ai.map(|a| a.ai_config).unwrap_or_default(),
            has_inventory,
            combat: CombatDraft::new(combat),
        }
    }
}

impl CombatDraft {
    pub(in crate::ui::inspector) fn new(combat: Option<&CombatComponent>) -> Self {
        let health = combat.and_then(|c| c.health);
        let attack = combat.and_then(|c| c.current_stat(ATTACK_POWER_STAT_ID));
        Self {
            present: combat.is_some(),
            health_enabled: health.is_some(),
            health_value: health.unwrap_or_default().into(),
            attack_power_enabled: attack.is_some(),
            attack_power_value: attack.unwrap_or_default().into(),
        }
    }
}

impl EntityPropertyDraft {
    pub(in crate::ui::inspector) fn from_entity(stored: &StoredEntity) -> Self {
        let entity = &stored.entity;
        let rendering = &entity.rendering;
        let object = rendering.static_object_render.as_ref();
        let c = &stored.components;
        Self {
            category: entity.category.clone(),
            static_object_sheet: object.map(|r| r.sheet.clone()),
            static_object_name: object.map(|r| r.object_name.clone()),
            control_role: entity.control_role,
            position_x: entity.position.x,
            position_y: entity.position.y,
            size_x: entity.size.x.into(),
            size_y: entity.size.y.into(),
            visible: rendering.visible,
            has_shadow: rendering.has_shadow,
            has_drop_shadow: rendering.has_drop_shadow,
            palette_override: rendering.palette_override.clone().unwrap_or_default(),
            active: entity.active,
            solid: entity.solid,
            cues: entity.audio.cues.clone(),
            frames: rendering.frame_counts(),
            movement_sound_trigger: entity.audio.movement_sound_trigger,
            footstep_trigger_distance: entity.audio.footstep_trigger_distance,
            hearing_radius: entity.audio.hearing_radius,
            movement_sound: entity.audio.movement_sound.clone().unwrap_or_default(),
            render_layer: rendering.render_layer,
            persistent_across_saves: entity.persistent_across_saves,
            components: ComponentDraft::new(
                c.movement,
                c.ai,
                c.interaction,
                c.pickup.as_ref(),
                c.combat.as_ref(),
                c.inventory.is_some(),
            ),
            collision: CollisionDraft::new(entity.collision_box.as_ref(), entity.size.to_array()),
        }
    }

    pub(in crate::ui::inspector) fn from_entity_definition(definition: &EntityDefinition) -> Self {
        let rendering = &definition.rendering;
        let object = rendering.static_object.as_ref();
        let c = &definition.components;
        Self {
            category: definition.category.clone(),
            static_object_sheet: object.map(|r| r.sheet.clone()),
            static_object_name: object.map(|r| r.object_name.clone()),
            control_role: ControlRole::PlayerCharacter,
            position_x: 0,
            position_y: 0,
            size_x: rendering.size[0].into(),
            size_y: rendering.size[1].into(),
            visible: rendering.visible,
            has_shadow: rendering.has_shadow,
            has_drop_shadow: rendering.has_drop_shadow,
            palette_override: rendering.palette_override.clone().unwrap_or_default(),
            active: definition.active,
            solid: definition.solid,
            cues: definition.audio.cues.clone(),
            frames: definition.animations.frame_counts(),
            movement_sound_trigger: definition.audio.movement_sound_trigger,
            footstep_trigger_distance: definition.audio.footstep_trigger_distance,
            hearing_radius: definition.audio.hearing_radius,
            movement_sound: definition.audio.movement_sound.clone(),
            render_layer: rendering.render_layer,
            persistent_across_saves: false,
            components: ComponentDraft::new(
                c.movement,
                c.ai,
                c.interaction,
                c.pickup.as_ref(),
                c.combat.as_ref(),
                c.inventory.is_some(),
            ),
            collision: CollisionDraft::new(definition.get_collision_box().as_ref(), rendering.size),
        }
    }
}
