//! Prepare a scene deletion without changing the open documents or disk.
use crate::{
    project::{scene_deletion::SceneDeletion, Project},
    ui::{
        editor_context::graph_state,
        editor_ui::{EditorUI, Selection},
        undo_redo::{DeleteSceneCommandData, EditorCommand, SceneSnapshot},
    },
};

pub fn build_delete_scene_command(
    ui: &EditorUI,
    project: &Project,
    scene_name: &str,
) -> Result<EditorCommand, String> {
    if ui.project.linked.is_dirty() {
        return Err("Save the pending flag edits before deleting a scene.".into());
    }
    let index = ui
        .scenes
        .iter()
        .position(|scene| scene.name == scene_name)
        .ok_or_else(|| format!("Scene '{scene_name}' not found"))?;
    let active_scene_after = if ui.active_scene.as_deref() == Some(scene_name) {
        ui.scenes
            .iter()
            .find(|s| s.name != scene_name)
            .map(|s| s.name.clone())
    } else {
        ui.active_scene.clone()
    };
    let deletion = SceneDeletion::plan(project, scene_name, active_scene_after.clone())
        .map_err(|error| format!("Cannot delete '{scene_name}'. {error:#}"))?;
    let graph = graph_state(ui);
    Ok(EditorCommand::delete_scene(DeleteSceneCommandData {
        removed_scene: SceneSnapshot {
            index,
            scene: ui.scenes[index].clone(),
        },
        active_scene_before: ui.active_scene.clone(),
        selection_before: ui.selection.clone(),
        selection_after: active_scene_after.clone().map(Selection::Scene),
        active_scene_after,
        deletion,
        graph: graph.rule_graphs_by_scene.get(scene_name).cloned(),
        layout: graph.layouts_by_scene.get(scene_name).cloned(),
        pending: graph.awaiting_scene_save.contains(scene_name),
    }))
}
