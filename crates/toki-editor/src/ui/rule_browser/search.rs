use super::{navigation::Subject, *};

const HELP: &str = concat!(
    "Combine search words with spaces.\n",
    "#16 · tile:2,2 · id:name · trigger:death · if:active\n",
    "action:playsound · to:scene · read:won · write:won · flag:won\n",
    "enabled · disabled · issue · dynamic\n",
    "Ctrl+F searches this view. Ctrl+Shift+F searches the project."
);

impl Browser {
    pub(super) fn search(&mut self, ui: &mut egui::Ui, editor: &mut EditorUI, name: &str) -> bool {
        self.follow_subject(editor, name);
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            let input = ui.add(
                egui::TextEdit::singleline(&mut self.view.query)
                    .id(egui::Id::new("rule_search"))
                    .desired_width((ui.available_width() - 375.).clamp(140., 440.))
                    .hint_text("Search rules  ·  #16, flag:won, tile:2,2"),
            );
            if std::mem::take(&mut self.focus_search) {
                input.request_focus();
            }
            changed |= input.changed();
            changed |= self.scope(ui, editor, name);
            if ui.button("Clear").clicked() {
                self.view.query.clear();
                self.view.filter = None;
                self.view.subject = None;
                changed = true;
            }
            ui.label("Help").on_hover_text(HELP);
            if ui
                .button("+ Rule")
                .on_hover_text(format!("Add to {name}"))
                .clicked()
            {
                self.add_rule(editor, name);
            }
        });
        if changed {
            self.view.editing = false;
            self.view.scroll = 0.;
            self.view.collapsed = false;
        }
        changed
    }

    fn follow_subject(&mut self, editor: &EditorUI, name: &str) {
        if self
            .view
            .filter
            .as_ref()
            .is_some_and(|group| group.scene != name)
        {
            self.view.filter = None;
        }
        let Some(pin) = &mut self.view.subject else {
            return;
        };
        if pin.scene != name
            || editor
                .get_scene(name)
                .and_then(|s| s.entity(pin.id))
                .is_none()
        {
            self.view.subject = None;
        } else if let Some(grid) = self.grid {
            pin.tile = tile(editor, grid, pin.id);
        }
    }

    fn scope(&mut self, ui: &mut egui::Ui, editor: &EditorUI, name: &str) -> bool {
        let pinned = self.view.subject.is_some();
        let selection = match editor.selection {
            Some(Selection::Entity(id)) => Some(id),
            _ => self.view.subject.as_ref().map(|s| s.id),
        };
        let object = ui
            .add_enabled(
                selection.is_some(),
                egui::Button::selectable(pinned, "Selection"),
            )
            .on_disabled_hover_text("Select an object in this room to pin its rules.");
        let scene = ui.selectable_label(!self.view.project && !pinned, "Scene");
        let project = ui.selectable_label(self.view.project, "Project");
        if let Some(id) = selection.filter(|_| object.clicked()) {
            self.view.project = false;
            self.view.subject = Some(Subject {
                scene: name.into(),
                id,
                tile: self.grid.and_then(|grid| tile(editor, grid, id)),
            });
        } else if scene.clicked() || project.clicked() {
            self.view.project = project.clicked();
            self.view.subject = None;
        } else {
            return false;
        }
        self.view.filter = None;
        true
    }
}
