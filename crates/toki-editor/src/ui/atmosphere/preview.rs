use super::*;
use toki_core::lighting::{LightCommand, LightingPreferences, SceneLighting, VisualState};

pub(super) const GUST: AtmosphereCommand = AtmosphereCommand::Gust {
    strength: 65,
    ticks: 84,
};
const LOOP: u32 = 3600;
const CHECKPOINT: u32 = 600;

#[derive(Clone, PartialEq)]
enum Action {
    Effect(LightCommand, [i32; 2]),
    Environment(AtmosphereCommand),
}

#[derive(Default)]
pub(crate) struct Cache {
    data: Option<Atmosphere>,
    daylight: Option<Daylight>,
    lighting: Option<SceneLighting>,
    commands: Vec<(u32, Action)>,
    state: VisualState,
    checkpoints: Vec<VisualState>,
}

impl Cache {
    pub(crate) fn sample(
        &mut self,
        tick: u32,
        panel: &Panel,
        scene: &Scene,
        lighting: Option<&SceneLighting>,
        effect: Option<(LightCommand, [i32; 2])>,
    ) -> &VisualState {
        let data = panel.preview_data(scene);
        let mut daylight = scene.daylight;
        let mut commands = vec![];
        if let Some((cmd, origin)) = effect {
            commands.push((0, Action::Effect(cmd, origin)));
        }
        if panel.previewing(scene) {
            daylight = panel.preview_day.or(daylight);
            commands.extend(
                panel
                    .commands
                    .iter()
                    .map(|&(at, c)| (at, Action::Environment(c))),
            );
        }
        let lighting = lighting.filter(|_| !commands.is_empty());
        if panel.previewing(scene) && tick >= self.state.tick {
            self.adjust_wind(data);
        }
        if self.data.as_ref() != data
            || self.commands != commands
            || self.daylight != daylight
            || self.lighting.as_ref() != lighting
        {
            self.data = data.cloned();
            self.daylight = daylight;
            self.commands = commands;
            self.lighting = lighting.cloned();
            self.checkpoints.clear();
            self.restart();
        }
        self.seek(tick);
        &self.state
    }

    // Keep past travel while dragging. A backward seek starts a fresh
    // simulation with the final authored speed.
    fn adjust_wind(&mut self, data: Option<&Atmosphere>) {
        let Some((before, after)) = self.data.as_mut().zip(data) else {
            return;
        };
        if before.wind.strength == after.wind.strength && before.wind.enabled == after.wind.enabled
        {
            return;
        }
        before.wind.strength = after.wind.strength;
        before.wind.enabled = after.wind.enabled;
        self.state.apply_atmosphere(
            AtmosphereCommand::Set {
                channel: Channel::Wind,
                intensity: Some(after.wind.strength),
                enabled: Some(after.wind.enabled),
                fade_ticks: 0,
            },
            Weather::Clear,
        );
        self.checkpoints.clear();
    }

    fn seek(&mut self, tick: u32) {
        if self.data.is_none() && self.commands.is_empty() {
            self.state.tick = tick;
            return;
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
    }

    fn restart(&mut self) {
        self.state = VisualState::from_environment(self.daylight, self.data.clone());
        self.on_tick();
    }
    fn on_tick(&mut self) {
        let tick = self.state.tick;
        for (_, cmd) in self.commands.iter().filter(|(at, _)| *at == tick) {
            let fallback = SceneLighting::default();
            let lighting = self.lighting.as_ref().unwrap_or(&fallback);
            match cmd {
                Action::Effect(cmd, pos) => self.state.apply(cmd, None, *pos, lighting),
                Action::Environment(cmd) => self.state.apply_environment(*cmd, lighting),
            }
        }
        // Never replay audio when scrubbing across a strike.
        self.state.take_thunder();
        if tick == self.checkpoints.len() as u32 * CHECKPOINT && tick < LOOP {
            self.checkpoints.push(self.state.clone());
        }
    }
    pub(super) fn wind_history(&self) -> Vec<f32> {
        self.state.wind_history()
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
            let solo_hidden = self.solo.is_some_and(|s| {
                ch != s
                    && ch != Channel::Wind
                    && !matches!(
                        (s, ch),
                        (Channel::Thunder, Channel::Lightning)
                            | (Channel::Lightning, Channel::Thunder)
                    )
            });
            prefs.suppressed[ch as usize] = self.clear || solo_hidden || self.muted[ch as usize];
        }
        self.tick
    }

    pub(super) fn test_command(&mut self, cmd: AtmosphereCommand) {
        if self.tick + 180 >= LOOP {
            self.tick = 0;
        }
        self.commands.push((self.tick, cmd));
        self.playing = true;
        self.start = None;
    }

    pub(super) fn playback(&mut self, ui: &mut egui::Ui, data: &Atmosphere) {
        ui.horizontal_wrapped(|ui| {
            if ui.toggle_value(&mut self.playing, "Play").changed() {
                self.start = None;
            }
            if ui.button("+1").clicked() {
                self.tick = (self.tick + 1) % LOOP;
                self.playing = false;
            }
            if ui
                .add_enabled(
                    data.wind.enabled && !data.disabled,
                    egui::Button::new("Test gust"),
                )
                .clicked()
            {
                self.test_command(GUST);
            }
            ui.toggle_value(&mut self.clear, "Clear preview")
                .on_hover_text("Hide weather in the preview only");
            if !self.commands.is_empty() && ui.button("Clear tests").clicked() {
                self.commands.clear();
            }
        });
        if ui
            .add(egui::Slider::new(&mut self.tick, 0..=LOOP - 1).text("Preview tick"))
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
