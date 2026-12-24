//! Independent, ordinary scene edits prepared without touching editor state.
use super::rule_links::Links;
use glam::{IVec2, UVec2};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use toki_core::{
    entity::{EntityId, StoredEntity},
    rules::*,
    Scene,
};

#[cfg(test)]
#[path = "behavior_tests.rs"]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grid {
    pub size: UVec2,
    pub tile: UVec2,
}
impl From<&toki_core::assets::tilemap::TileMap> for Grid {
    fn from(map: &toki_core::assets::tilemap::TileMap) -> Self {
        Self {
            size: map.size,
            tile: map.tile_size,
        }
    }
}
impl Grid {
    pub(super) fn validate(self) -> Result<(), String> {
        if self.size.min_element() == 0
            || self.tile.min_element() == 0
            || u64::from(self.size.max_element()) * u64::from(self.tile.max_element())
                > i32::MAX as u64 / 2
        {
            return Err("Choose a map with a valid tile grid".into());
        }
        Ok(())
    }
    fn check(self, tile: IVec2) -> Result<(), String> {
        if tile.min_element() < 0 || tile.cmpge(self.size.as_ivec2()).any() {
            return Err(format!("Tile {tile} is outside the map"));
        }
        Ok(())
    }
    pub(super) fn center(self, stored: &StoredEntity) -> IVec2 {
        let e = &stored.entity;
        (e.position.as_i64vec2() + e.size.as_i64vec2() / 2)
            .div_euclid(self.tile.as_i64vec2())
            .as_ivec2()
    }

    /// Keep a sprite's center at the same fraction of its tile when the
    /// destination grid changes. A tile trigger tracks the center, not the corner.
    fn project(
        self,
        stored: &StoredEntity,
        source: Grid,
        tile: IVec2,
        drag: Option<IVec2>,
    ) -> Result<IVec2, String> {
        let entity = &stored.entity;
        let size = entity.size.as_i64vec2();
        let pos = entity.position.as_i64vec2();
        let step = self.tile.as_i64vec2();
        let next = if let Some(delta) = drag {
            pos + delta.as_i64vec2()
        } else {
            let from = source.tile.as_i64vec2();
            let offset = (pos + size / 2).rem_euclid(from);
            tile.as_i64vec2() * step + offset * step / from - size / 2
        };
        if next.min_element() < 0 || (next + size).cmpgt(self.size.as_i64vec2() * step).any() {
            return Err(format!("Entity #{} would extend beyond the map", entity.id));
        }
        Ok(next.as_ivec2())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Blueprint {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lamps: Vec<toki_core::lighting::Light>,
    pub name: String,
    pub source: String,
    pub grid: Grid,
    pub entities: Vec<StoredEntity>,
    pub candidates: Vec<Rule>,
    pub selected: BTreeSet<String>,
    pub extend: BTreeSet<String>,
    pub drop: Option<(EntityId, EntityId)>,
}

#[derive(Debug, Clone, Default)]
pub struct Placement {
    pub tile: IVec2,
    pub moving: bool,
    pub dock: Option<String>,
    pub bindings: BTreeMap<EntityId, EntityId>,
    pub thresholds: BTreeMap<(String, usize), i32>,
    pub pixel_delta: Option<IVec2>,
}

impl Placement {
    pub fn at(tile: IVec2) -> Self {
        Self {
            tile,
            ..Self::default()
        }
    }
}

pub struct Proposal {
    // Capture the same editable state the command will replace. Comparing
    // serialized values only on confirmation keeps JSON off the preview loop.
    source: Scene,
    pub after: Scene,
    pub ids: BTreeMap<EntityId, EntityId>,
    pub changes: Vec<String>,
    external_exits: BTreeSet<(String, String)>,
}

impl Blueprint {
    pub fn capture(scene: &Scene, selection: &[EntityId], grid: Grid) -> Result<Self, String> {
        grid.validate()?;
        let entities = selection
            .iter()
            .map(|&id| {
                scene
                    .stored_entity(id)
                    .ok_or_else(|| format!("Missing entity #{id}"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let first = entities.first().ok_or("Select an object first")?;
        let name = first.entity.category.clone();
        let mut candidates = Vec::new();
        let mut selected = BTreeSet::new();
        for r in &scene.rules.rules {
            let links = Links::inspect(r);
            let attached = selection.iter().any(|&id| links.mentions(id));
            let same = links.tile.is_some_and(|(x, y)| {
                entities
                    .iter()
                    .any(|s| grid.center(s) == IVec2::new(x as i32, y as i32))
            });
            if !attached && !same {
                continue;
            }
            if attached
                && (links.tile.is_none() || same)
                && links
                    .reads
                    .union(&links.writes)
                    .all(|id| selection.contains(id))
            {
                selected.insert(r.id.clone());
            }
            candidates.push(r.clone());
        }
        Ok(Self {
            name,
            lamps: scene
                .lighting
                .iter()
                .flat_map(|data| data.lights.iter())
                .filter(|l| l.attachment.is_some_and(|id| selection.contains(&id)))
                .cloned()
                .collect(),
            source: scene.name.clone(),
            grid,
            entities,
            candidates,
            selected,
            extend: Default::default(),
            drop: None,
        })
    }

    pub fn origin(&self) -> IVec2 {
        self.entities
            .first()
            .filter(|_| self.grid.validate().is_ok())
            .map_or(IVec2::ZERO, |e| self.grid.center(e))
    }

    pub fn drop_here(&mut self, victim: EntityId, loot: EntityId) -> Result<(), String> {
        if victim == loot || !self.entities.iter().any(|e| e.entity.id == victim) {
            return Err("Choose the victim and a separate pickup".into());
        }
        let pickup = self
            .entities
            .iter_mut()
            .find(|e| e.entity.id == loot && e.components.pickup.is_some())
            .ok_or("Include an item with pickup settings")?;
        pickup.entity.active = false;
        self.drop = Some((victim, loot));
        let trigger = RuleTrigger::OnDeath {
            entity: Some(RuleTarget::Entity(victim)),
        };
        if let Some(reward) = self
            .candidates
            .iter()
            .find(|r| r.trigger == trigger && Links::inspect(r).writes.contains(&loot))
        {
            self.selected.insert(reward.id.clone());
        }
        Ok(())
    }

    /// Only expose gate settings controlled by the rules being placed.
    pub fn counters(&self) -> BTreeSet<&str> {
        self.candidates
            .iter()
            .filter(|r| self.selected.contains(&r.id))
            .flat_map(|r| &r.actions)
            .filter_map(|action| match action {
                RuleAction::IncrementFlag { flag, .. } => Some(flag.as_str()),
                _ => None,
            })
            .collect()
    }

    pub fn external_targets(&self) -> BTreeSet<EntityId> {
        let mut required = BTreeSet::new();
        for r in self
            .candidates
            .iter()
            .filter(|r| self.selected.contains(&r.id))
        {
            let links = Links::inspect(r);
            required.extend(links.reads.union(&links.writes).copied());
        }
        for e in &self.entities {
            required.remove(&e.entity.id);
        }
        required
    }

    pub fn preview(
        &self,
        before: &Scene,
        grid: Grid,
        dest: &Placement,
    ) -> Result<Proposal, String> {
        self.grid.validate()?;
        grid.validate()?;
        grid.check(dest.tile)?;
        if self.entities.is_empty() {
            return Err("Nothing to place".into());
        }
        let other = self.source != before.name;
        if other && (dest.moving || !self.extend.is_empty()) {
            return Err("Moving and extending links require the original room".into());
        }
        let mut after = before.clone();
        let mut ids = BTreeMap::new();
        let mut changes = Vec::new();
        let mut highest = before
            .entities()
            .iter()
            .map(|e| e.id)
            .max()
            .unwrap_or_default();
        let delta = dest.tile.as_i64vec2() - self.origin().as_i64vec2();
        for entity in &self.entities {
            let old = entity.entity.id;
            let mut stored = if dest.moving {
                before
                    .stored_entity(old)
                    .ok_or_else(|| format!("Cannot move missing entity #{old}"))?
            } else {
                entity.clone()
            };
            let new = if dest.moving {
                old
            } else {
                highest = highest.checked_add(1).ok_or("No entity IDs left")?;
                highest
            };
            if ids.insert(old, new).is_some() {
                return Err(format!("Duplicate entity #{old}"));
            }
            let tile = self.grid.center(&stored).as_i64vec2() + delta;
            if tile.min_element() < 0 || tile.cmpge(grid.size.as_i64vec2()).any() {
                return Err(format!("Entity #{old} would be outside the map"));
            }
            let next = grid.project(&stored, self.grid, tile.as_ivec2(), dest.pixel_delta)?;
            changes.push(format!(
                "{} #{old} to #{new} at {next}",
                stored.entity.category
            ));
            if let Some(pickup) = &stored.components.pickup {
                if pickup.item_id.trim().is_empty() || pickup.count == 0 {
                    return Err("Give the pickup a name and a positive count".into());
                }
            }
            if dest.moving {
                after.entity_mut(old).unwrap().position = next;
            } else {
                stored.entity.id = new;
                stored.entity.position = next;
                after.add_stored_entity(stored);
            }
        }
        if !dest.moving {
            self.copy_lamps(&mut after, &ids)?;
        }
        let mut bindings = ids.clone();
        for id in self.external_targets() {
            let mapped = dest
                .bindings
                .get(&id)
                .copied()
                .or_else(|| (!other).then_some(id))
                .filter(|&id| before.entity(id).is_some())
                .ok_or_else(|| format!("Choose a target for external entity #{id}"))?;
            bindings.insert(id, mapped);
        }
        let mut patch = Proposal {
            source: before.clone(),
            after,
            ids,
            changes,
            external_exits: BTreeSet::new(),
        };
        self.place_rules(&mut patch, grid, dest, &bindings)?;
        Ok(patch)
    }
}

impl Blueprint {
    /// The same substitutions are used for independent copies and live instances.
    pub(super) fn bind_rule(
        &self,
        original: &Rule,
        room: &Scene,
        grid: Grid,
        dest: &Placement,
        bindings: &BTreeMap<EntityId, EntityId>,
    ) -> Result<Rule, String> {
        let mut r = original.clone();
        Links::remap(&mut r, bindings).map_err(|error| format!("{} · {error}", r.id))?;
        if let RuleTrigger::OnTileEnter { x, y } | RuleTrigger::OnTileExit { x, y } = &mut r.trigger
        {
            let tile = UVec2::new(*x, *y).as_i64vec2() + dest.tile.as_i64vec2()
                - self.origin().as_i64vec2();
            if tile.min_element() < 0 || tile.cmpge(grid.size.as_i64vec2()).any() {
                return Err(format!("Tile trigger in {} would be outside the map", r.id));
            }
            *x = tile.x as u32;
            *y = tile.y as u32;
        }
        for action in &mut r.actions {
            if let RuleAction::SwitchScene {
                scene_name,
                spawn_point_id,
                ..
            } = action
            {
                if scene_name.as_str() == self.source
                    && (self.source != room.name || dest.dock.is_some())
                {
                    *scene_name = room.name.clone().into();
                    *spawn_point_id = dest
                        .dock
                        .clone()
                        .ok_or("Choose a return dock in the destination room")?;
                }
                if scene_name.trim().is_empty() || spawn_point_id.trim().is_empty() {
                    return Err(format!("{} needs a destination room and anchor", r.id));
                }
                if scene_name.as_str() == room.name && room.get_anchor(spawn_point_id).is_none() {
                    return Err(format!("Missing destination anchor {spawn_point_id}"));
                }
            }
        }
        Ok(r)
    }

    fn copy_lamps(
        &self,
        scene: &mut Scene,
        ids: &BTreeMap<EntityId, EntityId>,
    ) -> Result<(), String> {
        if self.lamps.is_empty() {
            return Ok(());
        }
        let data = scene.lighting.get_or_insert_default();
        for original in &self.lamps {
            let owner = original
                .attachment
                .and_then(|id| ids.get(&id))
                .ok_or_else(|| format!("Missing owner of {}", original.id))?;
            let mut l = original.clone();
            l.attachment = Some(*owner);
            let mut n = 1;
            while data.lights.iter().any(|existing| existing.id == l.id) {
                l.id = format!("{}_{}", original.id, n);
                n += 1;
            }
            data.lights.push(l);
        }
        data.validate().map_err(|error| error.to_string())
    }

    fn place_rules(
        &self,
        patch: &mut Proposal,
        grid: Grid,
        dest: &Placement,
        bindings: &BTreeMap<EntityId, EntityId>,
    ) -> Result<(), String> {
        let mut drop_added = false;
        for original in &self.candidates {
            if self.extend.contains(&original.id) {
                let mut extra = Vec::new();
                let rule = patch
                    .after
                    .rules
                    .rules
                    .iter_mut()
                    .find(|r| r.id == original.id)
                    .ok_or("Incoming rule no longer exists")?;
                for action in &rule.actions {
                    if let RuleAction::SetEntityActive {
                        target: RuleTarget::Entity(id),
                        active,
                    } = action
                    {
                        if let Some(&next) = patch.ids.get(id) {
                            extra.push(RuleAction::SetEntityActive {
                                target: RuleTarget::Entity(next),
                                active: *active,
                            });
                        }
                    }
                }
                if extra.is_empty() || dest.moving {
                    return Err("Choose an incoming activation to extend".into());
                }
                patch
                    .changes
                    .push(format!("Also target this copy in {}", rule.id));
                rule.actions.extend(extra);
                continue;
            }
            if !self.selected.contains(&original.id) {
                continue;
            }
            let mut r = self.bind_rule(original, &patch.after, grid, dest, bindings)?;
            patch.external_exits.extend(
                Links::inspect(&r)
                    .exits
                    .into_iter()
                    .filter(|(room, _)| room != &patch.after.name),
            );
            if let Some((victim, pickup)) = self.drop {
                let victim = patch.ids.get(&victim).ok_or("Missing victim")?;
                let loot = *patch.ids.get(&pickup).ok_or("Missing pickup")?;
                if matches!(r.trigger,RuleTrigger::OnDeath{entity:Some(RuleTarget::Entity(id))} if id==*victim)
                    && Links::inspect(&r).writes.contains(&loot)
                {
                    if drop_added {
                        return Err("Two death rules target this pickup. Keep one reward.".into());
                    }
                    set_drop(&mut r, loot, grid.tile);
                    drop_added = true;
                }
            }
            if dest.moving {
                let existing = patch
                    .after
                    .rules
                    .rules
                    .iter_mut()
                    .find(|prev| prev.id == r.id)
                    .ok_or("Rule no longer exists")?;
                if existing != original {
                    return Err(format!(
                        "{} changed during the move. Select it again.",
                        r.id
                    ));
                }
                patch.changes.push(format!("{} to {:?}", r.id, r.trigger));
                *existing = r;
            } else {
                patch.add_rule(r);
            }
        }
        if let Some((victim, loot)) = self.drop.filter(|_| !drop_added) {
            let mut rule = Rule {
                id: "drop_item".into(),
                enabled: true,
                priority: 0,
                log_enabled: false,
                once: true,
                trigger: RuleTrigger::OnDeath {
                    entity: Some(RuleTarget::Entity(
                        *patch.ids.get(&victim).ok_or("Missing victim")?,
                    )),
                },
                conditions: Vec::new(),
                actions: Vec::new(),
            };
            set_drop(
                &mut rule,
                *patch.ids.get(&loot).ok_or("Missing pickup")?,
                grid.tile,
            );
            patch.add_rule(rule);
        }
        let counters = self.counters();
        for ((id, index), threshold) in &dest.thresholds {
            let check = patch
                .after
                .rules
                .rules
                .iter_mut()
                .find(|r| &r.id == id)
                .and_then(|r| r.conditions.get_mut(*index));
            let (flag, value) = match check {
                Some(RuleCondition::FlagEquals {
                    flag,
                    value: toki_core::FlagValue::Int(value),
                })
                | Some(RuleCondition::FlagGreaterThan { flag, value }) => (flag, value),
                _ => return Err(format!("Threshold in {id} changed")),
            };
            if counters.contains(flag.as_str()) && *threshold != *value {
                patch.changes.push(format!(
                    "{id} · shared {flag} threshold {value} to {threshold}"
                ));
                *value = *threshold;
            }
        }
        Ok(())
    }
}

impl Proposal {
    pub fn check_exits(&self, scenes: &[Scene]) -> Result<(), String> {
        for (destination, anchor) in &self.external_exits {
            let scene = scenes
                .iter()
                .find(|room| room.name == *destination)
                .ok_or_else(|| format!("Missing destination room {destination}"))?;
            if scene.get_anchor(anchor).is_none() {
                return Err(format!(
                    "Missing destination anchor {anchor} in {destination}"
                ));
            }
        }
        Ok(())
    }

    fn add_rule(&mut self, mut rule: Rule) {
        let base = rule.id.clone();
        let mut suffix = 1;
        loop {
            let id = format!("{base}_copy_{suffix}");
            if !self.after.rules.rules.iter().any(|r| r.id == id) {
                rule.id = id;
                break;
            }
            suffix += 1;
        }
        self.changes
            .push(format!("{base} to {} · {:?}", rule.id, rule.trigger));
        self.after.rules.rules.push(rule);
    }
}

fn set_drop(rule: &mut Rule, id: EntityId, step: UVec2) {
    let target = RuleTarget::Entity(id);
    rule.actions.retain(|action| {
        !matches!(action,
            RuleAction::TeleportEntity { target: t, .. }
            | RuleAction::SetEntityActive { target: t, .. } if *t == target
        )
    });
    rule.actions.push(RuleAction::TeleportEntity {
        target,
        tile_x: RuleIntSource::Expression {
            expr: format!("self.center_x / {}", step.x),
        },
        tile_y: RuleIntSource::Expression {
            expr: format!("self.center_y / {}", step.y),
        },
    });
    rule.actions.push(RuleAction::SetEntityActive {
        target,
        active: true,
    });
    rule.once = true;
}

pub fn commit(editor: &mut crate::ui::EditorUI, patch: Proposal) -> Result<(), String> {
    use crate::{
        rule_graph::RuleGraph,
        ui::{editor_context, editor_ui, undo_redo::EditorCommand},
    };
    patch.check_exits(&editor.scenes)?;
    let name = &patch.after.name;
    let before = editor.get_scene(name).ok_or("Scene was removed")?;
    let content = |scene: &Scene| serde_json::to_value(scene).map_err(|error| error.to_string());
    if content(before)? != content(&patch.source)? {
        return Err(
            "The scene changed after preview. Review the new placement before confirming.".into(),
        );
    }
    let old_graph = editor_ui::rule_graph_for_scene(editor, name).cloned();
    let mut next = old_graph
        .clone()
        .unwrap_or_else(|| RuleGraph::from_rule_set(&before.rules));
    let old_layout = editor_context::graph_state(editor)
        .layouts_by_scene
        .get(name)
        .cloned();
    for node in &mut next.nodes {
        if let Some(pos) =
            editor_ui::graph_layout_position(editor, name, &format!("node:{}", node.id))
        {
            node.position = pos;
        }
    }
    next.apply_rule_edits(&before.rules, &patch.after.rules)?;
    let (zoom, pan) = editor_ui::graph_view_for_scene(editor, name);
    let next_layout = editor_ui::build_scene_graph_layout_snapshot(
        editor,
        name,
        &next,
        zoom,
        pan,
        old_layout.clone(),
    );
    let command = EditorCommand::edit_scene_content(
        before,
        &patch.after,
        old_graph,
        next,
        old_layout,
        next_layout,
    );
    if !super::commands::execute(editor, command) {
        return Err("Scene changed before placement".into());
    }
    for &id in patch.ids.values() {
        editor.add_entity_to_selection(id);
    }
    Ok(())
}

impl Blueprint {
    pub fn save(&self, project: &std::path::Path) -> anyhow::Result<()> {
        self.store(project, false)
    }

    pub fn replace(&self, project: &std::path::Path) -> anyhow::Result<()> {
        self.store(project, true)
    }

    fn store(&self, project: &std::path::Path, replace: bool) -> anyhow::Result<()> {
        let name = self.name.trim();
        anyhow::ensure!(
            !name.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_')),
            "Use letters, numbers, spaces, - or _ in the preset name."
        );
        crate::project::files::require_ready(project)?;
        let dir =
            crate::project::files::checked_path(project, std::path::Path::new(".toki/toolbox"))?;
        std::fs::create_dir_all(&dir)?;
        let target = dir.join(format!("{name}.json"));
        crate::project::files::checked_path(project, target.strip_prefix(project)?)?;
        let mut pending = tempfile::NamedTempFile::new_in(&dir)?;
        serde_json::to_writer_pretty(&mut pending, self)?;
        if replace {
            pending.persist(target)?;
        } else {
            pending
                .persist_noclobber(target)
                .map_err(|error| error.error)?;
        }
        Ok(())
    }
    pub fn saved(project: &std::path::Path) -> Vec<std::path::PathBuf> {
        let mut files = std::fs::read_dir(project.join(".toki/toolbox"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|ext| ext == "json"))
            .collect::<Vec<_>>();
        files.sort();
        files
    }
    pub fn open(path: &std::path::Path) -> anyhow::Result<Self> {
        let file = std::fs::File::open(path)?;
        anyhow::ensure!(
            file.metadata()?.len() < 16 * 1024 * 1024,
            "Preset exceeds 16 MiB"
        );
        let value: Self = serde_json::from_reader(std::io::BufReader::new(file))?;
        value.validate_preset()
    }

    pub(crate) fn decode(text: &str) -> anyhow::Result<Self> {
        anyhow::ensure!(text.len() < 16 * 1024 * 1024, "Preset exceeds 16 MiB");
        serde_json::from_str::<Self>(text)?.validate_preset()
    }

    fn validate_preset(self) -> anyhow::Result<Self> {
        self.grid.validate().map_err(anyhow::Error::msg)?;
        anyhow::ensure!(!self.entities.is_empty(), "Preset is empty");
        Ok(self)
    }
}
