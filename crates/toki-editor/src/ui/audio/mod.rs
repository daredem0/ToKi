//! Shared picker for all rule, entity, scene and weather editors.
mod library;
pub(super) use library::Library;
use std::sync::Arc;
use toki_audio::CueCatalog;
use toki_core::audio::{CueId, CueKind, PlayCue};

pub(super) fn catalog(ctx: &egui::Context) -> Arc<CueCatalog> {
    ctx.data(|d| d.get_temp(egui::Id::new("cue-catalog")))
        .unwrap_or_default()
}

fn picker(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut CueId,
    kind: CueKind,
    can_clear: bool,
) -> bool {
    let before = value.clone();
    let lib = catalog(ui.ctx());
    ui.push_id(label, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(label);
            egui::ComboBox::from_id_salt("choice")
                .selected_text(if value.is_empty() {
                    "None"
                } else {
                    value.as_str()
                })
                .show_ui(ui, |ui| {
                    if can_clear {
                        ui.selectable_value(value, CueId::default(), "None");
                    }
                    for cue in lib.iter().filter(|c| c.kind == kind) {
                        ui.selectable_value(value, cue.id.clone(), cue.id.as_str());
                    }
                });
            if !value.is_empty() {
                if let Err(why) = lib.check(value, kind) {
                    ui.colored_label(ui.visuals().warn_fg_color, why);
                } else if ui.small_button("Listen").clicked() {
                    audition(ui.ctx(), value.clone(), 100);
                }
            }
        });
    });
    before != *value
}

pub(super) fn audition(ctx: &egui::Context, id: CueId, gain: u8) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("listen-cue"), (id, gain)));
    ctx.request_repaint();
}

pub(super) fn action(ui: &mut egui::Ui, action: &mut PlayCue) -> bool {
    let before = action.clone();
    picker(ui, "Cue", &mut action.cue, CueKind::OneShot, false);
    let mut at = action.target.is_some();
    if ui.checkbox(&mut at, "At entity").changed() {
        action.target = at.then_some(toki_core::rules::RuleTarget::Player);
    }
    if let Some(target) = &mut action.target {
        super::spatial::sound_source(ui, target);
    }
    ui.add(egui::Slider::new(&mut action.gain, 0..=100).text("Gain %"));
    ui.horizontal(|ui| {
        ui.label("Delay in ticks");
        ui.add(egui::DragValue::new(&mut action.delay_ticks));
    });
    let mut group = action
        .cancel_group
        .as_ref()
        .map(ToString::to_string)
        .unwrap_or_default();
    if ui
        .add(egui::TextEdit::singleline(&mut group).hint_text("Optional cancel group"))
        .changed()
    {
        action.cancel_group = (!group.is_empty()).then(|| group.into());
    }
    *action != before
}

mod controls;
mod preview;
mod window;
pub(super) use window::Workspace;

pub(super) fn audition_clip(ctx: &egui::Context, id: toki_core::audio::ClipId, gain: u8) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("listen-clip"), (id, gain)));
    ctx.request_repaint();
}

mod actor;
pub(super) use actor::edit as edit_actor;
mod emitters;
pub(super) use emitters::edit as edit_emitters;

pub(super) fn optional(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut Option<CueId>,
    kind: CueKind,
) -> bool {
    let mut selected = value.clone().unwrap_or_default();
    if !picker(ui, label, &mut selected, kind, true) {
        return false;
    }
    *value = (!selected.is_empty()).then_some(selected);
    true
}

pub(super) fn group(ui: &mut egui::Ui, id: &mut toki_core::audio::CueGroupId) -> bool {
    let mut name = id.as_str().to_owned();
    ui.label("Cancel group");
    let changed = ui
        .add(egui::TextEdit::singleline(&mut name).hint_text("Group ID"))
        .changed();
    if changed {
        *id = name.into();
    }
    ui.small("Cancels earlier requests in this group that have not started yet.");
    changed
}
