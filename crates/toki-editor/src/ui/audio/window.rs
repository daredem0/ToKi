use super::{controls, preview::Preview, Library};
use crate::project::{Project, SessionId};
use egui::{Context, Id, Ui};
use toki_core::audio::{ClipId, Cue, CueId, CueKind};

#[derive(Default)]
pub(crate) struct Workspace {
    pub open: bool,
    session: Option<SessionId>,
    library: Option<Library>,
    draft: Draft,
    preview: Preview,
    message: Option<String>,
}

struct Draft {
    selected: Option<CueId>,
    original: Cue,
    cue: Cue,
}
impl Default for Draft {
    fn default() -> Self {
        Self::new(Cue::new(CueId::default(), CueKind::OneShot, vec![]), None)
    }
}
impl Draft {
    fn new(cue: Cue, selected: Option<CueId>) -> Self {
        Self {
            selected,
            original: cue.clone(),
            cue,
        }
    }
    fn dirty(&self) -> bool {
        self.cue != self.original
    }
    fn load(lib: &Library, id: &CueId) -> Self {
        let Some((_, text)) = lib.documents.get(id) else {
            return Self::default();
        };
        serde_json::from_str(text)
            .map(|cue| Self::new(cue, Some(id.clone())))
            .unwrap_or_default()
    }

    fn edit(&mut self, ui: &mut Ui, lib: &Library) {
        ui.horizontal_wrapped(|ui| {
            ui.label("Cue ID");
            let mut id = self.cue.id.to_string();
            if ui
                .add_enabled(
                    self.selected.is_none(),
                    egui::TextEdit::singleline(&mut id).desired_width(200.),
                )
                .changed()
            {
                self.cue.id = id.into();
            }
            if self.dirty() {
                ui.label("Unsaved");
            }
        });
        controls::clips(ui, &mut self.cue, &lib.clips);
        ui.separator();
        controls::recipe(ui, &mut self.cue);
    }

    fn check(&self, lib: &Library) -> Result<(), String> {
        self.cue.validate().map_err(str::to_owned)?;
        if self.selected.is_none() && lib.documents.contains_key(&self.cue.id) {
            return Err("Choose a unique cue ID".into());
        }
        if let Some(clip) = self
            .cue
            .clips
            .iter()
            .find(|c| lib.catalog.path(c).is_none())
        {
            return Err(format!("Missing or ambiguous recording {clip}"));
        }
        Ok(())
    }
}

impl Workspace {
    pub(crate) fn is_dirty(&self) -> bool {
        self.draft.dirty()
    }

    #[cfg(test)]
    pub(crate) fn edit_draft(&mut self, cue: Cue) {
        self.draft.cue = cue;
    }

    fn bind(&mut self, ctx: &Context, project: Option<&Project>) {
        let session = project.map(|p| p.session);
        if self.session != session {
            self.preview.stop();
            *self = Self {
                session,
                open: self.open,
                library: project.map(|p| Library::open(&p.path)),
                ..Default::default()
            };
            ctx.data_mut(|d| {
                d.remove::<(CueId, u8)>(Id::new("listen-cue"));
                d.remove::<(ClipId, u8)>(Id::new("listen-clip"));
            });
        }
        let catalog = self
            .library
            .as_ref()
            .map(|l| l.catalog.clone())
            .unwrap_or_default();
        ctx.data_mut(|d| d.insert_temp(Id::new("cue-catalog"), catalog));
    }

    pub fn show(&mut self, ctx: &Context, project: Option<&Project>) {
        self.bind(ctx, project);
        self.preview.poll(ctx);
        let Some(mut library) = self.library.take() else {
            return;
        };
        self.listen(ctx, &library);
        if self.open {
            let mut open = true;
            egui::Window::new("Audio · Sound cues")
                .open(&mut open)
                .default_width(430.)
                .default_height(530.)
                .vscroll(true)
                .show(ctx, |ui| {
                    self.toolbar(ui, &mut library);
                    ui.separator();
                    self.draft.edit(ui, &library);
                    ui.separator();
                    self.buttons(ui, &mut library);
                    if let Some(error) = self.message.as_ref().or(library.error.as_ref()) {
                        ui.colored_label(ui.visuals().warn_fg_color, error);
                    }
                    for error in library.catalog.diagnostics() {
                        ui.small(error);
                    }
                });
            if !open {
                self.preview.stop();
            }
            self.open = open;
        }
        self.library = Some(library);
    }

    fn listen(&mut self, ctx: &Context, lib: &Library) {
        let cue = ctx.data_mut(|d| d.remove_temp::<(CueId, u8)>(Id::new("listen-cue")));
        let clip = ctx.data_mut(|d| d.remove_temp::<(ClipId, u8)>(Id::new("listen-clip")));
        let request = cue
            .and_then(|(id, gain)| lib.catalog.get(&id).cloned().map(|c| (c, gain)))
            .or_else(|| {
                clip.map(|(id, gain)| {
                    (
                        Cue::new("audition".into(), CueKind::OneShot, vec![id]),
                        gain,
                    )
                })
            });
        if let Some((cue, gain)) = request {
            self.message = self
                .preview
                .play(&lib.catalog, cue, gain)
                .unwrap_or_else(Some);
            if self.message.is_some() {
                self.open = true;
            }
            ctx.request_repaint();
        }
    }

    fn toolbar(&mut self, ui: &mut Ui, lib: &mut Library) {
        ui.horizontal_wrapped(|ui| {
            ui.add_enabled_ui(!self.draft.dirty(), |ui| {
                egui::ComboBox::from_id_salt("library")
                    .selected_text(self.draft.selected.as_deref().unwrap_or("New cue"))
                    .show_ui(ui, |ui| {
                        for id in lib.documents.keys() {
                            if ui
                                .selectable_label(
                                    self.draft.selected.as_ref() == Some(id),
                                    id.as_str(),
                                )
                                .clicked()
                            {
                                self.draft = Draft::load(lib, id);
                                self.message = None;
                                self.preview.stop();
                            }
                        }
                    });
                if ui.button("New").clicked() {
                    self.draft = Draft::default();
                    self.message = None;
                }
                if ui.button("Refresh").clicked() {
                    lib.refresh();
                    self.reload(lib);
                }
            });
            if ui.button("Import clip…").clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Audio", &["wav", "ogg", "mp3"])
                    .pick_file()
                {
                    self.message = lib.import(&path).err().map(|e| e.to_string());
                }
            }
        });
        ui.horizontal(|ui| {
            let undo = ui
                .add_enabled(
                    !self.draft.dirty() && lib.can_undo(),
                    egui::Button::new("Undo cue save"),
                )
                .clicked();
            let redo = ui
                .add_enabled(
                    !self.draft.dirty() && lib.can_redo(),
                    egui::Button::new("Redo cue save"),
                )
                .clicked();
            if undo || redo {
                self.history(lib, undo);
            }
        });
    }

    fn history(&mut self, lib: &mut Library, undo: bool) {
        let result = if undo { lib.undo() } else { lib.redo() };
        match result {
            Ok(id) => {
                self.preview = Preview::default();
                self.draft = Draft::load(lib, &id);
                self.message = None;
            }
            Err(error) => self.message = Some(error.to_string()),
        }
    }

    fn reload(&mut self, lib: &Library) {
        self.preview = Preview::default();
        if let Some(id) = &self.draft.selected {
            self.draft = Draft::load(lib, id);
        }
    }

    fn buttons(&mut self, ui: &mut Ui, lib: &mut Library) {
        let check = self.draft.check(lib);
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    self.draft.cue.validate().is_ok(),
                    egui::Button::new("Audition"),
                )
                .clicked()
            {
                self.message = self
                    .preview
                    .play(&lib.catalog, self.draft.cue.clone(), 100)
                    .unwrap_or_else(Some);
                ui.ctx().request_repaint();
            }
            if ui
                .add_enabled(self.preview.active(), egui::Button::new("Stop"))
                .clicked()
            {
                self.preview.stop();
            }
            if ui
                .add_enabled(
                    check.is_ok() && self.draft.dirty(),
                    egui::Button::new("Save cue"),
                )
                .clicked()
            {
                self.message = lib.save(&self.draft.cue).err().map(|e| e.to_string());
                if self.message.is_none() {
                    self.draft = Draft::load(lib, &self.draft.cue.id);
                }
            }
            if ui
                .add_enabled(self.draft.dirty(), egui::Button::new("Discard changes"))
                .clicked()
            {
                self.draft.cue = self.draft.original.clone();
                self.message = None;
            }
        });
        if let Err(why) = check {
            ui.small(why);
        }
        ui.small("Save cue writes this asset immediately. Loop auditions stop after 12 seconds.");
    }
}

#[test]
fn redo_of_new_cue_reopens_its_restored_recipe() {
    let project = tempfile::tempdir().unwrap();
    let mut lib = Library::open(project.path());
    let cue = Cue::new(
        "harbour_test".into(),
        CueKind::OneShot,
        vec!["bark".into(), "growl".into()],
    );
    lib.save(&cue).unwrap();
    let mut window = Workspace {
        draft: Draft::load(&lib, &cue.id),
        ..Default::default()
    };
    window.history(&mut lib, true);
    assert!(window.draft.selected.is_none());
    window.history(&mut lib, false);
    assert_eq!(window.draft.selected.as_ref(), Some(&cue.id));
    assert_eq!(window.draft.cue, cue);
    assert!(!window.draft.dirty());
}
