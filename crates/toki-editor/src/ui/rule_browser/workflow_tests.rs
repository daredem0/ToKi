//! Exercise the visible controls including their retained egui state.
use super::*;
use crate::{editor_services::commands, ui::editor_ui::SceneEditorSubView};

struct Workbench {
    editor: EditorUI,
    ctx: egui::Context,
}

impl Workbench {
    fn new() -> Self {
        let scene = serde_json::from_str(include_str!(
            "../../../../../example_project/StarfallFerry/scenes/06_Rebloom.json"
        ))
        .unwrap();
        let other = serde_json::from_str(include_str!(
            "../../../../../example_project/StarfallFerry/scenes/10_LastCrossing.json"
        ))
        .unwrap();
        let mut editor = EditorUI::new();
        editor.load_scenes_from_project(vec![scene, other]);
        editor.set_active_tab(CenterPanelTab::SceneGraph);
        graph_state_mut(&mut editor).sub_view = SceneEditorSubView::Rules;
        let ctx = egui::Context::default();
        ctx.style_mut(|style| style.animation_time = 0.);
        Self { editor, ctx }
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
        let input = egui::RawInput {
            events,
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1020., 890.),
            )),
            ..Default::default()
        };
        self.ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                crate::ui::panels::PanelSystem::render_scene_graph(ui, &mut self.editor, &[], None);
            });
        })
    }

    fn paint(&mut self, events: Vec<egui::Event>) -> Vec<(String, egui::Pos2)> {
        let output = self.frame(events);
        output
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                egui::Shape::Text(t) => {
                    Some((t.galley.text().to_owned(), t.pos + t.galley.size() * 0.5))
                }
                _ => None,
            })
            .collect()
    }

    fn click(&mut self, label: &str) {
        self.paint(vec![]);
        let text = self.paint(vec![]);
        let pos = text
            .iter()
            .find(|(t, _)| t == label)
            .unwrap_or_else(|| panic!("Missing {label} in {text:?}"))
            .1;
        for pressed in [true, false] {
            self.paint(vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ]);
        }
        self.paint(vec![]);
    }

    fn selection(&self) -> &Location {
        self.editor.rule_browser.view.selected.as_ref().unwrap()
    }
}

#[test]
fn one_form_handles_add_duplicate_reorder_remove_and_history_without_losing_the_selected_id() {
    let mut work = Workbench::new();
    let original = work.editor.scenes[0].rules.clone();
    work.click("+ Rule");
    let first = work.selection().clone();
    assert_eq!(first.resolve(&work.editor).unwrap(), 42);
    work.click("Duplicate");
    let second = work.selection().clone();
    assert_ne!(first, second);
    assert_eq!(second.resolve(&work.editor).unwrap(), 43);
    work.click("Up");
    assert_eq!(second.resolve(&work.editor).unwrap(), 42);
    assert_eq!(work.selection(), &second);
    work.click("Down");
    assert_eq!(second.resolve(&work.editor).unwrap(), 43);
    work.click("Remove rule");
    assert_eq!(work.selection(), &first);
    assert_eq!(work.editor.command_history.undo_len(), 5);
    assert!(commands::undo(&mut work.editor, None));
    work.paint(vec![]);
    assert_eq!(work.selection(), &first);
    assert_eq!(second.resolve(&work.editor).unwrap(), 43);
    assert!(commands::redo(&mut work.editor, None));
    work.paint(vec![]);
    assert_eq!(work.selection(), &first);
    assert!(second.resolve(&work.editor).is_err());
    for _ in 0..5 {
        assert!(commands::undo(&mut work.editor, None));
    }
    work.paint(vec![]);
    assert_eq!(work.editor.scenes[0].rules, original);
    assert!(work.selection().resolve(&work.editor).is_ok());
}

#[test]
fn a_project_result_opens_an_unsaved_room_at_the_right_step_and_goes_back() {
    let mut work = Workbench::new();
    let room = &mut work.editor.scenes[1];
    let id = "new-crossing-rule";
    room.rules.rules[0].id = id.into();
    room.rules.rules[0].actions = vec![toki_core::rules::RuleAction::ClearFlag {
        flag: "new-flag".into(),
    }];
    work.click("Project");
    work.editor.rule_browser.view.query = "write:new-flag".into();
    work.click(id);
    assert_eq!(
        work.selection(),
        &Location::new("10_LastCrossing", id, RulePart::Action(0))
    );
    assert_eq!(work.editor.active_scene.as_deref(), Some("10_LastCrossing"));
    work.click("Back");
    assert_eq!(work.editor.active_scene.as_deref(), Some("06_Rebloom"));
    assert_eq!(work.editor.rule_browser.view.query, "write:new-flag");
    assert!(!commands::can_undo(&work.editor));
}

#[test]
fn the_current_selection_can_be_pinned_from_the_list_and_tracks_its_working_tile() {
    let mut work = Workbench::new();
    work.editor.set_selection(Selection::Entity(16));
    work.editor.rule_browser.grid = Some(crate::editor_services::behavior::Grid {
        size: glam::UVec2::new(15, 11),
        tile: glam::UVec2::splat(16),
    });
    work.click("Selection");
    let rows = work.paint(vec![]);
    assert!(rows.iter().any(|(t, _)| t == "3 of 42 rules"));
    assert_eq!(
        work.editor.rule_browser.view.subject.as_ref().unwrap().tile,
        Some((10, 2))
    );
    work.editor.scenes[0].entity_mut(16).unwrap().position.x += 16;
    work.paint(vec![]);
    assert_eq!(
        work.editor.rule_browser.view.subject.as_ref().unwrap().tile,
        Some((11, 2))
    );
    work.click("Scene");
    let rows = work.paint(vec![]);
    assert!(rows.iter().any(|(t, _)| t == "42 of 42 rules"));
    assert!(work.editor.rule_browser.view.subject.is_none());
    assert!(!commands::can_undo(&work.editor));
}

#[test]
fn a_new_draft_does_not_replace_the_step_under_a_focused_trace() {
    let mut work = Workbench::new();
    let scene = work.editor.scenes[0].name.clone();
    let rev = toki_core::playtest::revision(&work.editor.scenes[0].rules);
    reveal_trace(
        &work.ctx,
        &mut work.editor,
        &scene,
        &rev,
        "splash_16",
        RulePart::Action(0),
        true,
    )
    .unwrap();
    work.paint(vec![]);
    let mut draft = editor_ui::rule_graph_for_scene(&work.editor, &scene)
        .unwrap()
        .clone();
    let node = Origins::build(&scene, &draft)
        .node("splash_16", RulePart::Action(0))
        .unwrap();
    draft
        .set_action_for_node(
            node,
            toki_core::rules::RuleAction::ClearFlag { flag: "won".into() },
        )
        .unwrap();
    editor_ui::set_rule_graph_for_scene(&mut work.editor, scene.clone(), draft.clone());
    let visible = work.paint(vec![]);
    assert!(visible.iter().any(|(s, _)| s.contains("path has changed")));
    assert!(!visible.iter().any(|(s, _)| s.starts_with("Shared by")));
    assert_eq!(
        editor_ui::rule_graph_for_scene(&work.editor, &scene),
        Some(&draft)
    );
    assert!(!commands::can_undo(&work.editor));
}

#[test]
fn fitting_a_focused_path_keeps_every_step_visible_and_separate() {
    for (scene_index, rule) in [(1, "splash_22"), (0, "bloom_33")] {
        let mut work = Workbench::new();
        let scene = &work.editor.scenes[scene_index];
        let name = scene.name.clone();
        let rev = toki_core::playtest::revision(&scene.rules);
        let source = scene.rules.rules.iter().find(|r| r.id == rule).unwrap();
        let expected = 1 + source.conditions.len() + source.actions.len();
        reveal_trace(
            &work.ctx,
            &mut work.editor,
            &name,
            &rev,
            rule,
            RulePart::Action(0),
            true,
        )
        .unwrap();
        work.paint(vec![]);
        let original = editor_ui::rule_graph_for_scene(&work.editor, &name)
            .unwrap()
            .clone();
        work.click("Fit chain");
        let out = work.frame(vec![]);
        let fills = [
            egui::Color32::from_rgb(45, 122, 199),
            egui::Color32::from_rgb(139, 92, 46),
            egui::Color32::from_rgb(58, 140, 82),
        ];
        let mut boxes = Vec::<egui::Rect>::new();
        for s in out.shapes {
            let egui::Shape::Rect(r) = s.shape else {
                continue;
            };
            if !fills.contains(&r.fill) {
                continue;
            }
            assert!(
                s.clip_rect.contains_rect(r.rect),
                "{rule} extends outside the canvas {:?} at {:?}",
                s.clip_rect,
                r.rect
            );
            assert!(
                boxes
                    .iter()
                    .all(|other| !other.expand(8.).intersects(r.rect)),
                "{rule} overlaps with a neighboring step"
            );
            boxes.push(r.rect);
        }
        assert_eq!(boxes.len(), expected, "{rule}");
        assert_eq!(
            editor_ui::rule_graph_for_scene(&work.editor, &name),
            Some(&original)
        );
        assert!(!commands::can_undo(&work.editor));
    }
}
