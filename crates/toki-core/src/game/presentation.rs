use super::{GameState, SceneSystem};
use crate::{presentation::PresentationFrame, SceneSwitchRequest};

/// A scene visit already has a visual clock. Only the skip gesture and completion
/// latch need extra state. They are discarded on every load and transition.
#[derive(Debug, Default)]
pub(super) struct Playback {
    pressed: bool,
    held_ticks: u32,
    finished: bool,
}

impl GameState {
    pub fn is_presenting(&self) -> bool {
        SceneSystem::active_scene(self).is_some_and(|scene| scene.presentation.is_some())
    }

    pub fn presentation_frame(&self) -> Option<PresentationFrame> {
        let sequence = SceneSystem::active_scene(self)?.presentation.as_ref()?;
        Some(PresentationFrame {
            camera_origin: sequence.camera_at(self.visual_tick()),
            held_ticks: self.runtime.playback.held_ticks,
            skip_hold_ticks: sequence.skip_hold_ticks,
        })
    }

    pub fn presentation_menu(&self) -> Option<&str> {
        SceneSystem::active_scene(self)?
            .presentation
            .as_ref()?
            .entry_menu
            .as_deref()
    }

    pub fn hold_presentation_skip(&mut self, pressed: bool) {
        self.runtime.playback.pressed = pressed;
        if !pressed {
            self.runtime.playback.held_ticks = 0;
        }
    }

    pub(super) fn advance_presentation(&mut self) -> Option<SceneSwitchRequest> {
        let sequence = self
            .scene
            .scene_manager
            .active_scene()?
            .presentation
            .as_ref()?;
        let playback = &mut self.runtime.playback;
        if playback.finished {
            return None;
        }
        if playback.pressed {
            playback.held_ticks = playback.held_ticks.saturating_add(1);
        }
        if self.runtime.visuals.tick < sequence.duration_ticks
            && playback.held_ticks < sequence.skip_hold_ticks
        {
            return None;
        }
        playback.finished = true;
        Some(SceneSwitchRequest {
            scene_name: sequence.next_scene.clone(),
            spawn_point_id: sequence.spawn_point_id.clone(),
            transition: None,
            duration_ms: Some(0),
        })
    }
}
