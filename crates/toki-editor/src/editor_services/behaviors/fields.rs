//! Step identities belong to the authoring definition. They never depend on graph
//! node IDs, which can change when a shared suffix is split.
use super::*;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) enum Value {
    Integer(i32),
    Formula(String),
    Sound(String),
    Item(String),
    Count(u32),
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Integer(i) => write!(f, "{i}"),
            Self::Count(c) => write!(f, "{c}"),
            Self::Formula(s) | Self::Item(s) | Self::Sound(s) => f.write_str(s),
        }
    }
}

impl Value {
    pub(super) fn check(&self) -> Result<()> {
        match self {
            Self::Formula(text) => {
                toki_core::expression::Expression::parse(text)?;
            }
            Self::Item(name) | Self::Sound(name) => {
                ensure!(!name.trim().is_empty(), "Choose a nonempty item or sound")
            }
            Self::Count(c) => ensure!(*c > 0, "A pickup must contain at least one item"),
            Self::Integer(_) => {}
        }
        Ok(())
    }
}

impl From<&RuleIntSource> for Value {
    fn from(n: &RuleIntSource) -> Self {
        match n {
            RuleIntSource::Literal(i) => Self::Integer(*i),
            RuleIntSource::Expression { expr } => Self::Formula(expr.clone()),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
pub(super) enum Step {
    Trigger(String),
    Condition(String, usize),
    Action(String, usize),
    Item(EntityId),
    Count(EntityId),
}

#[derive(Clone, Debug)]
pub(crate) struct Parameter {
    pub id: u64,
    pub label: String,
    pub value: Value,
}

impl Step {
    pub(super) fn all(recipe: &Blueprint) -> Vec<Self> {
        let mut steps = Vec::new();
        for r in &recipe.candidates {
            steps.push(Self::Trigger(r.id.clone()));
            steps.extend((0..r.conditions.len()).map(|i| Self::Condition(r.id.clone(), i)));
            steps.extend((0..r.actions.len()).map(|i| Self::Action(r.id.clone(), i)));
        }
        for e in &recipe.entities {
            if e.components.pickup.is_some() {
                steps.extend([Self::Item(e.entity.id), Self::Count(e.entity.id)]);
            }
        }
        steps
    }

    fn parameter(
        &self,
        recipe: &Blueprint,
        id: u64,
        binding: Option<&Instance>,
    ) -> Option<Parameter> {
        let pickup = |actor: &u32| {
            recipe
                .entities
                .iter()
                .find(|e| e.entity.id == *actor)?
                .components
                .pickup
                .as_ref()
        };
        let bound_id = |actor: &u32| {
            let slot = recipe.entities.iter().position(|e| e.entity.id == *actor);
            slot.and_then(|n| binding?.actors.get(n))
                .copied()
                .unwrap_or(*actor)
        };
        let (label, value) = match self {
            Self::Action(name, i) => {
                let r = recipe.candidates.iter().find(|r| &r.id == name)?;
                let action = r.actions.get(*i)?;
                let name = binding.and_then(|i| i.rules.get(name)).unwrap_or(name);
                (
                    format!("{name} · {}", action_label(action)?),
                    read_action(action)?,
                )
            }
            Self::Item(actor) => (
                format!("Pickup #{} · Item", bound_id(actor)),
                Value::Item(pickup(actor)?.item_id.clone()),
            ),
            Self::Count(actor) => (
                format!("Pickup #{} · Count", bound_id(actor)),
                Value::Count(pickup(actor)?.count),
            ),
            _ => return None,
        };
        Some(Parameter { id, label, value })
    }

    fn write(&self, recipe: &mut Blueprint, value: &Value) -> Result<()> {
        value.check()?;
        match (self, value) {
            (Self::Action(name, i), _) => {
                let action = recipe
                    .candidates
                    .iter_mut()
                    .find(|r| &r.id == name)
                    .and_then(|r| r.actions.get_mut(*i))
                    .context("Unknown action")?;
                write_action(action, value)?;
            }
            (Self::Item(id), Value::Item(name)) => {
                pickup_mut(recipe, *id)?.item_id.clone_from(name)
            }
            (Self::Count(id), Value::Count(n)) => pickup_mut(recipe, *id)?.count = *n,
            _ => bail!("This value does not match the selected parameter"),
        }
        Ok(())
    }
}

fn pickup_mut(recipe: &mut Blueprint, id: u32) -> Result<&mut PickupDef> {
    recipe
        .entities
        .iter_mut()
        .find(|e| e.entity.id == id)
        .and_then(|e| e.components.pickup.as_mut())
        .context("Missing pickup")
}

fn action_label(action: &RuleAction) -> Option<String> {
    Some(match action {
        RuleAction::IncrementFlag { flag, .. } => format!("Increment {flag}"),
        RuleAction::DamageEntity { .. } => "Damage".into(),
        RuleAction::HealEntity { .. } => "Heal".into(),
        RuleAction::PlaySound { .. } => "Sound".into(),
        _ => return None,
    })
}

pub(super) fn read_action(action: &RuleAction) -> Option<Value> {
    Some(match action {
        RuleAction::IncrementFlag { amount, .. }
        | RuleAction::DamageEntity { amount, .. }
        | RuleAction::HealEntity { amount, .. } => Value::from(amount),
        RuleAction::PlaySound { sound_id, .. } => Value::Sound(sound_id.clone()),
        _ => return None,
    })
}

pub(super) fn write_action(action: &mut RuleAction, value: &Value) -> Result<()> {
    match action {
        RuleAction::IncrementFlag { amount, .. }
        | RuleAction::DamageEntity { amount, .. }
        | RuleAction::HealEntity { amount, .. } => {
            *amount = match value {
                Value::Integer(i) => RuleIntSource::Literal(*i),
                Value::Formula(text) => RuleIntSource::Expression { expr: text.clone() },
                _ => bail!("Expected an integer or an expression"),
            };
        }
        RuleAction::PlaySound { sound_id, .. } => {
            let Value::Sound(sound) = value else {
                bail!("Choose a sound")
            };
            sound_id.clone_from(sound);
        }
        _ => bail!("This step has no exposed setting"),
    }
    Ok(())
}

impl Definition {
    pub(crate) fn parameters(&self) -> Vec<Parameter> {
        self.parameters_at(None)
    }

    pub(crate) fn parameters_at(&self, binding: Option<&Instance>) -> Vec<Parameter> {
        self.steps
            .iter()
            .filter_map(|(&id, step)| step.parameter(&self.recipe, id, binding))
            .collect()
    }
    pub(super) fn set(&mut self, field: u64, value: &Value) -> Result<()> {
        self.steps
            .get(&field)
            .context("Unknown parameter")?
            .write(&mut self.recipe, value)
    }
    pub(super) fn resolved(&self, overrides: &BTreeMap<u64, Value>) -> Result<Blueprint> {
        let mut recipe = self.recipe.clone();
        for (key, value) in overrides {
            self.steps
                .get(key)
                .context("Unknown override")?
                .write(&mut recipe, value)?;
        }
        Ok(recipe)
    }
    pub(super) fn field(&self, step: &Step) -> Option<u64> {
        self.steps
            .iter()
            .find(|(_, s)| *s == step)
            .map(|(&id, _)| id)
    }
}
