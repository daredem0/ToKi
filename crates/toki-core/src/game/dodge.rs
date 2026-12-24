//! A hop is movement along the ground. Its height belongs only to presentation.
use super::{GameState, InputAction, MovementService, RuntimeState};
use crate::{entity::MovementProfile, project_runtime::Controls};
use glam::IVec2;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize)]
pub(crate) struct Dodge {
    direction: IVec2,
    elapsed: f32,
    cooldown: f32,
}

impl Dodge {
    pub(crate) fn saved(self) -> Option<Self> {
        (self.cooldown > 0.).then_some(self)
    }
    pub(crate) fn trace_description(self) -> String {
        format!(
            "{} · elapsed {} · cooldown {}",
            self.direction, self.elapsed, self.cooldown
        )
    }

    pub(super) fn restore(self, c: Controls) -> Self {
        if c.dodge.is_none()
            || self.direction.min_element() < -1
            || self.direction.max_element() > 1
            || !(0.0..=f32::from(c.duration)).contains(&self.elapsed)
            || !(0.0..=f32::from(c.cooldown)).contains(&self.cooldown)
        {
            return Self::default();
        }
        self
    }
    fn moving(&self) -> bool {
        self.direction != IVec2::ZERO
    }
    fn launch(&mut self, c: Controls, direction: IVec2) {
        if c.dodge.is_some() && self.cooldown == 0. && direction != IVec2::ZERO {
            self.direction = direction;
            self.elapsed = 0.;
            self.cooldown = c.cooldown.into();
        }
    }

    /// Interpolate total distance, then difference successive pixel positions.
    /// This keeps diagonal and fractional time steps independent of rounding.
    pub(super) fn step(&mut self, c: Controls, dt: f32) -> Option<(IVec2, i32)> {
        if !self.moving() {
            return None;
        }
        let dir = self.direction;
        let length = dir.as_vec2().length();
        let duration = f32::from(c.duration);
        let at = |t: f32| {
            let x = (t / duration).min(1.);
            (f32::from(c.distance) * x * (1.5 - 0.5 * x) / length).round() as i32
        };
        let before = at(self.elapsed);
        self.elapsed = (self.elapsed + dt.max(0.)).min(duration);
        if self.elapsed >= duration {
            self.direction = IVec2::ZERO;
        }
        Some((dir, at(self.elapsed) - before))
    }
    pub(super) fn stop(&mut self, moved: bool, c: Controls) {
        self.direction = IVec2::ZERO;
        if !moved && self.cooldown == f32::from(c.cooldown) {
            self.cooldown = 0.;
        }
    }
    pub(super) fn lift(&self, c: Controls) -> i32 {
        if !self.moving() {
            return 0;
        }
        let t = self.elapsed / f32::from(c.duration);
        (16. * t * (1. - t)).round() as i32
    }
}

impl GameState {
    pub fn set_controls(&mut self, controls: Controls) {
        self.runtime.controls = controls;
        self.runtime.dodge = Dodge::default();
    }
    pub fn controls(&self) -> Controls {
        self.runtime.controls
    }
    pub(crate) fn saved_dodge(&self) -> Option<Dodge> {
        self.runtime.dodge.saved()
    }

    pub(super) fn begin_actions(&mut self, dt: f32) {
        let player = self.world.entity_manager.get_player().filter(|player| {
            let movement = self.world.entity_manager.movement(player.id);
            player.active
                && movement.is_some_and(|m| m.can_move)
                && player.effective_movement_profile(movement) == MovementProfile::PlayerWasd
        });
        let facing = player
            .and_then(|actor| actor.rendering.animation_controller.as_ref())
            .map(|anim| Self::facing_from_animation_state(anim.current_clip_state).to_ivec2());
        self.runtime.begin_actions(dt, player.is_some(), facing);
    }
}

impl RuntimeState {
    /// Retain the facing on the final tick, after step() has ended travel but
    /// before the tile transition pass consumes the swept path.
    pub(super) fn holding_aim(&self) -> bool {
        self.controls.backstep && (self.dodge.moving() || !self.dodge_path.is_empty())
    }
    fn begin_actions(&mut self, dt: f32, enabled: bool, facing: Option<IVec2>) {
        let profile = MovementProfile::PlayerWasd;
        let input = &mut self.input;
        input.secondary_press = false;
        if dt <= 0. {
            return;
        }
        self.dodge.cooldown = (self.dodge.cooldown - dt).max(0.);
        let trying = input.consume(profile, InputAction::Dodge);
        if trying && enabled {
            let direction = if self.controls.backstep {
                -facing.unwrap_or_default()
            } else {
                MovementService::movement_delta_from_keys(&input.held_keys_for_profile(profile))
            };
            self.dodge.launch(self.controls, direction);
        }
        let secondary = input.consume(profile, InputAction::Secondary);
        if self.dodge.moving() {
            input.consume(profile, InputAction::Primary);
        } else {
            input.secondary_press = secondary && enabled && self.controls.secondary.is_some();
        }
    }
}
