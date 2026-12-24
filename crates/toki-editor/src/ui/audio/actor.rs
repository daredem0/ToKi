use crate::ui::editor_domain::{animation_state_label, animation_state_options};
use egui::Ui;
use toki_core::animation::FrameCounts;
use toki_core::audio::{ActorCues, CueKind::OneShot, FrameCue, WeaponCues};

pub(in crate::ui) fn edit(
    ui: &mut Ui,
    profile: &mut Option<Box<ActorCues>>,
    frames: &FrameCounts,
) -> bool {
    let mut cues = profile.as_deref().cloned().unwrap_or_default();
    ui.collapsing("Movement sounds", |ui| {
        ui.small("Cues override matching files. Footsteps use the movement trigger.");
        super::optional(ui, "Footstep", &mut cues.footstep, OneShot);
        super::optional(ui, "Collision", &mut cues.collision, OneShot);
    });
    if !frames.is_empty() || !cues.markers.is_empty() {
        ui.collapsing("Animation sounds", |ui| {
            markers(ui, &mut cues.markers, frames);
        });
    }
    ui.collapsing("Combat sounds", |ui| {
        ui.small(
            "Swing plays once per accepted attack. Each hit can play an impact and a reaction.",
        );
        super::optional(ui, "Swing", &mut cues.swing, OneShot);
        super::optional(ui, "Impact", &mut cues.impact, OneShot);
        super::optional(ui, "Hurt", &mut cues.hurt, OneShot);
        super::optional(ui, "Death", &mut cues.death, OneShot);
        ui.collapsing("Weapon overrides", |ui| {
            ui.small("First owned item wins. Empty slots inherit this actor’s defaults.");
            weapons(ui, &mut cues.weapons);
        });
    });
    let next = (cues != ActorCues::default()).then(|| Box::new(cues));
    if *profile == next {
        return false;
    }
    *profile = next;
    true
}

fn weapons(ui: &mut Ui, items: &mut Vec<WeaponCues>) {
    let mut remove = None;
    let mut promote = None;
    for (i, w) in items.iter_mut().enumerate() {
        ui.push_id(&w.item, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.strong(&w.item);
                if ui
                    .add_enabled(i > 0, egui::Button::new("Move up"))
                    .clicked()
                {
                    promote = Some(i);
                }
                if ui.small_button("Remove").clicked() {
                    remove = Some(i);
                }
            });
            super::optional(ui, "Swing", &mut w.swing, OneShot);
            super::optional(ui, "Impact", &mut w.impact, OneShot);
        });
    }
    if let Some(i) = promote {
        items.swap(i, i - 1);
    }
    if let Some(i) = remove {
        items.remove(i);
    }
    let id = ui.make_persistent_id("new-weapon");
    let mut name = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_default();
    ui.horizontal_wrapped(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut name)
                .desired_width(140.)
                .hint_text("Inventory item ID"),
        );
        let item = name.trim();
        let unique = !item.is_empty() && items.iter().all(|i| i.item != item);
        if ui
            .add_enabled(unique, egui::Button::new("Add item"))
            .clicked()
        {
            items.push(WeaponCues {
                item: item.to_owned(),
                ..Default::default()
            });
            name.clear();
        }
    });
    ui.data_mut(|d| d.insert_temp(id, name));
}

fn markers(ui: &mut Ui, markers: &mut Vec<FrameCue>, counts: &FrameCounts) {
    ui.small("Play when entering a frame, starting at 0. A looping animation plays it every time.");
    let mut remove = None;
    let states: Vec<_> = animation_state_options()
        .into_iter()
        .filter(|s| counts.get(s).is_some_and(|&n| n > 0))
        .collect();
    for (i, m) in markers.iter_mut().enumerate() {
        ui.push_id(i, |ui| {
            ui.horizontal_wrapped(|ui| {
                egui::ComboBox::from_id_salt("clip")
                    .selected_text(animation_state_label(m.state))
                    .show_ui(ui, |ui| {
                        for &state in &states {
                            if ui
                                .selectable_value(&mut m.state, state, animation_state_label(state))
                                .changed()
                            {
                                m.frame = 0;
                            }
                        }
                    });
                match counts.get(&m.state).copied().filter(|&n| n > 0) {
                    Some(count) => {
                        let end = u16::try_from(count - 1).unwrap_or(u16::MAX);
                        ui.add(
                            egui::DragValue::new(&mut m.frame)
                                .range(0..=end)
                                .clamp_existing_to_range(false)
                                .prefix("Frame ")
                                .suffix(format!(" / {end}")),
                        );
                        if m.frame > end {
                            ui.colored_label(ui.visuals().warn_fg_color, "Frame missing");
                        }
                    }
                    None => {
                        ui.colored_label(ui.visuals().warn_fg_color, "Clip missing");
                    }
                }
                if ui.small_button("Remove").clicked() {
                    remove = Some(i);
                }
            });
            super::picker(ui, "Cue", &mut m.cue, OneShot, false);
        });
    }
    if let Some(i) = remove {
        markers.remove(i);
    }
    let library = super::catalog(ui.ctx());
    let first = library.iter().find(|c| c.kind == OneShot);
    if let (Some(&state), Some(cue)) = (states.first(), first) {
        if ui.button("Add frame sound").clicked() {
            markers.push(FrameCue {
                state,
                frame: 0,
                cue: cue.id.clone(),
            });
        }
    } else if states.is_empty() {
        ui.small("Add an animation with at least one frame first.");
    } else {
        ui.small("Create a one-shot in View → Audio · Sound cues first.");
    }
}
