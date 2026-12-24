use super::*;
use crate::editor_services::behavior::Grid;

pub(in crate::ui) fn open_subject(editor: &mut EditorUI, id: u32, tile: Option<(u32, u32)>) {
    let Some(scene) = editor.active_scene.clone() else {
        return;
    };
    with_browser(editor, |browser, editor| {
        browser.remember(editor);
        browser.view = View {
            subject: Some(navigation::Subject { scene, id, tile }),
            ..Default::default()
        };
        graph_state_mut(editor).sub_view = Page::Rules;
        browser.pending_tab = Some(CenterPanelTab::SceneGraph);
    });
}

pub(in crate::ui) fn open_scene(editor: &mut EditorUI, scene: &str) {
    with_browser(editor, |browser, editor| {
        browser.remember(editor);
        browser.view = View::default();
        graph_state_mut(editor).sub_view = Page::Overview;
        editor.active_scene = Some(scene.to_owned());
        browser.pending_tab = Some(CenterPanelTab::SceneGraph);
    });
}

pub(in crate::ui) fn tile(editor: &EditorUI, grid: Grid, id: u32) -> Option<(u32, u32)> {
    let scene = editor.get_scene(editor.active_scene.as_deref()?)?;
    let entity = scene.entity(id)?;
    if grid.tile.min_element() == 0 {
        return None;
    }
    let center = (entity.position.as_i64vec2() + entity.size.as_i64vec2() / 2)
        .div_euclid(grid.tile.as_i64vec2());
    Some((center.x.try_into().ok()?, center.y.try_into().ok()?))
}

pub(in crate::ui) fn inspector(ui: &mut egui::Ui, editor: &mut EditorUI, flags: &[Flag], id: u32) {
    let Some(name) = editor.active_scene.clone() else {
        return;
    };
    let position = editor
        .rule_browser
        .grid
        .and_then(|grid| tile(editor, grid, id));
    let library = editor.project.behaviors.library();
    for (instance, binding) in library.for_entity(&name, id) {
        let caption = format!(
            "{} · {}",
            library.definitions[&binding.definition].recipe.name,
            crate::ui::behaviors::instance_label(binding)
        );
        if ui
            .button(caption)
            .on_hover_text("Inspect inherited values and local overrides")
            .clicked()
        {
            editor.behavior_links.open_instance(instance);
        }
    }
    let index = &mut editor.rule_browser.index;
    index.refresh(ActionChoices {
        scenes: &editor.scenes,
        dialogs: &editor.project.available_dialog_outcomes,
        flags,
    });
    let matches: Vec<_> = index
        .rows(&name)
        .iter()
        .filter_map(|row| Some((row, row.relation(id, position)?)))
        .collect();
    let mut go = false;
    let mut selected = None;
    ui.horizontal_wrapped(|ui| {
        go = ui.button("Show rules").clicked();
        ui.small(format!("{} related", matches.len()));
    });
    if !matches.is_empty() {
        ui.collapsing("References", |ui| {
            for (row, relation) in matches {
                if ui
                    .link(format!("{} · {}", row.id, relation.label()))
                    .clicked()
                {
                    let part = row
                        .steps
                        .iter()
                        .find(|step| step.links.mentions(id))
                        .map_or(RulePart::Trigger, |s| s.part);
                    selected = Some(Location::new(&name, &row.id, part));
                }
            }
        });
    }
    if go || selected.is_some() {
        open_subject(editor, id, position);
        editor.rule_browser.view.selected = selected;
        editor.rule_browser.reveal_row = true;
    }
}
