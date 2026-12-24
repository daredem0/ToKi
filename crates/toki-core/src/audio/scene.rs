//! Continuous sound bindings. Positions resolve afresh each tick, without storing voices.
use super::{full_gain, valid_id, CueId, EntityId, LoopLayer};
use glam::IVec2;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SceneAudio {
    pub emitters: Vec<Emitter>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Emitter {
    pub id: String,
    pub cue: CueId,
    #[serde(default = "full_gain")]
    pub gain: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<IVec2>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity: Option<EntityId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub while_flag: Option<String>,
}

impl SceneAudio {
    pub fn is_empty(&self) -> bool {
        self.emitters.is_empty()
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        let mut ids = std::collections::HashSet::new();
        for e in &self.emitters {
            if !valid_id(&e.id) || !ids.insert(&e.id) {
                return Err("use a unique emitter ID");
            }
            if !valid_id(&e.cue) || e.gain > 100 {
                return Err("choose a cue and gain between 0 and 100");
            }
            if e.entity.is_some() && e.position.is_some() {
                return Err("choose a position or an entity for an emitter");
            }
            if e.while_flag.as_ref().is_some_and(|s| s.trim().is_empty()) {
                return Err("choose a flag name or remove the condition");
            }
        }
        Ok(())
    }

    pub fn layers(
        &self,
        locate: impl Fn(EntityId) -> Option<IVec2>,
        flag: impl Fn(&str) -> bool,
    ) -> Vec<LoopLayer> {
        self.emitters
            .iter()
            .filter_map(|e| {
                if e.gain == 0 || e.while_flag.as_deref().is_some_and(|key| !flag(key)) {
                    return None;
                }
                let position = match e.entity {
                    Some(id) => Some(locate(id)?),
                    None => e.position,
                };
                Some(LoopLayer {
                    slot: format!("scene/{}", e.id),
                    cue: e.cue.clone(),
                    gain: f32::from(e.gain) / 100.,
                    position,
                })
            })
            .collect()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WeatherAudio {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rain: Option<CueId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heavy_rain: Option<CueId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wind: Option<CueId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gust: Option<CueId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thunder: Option<CueId>,
}

impl WeatherAudio {
    pub fn bindings(&self) -> impl Iterator<Item = (&'static str, &CueId, super::CueKind)> {
        use super::CueKind::*;
        [
            ("rain", &self.rain, Loop),
            ("heavy_rain", &self.heavy_rain, Loop),
            ("wind", &self.wind, Loop),
            ("gust", &self.gust, Loop),
            ("thunder", &self.thunder, OneShot),
        ]
        .into_iter()
        .filter_map(|(name, cue, kind)| Some((name, cue.as_ref()?, kind)))
    }
}
