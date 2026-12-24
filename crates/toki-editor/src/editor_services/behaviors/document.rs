//! A project document with the same commit point as its concrete scenes.
//! Merely opening and browsing a project must preserve even the input formatting.
use super::*;
use files::ProjectFileChange;

pub(crate) use files::BEHAVIORS_FILE as FILE;

#[derive(Clone, Debug, Default)]
pub(crate) struct Session {
    pub(super) current: Arc<Library>,
    published: Arc<Library>,
    dirty: bool,
    source: Option<Arc<str>>,
    error: Option<String>,
}

impl Session {
    pub(crate) fn load(project: &Project) -> Self {
        match Self::read(project) {
            Ok(session) => session,
            Err(error) => Self {
                error: Some(format!(
                    "Cannot use {FILE}. {error:#}. Concrete rules are still available."
                )),
                ..Default::default()
            },
        }
    }

    fn read(project: &Project) -> Result<Self> {
        let source = files::read(&project.path, Path::new(FILE))?;
        let library = source
            .as_deref()
            .map(serde_json::from_str::<Library>)
            .transpose()?
            .unwrap_or_default();
        library.validate()?;
        let current = Arc::new(library);
        Ok(Self {
            published: current.clone(),
            current,
            source: source.map(Into::into),
            dirty: false,
            error: None,
        })
    }

    pub(crate) fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }
    pub(crate) fn library(&self) -> &Library {
        &self.current
    }
    pub(crate) fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub(super) fn install(&mut self, next: Arc<Library>) {
        // Dirty queries also run on idle frames. Compare only on publication.
        self.dirty = !Arc::ptr_eq(&next, &self.published) && !equivalent(&next, &self.published);
        self.current = next;
    }

    pub(crate) fn verify(&self, project: &Project) -> Result<()> {
        if let Some(error) = self.error() {
            bail!("{error}");
        }
        ensure!(
            files::read(&project.path, Path::new(FILE))?.as_deref() == self.source.as_deref(),
            "{FILE} changed on disk. Reopen the project."
        );
        Ok(())
    }

    pub(crate) fn change(&self, project: &Project) -> Result<Option<ProjectFileChange>> {
        if !self.is_dirty() {
            return Ok(None);
        }
        self.verify(project)?;
        self.current.validate()?;
        let text = serde_json::to_string_pretty(&self.current.as_ref())?;
        ensure!(
            (text.len() as u64) <= crate::io::DEFAULT_TEXT_FILE_SIZE_LIMIT,
            "{FILE} exceeds the editor document limit"
        );
        let reloaded: Library = serde_json::from_str(&text)?;
        reloaded.validate()?;
        ensure!(
            equivalent(&self.current, &reloaded),
            "Cannot reload {FILE} without losing data"
        );
        Ok(Some(ProjectFileChange {
            relative_path: FILE.into(),
            before_contents: self.source.as_deref().map(str::to_owned),
            after_contents: Some(text),
        }))
    }

    pub(crate) fn acknowledge(&mut self, changes: &[ProjectFileChange]) {
        if let Some(change) = changes.iter().find(|c| c.relative_path == Path::new(FILE)) {
            self.source = change.after_contents.as_deref().map(Into::into);
            self.published = self.current.clone();
            self.dirty = false;
        }
    }
}

pub(super) fn equivalent(a: &Library, b: &Library) -> bool {
    let documents = (serde_json::to_value(a), serde_json::to_value(b));
    matches!(documents, (Ok(left), Ok(right)) if left == right)
}
