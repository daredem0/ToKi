//! Scene-local weather and daylight. Both preview and gameplay use the visual tick.
mod ambient;
mod daylight;
pub use daylight::{daylight_at, DayPart, Daylight};

use crate::{
    atmosphere::{Atmosphere, AtmosphereCommand, AtmosphereFrame, AtmosphereState},
    lighting::{LightingPreferences, Limits, SceneLighting, Style, Weather},
};
use ambient::AmbientState;

#[derive(Debug, Clone, Default)]
pub(crate) struct EnvironmentState {
    pub atmosphere: Option<Box<AtmosphereState>>,
    preset: Option<(Style, Weather)>,
    pub ambient: AmbientState,
}

pub(crate) struct EnvironmentView<'a> {
    pub scene: &'a SceneLighting,
    pub project_style: Style,
    pub tick: u32,
    pub lit: bool,
    pub prefs: &'a LightingPreferences,
    pub limits: Limits,
    pub width: u32,
}

pub(crate) struct EnvironmentFrame {
    pub style: Style,
    pub ambient: [f32; 3],
    pub weather: Weather,
    pub atmosphere: AtmosphereFrame,
}

impl EnvironmentState {
    pub fn advance(&mut self) {
        if let Some(state) = &mut self.atmosphere {
            state.advance();
        }
    }

    /// The weather source is selected once. A scene can use either its legacy
    /// lighting preset or independent layers, never both in the same frame.
    pub fn sample(&self, view: EnvironmentView<'_>) -> EnvironmentFrame {
        let scene = view.scene;
        let (style, legacy) = self
            .preset
            .unwrap_or((scene.style.unwrap_or(view.project_style), scene.weather));
        let ambient = self.ambient.sample(scene, style, view.tick, view.lit);
        let (weather, atmosphere) = match &self.atmosphere {
            _ if view.limits.effects == 0. => (Weather::Clear, AtmosphereFrame::default()),
            Some(state) => (
                Weather::Clear,
                state.frame(view.prefs, view.limits, view.width),
            ),
            None => (legacy, AtmosphereFrame::default()),
        };
        EnvironmentFrame {
            style,
            ambient,
            weather,
            atmosphere,
        }
    }

    pub fn new(daylight: Option<Daylight>, weather: Option<Atmosphere>) -> Self {
        Self {
            ambient: AmbientState::new(daylight),
            atmosphere: weather.map(AtmosphereState::new).map(Box::new),
            preset: None,
        }
    }

    pub fn apply(&mut self, command: AtmosphereCommand, scene: &SceneLighting, tick: u32) -> bool {
        use AtmosphereCommand::*;
        match command {
            SetTime { time, fade_ticks } => {
                self.ambient.set_time(Some(time), fade_ticks, scene, tick)
            }
            ResetTime { fade_ticks } => self.ambient.set_time(None, fade_ticks, scene, tick),
            _ => {
                let weather = self.preset.map_or(scene.weather, |(_, w)| w);
                let state = self.atmosphere.get_or_insert_with(|| {
                    Box::new(AtmosphereState::new(Atmosphere::from_weather(weather)))
                });
                return state.apply(command);
            }
        }
        true
    }

    pub fn set_preset(&mut self, style: Style, weather: Weather) {
        self.preset = Some((style, weather));
        self.ambient.change_style();
        if let Some(state) = &mut self.atmosphere {
            state.preset(weather);
        }
    }
}
