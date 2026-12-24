use super::*;
use crate::editor_services::graph_metadata;
use crate::ui::editor_ui::{DialogEditorState, ProjectRequest};

impl EditorApp {
    pub(super) fn sync_project_resources(&mut self) {
        let (project_palettes, available_dialogs) = self
            .core
            .project_manager
            .get_project_assets_mut()
            .map(|assets| {
                let palettes = assets.load_project_palettes().unwrap_or_default();
                let dialogs = assets
                    .get_dialog_names()
                    .iter()
                    .filter_map(|dialog_id| assets.load_dialog(dialog_id).ok().flatten())
                    .collect::<Vec<_>>();
                (
                    palettes,
                    DialogEditorState::collect_available_dialogs(&dialogs),
                )
            })
            .unwrap_or_default();
        self.tabs
            .ui
            .project
            .set_available_palettes(&project_palettes);
        self.tabs
            .ui
            .project
            .set_available_dialogs(&available_dialogs);

        if let Some(current_project) = self.core.project_manager.current_project.as_ref() {
            let presentation_settings =
                Self::project_indexed_presentation_settings(Some(current_project));
            self.tabs.ui.project.indexed_palette_override =
                presentation_settings.indexed_palette_override.clone();
            self.tabs.ui.project.runtime_post_process = presentation_settings.post_process.clone();
            let views = &mut self.viewport_manager;
            for viewport in [&mut views.scene, &mut views.map_editor]
                .into_iter()
                .flatten()
            {
                viewport.set_available_palettes(&self.tabs.ui.project.available_palettes);
                viewport.set_indexed_presentation_settings(presentation_settings.clone());
                viewport.clear_asset_caches();
            }
        }

        self.panel_coordinator.preview_sprite_frames.clear();
    }

    pub(super) fn refresh_project_assets_after_rescan(&mut self, reload_documents: bool) {
        self.sync_project_resources();
        if !reload_documents {
            return;
        }
        match self.core.project_manager.load_scenes() {
            Ok(loaded_scenes) => {
                self.tabs.ui.load_scenes_from_project(loaded_scenes);
                if let Some(project) = self.core.project_manager.current_project.as_ref() {
                    self.tabs.ui.project.behaviors =
                        crate::editor_services::behaviors::Session::load(project);
                }
                graph_metadata::load_into_ui(
                    &mut self.tabs.ui,
                    self.core.project_manager.current_project.as_ref(),
                );
            }
            Err(error) => tracing::error!("Failed to reload scenes after asset rescan: {}", error),
        }
    }

    pub(super) fn open_project_at_path(&mut self, project_path: std::path::PathBuf) {
        self.request_switch(crate::ui::editor_ui::ProjectDestination::Open(project_path));
    }

    pub(super) fn handle_open_project_request(&mut self) {
        if let Some(config_path) = &self.core.config.project_path {
            tracing::info!("Opening project from config: {:?}", config_path);
            self.open_project_at_path(config_path.clone());
        } else {
            self.pick_and_open_project("Open ToKi Project");
        }
    }

    pub(super) fn handle_browse_for_project_request(&mut self) {
        self.pick_and_open_project("Browse for ToKi Project");
    }

    fn pick_and_open_project(&mut self, title: &str) {
        // GTK applies file filters to folders too. ProjectManager checks
        // for project.toml after the user chooses the project directory.
        if let Some(project_path) = rfd::FileDialog::new().set_title(title).pick_folder() {
            self.open_project_at_path(project_path);
        }
    }

    pub(super) fn save_working_project(&mut self) -> anyhow::Result<()> {
        let ui = &mut self.tabs.ui;
        let manager = &mut self.core.project_manager;
        manager.require_session(ui.project.session)?;
        let project = manager.current_project.as_ref().expect("verified session");
        let mut documents = crate::editor_services::documents::working(ui, project)?;
        let saving_map = crate::ui::editor_ui::has_unsaved_map_editor_changes(ui);
        if saving_map {
            let live = self
                .viewport_manager
                .map_editor
                .as_ref()
                .and_then(|view| view.tilemap());
            documents.map = Some(Self::map_documents(ui, live)?);
        }
        let changes = manager.save_current_project(documents)?;
        if saving_map {
            Self::acknowledge_map(ui);
        }
        crate::editor_services::documents::acknowledge(ui, &changes);
        graph_metadata::persist_views(ui, manager.current_project.as_ref());
        Ok(())
    }

    pub(super) fn handle_save_project_request(&mut self) {
        match self.save_working_project() {
            Ok(()) => tracing::info!("Project saved successfully"),
            Err(error) => {
                let message = format!("Failed to save project. {error:#}");
                tracing::error!("{message}");
                self.tabs.ui.project.error = Some(message);
            }
        }
    }

    pub(super) fn handle_reload_project_assets_request(&mut self) {
        let reload_documents = !self.has_pending_work();
        if let Err(error) = self.core.project_manager.rescan_assets(reload_documents) {
            self.tabs.ui.project.error = Some(format!("Asset refresh failed. {error:#}"));
            tracing::error!("Failed to reload project assets: {}", error);
            return;
        }

        tracing::info!("Reloaded project assets");
        self.refresh_project_assets_after_rescan(reload_documents);
    }

    pub(super) fn handle_init_project_request(&mut self) {
        match EditorConfig::init_default_config() {
            Ok(new_config) => {
                self.core.config = new_config;
                tracing::info!("Config initialized successfully");
            }
            Err(error) => {
                tracing::error!("Failed to initialize config: {}", error);
            }
        }
    }

    pub(super) fn handle_project_requests(&mut self) {
        self.poll_background_task_updates();
        let state = &mut self.tabs.ui.project;
        let request = state.take_request();
        let submitted = state.new_project_submit_requested.take();
        // A modal decision owns this frame. A queued action must never
        // run behind the prompt or carry over into the next session.
        if state.pending_switch.is_some() {
            self.resolve_switch();
            return;
        }
        if std::mem::take(&mut state.cancel_background_task_requested)
            && self.command_coordinator.background_tasks.request_cancel()
        {
            tracing::info!("Background task cancellation requested");
        }
        if let Some(new_project) = submitted {
            self.request_switch(crate::ui::editor_ui::ProjectDestination::Create(
                new_project,
            ));
            return;
        }
        if let Some(request) = request {
            self.dispatch_project_request(request);
        }
    }

    fn dispatch_project_request(&mut self, request: ProjectRequest) {
        use ProjectRequest::*;
        match request {
            NewProject => self.open_creation_dialog(ProjectTemplateKind::Empty),
            NewTopDownProject => self.open_creation_dialog(ProjectTemplateKind::TopDownStarter),
            OpenProject => self.handle_open_project_request(),
            BrowseForProject => self.handle_browse_for_project_request(),
            ReloadProjectAssets => self.handle_reload_project_assets_request(),
            SaveProject => self.handle_save_project_request(),
            PlayScene | InspectScene => self.handle_play_scene_request(request == InspectScene),
            ExportProject => self.handle_export_project_request(),
            InitConfig => self.handle_init_project_request(),
            ValidateAssets => self.handle_validate_assets_request(),
        }
    }

    pub(super) fn handle_validate_assets_request(&mut self) {
        if self.command_coordinator.background_tasks.is_running() {
            tracing::warn!("Cannot validate assets: another background task is running");
            return;
        }

        let Some(project_path) = self.core.config.current_project_path().cloned() else {
            tracing::warn!("No project loaded - cannot validate assets");
            return;
        };

        tracing::info!("Starting asset validation task");
        if let Err(error) = self
            .command_coordinator
            .background_tasks
            .start_validate_assets(ValidateAssetsJob { project_path })
        {
            tracing::error!("Failed to start asset validation task: {}", error);
        } else {
            self.poll_background_task_updates();
        }
    }
}
