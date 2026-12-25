use super::*;
use crate::ui::audio::optional;
use toki_core::audio::CueKind;

fn percent(ui: &mut egui::Ui, label: &str, value: &mut u8) {
    ui.add(egui::Slider::new(value, 0..=100).text(label).suffix("%"));
}

impl Panel {
    pub(super) fn controls(&mut self, ui: &mut egui::Ui, data: &mut Atmosphere) {
        let mut enabled = !data.disabled;
        if ui.checkbox(&mut enabled, "Weather enabled").changed() {
            data.disabled = !enabled;
        }
        self.playback(ui, data);
        self.presets.show(ui, data);
        let legacy = data.storm.is_none();
        let was_lightning = data.lightning.enabled;
        if legacy {
            // Accessors use the same scalar controls as rules. Opening this panel
            // must never opt a legacy project into the new storm scheduler.
            data.storm = Some(Default::default());
        }
        ui.separator();
        egui::Grid::new("weather_layers")
            .num_columns(4)
            .spacing([10., 4.])
            .show(ui, |ui| {
                for ch in [
                    Channel::Wind,
                    Channel::Rain,
                    Channel::Thunder,
                    Channel::Clouds,
                    Channel::Fog,
                    Channel::Leaves,
                    Channel::Embers,
                ] {
                    let (on, _) = data.controls(ch);
                    if ui
                        .push_id(ch as u8, |ui| ui.checkbox(on, ""))
                        .inner
                        .changed()
                    {
                        self.select(ch);
                        if ch == Channel::Thunder && *on && legacy {
                            if was_lightning && !self.converting {
                                self.preview_storm = true;
                            }
                            data.lightning.enabled = true;
                        }
                    }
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
            if legacy && was_lightning && self.selected == Channel::Thunder && !self.preview_storm {
                ui.small("Legacy lightning keeps its fixed cadence until you convert to Thunder.");
            }
            self.settings(ui, data);
            self.regions(ui, data);
        });
        if legacy && !was_lightning && data.lightning.enabled {
            data.storm.get_or_insert_default().enabled = true;
        }
        if legacy && data.storm.as_ref() == Some(&Storm::default()) {
            data.storm = None;
        }
        if legacy && was_lightning && data.storm.is_some() && !self.converting {
            self.preview_storm = true;
        }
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
            Wind => "Wind speed",
            Lightning => "Strength",
            Clouds => "Cover",
            Thunder => "Frequency",
            Rumble => "Volume",
            Rain | Fog => "Density",
            Leaves | Embers => "Amount",
        };
        ui.strong(format!("{:?}", self.selected));
        percent(ui, level, data.controls(self.selected).1);
        match self.selected {
            Wind => {
                direction(ui, &mut data.wind.direction);
                optional(ui, "Breeze", &mut data.audio.wind, CueKind::Loop);
                optional(ui, "Gust", &mut data.audio.gust, CueKind::Loop);
                wind_graph(ui, &self.cache.borrow().wind_history());
                ui.small("Speed scales the breeze and gusts. Direction can change during a front.");
                ui.collapsing("Advanced wind", |ui| {
                    percent(ui, "Gustiness", &mut data.wind.gustiness);
                    percent(ui, "Squall rate", &mut data.wind.squall_frequency);
                    percent(ui, "Squall strength", &mut data.wind.squall_strength);
                    ui.add(egui::DragValue::new(&mut data.seed).prefix("Scene seed "));
                });
            }
            Rain => {
                percent(ui, "Wind response", &mut data.rain.wind_response);
                color(ui, "Drop tint", &mut data.rain.tint.0);
                optional(ui, "Rain loop", &mut data.audio.rain, CueKind::Loop);
                optional(ui, "Heavy rain", &mut data.audio.heavy_rain, CueKind::Loop);
            }
            Clouds => clouds(ui, &mut data.clouds),
            Thunder | Rumble => self.thunder_controls(ui, data),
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
            egui::Stroke::new(2.0_f32, ui.visuals().selection.stroke.color),
        );
        response.on_hover_text("Drag to choose which way the wind blows.");
        ui.selectable_value(value, Direction::Right, "Right");
    });
}

impl Panel {
    fn thunder_controls(&mut self, ui: &mut egui::Ui, data: &mut Atmosphere) {
        let Some(storm) = data.storm.as_mut() else {
            return;
        };
        ui.checkbox(&mut data.lightning.enabled, "Lightning");
        percent(ui, "Flash strength", &mut data.lightning.strength);
        if data.lightning.enabled {
            ui.small("Lightning lights the landscape. Enable a sky bank under Clouds to see flashes and forks inside the clouds.");
        }
        ui.checkbox(&mut storm.rumble, "Rumble");
        if storm.rumble {
            percent(ui, "Volume", &mut storm.gain);
            optional(ui, "Thunder cue", &mut data.audio.thunder, CueKind::OneShot);
            if data.audio.thunder.is_none() {
                self.audition.picker(ui, &mut storm.sounds);
            } else if !storm.sounds.is_empty() {
                ui.small("Clear the cue to use the original SFX list.");
            }
        }
        if ui
            .add_enabled(
                storm.enabled && !data.disabled,
                egui::Button::new("Test strike"),
            )
            .clicked()
        {
            self.test_command(AtmosphereCommand::TriggerStrike);
            if storm.rumble
                && storm.gain > 0
                && !self.clear
                && !self.muted[Channel::Thunder as usize]
                && self.solo.is_none_or(|channel| channel == Channel::Thunder)
            {
                if let Some(cue) = &data.audio.thunder {
                    crate::ui::audio::audition(ui.ctx(), cue.clone(), storm.gain);
                } else if let Some(id) = storm.sounds.first() {
                    crate::ui::audio::audition_clip(ui.ctx(), id.clone().into(), storm.gain);
                }
            }
        }
        ui.small(
            "Set frequency to 0% for scripted strikes only. Use Listen or Test strike to hear the sound.",
        );
    }
}

fn clouds(ui: &mut egui::Ui, c: &mut Clouds) {
    ui.small("Clouds cast moving shadows on the map.");
    percent(ui, "Shadow", &mut c.shadow);
    percent(ui, "Softness", &mut c.softness);
    percent(ui, "Wind response", &mut c.wind_response);
    let mut sky = c.sky.is_some();
    if ui
        .checkbox(&mut sky, "Show a cloud bank in the sky")
        .changed()
    {
        c.sky = sky.then_some(Region {
            position: [0, 0],
            size: [320, 64],
        });
    }
    if let Some(r) = &mut c.sky {
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut r.position[0]).prefix("X "));
            ui.add(egui::DragValue::new(&mut r.position[1]).prefix("Y "));
        });
        ui.horizontal(|ui| {
            ui.add(
                egui::DragValue::new(&mut r.size[0])
                    .range(1..=u32::MAX)
                    .prefix("Width "),
            );
            ui.add(
                egui::DragValue::new(&mut r.size[1])
                    .range(1..=u32::MAX)
                    .prefix("Height "),
            );
        });
    }
}

fn wind_graph(ui: &mut egui::Ui, samples: &[f32]) {
    let Some(&speed) = samples.last() else { return };
    let mean = samples.iter().map(|x| x.abs()).sum::<f32>() / samples.len() as f32;
    ui.small(format!("Now {speed:+.1} px/s     Average {mean:.1} px/s"));
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 42.), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 3., ui.visuals().extreme_bg_color);
    painter.hline(
        rect.x_range(),
        rect.center().y,
        ui.visuals().widgets.noninteractive.bg_stroke,
    );
    let range = samples.iter().map(|v| v.abs()).fold(30., f32::max);
    let points = samples
        .iter()
        .enumerate()
        .map(|(i, v)| {
            egui::pos2(
                rect.right() - (samples.len() - i - 1) as f32 * rect.width() / 480.,
                rect.center().y - v / range * 18.,
            )
        })
        .collect();
    painter.add(egui::Shape::line(
        points,
        egui::Stroke::new(1.5_f32, egui::Color32::LIGHT_BLUE),
    ));
}
