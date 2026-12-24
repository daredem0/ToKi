use super::editor_ui::EditorUI;
use super::rule_graph::RuleGraph;
use crate::project::{scene_deletion::SceneDeletion, Project, SceneGraphLayout};
use glam::IVec2;
use std::collections::VecDeque;
use toki_core::entity::{Entity, EntityId, StoredEntity};
use toki_core::menu::MenuSettings;
use toki_core::project_runtime::Controls;
use toki_core::rules::RuleSet;
use toki_core::Scene;

const DEFAULT_EDITOR_HISTORY_SIZE: usize = 256;

#[derive(Debug, Clone)]
pub struct History<T> {
    undo_stack: VecDeque<T>,
    redo_stack: VecDeque<T>,
    max_size: Option<usize>,
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self {
            undo_stack: VecDeque::new(),
            redo_stack: VecDeque::new(),
            max_size: Some(DEFAULT_EDITOR_HISTORY_SIZE),
        }
    }
}

impl<T> History<T> {
    pub fn with_max_size(max_size: usize) -> Self {
        Self {
            undo_stack: VecDeque::new(),
            redo_stack: VecDeque::new(),
            max_size: Some(max_size),
        }
    }

    pub fn push(&mut self, entry: T) {
        self.undo_stack.push_back(entry);
        self.redo_stack.clear();
        if let Some(max_size) = self.max_size {
            while self.undo_stack.len() > max_size {
                self.undo_stack.pop_front();
            }
        }
    }

    pub fn undo_entry(&mut self) -> Option<T>
    where
        T: Clone,
    {
        let entry = self.undo_stack.pop_back()?;
        self.redo_stack.push_back(entry.clone());
        Some(entry)
    }

    pub fn redo_entry(&mut self) -> Option<T>
    where
        T: Clone,
    {
        let entry = self.redo_stack.pop_back()?;
        self.undo_stack.push_back(entry.clone());
        Some(entry)
    }

    pub(crate) fn revert_failed_undo(&mut self) {
        if let Some(entry) = self.redo_stack.pop_back() {
            self.undo_stack.push_back(entry);
        }
    }

    pub(crate) fn revert_failed_redo(&mut self) {
        if let Some(entry) = self.undo_stack.pop_back() {
            self.redo_stack.push_back(entry);
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }

    #[cfg(test)]
    pub(crate) fn undo_len(&self) -> usize {
        self.undo_stack.len()
    }

    #[cfg(test)]
    pub(crate) fn redo_len(&self) -> usize {
        self.redo_stack.len()
    }
}

#[path = "undo_redo_links.rs"]
mod links;

#[derive(Debug, Clone, Default)]
pub struct UndoRedoHistory {
    history: History<EditorCommand>,
}

impl UndoRedoHistory {
    pub fn execute(
        &mut self,
        mut command: EditorCommand,
        ui_state: &mut EditorUI,
        project: Option<&mut Project>,
    ) -> bool {
        if let EditorCommand::RemoveEntity(remove) = &mut command {
            remove.capture_lamps(ui_state);
        }
        let command = match command.with_links(ui_state) {
            Ok(command) => command,
            Err(error) => {
                ui_state.project.error = Some(format!("{error:#}"));
                return false;
            }
        };
        if command.apply(ui_state, project) {
            command.mark_post_apply(ui_state);
            self.history.push(command);
            true
        } else {
            false
        }
    }

    pub fn undo(&mut self, ui_state: &mut EditorUI, project: Option<&mut Project>) -> bool {
        let Some(command) = self.history.undo_entry() else {
            return false;
        };

        if command.undo(ui_state, project) {
            command.mark_post_apply(ui_state);
            true
        } else {
            self.history.revert_failed_undo();
            false
        }
    }

    pub fn redo(&mut self, ui_state: &mut EditorUI, project: Option<&mut Project>) -> bool {
        let Some(command) = self.history.redo_entry() else {
            return false;
        };

        if command.apply(ui_state, project) {
            command.mark_post_apply(ui_state);
            true
        } else {
            self.history.revert_failed_redo();
            false
        }
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    pub fn clear(&mut self) {
        self.history.clear();
    }

    #[cfg(test)]
    pub(crate) fn undo_len(&self) -> usize {
        self.history.undo_len()
    }

    #[cfg(test)]
    pub(crate) fn redo_len(&self) -> usize {
        self.history.redo_len()
    }
}

#[derive(Debug, Clone)]
pub enum EditorCommand {
    Behaviors(Box<crate::editor_services::behaviors::Command>),
    Flags(Box<crate::editor_services::flags::FlagCommand>),
    AddEntity(Box<AddEntityCommand>),
    AddStoredEntity(Box<AddStoredEntityCommand>),
    RemoveEntity(Box<RemoveEntityCommand>),
    MoveEntities(Box<MoveEntitiesCommand>),
    UpdateEntities(Box<UpdateEntitiesCommand>),
    UpdateScene(Box<UpdateSceneCommand>),
    DeleteScene(Box<DeleteSceneCommand>),
    UpdateSceneRulesGraph(Box<UpdateSceneRulesGraphCommand>),
    UpdateMenuSettings(Box<UpdateMenuSettingsCommand>),
    PlayerControls { before: Controls, after: Controls },
}

impl EditorCommand {
    pub fn add_entity(scene_name: impl Into<String>, entity: Entity) -> Self {
        Self::AddEntity(Box::new(AddEntityCommand {
            scene_name: scene_name.into(),
            entity,
        }))
    }

    pub fn add_stored_entity(scene_name: impl Into<String>, entity: StoredEntity) -> Self {
        Self::AddStoredEntity(Box::new(AddStoredEntityCommand {
            scene_name: scene_name.into(),
            entity,
        }))
    }

    pub fn remove_entities(
        scene_name: impl Into<String>,
        removed_entities: Vec<IndexedEntity>,
    ) -> Self {
        Self::RemoveEntity(Box::new(RemoveEntityCommand {
            lamps: Vec::new(),
            scene_name: scene_name.into(),
            removed_entities,
        }))
    }

    pub fn move_entities(
        scene_name: impl Into<String>,
        before_positions: Vec<EntityPosition>,
        after_positions: Vec<EntityPosition>,
    ) -> Self {
        Self::MoveEntities(Box::new(MoveEntitiesCommand {
            scene_name: scene_name.into(),
            before_positions,
            after_positions,
        }))
    }

    pub fn update_entities(
        scene_name: impl Into<String>,
        before_entities: Vec<StoredEntity>,
        after_entities: Vec<StoredEntity>,
    ) -> Self {
        Self::UpdateEntities(Box::new(UpdateEntitiesCommand {
            scene_name: scene_name.into(),
            before_entities,
            after_entities,
        }))
    }

    pub fn update_scene(scene_name: impl Into<String>, before: Scene, after: Scene) -> Self {
        Self::UpdateScene(Box::new(UpdateSceneCommand {
            scene_name: scene_name.into(),
            before,
            after,
        }))
    }

    pub fn delete_scene(data: DeleteSceneCommandData) -> Self {
        Self::DeleteScene(Box::new(DeleteSceneCommand::new(data)))
    }

    pub fn update_scene_rules_graph(
        scene_name: impl Into<String>,
        before_rule_set: RuleSet,
        after_rule_set: RuleSet,
        before_graph: Option<RuleGraph>,
        after_graph: Option<RuleGraph>,
        before_layout: Option<SceneGraphLayout>,
        after_layout: Option<SceneGraphLayout>,
    ) -> Self {
        Self::UpdateSceneRulesGraph(Box::new(UpdateSceneRulesGraphCommand {
            lighting: None,
            entities: None,
            scene_name: scene_name.into(),
            before_rule_set,
            after_rule_set,
            before_graph,
            after_graph,
            before_layout,
            after_layout,
        }))
    }

    pub fn update_menu_settings(before: MenuSettings, after: MenuSettings) -> Self {
        Self::UpdateMenuSettings(Box::new(UpdateMenuSettingsCommand { before, after }))
    }

    pub fn apply(&self, ui_state: &mut EditorUI, project: Option<&mut Project>) -> bool {
        match self {
            Self::Behaviors(command) => command.apply(ui_state, true),
            Self::Flags(command) => command.apply(ui_state, project, true),
            Self::AddEntity(command) => command.apply(ui_state),
            Self::AddStoredEntity(command) => command.apply(ui_state),
            Self::RemoveEntity(command) => command.apply(ui_state),
            Self::MoveEntities(command) => command.apply(ui_state),
            Self::UpdateEntities(command) => command.apply(ui_state),
            Self::UpdateScene(command) => command.apply(ui_state),
            Self::DeleteScene(command) => command.apply(ui_state, project),
            Self::UpdateSceneRulesGraph(command) => command.apply(ui_state),
            Self::UpdateMenuSettings(command) => command.apply(project),
            Self::PlayerControls { after, .. } => set_controls(ui_state, project, *after),
        }
    }

    pub fn undo(&self, ui_state: &mut EditorUI, project: Option<&mut Project>) -> bool {
        match self {
            Self::Behaviors(command) => command.apply(ui_state, false),
            Self::Flags(command) => command.apply(ui_state, project, false),
            Self::AddEntity(command) => command.undo(ui_state),
            Self::AddStoredEntity(command) => command.undo(ui_state),
            Self::RemoveEntity(command) => command.undo(ui_state),
            Self::MoveEntities(command) => command.undo(ui_state),
            Self::UpdateEntities(command) => command.undo(ui_state),
            Self::UpdateScene(command) => command.undo(ui_state),
            Self::DeleteScene(command) => command.undo(ui_state, project),
            Self::UpdateSceneRulesGraph(command) => command.undo(ui_state),
            Self::UpdateMenuSettings(command) => command.undo(project),
            Self::PlayerControls { before, .. } => set_controls(ui_state, project, *before),
        }
    }

    fn mark_post_apply(&self, ui_state: &mut EditorUI) {
        if matches!(
            self,
            Self::AddEntity(_)
                | Self::AddStoredEntity(_)
                | Self::RemoveEntity(_)
                | Self::MoveEntities(_)
                | Self::UpdateEntities(_)
                | Self::UpdateScene(_)
                | Self::DeleteScene(_)
                | Self::UpdateSceneRulesGraph(_)
        ) {
            ui_state.scene_content_changed = true;
        }
    }
}

#[derive(Debug, Clone)]
pub struct SceneSnapshot {
    pub index: usize,
    pub scene: Scene,
}

#[derive(Debug, Clone)]
pub struct DeleteSceneCommandData {
    pub removed_scene: SceneSnapshot,
    pub active_scene_before: Option<String>,
    pub active_scene_after: Option<String>,
    pub selection_before: Option<crate::ui::editor_ui::Selection>,
    pub selection_after: Option<crate::ui::editor_ui::Selection>,
    pub deletion: SceneDeletion,
    pub graph: Option<RuleGraph>,
    pub layout: Option<SceneGraphLayout>,
    pub pending: bool,
}

#[derive(Debug, Clone)]
pub struct IndexedEntity {
    pub index: usize,
    pub entity: StoredEntity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntityPosition {
    pub id: EntityId,
    pub position: IVec2,
}

impl EntityPosition {
    pub fn new(id: EntityId, position: IVec2) -> Self {
        Self { id, position }
    }
}

#[derive(Debug, Clone)]
pub struct AddEntityCommand {
    scene_name: String,
    entity: Entity,
}

#[derive(Debug, Clone)]
pub struct AddStoredEntityCommand {
    scene_name: String,
    entity: StoredEntity,
}

#[derive(Debug, Clone)]
pub struct UpdateMenuSettingsCommand {
    before: MenuSettings,
    after: MenuSettings,
}

impl UpdateMenuSettingsCommand {
    fn apply(&self, project: Option<&mut Project>) -> bool {
        let Some(project) = project else {
            return false;
        };
        project.metadata.runtime.menu = self.after.clone();
        mark_project_dirty(project);
        true
    }

    fn undo(&self, project: Option<&mut Project>) -> bool {
        let Some(project) = project else {
            return false;
        };
        project.metadata.runtime.menu = self.before.clone();
        mark_project_dirty(project);
        true
    }
}

fn set_controls(ui: &mut EditorUI, project: Option<&mut Project>, controls: Controls) -> bool {
    let Some(project) = project else {
        return false;
    };
    project.metadata.runtime.controls = controls;
    ui.project_settings_draft_for(project).controls = controls;
    mark_project_dirty(project);
    true
}

fn mark_project_dirty(project: &mut Project) {
    project.metadata.project.modified = chrono::Utc::now();
    project.is_dirty = true;
}

impl AddEntityCommand {
    fn apply(&self, ui_state: &mut EditorUI) -> bool {
        let Some(scene) = scene_mut(ui_state, &self.scene_name) else {
            return false;
        };
        if scene
            .entities()
            .iter()
            .any(|existing| existing.id == self.entity.id)
        {
            return false;
        }
        scene.add_entity(self.entity.clone());
        true
    }

    fn undo(&self, ui_state: &mut EditorUI) -> bool {
        let Some(scene) = scene_mut(ui_state, &self.scene_name) else {
            return false;
        };
        let Some(index) = scene
            .entities()
            .iter()
            .position(|existing| existing.id == self.entity.id)
        else {
            return false;
        };
        scene.remove_entity_at(index).is_some()
    }
}

impl AddStoredEntityCommand {
    fn apply(&self, ui_state: &mut EditorUI) -> bool {
        let Some(scene) = scene_mut(ui_state, &self.scene_name) else {
            return false;
        };
        if scene
            .entities()
            .iter()
            .any(|existing| existing.id == self.entity.entity.id)
        {
            return false;
        }
        scene.add_stored_entity(self.entity.clone());
        true
    }

    fn undo(&self, ui_state: &mut EditorUI) -> bool {
        let Some(scene) = scene_mut(ui_state, &self.scene_name) else {
            return false;
        };
        let Some(index) = scene
            .entities()
            .iter()
            .position(|existing| existing.id == self.entity.entity.id)
        else {
            return false;
        };
        scene.remove_entity_at(index).is_some()
    }
}

#[derive(Debug, Clone)]
pub struct RemoveEntityCommand {
    lamps: Vec<(usize, toki_core::lighting::Light)>,
    scene_name: String,
    removed_entities: Vec<IndexedEntity>,
}

impl RemoveEntityCommand {
    fn capture_lamps(&mut self, ui_state: &EditorUI) {
        let Some(data) = ui_state
            .get_scene(&self.scene_name)
            .and_then(|s| s.lighting.as_ref())
        else {
            return;
        };
        self.lamps = data
            .lights
            .iter()
            .enumerate()
            .filter(|(_, l)| {
                l.attachment.is_some_and(|id| {
                    self.removed_entities
                        .iter()
                        .any(|e| e.entity.entity.id == id)
                })
            })
            .map(|(i, l)| (i, l.clone()))
            .collect();
    }
    fn apply(&self, ui_state: &mut EditorUI) -> bool {
        let Some(scene) = scene_mut(ui_state, &self.scene_name) else {
            return false;
        };

        if let Some(data) = &mut scene.lighting {
            data.lights
                .retain(|l| !self.lamps.iter().any(|(_, removed)| removed.id == l.id));
        }
        let mut changed = false;
        for removed in &self.removed_entities {
            if let Some(index) = scene
                .entities()
                .iter()
                .position(|entity| entity.id == removed.entity.entity.id)
            {
                changed |= scene.remove_entity_at(index).is_some();
            }
        }
        changed
    }

    fn undo(&self, ui_state: &mut EditorUI) -> bool {
        let Some(scene) = scene_mut(ui_state, &self.scene_name) else {
            return false;
        };

        if let Some(data) = &mut scene.lighting {
            for (i, lamp) in &self.lamps {
                data.lights
                    .insert((*i).min(data.lights.len()), lamp.clone());
            }
        }
        let mut to_restore = self.removed_entities.clone();
        to_restore.sort_by_key(|entry| entry.index);

        let mut changed = false;
        for removed in to_restore {
            if scene
                .entities()
                .iter()
                .any(|entity| entity.id == removed.entity.entity.id)
            {
                continue;
            }
            let insert_index = removed.index.min(scene.entities().len());
            scene.insert_stored_entity(insert_index, removed.entity);
            changed = true;
        }
        changed
    }
}

#[derive(Debug, Clone)]
pub struct MoveEntitiesCommand {
    scene_name: String,
    before_positions: Vec<EntityPosition>,
    after_positions: Vec<EntityPosition>,
}

impl MoveEntitiesCommand {
    fn apply(&self, ui_state: &mut EditorUI) -> bool {
        apply_entity_positions(ui_state, &self.scene_name, &self.after_positions)
    }

    fn undo(&self, ui_state: &mut EditorUI) -> bool {
        apply_entity_positions(ui_state, &self.scene_name, &self.before_positions)
    }
}

#[derive(Debug, Clone)]
pub struct UpdateEntitiesCommand {
    scene_name: String,
    before_entities: Vec<StoredEntity>,
    after_entities: Vec<StoredEntity>,
}

impl UpdateEntitiesCommand {
    fn apply(&self, ui_state: &mut EditorUI) -> bool {
        apply_entity_snapshots(ui_state, &self.scene_name, &self.after_entities)
    }

    fn undo(&self, ui_state: &mut EditorUI) -> bool {
        apply_entity_snapshots(ui_state, &self.scene_name, &self.before_entities)
    }
}

#[derive(Debug, Clone)]
pub struct UpdateSceneCommand {
    scene_name: String,
    before: Scene,
    after: Scene,
}

impl UpdateSceneCommand {
    fn apply(&self, ui_state: &mut EditorUI) -> bool {
        apply_scene_snapshot(ui_state, &self.scene_name, &self.after)
    }

    fn undo(&self, ui_state: &mut EditorUI) -> bool {
        apply_scene_snapshot(ui_state, &self.scene_name, &self.before)
    }
}

#[derive(Debug, Clone)]
pub struct DeleteSceneCommand {
    data: DeleteSceneCommandData,
}

impl DeleteSceneCommand {
    fn new(data: DeleteSceneCommandData) -> Self {
        Self { data }
    }

    fn apply(&self, ui: &mut EditorUI, project: Option<&mut Project>) -> bool {
        let data = &self.data;
        let removed = &data.removed_scene;
        let name = &removed.scene.name;
        if ui
            .scenes
            .get(removed.index)
            .is_none_or(|scene| scene.name != *name)
        {
            return false;
        }
        if !self.commit(ui, project, true) {
            return false;
        }
        ui.scenes.remove(removed.index);
        ui.active_scene.clone_from(&data.active_scene_after);
        ui.selection.clone_from(&data.selection_after);
        let graph = crate::ui::editor_context::graph_state_mut(ui);
        graph.rule_graphs_by_scene.remove(name);
        graph.layouts_by_scene.remove(name);
        graph.awaiting_scene_save.remove(name);
        true
    }

    fn undo(&self, ui: &mut EditorUI, project: Option<&mut Project>) -> bool {
        let data = &self.data;
        let scene = &data.removed_scene;
        let name = &scene.scene.name;
        if ui.get_scene(name).is_some() || !self.commit(ui, project, false) {
            return false;
        }
        ui.scenes
            .insert(scene.index.min(ui.scenes.len()), scene.scene.clone());
        ui.active_scene.clone_from(&data.active_scene_before);
        ui.selection.clone_from(&data.selection_before);
        let state = crate::ui::editor_context::graph_state_mut(ui);
        if let Some(graph) = &data.graph {
            state
                .rule_graphs_by_scene
                .insert(name.clone(), graph.clone());
        }
        if let Some(layout) = &data.layout {
            state.layouts_by_scene.insert(name.clone(), layout.clone());
        }
        if data.pending {
            state.awaiting_scene_save.insert(name.clone());
        }
        true
    }

    fn commit(&self, ui: &mut EditorUI, project: Option<&mut Project>, deleting: bool) -> bool {
        let Some(project) = project else { return false };
        if ui
            .project
            .session
            .is_some_and(|session| session != project.session)
        {
            ui.project.error = Some("This scene belongs to another project.".into());
            return false;
        }
        if let Err(error) = self.data.deletion.commit(project, deleting) {
            ui.project.error = Some(format!("Scene change stopped. {error:#}"));
            return false;
        }
        ui.project.pending_confirmation = None;
        true
    }
}

#[derive(Debug, Clone)]
pub struct UpdateSceneRulesGraphCommand {
    lighting: Option<(
        Option<toki_core::lighting::SceneLighting>,
        Option<toki_core::lighting::SceneLighting>,
    )>,
    entities: Option<(Vec<StoredEntity>, Vec<StoredEntity>)>,
    scene_name: String,
    before_rule_set: RuleSet,
    after_rule_set: RuleSet,
    before_graph: Option<RuleGraph>,
    after_graph: Option<RuleGraph>,
    before_layout: Option<SceneGraphLayout>,
    after_layout: Option<SceneGraphLayout>,
}

impl EditorCommand {
    pub fn edit_scene_content(
        before: &Scene,
        after: &Scene,
        before_graph: Option<RuleGraph>,
        after_graph: RuleGraph,
        before_layout: Option<SceneGraphLayout>,
        after_layout: SceneGraphLayout,
    ) -> Self {
        fn capture(scene: &Scene) -> Vec<StoredEntity> {
            scene
                .entities()
                .iter()
                .filter_map(|e| scene.stored_entity(e.id))
                .collect()
        }
        Self::UpdateSceneRulesGraph(Box::new(UpdateSceneRulesGraphCommand {
            scene_name: before.name.clone(),
            before_rule_set: before.rules.clone(),
            after_rule_set: after.rules.clone(),
            before_graph,
            after_graph: Some(after_graph),
            before_layout,
            after_layout: Some(after_layout),
            lighting: (before.lighting != after.lighting)
                .then(|| (before.lighting.clone(), after.lighting.clone())),
            entities: Some((capture(before), capture(after))),
        }))
    }
}

impl UpdateSceneRulesGraphCommand {
    fn restore_objects(&self, ui_state: &mut EditorUI, forward: bool) {
        if let Some((before, after)) = &self.entities {
            if let Some(scene) = scene_mut(ui_state, &self.scene_name) {
                if let Some((old, new)) = &self.lighting {
                    scene.lighting = if forward { new } else { old }.clone();
                }
                scene.clear_entities();
                for stored in if forward { after } else { before } {
                    scene.add_stored_entity(stored.clone());
                }
                crate::ui::editor_context::graph_state_mut(ui_state)
                    .awaiting_scene_save
                    .insert(self.scene_name.clone());
                ui_state.clear_selection();
            }
        }
    }
    fn apply(&self, ui_state: &mut EditorUI) -> bool {
        self.restore_objects(ui_state, true);
        apply_scene_rules_graph_snapshot(
            ui_state,
            &self.scene_name,
            &self.after_rule_set,
            self.after_graph.clone(),
            self.after_layout.clone(),
        )
    }

    fn undo(&self, ui_state: &mut EditorUI) -> bool {
        self.restore_objects(ui_state, false);
        apply_scene_rules_graph_snapshot(
            ui_state,
            &self.scene_name,
            &self.before_rule_set,
            self.before_graph.clone(),
            self.before_layout.clone(),
        )
    }
}

fn scene_mut<'a>(ui_state: &'a mut EditorUI, scene_name: &str) -> Option<&'a mut toki_core::Scene> {
    ui_state
        .scenes
        .iter_mut()
        .find(|scene| scene.name == scene_name)
}

fn apply_entity_positions(
    ui_state: &mut EditorUI,
    scene_name: &str,
    positions: &[EntityPosition],
) -> bool {
    let Some(scene) = scene_mut(ui_state, scene_name) else {
        return false;
    };

    let mut changed = false;
    for target in positions {
        if let Some(entity) = scene.entity_mut(target.id) {
            if entity.position != target.position {
                entity.position = target.position;
                changed = true;
            }
        }
    }
    changed
}

fn apply_entity_snapshots(
    ui_state: &mut EditorUI,
    scene_name: &str,
    snapshots: &[StoredEntity],
) -> bool {
    let Some(scene) = scene_mut(ui_state, scene_name) else {
        return false;
    };

    // Validate the entire selection before replacing the first entity. Failed
    // undo and redo must leave the current revision available to retry.
    if snapshots.is_empty()
        || snapshots
            .iter()
            .any(|e| scene.entity(e.entity.id).is_none())
    {
        ui_state.project.error =
            Some("A target entity no longer exists. No entities were changed.".into());
        return false;
    }
    for snapshot in snapshots {
        let id = snapshot.entity.id;
        let index = scene.entity_index(id).expect("all targets checked above");
        scene.remove_entity(id);
        scene.insert_stored_entity(index, snapshot.clone());
    }
    true
}

fn apply_scene_rules_graph_snapshot(
    ui_state: &mut EditorUI,
    scene_name: &str,
    rule_set: &RuleSet,
    graph: Option<RuleGraph>,
    layout: Option<SceneGraphLayout>,
) -> bool {
    let Some(scene_index) = ui_state
        .scenes
        .iter()
        .position(|scene| scene.name == scene_name)
    else {
        return false;
    };
    ui_state.scenes[scene_index].rules = rule_set.clone();

    match graph {
        Some(graph) => {
            ui_state
                .rule_graph_context_mut()
                .graph
                .rule_graphs_by_scene
                .insert(scene_name.to_string(), graph);
        }
        None => {
            crate::ui::editor_context::graph_state_mut(ui_state)
                .rule_graphs_by_scene
                .remove(scene_name);
        }
    }

    match layout {
        Some(layout) => {
            ui_state
                .rule_graph_context_mut()
                .graph
                .layouts_by_scene
                .insert(scene_name.to_string(), layout);
        }
        None => {
            crate::ui::editor_context::graph_state_mut(ui_state)
                .layouts_by_scene
                .remove(scene_name);
        }
    }
    let state = crate::ui::editor_context::graph_state_mut(ui_state);
    state.layout_dirty = true;
    state.awaiting_scene_save.insert(scene_name.to_owned());
    true
}

fn apply_scene_snapshot(ui_state: &mut EditorUI, scene_name: &str, snapshot: &Scene) -> bool {
    let Some(scene) = scene_mut(ui_state, scene_name) else {
        return false;
    };
    *scene = snapshot.clone();
    true
}

#[cfg(test)]
#[path = "undo_redo_tests.rs"]
mod tests;
