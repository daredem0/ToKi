use toki_core::project_runtime::{ActionKey, Controls};

pub(super) fn render(ui: &mut egui::Ui, layout: &mut Controls) -> bool {
    let before = *layout;
    ui.collapsing("Player controls", |ui| {
        ui.label("Move with WASD. Interact with E.");
        ui.horizontal_wrapped(|ui| {
            if ui.button("Classic").clicked() {
                *layout = Controls::default();
            }
            if ui.button("1 / 2 / Space").clicked() {
                *layout = Controls::action_layout();
            }
        });
        let mut primary = Some(layout.primary);
        binding(ui, "Primary", &mut primary, true);
        layout.primary = primary.unwrap_or(layout.primary);
        binding(ui, "Secondary", &mut layout.secondary, false);
        binding(ui, "Dodge", &mut layout.dodge, false);
        if layout.dodge.is_some() {
            ui.checkbox(&mut layout.backstep, "Backstep away from facing");
            ui.label(if layout.backstep {
                "Press Dodge to retreat without turning. Use directional clips."
            } else {
                "Hold a direction and press Dodge."
            });
            ui.weak("60 ticks = 1 second.");
            tuning(ui, "Distance (px)", &mut layout.distance, 1..=256);
            tuning(ui, "Duration (ticks)", &mut layout.duration, 1..=120);
            tuning(ui, "Cooldown (ticks)", &mut layout.cooldown, 1..=u16::MAX);
        }
        if let Err(e) = layout.validate() {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                format!("{e}. The previous controls remain active."),
            );
        }
    });
    before != *layout
}

fn binding(ui: &mut egui::Ui, name: &str, key: &mut Option<ActionKey>, required: bool) {
    egui::ComboBox::from_label(name)
        .selected_text(key.map_or("Off", ActionKey::label))
        .show_ui(ui, |ui| {
            if !required {
                ui.selectable_value(key, None, "Off");
            }
            for candidate in ActionKey::ALL {
                ui.selectable_value(key, Some(candidate), candidate.label());
            }
        });
}

fn tuning(ui: &mut egui::Ui, name: &str, amount: &mut u16, range: std::ops::RangeInclusive<u16>) {
    ui.horizontal(|ui| {
        ui.label(name);
        ui.add(egui::DragValue::new(amount).range(range));
    });
}
