use super::{fields::Step, *};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Library {
    version: u32,
    next_id: u64,
    pub definitions: BTreeMap<u64, Definition>,
    pub instances: BTreeMap<u64, Instance>,
}

impl Default for Library {
    fn default() -> Self {
        Self {
            version: 1,
            next_id: 1,
            definitions: BTreeMap::new(),
            instances: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Definition {
    pub recipe: Blueprint,
    pub(super) steps: BTreeMap<u64, Step>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Instance {
    pub definition: u64,
    pub scene: String,
    pub actors: Vec<EntityId>,
    pub grid: Grid,
    pub dock: Option<String>,
    pub rules: BTreeMap<String, String>,
    pub overrides: BTreeMap<u64, Value>,
    last_applied: Fingerprint,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Fingerprint {
    rules: String,
    pickups: BTreeMap<EntityId, PickupDef>,
}

#[derive(Default, Debug, PartialEq, Eq)]
pub(super) struct Output {
    pub rules: RuleSet,
    pub pickups: BTreeMap<EntityId, PickupDef>,
}

impl Library {
    pub(crate) fn for_entity<'a>(
        &'a self,
        room: &'a str,
        id: EntityId,
    ) -> impl Iterator<Item = (u64, &'a Instance)> + 'a {
        self.instances
            .iter()
            .filter(move |(_, i)| i.scene == room && i.actors.contains(&id))
            .map(|(&id, i)| (id, i))
    }

    pub(crate) fn owner(&self, room: &str, rule: &str) -> Option<(u64, &Instance)> {
        self.instances
            .iter()
            .find(|(_, i)| i.scene == room && i.rules.values().any(|r| r == rule))
            .map(|(&id, i)| (id, i))
    }

    pub(super) fn define(&mut self, mut recipe: Blueprint) -> Result<u64> {
        recipe.name = recipe.name.trim().to_owned();
        ensure!(
            !self
                .definitions
                .values()
                .any(|d| d.recipe.name.eq_ignore_ascii_case(&recipe.name)),
            "This name is in use"
        );
        recipe
            .candidates
            .retain(|r| recipe.selected.contains(&r.id));
        ensure!(
            recipe.extend.is_empty() && recipe.drop.is_none(),
            "Extract existing rules before adding a new drop or extending incoming rules"
        );
        let steps = Step::all(&recipe)
            .into_iter()
            .enumerate()
            .map(|(i, s)| (i as u64 + 1, s))
            .collect();
        let definition = Definition { recipe, steps };
        definition.validate()?;
        let key = self.allocate()?;
        self.definitions.insert(key, definition);
        Ok(key)
    }

    fn allocate(&mut self) -> Result<u64> {
        let id = self.next_id;
        self.next_id = id.checked_add(1).context("No link IDs left")?;
        Ok(id)
    }

    pub(super) fn add(&mut self, instance: Instance) -> Result<u64> {
        let key = self.allocate()?;
        self.instances.insert(key, instance);
        Ok(key)
    }

    pub(super) fn validate(&self) -> Result<()> {
        ensure!(
            self.version == 1,
            "Unknown behaviour format version {}",
            self.version
        );
        let mut ids = BTreeSet::new();
        for &id in self.definitions.keys().chain(self.instances.keys()) {
            ensure!(
                id > 0 && id < self.next_id && ids.insert(id),
                "Invalid behaviour ID {id}"
            );
        }
        let mut names = BTreeSet::new();
        for d in self.definitions.values() {
            d.validate()?;
            ensure!(
                names.insert(d.recipe.name.to_lowercase()),
                "Duplicate behaviour name"
            );
        }
        self.validate_ownership()
    }

    fn validate_ownership(&self) -> Result<()> {
        let mut owned = BTreeSet::new();
        let mut pickups = BTreeSet::new();
        for i in self.instances.values() {
            let d = self
                .definitions
                .get(&i.definition)
                .context("Broken definition link")?;
            i.validate(d)?;
            for id in i.rules.values() {
                ensure!(
                    owned.insert((&i.scene, id)),
                    "{} · Rule {id} is already linked",
                    i.scene
                );
            }
            for &id in i.last_applied.pickups.keys() {
                ensure!(
                    pickups.insert((&i.scene, id)),
                    "{} · Pickup #{id} is already linked",
                    i.scene
                );
            }
        }
        Ok(())
    }
}

impl Definition {
    fn validate(&self) -> Result<()> {
        let b = &self.recipe;
        b.grid.validate().map_err(anyhow::Error::msg)?;
        ensure!(
            !b.entities.is_empty() && !b.selected.is_empty(),
            "Choose objects and at least one rule"
        );
        ensure!(
            !b.name.trim().is_empty() && !b.source.is_empty(),
            "Name the behaviour and choose a source scene"
        );
        let entities: BTreeSet<_> = b.entities.iter().map(|e| e.entity.id).collect();
        ensure!(
            entities.len() == b.entities.len(),
            "Duplicate object in the selection"
        );
        ensure!(
            b.selected.len() == b.candidates.len()
                && b.selected
                    .iter()
                    .all(|id| !id.trim().is_empty() && b.candidates.iter().any(|r| &r.id == id)),
            "Select unique rules"
        );
        ensure!(
            b.external_targets().is_empty() && b.extend.is_empty() && b.drop.is_none(),
            "Include all referenced objects or leave those rules in the scene"
        );
        let actual: BTreeSet<_> = self.steps.values().cloned().collect();
        let expected: BTreeSet<_> = Step::all(b).into_iter().collect();
        ensure!(
            self.steps.len() == actual.len() && actual == expected && !self.steps.contains_key(&0),
            "Invalid step IDs"
        );
        for param in self.parameters() {
            param.value.check()?;
        }
        Ok(())
    }

    pub(super) fn default_dock(&self) -> Result<Option<String>> {
        let docks: BTreeSet<_> = self
            .recipe
            .candidates
            .iter()
            .flat_map(|r| Links::inspect(r).exits)
            .filter(|(room, _)| room == &self.recipe.source)
            .map(|(_, dock)| dock)
            .collect();
        ensure!(
            docks.len() <= 1,
            "Select rules with a single local return anchor"
        );
        Ok(docks.into_iter().next())
    }
}

impl Instance {
    pub(super) fn bind(
        definition: u64,
        scene: &Scene,
        grid: Grid,
        actors: Vec<u32>,
        dock: Option<String>,
    ) -> Self {
        Self {
            definition,
            scene: scene.name.clone(),
            grid,
            actors,
            dock,
            rules: BTreeMap::new(),
            overrides: BTreeMap::new(),
            last_applied: Fingerprint {
                rules: String::new(),
                pickups: BTreeMap::new(),
            },
        }
    }
    pub(crate) fn host(&self) -> EntityId {
        self.actors[0]
    }

    fn validate(&self, d: &Definition) -> Result<()> {
        self.grid.validate().map_err(anyhow::Error::msg)?;
        ensure!(
            self.actors.len() == d.recipe.entities.len()
                && self.actors.iter().collect::<BTreeSet<_>>().len() == self.actors.len(),
            "Incomplete object bindings"
        );
        ensure!(
            !self.scene.is_empty()
                && self.rules.len() == d.recipe.candidates.len()
                && self.rules.keys().eq(d.recipe.selected.iter()),
            "Incomplete rule bindings"
        );
        ensure!(
            self.rules.values().all(|name| !name.trim().is_empty()),
            "Empty rule ID"
        );
        ensure!(
            self.last_applied.rules.len() == 64,
            "Missing last applied revision"
        );
        ensure!(
            self.dock.is_some() == d.default_dock()?.is_some(),
            "Invalid return anchor"
        );
        d.resolved(&self.overrides)?;
        Ok(())
    }

    pub(super) fn bound(&self, d: &Definition, scene: &Scene) -> Result<Output> {
        let b = d.resolved(&self.overrides)?;
        ensure!(
            self.scene == scene.name && self.actors.len() == b.entities.len(),
            "Invalid object binding"
        );
        let mut output = Output::default();
        let mut ids = BTreeMap::new();
        for (original, &id) in b.entities.iter().zip(&self.actors) {
            let next = scene
                .entity(id)
                .with_context(|| format!("Missing object #{id}"))?;
            ensure!(
                next.entity_kind == original.entity.entity_kind
                    && next.category == original.entity.category,
                "Object #{id} has a different kind or category"
            );
            ids.insert(original.entity.id, id);
            if let Some(pickup) = &original.components.pickup {
                output.pickups.insert(id, pickup.clone());
            }
        }
        let host = scene.stored_entity(self.host()).context("Missing host")?;
        let mut dest = Placement::at(self.grid.center(&host));
        dest.dock = self.dock.clone();
        for rule in &b.candidates {
            let mut r = b
                .bind_rule(rule, scene, self.grid, &dest, &ids)
                .map_err(anyhow::Error::msg)?;
            if !self.overrides.is_empty() {
                let refs = Links::inspect(&r);
                ensure!(
                    refs.reads
                        .union(&refs.writes)
                        .all(|actor| self.actors.contains(actor)),
                    "{} refers to an object outside this instance",
                    r.id
                );
            }
            if let Some(id) = self.rules.get(&r.id) {
                r.id.clone_from(id);
            }
            output.rules.rules.push(r);
        }
        Ok(output)
    }

    pub(super) fn verify(&self, d: &Definition, scene: &Scene) -> Result<Output> {
        let expected = self.bound(d, scene)?;
        ensure!(
            self.last_applied == expected.fingerprint(),
            "The definition or the host tile changed outside the link"
        );
        expected.check(scene)?;
        Ok(expected)
    }

    pub(super) fn refresh_revision(&mut self, d: &Definition, scene: &Scene) -> Result<()> {
        self.last_applied = self.bound(d, scene)?.fingerprint();
        Ok(())
    }

    pub(super) fn record(&mut self, d: &Definition, scene: &Scene) -> Result<()> {
        let expected = self.bound(d, scene)?;
        expected.check(scene)?;
        self.last_applied = expected.fingerprint();
        Ok(())
    }
}

impl Output {
    fn fingerprint(&self) -> Fingerprint {
        Fingerprint {
            rules: toki_core::playtest::revision(&self.rules),
            pickups: self.pickups.clone(),
        }
    }

    fn check(&self, scene: &Scene) -> Result<()> {
        for r in &self.rules.rules {
            let mut found = scene.rules.rules.iter().filter(|actual| r.id == actual.id);
            ensure!(
                found.next() == Some(r) && found.next().is_none(),
                "{} · {} has diverged, is missing or is ambiguous. Detach or repair it before updating.",
                scene.name,
                r.id
            );
        }
        for (&id, pickup) in &self.pickups {
            ensure!(
                scene.components().pickup(id) == Some(pickup),
                "{} · Pickup #{id} has diverged",
                scene.name
            );
        }
        Ok(())
    }

    pub(super) fn install(self, scene: &mut Scene) -> Result<()> {
        for rule in self.rules.rules {
            let dest = scene
                .rules
                .rules
                .iter_mut()
                .find(|r| r.id == rule.id)
                .context("Missing rule")?;
            *dest = rule;
        }
        for (id, pickup) in self.pickups {
            scene.components_mut().set_pickup(id, Some(pickup));
        }
        Ok(())
    }
}
