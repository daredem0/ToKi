//! Validate ownership at the history boundary. A move can rebind the host tile,
//! but an ordinary scene command cannot rewrite the linked gameplay.
use super::*;
use crate::{editor_services::rule_links::FlagReferences, ui::undo_redo::EditorCommand};

impl Library {
    pub(crate) fn has_instances(&self, name: &str) -> bool {
        self.instances.values().any(|i| i.scene == name)
    }

    pub(crate) fn guard_rules(&self, name: &str, before: &RuleSet, after: &RuleSet) -> Result<()> {
        if before == after {
            return Ok(());
        }
        for i in self.instances.values().filter(|i| i.scene == name) {
            for id in i.rules.values() {
                let old = before.rules.iter().filter(|r| &r.id == id);
                let new = after.rules.iter().filter(|r| &r.id == id);
                ensure!(
                    old.eq(new),
                    "{id} belongs to {}. Override a setting or detach this instance first.",
                    self.definitions[&i.definition].recipe.name
                );
            }
        }
        Ok(())
    }

    pub(crate) fn guard_scene(&self, before: &Scene, after: &Scene) -> Result<()> {
        if !self.has_instances(&before.name) {
            return Ok(());
        }
        ensure!(
            before.name == after.name && before.maps == after.maps,
            "Detach the linked instances before replacing this room or map"
        );
        self.guard_rules(&before.name, &before.rules, &after.rules)?;
        for i in self.instances.values().filter(|i| i.scene == before.name) {
            i.verify(&self.definitions[&i.definition], after)
                .context("Detach the affected instance or restore the linked object first")?;
        }
        Ok(())
    }

    pub(crate) fn moving(
        &self,
        ui: &EditorUI,
        mut after: Scene,
        follow: bool,
    ) -> Result<Option<EditorCommand>> {
        let before = ui.get_scene(&after.name).context("The scene was removed")?;
        let mut next = self.clone();
        let mut changed = false;
        for i in next
            .instances
            .values_mut()
            .filter(|i| i.scene == after.name)
        {
            let d = &self.definitions[&i.definition];
            i.verify(d, before)
                .context("Repair or detach this instance before moving it")?;
            if follow {
                let output = i.bound(d, &after)?;
                for rule in output.rules.rules {
                    let current = after
                        .rules
                        .rules
                        .iter_mut()
                        .find(|r| r.id == rule.id)
                        .context("Missing linked rule")?;
                    current.trigger = rule.trigger;
                }
            }
            let old = i.clone();
            i.record(d, &after).context(
                "Move all linked tile triggers together. Override or detach the instance to change its rules or reward.",
            )?;
            changed |= *i != old;
        }
        if !changed {
            return Ok(None);
        }
        let rooms = BTreeMap::from([(after.name.clone(), after)]);
        Ok(Some(EditorCommand::Behaviors(Box::new(Command::build(
            ui, next, rooms,
        )?))))
    }

    pub(crate) fn check_links(&self, ui: &EditorUI) -> Result<()> {
        for i in self.instances.values() {
            let scene = ui
                .get_scene(&i.scene)
                .with_context(|| format!("Linked scene {} is missing", i.scene))?;
            i.verify(&self.definitions[&i.definition], scene)?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub(crate) struct FlagEdit([Arc<Library>; 2]);

impl PartialEq for FlagEdit {
    fn eq(&self, other: &Self) -> bool {
        self.0
            .iter()
            .zip(&other.0)
            .all(|(a, b)| Arc::ptr_eq(a, b) || document::equivalent(a, b))
    }
}

impl FlagEdit {
    pub(crate) fn collect(
        ui: &EditorUI,
        project: &Project,
        refs: &mut FlagReferences,
    ) -> Result<Option<Self>> {
        let session = &ui.project.behaviors;
        session.verify(project)?;
        let mut next = (*session.current).clone();
        for d in next.definitions.values_mut() {
            refs.rules(
                &format!("{FILE} / {}", d.recipe.name),
                &mut d.recipe.candidates,
            )?;
        }
        for (&id, i) in &mut next.instances {
            for (field, v) in &mut i.overrides {
                if let Value::Formula(formula) = v {
                    refs.expression(format!("{FILE} / instance {id} / step {field}"), formula)?;
                }
            }
        }
        if document::equivalent(session.library(), &next) {
            return Ok(None);
        }
        session.library().check_links(ui)?;
        for i in next.instances.values_mut() {
            let scene = ui.get_scene(&i.scene).context("Linked scene was removed")?;
            i.refresh_revision(&next.definitions[&i.definition], scene)?;
        }
        next.validate()?;
        Ok(Some(Self([session.current.clone(), Arc::new(next)])))
    }

    pub(crate) fn verify(&self, session: &Session, forward: bool) -> Result<()> {
        let expected = &self.0[usize::from(!forward)];
        ensure!(
            Arc::ptr_eq(&session.current, expected)
                || document::equivalent(session.library(), expected),
            "Behaviours changed"
        );
        Ok(())
    }

    pub(crate) fn install(&self, session: &mut Session, forward: bool) {
        session.install(self.0[usize::from(forward)].clone());
    }
}

impl Library {
    pub(crate) fn inspect(&self, id: u64, scenes: &[Scene]) -> Result<()> {
        let i = self.instances.get(&id).context("Instance removed")?;
        let scene = scenes
            .iter()
            .find(|room| room.name == i.scene)
            .context("Missing linked room")?;
        i.verify(&self.definitions[&i.definition], scene)?;
        Ok(())
    }
}
