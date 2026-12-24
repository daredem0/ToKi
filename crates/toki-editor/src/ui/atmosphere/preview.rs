use super::*;
use toki_core::lighting::{LightCommand, LightingPreferences, SceneLighting, VisualState};

pub(super) const GUST: AtmosphereCommand = AtmosphereCommand::Gust {
    strength: 65,
    ticks: 84,
};
const LOOP: u32 = 3600;
const CHECKPOINT: u32 = 600;

type Effect = (LightCommand, [i32; 2]);

/// Only the editor owns checkpoints. Actual stepping and command semantics
/// come from the same visual clock that drives the game.
#[derive(Default)]
pub(crate) struct Cache {
    data: Option<Atmosphere>,
    effect: Option<Effect>,
    lighting: Option<SceneLighting>,
    gust: Option<u32>,
    state: VisualState,
    checkpoints: Vec<VisualState>,
}

impl Cache {
    pub(crate) fn sample(
        &mut self,
        tick: u32,
        data: Option<&Atmosphere>,
        lighting: Option<&SceneLighting>,
        effect: Option<Effect>,
        gust: Option<u32>,
    ) -> &VisualState {
        let lighting = lighting.filter(|_| effect.is_some());
        if self.data.as_ref() != data
            || self.effect != effect
            || self.lighting.as_ref() != lighting
            || self.gust != gust
        {
            self.data = data.cloned();
            self.effect = effect;
            self.lighting = lighting.cloned();
            self.gust = gust;
            self.checkpoints.clear();
            self.restart();
        }
        if self.data.is_none() && self.effect.is_none() {
            self.state.tick = tick;
            return &self.state;
        }
        if tick < self.state.tick {
            let checkpoint = (tick / CHECKPOINT) as usize;
            if let Some(state) = self.checkpoints.get(checkpoint) {
                self.state = state.clone();
            } else {
                self.restart();
            }
        }
        while self.state.tick < tick {
            self.state.advance(|_| true);
            self.on_tick();
        }
        &self.state
    }

    fn restart(&mut self) {
        self.state = VisualState::default();
        if let Some(data) = &self.data {
            self.state.set_atmosphere(data.clone());
        }
        if let Some((cmd, origin)) = &self.effect {
            self.state.apply(
                cmd,
                None,
                *origin,
                self.lighting.as_ref().unwrap_or(&SceneLighting::default()),
            );
        }
        self.on_tick();
    }

    fn on_tick(&mut self) {
        if self.gust == Some(self.state.tick) {
            self.state.apply_atmosphere(GUST, Weather::Clear);
        }
        if self.state.tick == self.checkpoints.len() as u32 * CHECKPOINT && self.state.tick < LOOP {
            self.checkpoints.push(self.state.clone());
        }
    }
}

impl Panel {
    fn previewing(&self, scene: &Scene) -> bool {
        self.open && self.room == scene.name
    }

    pub(crate) fn preview_data<'a>(&'a self, scene: &'a Scene) -> Option<&'a Atmosphere> {
        if self.previewing(scene) {
            if let Some(draft) = &self.draft {
                return Some(draft);
            }
        }
        scene.atmosphere.as_ref()
    }

    pub(crate) fn test_gust(&self, scene: &Scene) -> Option<u32> {
        self.gust.filter(|_| self.previewing(scene))
    }

    pub(crate) fn preview_tick(
        &self,
        scene: &Scene,
        other: u32,
        prefs: &mut LightingPreferences,
    ) -> u32 {
        if !self.previewing(scene) {
            return other;
        }
        for ch in Channel::ALL {
            let solo_hidden = self.solo.is_some_and(|s| ch != s && ch != Channel::Wind);
            prefs.suppressed[ch as usize] = solo_hidden || self.muted[ch as usize];
        }
        self.tick
    }

    pub(super) fn playback(&mut self, ui: &mut egui::Ui, data: &Atmosphere) {
        ui.horizontal(|ui| {
            if ui.toggle_value(&mut self.playing, "Play").changed() {
                self.start = None;
            }
            if ui.button("+1").clicked() {
                self.tick = (self.tick + 1) % LOOP;
                self.playing = false;
            }
            if ui
                .add_enabled(data.wind.enabled, egui::Button::new("Test gust"))
                .on_disabled_hover_text("Switch wind on first")
                .clicked()
            {
                if self.tick + 180 >= LOOP {
                    self.tick = 0;
                }
                self.gust = Some(self.tick);
                self.start = None;
                self.playing = true;
            }
            if self.gust.is_some() && ui.button("Clear gust").clicked() {
                self.gust = None;
            }
        });
        if ui
            .add(egui::Slider::new(&mut self.tick, 0..=LOOP - 1).text("Tick"))
            .changed()
        {
            self.playing = false;
        }
        if self.playing {
            let now = ui.input(|i| i.time);
            let start = self.start.get_or_insert(now - f64::from(self.tick) / 60.);
            self.tick = (((now - *start) * 60.) as u32) % LOOP;
            ui.ctx().request_repaint();
        }
        ui.small("Playback, solo and mute only affect this preview.");
    }
}
