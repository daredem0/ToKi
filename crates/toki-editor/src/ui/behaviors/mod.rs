//! The library, instance inspector and impact review share one transient panel.
//! Domain objects are read-only until the author confirms the proposal.
mod adoption;
mod fields;
mod review;

use super::{
    editor_ui::{CenterPanelTab, Selection},
    EditorUI,
};
use crate::{
    editor_services::behaviors::{
        self, Definition, Edit, Impact, Instance, Library, Parameter, Proposal, Scan, Value,
    },
    project::{assets::ProjectAudioAssetKind, Project, ProjectAssets},
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default, Copy, Clone, PartialEq, Eq)]
enum Page {
    #[default]
    Library,
    Shared(u64),
    Local(u64),
    Matches(u64),
}

#[derive(Default)]
pub(crate) struct Panel {
    open: bool,
    page: Page,
    field: Option<(u64, Value)>,
    request: Option<Edit>,
    proposal: Option<Proposal>,
    results: adoption::Results,
    error: Option<String>,
    go_to: Option<Navigation>,
    after_apply: Destination,
}

enum Navigation {
    Locate(u64),
    Place(u64),
}

#[derive(Default)]
enum Destination {
    #[default]
    Stay,
    Latest,
    Library,
    Shared(u64),
}

impl Panel {
    fn open(&mut self, page: Page) {
        self.page = page;
        self.open = true;
        self.field = None;
        self.results = Default::default();
        self.error = None;
    }
    pub(crate) fn open_instance(&mut self, id: u64) {
        self.open(Page::Local(id));
    }
    pub(super) fn open_library(&mut self) {
        self.open(Page::Library);
    }
    pub(super) fn open_shared(&mut self, id: u64) {
        self.open(Page::Shared(id));
    }

    pub(super) fn review(&mut self, edit: Edit) {
        self.open = true;
        self.after_apply = match &edit {
            Edit::Extract(_) | Edit::Place { .. } => Destination::Latest,
            Edit::Detach(_) => Destination::Library,
            Edit::Adopt { definition, .. } => Destination::Shared(*definition),
            _ => Destination::Stay,
        };
        self.request = Some(edit);
    }

    pub(super) fn reviewing_placement(&self) -> bool {
        matches!(self.after_apply, Destination::Latest)
            && (self.request.is_some() || self.proposal.is_some())
    }

    fn return_to_placement(&mut self, editor: &mut EditorUI) {
        if matches!(self.after_apply, Destination::Latest) {
            self.open = false;
            editor
                .behavior
                .placement_error(self.error.take().unwrap_or_default());
        }
    }

    fn draw(&mut self, ctx: &egui::Context, editor: &EditorUI, project: &Project) {
        let session = &editor.project.behaviors;
        let library = session.library();
        let mut open = true;
        egui::Window::new("Linked behaviours")
            .open(&mut open)
            .default_width(510.)
            .default_height(530.)
            .vscroll(true)
            .show(ctx, |ui| {
                if self.page != Page::Library && ui.button("Library").clicked() {
                    self.open_library();
                }
                if let Some(error) = session.error() {
                    ui.colored_label(ui.visuals().error_fg_color, error);
                    return;
                }
                if let Some(message) = &self.error {
                    ui.colored_label(ui.visuals().warn_fg_color, message);
                }
                match self.page {
                    Page::Library => self.library(ui, library),
                    Page::Shared(id) => self.shared(ui, library, id, project),
                    Page::Local(id) => self.local(ui, editor, id, project),
                    Page::Matches(id) => self.adoption(ui, editor, project, id),
                }
            });
        if !open {
            self.open = false;
        }
    }

    fn library(&mut self, ui: &mut egui::Ui, library: &Library) {
        ui.heading("Project behaviours");
        ui.label("Use Copy with rules on a selection to extract a behaviour. Place linked keeps its defaults in sync.");
        ui.separator();
        if library.definitions.is_empty() {
            ui.label("No behaviours yet.");
        }
        for (&key, d) in &library.definitions {
            let count = library
                .instances
                .values()
                .filter(|i| i.definition == key)
                .count();
            ui.push_id(key, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui.button(&d.recipe.name).clicked() {
                        self.open_shared(key);
                    }
                    ui.small(format!("{count} instances"));
                    if ui.button("Place linked").clicked() {
                        self.go_to = Some(Navigation::Place(key));
                    }
                    if ui.button("Find copies").clicked() {
                        self.open(Page::Matches(key));
                    }
                });
            });
        }
    }

    fn local(&mut self, ui: &mut egui::Ui, editor: &EditorUI, id: u64, project: &Project) {
        let library = editor.project.behaviors.library();
        let Some(i) = library.instances.get(&id) else {
            ui.label("This instance no longer exists.");
            return;
        };
        let d = &library.definitions[&i.definition];
        ui.heading(format!("{} · #{}", d.recipe.name, i.host()));
        ui.label(format!("{} · This instance", i.scene));
        ui.horizontal_wrapped(|ui| {
            if ui.button("Locate").clicked() {
                self.go_to = Some(Navigation::Locate(id));
            }
            if ui.button("Edit shared defaults").clicked() {
                self.open_shared(i.definition);
            }
            if ui
                .button("Detach")
                .on_hover_text("Keep all concrete rules as independent scene logic.")
                .clicked()
            {
                self.review(Edit::Detach(id));
            }
        });
        if let Err(message) = library.inspect(id, &editor.scenes) {
            ui.colored_label(ui.visuals().warn_fg_color, format!("{message:#}"));
            return;
        }
        ui.collapsing("Bindings", |ui| {
            ui.label(format!("Objects {:?}", i.actors));
            if let Some(dock) = &i.dock {
                ui.label(format!("Return to {} / {dock}", i.scene));
            }
            for (original, bound) in &i.rules {
                ui.label(format!("{original} to {bound}"));
            }
        });
        ui.separator();
        self.parameters(ui, d, Some((id, i)), project);
    }

    fn shared(&mut self, ui: &mut egui::Ui, library: &Library, key: u64, project: &Project) {
        let Some(d) = library.definitions.get(&key) else {
            ui.label("This definition no longer exists.");
            return;
        };
        let instances: Vec<_> = library
            .instances
            .iter()
            .filter(|(_, i)| i.definition == key)
            .collect();
        let rooms: BTreeSet<_> = instances.iter().map(|(_, i)| i.scene.as_str()).collect();
        ui.heading(&d.recipe.name);
        ui.label(format!(
            "Shared defaults · {} instances in {} rooms",
            instances.len(),
            rooms.len()
        ));
        ui.horizontal(|ui| {
            if ui.button("Place linked").clicked() {
                self.go_to = Some(Navigation::Place(key));
            }
            if ui.button("Find copies").clicked() {
                self.open(Page::Matches(key));
            }
        });
        ui.separator();
        self.parameters(ui, d, None, project);
        ui.separator();
        ui.collapsing("Instances and overrides", |ui| {
            for room in rooms {
                ui.strong(room);
                ui.horizontal_wrapped(|ui| {
                    for (&id, i) in instances.iter().copied().filter(|(_, i)| i.scene == room) {
                        if ui.button(instance_label(i)).clicked() {
                            self.open_instance(id);
                        }
                    }
                });
            }
        });
    }

    fn navigate(&mut self, editor: &mut EditorUI) {
        let Some(target) = self.go_to.take() else {
            return;
        };
        let library = editor.project.behaviors.library();
        match target {
            Navigation::Place(key) => {
                let Some(d) = library.definitions.get(&key) else {
                    return;
                };
                let recipe = d.recipe.clone();
                super::behavior::begin_linked(editor, key, recipe);
            }
            Navigation::Locate(id) => {
                let Some(i) = library.instances.get(&id) else {
                    return;
                };
                let scene = i.scene.clone();
                let host = i.host();
                if editor
                    .get_scene(&scene)
                    .and_then(|s| s.entity(host))
                    .is_none()
                {
                    self.error = Some("The linked object is missing.".into());
                    return;
                }
                editor.active_scene = Some(scene);
                editor.set_selection(Selection::Entity(host));
            }
        }
        editor.set_active_tab(CenterPanelTab::SceneViewport);
        self.open = false;
    }
}

pub(super) fn instance_label(i: &Instance) -> String {
    let count = i.overrides.len();
    if count == 0 {
        format!("#{}", i.host())
    } else {
        format!("#{} · {count} local", i.host())
    }
}

pub(crate) fn show(ctx: &egui::Context, editor: &mut EditorUI, project: Option<&Project>) {
    let Some(project) = project else { return };
    if !editor.behavior_links.open {
        return;
    }
    let mut panel = std::mem::take(&mut editor.behavior_links);
    if !panel.reviewing_placement() {
        panel.draw(ctx, editor, project);
    }
    if let Some(edit) = panel.request.take() {
        match behaviors::preview(editor, project, edit) {
            Ok(plan) => {
                panel.proposal = Some(plan);
                panel.error = None;
            }
            Err(error) => {
                panel.error = Some(format!("{error:#}"));
                panel.return_to_placement(editor);
            }
        }
    }
    panel.confirm(ctx, editor, project);
    panel.navigate(editor);
    editor.behavior_links = panel;
}
