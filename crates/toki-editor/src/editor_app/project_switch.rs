use super::*;
use crate::ui::{
    editor_context as context,
    editor_ui::{PendingSwitch, ProjectDestination, SwitchDecision},
};
use anyhow::Context;

impl EditorApp {
    pub(super) fn request_switch(&mut self, destination: ProjectDestination) {
        if self.has_pending_work() {
            self.tabs.ui.project.pending_switch = Some(PendingSwitch {
                destination,
                decision: None,
                error: None,
            });
            return;
        }
        if let Err(error) = self.switch_to(&destination) {
            self.tabs.ui.project.error = Some(format!("Could not open project. {error:#}"));
        }
    }

    pub(super) fn resolve_switch(&mut self) {
        let Some(mut pending) = self.tabs.ui.project.pending_switch.take() else {
            return;
        };
        let Some(decision) = pending.decision.take() else {
            self.tabs.ui.project.pending_switch = Some(pending);
            return;
        };
        if decision == SwitchDecision::Cancel {
            return;
        }
        let result = match decision {
            SwitchDecision::Save => self.save_before_switch(),
            _ => Ok(()),
        }
        .and_then(|_| self.switch_to(&pending.destination));
        if let Err(error) = result {
            pending.error = Some(format!("{error:#}"));
            self.tabs.ui.project.pending_switch = Some(pending);
        }
    }

    pub(super) fn has_pending_work(&self) -> bool {
        let ui = &self.tabs.ui;
        self.core
            .project_manager
            .current_project
            .as_ref()
            .is_some_and(|p| {
                p.is_dirty
                    || graph_metadata::authored(ui, p).rule_graph_drafts
                        != p.metadata.editor.rule_graph_drafts
            })
            || ui.project.linked.is_dirty()
            || ui.project.behaviors.is_dirty()
            || context::map_state(ui).dirty
            || context::ui_editor_state(ui).ui.dirty
            || context::dialog_state(ui).dirty
            || Self::unsaved_tool(ui).is_some()
            || self.has_unsaved_scenes()
    }

    pub(super) fn has_unsaved_scenes(&self) -> bool {
        let manager = &self.core.project_manager;
        let (Some(project), Some(assets)) =
            (&manager.current_project, manager.get_project_assets())
        else {
            return false;
        };
        self.tabs.ui.scenes.iter().any(|scene| {
            let Some(saved) = assets
                .scenes
                .get(&scene.name)
                .filter(|asset| project.has_scene_file(&asset.path))
                .and_then(|asset| asset.scene.as_ref())
            else {
                return true;
            };
            serde_json::to_value(scene).ok() != serde_json::to_value(saved).ok()
        })
    }

    fn unsaved_tool(ui: &EditorUI) -> Option<&'static str> {
        if context::sprite_state(ui)
            .canvases
            .iter()
            .any(|canvas| canvas.dirty)
        {
            return Some("sprite");
        }
        if context::animation_state(ui).authoring.dirty {
            return Some("animation");
        }
        if context::entity_editor_state(ui).is_dirty() {
            return Some("entity definition");
        }
        if ui.audio.is_dirty() {
            return Some("sound cue");
        }
        None
    }

    fn save_before_switch(&mut self) -> Result<()> {
        if let Some(tool) = Self::unsaved_tool(&self.tabs.ui) {
            anyhow::bail!("Save the {tool} in its editor before switching projects.");
        }
        self.save_working_project().context("Project save failed")
    }

    fn switch_to(&mut self, destination: &ProjectDestination) -> Result<()> {
        let mut candidate = self.core.project_manager.candidate();
        let game = match destination {
            ProjectDestination::Open(path) => candidate.open_project(path.clone())?,
            ProjectDestination::Create(request) => candidate.create_new_project_with_template(
                request.name.clone(),
                request.parent_path.clone(),
                request.template,
            )?,
        };
        let scenes = candidate.load_scenes()?;
        let project = candidate
            .current_project
            .as_ref()
            .context("Missing project")?;
        let viewports = self.prepare_viewports(game, project)?;
        let mut ui = EditorUI::new();
        ui.apply_config(&self.core.config);
        ui.project.session = Some(project.session);
        ui.project.behaviors = crate::editor_services::behaviors::Session::load(project);
        ui.set_title(&project.name);
        ui.load_scenes_from_project(scenes);
        graph_metadata::load_into_ui(&mut ui, Some(project));

        // Nothing above retired the old session. Drop its receivers and tabs
        // together so a late completion cannot attach to the same path again.
        self.command_coordinator.background_tasks.request_cancel();
        self.command_coordinator = EditorCommandCoordinator::default();
        self.project_session.last_loaded_active_scene = None;
        self.project_session.loaded_scene_maps.clear();
        self.panel_coordinator = EditorPanelCoordinator::default();
        ui.playtest = self.tabs.ui.playtest.next_project();
        self.tabs.ui = ui;
        self.viewport_manager = viewports;
        self.core.config.set_project_path(project.path.clone());
        self.core.project_manager = candidate;
        self.sync_project_resources();
        if let Err(error) = self.core.config.save() {
            tracing::warn!("Failed to save recent projects: {error}");
        }
        Ok(())
    }

    fn prepare_viewports(
        &self,
        game: GameState,
        project: &crate::project::Project,
    ) -> Result<EditorViewportManager> {
        if self.platform.renderer.is_none() {
            return Ok(EditorViewportManager::default());
        }
        let display = &project.metadata.runtime.display;
        let scene = SceneViewport::with_game_state_and_resolution(
            game,
            display.resolution_width,
            display.resolution_height,
        )?;
        let scene = self
            .initialize_viewport(|| Ok(scene), "scene viewport")
            .context("Failed to prepare the scene viewport")?;
        let mut map = self
            .initialize_viewport(
                || SceneViewport::with_game_state_responsive(GameState::new_empty()),
                "map editor viewport",
            )
            .context("Failed to prepare the map viewport")?;
        map.set_clear_color(wgpu::Color::TRANSPARENT);
        map.set_ui_background_fill(None);
        Ok(EditorViewportManager {
            scene: Some(scene),
            map_editor: Some(map),
        })
    }
}
