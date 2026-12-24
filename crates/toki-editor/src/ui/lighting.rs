use super::{undo_redo::EditorCommand, EditorUI};
use crate::{editor_services::commands, editor_viewport::EditorViewportContext};
use toki_core::{lighting::*, rules::RuleTarget, Scene};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lighting_detach_keeps_the_lamp_in_place_and_dragging_edits_offsets() {
        let mut data = SceneLighting::default();
        let mut panel = Panel::default();
        panel.place(&mut data, [2, -4]);
        data.lights[0].attachment = Some(8);
        let lookup = |id| (id == 8).then_some([30, 50]);
        panel.begin_drag([32, 46], &data, lookup);
        panel.drag_to([39, 43], &data);
        data = panel.drag.take().unwrap().draft;
        assert_eq!(data.lights[0].position, [9, -7]);
        drag::detach(&mut data.lights[0], lookup);
        assert_eq!(data.lights[0].position, [39, 43]);
        assert_eq!(data.lights[0].attachment, None);
    }

    #[test]
    fn lighting_radius_drag_and_duplicate_preserve_the_source() {
        let mut data = SceneLighting::default();
        let mut panel = Panel::default();
        panel.place(&mut data, [20, 10]);
        data.lights[0].preset = Preset::Jade;
        panel.begin_drag([68, 10], &data, |_| None);
        panel.drag_to([60, 10], &data);
        assert_eq!(data.lights[0].radius, 48.);
        data = panel.drag.take().unwrap().draft;
        assert_eq!(data.lights[0].radius, 40.);
        assert_eq!(data.lights[0].position, [20, 10]);
        panel.duplicate(&mut data);
        assert_ne!(data.lights[0].id, data.lights[1].id);
        assert_eq!(data.lights[1].preset, Preset::Jade);
        assert_eq!(data.lights[1].position, [28, 18]);
        assert_eq!(panel.selected, 1);
    }

    #[test]
    fn lighting_opening_controls_preserves_authored_values_outside_the_slider_range() {
        let mut light = Light {
            shape: Shape::Cone,
            intensity: 14.,
            radius: 800.,
            direction: -30.,
            ..Default::default()
        };
        let original = light.clone();
        let _ = egui::Context::default().run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| lamp_fields(ui, &mut light));
        });
        assert_eq!(light, original);
    }

    #[test]
    fn lighting_one_stroke_undo_redo_and_preview_is_read_only() {
        let mut ui = EditorUI::new();
        ui.active_scene = Some(ui.scenes[0].name.clone());
        let project = LightingSettings {
            enabled: true,
            ..Default::default()
        };
        let mut data = SceneLighting::default();
        let mut panel = Panel::default();
        panel.place(&mut data, [8, 10]);
        panel.place(&mut data, [24, 10]);
        assert_ne!(data.lights[0].id, data.lights[1].id);
        commit(&mut ui, data.clone());
        assert_eq!(frame(&ui, &project).unwrap().lights.len(), 2);
        assert!(commands::undo(&mut ui, None));
        assert!(ui.scenes[0].lighting.is_none());
        assert!(commands::redo(&mut ui, None));
        assert_eq!(ui.scenes[0].lighting.as_ref(), Some(&data));
    }
}

mod controls;
mod drag;
mod timeline;
pub(crate) use controls::{action, default_command, project_controls};
use controls::{choice, point};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
enum Tool {
    #[default]
    Lamps,
    Paint,
    Effects,
}
#[derive(Default)]
pub(crate) struct Panel {
    pub open: bool,
    pub enabled: bool,
    room: String,
    selected: usize,
    tool: Tool,
    material: Material,
    layer: Layer,
    debug: DebugView,
    original: bool,
    preview: LightingPreferences,
    effect: Effect,
    timeline: Option<usize>,
    origin: [i32; 2],
    tick: u32,
    playing: bool,
    start: Option<f64>,
    drag: Option<drag::Drag>,
    snap: bool,
    erase: bool,
    error: Option<String>,
}
fn active(editor: &EditorUI) -> Option<&Scene> {
    editor
        .active_scene
        .as_deref()
        .and_then(|n| editor.get_scene(n))
}
fn commit(editor: &mut EditorUI, data: SceneLighting) {
    let Some(scene) = active(editor) else { return };
    if scene.lighting.as_ref() == Some(&data) {
        return;
    }
    let mut after = scene.clone();
    after.lighting = Some(data);
    commands::execute(
        editor,
        EditorCommand::update_scene(&scene.name, scene.clone(), after),
    );
}

#[cfg(test)]
pub(crate) fn frame(editor: &EditorUI, settings: &LightingSettings) -> Option<LightingFrame> {
    frame_for_world(editor, settings, glam::UVec2::new(320, 240))
}

pub(crate) fn frame_for_world(
    editor: &EditorUI,
    settings: &LightingSettings,
    bounds: glam::UVec2,
) -> Option<LightingFrame> {
    let scene = active(editor)?;
    let p = &editor.lighting;
    let preview = p.open && scene.name == p.room;
    if preview && p.original {
        return None;
    }
    let mut effect = None;
    let mut data = scene.lighting.as_ref();
    let mut prefs = LightingPreferences::default();
    if preview {
        prefs = p.preview;
        if let Some(drag) = &p.drag {
            data = Some(&drag.draft)
        }
        if p.tool == Tool::Effects {
            let command = if let Some(t) = p.timeline.and_then(|i| data?.timelines.get(i)) {
                LightCommand::PlayTimeline {
                    timeline: t.id.clone(),
                    channel: "preview".into(),
                    stack: false,
                    follow: false,
                }
            } else {
                LightCommand::PlayEffect {
                    effect: p.effect,
                    channel: "preview".into(),
                    stack: false,
                    follow: false,
                }
            };
            effect = Some((command, p.origin));
        }
    }
    let atmosphere = &editor.atmosphere;
    let tick = atmosphere.preview_tick(scene, if preview { p.tick } else { 0 }, &mut prefs);
    let mut cache = atmosphere.cache.borrow_mut();
    let state = cache.sample(
        tick,
        atmosphere.preview_data(scene),
        data,
        effect,
        atmosphere.test_gust(scene),
    );
    let mut f = state.frame_for_world(settings, &prefs, data, bounds, |id| {
        scene
            .get_entity(id)
            .filter(|e| e.rendering.visible)
            .map(entity_center)
    })?;
    if preview {
        f.debug = p.debug;
    }
    Some(f)
}

pub(crate) fn interact(
    editor: &mut EditorUI,
    ui: &mut egui::Ui,
    response: &egui::Response,
    ctx: &EditorViewportContext,
) -> bool {
    if !editor.lighting.open {
        return false;
    }
    let mut p = std::mem::take(&mut editor.lighting);
    if let Some(scene) = active(editor) {
        if p.room != scene.name {
            p = Panel {
                room: scene.name.clone(),
                open: true,
                enabled: p.enabled,
                ..Default::default()
            };
        }
        let mut data = scene.lighting.clone().unwrap_or_default();
        let old = scene.lighting.as_ref();
        let selected = editor.selected_entity_ids().first().copied();
        let mut open = true;
        egui::Window::new("Lighting")
            .default_pos(egui::pos2(ui.ctx().screen_rect().right() - 300., 50.))
            .default_width(260.)
            .vscroll(true)
            .open(&mut open)
            .show(ui.ctx(), |ui| {
                if let Some(reason) = &p.error {
                    ui.colored_label(egui::Color32::LIGHT_RED, reason);
                }
                p.controls(ui, &mut data, selected, scene);
            });
        p.open = open;
        p.pointer(response, ctx, &mut data, scene);
        if old.map_or_else(|| data != SceneLighting::default(), |o| *o != data) {
            p.error = data.validate().err().map(|e| e.to_string());
            if p.error.is_none() {
                commit(editor, data);
            }
            ui.ctx().request_repaint();
        }
        if !open {
            p.drag = None;
            p.playing = false;
        }
    }
    editor.lighting = p;
    true
}

impl Panel {
    fn place(&mut self, data: &mut SceneLighting, position: [i32; 2]) {
        self.insert_lamp(
            data,
            Light {
                position,
                ..Default::default()
            },
        );
    }
    fn insert_lamp(&mut self, data: &mut SceneLighting, mut lamp: Light) {
        let mut i = data.lights.len() + 1;
        while data.lights.iter().any(|l| l.id == format!("lamp_{i}")) {
            i += 1;
        }
        self.selected = data.lights.len();
        lamp.id = format!("lamp_{i}");
        data.lights.push(lamp);
    }
    fn controls(
        &mut self,
        ui: &mut egui::Ui,
        data: &mut SceneLighting,
        selected: Option<u32>,
        scene: &Scene,
    ) {
        if !self.enabled {
            ui.colored_label(
                egui::Color32::YELLOW,
                "Enable lighting in Project → Display to see the result.",
            );
        }
        ui.checkbox(&mut data.disabled, "Disable in this scene");
        ui.collapsing("Environment", |ui| {
            ui.horizontal(|ui| {
                if ui.button("Override style").clicked() {
                    data.style = Some(Style::default());
                }
                if ui.button("Inherit").clicked() {
                    data.style = None;
                }
            });
            if let Some(s) = &mut data.style {
                choice(ui, "Style", s, Style::ALL);
            }
            if scene.atmosphere.is_some() {
                ui.small("Weather is managed in Atmosphere.");
            } else {
                choice(ui, "Weather", &mut data.weather, Weather::ALL);
            }
            ui.add(
                egui::DragValue::new(&mut data.day_ticks)
                    .prefix("Day length ")
                    .suffix(" ticks"),
            );
            ui.horizontal(|ui| {
                if ui.button("Override ambient").clicked() {
                    data.ambient = Some(data.style.unwrap_or_default().ambient());
                }
                if ui.button("Reset").clicked() {
                    data.ambient = None;
                }
            });
            if let Some(a) = &mut data.ambient {
                ui.color_edit_button_srgb(&mut a.color.0);
                ui.add(egui::Slider::new(&mut a.intensity, 0.0..=8.).text("Strength"));
            }
        });
        ui.separator();
        ui.horizontal(|ui| {
            for tool in [Tool::Lamps, Tool::Paint, Tool::Effects] {
                if ui
                    .selectable_value(&mut self.tool, tool, format!("{tool:?}"))
                    .changed()
                {
                    self.tick = 0;
                }
            }
        });
        ui.checkbox(&mut self.snap, "Snap to 8 px");
        match self.tool {
            Tool::Lamps => self.lamps(ui, data, selected, scene),
            Tool::Paint => self.paint_controls(ui, data),
            Tool::Effects => {
                ui.small("Click to set the preview origin. Use a Lighting rule to play in game.");
                self.timeline_controls(ui, data);
                point(ui, &mut self.origin);
            }
        }
        self.preview_controls(ui, data);
    }
    fn preview_controls(&mut self, ui: &mut egui::Ui, data: &SceneLighting) {
        ui.separator();
        ui.strong("Preview only");
        ui.checkbox(&mut self.original, "Original");
        choice(ui, "View", &mut self.debug, DebugView::ALL);
        controls::optional_choice(
            ui,
            "Quality",
            "Project default",
            &mut self.preview.quality,
            &[
                None,
                Some(Quality::Low),
                Some(Quality::Standard),
                Some(Quality::High),
            ],
        );
        ui.checkbox(&mut self.preview.reduce_flashes, "Reduce flashes");
        let duration = if self.tool == Tool::Effects {
            self.timeline
                .and_then(|i| data.timelines.get(i))
                .map_or_else(|| self.effect.duration(), Timeline::duration)
                .max(1)
        } else {
            3600
        };
        ui.horizontal(|ui| {
            if ui.toggle_value(&mut self.playing, "Loop").changed() {
                self.start = None;
            }
            if ui.button("+1").clicked() {
                self.tick = (self.tick + 1) % duration;
                self.playing = false;
            }
        });
        if ui
            .add(egui::Slider::new(&mut self.tick, 0..=duration - 1).text("Tick"))
            .changed()
        {
            self.playing = false;
        }
        if self.playing {
            let now = ui.input(|i| i.time);
            let from = self.start.get_or_insert(now - self.tick as f64 / 60.);
            self.tick = (((now - *from) * 60.) as u32) % duration;
            ui.ctx().request_repaint();
        }
    }
    fn lamps(
        &mut self,
        ui: &mut egui::Ui,
        data: &mut SceneLighting,
        selected: Option<u32>,
        scene: &Scene,
    ) {
        ui.small(
            "Click empty space to place. Drag the centre to move or the rim handle to resize.",
        );
        for (i, l) in data.lights.iter().enumerate() {
            ui.selectable_value(&mut self.selected, i, &l.id);
        }
        let Some(l) = data.lights.get_mut(self.selected) else {
            return;
        };
        ui.horizontal(|ui| {
            ui.checkbox(&mut l.enabled, "On");
            ui.label("Group");
            ui.text_edit_singleline(&mut l.group);
        });
        if let Some(id) = l.attachment {
            if ui.button(format!("Detach from #{id}")).clicked() {
                drag::detach(l, |id| scene.get_entity(id).map(entity_center));
            }
            ui.small("Offset from entity centre");
        } else if let Some(id) = selected {
            if ui.button(format!("Attach to selected #{id}")).clicked() {
                l.attachment = Some(id);
                l.position = [0; 2];
            }
        }
        point(ui, &mut l.position);
        lamp_fields(ui, l);
        if ui.button("Duplicate lamp").clicked() {
            self.duplicate(data);
        }
        if ui.button("Remove lamp").clicked() {
            data.lights.remove(self.selected);
            self.selected = self.selected.saturating_sub(1);
        }
    }
    fn paint_controls(&mut self, ui: &mut egui::Ui, data: &mut SceneLighting) {
        ui.small("Drag a rectangle across this scene. The last surface wins.");
        choice(ui, "Surface", &mut self.material, Material::ALL);
        choice(ui, "Layer", &mut self.layer, Layer::ALL);
        ui.checkbox(&mut self.erase, "Erase top rectangle on click");
        ui.label(format!("{} / 128 regions", data.paint.len()));
        if ui.button("Remove last region").clicked() {
            data.paint.pop();
        }
    }
}

fn paint(data: &mut SceneLighting, a: [i32; 2], b: [i32; 2], material: Material, layer: Layer) {
    if data.paint.len() >= 128 {
        return;
    }
    data.paint.push(Paint {
        position: std::array::from_fn(|i| a[i].min(b[i])),
        size: std::array::from_fn(|i| a[i].abs_diff(b[i]).saturating_add(1)),
        material,
        layer,
    });
}

pub(crate) fn gizmos(editor: &EditorUI, ui: &egui::Ui, ctx: &EditorViewportContext) {
    let p = &editor.lighting;
    if !p.open {
        return;
    }
    let Some(scene) = active(editor) else { return };
    let Some(data) = p
        .drag
        .as_ref()
        .map(|d| &d.draft)
        .or(scene.lighting.as_ref())
    else {
        return;
    };
    let painter = ui.painter().with_clip_rect(ctx.display_rect());
    if p.tool == Tool::Paint {
        if let Some(region) = p.drag.as_ref().and_then(|d| d.draft.paint.last()) {
            if let Some(rect) = ctx.bounds_to_screen(region.position.into(), region.size.into()) {
                painter.rect_stroke(
                    rect,
                    0.,
                    (1., egui::Color32::WHITE),
                    egui::StrokeKind::Inside,
                );
            }
        }
        return;
    }
    if p.tool != Tool::Lamps {
        return;
    }
    for (i, l) in data.lights.iter().enumerate() {
        let mut pos = glam::IVec2::from_array(l.position);
        if let Some(e) = l.attachment.and_then(|id| scene.get_entity(id)) {
            pos = pos.saturating_add(glam::IVec2::from_array(entity_center(e)));
        }
        if let Some(bounds) = ctx.bounds_to_screen(pos, glam::UVec2::splat(l.radius.round() as u32))
        {
            let [r, g, b] = l.color.unwrap_or_else(|| l.preset.color()).0;
            let color = egui::Color32::from_rgb(r, g, b);
            painter.circle_filled(bounds.min, 4., color);
            if i == p.selected {
                painter.circle_stroke(bounds.min, bounds.width(), (1., color));
                painter.circle_filled(bounds.right_top(), 4., color);
            }
        }
    }
}

fn lamp_fields(ui: &mut egui::Ui, l: &mut Light) {
    choice(ui, "Preset", &mut l.preset, Preset::ALL);
    ui.horizontal(|ui| {
        let mut c = l.color.unwrap_or_else(|| l.preset.color());
        if ui.color_edit_button_srgb(&mut c.0).changed() {
            l.color = Some(c);
        }
        if ui.button("Reset colour").clicked() {
            l.color = None;
        }
    });
    ui.add(
        egui::Slider::new(&mut l.intensity, 0.0..=8.)
            .clamping(egui::SliderClamping::Edits)
            .text("Strength"),
    );
    ui.add(
        egui::Slider::new(&mut l.radius, 1.0..=512.)
            .clamping(egui::SliderClamping::Edits)
            .text("Radius"),
    );
    ui.add(egui::Slider::new(&mut l.softness, 0.01..=1.).text("Softness"));
    choice(ui, "Shape", &mut l.shape, Shape::ALL);
    if matches!(l.shape, Shape::Cone | Shape::Sun) {
        ui.add(
            egui::Slider::new(&mut l.direction, 0.0..=360.)
                .clamping(egui::SliderClamping::Edits)
                .text("Direction"),
        );
    }
    if l.shape == Shape::Cone {
        ui.add(egui::Slider::new(&mut l.angle, 1.0..=360.).text("Angle"));
    }
    if matches!(l.shape, Shape::Rectangle | Shape::Line | Shape::Ring) {
        ui.add(
            egui::DragValue::new(&mut l.extent[0])
                .range(-8192.0..=8192.)
                .prefix("Width / X "),
        );
        if l.shape != Shape::Ring {
            ui.add(
                egui::DragValue::new(&mut l.extent[1])
                    .range(-8192.0..=8192.)
                    .prefix("Height / Y "),
            );
        }
    }
    choice(ui, "Motion", &mut l.motion, Motion::ALL);
    if l.motion != Motion::Steady {
        ui.add(
            egui::DragValue::new(&mut l.period)
                .range(1..=65535)
                .suffix(" ticks"),
        );
    }
    choice(ui, "Layer", &mut l.layer, Layer::ALL);
    ui.checkbox(&mut l.shadows, "Cast shadows from blockers");
    ui.add(egui::DragValue::new(&mut l.priority).prefix("Priority "));
}
