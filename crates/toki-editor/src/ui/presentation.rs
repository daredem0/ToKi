//! Edit ordinary scene data through the same undoable command as player entry.
use super::{undo_redo::EditorCommand, EditorUI};
use crate::editor_services::commands;
use egui::{ComboBox, DragValue, Ui};
use toki_core::{
    presentation::{Presentation, Shot},
    Scene,
};

fn destinations<'a>(scenes: &'a [Scene], source: &str) -> Vec<&'a Scene> {
    let mut targets: Vec<_> = scenes
        .iter()
        .filter(|s| s.name != source && !s.anchors.is_empty())
        .collect();
    targets.sort_by_key(|s| &s.name);
    targets
}

fn new_sequence(target: &Scene) -> Presentation {
    Presentation {
        entry_menu: None,
        duration_ticks: 300,
        skip_hold_ticks: 30,
        next_scene: target.name.clone().into(),
        spawn_point_id: target.anchors[0].id.clone(),
        shots: vec![Shot {
            at_tick: 0,
            camera_origin: glam::IVec2::ZERO,
        }],
    }
}

fn apply_change(editor: &mut EditorUI, scene: &Scene, data: Option<Presentation>) -> bool {
    if data == scene.presentation {
        return false;
    }
    let mut updated = scene.clone();
    updated.presentation = data;
    commands::execute(
        editor,
        EditorCommand::update_scene(&scene.name, scene.clone(), updated),
    )
}

pub(crate) fn inspector(
    ui: &mut Ui,
    editor: &mut EditorUI,
    scene: &Scene,
    screens: &[toki_core::menu::MenuScreenDefinition],
) -> bool {
    ui.collapsing("Presentation", |ui| {
        ui.small(
            "Frame rules and animation continue. Gameplay and the player sprite are suspended.",
        );
        let choices = destinations(&editor.scenes, &scene.name);
        let Some(mut data) = scene.presentation.clone() else {
            let Some(first) = choices.first() else {
                ui.label("Add a spawn point to a different scene first.");
                return false;
            };
            return ui.button("Create presentation").clicked()
                && apply_change(editor, scene, Some(new_sequence(first)));
        };
        ComboBox::from_label("Entry menu")
            .selected_text(data.entry_menu.as_deref().unwrap_or("Play immediately"))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut data.entry_menu, None, "Play immediately");
                for screen in screens {
                    ui.selectable_value(&mut data.entry_menu, Some(screen.id.clone()), &screen.id);
                }
            });
        if data.entry_menu.is_some() {
            ui.small("Close UI begins playback. Back stays on the first screen.");
        }
        timing(ui, &mut data);
        continuation(ui, &choices, &mut data);
        edit_shots(ui, &mut data);
        if ui.button("Remove presentation").clicked() {
            return apply_change(editor, scene, None);
        }
        apply_change(editor, scene, Some(data))
    })
    .body_returned
    .unwrap_or(false)
}

fn timing(ui: &mut Ui, data: &mut Presentation) {
    let min_ticks = data
        .shots
        .last()
        .map_or(1, |shot| shot.at_tick.saturating_add(1));
    ui.horizontal(|ui| {
        ui.label("Duration");
        ui.add(
            DragValue::new(&mut data.duration_ticks)
                .range(min_ticks..=u32::MAX)
                .suffix(" ticks"),
        );
    });
    ui.horizontal(|ui| {
        ui.label("Hold Enter");
        ui.add(
            DragValue::new(&mut data.skip_hold_ticks)
                .range(1..=u32::MAX)
                .suffix(" ticks"),
        );
    });
    if data.skip_hold_ticks > data.duration_ticks {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            "The scene will finish before a skip can complete.",
        );
    }
}

fn continuation(ui: &mut Ui, choices: &[&Scene], data: &mut Presentation) {
    ComboBox::from_label("Next scene")
        .selected_text(data.next_scene.as_str())
        .show_ui(ui, |ui| {
            for target in choices {
                if ui
                    .selectable_value(
                        &mut data.next_scene,
                        target.name.clone().into(),
                        &target.name,
                    )
                    .changed()
                {
                    data.spawn_point_id.clone_from(&target.anchors[0].id);
                }
            }
        });
    let target = choices
        .iter()
        .copied()
        .find(|s| s.name == data.next_scene.as_str());
    if let Some(target) = target {
        ComboBox::from_label("Spawn point")
            .selected_text(&data.spawn_point_id)
            .show_ui(ui, |ui| {
                for anchor in &target.anchors {
                    ui.selectable_value(&mut data.spawn_point_id, anchor.id.clone(), &anchor.id);
                }
            });
    }
    if let Err(message) = data.validate_destination(target) {
        ui.colored_label(ui.visuals().warn_fg_color, message.to_string());
    }
}

fn edit_shots(ui: &mut Ui, data: &mut Presentation) {
    ui.separator();
    ui.label("Camera cuts");
    ui.small("Set the first visible tick and the top left corner in world pixels.");
    let mut remove = None;
    for index in 0..data.shots.len() {
        let start = if index == 0 {
            0
        } else {
            data.shots[index - 1].at_tick + 1
        };
        let end = data
            .shots
            .get(index + 1)
            .map_or(data.duration_ticks, |s| s.at_tick)
            - 1;
        ui.push_id(index, |ui| {
            let shot = &mut data.shots[index];
            ui.horizontal_wrapped(|ui| {
                ui.add_enabled(
                    index != 0,
                    DragValue::new(&mut shot.at_tick)
                        .prefix("t ")
                        .range(start..=end),
                );
                ui.add(
                    DragValue::new(&mut shot.camera_origin.x)
                        .prefix("x ")
                        .range(0..=i32::MAX),
                );
                ui.add(
                    DragValue::new(&mut shot.camera_origin.y)
                        .prefix("y ")
                        .range(0..=i32::MAX),
                );
                if index > 0 && ui.small_button("Remove").clicked() {
                    remove = Some(index);
                }
            });
        });
    }
    if let Some(index) = remove {
        data.shots.remove(index);
    }
    let Some(last) = data.shots.last() else {
        return;
    };
    let remaining = data.duration_ticks - last.at_tick;
    if ui
        .add_enabled(remaining >= 2, egui::Button::new("Add cut"))
        .on_disabled_hover_text("Increase the duration first.")
        .clicked()
    {
        data.shots.push(Shot {
            at_tick: last.at_tick + remaining / 2,
            camera_origin: last.camera_origin,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use toki_core::scene::{SceneAnchor, SceneAnchorKind};

    #[test]
    fn presentation_inspector_only_offers_other_rooms_with_anchors_and_undoes_changes() {
        let mut editor = EditorUI::new();
        let source = editor.scenes[0].clone();
        let mut target = Scene::new("Destination".into());
        target.add_anchor(SceneAnchor {
            id: "door".into(),
            kind: SceneAnchorKind::SpawnPoint,
            position: glam::IVec2::ZERO,
            facing: None,
        });
        editor.scenes.push(Scene::new("Empty".into()));
        editor.scenes.push(target);
        let available = destinations(&editor.scenes, &source.name);
        assert_eq!(available.len(), 1);
        let data = new_sequence(available[0]);
        assert!(data.validate(&source.name).is_ok());
        assert_eq!(data.spawn_point_id, "door");
        assert!(apply_change(&mut editor, &source, Some(data.clone())));
        assert_eq!(editor.scenes[0].presentation, Some(data.clone()));
        assert!(commands::undo(&mut editor, None));
        assert_eq!(editor.scenes[0].presentation, None);
        assert!(commands::redo(&mut editor, None));
        assert_eq!(editor.scenes[0].presentation, Some(data));
    }
}
