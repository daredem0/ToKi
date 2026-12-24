use super::*;
use toki_core::environment::DayPart;

pub(super) fn commit_daylight(editor: &mut EditorUI, daylight: Option<Daylight>) {
    let Some(scene) = active(editor) else { return };
    if scene.daylight == daylight {
        return;
    }
    let mut after = scene.clone();
    after.daylight = daylight;
    commands::execute(
        editor,
        EditorCommand::update_scene(&scene.name, scene.clone(), after),
    );
}

impl Panel {
    pub(super) fn time_controls(&mut self, ui: &mut egui::Ui, scene: &Scene) -> Edit {
        ui.strong("Time of day");
        let mut day = self.preview_day.or(scene.daylight);
        let mut legacy = scene.lighting.as_ref().map_or(0, |l| l.day_ticks);
        let converting = scene.daylight.is_none() && legacy > 0;
        ui.horizontal_wrapped(|ui| {
            for time in DayPart::ALL {
                if ui
                    .selectable_label(day.map(|d| d.time) == Some(time), format!("{time:?}"))
                    .clicked()
                {
                    day = Some(Daylight {
                        time,
                        fade_ticks: day.map_or(120, |d| d.fade_ticks),
                    });
                }
            }
        });
        if let Some(d) = &mut day {
            ui.horizontal(|ui| {
                ui.add(
                    egui::DragValue::new(&mut d.fade_ticks)
                        .prefix("Rule fade ")
                        .suffix(" ticks"),
                );
                ui.small(format!("{:.1} s", f32::from(d.fade_ticks) / 60.));
            });
            if ui.button("Use existing lighting").clicked() {
                day = None;
            }
        } else {
            ui.small("Using existing lighting");
            if legacy > 0
                && ui
                    .add(
                        egui::DragValue::new(&mut legacy)
                            .prefix("Day length ")
                            .suffix(" ticks"),
                    )
                    .changed()
            {
                return Edit::Legacy(legacy, scene.lighting.as_ref().unwrap().weather);
            }
        }
        if converting && day.is_some() {
            ui.small("Previewing a fixed time. The previous day cycle stays available under Use existing lighting.");
            self.preview_day = day;
            if ui.button("Apply fixed time").clicked() {
                self.preview_day = None;
                return Edit::Daylight(day);
            }
            if ui.button("Cancel preview").clicked() {
                self.preview_day = None;
            }
            return Edit::None;
        }
        self.preview_day = None;
        if day != scene.daylight {
            if ui.input(|i| i.pointer.primary_down()) {
                self.preview_day = day;
            } else {
                return Edit::Daylight(day);
            }
        }
        Edit::None
    }
}
