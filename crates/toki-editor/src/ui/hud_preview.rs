//! A scratch world for evaluating the same bindings as play. Never written to a project.
use crate::project::Project;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
use toki_core::{
    entity::EntityStats, game::SceneSystem, project_runtime::ProjectFlagDefinition,
    ui_icons::UiIconCache, ui_layout::UiTheme, FlagValue, GameState,
};

#[derive(Debug, Clone)]
pub(crate) struct HudPreview {
    pub health: u32,
    pub inventory: Vec<(String, u32)>,
    pub flags: BTreeMap<String, FlagValue>,
    pub theme: UiTheme,
    pub icons: UiIconCache,
    pub warnings: Vec<String>,
    source: Option<(PathBuf, Option<String>)>,
    load_error: Option<String>,
}

impl Default for HudPreview {
    fn default() -> Self {
        Self {
            health: 12,
            inventory: vec![],
            flags: BTreeMap::new(),
            theme: UiTheme::default(),
            icons: UiIconCache::default(),
            warnings: vec![],
            source: None,
            load_error: None,
        }
    }
}

impl HudPreview {
    pub fn sync(&mut self, root: &Path, project: Option<&Project>) {
        let key = (
            root.to_owned(),
            project.and_then(|p| p.metadata.runtime.display.indexed_palette_override.clone()),
        );
        self.theme = project
            .map(|p| p.metadata.runtime.ui.theme.clone())
            .unwrap_or_default();
        if self.source.as_ref() == Some(&key) {
            return;
        }
        if self.source.as_ref().is_some_and(|(path, _)| path != root) {
            self.flags.clear();
            self.inventory.clear();
            self.health = 12;
        }
        self.load_error = None;
        self.icons = UiIconCache::from_project(root, key.1.clone()).unwrap_or_else(|e| {
            self.load_error = Some(e.to_string());
            UiIconCache::default()
        });
        self.source = Some(key);
    }

    pub fn world(
        &self,
        declared: &[ProjectFlagDefinition],
    ) -> (GameState, toki_core::entity::EntityId) {
        let mut game = GameState::new_empty();
        let player = SceneSystem::spawn_player_at(&mut game, glam::IVec2::ZERO);
        let entities = game.world_mut().entity_manager_mut();
        if let Some(combat) = entities.combat_mut(player) {
            combat.stats = EntityStats::from_legacy_health(Some(self.health));
            combat.health = Some(self.health);
        }
        let inventory = entities
            .storage_mut()
            .components_mut()
            .ensure_inventory(player);
        for (item, count) in &self.inventory {
            if !item.trim().is_empty() {
                inventory.add_item(item, *count);
            }
        }
        for flag in declared {
            game.set_flag(&flag.id, flag.default_value.clone());
        }
        for (key, value) in &self.flags {
            game.set_flag(key, value.clone());
        }
        (game, player)
    }

    pub fn controls(&mut self, ui: &mut egui::Ui, declared: &[ProjectFlagDefinition]) {
        ui.collapsing("Sample values", |ui| {
            ui.small("Only the preview uses these values.");
            ui.horizontal(|ui| {
                ui.label("Health");
                ui.add(egui::DragValue::new(&mut self.health).range(0..=i32::MAX as u32));
                if ui.button("Reset").clicked() {
                    self.flags.clear();
                    self.inventory.clear();
                    self.health = 12;
                }
            });
            ui.horizontal(|ui| {
                ui.label("Inventory");
                if ui.small_button("+ item").clicked() {
                    self.inventory.push((String::new(), 1));
                }
            });
            self.inventory.retain_mut(|(name, count)| {
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(name)
                            .desired_width(105.)
                            .hint_text("Item name"),
                    );
                    ui.add(egui::DragValue::new(count).range(0..=i32::MAX as u32));
                    !ui.small_button("×").clicked()
                })
                .inner
            });
            for flag in declared {
                let value = self
                    .flags
                    .entry(flag.id.clone())
                    .or_insert_with(|| flag.default_value.clone());
                ui.horizontal(|ui| {
                    ui.label(&flag.id);
                    match value {
                        FlagValue::Bool(b) => ui.checkbox(b, ""),
                        FlagValue::Int(i) => ui.add(egui::DragValue::new(i)),
                        FlagValue::String(s) => ui.text_edit_singleline(s),
                    }
                });
            }
        });
        if ui.small_button("Reload icon art").clicked() {
            self.source = None;
        }
        for message in self.load_error.iter().chain(&self.warnings) {
            ui.colored_label(ui.visuals().warn_fg_color, message);
        }
    }
}
