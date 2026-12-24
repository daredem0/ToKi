//! Search for complete, structurally identical rules after binding the selected
//! actors. A matching suffix, name, or tile by itself cannot establish a link.
use super::{
    fields::{read_action, write_action, Step},
    *,
};
use toki_core::entity::Entity;

#[derive(Default, Debug)]
pub(crate) struct Scan {
    pub matches: Vec<Instance>,
    pub exclusions: Vec<Exclusion>,
}

#[derive(Debug)]
pub(crate) struct Exclusion {
    pub scene: String,
    pub host: Option<EntityId>,
    pub reason: String,
}

pub(crate) fn scan(
    ui: &EditorUI,
    project: &Project,
    definition: u64,
    rooms: &[&str],
) -> Result<Scan> {
    ensure!(
        ui.project.session == Some(project.session),
        "Project changed"
    );
    ui.project.behaviors.verify(project)?;
    let library = ui.project.behaviors.library();
    let mut scan = Scan::default();
    for &name in rooms.iter().collect::<BTreeSet<_>>() {
        let scene = ui.get_scene(name).context("Scene was removed")?;
        let map = match review::editable_grid(ui, project, scene) {
            Ok(map) => map,
            Err(error) => {
                scan.exclusions.push(Exclusion {
                    scene: name.to_owned(),
                    host: None,
                    reason: format!("{error:#}"),
                });
                continue;
            }
        };
        let search = Search::new(library, definition, scene, map)?;
        for e in scene.entities() {
            if !search.matches_actor(0, e)
                || library
                    .for_entity(name, e.id)
                    .any(|(_, i)| i.definition == definition)
            {
                continue;
            }
            match search.identify(e.id) {
                Ok(instance) => scan.matches.push(instance),
                Err(reason) => scan.exclusions.push(Exclusion {
                    scene: name.to_owned(),
                    host: Some(e.id),
                    reason: reason.to_string(),
                }),
            }
        }
    }
    Ok(scan)
}

#[derive(Debug)]
struct Ambiguous(String);

impl std::fmt::Display for Ambiguous {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ambiguous {}", self.0)
    }
}

impl std::error::Error for Ambiguous {}

pub(super) struct Search<'a> {
    library: &'a Library,
    key: u64,
    definition: &'a Definition,
    scene: &'a Scene,
    grid: Grid,
    returns: Vec<Option<String>>,
}
impl<'a> Search<'a> {
    pub(super) fn new(
        library: &'a Library,
        key: u64,
        scene: &'a Scene,
        grid: Grid,
    ) -> Result<Self> {
        let definition = library
            .definitions
            .get(&key)
            .context("Definition was removed")?;
        // The source anchor is a binding, just like the host tile. Consider
        // every permitted return and require the complete rule to disambiguate.
        let returns = if definition.default_dock()?.is_some() {
            scene.spawn_point_ids().into_iter().map(Some).collect()
        } else {
            vec![None]
        };
        Ok(Self {
            returns,
            library,
            key,
            definition,
            scene,
            grid,
        })
    }

    fn matches_actor(&self, i: usize, e: &Entity) -> bool {
        let original = &self.definition.recipe.entities[i];
        let src = &original.entity;
        e.entity_kind == src.entity_kind
            && e.category == src.category
            && e.definition_name == src.definition_name
            && (original.components.pickup.is_none()
                || (self.scene.components().pickup(e.id).is_some() && e.active == src.active))
    }

    pub(super) fn identify(&self, host: EntityId) -> Result<Instance> {
        ensure!(
            self.scene
                .entity(host)
                .is_some_and(|e| self.matches_actor(0, e)),
            "incompatible host"
        );
        let groups = self.actor_choices(host)?;
        let options = groups
            .iter()
            .flat_map(|actors| self.returns.iter().map(move |dock| (actors, dock)));
        let mut found = None;
        for (actors, dock) in options {
            match self.identify_group(actors.clone(), dock.clone()) {
                Ok(instance) => {
                    ensure!(found.is_none(), "ambiguous object or anchor bindings");
                    found = Some(instance);
                }
                Err(error) if error.is::<Ambiguous>() => return Err(error),
                Err(_) => {}
            }
        }
        found.context("missing or divergent rules")
    }

    /// Follow typed relationships to find further actors, for example a pickup
    /// named by the victim's death rule. Never choose the closest object.
    fn actor_choices(&self, host: u32) -> Result<Vec<Vec<u32>>> {
        let mut groups = vec![vec![host]];
        for i in 1..self.definition.recipe.entities.len() {
            let mut next = Vec::new();
            for group in groups {
                let mut linked = BTreeSet::new();
                for rule in &self.scene.rules.rules {
                    let refs = Links::inspect(rule);
                    if group.iter().any(|id| refs.mentions(*id)) {
                        linked.extend(refs.reads.union(&refs.writes).copied());
                    }
                }
                for id in linked {
                    if group.contains(&id)
                        || !self
                            .scene
                            .entity(id)
                            .is_some_and(|e| self.matches_actor(i, e))
                    {
                        continue;
                    }
                    ensure!(next.len() < 1024, "ambiguous object bindings");
                    let mut candidate = group.clone();
                    candidate.push(id);
                    next.push(candidate);
                }
            }
            groups = next;
        }
        Ok(groups)
    }

    fn identify_group(&self, actors: Vec<u32>, dock: Option<String>) -> Result<Instance> {
        let d = self.definition;
        let mut i = Instance::bind(self.key, self.scene, self.grid, actors, dock);
        let output = i.bound(d, self.scene)?;
        for rule in &output.rules.rules {
            let links = Links::inspect(rule);
            ensure!(
                i.actors.iter().any(|id| links.mentions(*id)),
                "missing a typed object reference"
            );
            let (id, values) = self.match_rule(rule)?;
            ensure!(
                !i.rules.values().any(|existing| existing == id),
                Ambiguous("rule bindings".into())
            );
            i.rules.insert(rule.id.clone(), id.into());
            i.overrides.extend(values);
        }
        for (&actor, expected) in &output.pickups {
            self.match_pickup(&mut i, actor, expected)?;
        }
        i.record(d, self.scene)?;
        Ok(i)
    }

    fn match_rule(&self, template: &Rule) -> Result<(&str, BTreeMap<u64, Value>)> {
        let mut options = self
            .scene
            .rules
            .rules
            .iter()
            .filter(|r| r.trigger == template.trigger && r.conditions == template.conditions)
            .filter_map(|r| Some((r.id.as_str(), differences(self.definition, template, r)?)));
        let chosen = options.next().context("missing a matching rule")?;
        ensure!(
            options.next().is_none(),
            Ambiguous(format!("rules for {}", template.id))
        );
        ensure!(
            self.library.owner(&self.scene.name, chosen.0).is_none(),
            "already owned"
        );
        Ok(chosen)
    }

    fn match_pickup(&self, i: &mut Instance, actor: u32, expected: &PickupDef) -> Result<()> {
        let actual = self
            .scene
            .components()
            .pickup(actor)
            .context("missing pickup")?;
        let index = i
            .actors
            .iter()
            .position(|id| *id == actor)
            .context("missing pickup binding")?;
        let source = self.definition.recipe.entities[index].entity.id;
        if actual.item_id != expected.item_id {
            let field = self
                .definition
                .field(&Step::Item(source))
                .context("missing item field")?;
            i.overrides
                .insert(field, Value::Item(actual.item_id.clone()));
        }
        if actual.count != expected.count {
            let field = self
                .definition
                .field(&Step::Count(source))
                .context("missing count field")?;
            i.overrides.insert(field, Value::Count(actual.count));
        }
        Ok(())
    }
}

fn differences(d: &Definition, expected: &Rule, actual: &Rule) -> Option<BTreeMap<u64, Value>> {
    let mut rule = expected.clone();
    rule.id.clone_from(&actual.id);
    let mut values = BTreeMap::new();
    for (index, (action, candidate)) in rule.actions.iter_mut().zip(&actual.actions).enumerate() {
        if action == candidate {
            continue;
        }
        let field = d.field(&Step::Action(expected.id.clone(), index))?;
        let value = read_action(candidate)?;
        value.check().ok()?;
        write_action(action, &value).ok()?;
        values.insert(field, value);
    }
    (rule == *actual).then_some(values)
}
