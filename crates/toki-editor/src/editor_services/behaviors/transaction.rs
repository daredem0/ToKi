//! Prepare every replacement before publishing any of them. History only owns
//! the fields being changed, so other scene content survives undo.
use super::*;
use crate::{
    project::SessionId,
    rule_graph::RuleGraph,
    ui::{editor_context as context, editor_ui},
};
use toki_core::entity::StoredEntity;

#[derive(Clone, Debug)]
pub(crate) struct Command {
    owner: SessionId,
    libraries: [Arc<Library>; 2],
    rooms: BTreeMap<String, RoomEdit>,
}

#[derive(Clone, Debug)]
struct RoomEdit {
    lighting: Option<[Option<toki_core::lighting::SceneLighting>; 2]>,
    rules: Option<[RuleSet; 2]>,
    graph: Option<[RuleGraph; 2]>,
    entities: Vec<[Option<StoredEntity>; 2]>,
}

struct Ready {
    index: usize,
    scene: Scene,
    graph: Option<RuleGraph>,
}

impl Command {
    pub(super) fn build(
        ui: &EditorUI,
        library: Library,
        rooms: BTreeMap<String, Scene>,
    ) -> Result<Self> {
        let mut edits = BTreeMap::new();
        for (name, after) in rooms {
            let before = ui.get_scene(&name).context("Scene removed")?;
            let edit =
                RoomEdit::prepare(before, &after, editor_ui::rule_graph_for_scene(ui, &name))?;
            if edit.rules.is_some() || !edit.entities.is_empty() || edit.lighting.is_some() {
                edits.insert(name, edit);
            }
        }
        let current = ui.project.behaviors.current.clone();
        ensure!(
            !edits.is_empty() || !document::equivalent(&current, &library),
            "Nothing would change"
        );
        Ok(Self {
            owner: ui.project.session.context("Open a project first")?,
            libraries: [current, Arc::new(library)],
            rooms: edits,
        })
    }

    pub(crate) fn apply(&self, ui: &mut EditorUI, forward: bool) -> bool {
        if let Err(error) = self.try_apply(ui, forward) {
            ui.project.error = Some(format!("No behaviour edits applied. {error:#}"));
            return false;
        }
        true
    }

    fn try_apply(&self, ui: &mut EditorUI, forward: bool) -> Result<()> {
        ensure!(
            ui.project.session == Some(self.owner),
            "Wrong project session"
        );
        let from = usize::from(!forward);
        let current = &ui.project.behaviors.current;
        ensure!(
            Arc::ptr_eq(current, &self.libraries[from])
                || document::equivalent(current, &self.libraries[from]),
            "The behaviour library changed"
        );
        let mut ready = Vec::new();
        for (name, edit) in &self.rooms {
            ready.push(
                edit.stage(ui, name, from)
                    .with_context(|| format!("Review changes in {name}"))?,
            );
        }
        ui.project
            .behaviors
            .install(self.libraries[1 - from].clone());
        for Ready {
            index,
            scene,
            graph,
        } in ready
        {
            let name = scene.name.clone();
            ui.scenes[index] = scene;
            if let Some(graph) = graph {
                let state = context::graph_state_mut(ui);
                state.rule_graphs_by_scene.insert(name.clone(), graph);
                state.awaiting_scene_save.insert(name);
            }
            ui.scene_content_changed = true;
        }
        Ok(())
    }
}

impl RoomEdit {
    fn prepare(before: &Scene, after: &Scene, existing: Option<&RuleGraph>) -> Result<Self> {
        let rules =
            (before.rules != after.rules).then(|| [before.rules.clone(), after.rules.clone()]);
        let graph = if let (Some(graph), Some([old, new])) = (existing, &rules) {
            let mut next = graph.clone();
            next.apply_rule_edits(old, new)
                .map_err(anyhow::Error::msg)?;
            Some([graph.clone(), next])
        } else {
            None
        };
        let mut entities = Vec::new();
        for entity in after.entities() {
            let old = before.stored_entity(entity.id);
            let new = after.stored_entity(entity.id);
            if serde_json::to_value(&old)? != serde_json::to_value(&new)? {
                entities.push([old, new]);
            }
        }
        let lighting = (before.lighting != after.lighting)
            .then(|| [before.lighting.clone(), after.lighting.clone()]);
        Ok(Self {
            rules,
            graph,
            entities,
            lighting,
        })
    }

    fn stage(&self, ui: &EditorUI, name: &str, from: usize) -> Result<Ready> {
        let index = ui
            .scenes
            .iter()
            .position(|s| s.name == name)
            .context("Scene removed")?;
        let mut scene = ui.scenes[index].clone();
        if let Some(lighting) = &self.lighting {
            ensure!(
                scene.lighting == lighting[from],
                "An attached light changed"
            );
            scene.lighting.clone_from(&lighting[1 - from]);
        }
        let mut graph = None;
        if let Some(rules) = &self.rules {
            ensure!(scene.rules == rules[from], "Rules changed");
            let current = editor_ui::rule_graph_for_scene(ui, name);
            graph = match (&self.graph, current) {
                (Some(pair), live) => {
                    ensure!(live == Some(&pair[from]), "Graph changed");
                    Some(pair[1 - from].clone())
                }
                (None, Some(live)) => {
                    // A visit to the graph since preview can create an ordinary graph.
                    let mut next = live.clone();
                    next.apply_rule_edits(&rules[from], &rules[1 - from])
                        .map_err(anyhow::Error::msg)?;
                    Some(next)
                }
                (None, None) => None,
            };
            scene.rules.clone_from(&rules[1 - from]);
        }
        for states in &self.entities {
            swap_object(&mut scene, &states[from], &states[1 - from])?;
        }
        Ok(Ready {
            index,
            scene,
            graph,
        })
    }
}

fn swap_object(
    scene: &mut Scene,
    before: &Option<StoredEntity>,
    after: &Option<StoredEntity>,
) -> Result<()> {
    let id = before
        .as_ref()
        .or(after.as_ref())
        .context("Missing entity change")?
        .entity
        .id;
    ensure!(
        serde_json::to_value(scene.stored_entity(id))? == serde_json::to_value(before)?,
        "Object #{id} has changed"
    );
    let index = scene.entity_index(id).unwrap_or(scene.entity_count());
    if before.is_some() {
        scene.remove_entity_at(index);
    }
    if let Some(next) = after {
        scene.insert_stored_entity(index, next.clone());
    }
    Ok(())
}
