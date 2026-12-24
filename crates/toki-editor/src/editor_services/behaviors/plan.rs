//! All public editing operations create a read-only impact review.
use super::{discovery::Search, review::Review, *};
use crate::{editor_services::commands, ui::undo_redo::EditorCommand};

pub(crate) enum Edit {
    Extract(Box<Blueprint>),
    Place {
        definition: u64,
        room: String,
        dest: Box<Placement>,
    },
    Adopt {
        definition: u64,
        selected: Vec<Instance>,
    },
    Default {
        definition: u64,
        field: u64,
        value: Value,
    },
    Override {
        instance: u64,
        field: u64,
        value: Option<Value>,
    },
    Detach(u64),
}

#[derive(Debug)]
pub(crate) struct Impact {
    pub scene: String,
    pub host: u32,
    pub detail: String,
}

impl Impact {
    fn new(i: &Instance, detail: String) -> Self {
        Self {
            scene: i.scene.clone(),
            host: i.host(),
            detail,
        }
    }
}

pub(crate) struct Proposal {
    pub changes: Vec<Impact>,
    pub skipped: Vec<Impact>,
    pub summary: String,
    command: Command,
    reviewed: Review,
}

impl Proposal {
    pub(crate) fn apply(self, ui: &mut EditorUI, project: &Project) -> Result<()> {
        self.reviewed.verify(ui, project)?;
        ensure!(
            commands::execute(ui, EditorCommand::Behaviors(Box::new(self.command))),
            "The behaviour edit is stale. Review it again."
        );
        Ok(())
    }
}

struct Builder<'a> {
    ui: &'a EditorUI,
    project: &'a Project,
    library: Library,
    rooms: BTreeMap<String, Scene>,
    grids: BTreeMap<String, Option<Grid>>,
    changes: Vec<Impact>,
    skipped: Vec<Impact>,
    summary: String,
}

pub(crate) fn preview(ui: &EditorUI, project: &Project, edit: Edit) -> Result<Proposal> {
    ensure!(
        ui.project.session == Some(project.session),
        "The active project changed"
    );
    ui.project.behaviors.verify(project)?;
    let mut plan = Builder {
        ui,
        project,
        library: ui.project.behaviors.library().clone(),
        rooms: BTreeMap::new(),
        grids: BTreeMap::new(),
        changes: Vec::new(),
        skipped: Vec::new(),
        summary: String::new(),
    };
    match edit {
        Edit::Extract(recipe) => plan.extract(*recipe)?,
        Edit::Place {
            definition,
            room,
            dest,
        } => plan.place(definition, room, *dest)?,
        Edit::Adopt {
            definition,
            selected,
        } => plan.adopt(definition, selected)?,
        Edit::Default {
            definition,
            field,
            value,
        } => plan.edit_default(definition, field, value)?,
        Edit::Override {
            instance,
            field,
            value,
        } => plan.edit_local(instance, field, value)?,
        Edit::Detach(id) => plan.detach(id)?,
    }
    plan.library.validate()?;
    let reviewed = Review::capture(ui, project, &plan.library, &plan.rooms, plan.grids)?;
    let command = Command::build(ui, plan.library, plan.rooms)?;
    Ok(Proposal {
        changes: plan.changes,
        skipped: plan.skipped,
        summary: plan.summary,
        command,
        reviewed,
    })
}

impl Builder<'_> {
    fn room(&mut self, name: &str) -> Result<Grid> {
        if let Some(Some(map)) = self.grids.get(name) {
            return Ok(*map);
        }
        let scene = self
            .ui
            .get_scene(name)
            .with_context(|| format!("Missing scene {name}"))?;
        let map = review::editable_grid(self.ui, self.project, scene)?;
        self.grids.insert(name.into(), Some(map));
        self.rooms.insert(name.into(), scene.clone());
        Ok(map)
    }

    fn extract(&mut self, recipe: Blueprint) -> Result<()> {
        let grid = self.room(&recipe.source)?;
        let scene = &self.rooms[&recipe.source];
        ensure!(grid == recipe.grid, "Map grid has changed");
        for stored in &recipe.entities {
            let current = scene
                .stored_entity(stored.entity.id)
                .context("Object removed")?;
            ensure!(
                serde_json::to_value(stored)? == serde_json::to_value(current)?,
                "The selection changed. Select the objects again."
            );
        }
        let key = self.library.define(recipe)?;
        let d = &self.library.definitions[&key];
        let actors = d.recipe.entities.iter().map(|e| e.entity.id).collect();
        let mut instance = Instance::bind(key, scene, grid, actors, d.default_dock()?);
        for id in &d.recipe.selected {
            instance.rules.insert(id.clone(), id.clone());
        }
        instance.record(d, scene)?;
        self.summary = format!("Create {} and link the selection", d.recipe.name);
        self.changes.push(Impact::new(
            &instance,
            format!("Link {} existing rules", instance.rules.len()),
        ));
        self.library.add(instance)?;
        Ok(())
    }

    fn place(&mut self, definition: u64, room: String, mut dest: Placement) -> Result<()> {
        ensure!(
            !dest.moving && dest.thresholds.is_empty() && dest.bindings.is_empty(),
            "Use linked placement for a new selection"
        );
        let grid = self.room(&room)?;
        let d = self
            .library
            .definitions
            .get(&definition)
            .context("Definition removed")?;
        let source = &self.rooms[&room];
        let anchor = d.default_dock()?;
        if anchor.is_none() {
            dest.dock = None;
        } else if dest.dock.is_none() {
            dest.dock = anchor;
        }
        let patch = d
            .recipe
            .preview(source, grid, &dest)
            .map_err(anyhow::Error::msg)?;
        patch
            .check_exits(&self.ui.scenes)
            .map_err(anyhow::Error::msg)?;
        let actors = d
            .recipe
            .entities
            .iter()
            .map(|e| patch.ids[&e.entity.id])
            .collect();
        let mut i = Instance::bind(definition, &patch.after, grid, actors, dest.dock);
        let new_rules = &patch.after.rules.rules[source.rules.rules.len()..];
        ensure!(
            new_rules.len() == d.recipe.candidates.len(),
            "Unexpected change to the scene rules"
        );
        for (original, new) in d.recipe.candidates.iter().zip(new_rules) {
            i.rules.insert(original.id.clone(), new.id.clone());
        }
        i.record(d, &patch.after)?;
        self.summary = format!("Place linked {} at {}", d.recipe.name, dest.tile);
        self.changes
            .push(Impact::new(&i, patch.changes.join(" · ")));
        self.library.add(i)?;
        self.rooms.insert(room, patch.after);
        Ok(())
    }

    fn adopt(&mut self, definition: u64, selected: Vec<Instance>) -> Result<()> {
        ensure!(!selected.is_empty(), "Choose complete matches first");
        for candidate in selected {
            let grid = self.room(&candidate.scene)?;
            let scene = &self.rooms[&candidate.scene];
            let fresh =
                Search::new(&self.library, definition, scene, grid)?.identify(candidate.host())?;
            ensure!(fresh == candidate, "The candidate changed. Search again.");
            let mut detail = format!("Link {} rules", fresh.rules.len());
            if let Some(anchor) = &fresh.dock {
                detail.push_str(&format!(" · Return to {anchor}"));
            }
            if !fresh.overrides.is_empty() {
                let parameters = self.library.definitions[&definition].parameters_at(Some(&fresh));
                for field in parameters {
                    if let Some(local) = fresh.overrides.get(&field.id) {
                        detail.push_str(&format!(
                            " · Keep {} = {local} (default {})",
                            field.label, field.value
                        ));
                    }
                }
            }
            self.changes.push(Impact::new(&fresh, detail));
            self.library.add(fresh)?;
        }
        self.summary = "Link the selected matches without rewriting rules".into();
        Ok(())
    }

    fn edit_default(&mut self, key: u64, field: u64, value: Value) -> Result<()> {
        let d = self
            .library
            .definitions
            .get_mut(&key)
            .context("Definition removed")?;
        let param = d
            .parameters()
            .into_iter()
            .find(|p| p.id == field)
            .context("Parameter removed")?;
        ensure!(value != param.value, "This is already the default");
        d.set(field, &value)?;
        review::check_defaults(self.ui, self.project, d)?;
        self.summary = format!(
            "{} · {} · {} to {value}",
            d.recipe.name, param.label, param.value
        );
        let ids = self
            .library
            .instances
            .iter()
            .filter(|(_, i)| i.definition == key)
            .map(|(&id, _)| id)
            .collect::<Vec<_>>();
        for id in ids {
            self.update(id, field)?;
        }
        Ok(())
    }

    fn edit_local(&mut self, id: u64, field: u64, value: Option<Value>) -> Result<()> {
        let i = self
            .library
            .instances
            .get_mut(&id)
            .context("Instance removed")?;
        if let Some(value) = value {
            i.overrides.insert(field, value);
            self.summary = "Override this instance".into();
        } else {
            ensure!(
                i.overrides.remove(&field).is_some(),
                "Already using the default"
            );
            self.summary = "Reset this instance to the shared default".into();
        }
        self.update(id, field)
    }

    fn update(&mut self, id: u64, field: u64) -> Result<()> {
        let old = self.ui.project.behaviors.library();
        let before = &old.instances[&id];
        let original = &old.definitions[&before.definition];
        let grid = self.room(&before.scene)?;
        ensure!(
            before.grid == grid,
            "The map grid in {} changed",
            before.scene
        );
        let scene = self.rooms.get_mut(&before.scene).context("Scene removed")?;
        before
            .verify(original, scene)
            .with_context(|| format!("{} · #{}", before.scene, before.host()))?;
        let param = original
            .parameters_at(Some(before))
            .into_iter()
            .find(|p| p.id == field)
            .context("Unknown parameter")?;
        let instance = self
            .library
            .instances
            .get_mut(&id)
            .context("Instance removed")?;
        let d = &self.library.definitions[&instance.definition];
        let from = before.overrides.get(&field).unwrap_or(&param.value);
        if before.overrides.contains_key(&field) && instance.overrides == before.overrides {
            self.skipped.push(Impact::new(
                before,
                format!("Keep override · {} = {from}", param.label),
            ));
            return Ok(());
        }
        let next = d
            .parameters()
            .into_iter()
            .find(|p| p.id == field)
            .context("Field removed")?;
        let to = instance.overrides.get(&field).unwrap_or(&next.value);
        self.changes.push(Impact::new(
            instance,
            format!("{} · {from} to {to}", param.label),
        ));
        instance.bound(d, scene)?.install(scene)?;
        instance.record(d, scene)
    }

    fn detach(&mut self, id: u64) -> Result<()> {
        let instance = self
            .library
            .instances
            .remove(&id)
            .context("Instance removed")?;
        self.grids.insert(instance.scene.clone(), None);
        self.summary = "Detach and keep the existing scene rules".into();
        self.changes.push(Impact::new(
            &instance,
            format!("Unlink {} rules", instance.rules.len()),
        ));
        Ok(())
    }
}
