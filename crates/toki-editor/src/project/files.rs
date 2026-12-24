//! Project-relative text changes shared by save and reversible file commands.
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ProjectFileChange {
    pub relative_path: PathBuf,
    pub before_contents: Option<String>,
    pub after_contents: Option<String>,
}

impl ProjectFileChange {
    pub fn reversed(&self) -> Self {
        Self {
            relative_path: self.relative_path.clone(),
            before_contents: self.after_contents.clone(),
            after_contents: self.before_contents.clone(),
        }
    }

    pub(crate) fn verify(&self, root: &Path) -> Result<()> {
        let path = &self.relative_path;
        ensure!(
            read(root, path)? == self.before_contents,
            "File changed on disk: {}",
            path.display()
        );
        Ok(())
    }
}

pub(crate) fn checked_path(root: &Path, relative: &Path) -> Result<PathBuf> {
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

fn size_limit(relative: &Path) -> u64 {
    if relative.starts_with(".toki/toolbox") {
        16 * 1024 * 1024 - 1
    } else {
        crate::io::DEFAULT_TEXT_FILE_SIZE_LIMIT
    }
}

pub(crate) fn read(root: &Path, relative: &Path) -> Result<Option<String>> {
    let path = checked_path(root, relative)?;
    if !path.try_exists()? {
        return Ok(None);
    }
    ensure!(
        path.is_file(),
        "Expected an ordinary file at {}",
        path.display()
    );
    crate::io::read_text_file_with_limit(&path, size_limit(relative), "project document").map(Some)
}

pub(crate) fn commit(root: &Path, changes: &[ProjectFileChange]) -> Result<()> {
    commit_with(root, changes, |_| Ok(()))
}

const JOURNAL: &str = ".toki/pending-save-v1.json";

pub(crate) fn require_ready(root: &Path) -> Result<()> {
    ensure!(
        !checked_path(root, Path::new(JOURNAL))?.try_exists()?,
        "An incomplete save exists in {}. Reopen this project to recover it.",
        root.display()
    );
    Ok(())
}

pub(crate) const BEHAVIORS_FILE: &str = ".toki/behaviours-v1.json";

fn validate_paths(root: &Path, changes: &[ProjectFileChange]) -> Result<()> {
    let mut seen = BTreeSet::new();
    for change in changes {
        let path = &change.relative_path;
        let allowed = path == Path::new("project.toml")
            || path == Path::new(BEHAVIORS_FILE)
            || (path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
                && ["scenes", "dialogs", "ui", "assets", ".toki/toolbox"]
                    .iter()
                    .any(|dir| path.starts_with(dir)));
        ensure!(
            allowed,
            "Unsupported project destination: {}",
            path.display()
        );
        let target = checked_path(root, path)?;
        let limit = size_limit(path);
        for text in change.before_contents.iter().chain(&change.after_contents) {
            ensure!(
                text.len() as u64 <= limit,
                "{} exceeds its reader's {limit} byte limit",
                path.display()
            );
        }
        ensure!(
            seen.insert(target),
            "Duplicate destination: {}",
            path.display()
        );
    }
    Ok(())
}

const STAGE_PREFIX: &str = ".toki-stage-";
const STAGE_SUFFIX_LEN: usize = 12;

struct Staged {
    path: PathBuf,
    replacement: Option<tempfile::NamedTempFile>,
}

impl Staged {
    fn prepare(root: &Path, change: &ProjectFileChange) -> Result<Self> {
        let path = root.join(&change.relative_path);
        let Some(contents) = &change.after_contents else {
            return Ok(Self {
                path,
                replacement: None,
            });
        };
        use std::io::Write;
        let mut file = tempfile::Builder::new()
            .prefix(STAGE_PREFIX)
            .rand_bytes(STAGE_SUFFIX_LEN)
            .tempfile_in(root.join(".toki"))?;
        if let Ok(meta) = path.metadata() {
            file.as_file().set_permissions(meta.permissions())?;
        }
        file.write_all(contents.as_bytes())?;
        file.as_file().sync_all()?;
        ensure!(
            fs::read(file.path())? == contents.as_bytes(),
            "Staging failed for {}",
            path.display()
        );
        Ok(Self {
            path,
            replacement: Some(file),
        })
    }

    fn publish(self) -> Result<()> {
        let parent = self.path.parent().context("Missing project directory")?;
        if let Some(file) = self.replacement {
            fs::create_dir_all(parent)?;
            file.persist(&self.path)?;
        } else {
            fs::remove_file(&self.path)?;
        }
        sync_directory(parent)?;
        Ok(())
    }
}

fn sync_directory(path: &Path) -> Result<()> {
    #[cfg(unix)]
    fs::File::open(path)?.sync_all()?;
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

// Keep the v1 entries readable in both directions. Older journals have no
// staging name, so recovery leaves their unidentifiable temporary files alone.
#[derive(Serialize, Deserialize)]
struct JournalEntry<T> {
    #[serde(flatten)]
    change: T,
    #[serde(skip_serializing_if = "Option::is_none")]
    staged: Option<String>,
}

fn discard_stage(root: &Path, name: &str, change: &ProjectFileChange) -> Result<()> {
    let Some(suffix) = name.strip_prefix(STAGE_PREFIX) else {
        return Ok(());
    };
    if suffix.len() != STAGE_SUFFIX_LEN || !suffix.bytes().all(|c| c.is_ascii_alphanumeric()) {
        return Ok(());
    }
    let Some(expected) = &change.after_contents else {
        return Ok(());
    };
    let path = checked_path(root, &Path::new(".toki").join(name))?;
    if !path.is_file() {
        return Ok(());
    }
    let limit = size_limit(&change.relative_path);
    if crate::io::read_text_file_with_limit(&path, limit, "staged document")? == *expected {
        fs::remove_file(path)?;
    }
    Ok(())
}

struct LockedJournal {
    file: fs::File,
}

impl LockedJournal {
    fn acquire(file: fs::File) -> Result<Self> {
        file.try_lock().context("A project save is in progress")?;
        Ok(Self { file })
    }
}

impl Drop for LockedJournal {
    fn drop(&mut self) {
        // A concurrent fork can keep the open file description alive until exec.
        // Release the lock at the end of this operation, including on unwind.
        if let Err(error) = self.file.unlock() {
            tracing::warn!("Failed to unlock the project save journal: {error}");
        }
    }
}

fn start_journal(
    root: &Path,
    changes: &[ProjectFileChange],
    staged: &[Staged],
) -> Result<LockedJournal> {
    let entries: Vec<_> = changes
        .iter()
        .zip(staged)
        .map(|(change, file)| JournalEntry {
            change,
            staged: file
                .replacement
                .as_ref()
                .and_then(|temp| temp.path().file_name()?.to_str().map(str::to_owned)),
        })
        .collect();
    let mut file = tempfile::NamedTempFile::new_in(root.join(".toki"))?;
    serde_json::to_writer(&mut file, &entries)?;
    file.as_file().sync_all()?;
    // Lock before publication so a reader cannot roll back a live save.
    let (file, path) = file.into_parts();
    let journal = LockedJournal::acquire(file)?;
    path.persist_noclobber(root.join(JOURNAL))?;
    sync_directory(&root.join(".toki"))?;
    Ok(journal)
}

fn finish(root: &Path) -> Result<()> {
    fs::remove_file(root.join(JOURNAL))?;
    // Removal has committed the changes. A failure to flush the directory
    // must not cause another attempt to roll back without a journal.
    if let Err(error) = sync_directory(&root.join(".toki")) {
        tracing::warn!("Failed to sync the project journal directory: {error}");
    }
    Ok(())
}

fn commit_with(
    root: &Path,
    changes: &[ProjectFileChange],
    mut before_write: impl FnMut(usize) -> Result<()>,
) -> Result<()> {
    require_ready(root)?;
    if changes.is_empty() {
        return Ok(());
    }
    validate_paths(root, changes)?;
    for change in changes {
        change.verify(root)?;
    }
    fs::create_dir_all(root.join(".toki"))?;
    sync_directory(root)?;
    let staged = changes
        .iter()
        .map(|change| Staged::prepare(root, change))
        .collect::<Result<Vec<_>>>()?;
    let _lock = start_journal(root, changes, &staged)?;
    let result = staged
        .into_iter()
        .enumerate()
        .try_for_each(|(i, file)| {
            before_write(i)?;
            changes[i].verify(root)?;
            file.publish()
                .with_context(|| format!("Cannot replace {}", changes[i].relative_path.display()))
        })
        .and_then(|_| finish(root));
    if let Err(error) = result {
        restore(root, changes)
            .with_context(|| format!("Save failed ({error:#}). Recovery required"))?;
        return Err(error);
    }
    Ok(())
}

fn restore(root: &Path, changes: &[ProjectFileChange]) -> Result<()> {
    validate_paths(root, changes)?;
    let mut originals = Vec::new();
    for change in changes.iter().rev() {
        let current = read(root, &change.relative_path)?;
        if current == change.before_contents {
            continue;
        }
        // Never overwrite an external edit, including on the second recovery attempt.
        let inverse = change.reversed();
        inverse.verify(root)?;
        originals.push((Staged::prepare(root, &inverse)?, inverse));
    }
    for (file, change) in originals {
        change.verify(root)?;
        file.publish()?;
    }
    finish(root)
}

pub(crate) fn recover(root: &Path) -> Result<()> {
    let path = checked_path(root, Path::new(JOURNAL))?;
    if !path.try_exists()? {
        return Ok(());
    }
    let file = fs::File::options().read(true).write(true).open(&path)?;
    let journal = LockedJournal::acquire(file)?;
    let entries: Vec<JournalEntry<ProjectFileChange>> = serde_json::from_reader(&journal.file)
        .with_context(|| format!("Cannot read recovery data in {}", path.display()))?;
    let (changes, names): (Vec<_>, Vec<_>) = entries
        .into_iter()
        .map(|entry| (entry.change, entry.staged))
        .unzip();
    restore(root, &changes).with_context(|| format!("Cannot recover {}", path.display()))?;
    for (change, name) in changes.iter().zip(names) {
        let Some(name) = name else { continue };
        if let Err(error) = discard_stage(root, &name, change) {
            tracing::warn!("Could not clean up saved document {name}: {error}");
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "files_tests.rs"]
mod tests;
