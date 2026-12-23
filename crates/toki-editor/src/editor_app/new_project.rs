use super::*;

impl EditorApp {
    pub(super) fn open_creation_dialog(&mut self, template: ProjectTemplateKind) {
        let parent = self
            .core
            .config
            .current_project_path()
            .map(|path| Self::suggested_new_project_parent_path(path));
        let name = Self::next_available_project_name(
            parent
                .as_deref()
                .unwrap_or_else(|| std::path::Path::new(".")),
            "NewProject",
        );
        self.tabs
            .ui
            .begin_new_project_dialog(template, parent, name);
    }

    pub(super) fn suggested_new_project_parent_path(
        current_project_path: &std::path::Path,
    ) -> std::path::PathBuf {
        current_project_path
            .parent()
            .unwrap_or(current_project_path)
            .to_path_buf()
    }

    #[cfg(test)]
    pub(super) fn split_new_project_destination(
        destination_path: &std::path::Path,
    ) -> Option<(std::path::PathBuf, String)> {
        if destination_path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case("project.toml"))
        {
            let project_dir = destination_path.parent()?;
            let project_name = project_dir.file_name()?.to_str()?.trim().to_string();
            if project_name.is_empty() {
                return None;
            }
            let parent_path = project_dir.parent()?.to_path_buf();
            return Some((parent_path, project_name));
        }

        let project_name = destination_path.file_name()?.to_str()?.trim().to_string();
        if project_name.is_empty() {
            return None;
        }
        let parent_path = destination_path.parent()?.to_path_buf();
        Some((parent_path, project_name))
    }

    pub(super) fn next_available_project_name(
        parent_path: &std::path::Path,
        base_name: &str,
    ) -> String {
        let mut project_name = base_name.to_string();
        let mut counter = 1;

        while parent_path.join(&project_name).exists() {
            project_name = format!("{}{}", base_name, counter);
            counter += 1;
        }

        project_name
    }
}
