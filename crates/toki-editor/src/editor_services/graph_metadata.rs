use crate::{
    config::EditorConfig,
    project::{
        project_data::ProjectEditorMetadata, DialogGraphLayout, Project, SceneGraphLayout,
        UiEditorLayoutState,
    },
    ui::{editor_context::graph_state, editor_ui, rule_graph::RuleGraph, EditorUI},
};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Viewport navigation belongs to the user. Authored graphs stay with the
/// project so another user can open the same unfinished rule chain.
#[derive(Serialize, Deserialize)]
struct Views {
    project: PathBuf,
    scenes: HashMap<String, SceneGraphLayout>,
    dialogs: HashMap<String, DialogGraphLayout>,
    layouts: HashMap<String, UiEditorLayoutState>,
}

fn views_path(project: &Project) -> Result<PathBuf> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    project.path.hash(&mut hasher);
    Ok(EditorConfig::user_directory()?
        .join("views")
        .join(format!("{:016x}.json", hasher.finish())))
}

fn read_views(project: &Project) -> Option<Views> {
    let bytes = std::fs::read(views_path(project).ok()?).ok()?;
    let views: Views = serde_json::from_slice(&bytes).ok()?;
    (views.project == project.path).then_some(views)
}

pub fn load_into_ui(ui: &mut EditorUI, project: Option<&Project>) {
    let mut editor = project
        .map(|p| p.metadata.editor.clone())
        .unwrap_or_default();
    if let Some(views) = project.and_then(read_views) {
        for (name, view) in views.scenes {
            let layout = editor.graph_layouts.entry(name).or_default();
            layout.zoom = view.zoom;
            layout.pan = view.pan;
        }
        editor.dialog_graph_layouts.extend(views.dialogs);
        editor.ui_layout_views.extend(views.layouts);
    }
    editor_ui::load_graph_layouts_from_project(ui, &editor.graph_layouts);
    editor_ui::load_rule_graph_drafts_from_project(ui, &editor.rule_graph_drafts);
    editor_ui::load_dialog_graph_layouts_from_project(ui, &editor.dialog_graph_layouts);
    editor_ui::load_ui_layout_views_from_project(ui, &editor.ui_layout_views);
}

pub fn persist_if_dirty(
    ui: &mut EditorUI,
    project: Option<&mut Project>,
    egui_ctx: &egui::Context,
) {
    if !egui_ctx.input(|input| input.pointer.any_down()) {
        persist_views(ui, project.as_deref());
    }
}

pub(crate) fn persist_views(ui: &mut EditorUI, project: Option<&Project>) {
    if !editor_ui::is_graph_layout_dirty(ui)
        && !editor_ui::is_dialog_graph_layout_dirty(ui)
        && !editor_ui::is_ui_layout_view_dirty(ui)
    {
        return;
    }
    let Some(project) = project else {
        return;
    };
    if ui.project.session.is_some_and(|id| id != project.session) {
        return;
    }
    match write_views(ui, project) {
        Ok(()) => {
            editor_ui::clear_graph_layout_dirty(ui);
            editor_ui::clear_dialog_graph_layout_dirty(ui);
            editor_ui::clear_ui_layout_view_dirty(ui);
        }
        Err(error) => tracing::warn!("Failed to save personal views: {error}"),
    }
}

fn write_views(ui: &EditorUI, project: &Project) -> Result<()> {
    let mut scenes = editor_ui::export_graph_layouts_for_project(ui);
    let pending = &graph_state(ui).awaiting_scene_save;
    if !pending.is_empty() {
        let mut previous = read_views(project)
            .map(|views| views.scenes)
            .unwrap_or_default();
        for name in pending {
            scenes.remove(name);
            if let Some(saved) = previous.remove(name) {
                scenes.insert(name.clone(), saved);
            }
        }
    }
    for view in scenes.values_mut() {
        view.node_positions.clear();
    }
    let views = Views {
        project: project.path.clone(),
        scenes,
        dialogs: editor_ui::export_dialog_graph_layouts_for_project(ui),
        layouts: editor_ui::export_ui_layout_views_for_project(ui),
    };
    let path = views_path(project)?;
    let dir = path.parent().expect("views directory");
    std::fs::create_dir_all(dir)?;
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer(&mut file, &views)?;
    file.persist(path)?;
    Ok(())
}

pub(crate) fn authored(ui: &EditorUI, project: &Project) -> ProjectEditorMetadata {
    let mut editor = project.metadata.editor.clone();
    let state = graph_state(ui);
    for scene in &ui.scenes {
        let name = &scene.name;
        let Some(graph) = state.rule_graphs_by_scene.get(name) else {
            if state.awaiting_scene_save.contains(name) {
                editor.rule_graph_drafts.remove(name);
                editor.graph_layouts.remove(name);
            }
            continue;
        };
        let saved = editor.rule_graph_drafts.get(name);
        if saved == Some(graph)
            || (saved.is_none() && graph == &RuleGraph::from_rule_set(&scene.rules))
        {
            continue;
        }
        editor.rule_graph_drafts.insert(name.clone(), graph.clone());
        if let Some(layout) = state.layouts_by_scene.get(name) {
            let published = editor.graph_layouts.entry(name.clone()).or_default();
            published.node_positions.clone_from(&layout.node_positions);
        }
    }
    editor
}

#[cfg(test)]
pub fn copy_ui_into_project(ui: &EditorUI, project: &mut Project) {
    project.metadata.editor = authored(ui, project);
}
