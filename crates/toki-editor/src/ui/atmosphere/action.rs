use toki_core::atmosphere::{AtmosphereCommand as Command, Channel};

pub(crate) fn default_command() -> Command {
    Command::Set {
        channel: Channel::Rain,
        enabled: Some(true),
        intensity: None,
        fade_ticks: 0,
    }
}

pub(crate) fn summary(command: Command) -> String {
    match command {
        Command::Set {
            channel,
            enabled,
            intensity,
            fade_ticks,
        } => {
            let mut text = format!("{channel:?}");
            if let Some(on) = enabled {
                text.push_str(if on { " on" } else { " off" });
            }
            if let Some(p) = intensity {
                text.push_str(&format!(" {p}%"));
            }
            if fade_ticks > 0 {
                text.push_str(&format!(" over {fade_ticks} ticks"));
            }
            text
        }
        Command::Reset {
            channel,
            fade_ticks: 0,
        } => format!("Reset {channel:?}"),
        Command::Reset {
            channel,
            fade_ticks,
        } => format!("Reset {channel:?} over {fade_ticks} ticks"),
        Command::Gust { strength, ticks } => format!("Gust {strength}% for {ticks} ticks"),
    }
}

pub(crate) fn action(ui: &mut egui::Ui, cmd: &mut Command) -> bool {
    let before = *cmd;
    let mode = match cmd {
        Command::Set { .. } => 0,
        Command::Reset { .. } => 1,
        Command::Gust { .. } => 2,
    };
    let mut choice = mode;
    let labels = ["Set atmosphere", "Reset channel", "Gust"];
    egui::ComboBox::from_label("Action")
        .selected_text(labels[mode])
        .show_ui(ui, |ui| {
            for (i, label) in labels.iter().enumerate() {
                ui.selectable_value(&mut choice, i, *label);
            }
        });
    if choice != mode {
        *cmd = match choice {
            1 => Command::Reset {
                channel: cmd.channel(),
                fade_ticks: 0,
            },
            2 => Command::Gust {
                strength: 65,
                ticks: 84,
            },
            _ => Command::Set {
                channel: cmd.channel(),
                enabled: Some(true),
                intensity: None,
                fade_ticks: 0,
            },
        };
    }
    match cmd {
        Command::Set {
            channel,
            enabled,
            intensity,
            fade_ticks,
        } => {
            super::choice(ui, "Layer", channel, &Channel::ALL);
            ui.horizontal(|ui| {
                ui.selectable_value(enabled, Some(true), "On");
                ui.selectable_value(enabled, Some(false), "Off");
                ui.selectable_value(enabled, None, "Keep switch");
            });
            let mut override_level = intensity.is_some() || enabled.is_none();
            ui.add_enabled(
                enabled.is_some(),
                egui::Checkbox::new(&mut override_level, "Set intensity"),
            );
            if override_level {
                ui.add(egui::Slider::new(intensity.get_or_insert(50), 0..=100).suffix("%"));
            } else {
                *intensity = None;
            }
            fade(ui, fade_ticks);
        }
        Command::Reset {
            channel,
            fade_ticks,
        } => {
            super::choice(ui, "Layer", channel, &Channel::ALL);
            fade(ui, fade_ticks);
        }
        Command::Gust { strength, ticks } => {
            ui.add(
                egui::Slider::new(strength, 0..=100)
                    .text("Strength")
                    .suffix("%"),
            );
            ui.add(
                egui::DragValue::new(ticks)
                    .range(1..=u16::MAX)
                    .suffix(" ticks"),
            );
            ui.small("Requires wind to be on when this runs.");
        }
    }
    before != *cmd
}

fn fade(ui: &mut egui::Ui, ticks: &mut u16) {
    ui.add(egui::DragValue::new(ticks).prefix("Fade ").suffix(" ticks"));
}
