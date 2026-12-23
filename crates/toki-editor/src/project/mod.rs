pub mod assets;
pub mod export;
pub(crate) mod files;
pub mod manager;
mod map_documents;
pub mod project_data;
pub(crate) mod save;
pub(crate) mod scene_deletion;
mod scene_files;
pub mod settings;
pub mod templates;

pub use assets::ProjectAssets;
pub use manager::ProjectManager;
pub use project_data::{
    DialogGraphLayout, Project, ProjectMetadata, SceneGraphLayout, SessionId, UiEditorLayoutState,
};
pub use settings::{
    apply_project_settings_draft, validate_project_settings_draft, ProjectSettingsDraft,
    ProjectViewportModeDraft,
};
pub use templates::ProjectTemplateKind;
