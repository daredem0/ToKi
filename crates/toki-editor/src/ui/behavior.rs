//! Copy or move ordinary scene objects together with their chosen rules.
use super::EditorUI;
use crate::{
    editor_services::{
        behavior::{self, Blueprint, Grid, Placement},
        rule_links::Links,
    },
    editor_viewport::EditorViewportContext,
};
use glam::{IVec2, UVec2};
use std::path::{Path, PathBuf};
use toki_core::{
    entity::EntityId,
    rules::{RuleAction, RuleCondition, RuleFlagValueSource, RuleIntSource, RuleTarget},
    FlagValue, Scene,
};

#[derive(Default)]
pub(crate) struct BehaviorPanel {
    recipe: Option<Blueprint>,
    dest: Placement,
    room: String,
    project: Option<PathBuf>,
    warning: String,
    replace_preset: bool,
    preview: Vec<(IVec2, UVec2)>,
    victim: Option<EntityId>,
    item: Option<EntityId>,
}

pub(crate) fn begin(
    editor: &mut EditorUI,
    grid: Grid,
    dragged: Option<(&[EntityId], IVec2)>,
) -> bool {
    let Some(scene) = editor
        .active_scene
        .as_deref()
        .and_then(|n| editor.get_scene(n))
    else {
        return false;
    };
    let selected = dragged
        .map(|d| d.0)
        .unwrap_or_else(|| editor.selected_entity_ids());
    let Ok(mut recipe) = Blueprint::capture(scene, selected, grid) else {
        return false;
    };
    let mut dest = Placement::at(recipe.origin());
    if let Some((_, delta)) = dragged {
        let first = &recipe.entities[0].entity;
        dest.tile =
            (first.position + first.size.as_ivec2() / 2 + delta).div_euclid(grid.tile.as_ivec2());
        if dest.tile == recipe.origin() {
            return false;
        }
        recipe
            .candidates
            .retain(|r| r.trigger.tile_coordinates().is_some());
        if recipe.candidates.is_empty() {
            return false;
        }
        recipe
            .selected
            .retain(|id| recipe.candidates.iter().any(|r| r.id == *id));
        dest.moving = true;
        dest.pixel_delta = Some(delta);
    }
    editor.behavior = BehaviorPanel {
        room: scene.name.clone(),
        recipe: Some(recipe),
        dest,
        ..Default::default()
    };
    true
}

pub(crate) fn open_preset(
    editor: &EditorUI,
    project: &Path,
    path: &Path,
) -> anyhow::Result<Blueprint> {
    let relative = path.strip_prefix(project)?;
    let path = crate::project::files::checked_path(project, relative)?;
    match editor.project.linked.pending(relative) {
        Some(text) => Blueprint::decode(text),
        None => Blueprint::open(&path),
    }
}

pub(crate) fn toolbox(editor: &mut EditorUI, ui: &mut egui::Ui, project: &Path) {
    ui.collapsing("Saved interactions", |ui| {
        let files = Blueprint::saved(project);
        if files.is_empty() {
            ui.small("Select an object, then use Copy with rules to save it here.");
        }
        for path in files {
            let Some(name) = path.file_stem().and_then(|n| n.to_str()) else {
                continue;
            };
            if ui.button(name).clicked() {
                match open_preset(editor, project, &path) {
                    Ok(recipe) => {
                        let dest = Placement::at(recipe.origin());
                        editor.behavior = BehaviorPanel {
                            recipe: Some(recipe),
                            room: editor.active_scene.clone().unwrap_or_default(),
                            project: Some(project.to_owned()),
                            dest,
                            ..Default::default()
                        };
                    }
                    Err(e) => editor.behavior.warning = e.to_string(),
                }
            }
        }
        if editor.behavior.recipe.is_none() && !editor.behavior.warning.is_empty() {
            ui.colored_label(ui.visuals().warn_fg_color, &editor.behavior.warning);
        }
    });
}

impl BehaviorPanel {
    pub(crate) fn has_pending_placement(&self) -> bool {
        self.recipe.is_some()
    }

    pub(crate) fn pick_tile(&mut self, pos: glam::Vec2, grid: Grid) -> bool {
        if self.recipe.is_none() || self.dest.moving {
            return false;
        }
        self.dest.tile =
            EditorViewportContext::world_to_tile_coords(pos.floor().as_ivec2(), grid.tile);
        true
    }
    pub(crate) fn paint(&self, ui: &egui::Ui, view: &EditorViewportContext) {
        let painter = ui.painter().with_clip_rect(view.display_rect());
        for &(pos, size) in &self.preview {
            if let Some(rect) = view.bounds_to_screen(pos, size) {
                painter.rect_filled(
                    rect,
                    1.0,
                    egui::Color32::from_rgba_unmultiplied(66, 232, 189, 55),
                );
                painter.rect_stroke(
                    rect,
                    1.0,
                    egui::Stroke::new(2., egui::Color32::from_rgb(70, 244, 198)),
                    egui::StrokeKind::Inside,
                );
            }
        }
    }
}

pub fn show(ctx: &egui::Context, editor: &mut EditorUI, path: Option<&Path>, grid: Option<Grid>) {
    if editor.behavior.recipe.is_none() {
        return;
    }
    let mut panel = std::mem::take(&mut editor.behavior);
    if panel.project.is_some() && panel.project.as_deref() != path {
        return;
    }
    panel.project = path.map(Path::to_owned);
    let Some(scene) = editor
        .active_scene
        .as_deref()
        .and_then(|n| editor.get_scene(n))
    else {
        return;
    };
    let Some(mut recipe) = panel.recipe.take() else {
        return;
    };
    if panel.room != scene.name {
        if panel.dest.moving {
            return;
        }
        panel.room = scene.name.clone();
        panel.dest = Placement::at(IVec2::ZERO);
        recipe.extend.clear();
    }
    panel.preview.clear();
    let mut open = true;
    let mut placement = None;
    let mut cancel = false;
    let title = if panel.dest.moving {
        "Move with rules"
    } else {
        "Copy with rules"
    };
    egui::Window::new(title)
        .open(&mut open)
        .default_width(430.)
        .default_height(490.)
        .vscroll(true)
        .show(ctx, |ui| {
            let Some(grid) = grid else {
                ui.label("Open a room with a map to place the selection.");
                return;
            };
            let unsaved = editor.project.linked.is_dirty();
            panel.options(ui, &mut recipe, scene, grid, path.filter(|_| !unsaved));
            if unsaved && !panel.dest.moving {
                ui.small("Save the project before writing a toolbox preset with these flags.");
            }
            let result = recipe.preview(scene, grid, &panel.dest).and_then(|patch| {
                patch.check_exits(&editor.scenes)?;
                Ok(patch)
            });
            match result {
                Ok(patch) => {
                    ui.strong("Preview");
                    for message in &patch.changes {
                        ui.label(message);
                    }
                    panel.preview = patch
                        .ids
                        .values()
                        .filter_map(|&id| patch.after.entity(id).map(|e| (e.position, e.size)))
                        .collect();
                    ui.horizontal(|ui| {
                        let label = if panel.dest.moving {
                            "Move selection"
                        } else {
                            "Place copy"
                        };
                        if ui.button(label).clicked() {
                            placement = Some(patch);
                        }
                        cancel = ui.button("Cancel").clicked();
                    });
                }
                Err(error) => {
                    ui.colored_label(ui.visuals().error_fg_color, error);
                }
            }
        });
    if let Some(patch) = placement {
        match behavior::commit(editor, patch) {
            Ok(()) => return,
            Err(e) => panel.warning = e,
        }
    }
    if open && !cancel {
        panel.recipe = Some(recipe);
        editor.behavior = panel;
    }
}

impl BehaviorPanel {
    fn options(
        &mut self,
        ui: &mut egui::Ui,
        recipe: &mut Blueprint,
        scene: &Scene,
        grid: Grid,
        path: Option<&Path>,
    ) {
        if recipe.source == scene.name {
            ui.heading(&scene.name);
        } else {
            ui.heading(format!("{} to {}", recipe.source, scene.name));
        }
        if self.dest.moving {
            ui.label(
                "Choose the tile triggers that should follow. Clear all to move only the objects.",
            );
        } else {
            ui.label("Click a map tile or enter coordinates. Switch rooms in the hierarchy to copy across scenes.");
            ui.horizontal(|ui| {
                ui.label("Tile");
                ui.add(egui::DragValue::new(&mut self.dest.tile.x).prefix("x "));
                ui.add(egui::DragValue::new(&mut self.dest.tile.y).prefix("y "));
            });
            if recipe.source == scene.name {
                self.members(ui, recipe, scene, grid);
            }
        }
        self.rules(ui, recipe, scene);
        if !self.dest.moving {
            self.settings(ui, recipe, scene);
            if let Some(root) = path {
                self.preset(ui, recipe, root);
            }
        }
        ui.separator();
        if !self.warning.is_empty() {
            ui.colored_label(ui.visuals().warn_fg_color, &self.warning);
        }
    }

    fn preset(&mut self, ui: &mut egui::Ui, recipe: &mut Blueprint, root: &Path) {
        ui.horizontal_wrapped(|ui| {
            if ui
                .add(
                    egui::TextEdit::singleline(&mut recipe.name)
                        .desired_width(140.)
                        .hint_text("Preset name"),
                )
                .changed()
            {
                self.replace_preset = false;
                self.warning.clear();
            }
            let label = if self.replace_preset {
                "Replace saved preset"
            } else {
                "Save to toolbox"
            };
            if ui
                .button(label)
                .on_hover_text("Existing placements stay independent.")
                .clicked()
            {
                let result = if self.replace_preset {
                    recipe.replace(root)
                } else {
                    recipe.save(root)
                };
                self.replace_preset = false;
                self.warning = match result {
                    Ok(()) => "Saved in Toolbox under Saved interactions".into(),
                    Err(error)
                        if error
                            .downcast_ref::<std::io::Error>()
                            .is_some_and(|e| e.kind() == std::io::ErrorKind::AlreadyExists) =>
                    {
                        self.replace_preset = true;
                        format!(
                            "A preset named {} already exists. Choose a new name or replace it.",
                            recipe.name
                        )
                    }
                    Err(error) => error.to_string(),
                }
            }
        });
    }

    fn members(&mut self, ui: &mut egui::Ui, recipe: &mut Blueprint, scene: &Scene, grid: Grid) {
        ui.horizontal_wrapped(|ui| {
            for stored in &recipe.entities {
                let e = &stored.entity;
                ui.label(format!(
                    "{} #{}{}",
                    e.category,
                    e.id,
                    if e.active { "" } else { " (inactive)" }
                ));
            }
        });
        ui.collapsing("Include objects and inactive pickups", |ui| {
            let mut selected = recipe
                .entities
                .iter()
                .map(|e| e.entity.id)
                .collect::<Vec<_>>();
            let mut changed = false;
            for e in scene.entities() {
                let mut include = selected.contains(&e.id);
                if ui
                    .checkbox(
                        &mut include,
                        format!(
                            "{} #{} · {}{}",
                            e.category,
                            e.id,
                            e.position,
                            if e.active { "" } else { " · inactive" }
                        ),
                    )
                    .changed()
                {
                    if include {
                        selected.push(e.id);
                    } else if selected.len() > 1 {
                        selected.retain(|id| *id != e.id);
                    }
                    changed = true;
                }
            }
            if changed {
                if let Ok(updated) = Blueprint::capture(scene, &selected, grid) {
                    *recipe = updated;
                    self.victim = None;
                    self.item = None;
                }
            }
        });
    }
}

impl BehaviorPanel {
    fn rules(&mut self, ui: &mut egui::Ui, recipe: &mut Blueprint, scene: &Scene) {
        ui.separator();
        ui.strong("Linked rules");
        let mut dock = false;
        for r in &recipe.candidates {
            let links = Links::inspect(r);
            let mut selected = recipe.selected.contains(&r.id);
            let tile_only = !recipe.entities.iter().any(|e| links.mentions(e.entity.id));
            let kind = if tile_only {
                "Same tile only"
            } else if links
                .writes
                .iter()
                .any(|id| recipe.entities.iter().any(|e| e.entity.id == *id))
            {
                "Changes selection"
            } else {
                "Reads selection"
            };
            let extendable = !self.dest.moving
                && recipe.source == scene.name
                && r.actions.iter().any(|a| {
                    matches!(a,
                        RuleAction::SetEntityActive { target: RuleTarget::Entity(id), .. }
                            if recipe.entities.iter().any(|e| e.entity.id == *id)
                    )
                });
            ui.horizontal_wrapped(|ui| {
                if ui.checkbox(&mut selected, format!("{} · {kind}", r.id))
                    .on_hover_text(format!("{:?}", r.trigger))
                    .changed() {
                    if selected {
                        recipe.selected.insert(r.id.clone());
                        recipe.extend.remove(&r.id);
                    } else {
                        recipe.selected.remove(&r.id);
                    }
                }
                if let Some((x, y)) = links.tile {
                    ui.small(format!("Tile ({x}, {y})"));
                }
                if extendable && !selected {
                    let mut extend = recipe.extend.contains(&r.id);
                    if ui.checkbox(&mut extend, "Also target copy")
                        .on_hover_text("Add the activation to the original rule. All its other actions stay the same.")
                        .changed() {
                        if extend {
                            recipe.extend.insert(r.id.clone());
                        } else {
                            recipe.extend.remove(&r.id);
                        }
                    }
                }
            });
            if selected {
                for (to, anchor) in &links.exits {
                    ui.small(format!("Returns to {to} / {anchor}"));
                    dock |= to == &recipe.source && recipe.source != scene.name;
                }
                for d in &links.dialogs {
                    ui.small(format!("Dialogue · {d}"));
                }
                for warning in &links.warnings {
                    ui.colored_label(ui.visuals().warn_fg_color, warning);
                }
            }
        }
        if dock {
            egui::ComboBox::from_id_salt("return-to")
                .selected_text(self.dest.dock.as_deref().unwrap_or("Choose a return dock"))
                .show_ui(ui, |ui| {
                    for a in &scene.anchors {
                        ui.selectable_value(&mut self.dest.dock, Some(a.id.clone()), &a.id);
                    }
                });
        }
        for original in recipe.external_targets() {
            if scene.name == recipe.source && scene.entity(original).is_some() {
                ui.small(format!("Shares entity #{original} with the original."));
                continue;
            }
            ui.horizontal(|ui| {
                ui.label(format!("Replace #{original}"));
                egui::ComboBox::from_id_salt(("external", original))
                    .selected_text(
                        self.dest
                            .bindings
                            .get(&original)
                            .map_or("Choose object".into(), |id| format!("#{id}")),
                    )
                    .show_ui(ui, |ui| {
                        for e in scene.entities() {
                            if ui
                                .selectable_label(
                                    self.dest.bindings.get(&original) == Some(&e.id),
                                    format!("{} #{}", e.category, e.id),
                                )
                                .clicked()
                            {
                                self.dest.bindings.insert(original, e.id);
                            }
                        }
                    });
            });
        }
    }

    fn settings(&mut self, ui: &mut egui::Ui, recipe: &mut Blueprint, scene: &Scene) {
        let mut flags = std::collections::BTreeSet::new();
        for r in recipe
            .candidates
            .iter_mut()
            .filter(|r| recipe.selected.contains(&r.id))
        {
            let links = Links::inspect(r);
            flags.extend(links.flag_writes);
            flags.extend(links.flags);
            for (i, action) in r.actions.iter_mut().enumerate() {
                ui.push_id((&r.id, i), |ui| match action {
                    RuleAction::DamageEntity { amount, .. }
                    | RuleAction::HealEntity { amount, .. } => {
                        ui.horizontal(|ui| {
                            ui.label(format!("{} · amount", r.id));
                            match amount {
                                RuleIntSource::Literal(n) => {
                                    ui.add(egui::DragValue::new(n));
                                }
                                RuleIntSource::Expression { expr } => {
                                    ui.monospace(expr.as_str());
                                    if ui.small_button("Set fixed amount").clicked() {
                                        *amount = RuleIntSource::Literal(1);
                                    }
                                }
                            }
                        });
                    }
                    RuleAction::SetFlag {
                        flag,
                        value: RuleFlagValueSource::Literal(FlagValue::Int(n)),
                    } => {
                        ui.horizontal(|ui| {
                            ui.label(format!("{} · {flag}", r.id));
                            ui.add(egui::DragValue::new(n));
                        });
                    }
                    RuleAction::AddInventoryItem { item_id, count, .. }
                    | RuleAction::RemoveInventoryItem { item_id, count, .. } => {
                        ui.horizontal(|ui| {
                            ui.label(&r.id);
                            ui.text_edit_singleline(item_id);
                            ui.add(egui::DragValue::new(count).range(1..=u32::MAX));
                        });
                    }
                    _ => {}
                });
            }
        }
        if !flags.is_empty() {
            ui.small(format!(
                "Shared flags · {}",
                flags.into_iter().collect::<Vec<_>>().join(", ")
            ));
        }
        self.gate_settings(ui, recipe, scene);
        self.loot_settings(ui, recipe);
    }

    fn gate_settings(&mut self, ui: &mut egui::Ui, recipe: &Blueprint, scene: &Scene) {
        let counters = recipe.counters();
        let previous = std::mem::take(&mut self.dest.thresholds);
        if counters.is_empty() {
            return;
        }
        for r in &scene.rules.rules {
            for (index, c) in r.conditions.iter().enumerate() {
                let (name, current) = match c {
                    RuleCondition::FlagEquals {
                        flag,
                        value: FlagValue::Int(n),
                    }
                    | RuleCondition::FlagGreaterThan { flag, value: n }
                        if counters.contains(flag.as_str()) =>
                    {
                        (flag, *n)
                    }
                    _ => continue,
                };
                ui.horizontal(|ui| {
                    ui.label(format!("{} · shared {name} threshold", r.id));
                    let key = (r.id.clone(), index);
                    let mut value = previous.get(&key).copied().unwrap_or(current);
                    ui.add(egui::DragValue::new(&mut value));
                    if value != current {
                        self.dest.thresholds.insert(key, value);
                    }
                });
            }
        }
    }

    fn loot_settings(&mut self, ui: &mut egui::Ui, recipe: &mut Blueprint) {
        let mut victims = Vec::new();
        let mut items = Vec::new();
        for stored in &mut recipe.entities {
            let e = &stored.entity;
            if let Some(pickup) = &mut stored.components.pickup {
                items.push(e.id);
                ui.horizontal(|ui| {
                    ui.label(format!("Pickup #{}", e.id));
                    ui.add(egui::TextEdit::singleline(&mut pickup.item_id).desired_width(110.));
                    ui.add(egui::DragValue::new(&mut pickup.count).range(1..=u32::MAX));
                });
            } else if stored.components.combat.is_some() {
                victims.push(e.id);
            }
        }
        if !items.is_empty() && !victims.is_empty() {
            let victim = self.victim.get_or_insert(victims[0]);
            let item = self.item.get_or_insert(items[0]);
            ui.horizontal(|ui| {
                for (label, list, active) in [
                    ("Victim", victims, &mut *victim),
                    ("Pickup", items, &mut *item),
                ] {
                    egui::ComboBox::from_id_salt(label)
                        .selected_text(format!("{label} #{active}"))
                        .show_ui(ui, |ui| {
                            for id in list {
                                ui.selectable_value(active, id, format!("#{id}"));
                            }
                        });
                }
                if ui.button("Drop item here").clicked() {
                    self.warning = recipe.drop_here(*victim, *item).err().unwrap_or_default();
                }
            });
            if let Some((victim, pickup)) = recipe.drop {
                ui.small(format!("Pickup #{pickup} starts inactive. When #{victim} dies it appears once on the victim’s center tile."));
            }
        }
    }
}
