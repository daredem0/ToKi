//! Parameter widgets shared by the rule list, node inspector and scene graph.
use super::editor_domain::{scene_switch_spawn_point_ids, FadeOverride};
use egui::Ui;
use std::{collections::BTreeMap, hash::Hash};
use toki_core::{rules::RuleFlagValueSource, DialogId, FlagValue, Scene, SceneId};

pub(super) use super::editor_domain::ActionChoices;

pub(super) fn show_issues(
    ui: &mut Ui,
    choices: ActionChoices<'_>,
    action: &toki_core::rules::RuleAction,
) {
    for message in choices.issues(action) {
        ui.colored_label(ui.visuals().warn_fg_color, message);
    }
}

pub(super) fn switch_scene(
    ui: &mut Ui,
    salt: impl Hash,
    scenes: &[Scene],
    target: &mut SceneId,
    anchor: &mut String,
    fade: FadeOverride<'_>,
) -> bool {
    let mut names: Vec<_> = scenes.iter().map(|s| s.name.as_str()).collect();
    names.sort_unstable();
    let mut selected = target.to_string();
    let mut changed = choose(ui, (&salt, "scene"), "Scene", &mut selected, names);
    if changed {
        *target = selected.into();
    }
    let ids = scene_switch_spawn_point_ids(scenes, target.as_str());
    changed |= choose(
        ui,
        (&salt, "anchor"),
        "Spawn point",
        anchor,
        ids.iter().map(String::as_str),
    );
    changed | edit_fade(ui, fade)
}

fn edit_fade(ui: &mut Ui, mut fade: FadeOverride<'_>) -> bool {
    let mut enabled = fade.enabled();
    let changed = ui.checkbox(&mut enabled, "Override Fade").changed();
    if changed {
        fade.set_enabled(enabled);
    }
    if !enabled {
        return changed;
    }
    let mut duration = fade.duration();
    let edited = ui
        .horizontal(|ui| {
            ui.label("Fade duration");
            ui.add(
                egui::DragValue::new(&mut duration)
                    .range(1..=60_000)
                    .clamp_existing_to_range(false)
                    .suffix(" ms"),
            )
            .changed()
        })
        .inner;
    if edited {
        fade.set_duration(duration);
    }
    changed || edited
}

pub(super) fn start_dialog(
    ui: &mut Ui,
    salt: impl Hash,
    dialog_id: &mut DialogId,
    dialogs: &BTreeMap<String, Vec<String>>,
) -> bool {
    let mut selected = dialog_id.to_string();
    if !choose(
        ui,
        salt,
        "Dialog",
        &mut selected,
        dialogs.keys().map(String::as_str),
    ) {
        return false;
    }
    *dialog_id = selected.into();
    true
}

fn choose<'a>(
    ui: &mut Ui,
    salt: impl Hash,
    label: &str,
    selected: &mut String,
    names: impl IntoIterator<Item = &'a str>,
) -> bool {
    ui.horizontal(|ui| {
        ui.label(label);
        let mut names = names.into_iter().peekable();
        if names.peek().is_none() {
            return ui.text_edit_singleline(selected).changed();
        }
        let mut changed = false;
        egui::ComboBox::from_id_salt(salt)
            .selected_text(if selected.is_empty() {
                "<select>"
            } else {
                selected.as_str()
            })
            .show_ui(ui, |ui| {
                changed |= ui
                    .selectable_value(selected, String::new(), "<select>")
                    .changed();
                for candidate in names {
                    changed |= ui
                        .selectable_value(selected, candidate.to_owned(), candidate)
                        .changed();
                }
            });
        changed
    })
    .inner
}

pub(super) fn flag_name(ui: &mut Ui, flag: &mut String) -> bool {
    ui.horizontal(|ui| {
        ui.label("Flag");
        ui.text_edit_singleline(flag).changed()
    })
    .inner
}

pub(super) fn set_flag(
    ui: &mut Ui,
    salt: impl Hash,
    flag: &mut String,
    value: &mut RuleFlagValueSource,
) -> bool {
    let changed = flag_name(ui, flag);
    changed | value_source(ui, salt, value)
}

pub(super) fn value_source(ui: &mut Ui, salt: impl Hash, value: &mut RuleFlagValueSource) -> bool {
    let expression = matches!(value, RuleFlagValueSource::Expression { .. });
    let mut use_expression = expression;
    ui.horizontal(|ui| {
        ui.label("Value source");
        egui::ComboBox::from_id_salt((&salt, "mode"))
            .selected_text(if expression { "Expression" } else { "Literal" })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut use_expression, false, "Literal");
                ui.selectable_value(&mut use_expression, true, "Expression");
            });
    });
    let changed = expression != use_expression;
    if changed {
        if use_expression {
            value.set_expression(String::new());
        } else {
            value.set_literal(FlagValue::Bool(false));
        }
    }
    let edited = match value {
        RuleFlagValueSource::Literal(literal) => flag_value(ui, (&salt, "literal"), literal),
        RuleFlagValueSource::Expression { expr } => {
            ui.horizontal(|ui| {
                ui.label("Expression");
                ui.text_edit_singleline(expr).changed()
            })
            .inner
        }
    };
    changed || edited
}

pub(super) fn flag_value(ui: &mut Ui, salt: impl Hash, value: &mut FlagValue) -> bool {
    let (label, mut selected) = match value {
        FlagValue::Bool(_) => ("Bool", FlagValue::Bool(false)),
        FlagValue::Int(_) => ("Int", FlagValue::Int(0)),
        FlagValue::String(_) => ("String", FlagValue::String(String::new())),
    };
    ui.horizontal(|ui| {
        ui.label("Value type");
        egui::ComboBox::from_id_salt((salt, "kind"))
            .selected_text(label)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut selected, FlagValue::Bool(false), "Bool");
                ui.selectable_value(&mut selected, FlagValue::Int(0), "Int");
                ui.selectable_value(&mut selected, FlagValue::String(String::new()), "String");
            });
    });
    let changed = std::mem::discriminant(&selected) != std::mem::discriminant(value);
    if changed {
        *value = selected;
    }
    let edited = ui
        .horizontal(|ui| {
            ui.label("Value");
            match value {
                FlagValue::Bool(v) => ui.checkbox(v, "Enabled").changed(),
                FlagValue::Int(v) => ui.add(egui::DragValue::new(v)).changed(),
                FlagValue::String(v) => ui.text_edit_singleline(v).changed(),
            }
        })
        .inner;
    changed || edited
}
