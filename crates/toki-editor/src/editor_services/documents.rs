//! Translate editor state to the documents owned by one synchronous save.
use crate::{
    project::{
        save::{self, WorkingDocuments},
        Project, ProjectAssets,
    },
    ui::{editor_context as context, EditorUI},
};
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use toki_core::{dialog::DialogTree, ui_layout::UiLayoutAsset};

pub(super) fn layout_path(ui: &EditorUI, root: &Path, layout: &UiLayoutAsset) -> Result<PathBuf> {
    let loaded = context::ui_editor_state(ui).ui.loaded_layout_id.as_deref();
    save::check_destination(root, "ui", loaded, layout.id.as_str())
}

pub(super) fn dialog_path(ui: &EditorUI, root: &Path, dialog: &DialogTree) -> Result<PathBuf> {
    let loaded = context::dialog_state(ui).loaded_dialog_id.as_deref();
    save::check_destination(root, "dialogs", loaded, dialog.id.as_str())
}

pub(crate) fn save_layout(
    ui: &mut EditorUI,
    assets: &mut ProjectAssets,
    layout: &UiLayoutAsset,
) -> Result<()> {
    assets.require_owner(ui.project.session)?;
    layout_path(ui, &assets.project_path, layout)?;
    let changes = assets.save_ui_layout(layout)?;
    ui.project.linked.record_published(&changes);
    Ok(())
}

pub(crate) fn save_dialog(
    ui: &mut EditorUI,
    assets: &mut ProjectAssets,
    dialog: &DialogTree,
) -> Result<()> {
    assets.require_owner(ui.project.session)?;
    dialog_path(ui, &assets.project_path, dialog)?;
    let changes = assets.save_dialog(dialog)?;
    ui.project.linked.record_published(&changes);
    Ok(())
}

pub(crate) fn working<'a>(ui: &'a EditorUI, project: &Project) -> Result<WorkingDocuments<'a>> {
    super::flags::check_removed_ids(ui, project)?;
    let layout = &context::ui_editor_state(ui).ui;
    let dialog = context::dialog_state(ui);
    let layout_doc = dirty_draft(layout.dirty, &layout.draft, "UI layout")?;
    let dialog_doc = dirty_draft(dialog.dirty, &dialog.draft, "dialog")?;
    if let Some(doc) = layout_doc {
        layout_path(ui, &project.path, doc)?;
    }
    if let Some(doc) = dialog_doc {
        dialog_path(ui, &project.path, doc)?;
    }
    Ok(WorkingDocuments {
        map: None,
        extra: other_documents(ui, project, layout_doc, dialog_doc)?,
        scenes: &ui.scenes,
        editor: Some(super::graph_metadata::authored(ui, project)),
        layout: layout_doc,
        dialog: dialog_doc,
    })
}

fn other_documents(
    ui: &EditorUI,
    project: &Project,
    layout: Option<&UiLayoutAsset>,
    dialog: Option<&DialogTree>,
) -> Result<Vec<crate::project::files::ProjectFileChange>> {
    let mut extra = Vec::new();
    if let Some(change) = ui.project.behaviors.change(project)? {
        ui.project.behaviors.library().check_links(ui)?;
        extra.push(change);
    }
    for change in ui.project.linked.changes() {
        change.verify(&project.path)?;
        let path = &change.relative_path;
        let active_layout = layout.is_some_and(|doc| {
            path == &toki_core::project_assets::ui_layout_file_path(
                std::path::Path::new(""),
                doc.id.as_str(),
            )
        });
        let active_dialog = dialog.is_some_and(|doc| {
            path == &toki_core::project_assets::dialog_file_path(
                std::path::Path::new(""),
                doc.id.as_str(),
            )
        });
        if !active_layout && !active_dialog {
            extra.push(change.clone());
        }
    }
    Ok(extra)
}

fn dirty_draft<'a, T>(dirty: bool, draft: &'a Option<T>, name: &str) -> Result<Option<&'a T>> {
    if !dirty {
        return Ok(None);
    }
    draft
        .as_ref()
        .map(Some)
        .with_context(|| format!("Missing unsaved {name} draft"))
}

/// The caller retains exclusive access to the editor from capture to acknowledgement.
pub(crate) fn acknowledge(ui: &mut EditorUI, changes: &[crate::project::files::ProjectFileChange]) {
    ui.project.linked.acknowledge(changes);
    ui.project.behaviors.acknowledge(changes);
    let layout = &mut context::ui_editor_state_mut(ui).ui;
    if layout.dirty {
        let id = layout.draft.as_ref().map(|doc| doc.id.to_string());
        layout.selected_layout_id = id.clone();
        layout.loaded_layout_id = id;
        layout.dirty = false;
        layout.status_message = Some("UI layout saved".into());
    }
    let dialog = context::dialog_state_mut(ui);
    if dialog.dirty {
        let id = dialog.draft.as_ref().map(|doc| doc.id.to_string());
        dialog.selected_dialog_id = id.clone();
        dialog.loaded_dialog_id = id;
        dialog.dirty = false;
        dialog.status_message = Some("Dialog saved".into());
    }
    let graph = context::graph_state_mut(ui);
    if !graph.awaiting_scene_save.is_empty() {
        graph.layout_dirty = true;
        graph.awaiting_scene_save.clear();
    }
}

pub(crate) fn open_layout(ui: &mut EditorUI, assets: &mut ProjectAssets, id: &str) -> Result<()> {
    assets.require_owner(ui.project.session)?;
    let path = crate::project::save::asset_path("ui", id)?;
    let pending = ui.project.linked.pending(&path);
    let doc = match pending {
        Some(text) => serde_json::from_str(text)?,
        None => assets
            .load_ui_layout(id)?
            .with_context(|| format!("Missing UI layout '{id}'"))?,
    };
    let dirty = pending.is_some();
    let state = &mut context::ui_editor_state_mut(ui).ui;
    if state.dirty {
        anyhow::ensure!(
            state.selected_layout_id.as_deref() == Some(id),
            "Save the current UI layout first."
        );
        return Ok(());
    }
    state.load_layout(doc);
    state.dirty = dirty;
    Ok(())
}

pub(crate) fn open_dialog(ui: &mut EditorUI, assets: &mut ProjectAssets, id: &str) -> Result<()> {
    assets.require_owner(ui.project.session)?;
    let path = crate::project::save::asset_path("dialogs", id)?;
    let pending = ui.project.linked.pending(&path);
    let doc = match pending {
        Some(text) => serde_json::from_str(text)?,
        None => assets
            .load_dialog(id)?
            .with_context(|| format!("Missing dialog '{id}'"))?,
    };
    let dirty = pending.is_some();
    let state = context::dialog_state_mut(ui);
    if state.dirty {
        anyhow::ensure!(
            state.selected_dialog_id.as_deref() == Some(id),
            "Save the current dialog first."
        );
        return Ok(());
    }
    state.load_dialog(doc);
    state.dirty = dirty;
    Ok(())
}

/// The live asset is temporarily out of its panel while rendering. Queue the
/// complete save so the normal handler can borrow every draft after the frame.
pub(crate) fn request_linked_save(ui: &mut EditorUI) -> bool {
    if !ui.project.linked.is_dirty() {
        return false;
    }
    ui.project
        .request(crate::ui::editor_ui::ProjectRequest::SaveProject);
    true
}
