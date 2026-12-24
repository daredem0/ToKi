//! Route linked object moves through the same command that owns the tile rules.
use super::{EditorCommand, EditorUI};
use anyhow::{ensure, Context, Result};

impl EditorCommand {
    pub(super) fn with_links(self, ui: &EditorUI) -> Result<Self> {
        let library = ui.project.behaviors.library();
        if library.instances.is_empty() {
            return Ok(self);
        }
        match &self {
            Self::DeleteScene(cmd) => {
                let name = &cmd.data.removed_scene.scene.name;
                ensure!(
                    !library.has_instances(name),
                    "Detach the linked instances in {name} before deleting the scene."
                );
            }
            Self::RemoveEntity(cmd) => {
                for removed in &cmd.removed_entities {
                    let id = removed.entity.entity.id;
                    ensure!(
                        library.for_entity(&cmd.scene_name, id).next().is_none(),
                        "Detach the linked behaviours on #{id} before deleting this object."
                    );
                }
            }
            Self::UpdateScene(cmd) => library.guard_scene(&cmd.before, &cmd.after)?,
            Self::MoveEntities(cmd) if library.has_instances(&cmd.scene_name) => {
                let mut next = ui
                    .get_scene(&cmd.scene_name)
                    .context("Scene removed")?
                    .clone();
                for target in &cmd.after_positions {
                    next.entity_mut(target.id)
                        .context("Object removed")?
                        .position = target.position;
                }
                if let Some(command) = library.moving(ui, next, true)? {
                    return Ok(command);
                }
            }
            Self::UpdateEntities(cmd) if library.has_instances(&cmd.scene_name) => {
                let mut next = ui
                    .get_scene(&cmd.scene_name)
                    .context("Scene removed")?
                    .clone();
                for entity in &cmd.after_entities {
                    let index = next
                        .entity_index(entity.entity.id)
                        .context("Object removed")?;
                    next.remove_entity_at(index);
                    next.insert_stored_entity(index, entity.clone());
                }
                if let Some(command) = library.moving(ui, next, true)? {
                    return Ok(command);
                }
            }
            Self::UpdateSceneRulesGraph(cmd) if library.has_instances(&cmd.scene_name) => {
                if let Some((_, objects)) = &cmd.entities {
                    let mut next = ui
                        .get_scene(&cmd.scene_name)
                        .context("Scene removed")?
                        .clone();
                    next.rules.clone_from(&cmd.after_rule_set);
                    next.clear_entities();
                    for entity in objects {
                        next.add_stored_entity(entity.clone());
                    }
                    if let Some(command) = library.moving(ui, next, false)? {
                        return Ok(command);
                    }
                } else {
                    library.guard_rules(
                        &cmd.scene_name,
                        &cmd.before_rule_set,
                        &cmd.after_rule_set,
                    )?;
                }
            }
            _ => {}
        }
        Ok(self)
    }
}
