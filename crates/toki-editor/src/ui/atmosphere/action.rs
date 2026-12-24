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
        Command::SetTime { time, fade_ticks } => format!("Set {time:?}{}", transition(fade_ticks)),
        Command::ResetTime { fade_ticks } => format!("Reset time{}", transition(fade_ticks)),
        Command::SetWeather {
            enabled,
            fade_ticks,
        } => format!(
            "Weather {}{}",
            if enabled { "on" } else { "off" },
            transition(Some(fade_ticks))
        ),
        Command::TriggerStrike => "Trigger strike".into(),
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
        Command::SetTime { .. } => 3,
        Command::ResetTime { .. } => 4,
        Command::SetWeather { .. } => 5,
        Command::TriggerStrike => 6,
    };
    let mut choice = mode;
    let labels = [
        "Set atmosphere",
        "Reset channel",
        "Gust",
        "Set time of day",
        "Reset time of day",
        "Weather switch",
        "Trigger strike",
    ];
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
                channel: cmd.channel().unwrap_or(Channel::Rain),
                fade_ticks: 0,
            },
            2 => Command::Gust {
                strength: 65,
                ticks: 84,
            },
            3 => Command::SetTime {
                time: toki_core::environment::DayPart::Morning,
                fade_ticks: None,
            },
            4 => Command::ResetTime { fade_ticks: None },
            5 => Command::SetWeather {
                enabled: true,
                fade_ticks: 0,
            },
            6 => Command::TriggerStrike,
            _ => Command::Set {
                channel: cmd.channel().unwrap_or(Channel::Rain),
                enabled: Some(true),
                intensity: None,
                fade_ticks: 0,
            },
        };
    }
    match cmd {
        Command::SetTime { time, fade_ticks } => {
            super::choice(
                ui,
                "Time of day",
                time,
                &toki_core::environment::DayPart::ALL,
            );
            time_fade(ui, fade_ticks);
        }
        Command::ResetTime { fade_ticks } => time_fade(ui, fade_ticks),
        Command::SetWeather {
            enabled,
            fade_ticks,
        } => {
            ui.checkbox(enabled, "Weather enabled");
            fade(ui, fade_ticks);
        }
        Command::TriggerStrike => {
            ui.small("Requires Thunder to be on when this runs.");
        }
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

fn transition(ticks: Option<u16>) -> String {
    match ticks {
        None => " with scene fade".into(),
        Some(0) => String::new(),
        Some(t) => format!(" over {t} ticks"),
    }
}
fn time_fade(ui: &mut egui::Ui, ticks: &mut Option<u16>) {
    let mut custom = ticks.is_some();
    ui.checkbox(&mut custom, "Override scene fade");
    if custom {
        fade(ui, ticks.get_or_insert(120));
    } else {
        *ticks = None;
    }
}
