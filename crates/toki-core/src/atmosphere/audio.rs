//! Audio reads the integrated flow and envelope levels. No draw work or extra RNG.
use super::{smooth, AtmosphereState, Channel};
use crate::{
    audio::{CueId, LoopLayer},
    lighting::LightingPreferences,
};
use glam::IVec2;

impl AtmosphereState {
    pub(crate) fn audio_layers(
        &self,
        listener: Option<IVec2>,
        prefs: &LightingPreferences,
    ) -> Vec<LoopLayer> {
        let settings = &self.settings.audio;
        let mut layers = Vec::new();
        let mut push = |slot: &str, cue: &Option<CueId>, gain: f32| {
            if let Some(cue) = cue.as_ref().filter(|_| gain > 0.001) {
                layers.push(LoopLayer {
                    slot: slot.into(),
                    cue: cue.clone(),
                    gain,
                    position: None,
                });
            }
        };
        if !prefs.suppressed[Channel::Rain as usize] {
            let rain = self.level(Channel::Rain);
            let heavy = if settings.heavy_rain.is_some() {
                smooth((rain - 0.35) / 0.55)
            } else {
                0.
            };
            push("weather/rain", &settings.rain, (rain * (1. - heavy)).sqrt());
            push(
                "weather/heavy_rain",
                &settings.heavy_rain,
                (rain * heavy).sqrt(),
            );
        }
        let wind = self.level(Channel::Wind);
        if wind > 0.
            && !prefs.suppressed[Channel::Wind as usize]
            && (settings.wind.is_some() || settings.gust.is_some())
        {
            let speed = self.flow.mean_speed();
            let shelter = self.exposure(listener);
            let base = (0.60 * wind + 0.40 * smooth(speed / 12.)).min(1.);
            push("weather/wind", &settings.wind, base * shelter);
            push(
                "weather/gust",
                &settings.gust,
                smooth((speed - 4.) / 19.) * shelter,
            );
        }
        layers
    }

    // Give the listener in a windbreak a softer sound, independent of particle count.
    fn exposure(&self, listener: Option<IVec2>) -> f32 {
        let Some(p) = listener else { return 1. };
        self.settings
            .wind
            .windbreaks
            .iter()
            .map(|r| {
                let center = glam::Vec2::from(r.position.map(|x| x as f32));
                let size = glam::Vec2::from(r.size.map(|x| x as f32));
                let offset = (p.as_vec2() - center - size * 0.5).abs() - size * 0.5;
                0.45 + 0.55 * smooth(offset.max_element() / 24.)
            })
            .fold(1., f32::min)
    }
}
