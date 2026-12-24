use super::*;

impl Panel {
    pub(super) fn timeline_controls(&mut self, ui: &mut egui::Ui, data: &mut SceneLighting) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.timeline, None, "Built-in");
            if ui.button("+ New timeline").clicked() {
                let mut n = data.timelines.len() + 1;
                while data.timelines.iter().any(|t| t.id == format!("effect_{n}")) {
                    n += 1;
                }
                self.timeline = Some(data.timelines.len());
                data.timelines.push(Timeline {
                    id: format!("effect_{n}"),
                    tracks: vec![Track::default()],
                });
            }
        });
        for (i, t) in data.timelines.iter().enumerate() {
            ui.selectable_value(&mut self.timeline, Some(i), &t.id);
        }
        let Some(index) = self.timeline.filter(|&i| i < data.timelines.len()) else {
            choice(ui, "Effect", &mut self.effect, Effect::ALL);
            return;
        };
        let t = &mut data.timelines[index];
        ui.horizontal(|ui| {
            ui.label("Timeline ID");
            ui.text_edit_singleline(&mut t.id);
        });
        ui.label(format!("{} ticks", t.duration()));
        track_list(ui, t);
        if ui.button("Delete timeline").clicked() {
            data.timelines.remove(index);
            self.timeline = None;
        }
    }
}
fn track_list(ui: &mut egui::Ui, t: &mut Timeline) {
    let mut remove = None;
    let mut duplicate = None;
    let can_add = t.tracks.len() < 32;
    let can_remove = t.tracks.len() > 1;
    for (i, track) in t.tracks.iter_mut().enumerate() {
        let title = format!("Track {} · tick {}", i + 1, track.start);
        egui::CollapsingHeader::new(title)
            .id_salt(("track", i))
            .default_open(i == 0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut track.muted, "Mute");
                    if ui
                        .add_enabled(can_add, egui::Button::new("Duplicate"))
                        .clicked()
                    {
                        duplicate = Some(track.clone());
                    }
                    if ui
                        .add_enabled(can_remove, egui::Button::new("Remove"))
                        .clicked()
                    {
                        remove = Some(i);
                    }
                });
                track_fields(ui, track);
            });
    }
    if let Some(i) = remove {
        t.tracks.remove(i);
    }
    if let Some(track) = duplicate {
        t.tracks.push(track);
    }
    if t.tracks.len() >= 32 {
        return;
    }
    ui.horizontal(|ui| {
        if ui.button("+ Light").clicked() {
            t.tracks.push(Track::default());
        }
        if ui.button("+ Burst").clicked() {
            t.tracks.push(Track {
                effect: Some(Effect::Sparkle),
                ..Default::default()
            });
        }
    });
}
fn track_fields(ui: &mut egui::Ui, t: &mut Track) {
    let duration = t.effect.map_or_else(
        || t.keys.last().map_or(1, |k| k.tick + 1),
        |e| e.duration() as u16,
    );
    ui.add(
        egui::DragValue::new(&mut t.start)
            .prefix("Start ")
            .suffix(" ticks")
            .range(0..=3600 - duration),
    );
    point(ui, &mut t.offset);
    if let Some(effect) = &mut t.effect {
        choice(ui, "Burst", effect, Effect::ALL);
        return;
    }
    choice(ui, "Preset", &mut t.preset, Preset::ALL);
    choice(ui, "Shape", &mut t.shape, Shape::ALL);
    ui.add(egui::Slider::new(&mut t.glow, 0..=100).text("Glow"));
    ui.checkbox(&mut t.smooth, "Smooth transitions");
    ui.small("Tick · radius · strength");
    for i in 0..t.keys.len() {
        let lo = if i == 0 { 0 } else { t.keys[i - 1].tick + 1 };
        let hi = if i == 0 {
            0
        } else {
            t.keys.get(i + 1).map_or(3599 - t.start, |k| k.tick - 1)
        };
        let k = &mut t.keys[i];
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut k.tick).range(lo..=hi));
            ui.add(
                egui::DragValue::new(&mut k.radius)
                    .range(0.1..=8192.)
                    .suffix(" px"),
            );
            ui.add(
                egui::DragValue::new(&mut k.percent)
                    .range(0..=800)
                    .suffix("%"),
            );
        });
    }
    ui.horizontal(|ui| {
        if ui.button("+ Key").clicked() {
            if let Some(mut k) = t
                .keys
                .last()
                .cloned()
                .filter(|k| k.tick + 8 < 3600 - t.start && t.keys.len() < 64)
            {
                k.tick += 8;
                t.keys.push(k);
            }
        }
        if t.keys.len() > 1 && ui.button("Remove key").clicked() {
            t.keys.pop();
        }
    });
}
