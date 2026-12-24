//! Capture the content that determines a proposal, including its exit targets.
//! Confirm against the same editor session, in-memory drafts and source files.
use super::*;
use crate::ui::{editor_context, editor_domain::ActionChoices, editor_ui};

#[derive(PartialEq)]
pub(super) struct Review {
    references: serde_json::Value,
    // Detach needs a room revision too, even when its grid is missing or broken.
    targets: BTreeMap<String, Option<Grid>>,
    rooms: BTreeMap<String, serde_json::Value>,
    metadata: Option<String>,
    disk: BTreeMap<String, Option<String>>,
    links: Option<String>,
}

fn choices<'a>(ui: &'a EditorUI, project: &'a Project) -> ActionChoices<'a> {
    ActionChoices {
        scenes: &ui.scenes,
        flags: &project.metadata.runtime.flags.declarations,
        dialogs: &ui.project.available_dialog_outcomes,
    }
}

/// Search and Apply must agree on which rooms can be linked.
pub(super) fn editable_grid(ui: &EditorUI, project: &Project, scene: &Scene) -> Result<Grid> {
    if let Some(graph) = editor_ui::rule_graph_for_scene(ui, &scene.name) {
        ensure!(
            graph.to_rule_set().as_ref() == Ok(&scene.rules),
            "Finish the graph draft in {} before editing linked rules.",
            scene.name
        );
    }
    let saved = grid(project, scene)?;
    check_working_grid(ui, scene, saved)?;
    Ok(saved)
}

/// Concrete rules alone cannot validate a default if every copy overrides it.
pub(super) fn check_defaults(ui: &EditorUI, project: &Project, d: &Definition) -> Result<()> {
    let choices = choices(ui, project);
    for rule in &d.recipe.candidates {
        for action in &rule.actions {
            if fields::read_action(action).is_none() {
                continue;
            }
            if let Some(issue) = choices.issues(action).first() {
                bail!("{} · {issue}", rule.id);
            }
        }
    }
    Ok(())
}

impl Review {
    pub(super) fn capture(
        ui: &EditorUI,
        project: &Project,
        library: &Library,
        rooms: &BTreeMap<String, Scene>,
        mut targets: BTreeMap<String, Option<Grid>>,
    ) -> Result<Self> {
        let choices = choices(ui, project);
        for (name, scene) in rooms {
            let ids: BTreeSet<_> = library
                .instances
                .values()
                .filter(|i| i.scene == *name)
                .flat_map(|i| i.rules.values())
                .collect();
            for issue in choices.validate(&scene.rules) {
                let rule = &scene.rules.rules[issue.rule_index];
                if ids.contains(&rule.id) {
                    bail!("{name} · {} · {}", rule.id, issue.message);
                }
            }
            // An exit can refer to a room that has no linked actors of its own.
            for rule in scene.rules.rules.iter().filter(|r| ids.contains(&r.id)) {
                for (destination, _) in Links::inspect(rule).exits {
                    targets.entry(destination).or_default();
                }
            }
        }
        Self::read(ui, project, &targets)
    }

    pub(super) fn verify(&self, ui: &EditorUI, project: &Project) -> Result<()> {
        let fresh = Self::read(ui, project, &self.targets)?;
        ensure!(
            fresh == *self,
            "A reviewed document changed. Preview the edit again."
        );
        Ok(())
    }

    fn read(
        ui: &EditorUI,
        project: &Project,
        targets: &BTreeMap<String, Option<Grid>>,
    ) -> Result<Self> {
        ensure!(
            ui.project.session == Some(project.session),
            "The active project changed"
        );
        files::require_ready(&project.path)?;
        ui.project.behaviors.verify(project)?;
        let metadata = files::read(&project.path, Path::new("project.toml"))?;
        ensure!(
            metadata == project.metadata_source,
            "project.toml changed on disk"
        );
        let paths = project.verified_scene_paths()?;
        let mut rooms = BTreeMap::new();
        let mut disk = BTreeMap::new();
        for (name, expected) in targets {
            let scene = ui.get_scene(name);
            let graph = editor_ui::rule_graph_for_scene(ui, name);
            if let Some(expected) = expected {
                let room = scene.context("Scene removed")?;
                let saved = grid(project, room)?;
                ensure!(saved == *expected, "The map grid in {name} changed");
                check_working_grid(ui, room, saved)?;
            }
            rooms.insert(name.clone(), serde_json::to_value((scene, graph))?);
            let data = if let Some(path) = paths.get(name) {
                let text = files::read(&project.path, path)?.context("Scene file missing")?;
                project.verify_scene_bytes(path, &text)?;
                Some(text)
            } else {
                None
            };
            disk.insert(name.clone(), data);
        }
        let links = files::read(&project.path, Path::new(FILE))?;
        let references = serde_json::to_value((
            &project.metadata.runtime.flags.declarations,
            &ui.project.available_dialog_outcomes,
        ))?;
        Ok(Self {
            references,
            targets: targets.clone(),
            rooms,
            metadata,
            disk,
            links,
        })
    }
}

fn check_working_grid(ui: &EditorUI, room: &Scene, saved: Grid) -> Result<()> {
    let state = editor_context::map_state(ui);
    if !state.dirty {
        return Ok(());
    }
    let name = state
        .draft
        .as_ref()
        .map(|d| d.name.as_str())
        .or(state.active_map.as_deref());
    if name != room.maps.first().map(|map| map.as_str()) {
        return Ok(());
    }
    let pending = state
        .pending_tilemap_sync
        .as_ref()
        .or_else(|| state.draft.as_ref().map(|d| &d.tilemap));
    ensure!(
        !pending.is_some_and(|map| Grid::from(map) != saved),
        "There is an unsaved grid change in {}. Resolve it before linking rules.",
        room.name
    );
    Ok(())
}
