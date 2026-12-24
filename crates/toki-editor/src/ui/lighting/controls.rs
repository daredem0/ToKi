use super::*;
use std::fmt::Debug;

pub(super) fn choice<T: Copy + PartialEq + Debug>(
    ui: &mut egui::Ui,
    name: &str,
    value: &mut T,
    options: &[T],
) {
    labeled_choice(ui, name, value, options, |v| format!("{v:?}"));
}

pub(super) fn optional_choice<T: Copy + PartialEq + Debug>(
    ui: &mut egui::Ui,
    name: &str,
    fallback: &str,
    value: &mut Option<T>,
    options: &[Option<T>],
) {
    labeled_choice(ui, name, value, options, |v| {
        v.map_or_else(|| fallback.to_owned(), |v| format!("{v:?}"))
    });
}

fn labeled_choice<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    name: &str,
    value: &mut T,
    options: &[T],
    label: impl Fn(T) -> String,
) {
    egui::ComboBox::from_label(name)
        .selected_text(label(*value))
        .show_ui(ui, |ui| {
            for &v in options {
                ui.selectable_value(value, v, label(v));
            }
        });
}
pub(super) fn point(ui: &mut egui::Ui, position: &mut [i32; 2]) {
    ui.horizontal(|ui| {
        ui.add(egui::DragValue::new(&mut position[0]).prefix("X "));
        ui.add(egui::DragValue::new(&mut position[1]).prefix("Y "));
    });
}
pub(crate) fn project_controls(ui: &mut egui::Ui, s: &mut LightingSettings) -> bool {
    let old = s.clone();
    ui.collapsing("Lighting", |ui| {
        ui.checkbox(&mut s.enabled, "Enable world lighting");
        if !s.enabled {
            return;
        }
        choice(ui, "Style", &mut s.style, Style::ALL);
        choice(ui, "Colour mode", &mut s.color_mode, ColorMode::ALL);
        choice(ui, "Quality", &mut s.quality, Quality::ALL);
        if s.color_mode == ColorMode::Palette {
            palette_controls(ui, s);
        }
        ui.small("Place lights and paint surfaces with Lighting in the scene viewport.");
        ui.small("F2 opens graphics in play.");
    });
    old != *s
}

fn palette_controls(ui: &mut egui::Ui, s: &mut LightingSettings) {
    ui.checkbox(&mut s.dither, "Ordered dithering");
    let mut count = s.palette.len();
    choice(
        ui,
        "Custom colours (0 inherits)",
        &mut count,
        &[0, 4, 8, 16, 32, 64, 256],
    );
    if count != s.palette.len() {
        if s.palette.is_empty() {
            s.palette = s.style.palette();
        }
        s.palette.resize(count, Color::default());
        for ramp in &mut s.ramps {
            for i in &mut ramp.indices {
                *i = (*i).min((count.max(4) - 1) as u8);
            }
        }
    }
    ui.horizontal_wrapped(|ui| {
        for (i, c) in s.palette.iter_mut().enumerate() {
            ui.color_edit_button_srgb(&mut c.0)
                .on_hover_text(format!("Palette index {i}"));
        }
    });
    ui.collapsing("Surface ramps", |ui| {
        for &m in Material::ALL.iter().filter(|&&m| m != Material::Unlit) {
            ui.push_id(m as u8, |ui| ramp_controls(ui, m, s));
        }
    });
}

fn ramp_controls(ui: &mut egui::Ui, m: Material, s: &mut LightingSettings) {
    let idx = s.ramps.iter().position(|r| r.material == m);
    let mut enabled = idx.is_some();
    if ui.checkbox(&mut enabled, format!("{m:?}")).changed() {
        if let Some(idx) = idx {
            s.ramps.remove(idx);
        } else {
            s.ramps.push(Ramp {
                id: format!("{m:?}"),
                material: m,
                indices: [0, 1, 2, 3],
            });
        }
        return;
    }
    if let Some(i) = idx {
        let r = &mut s.ramps[i];
        ui.text_edit_singleline(&mut r.id);
        ui.small("Palette indices from dark to bright");
        ui.horizontal(|ui| {
            for n in &mut r.indices {
                ui.add(egui::DragValue::new(n).range(0..=(s.palette.len().max(4) - 1) as u8));
            }
        });
    }
}
pub(crate) fn default_command(i: usize) -> LightCommand {
    use LightCommand::*;
    match i {
        1 => StopEffect {
            channel: "spell".into(),
        },
        2 => SetAmbientLight {
            color: Color::default(),
            percent: 100,
            ticks: 60,
        },
        3 => SetEntityLight {
            preset: Preset::WarmLantern,
            enabled: true,
        },
        4 => SetLightGroup {
            group: "lamps".into(),
            percent: 100,
            ticks: 30,
        },
        5 => SetEnvironment {
            style: Style::HarborDusk,
            weather: Weather::Clear,
        },
        6 => PlayTimeline {
            timeline: "effect_1".into(),
            channel: "spell".into(),
            follow: false,
            stack: false,
        },
        _ => PlayEffect {
            effect: Effect::Bell,
            channel: "spell".into(),
            follow: false,
            stack: false,
        },
    }
}

pub(crate) fn action(
    ui: &mut egui::Ui,
    target: &mut Option<RuleTarget>,
    position: &mut [i32; 2],
    command: &mut LightCommand,
) -> bool {
    let before = (*target, *position, command.clone());
    let labels = [
        "Play effect",
        "Stop effect",
        "Set ambient light",
        "Set entity light",
        "Set light group",
        "Set environment",
        "Play timeline",
    ];
    let i = (0..labels.len())
        .find(|&n| std::mem::discriminant(&default_command(n)) == std::mem::discriminant(command))
        .unwrap_or_default();
    egui::ComboBox::from_label("Lighting action")
        .selected_text(labels[i])
        .show_ui(ui, |ui| {
            for (n, label) in labels.iter().enumerate() {
                if ui.selectable_label(n == i, *label).clicked() && i != n {
                    *command = default_command(n);
                    *target = matches!(n, 0 | 1 | 3 | 6).then_some(RuleTarget::Player);
                }
            }
        });
    if matches!(i, 0 | 1 | 3 | 6) {
        let mut options = vec![
            Some(RuleTarget::Player),
            Some(RuleTarget::Entity(1)),
            Some(RuleTarget::RuleOwner),
            Some(RuleTarget::TriggerSelf),
            Some(RuleTarget::TriggerOther),
        ];
        if i != 3 {
            options.push(None);
        }
        optional_choice(ui, "Target", "Fixed point", target, &options);
        if let Some(RuleTarget::Entity(id)) = target {
            ui.add(egui::DragValue::new(id).prefix("ID "));
        }
        if target.is_none() && matches!(i, 0 | 6) {
            point(ui, position);
        }
    }
    command_fields(ui, command);
    before != (*target, *position, command.clone())
}

fn command_fields(ui: &mut egui::Ui, command: &mut LightCommand) {
    use LightCommand::*;
    match command {
        PlayEffect {
            effect,
            channel,
            follow,
            stack,
        } => {
            choice(ui, "Effect", effect, Effect::ALL);
            ui.label("Channel");
            ui.text_edit_singleline(channel);
            ui.checkbox(follow, "Follow target");
            ui.checkbox(stack, "Allow overlapping instances");
        }
        PlayTimeline {
            timeline,
            channel,
            follow,
            stack,
        } => {
            ui.label("Timeline ID");
            ui.text_edit_singleline(timeline);
            ui.label("Channel");
            ui.text_edit_singleline(channel);
            ui.checkbox(follow, "Follow target");
            ui.checkbox(stack, "Allow overlapping instances");
        }
        StopEffect { channel } => {
            ui.label("Channel");
            ui.text_edit_singleline(channel);
        }
        SetEntityLight { preset, enabled } => {
            choice(ui, "Preset", preset, Preset::ALL);
            ui.checkbox(enabled, "Enabled");
        }
        SetAmbientLight {
            color,
            percent,
            ticks,
        } => {
            ui.color_edit_button_srgb(&mut color.0);
            fade(ui, percent, ticks);
        }
        SetLightGroup {
            group,
            percent,
            ticks,
        } => {
            ui.label("Group");
            ui.text_edit_singleline(group);
            fade(ui, percent, ticks);
        }
        SetEnvironment { style, weather } => {
            choice(ui, "Style", style, Style::ALL);
            choice(ui, "Weather", weather, Weather::ALL);
        }
    }
}
fn fade(ui: &mut egui::Ui, percent: &mut u16, ticks: &mut u16) {
    ui.add(egui::DragValue::new(percent).range(0..=800).suffix("%"));
    ui.add(egui::DragValue::new(ticks).suffix(" ticks"));
}
