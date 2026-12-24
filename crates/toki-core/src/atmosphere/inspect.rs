//! Read-only playtest diagnostics. These never enter the gameplay replay snapshot.
use super::{AtmosphereState, Channel};
use crate::lighting::{LightingPreferences, Limits};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HiddenBy {
    Scene,
    Rule,
    Player,
    Quality,
    Effects,
    Particles,
    ReducedFlashes,
    ColdEmbers,
    NoSound,
    ThunderOff,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelStatus {
    pub channel: Channel,
    pub percent: u8,
    pub reason: Option<HiddenBy>,
}

impl AtmosphereState {
    pub(crate) fn inspect(
        &self,
        prefs: &LightingPreferences,
        limits: Option<Limits>,
    ) -> Vec<ChannelStatus> {
        Channel::ALL
            .into_iter()
            .map(|channel| ChannelStatus {
                channel,
                percent: (self.level(channel) * 100.).round() as u8,
                reason: self.hidden_by(channel, prefs, limits),
            })
            .collect()
    }

    fn hidden_by(
        &self,
        ch: Channel,
        prefs: &LightingPreferences,
        limits: Option<Limits>,
    ) -> Option<HiddenBy> {
        if matches!(ch, Channel::Lightning | Channel::Rumble) && self.storm.is_some() {
            if !self.thunder_enabled() {
                return Some(HiddenBy::ThunderOff);
            }
            if prefs.suppressed[Channel::Thunder as usize] {
                return Some(HiddenBy::Player);
            }
        }
        if ch == Channel::Rumble
            && self.storm.is_some()
            && self.settings.storm.is_none()
            && self.settings.audio.thunder.is_none()
        {
            return Some(HiddenBy::NoSound);
        }
        if self.level(ch) <= 0. && !(ch == Channel::Thunder && self.thunder_enabled()) {
            return Some(if self.overridden(ch) {
                HiddenBy::Rule
            } else {
                HiddenBy::Scene
            });
        }
        if ch == Channel::Rumble {
            if prefs.suppressed[ch as usize] {
                return Some(HiddenBy::Player);
            }
            if self.settings.audio.thunder.is_some() {
                return None;
            }
            return self
                .settings
                .storm
                .as_ref()
                .is_none_or(|s| s.sounds.is_empty())
                .then_some(HiddenBy::NoSound);
        }
        let Some(limits) = limits else {
            return Some(HiddenBy::Quality);
        };
        if limits.effects == 0. {
            return Some(HiddenBy::Effects);
        }
        if prefs.suppressed[ch as usize] {
            return Some(HiddenBy::Player);
        }
        match ch {
            Channel::Leaves | Channel::Embers | Channel::Rain if limits.particles == 0 => {
                Some(HiddenBy::Particles)
            }
            Channel::Embers if self.settings.embers.heat == 0 => Some(HiddenBy::ColdEmbers),
            Channel::Lightning if limits.reduce_flashes => Some(HiddenBy::ReducedFlashes),
            _ => None,
        }
    }
}
