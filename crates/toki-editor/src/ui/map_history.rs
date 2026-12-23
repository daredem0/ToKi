//! One local history for map cells, layers and the entries those cells use.
use crate::{
    editor_services::commands::Direction,
    ui::{editor_ui::MapEditorState, undo_redo::History},
};
use toki_core::assets::{tilemap::TileMap, tileset::TileSetEntry};

#[derive(Debug, Clone, PartialEq)]
pub struct MapEditorEditCommand {
    pub map_name: String,
    pub is_draft: bool,
    pub before: TileMap,
    pub after: TileMap,
}

#[derive(Debug, Clone, Default)]
pub struct MapEditorHistory {
    entries: History<Edit>,
}

impl MapEditorHistory {
    pub(crate) fn push(&mut self, command: MapEditorEditCommand) {
        self.entries.push(Edit::Cells(command));
    }

    pub(crate) fn undo(&mut self, map_state: &mut MapEditorState) -> bool {
        let Some(command) = self.entries.undo_entry() else {
            return false;
        };
        if command.apply(map_state, Direction::Undo) {
            true
        } else {
            self.entries.revert_failed_undo();
            false
        }
    }

    pub(crate) fn redo(&mut self, map_state: &mut MapEditorState) -> bool {
        let Some(command) = self.entries.redo_entry() else {
            return false;
        };
        if command.apply(map_state, Direction::Redo) {
            true
        } else {
            self.entries.revert_failed_redo();
            false
        }
    }

    pub(crate) fn can_undo(&self) -> bool {
        self.entries.can_undo()
    }

    pub(crate) fn can_redo(&self) -> bool {
        self.entries.can_redo()
    }

    pub(crate) fn clear(&mut self) {
        self.entries.clear();
    }
}

fn apply_map_editor_tilemap_snapshot(
    map_state: &mut MapEditorState,
    map_name: &str,
    is_draft: bool,
    tilemap: &TileMap,
) -> bool {
    if map_state.active_map.as_deref() != Some(map_name) {
        return false;
    }

    if is_draft {
        let Some(draft) = map_state.draft.as_mut() else {
            return false;
        };
        if draft.name != map_name {
            return false;
        }
        draft.tilemap = tilemap.clone();
    } else if map_state.draft.is_some() {
        return false;
    }

    map_state.active_layer = map_state
        .active_layer
        .min(tilemap.layers.len().saturating_sub(1));
    map_state.pending_tilemap_sync = Some(tilemap.clone());
    map_state.dirty = true;
    true
}

#[derive(Debug, Clone)]
enum Edit {
    Cells(MapEditorEditCommand),
    Entry(EntryEdit),
}

impl Edit {
    fn apply(&self, state: &mut MapEditorState, direction: Direction) -> bool {
        match self {
            Self::Entry(edit) => edit.apply(state, direction),
            Self::Cells(edit) => {
                let snapshot = match direction {
                    Direction::Undo => &edit.before,
                    Direction::Redo => &edit.after,
                };
                apply_map_editor_tilemap_snapshot(state, &edit.map_name, edit.is_draft, snapshot)
            }
        }
    }
}

/// A tileset operation owns one entry and only the cells cleared by its removal.
#[derive(Debug, Clone)]
struct EntryEdit {
    map_name: String,
    id: String,
    before: Option<TileSetEntry>,
    after: Option<TileSetEntry>,
    cells: Vec<(usize, usize)>,
    was_selected: bool,
}

pub(super) fn edit_entry(
    state: &mut MapEditorState,
    id: &str,
    after: Option<TileSetEntry>,
) -> bool {
    let (Some(draft), Some(set)) = (&state.draft, &state.modified_tileset) else {
        return false;
    };
    let before = set.entries.get(id).cloned();
    if before == after {
        return false;
    }
    let edit = EntryEdit {
        map_name: draft.name.clone(),
        id: id.into(),
        before,
        cells: if after.is_none() {
            affected_cells(&draft.tilemap, id)
        } else {
            Vec::new()
        },
        after,
        was_selected: state.selected_tile.as_deref() == Some(id),
    };
    if !edit.apply(state, Direction::Redo) {
        return false;
    }
    state.history.entries.push(Edit::Entry(edit));
    true
}

fn affected_cells(tilemap: &TileMap, id: &str) -> Vec<(usize, usize)> {
    let mut cells = Vec::new();
    for (layer, values) in tilemap.layers.iter().enumerate() {
        cells.extend(
            values
                .tiles
                .iter()
                .enumerate()
                .filter(|(_, tile)| *tile == id)
                .map(|(index, _)| (layer, index)),
        );
    }
    cells
}

impl EntryEdit {
    fn apply(&self, state: &mut MapEditorState, direction: Direction) -> bool {
        let (Some(draft), Some(set)) = (&mut state.draft, &mut state.modified_tileset) else {
            return false;
        };
        let (from, to) = match direction {
            Direction::Undo => (&self.after, &self.before),
            Direction::Redo => (&self.before, &self.after),
        };
        if state.active_map.as_ref() != Some(&self.map_name)
            || draft.name != self.map_name
            || set.entries.get(&self.id) != from.as_ref()
            || !self.cells_match(&draft.tilemap, from.is_some())
        {
            return false;
        }
        if let Some(entry) = to {
            set.entries.insert(self.id.clone(), entry.clone());
            if self.was_selected {
                state.selected_tile = Some(self.id.clone());
            }
        } else {
            set.entries.remove(&self.id);
            if state.selected_tile.as_ref() == Some(&self.id) {
                state.selected_tile = None;
            }
        }
        if !self.cells.is_empty() {
            for &(layer, index) in &self.cells {
                let tile = &mut draft.tilemap.layers[layer].tiles[index];
                *tile = if to.is_some() {
                    self.id.clone()
                } else {
                    String::new()
                };
            }
            state.pending_tilemap_sync = Some(draft.tilemap.clone());
        }
        state.pending_tileset_sync = Some(set.clone());
        state.dirty = true;
        true
    }

    fn cells_match(&self, tilemap: &TileMap, present: bool) -> bool {
        let expected = if present { self.id.as_str() } else { "" };
        self.cells.iter().all(|&(layer, index)| {
            tilemap
                .layers
                .get(layer)
                .and_then(|layer| layer.tiles.get(index))
                .is_some_and(|tile| tile == expected)
        })
    }
}
