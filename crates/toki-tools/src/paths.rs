//! Project path rules shared by read-only tools and the editor's save commands.
use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};

pub fn checked_path(root: &Path, relative: &Path) -> Result<PathBuf> {
    let mut path = root.to_path_buf();
    ensure!(!relative.as_os_str().is_empty(), "Missing project filename");
    for part in relative.components() {
        ensure!(
            matches!(part, Component::Normal(_)),
            "Invalid project path: {}",
            relative.display()
        );
        path.push(part);
        match path.symlink_metadata() {
            Ok(meta) => ensure!(
                !meta.is_symlink(),
                "Refusing to follow a link at {}",
                path.display()
            ),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => (),
            Err(err) => return Err(err).with_context(|| path.display().to_string()),
        }
    }
    Ok(path)
}

pub fn asset_path(folder: &str, id: &str) -> Result<PathBuf> {
    ensure!(
        !id.trim().is_empty() && !id.contains(['/', '\\']) && !matches!(id, "." | ".."),
        "Invalid asset name '{id}'"
    );
    Ok(Path::new(folder).join(format!("{id}.json")))
}

pub fn discover(root: &Path) -> Result<BTreeMap<String, PathBuf>> {
    let mut paths = BTreeMap::new();
    let mut used = BTreeSet::new();
    for (name, path) in toki_core::project_assets::discover_project_scene_paths(root)? {
        let relative = path.strip_prefix(root).with_context(|| {
            format!("Scene '{name}' is outside the project: {}", path.display())
        })?;
        asset_path("scenes", &name)?;
        ensure!(
            relative.starts_with("scenes")
                && relative
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("json")),
            "Cannot edit scene '{name}' outside the project's scenes folder: {}",
            path.display()
        );
        let target = checked_path(root, relative)?;
        ensure!(
            used.insert(target),
            "Multiple scene IDs resolve to {}",
            relative.display()
        );
        paths.insert(name, relative.to_owned());
    }
    Ok(paths)
}
