//! One explicit flag operation, prepared from read-only working content.
use super::{commands, rule_links::FlagReferences};
use crate::{
    project::{Project, SessionId},
    rule_graph::RuleGraph,
    ui::{editor_context as context, undo_redo::EditorCommand, EditorUI},
};
use anyhow::{ensure, Context, Result};
use std::collections::{BTreeMap, BTreeSet};
use toki_core::{
    expression::Expression, project_runtime::ProjectFlagDefinition as Declaration, rules::RuleSet,
    FlagValue,
};

#[path = "flag_assets.rs"]
mod assets;
pub(crate) use assets::LinkedDocuments;
use assets::{AssetEdit, Sources};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum FlagOperation {
    Add(Declaration),
    Delete(String),
    Rename { from: String, to: String },
    Default { id: String, value: FlagValue },
}

impl FlagOperation {
    fn references(&self) -> Option<FlagReferences> {
        match self {
            Self::Delete(id) => Some(FlagReferences::new(id, id)),
            Self::Rename { from, to } => Some(FlagReferences::new(from, to)),
            Self::Add(_) | Self::Default { .. } => None,
        }
    }

    fn declarations(&self, before: &[Declaration]) -> Result<Vec<Declaration>> {
        let mut ids = BTreeSet::new();
        for flag in before {
            ensure!(
                !flag.id.trim().is_empty() && ids.insert(flag.id.trim()),
                "Ambiguous flag ID '{}'",
                flag.id
            );
        }
        let mut result = before.to_vec();
        let find = |id: &str| {
            before
                .iter()
                .position(|f| f.id == id)
                .with_context(|| format!("Flag '{id}' is no longer declared"))
        };
        match self {
            Self::Add(flag) => {
                validate_id(&flag.id, &ids)?;
                result.push(flag.clone());
            }
            Self::Delete(id) => {
                result.remove(find(id)?);
            }
            Self::Rename { from, to } => {
                validate_id(to, &ids)?;
                result[find(from)?].id.clone_from(to);
            }
            Self::Default { id, value } => result[find(id)?].default_value = value.clone(),
        }
        ensure!(result != before, "The flag has not changed");
        Ok(result)
    }
}

fn validate_id(id: &str, ids: &BTreeSet<&str>) -> Result<()> {
    ensure!(
        !id.is_empty() && id.trim() == id,
        "Enter a nonempty ID without surrounding spaces"
    );
    ensure!(!ids.contains(id), "Flag '{id}' already exists");
    let source = format!("flags.{id}");
    let paths =
        Expression::paths(&source).context("Use an ID that can be read in a flag expression")?;
    ensure!(
        paths.len() == 1 && paths[0].0.start == 0 && paths[0].0.end == source.len(),
        "Invalid flag ID '{id}'"
    );
    Ok(())
}

#[derive(Debug, Clone, PartialEq)]
struct Change<T> {
    before: T,
    after: T,
}

impl<T> Change<T> {
    fn direction(&self, forward: bool) -> (&T, &T) {
        if forward {
            (&self.before, &self.after)
        } else {
            (&self.after, &self.before)
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FlagCommand {
    owner: SessionId,
    registry: Change<Vec<Declaration>>,
    rules: RuleEdits,
    assets: Vec<AssetEdit>,
    behaviors: Option<super::behaviors::FlagEdit>,
}

#[derive(Default, Debug, Clone, PartialEq)]
struct RuleEdits {
    scenes: BTreeMap<String, Change<RuleSet>>,
    graphs: BTreeMap<String, Change<RuleGraph>>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Preview {
    pub operation: FlagOperation,
    pub sites: Vec<String>,
    command: FlagCommand,
    sources: Sources,
}

pub(crate) fn preview(
    ui: &EditorUI,
    project: &Project,
    operation: FlagOperation,
) -> Result<Preview> {
    ensure!(
        ui.project.session == Some(project.session),
        "The active project changed"
    );
    let before = &project.metadata.runtime.flags.declarations;
    let mut command = FlagCommand {
        owner: project.session,
        registry: Change {
            before: before.clone(),
            after: operation.declarations(before)?,
        },
        rules: RuleEdits::default(),
        assets: Vec::new(),
        behaviors: None,
    };
    let (sources, sites) = if let Some(mut refs) = operation.references() {
        require_closed_placement(ui)?;
        let sources = Sources::read(project)?;
        sources.verify_scenes(ui)?;
        command.rules.collect(ui, &sources, &mut refs)?;
        command.behaviors = super::behaviors::FlagEdit::collect(ui, project, &mut refs)?;
        command.assets = sources.collect_assets(ui, &project.path, &mut refs)?;
        (sources, refs.finish()?)
    } else {
        (Sources::default(), Vec::new())
    };
    Ok(Preview {
        operation,
        sites,
        command,
        sources,
    })
}

fn require_closed_placement(ui: &EditorUI) -> Result<()> {
    ensure!(
        !ui.behavior.has_pending_placement(),
        "Finish or cancel the pending placement before changing flag IDs."
    );
    Ok(())
}

pub(crate) fn confirm(ui: &mut EditorUI, project: &mut Project, plan: Preview) -> Result<()> {
    let fresh = preview(ui, project, plan.operation.clone())?;
    if let Some(path) = plan.sources.difference(&fresh.sources) {
        anyhow::bail!("{} changed on disk. Preview again.", path.display());
    }
    ensure!(
        plan == fresh,
        "The project changed. Preview the flag edit again."
    );
    ensure!(
        commands::execute_with_project(ui, project, EditorCommand::Flags(Box::new(plan.command))),
        "Cannot apply this flag edit. Check the current drafts."
    );
    Ok(())
}

/// A file can be added after confirmation. Recheck only IDs that the save
/// would retire, using pending content in preference to its last disk version.
pub(super) fn check_removed_ids(ui: &EditorUI, project: &Project) -> Result<()> {
    if !ui.project.linked.flags_dirty {
        return Ok(());
    }
    let Some(source) = &project.metadata_source else {
        return Ok(());
    };
    let saved: crate::project::ProjectMetadata = toml::from_str(source)?;
    let next = &project.metadata.runtime.flags.declarations;
    let removed = saved
        .runtime
        .flags
        .declarations
        .iter()
        .filter(|old| !next.iter().any(|flag| flag.id == old.id))
        .collect::<Vec<_>>();
    if removed.is_empty() {
        return Ok(());
    }
    let sources = Sources::read(project)?;
    sources.verify_scenes(ui)?;
    for flag in removed {
        let mut refs = FlagReferences::new(&flag.id, &flag.id);
        RuleEdits::default().collect(ui, &sources, &mut refs)?;
        super::behaviors::FlagEdit::collect(ui, project, &mut refs)?;
        sources.collect_assets(ui, &project.path, &mut refs)?;
        refs.finish()?;
    }
    Ok(())
}

impl RuleEdits {
    fn collect(
        &mut self,
        ui: &EditorUI,
        sources: &Sources,
        refs: &mut FlagReferences,
    ) -> Result<()> {
        let mut seen = BTreeSet::new();
        for scene in &ui.scenes {
            ensure!(seen.insert(&scene.name), "Ambiguous scene '{}'", scene.name);
            let mut rules = scene.rules.clone();
            refs.rules(&sources.scene_label(&scene.name), &mut rules.rules)?;
            if rules != scene.rules {
                self.scenes.insert(
                    scene.name.clone(),
                    Change {
                        before: scene.rules.clone(),
                        after: rules,
                    },
                );
            }
        }
        for (name, graph) in &context::graph_state(ui).rule_graphs_by_scene {
            let mut next = graph.clone();
            super::flag_refs::graph(refs, name, &mut next)?;
            if &next != graph {
                self.graphs.insert(
                    name.clone(),
                    Change {
                        before: graph.clone(),
                        after: next,
                    },
                );
            }
        }
        Ok(())
    }
}

impl FlagCommand {
    pub(crate) fn apply(
        &self,
        ui: &mut EditorUI,
        project: Option<&mut Project>,
        forward: bool,
    ) -> bool {
        let Some(project) = project else {
            return false;
        };
        if let Err(error) = self.try_apply(ui, project, forward) {
            ui.project.error = Some(format!("Flag edit stopped. {error:#}"));
            return false;
        }
        true
    }

    fn try_apply(&self, ui: &mut EditorUI, project: &mut Project, forward: bool) -> Result<()> {
        ensure!(
            self.owner == project.session && ui.project.session == Some(self.owner),
            "Wrong project session"
        );
        let (expected, next) = self.registry.direction(forward);
        ensure!(
            project.metadata.runtime.flags.declarations == *expected,
            "Flag declarations changed"
        );
        if expected
            .iter()
            .map(|f| &f.id)
            .ne(next.iter().map(|f| &f.id))
        {
            require_closed_placement(ui)?;
        }
        if let Some(edit) = &self.behaviors {
            edit.verify(&ui.project.behaviors, forward)?;
        }
        let graphs = self.rules.prepare(ui, forward)?;
        let updates = assets::prepare_updates(ui, project, &self.assets, forward)?;
        let saved = project
            .metadata_source
            .as_deref()
            .map(toml::from_str::<crate::project::ProjectMetadata>)
            .transpose()?;
        project.metadata.runtime.flags.declarations.clone_from(next);
        project.is_dirty = saved.as_ref().is_none_or(|old| {
            toml::Value::try_from(old).ok() != toml::Value::try_from(&project.metadata).ok()
        });
        self.rules.install(ui, forward, graphs);
        if let Some(edit) = &self.behaviors {
            edit.install(&mut ui.project.behaviors, forward);
        }
        updates.install(ui);
        ui.project.linked.flags_dirty = saved
            .as_ref()
            .is_none_or(|old| old.runtime.flags.declarations != *next);
        ui.project_settings_draft = None;
        ui.project.flag_panel = Default::default();
        Ok(())
    }
}

impl RuleEdits {
    fn prepare(&self, ui: &EditorUI, forward: bool) -> Result<BTreeMap<String, RuleGraph>> {
        let current = &context::graph_state(ui).rule_graphs_by_scene;
        let mut graphs = BTreeMap::new();
        for (name, edit) in &self.graphs {
            let (before, after) = edit.direction(forward);
            ensure!(
                current.get(name) == Some(before),
                "Graph changed in scene '{name}'"
            );
            graphs.insert(name.clone(), after.clone());
        }
        for (name, edit) in &self.scenes {
            let (before, after) = edit.direction(forward);
            ensure!(
                ui.get_scene(name).map(|s| &s.rules) == Some(before),
                "Rules changed in scene '{name}'"
            );
            // Navigation can materialize a graph after the original command.
            // Reconcile it before committing any changes to the registry.
            if graphs.contains_key(name) {
                continue;
            }
            if let Some(mut graph) = current.get(name).cloned() {
                graph
                    .apply_rule_edits(before, after)
                    .map_err(anyhow::Error::msg)?;
                graphs.insert(name.clone(), graph);
            }
        }
        Ok(graphs)
    }

    fn install(&self, ui: &mut EditorUI, forward: bool, graphs: BTreeMap<String, RuleGraph>) {
        for scene in &mut ui.scenes {
            if let Some(edit) = self.scenes.get(&scene.name) {
                scene.rules.clone_from(edit.direction(forward).1);
            }
        }
        let state = context::graph_state_mut(ui);
        state.awaiting_scene_save.extend(graphs.keys().cloned());
        state.rule_graphs_by_scene.extend(graphs);
        ui.scene_content_changed |= !self.scenes.is_empty() || !self.graphs.is_empty();
    }
}
