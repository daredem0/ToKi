mod action;
pub(crate) use action::{action, default_command, summary};

fn choice<T: Copy + PartialEq + std::fmt::Debug>(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut T,
    options: &[T],
) {
    egui::ComboBox::from_label(label)
        .selected_text(format!("{value:?}"))
        .show_ui(ui, |ui| {
            for &option in options {
                ui.selectable_value(value, option, format!("{option:?}"));
            }
        });
}
#[cfg(test)]
mod tests;

mod controls;
mod daylight;
mod presets;
mod sound;
use daylight::commit_daylight;
use toki_core::environment::Daylight;
mod drag;
mod preview;

use super::{undo_redo::EditorCommand, EditorUI};
use crate::{editor_services::commands, editor_viewport::EditorViewportContext};
use std::cell::RefCell;
use toki_core::{atmosphere::*, lighting::Weather, Scene};

pub(crate) struct Panel {
    pub open: bool,
    pub cache: RefCell<preview::Cache>,
    room: String,
    selected: Channel,
    draft: Option<Atmosphere>,
    converting: bool,
    drag: Option<drag::Drag>,
    drawing: bool,
    region: usize,
    playing: bool,
    start: Option<f64>,
    tick: u32,
    commands: Vec<(u32, AtmosphereCommand)>,
    clear: bool,
    preview_day: Option<Daylight>,
    preview_storm: bool,
    audition: sound::Audition,
    presets: presets::Picker,
    muted: [bool; Channel::ALL.len()],
    solo: Option<Channel>,
}

impl Default for Panel {
    fn default() -> Self {
        Self {
            open: false,
            cache: Default::default(),
            room: String::new(),
            selected: Channel::Wind,
            draft: None,
            converting: false,
            drag: None,
            drawing: false,
            region: 0,
            playing: true,
            start: None,
            tick: 0,
            commands: vec![],
            clear: false,
            preview_day: None,
            preview_storm: false,
            audition: Default::default(),
            presets: Default::default(),
            muted: [false; Channel::ALL.len()],
            solo: None,
        }
    }
}

fn active(editor: &EditorUI) -> Option<&Scene> {
    editor
        .active_scene
        .as_deref()
        .and_then(|name| editor.get_scene(name))
}

fn commit(editor: &mut EditorUI, data: Option<Atmosphere>, clear_weather: bool) {
    let Some(scene) = active(editor) else {
        return;
    };
    if scene.atmosphere == data && !clear_weather {
        return;
    }
    let mut after = scene.clone();
    after.atmosphere = data;
    if let Some(light) = after.lighting.as_mut().filter(|_| clear_weather) {
        light.weather = Weather::Clear;
    }
    commands::execute(
        editor,
        EditorCommand::update_scene(&scene.name, scene.clone(), after),
    );
}

pub(crate) fn interact(
    editor: &mut EditorUI,
    ui: &mut egui::Ui,
    response: &egui::Response,
    ctx: &EditorViewportContext,
    project: Option<&std::path::Path>,
) -> bool {
    if !editor.atmosphere.open {
        return false;
    }
    let mut p = std::mem::take(&mut editor.atmosphere);
    if let Some(scene) = active(editor) {
        if p.room != scene.name {
            p = Panel {
                room: scene.name.clone(),
                open: true,
                ..Default::default()
            };
        }
        p.audition.bind(project);
        let edit = p.window(ui, response, ctx, scene);
        match edit {
            Edit::Save(data, convert) => commit(editor, Some(*data), convert),
            Edit::Remove => commit(editor, None, false),
            Edit::Daylight(day) => commit_daylight(editor, day),
            Edit::Legacy(day_ticks, weather) => {
                let mut after = scene.clone();
                let light = after.lighting.get_or_insert_with(Default::default);
                light.day_ticks = day_ticks;
                light.weather = weather;
                commands::execute(
                    editor,
                    EditorCommand::update_scene(&scene.name, scene.clone(), after),
                );
            }
            Edit::None => {}
        }
    }
    editor.atmosphere = p;
    true
}

enum Edit {
    None,
    Save(Box<Atmosphere>, bool),
    Daylight(Option<Daylight>),
    Legacy(u32, Weather),
    Remove,
}

impl Panel {
    pub fn close(&mut self) {
        if self.open || self.draft.is_some() {
            *self = Self::default();
        }
    }

    pub fn toggle(&mut self) {
        *self = Self {
            open: self.open,
            ..Self::default()
        };
    }

    fn window(
        &mut self,
        ui: &mut egui::Ui,
        response: &egui::Response,
        ctx: &EditorViewportContext,
        scene: &Scene,
    ) -> Edit {
        let weather = scene
            .lighting
            .as_ref()
            .map(|l| l.weather)
            .unwrap_or_default();
        let mut open = true;
        let mut data = self
            .draft
            .take()
            .or_else(|| scene.atmosphere.clone())
            .unwrap_or_default();
        let mut result = Edit::None;
        let legacy = scene.atmosphere.is_none() && weather != Weather::Clear;
        egui::Window::new("Weather & Daylight")
            .default_pos(egui::pos2(ui.ctx().screen_rect().right() - 350., 56.))
            .default_width(318.)
            .default_height((ui.ctx().screen_rect().height() - 134.).clamp(240., 692.))
            .vscroll(true)
            .open(&mut open)
            .show(ui.ctx(), |ui| {
                result = self.contents(ui, scene, &mut data, weather, legacy);
            });
        if !open || matches!(result, Edit::Remove) {
            self.close();
            return result;
        }
        if legacy && !self.converting {
            return result;
        }
        if (self.drawing || self.drag.is_some()) && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.cancel_region(&mut data);
        } else {
            self.pointer(response, ctx, &mut data);
        }
        if legacy || self.preview_storm {
            self.draft = Some(data);
            return result;
        }
        let changed = scene
            .atmosphere
            .as_ref()
            .map_or_else(|| data != Atmosphere::default(), |old| *old != data);
        if changed {
            ui.ctx().request_repaint();
            if self.drag.is_some() || ui.input(|i| i.pointer.primary_down()) {
                self.draft = Some(data);
            } else {
                result = Edit::Save(Box::new(data), false);
            }
        }
        result
    }

    fn contents(
        &mut self,
        ui: &mut egui::Ui,
        scene: &Scene,
        data: &mut Atmosphere,
        weather: Weather,
        legacy: bool,
    ) -> Edit {
        let mut result = self.time_controls(ui, scene);
        ui.separator();
        ui.heading("Weather");
        if let Some(l) = scene
            .lighting
            .as_ref()
            .filter(|_| scene.atmosphere.is_none())
        {
            ui.collapsing("Legacy weather", |ui| {
                let mut preset = l.weather;
                choice(ui, "Preset", &mut preset, Weather::ALL);
                if preset != l.weather {
                    result = Edit::Legacy(l.day_ticks, preset);
                }
            });
        }
        if legacy {
            let edit = self.conversion(ui, weather, data);
            return if matches!(edit, Edit::None) {
                result
            } else {
                edit
            };
        }
        if weather != Weather::Clear {
            ui.colored_label(
                egui::Color32::YELLOW,
                format!("Atmosphere overrides legacy {weather:?}."),
            );
            if ui.button("Clear legacy weather").clicked() {
                result = Edit::Save(Box::new(data.clone()), true);
            }
        }
        if self.preview_storm {
            self.storm_conversion(ui, scene, data);
        }
        self.controls(ui, data);
        if scene.atmosphere.is_some() && ui.button("Remove atmosphere").clicked() {
            return Edit::Remove;
        }
        result
    }

    fn storm_conversion(&mut self, ui: &mut egui::Ui, scene: &Scene, data: &mut Atmosphere) {
        ui.label("Previewing variable storm timing instead of the legacy lightning cycle.");
        if ui.button("Apply storm").clicked() {
            self.preview_storm = false;
        }
        if ui.button("Cancel storm preview").clicked() {
            self.preview_storm = false;
            self.commands.clear();
            *data = scene.atmosphere.clone().unwrap_or_default();
        }
    }

    fn conversion(&mut self, ui: &mut egui::Ui, weather: Weather, data: &mut Atmosphere) -> Edit {
        ui.label(format!("This scene uses legacy {weather:?}. Preview the layers before converting. Undo restores the original weather."));
        if !self.converting {
            if ui.button("Preview conversion").clicked() {
                *data = Atmosphere::from_weather(weather);
                self.converting = true;
            }
            return Edit::None;
        }
        if ui.button("Apply conversion").clicked() {
            self.converting = false;
            return Edit::Save(Box::new(data.clone()), true);
        }
        if ui.button("Cancel preview").clicked() {
            self.converting = false;
            self.drawing = false;
            self.drag = None;
            self.commands.clear();
            return Edit::None;
        }
        self.controls(ui, data);
        Edit::None
    }
}

pub(crate) fn gizmos(editor: &EditorUI, ui: &egui::Ui, ctx: &EditorViewportContext) {
    let p = &editor.atmosphere;
    if !p.open {
        return;
    }
    if let Some(data) = active(editor).and_then(|s| p.preview_data(s)) {
        p.paint_regions(ui, ctx, data);
    }
}

pub(crate) fn summary_row(ui: &mut egui::Ui, editor: &mut EditorUI, scene: &Scene) {
    let day = scene
        .daylight
        .map_or_else(|| "Scene lighting".to_owned(), |d| format!("{:?}", d.time));
    let weather = match &scene.atmosphere {
        None => format!(
            "{:?}",
            scene
                .lighting
                .as_ref()
                .map_or(Weather::Clear, |l| l.weather)
        ),
        Some(a) if a.disabled => "Weather off".into(),
        Some(a) => {
            let mut data = a.clone();
            let names = Channel::ALL
                .into_iter()
                .filter(|ch| !matches!(ch, Channel::Rumble) && *data.controls(*ch).0)
                .map(|ch| format!("{ch:?}"))
                .collect::<Vec<_>>();
            if names.is_empty() {
                "Clear".into()
            } else {
                names.join(", ")
            }
        }
    };
    ui.label(format!("{day} · {weather}"));
    if ui.link("Weather & Daylight").clicked() {
        editor.active_scene = Some(scene.name.clone());
        editor.lighting.open = false;
        editor.atmosphere.open = true;
    }
}
