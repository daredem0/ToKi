//! Portable sound recipes and requests. No device, playback state or gameplay RNG.
mod levels;
pub use levels::BusLevels;
mod actor;
pub use actor::{ActorCues, FrameCue, WeaponCues};
mod scene;
use crate::entity::EntityId;
pub use crate::ids::{ClipId, CueGroupId, CueId};
use glam::IVec2;
pub use scene::{Emitter, SceneAudio, WeatherAudio};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bus {
    #[default]
    Effects,
    Combat,
    Environment,
    Ui,
}
impl Bus {
    pub const ALL: [Self; 4] = [Self::Effects, Self::Combat, Self::Environment, Self::Ui];
    pub fn name(self) -> &'static str {
        match self {
            Self::Effects => "effects",
            Self::Combat => "combat",
            Self::Environment => "environment",
            Self::Ui => "ui",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CueKind {
    OneShot,
    Loop,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Selection {
    #[default]
    ShuffleBag,
    Random,
    Sequential,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    #[default]
    Cue,
    Source,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Overflow {
    #[default]
    ReplaceOldest,
    Ignore,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Limit {
    pub scope: Scope,
    pub voices: u8,
    pub overflow: Overflow,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}
impl Default for Limit {
    fn default() -> Self {
        Self {
            scope: Scope::Cue,
            voices: 8,
            overflow: Overflow::ReplaceOldest,
            group: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cue {
    pub version: u8,
    pub id: CueId,
    pub kind: CueKind,
    pub clips: Vec<ClipId>,
    #[serde(default)]
    pub bus: Bus,
    #[serde(default)]
    pub selection: Selection,
    #[serde(default)]
    pub gain_db: i16,
    #[serde(default)]
    pub gain_variation_db: u8,
    #[serde(default)]
    pub pitch_cents: [i16; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius_px: Option<u32>,
    #[serde(default)]
    pub cooldown_ticks: u16,
    #[serde(default)]
    pub limit: Limit,
    #[serde(default = "normal_priority")]
    pub priority: u8,
    #[serde(default = "default_fade")]
    pub fade_ms: u16,
}

fn normal_priority() -> u8 {
    50
}
fn default_fade() -> u16 {
    150
}

impl Cue {
    pub fn new(id: CueId, kind: CueKind, clips: Vec<ClipId>) -> Self {
        Self {
            version: 1,
            id,
            kind,
            clips,
            bus: Bus::default(),
            selection: Selection::default(),
            gain_db: 0,
            gain_variation_db: 0,
            pitch_cents: [0, 0],
            radius_px: None,
            cooldown_ticks: 0,
            limit: Limit::default(),
            priority: normal_priority(),
            fade_ms: default_fade(),
        }
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        if self.version != 1 {
            return Err("unsupported cue version");
        }
        if !valid_id(&self.id) {
            return Err("use a cue ID with 1–96 letters, digits, underscores or hyphens");
        }
        if self.clips.is_empty()
            || self.clips.len() > 64
            || self.clips.iter().enumerate().any(|(i, c)| {
                c.trim().is_empty() || c.contains(['/', '\\']) || self.clips[..i].contains(c)
            })
        {
            return Err("choose 1–64 distinct clip names from audio/sfx");
        }
        let [lo, hi] = self.pitch_cents;
        if lo > hi || lo < -1200 || hi > 1200 {
            return Err("pitch must increase within ±1200 cents");
        }
        if !(-60..=12).contains(&self.gain_db) || self.gain_variation_db > 12 || self.priority > 100
        {
            return Err("use gain −60 to +12 dB, variation 0–12 dB and priority 0–100");
        }
        if !(1..=64).contains(&self.limit.voices)
            || self.limit.group.as_deref().is_some_and(|g| !valid_id(g))
        {
            return Err("use 1–64 voices and a valid optional group ID");
        }
        if self.radius_px == Some(0) {
            return Err("a spatial cue requires a positive radius");
        }
        Ok(())
    }
}

pub fn valid_id(s: &str) -> bool {
    (1..=96).contains(&s.len())
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
}

/// Snapshot the source before damage, teleport or despawn can remove it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CueRequest {
    pub cancel_group: Option<CueGroupId>,
    pub cue: CueId,
    pub source: Option<EntityId>,
    pub position: Option<IVec2>,
    pub gain: u8,
    pub delay_ticks: u16,
}

impl CueRequest {
    pub fn global(cue: impl Into<CueId>) -> Self {
        Self {
            cue: cue.into(),
            cancel_group: None,
            source: None,
            position: None,
            gain: 100,
            delay_ticks: 0,
        }
    }
    pub fn at(mut self, source: EntityId, position: IVec2) -> Self {
        self.source = Some(source);
        self.position = Some(position);
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LoopLayer {
    pub slot: String,
    pub cue: CueId,
    pub gain: f32,
    pub position: Option<IVec2>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayCue {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cancel_group: Option<CueGroupId>,
    pub cue: CueId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<crate::rules::RuleTarget>,
    #[serde(default = "full_gain")]
    pub gain: u8,
    #[serde(default)]
    pub delay_ticks: u16,
}

fn full_gain() -> u8 {
    100
}

impl Default for PlayCue {
    fn default() -> Self {
        Self {
            cue: CueId::default(),
            cancel_group: None,
            target: None,
            gain: 100,
            delay_ticks: 0,
        }
    }
}
