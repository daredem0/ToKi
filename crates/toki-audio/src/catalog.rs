use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};
use toki_core::{
    audio::{ClipId, Cue, CueId, CueKind},
    project_assets::{discover_audio_files, find_json_files, ProjectAssetError},
};

#[derive(Debug, Default)]
pub struct CueCatalog {
    cues: BTreeMap<CueId, Cue>,
    paths: BTreeMap<ClipId, PathBuf>,
    diagnostics: Vec<String>,
}

impl CueCatalog {
    pub fn from_cues(cues: impl IntoIterator<Item = Cue>) -> Result<Self, String> {
        let mut lib = Self::default();
        for cue in cues {
            cue.validate()?;
            if lib.cues.insert(cue.id.clone(), cue).is_some() {
                return Err("duplicate cue ID".into());
            }
        }
        Ok(lib)
    }

    pub fn load(root: &Path) -> Result<Self, ProjectAssetError> {
        let dir = root.join("assets/audio");
        let mut lib = Self::default();
        let mut ambiguous = BTreeSet::new();
        for asset in discover_audio_files(&dir.join("sfx"))? {
            let id = ClipId::from(asset.name);
            if lib.paths.insert(id.clone(), asset.path).is_some() {
                ambiguous.insert(id);
            }
        }
        for id in &ambiguous {
            lib.paths.remove(id);
        }
        let mut seen = BTreeSet::new();
        for file in find_json_files(&dir.join("cues"))? {
            let Ok(cue) = read_cue(&file)
                .map_err(|why| lib.diagnostics.push(format!("{}: {why}", file.display())))
            else {
                continue;
            };
            if !seen.insert(cue.id.clone()) {
                lib.cues.remove(&cue.id);
                lib.diagnostics
                    .push(format!("{}: duplicate cue ID {}", file.display(), cue.id));
                continue;
            }
            lib.insert_available(cue, &ambiguous);
        }
        Ok(lib)
    }

    fn insert_available(&mut self, mut cue: Cue, ambiguous: &BTreeSet<ClipId>) {
        cue.clips.retain(|id| {
            if self.paths.contains_key(id) {
                return true;
            }
            let reason = if ambiguous.contains(id) {
                "ambiguous"
            } else {
                "missing"
            };
            self.diagnostics
                .push(format!("{}: {reason} clip {id}", cue.id));
            false
        });
        if !cue.clips.is_empty() {
            self.cues.insert(cue.id.clone(), cue);
        }
    }

    pub(super) fn retain_clips(&mut self, ready: impl Fn(&ClipId) -> bool) {
        self.cues.retain(|_, cue| {
            cue.clips.retain(&ready);
            !cue.clips.is_empty()
        });
    }

    pub fn get(&self, id: &str) -> Option<&Cue> {
        self.cues.get(id)
    }
    pub fn iter(&self) -> impl Iterator<Item = &Cue> {
        self.cues.values()
    }
    pub fn diagnostics(&self) -> &[String] {
        &self.diagnostics
    }
    pub fn path(&self, id: &ClipId) -> Option<&Path> {
        self.paths.get(id).map(PathBuf::as_path)
    }
    pub fn check(&self, id: &str, kind: CueKind) -> Result<&Cue, String> {
        let cue = self.get(id).ok_or_else(|| format!("missing cue {id}"))?;
        if cue.kind != kind {
            return Err(format!("expected {kind:?} for {id}"));
        }
        Ok(cue)
    }

    /// Preview an unsaved draft while retaining the same clip resolution as play.
    pub fn preview(&self, cue: Cue) -> Result<Self, String> {
        let mut lib = Self::from_cues([cue])?;
        lib.paths.clone_from(&self.paths);
        Ok(lib)
    }
}

pub fn read_cue(path: &Path) -> Result<Cue, String> {
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let cue: Cue = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    cue.validate()?;
    Ok(cue)
}
