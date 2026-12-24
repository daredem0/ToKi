use crate::project::files::{self, ProjectFileChange};
use anyhow::{ensure, Result};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Arc,
};
use toki_audio::CueCatalog;
use toki_core::{
    audio::{Cue, CueId},
    project_assets::find_json_files,
};

struct CueChange {
    id: CueId,
    file: ProjectFileChange,
}

pub struct Library {
    pub root: PathBuf,
    pub catalog: Arc<CueCatalog>,
    pub documents: BTreeMap<CueId, (PathBuf, String)>,
    pub clips: Vec<String>,
    undo: Vec<CueChange>,
    redo: Vec<CueChange>,
    pub error: Option<String>,
}

impl Library {
    pub fn open(root: &Path) -> Self {
        let mut library = Self {
            root: root.to_owned(),
            catalog: Default::default(),
            documents: Default::default(),
            clips: vec![],
            undo: vec![],
            redo: vec![],
            error: None,
        };
        library.refresh();
        library
    }

    pub fn refresh(&mut self) {
        self.error = self.scan().err().map(|e| e.to_string());
    }

    fn clip_names(&self) -> Result<Vec<String>> {
        let dir = self.root.join("assets/audio/sfx");
        Ok(toki_core::project_assets::discover_audio_files(&dir)?
            .into_iter()
            .map(|asset| asset.name)
            .collect())
    }

    fn refresh_recordings(&mut self) -> Result<()> {
        self.clips = self.clip_names()?;
        self.catalog = Arc::new(CueCatalog::load(&self.root)?);
        Ok(())
    }

    fn scan(&mut self) -> Result<()> {
        self.refresh_recordings()?;
        self.documents.clear();
        for path in find_json_files(&self.root.join("assets/audio/cues"))? {
            let relative = path.strip_prefix(&self.root)?;
            let Some(contents) = files::read(&self.root, relative)? else {
                continue;
            };
            let Ok(cue) = serde_json::from_str::<Cue>(&contents) else {
                continue;
            };
            ensure!(
                !self.documents.contains_key(&cue.id),
                "Duplicate cue ID {}",
                cue.id
            );
            self.documents
                .insert(cue.id, (relative.to_owned(), contents));
        }
        Ok(())
    }

    pub fn save(&mut self, cue: &Cue) -> Result<()> {
        cue.validate().map_err(anyhow::Error::msg)?;
        ensure!(self.error.is_none(), "Resolve library errors before saving");
        let (relative_path, before_contents) = match self.documents.get(&cue.id) {
            Some((file, contents)) => (file.clone(), Some(contents.clone())),
            None => (
                PathBuf::from(format!("assets/audio/cues/{}.json", cue.id)),
                None,
            ),
        };
        let after_contents = Some(serde_json::to_string_pretty(cue)? + "\n");
        if before_contents == after_contents {
            return Ok(());
        }
        let change = ProjectFileChange {
            relative_path,
            before_contents,
            after_contents,
        };
        files::commit(&self.root, std::slice::from_ref(&change))?;
        self.undo.push(CueChange {
            id: cue.id.clone(),
            file: change,
        });
        self.redo.clear();
        self.refresh();
        Ok(())
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn undo(&mut self) -> Result<CueId> {
        let id = Self::apply(&self.root, &mut self.undo, &mut self.redo, true)?;
        self.scan()?;
        Ok(id)
    }
    pub fn redo(&mut self) -> Result<CueId> {
        let id = Self::apply(&self.root, &mut self.redo, &mut self.undo, false)?;
        self.scan()?;
        Ok(id)
    }
    fn apply(
        root: &Path,
        from: &mut Vec<CueChange>,
        to: &mut Vec<CueChange>,
        reverse: bool,
    ) -> Result<CueId> {
        let change = from
            .last()
            .ok_or_else(|| anyhow::anyhow!("No more sound cue edits"))?;
        let edit = if reverse {
            change.file.reversed()
        } else {
            change.file.clone()
        };
        files::commit(root, &[edit])?;
        let id = change.id.clone();
        to.push(from.pop().expect("checked non-empty history"));
        Ok(id)
    }
}

impl Library {
    pub fn import(&mut self, source: &Path) -> Result<()> {
        let name = source
            .file_name()
            .ok_or_else(|| anyhow::anyhow!("Missing filename"))?;
        let ext = source
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        ensure!(
            matches!(ext.as_str(), "wav" | "ogg" | "mp3"),
            "Choose WAV, OGG or MP3"
        );
        let stem = source
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| anyhow::anyhow!("Choose a recording with a valid name"))?;
        ensure!(
            !self.clip_names()?.iter().any(|id| id == stem),
            "Clip ID {stem} already exists"
        );
        let dest = files::checked_path(&self.root, &Path::new("assets/audio/sfx").join(name))?;
        let dir = dest.parent().unwrap();
        std::fs::create_dir_all(dir)?;
        let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
        std::io::copy(&mut std::fs::File::open(source)?, tmp.as_file_mut())?;
        tmp.persist_noclobber(dest)?;
        // Keep the draft's original file contents for conflict detection on save.
        self.refresh_recordings()
    }
}
