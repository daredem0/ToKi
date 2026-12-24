//! Entity inspector - single or multi-entity selection editing.

use super::super::super::inspector_trait::{Inspector, InspectorContext};
use super::super::InspectorSystem;
use toki_core::entity::EntityId;

/// Inspector for single or multi-entity selection.
pub struct EntityInspector {
    entity_id: EntityId,
}

impl EntityInspector {
    pub fn new(entity_id: EntityId) -> Self {
        Self { entity_id }
    }
}

impl Inspector for EntityInspector {
    fn render(&mut self, ui: &mut egui::Ui, ctx: &mut InspectorContext<'_>) -> bool {
        let mut entity_changed = false;

        if ctx.ui_state.has_multi_entity_selection() {
            ui.heading(format!(
                "Entities: {}",
                ctx.ui_state.selected_entity_ids().len()
            ));
            ui.separator();
            entity_changed = InspectorSystem::render_multi_scene_entity_editor(ui, ctx.ui_state);
        } else {
            ui.separator();
            ui.heading(format!("Entity {}", self.entity_id));
            ui.separator();

            if let Some(scene_entity) =
                InspectorSystem::find_selected_scene_entity(ctx.ui_state, self.entity_id)
            {
                let flags = ctx
                    .project
                    .as_deref()
                    .map(|p| p.metadata.runtime.flags.declarations.as_slice())
                    .unwrap_or_default();
                crate::ui::rule_browser::inspector(ui, ctx.ui_state, flags, self.entity_id);
                let warnings = toki_core::entity::validate_stored_entity_warnings(&scene_entity);
                for warning in &warnings {
                    ui.colored_label(egui::Color32::from_rgb(255, 210, 80), warning);
                }
                if !warnings.is_empty() {
                    ui.separator();
                }
                let mut draft = super::super::EntityPropertyDraft::from_entity(&scene_entity);
                let mut draft_changed = InspectorSystem::render_scene_entity_editor(
                    ui,
                    &mut draft,
                    &ctx.ui_state.project.available_palettes,
                    ctx.config,
                );
                draft_changed |= InspectorSystem::render_scene_entity_decoration_editor(
                    ui,
                    ctx.ui_state,
                    &mut draft,
                    ctx.config,
                    ctx.renderer.as_deref_mut(),
                );
                if draft_changed {
                    entity_changed = InspectorSystem::apply_entity_property_draft_with_undo(
                        ctx.ui_state,
                        self.entity_id,
                        &draft,
                    );
                }
            } else {
                ui.label("Runtime-only entity (read-only)");
                ui.separator();
                InspectorSystem::render_runtime_entity_read_only(
                    ui,
                    ctx.game_state,
                    self.entity_id,
                );
            }
        }

        if entity_changed {
            ctx.ui_state.scene_content_changed = true;
        }
        entity_changed
    }

    fn name(&self) -> &'static str {
        "Entity"
    }
}
