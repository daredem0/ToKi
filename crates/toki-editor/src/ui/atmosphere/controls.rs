use super::*;

fn percent(ui: &mut egui::Ui, label: &str, value: &mut u8) {
    ui.add(egui::Slider::new(value, 0..=100).text(label).suffix("%"));
}

impl Panel {
    pub(super) fn controls(&mut self, ui: &mut egui::Ui, data: &mut Atmosphere) {
        self.playback(ui, data);
        ui.separator();
        egui::Grid::new("weather_layers")
            .num_columns(4)
            .spacing([10., 4.])
            .show(ui, |ui| {
                for ch in Channel::ALL {
                    let (on, _) = data.controls(ch);
                    ui.push_id(ch as u8, |ui| ui.checkbox(on, ""));
                    if ui
                        .selectable_label(self.selected == ch, format!("{ch:?}"))
                        .clicked()
                    {
                        self.select(ch);
                    }
                    if ch == Channel::Wind {
                        ui.label("");
                    } else if ui.selectable_label(self.solo == Some(ch), "Solo").clicked() {
                        self.solo = (self.solo != Some(ch)).then_some(ch);
                    }
                    ui.push_id(("mute", ch as u8), |ui| {
                        ui.toggle_value(&mut self.muted[ch as usize], "Mute");
                    });
                    ui.end_row();
                }
            });
        ui.separator();
        ui.push_id(self.selected as u8, |ui| {
            self.settings(ui, data);
            self.regions(ui, data);
        });
    }

    fn select(&mut self, channel: Channel) {
        self.selected = channel;
        self.drawing = false;
        self.drag = None;
        self.region = 0;
    }

    fn settings(&mut self, ui: &mut egui::Ui, data: &mut Atmosphere) {
        use Channel::*;
        let level = match self.selected {
            Wind | Lightning => "Strength",
            Rain | Fog => "Density",
            Leaves | Embers => "Amount",
        };
        ui.strong(format!("{:?}", self.selected));
        percent(ui, level, data.controls(self.selected).1);
        match self.selected {
            Wind => {
                direction(ui, &mut data.wind.direction);
                percent(ui, "Gustiness", &mut data.wind.gustiness);
                percent(ui, "Squall rate", &mut data.wind.squall_frequency);
                percent(ui, "Squall strength", &mut data.wind.squall_strength);
                ui.add(egui::DragValue::new(&mut data.seed).prefix("Scene seed "));
            }
            Rain => {
                percent(ui, "Wind response", &mut data.rain.wind_response);
                color(ui, "Drop tint", &mut data.rain.tint.0);
            }
            Fog => fog(ui, &mut data.fog),
            Leaves => {
                let leaves = &mut data.leaves;
                percent(ui, "Wind response", &mut leaves.wind_response);
                percent(ui, "Flutter", &mut leaves.flutter);
                percent(ui, "Fall speed", &mut leaves.fall_speed);
                choice(
                    ui,
                    "Palette",
                    &mut leaves.palette,
                    &[LeafPalette::Autumn, LeafPalette::Green],
                );
                depth(ui, &mut leaves.depth);
            }
            Embers => {
                let sparks = &mut data.embers;
                percent(ui, "Wind response", &mut sparks.wind_response);
                percent(ui, "Heat", &mut sparks.heat);
                percent(ui, "Ambient share", &mut sparks.ambient);
                percent(ui, "Cinders", &mut sparks.cinders);
                ui.checkbox(&mut sparks.glints, "Glints on water and metal");
                depth(ui, &mut sparks.depth);
            }
            Lightning => {
                ui.small("Automatic strikes respect the player's reduced flashes setting.");
            }
        }
    }

    fn regions(&mut self, ui: &mut egui::Ui, data: &mut Atmosphere) {
        let Some(regions) = drag::regions_mut(data, self.selected) else {
            return;
        };
        let name = if self.selected == Channel::Wind {
            "windbreak"
        } else {
            "source"
        };
        ui.separator();
        ui.add_enabled_ui(regions.len() < 64, |ui| {
            ui.toggle_value(&mut self.drawing, format!("Draw {name}"));
        });
        if self.drawing {
            ui.small("Drag a rectangle in the scene. Escape cancels.");
        } else if regions.is_empty() {
            if self.selected != Channel::Wind {
                ui.small("Using automatic sources.");
            }
        } else {
            ui.small("Drag a region to move it or its corner to resize.");
        }
        let mut remove = None;
        for (i, r) in regions.iter_mut().enumerate() {
            ui.push_id(i, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.region, i, format!("#{}", i + 1));
                    for (axis, x) in r.position.iter_mut().enumerate() {
                        ui.add(egui::DragValue::new(x).prefix(["x ", "y "][axis]));
                    }
                    if ui.small_button("Remove").clicked() {
                        remove = Some(i);
                    }
                });
                ui.horizontal(|ui| {
                    for (axis, v) in r.size.iter_mut().enumerate() {
                        ui.add(
                            egui::DragValue::new(v)
                                .prefix(["Width ", "Height "][axis])
                                .range(1..=u32::MAX),
                        );
                    }
                });
            });
        }
        if let Some(i) = remove {
            regions.remove(i);
            self.region = 0;
        }
    }
}

fn fog(ui: &mut egui::Ui, settings: &mut Fog) {
    color(ui, "Colour", &mut settings.color.0);
    ui.horizontal(|ui| {
        ui.add(
            egui::DragValue::new(&mut settings.top)
                .prefix("Top ")
                .suffix(" px"),
        );
        ui.add(
            egui::DragValue::new(&mut settings.height)
                .range(1..=u32::MAX)
                .prefix("Height ")
                .suffix(" px"),
        );
    });
    percent(ui, "Wind response", &mut settings.wind_response);
    percent(ui, "Ground band", &mut settings.ground);
    percent(ui, "Breakup", &mut settings.breakup);
    percent(ui, "Edge fade", &mut settings.edge_fade);
}

fn color(ui: &mut egui::Ui, label: &str, c: &mut [u8; 3]) {
    ui.horizontal(|ui| {
        ui.color_edit_button_srgb(c);
        ui.label(label);
    });
}

fn depth(ui: &mut egui::Ui, value: &mut Depth) {
    choice(
        ui,
        "Depth",
        value,
        &[Depth::Mixed, Depth::Behind, Depth::Middle, Depth::Front],
    );
}

fn direction(ui: &mut egui::Ui, value: &mut Direction) {
    ui.horizontal(|ui| {
        ui.selectable_value(value, Direction::Left, "Left");
        let (r, response) =
            ui.allocate_exact_size(egui::vec2(125., 24.), egui::Sense::click_and_drag());
        if let Some(pos) = response.interact_pointer_pos() {
            *value = if pos.x < r.center().x {
                Direction::Left
            } else {
                Direction::Right
            };
        }
        let dir = if *value == Direction::Left { -1. } else { 1. };
        let v = egui::vec2(48. * dir, 0.);
        ui.painter().arrow(
            r.center() - v,
            v * 2.,
            egui::Stroke::new(2., ui.visuals().selection.stroke.color),
        );
        response.on_hover_text("Drag to choose which way the wind blows.");
        ui.selectable_value(value, Direction::Right, "Right");
    });
}
