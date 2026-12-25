//! An optional fixed-camera sequence using ordinary animated scenes and frame rules.
use crate::{Scene, SceneId};
use glam::IVec2;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shot {
    pub at_tick: u32,
    /// Top left of the visible frame in world pixels.
    pub camera_origin: IVec2,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Presentation {
    /// Hold the first shot until the player closes this menu.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry_menu: Option<String>,
    pub duration_ticks: u32,
    pub skip_hold_ticks: u32,
    pub next_scene: SceneId,
    pub spawn_point_id: String,
    pub shots: Vec<Shot>,
}

#[derive(Debug, Error)]
pub enum PresentationError {
    #[error("presentation entry menu needs a screen ID")]
    EmptyMenu,
    #[error("presentation duration and skip hold must be positive")]
    ZeroDuration,
    #[error("presentation needs a shot at tick zero")]
    NoOpener,
    #[error("presentation shots must be ordered, before the end and at nonnegative coordinates")]
    InvalidShot,
    #[error("presentation needs a different destination scene and a spawn point")]
    InvalidDestination,
    #[error("presentation destination '{0}' is missing")]
    MissingScene(SceneId),
    #[error("presentation spawn point '{1}' is missing from '{0}'")]
    MissingAnchor(SceneId, String),
}

impl Presentation {
    pub fn validate(&self, source: &str) -> Result<(), PresentationError> {
        if self
            .entry_menu
            .as_ref()
            .is_some_and(|id| id.trim().is_empty())
        {
            return Err(PresentationError::EmptyMenu);
        }
        if self.duration_ticks == 0 || self.skip_hold_ticks == 0 {
            return Err(PresentationError::ZeroDuration);
        }
        if self.shots.first().map(|s| s.at_tick) != Some(0) {
            return Err(PresentationError::NoOpener);
        }
        if self
            .shots
            .iter()
            .any(|shot| shot.at_tick >= self.duration_ticks || shot.camera_origin.min_element() < 0)
            || self.shots.windows(2).any(|s| s[0].at_tick >= s[1].at_tick)
        {
            return Err(PresentationError::InvalidShot);
        }
        if self.next_scene.as_str().trim().is_empty()
            || self.next_scene.as_str() == source
            || self.spawn_point_id.trim().is_empty()
        {
            return Err(PresentationError::InvalidDestination);
        }
        Ok(())
    }

    pub fn validate_destination(&self, scene: Option<&Scene>) -> Result<(), PresentationError> {
        let target = scene
            .filter(|s| s.name == self.next_scene.as_str())
            .ok_or_else(|| PresentationError::MissingScene(self.next_scene.clone()))?;
        if target.get_anchor(&self.spawn_point_id).is_none() {
            return Err(PresentationError::MissingAnchor(
                self.next_scene.clone(),
                self.spawn_point_id.clone(),
            ));
        }
        Ok(())
    }

    pub fn camera_at(&self, tick: u32) -> IVec2 {
        self.shots
            .iter()
            .rev()
            .find(|shot| tick >= shot.at_tick)
            .map_or(IVec2::ZERO, |shot| shot.camera_origin)
    }
}

/// A read-only view of playback. The simulation owns both clocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PresentationFrame {
    pub camera_origin: IVec2,
    pub held_ticks: u32,
    pub skip_hold_ticks: u32,
}
