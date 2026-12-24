use super::{flow::PIXELS_PER_UNIT, AtmosphereState, Channel};
use crate::lighting::{Color, LightingPreferences, Limits};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RainFrame {
    pub density: f32,
    pub tint: Color,
    /// Cumulative world pixels, kept precise until each layer wraps independently.
    pub travel: f64,
    pub speed: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FogFrame {
    pub color: Color,
    pub density: f32,
    pub travel: [f32; 2],
    pub top: f32,
    pub height: f32,
    pub edge_fade: f32,
    pub ground: f32,
    pub breakup: f32,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct AtmosphereFrame {
    pub clouds: Option<super::CloudFrame>,
    pub flash: Option<super::Flash>,
    pub rain: Option<RainFrame>,
    pub fog: Option<FogFrame>,
    pub lightning: f32,
    pub particles: Vec<super::Particle>,
}

impl AtmosphereFrame {
    pub fn is_empty(&self) -> bool {
        !self.has_overlay() && self.lightning == 0.
    }

    /// Lightning contributes light samples only during an actual strike.
    pub(crate) fn has_overlay(&self) -> bool {
        self.flash.is_some()
            || self.clouds.is_some()
            || self.rain.is_some()
            || self.fog.is_some()
            || !self.particles.is_empty()
    }
}

pub(super) fn percent(value: u8) -> f32 {
    f32::from(value) / 100.
}

impl AtmosphereState {
    pub(crate) fn frame(
        &self,
        prefs: &LightingPreferences,
        limits: Limits,
        width: u32,
    ) -> AtmosphereFrame {
        let level = |ch| {
            if prefs.suppressed[ch as usize] {
                0.
            } else {
                self.level(ch)
            }
        };
        let response = |value| {
            if self.sampled_flow(prefs).is_none() {
                0.
            } else {
                percent(value) * PIXELS_PER_UNIT
            }
        };
        let rain = &self.settings.rain;
        let fog = &self.settings.fog;
        let density = level(Channel::Rain) * percent(prefs.particles.min(100));
        let wind = response(rain.wind_response);
        let clouds = &self.settings.clouds;
        let cover = level(Channel::Clouds);
        let lightning = if limits.reduce_flashes {
            0.
        } else {
            level(Channel::Lightning)
        };
        let clouds = (cover > 0.).then(|| super::CloudFrame {
            cover,
            shadow: percent(clouds.shadow),
            softness: percent(clouds.softness),
            sky: clouds.sky,
            seed: self.settings.seed,
            travel: self.sampled_flow(prefs).map_or(0., |flow| {
                flow.cloud_x() * f64::from(percent(clouds.wind_response))
            }),
        });
        AtmosphereFrame {
            clouds,
            flash: if self.thunder_enabled() && !prefs.suppressed[Channel::Thunder as usize] {
                self.storm
                    .as_ref()
                    .and_then(|s| s.sample(lightning, width, clouds.and_then(|c| c.sky)))
            } else {
                None
            },
            rain: (density > 0.).then(|| RainFrame {
                density,
                tint: rain.tint,
                travel: self.flow.rain_x() * f64::from(wind),
                speed: if level(Channel::Wind) > 0. {
                    self.flow.rain_speed() * wind
                } else {
                    0.
                },
            }),
            fog: (level(Channel::Fog) > 0.).then(|| FogFrame {
                color: fog.color,
                density: level(Channel::Fog),
                travel: (self.flow.fog_x() * response(fog.wind_response)).to_array(),
                top: fog.top as f32,
                height: fog.height as f32,
                edge_fade: percent(fog.edge_fade),
                ground: percent(fog.ground),
                breakup: percent(fog.breakup),
            }),
            particles: Vec::new(),
            lightning: if self.storm.is_none() { lightning } else { 0. },
        }
    }
}
