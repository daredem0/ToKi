//! A single typed traversal for both reference inspection and copying.
use std::collections::{BTreeMap, BTreeSet};
use toki_core::{
    entity::EntityId,
    expression::Expression,
    rules::*,
    value_path::{ValuePathAccessor, ValuePathRoot},
};

#[derive(Default, Debug, serde::Serialize)]
pub struct Links {
    pub dynamic: bool,
    pub reads: BTreeSet<EntityId>,
    pub writes: BTreeSet<EntityId>,
    pub flags: BTreeSet<String>,
    pub flag_writes: BTreeSet<String>,
    pub items: BTreeSet<String>,
    pub dialogs: BTreeSet<String>,
    pub exits: Vec<(String, String)>,
    pub warnings: BTreeSet<String>,
    pub tile: Option<(u32, u32)>,
    pub checks: Vec<BTreeSet<EntityId>>,
    pub effects: Vec<BTreeSet<EntityId>>,
    invalid: Option<String>,
}

impl Links {
    pub fn inspect(rule: &Rule) -> Self {
        Self::walk(&mut rule.clone(), &BTreeMap::new())
    }

    pub fn remap(
        rule: &mut Rule,
        replacements: &BTreeMap<EntityId, EntityId>,
    ) -> Result<(), String> {
        let mut candidate = rule.clone();
        let links = Self::walk(&mut candidate, replacements);
        if let Some(error) = links.invalid {
            return Err(error);
        }
        *rule = candidate;
        Ok(())
    }

    pub fn mentions(&self, id: EntityId) -> bool {
        self.reads.contains(&id) || self.writes.contains(&id)
    }

    fn walk(rule: &mut Rule, replacements: &BTreeMap<EntityId, EntityId>) -> Self {
        let mut visitor = Self::start(&mut rule.trigger, replacements);
        for check in &mut rule.conditions {
            visitor.local.clear();
            visitor.condition(check);
            visitor
                .links
                .checks
                .push(std::mem::take(&mut visitor.local));
        }
        for action in &mut rule.actions {
            visitor.local.clear();
            visitor.action(action);
            visitor
                .links
                .effects
                .push(std::mem::take(&mut visitor.local));
        }
        visitor.links
    }
    fn start<'a>(
        trigger: &mut RuleTrigger,
        replacements: &'a BTreeMap<EntityId, EntityId>,
    ) -> Visitor<'a> {
        let mut visitor = Visitor {
            links: Self {
                tile: trigger.tile_coordinates(),
                ..Default::default()
            },
            local: BTreeSet::new(),
            context: trigger.provides_context(),
            replacements,
            flags: None,
        };
        match trigger {
            RuleTrigger::OnCollision { entity }
            | RuleTrigger::OnDeath { entity }
            | RuleTrigger::OnDamaged { entity }
            | RuleTrigger::OnInteract { entity, .. } => {
                if let Some(target) = entity {
                    visitor.target(target, false);
                }
            }
            RuleTrigger::OnDialogComplete {
                dialog_id,
                outcome_id,
            } => {
                visitor
                    .links
                    .dialogs
                    .insert(format!("{dialog_id} to {outcome_id}"));
            }
            _ => {}
        }
        visitor
    }

    /// Keep a typed match attached to its precise step, including references
    /// inside expressions. A trigger target belongs to the trigger alone.
    pub fn steps(rule: &Rule) -> Vec<Self> {
        let empty = BTreeMap::new();
        let mut visitor = Self::start(&mut rule.trigger.clone(), &empty);
        let mut steps = Vec::with_capacity(1 + rule.conditions.len() + rule.actions.len());
        steps.push(std::mem::take(&mut visitor.links));
        for condition in &rule.conditions {
            visitor.condition(&mut condition.clone());
            steps.push(std::mem::take(&mut visitor.links));
        }
        for action in &rule.actions {
            visitor.action(&mut action.clone());
            steps.push(std::mem::take(&mut visitor.links));
        }
        steps
    }
}

struct Visitor<'a> {
    links: Links,
    local: BTreeSet<EntityId>,
    context: bool,
    replacements: &'a BTreeMap<EntityId, EntityId>,
    flags: Option<&'a mut FlagReferences>,
}
impl Visitor<'_> {
    fn target(&mut self, target: &mut RuleTarget, write: bool) {
        if self.flags.is_some() {
            return;
        }
        self.links.dynamic |= target.requires_trigger_context();
        if let RuleTarget::Entity(id) = target {
            self.local.insert(*id);
            if write {
                self.links.writes.insert(*id);
            } else {
                self.links.reads.insert(*id);
            }
            if let Some(&next) = self.replacements.get(id) {
                *id = next;
            }
        } else if target.requires_entity_owner()
            || (target.requires_trigger_context() && !self.context)
        {
            let warning = format!("{target:?} is unavailable for this scene trigger");
            if write || target.requires_entity_owner() {
                self.links.invalid = Some(warning.clone());
            }
            self.links.warnings.insert(warning);
        }
    }

    fn expression(&mut self, source: &mut String, field: &str) {
        let paths = match Expression::paths(source) {
            Ok(paths) => paths,
            Err(error) => {
                self.links.invalid = Some(error.to_string());
                self.links.warnings.insert(error.to_string());
                return;
            }
        };
        // Replacing right-to-left keeps earlier byte offsets valid for IDs of any length.
        for (span, path) in paths.into_iter().rev() {
            match path.root() {
                ValuePathRoot::Entity(id) => {
                    self.target(&mut RuleTarget::Entity(*id), false);
                    if let Some(new) = self.replacements.get(id) {
                        let suffix = source[span.start..span.end]
                            .splitn(3, '.')
                            .nth(2)
                            .unwrap_or_default();
                        let replacement = format!("entity.{new}.{suffix}");
                        source.replace_range(span.start..span.end, &replacement);
                    }
                }
                ValuePathRoot::SelfEntity => self.target(&mut RuleTarget::TriggerSelf, false),
                ValuePathRoot::Target => self.target(&mut RuleTarget::TriggerOther, false),
                _ => {}
            }
            match path.accessor() {
                ValuePathAccessor::Flag(key) => {
                    self.links.flags.insert(key.clone());
                    if let Some(edit) = self.flags.as_mut() {
                        edit.replace_path(source, key, span.start..span.end, field);
                    }
                }
                ValuePathAccessor::InventoryCount(item) => {
                    self.links.items.insert(item.clone());
                }
                _ => {}
            }
        }
    }

    fn condition(&mut self, condition: &mut RuleCondition) {
        use RuleCondition::*;
        match condition {
            Expression { expression } => self.expression(expression, "expression"),
            WithinRange { origin, target, .. } => {
                self.target(origin, false);
                self.target(target, false);
            }
            InteractionFocus { target, .. }
            | TargetExists { target }
            | EntityActive { target, .. }
            | HealthAbove { target, .. }
            | HealthBelow { target, .. }
            | EntityIsKind { target, .. }
            | EntityHasTag { target, .. } => self.target(target, false),
            TriggerOtherIsPlayer | TriggerOtherIsKind { .. } | TriggerOtherHasTag { .. } => {
                self.target(&mut RuleTarget::TriggerOther, false)
            }
            HasInventoryItem {
                target, item_id, ..
            } => {
                self.target(target, false);
                self.links.items.insert(item_id.clone());
            }
            FlagEquals { flag, .. } | FlagSet { flag } | FlagGreaterThan { flag, .. } => {
                self.links.flags.insert(flag.clone());
                self.direct_flag(flag);
            }
            Always | KeyHeld { .. } | EntryReason { .. } => {}
        }
    }

    fn direct_flag(&mut self, flag: &mut String) {
        if let Some(edit) = self.flags.as_mut() {
            edit.direct(flag);
        }
    }

    fn number(&mut self, n: &mut RuleIntSource, field: &str) {
        if let RuleIntSource::Expression { expr } = n {
            self.expression(expr, field);
        }
    }
    fn vector(&mut self, v: &mut RuleVec2IntSource) {
        if let Some((x, y)) = v.expression_components_mut() {
            self.number(x, "x.expr");
            self.number(y, "y.expr");
        }
    }
    fn value(&mut self, v: &mut RuleFlagValueSource) {
        let field = "value.expr";
        if let RuleFlagValueSource::Expression { expr } = v {
            self.expression(expr, field);
        }
    }
    fn action(&mut self, action: &mut RuleAction) {
        use RuleAction::*;
        match action {
            PlayCue(action) => {
                if let Some(target) = &mut action.target {
                    self.target(target, false);
                }
            }
            Lighting { target, .. } => {
                if let Some(target) = target {
                    self.target(target, false)
                }
            }
            PlayAnimation { target, .. }
            | DestroySelf { target }
            | SetEntityActive { target, .. } => self.target(target, true),
            SetVelocity { target, velocity } => {
                self.target(target, true);
                self.vector(velocity);
            }
            Spawn { position, .. } => self.vector(position),
            TeleportEntity {
                target,
                tile_x,
                tile_y,
            } => {
                self.target(target, true);
                self.number(tile_x, "tile_x.expr");
                self.number(tile_y, "tile_y.expr");
            }
            DamageEntity { target, amount } | HealEntity { target, amount } => {
                self.target(target, true);
                self.number(amount, "amount.expr");
            }
            AddInventoryItem {
                target, item_id, ..
            }
            | RemoveInventoryItem {
                target, item_id, ..
            } => {
                self.target(target, true);
                self.links.items.insert(item_id.clone());
            }
            SwitchScene {
                scene_name,
                spawn_point_id,
                ..
            } => self
                .links
                .exits
                .push((scene_name.to_string(), spawn_point_id.clone())),
            StartDialog { dialog_id } => {
                self.links.dialogs.insert(dialog_id.to_string());
            }
            UpdateUiBinding { value, .. } => self.value(value),
            SetFlag { flag, value } => {
                self.links.flag_writes.insert(flag.clone());
                self.direct_flag(flag);
                self.value(value);
            }
            IncrementFlag { flag, amount } => {
                self.links.flag_writes.insert(flag.clone());
                self.direct_flag(flag);
                self.number(amount, "amount.expr");
            }
            ClearFlag { flag } => {
                self.links.flag_writes.insert(flag.clone());
                self.direct_flag(flag);
            }
            Atmosphere(_)
            | PlayMusic { .. }
            | CancelCueGroup { .. }
            | PlaySound { .. }
            | SaveGame { .. }
            | LoadGame { .. }
            | ShowUi { .. }
            | HideUi { .. } => {}
        }
    }
}

/// Records each use while rewriting a private candidate. The same visitor
/// covers flat rules, shared graph nodes and unchecked toolbox candidates.
pub struct FlagReferences {
    pub from: String,
    pub to: String,
    pub sites: Vec<String>,
    scope: String,
}

impl FlagReferences {
    pub fn new(from: &str, to: &str) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
            sites: Vec::new(),
            scope: String::new(),
        }
    }

    fn visit(&mut self, scope: String, edit: impl FnOnce(&mut Visitor<'_>)) -> anyhow::Result<()> {
        self.scope = scope;
        let mut visitor = Visitor {
            links: Links::default(),
            local: BTreeSet::new(),
            context: true,
            replacements: &BTreeMap::new(),
            flags: Some(self),
        };
        edit(&mut visitor);
        if let Some(message) = visitor.links.invalid {
            anyhow::bail!("{}: {message}", self.scope);
        }
        Ok(())
    }

    pub fn condition(
        &mut self,
        scope: String,
        condition: &mut RuleCondition,
    ) -> anyhow::Result<()> {
        self.visit(scope, |visitor| visitor.condition(condition))
    }

    pub fn action(&mut self, scope: String, action: &mut RuleAction) -> anyhow::Result<()> {
        self.visit(scope, |visitor| visitor.action(action))
    }

    pub fn expression(&mut self, scope: String, source: &mut String) -> anyhow::Result<()> {
        self.visit(scope, |visitor| visitor.expression(source, "expression"))
    }

    pub fn field(&mut self, scope: String, flag: &mut String) {
        self.scope = scope;
        self.direct(flag);
    }

    pub fn path(&mut self, scope: String, source: &mut String) -> anyhow::Result<()> {
        let path = toki_core::value_path::ValuePath::parse(source)
            .map_err(|error| anyhow::anyhow!("{scope}: {error}"))?;
        if let ValuePathAccessor::Flag(key) = path.accessor() {
            self.scope = scope;
            let start = source.len() - source.trim_start().len();
            let end = source.trim_end().len();
            self.replace_path(source, key, start..end, "path");
        }
        Ok(())
    }

    fn direct(&mut self, flag: &mut String) {
        if flag.trim() == self.from {
            self.sites.push(format!("{}.flag", self.scope));
            flag.clone_from(&self.to);
        }
    }

    fn replace_path(
        &mut self,
        source: &mut String,
        key: &str,
        span: std::ops::Range<usize>,
        field: &str,
    ) {
        if key == self.from {
            self.sites
                .push(format!("{}.{} at byte {}", self.scope, field, span.start));
            source.replace_range(span, &format!("flags.{}", self.to));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn links_distinguish_read_write_and_unavailable_participants() {
        let mut rule:Rule=serde_json::from_str(r#"{
        "id":"return","trigger":"OnUpdate",
        "conditions":[{"Expression":{"expression":"entity.54.health < 54 && flags.name == \"entity.54.health\""}},{"TargetExists":{"target":"TriggerSelf"}}],
        "actions":[{"SetEntityActive":{"target":{"Entity":55},"active":true}},
        {"AddInventoryItem":{"target":"Player","item_id":"potion54","count":54}},
        {"SwitchScene":{"scene_name":"pond","spawn_point_id":"dock"}}]
        }"#).unwrap();
        let links = Links::inspect(&rule);
        assert!(links.reads.contains(&54));
        assert!(links.writes.contains(&55));
        assert!(links.flags.contains("name"));
        assert_eq!(links.exits, [("pond".into(), "dock".into())]);
        assert!(!links.warnings.is_empty());
        Links::remap(&mut rule, &BTreeMap::from([(54, 109), (55, 110)])).unwrap();
        let RuleCondition::Expression { expression } = &rule.conditions[0] else {
            panic!()
        };
        assert_eq!(
            expression,
            r#"entity.109.health < 54 && flags.name == "entity.54.health""#
        );
        assert!(matches!(
            rule.actions[0],
            RuleAction::SetEntityActive {
                target: RuleTarget::Entity(110),
                ..
            }
        ));
        assert!(
            matches!(&rule.actions[1],RuleAction::AddInventoryItem{item_id,count:54,..} if item_id=="potion54")
        );
    }
}
