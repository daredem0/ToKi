//! Dispatch a command once, through the same history selected by the menu.
use crate::project::Project;
use crate::ui::undo_redo::{EditorCommand, UndoRedoHistory};
use crate::ui::EditorUI;

fn with_history(
    ui: &mut EditorUI,
    apply: impl FnOnce(&mut UndoRedoHistory, &mut EditorUI) -> bool,
) -> bool {
    let mut history = std::mem::take(&mut ui.command_history);
    let changed = apply(&mut history, ui);
    ui.command_history = history;
    changed
}

pub fn change_controls(
    ui: &mut EditorUI,
    project: &mut Project,
    after: toki_core::project_runtime::Controls,
) -> bool {
    let before = project.metadata.runtime.controls;
    if before == after || after.validate().is_err() {
        return false;
    }
    execute_with_project(ui, project, EditorCommand::PlayerControls { before, after })
}

pub fn execute(ui: &mut EditorUI, command: EditorCommand) -> bool {
    with_history(ui, |history, ui| history.execute(command, ui, None))
}

pub fn execute_with_project(
    ui: &mut EditorUI,
    project: &mut Project,
    command: EditorCommand,
) -> bool {
    with_history(ui, |history, ui| {
        history.execute(command, ui, Some(project))
    })
}

#[derive(Clone, Copy)]
pub(crate) enum Direction {
    Undo,
    Redo,
}

enum Target {
    Tool,
    Project,
}

impl Direction {
    fn target(self, ui: &EditorUI) -> Option<Target> {
        let tool = ui.active_context_ref();
        let local = match self {
            Self::Undo => tool.can_undo(ui),
            Self::Redo => tool.can_redo(ui),
        };
        if local {
            return Some(Target::Tool);
        }
        if tool.prefers_local_undo_redo() {
            return None;
        }
        let available = match self {
            Self::Undo => ui.command_history.can_undo(),
            Self::Redo => ui.command_history.can_redo(),
        };
        available.then_some(Target::Project)
    }

    fn apply(self, ui: &mut EditorUI, project: Option<&mut Project>) -> bool {
        match self.target(ui) {
            None => false,
            Some(Target::Tool) => ui.with_active_context(|tool, ui| match self {
                Self::Undo => tool.undo(ui, project),
                Self::Redo => tool.redo(ui, project),
            }),
            Some(Target::Project) => with_history(ui, |history, ui| match self {
                Self::Undo => history.undo(ui, project),
                Self::Redo => history.redo(ui, project),
            }),
        }
    }
}

pub fn undo(ui: &mut EditorUI, project: Option<&mut Project>) -> bool {
    Direction::Undo.apply(ui, project)
}

pub fn redo(ui: &mut EditorUI, project: Option<&mut Project>) -> bool {
    Direction::Redo.apply(ui, project)
}

pub fn can_undo(ui: &EditorUI) -> bool {
    Direction::Undo.target(ui).is_some()
}

pub fn can_redo(ui: &EditorUI) -> bool {
    Direction::Redo.target(ui).is_some()
}
