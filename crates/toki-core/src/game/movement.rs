use super::rules::CollisionEvent;
use super::{
    AudioChannel, AudioEvent, GameState, InputKey, RuntimeState, WorldContext, WorldState,
};
use crate::assets::tilemap::TileMap;
use crate::assets::tileset::TileSetResolver;
use crate::collision;
use crate::entity::{EntityId, MovementSoundTrigger};
use crate::events::GameUpdateResult;
use std::collections::HashMap;

pub struct MovementSystem;

pub struct MovementService<'a> {
    world: &'a mut WorldState,
    runtime: &'a mut RuntimeState,
}

/// Result of checking movement collision.
struct MovementCollisionResult {
    /// Whether movement is blocked.
    blocked: bool,
    /// The entity that caused the collision, if entity-entity collision.
    collided_with: Option<EntityId>,
}

pub(super) struct MovementStepContext<'a> {
    pub world_bounds: glam::UVec2,
    pub tilemap: &'a TileMap,
    pub tileset: &'a TileSetResolver<'a>,
    pub result: &'a mut GameUpdateResult<AudioEvent>,
    pub time_scale: f32,
}

/// A cue replaces the corresponding legacy slot without affecting the other slot.
fn emit_contact(
    entity: &crate::entity::Entity,
    audio: &crate::entity::EntityAudioComponent,
    channel: AudioChannel,
    result: &mut GameUpdateResult<AudioEvent>,
) {
    let cues = entity.audio.cues.as_deref();
    let (cue, sound) = match channel {
        AudioChannel::Movement => (
            cues.and_then(|c| c.footstep.as_ref()),
            &audio.movement_sound,
        ),
        AudioChannel::Collision => (
            cues.and_then(|c| c.collision.as_ref()),
            &audio.collision_sound,
        ),
    };
    if let Some(cue) = cue {
        let request = crate::audio::CueRequest::global(cue.clone())
            .at(entity.id, super::spatial::center(entity));
        result.add_event(AudioEvent::PlayCue(request));
    } else if let Some(id) = sound.as_deref().filter(|id| !id.is_empty()) {
        result.add_event(AudioEvent::PlaySound {
            channel,
            sound_id: id.to_owned(),
            source_position: Some(entity.position),
            hearing_radius: Some(audio.hearing_radius),
        });
    }
}

impl MovementSystem {
    pub(crate) fn process_input_scaled(
        state: &mut GameState,
        world: WorldContext<'_>,
        time_scale: f32,
    ) -> GameUpdateResult<AudioEvent> {
        if time_scale == 1.0 {
            state
                .movement_service()
                .process_input(world.bounds, world.tilemap, world.tileset)
        } else {
            state.movement_service().process_input_scaled(
                world.bounds,
                world.tilemap,
                world.tileset,
                time_scale,
            )
        }
    }

    pub(crate) fn apply_rule_velocities(
        state: &mut GameState,
        world: WorldContext<'_>,
        result: &mut GameUpdateResult<AudioEvent>,
    ) -> bool {
        state.movement_service().apply_rule_velocities(
            world.bounds,
            world.tilemap,
            world.tileset,
            result,
        )
    }

    pub fn update_player_animation(
        state: &mut GameState,
        initial_player_position: glam::IVec2,
        intended_player_delta: glam::IVec2,
    ) {
        state
            .movement_service()
            .update_player_animation(initial_player_position, intended_player_delta);
    }

    pub fn emit_animation_loop_audio(
        state: &mut GameState,
        entity_id: EntityId,
        completed_loops: u32,
        result: &mut GameUpdateResult<AudioEvent>,
    ) {
        state.movement_service().emit_animation_loop_movement_audio(
            entity_id,
            completed_loops,
            result,
        );
    }
}

impl<'a> MovementService<'a> {
    pub(crate) fn new(world: &'a mut WorldState, runtime: &'a mut RuntimeState) -> Self {
        Self { world, runtime }
    }

    fn controlled_input_entity_ids(&self) -> Vec<EntityId> {
        let mut entity_ids = self
            .world
            .entity_manager
            .active_entities()
            .iter()
            .filter_map(|&entity_id| {
                let entity = self.world.entity_manager.get_entity(entity_id)?;
                if matches!(
                    entity
                        .effective_movement_profile(self.world.entity_manager.movement(entity_id)),
                    crate::entity::MovementProfile::PlayerWasd
                ) {
                    Some(entity_id)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        entity_ids.sort_unstable();
        entity_ids
    }

    fn clamp_entity_position_to_world_bounds(
        entity: &crate::entity::Entity,
        candidate_position: glam::IVec2,
        world_bounds: glam::UVec2,
    ) -> glam::IVec2 {
        let footprint = entity.resolved_footprint();
        let min_x = -footprint.offset[0];
        let min_y = -footprint.offset[1];
        let max_x = world_bounds.x as i32 - footprint.size[0] as i32 - footprint.offset[0];
        let max_y = world_bounds.y as i32 - footprint.size[1] as i32 - footprint.offset[1];

        glam::IVec2::new(
            candidate_position
                .x
                .clamp(min_x.min(max_x), min_x.max(max_x)),
            candidate_position
                .y
                .clamp(min_y.min(max_y), min_y.max(max_y)),
        )
    }

    pub(super) fn movement_delta_from_keys(keys: &[InputKey]) -> glam::IVec2 {
        let mut delta = glam::IVec2::ZERO;
        for key in keys {
            match key {
                InputKey::Up => delta.y -= 1,
                InputKey::Down => delta.y += 1,
                InputKey::Left => delta.x -= 1,
                InputKey::Right => delta.x += 1,
                InputKey::DebugToggle
                | InputKey::Interact
                | InputKey::AttackPrimary
                | InputKey::AttackSecondary
                | InputKey::Inventory
                | InputKey::Pause => {}
            }
        }
        delta
    }

    /// Update movement accumulator for one axis and return pixels to move.
    /// Resets accumulator if direction changes (sign flip).
    fn update_axis_accumulator(accumulator: &mut f32, speed: f32, direction: i32) -> i32 {
        if direction == 0 {
            *accumulator = 0.0;
            return 0;
        }

        let direction_sign = direction.signum() as f32;
        let accumulator_sign = accumulator.signum();

        // Reset if direction changed (sign flip)
        if accumulator_sign != 0.0 && accumulator_sign != direction_sign {
            *accumulator = 0.0;
        }

        *accumulator += speed * direction_sign;
        let whole_pixels = accumulator.trunc() as i32;
        *accumulator -= whole_pixels as f32;
        whole_pixels
    }

    fn hop(
        &mut self,
        id: EntityId,
        dir: glam::IVec2,
        count: i32,
        ctx: MovementStepContext<'_>,
    ) -> bool {
        let mut moved = false;
        for _ in 0..count {
            let Some(actor) = self.world.entity_manager.get_entity(id) else {
                break;
            };
            let from = actor.position;
            let to = from + dir;
            let blocked = |p| {
                Self::clamp_entity_position_to_world_bounds(actor, p, ctx.world_bounds) != p
                    || self
                        .check_movement_collision(id, p, ctx.tilemap, ctx.tileset)
                        .blocked
            };
            let diagonal = dir.x != 0 && dir.y != 0;
            if blocked(to)
                || (diagonal && (blocked(from.with_x(to.x)) || blocked(from.with_y(to.y))))
            {
                self.runtime.dodge.stop(moved, self.runtime.controls);
                break;
            }
            if let Some(actor) = self.world.entity_manager.get_entity_mut(id) {
                actor.position = to;
                actor.movement_accumulator = glam::Vec2::ZERO;
                self.runtime.dodge_path.push(to + actor.size.as_ivec2() / 2);
                moved = true;
            }
        }
        moved
    }

    pub(super) fn apply_accumulated_movement_scaled(
        &mut self,
        entity_id: EntityId,
        direction: glam::IVec2,
        ctx: MovementStepContext<'_>,
    ) -> bool {
        if Some(entity_id) == self.world.player_id() {
            if let Some((dir, n)) = self
                .runtime
                .dodge
                .step(self.runtime.controls, ctx.time_scale)
            {
                return self.hop(entity_id, dir, n, ctx);
            }
        }
        let (current_position, accumulator, new_position) = {
            let Some(entity) = self.world.entity_manager.get_entity(entity_id) else {
                return false;
            };

            let current_position = entity.position;
            let entity_speed = self
                .world
                .entity_manager
                .movement(entity_id)
                .map(|movement| movement.speed)
                .unwrap_or(0.0)
                * ctx.time_scale;
            let mut accumulator = entity.movement_accumulator;

            let pixels_x =
                Self::update_axis_accumulator(&mut accumulator.x, entity_speed, direction.x);
            let pixels_y =
                Self::update_axis_accumulator(&mut accumulator.y, entity_speed, direction.y);

            let new_position = if pixels_x == 0 && pixels_y == 0 {
                None
            } else {
                Some(Self::clamp_entity_position_to_world_bounds(
                    entity,
                    glam::IVec2::new(current_position.x + pixels_x, current_position.y + pixels_y),
                    ctx.world_bounds,
                ))
            };

            (current_position, accumulator, new_position)
        };

        // Store updated accumulator after all immutable reads of `entity`.
        if let Some(entity) = self.world.entity_manager.get_entity_mut(entity_id) {
            entity.movement_accumulator = accumulator;
        }

        let Some(new_position) = new_position else {
            return false;
        };

        if new_position == current_position {
            return false;
        }

        // Check for collisions and identify the colliding entity if any
        let collision_result =
            self.check_movement_collision(entity_id, new_position, ctx.tilemap, ctx.tileset);

        if collision_result.blocked {
            self.handle_entity_collision_blocked(
                entity_id,
                collision_result.collided_with,
                ctx.result,
            );
            false
        } else {
            if let Some((entity, entity_audio)) = self
                .world
                .entity_manager
                .get_entity_with_audio_mut(entity_id)
            {
                entity.position = new_position;
                entity_audio.last_collision_state = false;
            }
            true
        }
    }

    /// Checks if an entity can move to a position and identifies what blocked it.
    fn check_movement_collision(
        &self,
        entity_id: EntityId,
        new_position: glam::IVec2,
        tilemap: &TileMap,
        tileset: &TileSetResolver<'_>,
    ) -> MovementCollisionResult {
        let Some(entity) = self.world.entity_manager.get_entity(entity_id) else {
            return MovementCollisionResult {
                blocked: true,
                collided_with: None,
            };
        };

        // Check tile collision first
        if !collision::can_entity_move_to_position(entity, new_position, tilemap, tileset) {
            return MovementCollisionResult {
                blocked: true,
                collided_with: None, // Tile collision, no entity involved
            };
        }

        // Check entity-entity collision
        if let Some(colliding_entity) = self
            .world
            .entity_manager
            .find_colliding_entity(entity_id, new_position)
        {
            return MovementCollisionResult {
                blocked: true,
                collided_with: Some(colliding_entity),
            };
        }

        MovementCollisionResult {
            blocked: false,
            collided_with: None,
        }
    }

    /// Handles collision blocking for an entity.
    ///
    /// # Parameters
    /// - `entity_id`: The entity that was blocked
    /// - `collided_with`: The entity that caused the collision (if entity-entity collision)
    /// - `result`: Audio event accumulator
    pub(super) fn handle_entity_collision_blocked(
        &mut self,
        entity_id: EntityId,
        collided_with: Option<EntityId>,
        result: &mut GameUpdateResult<AudioEvent>,
    ) {
        if let Some((entity, audio)) = self
            .world
            .entity_manager
            .get_entity_with_audio_mut(entity_id)
        {
            if std::mem::replace(&mut audio.last_collision_state, true) {
                return;
            }
            emit_contact(entity, audio, AudioChannel::Collision, result);
        }
        // Collision rules also apply to actors with no assigned sound.
        self.runtime.rules.frame_collisions.push(CollisionEvent {
            entity_a: entity_id,
            entity_b: collided_with,
        });
    }

    pub(super) fn movement_distance(from: glam::IVec2, to: glam::IVec2) -> f32 {
        let delta = to - from;
        ((delta.x.pow(2) + delta.y.pow(2)) as f32).sqrt()
    }

    pub(super) fn emit_entity_movement_audio(
        &mut self,
        entity_id: EntityId,
        distance_moved: f32,
        result: &mut GameUpdateResult<AudioEvent>,
    ) {
        if distance_moved <= 0.0 {
            return;
        }

        let Some((entity, audio)) = self
            .world
            .entity_manager
            .get_entity_with_audio_mut(entity_id)
        else {
            return;
        };
        audio.footstep_distance_accumulator += distance_moved;
        if audio.movement_sound_trigger != MovementSoundTrigger::Distance {
            return;
        }
        let distance = audio.footstep_trigger_distance;
        if distance <= 0. {
            emit_contact(entity, audio, AudioChannel::Movement, result);
            return;
        }
        while audio.footstep_distance_accumulator >= distance {
            let previous = audio.footstep_distance_accumulator;
            audio.footstep_distance_accumulator -= distance;
            emit_contact(entity, audio, AudioChannel::Movement, result);
            if audio.footstep_distance_accumulator == previous {
                break;
            }
        }
    }

    pub(super) fn emit_animation_loop_movement_audio(
        &mut self,
        entity_id: EntityId,
        completed_loops: u32,
        result: &mut GameUpdateResult<AudioEvent>,
    ) {
        if completed_loops == 0 {
            return;
        }

        let Some((entity, audio)) = self
            .world
            .entity_manager
            .get_entity_with_audio_mut(entity_id)
        else {
            return;
        };
        if audio.movement_sound_trigger != MovementSoundTrigger::AnimationLoop
            || audio.footstep_distance_accumulator <= 0.
        {
            return;
        }
        for _ in 0..completed_loops {
            emit_contact(entity, audio, AudioChannel::Movement, result);
        }
        audio.footstep_distance_accumulator = 0.;
    }

    /// Process input and update player position
    /// Returns GameUpdateResult with movement info and audio events
    pub(super) fn process_input(
        &mut self,
        world_bounds: glam::UVec2,
        tilemap: &TileMap,
        tileset: &TileSetResolver<'_>,
    ) -> GameUpdateResult<AudioEvent> {
        self.process_input_scaled(world_bounds, tilemap, tileset, 1.0)
    }

    /// Process input with time scaling for delta timestep mode.
    pub(super) fn process_input_scaled(
        &mut self,
        world_bounds: glam::UVec2,
        tilemap: &TileMap,
        tileset: &TileSetResolver<'_>,
        time_scale: f32,
    ) -> GameUpdateResult<AudioEvent> {
        let controlled_entity_ids = self.controlled_input_entity_ids();
        if controlled_entity_ids.is_empty() {
            return GameUpdateResult::new();
        }

        let mut intended_deltas = HashMap::new();
        let initial_positions = controlled_entity_ids
            .iter()
            .filter_map(|&entity_id| {
                self.world
                    .entity_manager
                    .get_entity(entity_id)
                    .map(|entity| (entity_id, entity.position))
            })
            .collect::<HashMap<_, _>>();
        let mut result = GameUpdateResult::new();

        for &entity_id in &controlled_entity_ids {
            let Some(entity) = self.world.entity_manager.get_entity(entity_id) else {
                continue;
            };
            let held_keys = self.runtime.input.held_keys_for_profile(
                entity.effective_movement_profile(self.world.entity_manager.movement(entity.id)),
            );
            let direction = Self::movement_delta_from_keys(&held_keys);
            intended_deltas.insert(entity_id, direction);
            self.apply_accumulated_movement_scaled(
                entity_id,
                direction,
                MovementStepContext {
                    world_bounds,
                    tilemap,
                    tileset,
                    result: &mut result,
                    time_scale,
                },
            );
        }

        for &entity_id in &controlled_entity_ids {
            let Some(initial_position) = initial_positions.get(&entity_id).copied() else {
                continue;
            };
            let Some(final_entity) = self.world.entity_manager.get_entity(entity_id) else {
                continue;
            };
            let final_position = final_entity.position;
            let entity_moved = final_position != initial_position;

            if Some(entity_id) == self.world.player_id() {
                result.player_moved = entity_moved;
            }

            if Some(entity_id) == self.world.player_id() && self.runtime.holding_aim() {
                // The player pass selects the stationary pose without turning.
                continue;
            }
            if let Some(animation_controller) = self
                .world
                .entity_manager
                .get_entity_mut(entity_id)
                .and_then(|entity| entity.rendering.animation_controller.as_mut())
            {
                if !GameState::action_animation_locks_locomotion(animation_controller) {
                    let actual_delta = final_position - initial_position;
                    let intended_delta = intended_deltas
                        .get(&entity_id)
                        .copied()
                        .unwrap_or(glam::IVec2::ZERO);
                    let delta = if actual_delta == glam::IVec2::ZERO {
                        intended_delta
                    } else {
                        actual_delta
                    };
                    // Use intent for animation, not actual pixel movement (sub-pixel accumulation)
                    let is_trying_to_move = intended_delta != glam::IVec2::ZERO;
                    let desired_animation = GameState::resolve_animation_state(
                        animation_controller,
                        is_trying_to_move,
                        delta,
                    );
                    if animation_controller.current_clip_state != desired_animation {
                        animation_controller.play(desired_animation);
                    }
                }
            }

            if entity_moved {
                self.emit_entity_movement_audio(
                    entity_id,
                    Self::movement_distance(initial_position, final_position),
                    &mut result,
                );
            }
        }

        result
    }

    pub(super) fn update_player_animation(
        &mut self,
        initial_player_position: glam::IVec2,
        intended_player_delta: glam::IVec2,
    ) {
        let Some(player_entity) = self.world.entity_manager.get_player_mut() else {
            return;
        };
        let Some(animation_controller) = &mut player_entity.rendering.animation_controller else {
            return;
        };
        if self.runtime.holding_aim() {
            let pose =
                GameState::resolve_animation_state(animation_controller, false, glam::IVec2::ZERO);
            if pose != animation_controller.current_clip_state {
                animation_controller.play(pose);
            }
            return;
        }
        if GameState::action_animation_locks_locomotion(animation_controller) {
            return;
        }

        let actual_player_delta = player_entity.position - initial_player_position;
        let player_delta = if actual_player_delta == glam::IVec2::ZERO {
            intended_player_delta
        } else {
            actual_player_delta
        };
        let is_trying_to_move = intended_player_delta != glam::IVec2::ZERO;
        let desired_player_animation = GameState::resolve_animation_state(
            animation_controller,
            is_trying_to_move,
            player_delta,
        );
        if animation_controller.current_clip_state != desired_player_animation {
            tracing::debug!(
                "Changing clip from  {:?} to {:?}",
                animation_controller.current_clip_state,
                desired_player_animation
            );
            animation_controller.play(desired_player_animation);
        }
    }

    pub(super) fn apply_rule_velocities(
        &mut self,
        world_bounds: glam::UVec2,
        tilemap: &TileMap,
        tileset: &TileSetResolver<'_>,
        result: &mut GameUpdateResult<AudioEvent>,
    ) -> bool {
        let mut velocities = self
            .runtime
            .rules
            .velocities
            .iter()
            .map(|(entity_id, velocity)| (*entity_id, *velocity))
            .collect::<Vec<_>>();
        velocities.sort_by_key(|(entity_id, _)| *entity_id);

        let mut moved_player = false;

        for (entity_id, velocity) in velocities {
            if velocity == glam::IVec2::ZERO {
                continue;
            }

            let Some(current_entity) = self.world.entity_manager.get_entity(entity_id).cloned()
            else {
                continue;
            };

            let candidate_position = Self::clamp_entity_position_to_world_bounds(
                &current_entity,
                glam::IVec2::new(
                    current_entity.position.x + velocity.x,
                    current_entity.position.y + velocity.y,
                ),
                world_bounds,
            );

            if candidate_position == current_entity.position {
                continue;
            }

            let collision_result =
                self.check_movement_collision(entity_id, candidate_position, tilemap, tileset);

            if collision_result.blocked {
                self.handle_entity_collision_blocked(
                    entity_id,
                    collision_result.collided_with,
                    result,
                );
                continue;
            }

            if let Some((entity, entity_audio)) = self
                .world
                .entity_manager
                .get_entity_with_audio_mut(entity_id)
            {
                entity.position = candidate_position;
                entity_audio.last_collision_state = false;
                if Some(entity_id) == self.world.player_id() {
                    moved_player = true;
                }
            }
            self.emit_entity_movement_audio(
                entity_id,
                Self::movement_distance(current_entity.position, candidate_position),
                result,
            );
        }

        moved_player
    }
}

impl GameState {
    pub fn movement_service(&mut self) -> MovementService<'_> {
        MovementService::new(&mut self.world, &mut self.runtime)
    }
}
