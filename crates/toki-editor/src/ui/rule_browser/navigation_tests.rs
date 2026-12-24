use super::*;
use crate::{
    editor_services::commands,
    rule_graph::{RuleGraph, RulePart},
    ui::editor_ui,
};
use toki_core::playtest::revision;

fn pond() -> EditorUI {
    let scene: toki_core::Scene = serde_json::from_str(include_str!(
        "../../../../../example_project/StarfallFerry/scenes/06_Rebloom.json"
    ))
    .unwrap();
    let mut editor = EditorUI::new();
    editor.load_scenes_from_project(vec![scene]);
    editor.set_active_tab(CenterPanelTab::SceneGraph);
    editor
}

#[test]
fn a_hidden_trace_step_can_be_revealed_then_back_restores_the_entire_view() {
    let mut editor = pond();
    let name = editor.active_scene.clone().unwrap();
    let rules = editor.scenes[0].rules.clone();
    let before = revision(&rules);
    editor_ui::set_graph_view_for_scene(&mut editor, &name, 0.65, [71., 132.]);
    editor_ui::clear_graph_layout_dirty(&mut editor);
    let mut browser = Browser::default();
    browser.view.query = "star".into();
    browser.view.scroll = 57.;
    browser.view.selected = Some(Location::new(&name, "star_2", RulePart::Trigger));
    let first = browser.view.clone();
    let target = Location::new(&name, "splash_16", RulePart::Action(1));
    let ctx = egui::Context::default();
    browser
        .reveal(&mut editor, &target, &before, false, &ctx)
        .unwrap();
    assert_eq!(browser.view.selected, Some(target.clone()));
    assert!(browser.view.query.is_empty());
    browser
        .reveal(&mut editor, &target, &before, true, &ctx)
        .unwrap();
    assert_eq!(browser.view.selected, Some(target.clone()));
    let (node, _) = crate::ui::playtest::take_graph_focus(&ctx, &name).unwrap();
    assert_eq!(browser.origins(&editor, &name).consumers(node).len(), 18);
    assert!(browser.back(&mut editor));
    assert_eq!(browser.view.selected, Some(target.clone()));
    assert!(browser.back(&mut editor));
    assert_eq!(browser.view, first);
    assert_eq!(
        editor_ui::graph_view_for_scene(&editor, &name),
        (0.65, [71., 132.])
    );
    assert_eq!(editor.scenes[0].rules, rules);
    assert!(!commands::can_undo(&editor));
    assert!(!editor.scene_content_changed);
    editor.scenes[0].rules.rules[1].priority += 1;
    assert!(browser
        .reveal(&mut editor, &target, &before, true, &ctx)
        .is_err());
    assert_eq!(browser.view, first);
}

#[test]
fn shared_consumers_are_visible_and_detached_and_broken_drafts_remain_navigable() {
    let mut editor = pond();
    let name = editor.active_scene.clone().unwrap();
    let mut graph = RuleGraph::from_rule_set(&editor.scenes[0].rules);
    let detached = graph
        .add_condition_node(toki_core::rules::RuleCondition::Always)
        .unwrap();
    editor_ui::set_rule_graph_for_scene(&mut editor, name.clone(), graph.clone());
    let mut browser = Browser::default();
    let origins = browser.origins(&editor, &name);
    assert!(origins.drafts.contains(&detached));
    let node = origins.node("splash_16", RulePart::Action(0)).unwrap();
    let consumers = origins.consumers(node);
    assert!(consumers.iter().any(|c| c.id == "retry"));
    assert_eq!(consumers.len(), 18);
    let focus = origins.focus(&graph, "splash_16").unwrap();
    assert_eq!(focus.chains.len(), 1);
    assert_eq!(focus.nodes.len(), 5);
    assert_eq!(focus.to_rule_set().unwrap().rules[0].id, "splash_16");
    graph.edges.push(crate::rule_graph::RuleGraphEdge {
        from: graph.chains[0].trigger_node_id,
        to: detached,
    });
    editor_ui::set_rule_graph_for_scene(&mut editor, name.clone(), graph.clone());
    let origins = browser.origins(&editor, &name);
    assert!(origins.error.is_some());
    assert!(origins.drafts.contains(&detached));
    assert_eq!(
        editor_ui::rule_graph_for_scene(&editor, &name),
        Some(&graph)
    );
}

#[test]
fn the_selected_rule_follows_reordering_and_never_resolves_by_list_position() {
    let mut editor = pond();
    let name = editor.active_scene.clone().unwrap();
    let mut browser = Browser::default();
    let selected = Location::new(&name, "splash_16", RulePart::Action(1));
    browser.view.selected = Some(selected.clone());
    let before = editor.scenes[0].rules.clone();
    let mut after = before.clone();
    after.rules.reverse();
    assert!(editor_ui::edit_scene_rules(
        &mut editor,
        &name,
        before,
        after
    ));
    for _ in 0..2 {
        let i = selected.resolve(&editor).unwrap();
        assert_eq!(editor.scenes[0].rules.rules[i].id, "splash_16");
        assert!(commands::undo(&mut editor, None));
        let next = selected.resolve(&editor).unwrap();
        assert_ne!(i, next);
        assert!(commands::redo(&mut editor, None));
    }
    let i = selected.resolve(&editor).unwrap();
    let copy = editor.scenes[0].rules.rules[i].clone();
    editor.scenes[0].rules.rules.push(copy);
    assert!(selected.resolve(&editor).is_err());
    editor.scenes[0].rules.rules.retain(|r| r.id != "splash_16");
    assert!(selected.resolve(&editor).is_err());
}

#[test]
fn the_viewport_narrows_to_a_selected_pad_and_back_restores_the_object() {
    let mut editor = pond();
    editor.set_active_tab(CenterPanelTab::SceneViewport);
    editor.set_selection(Selection::Entity(16));
    let before = editor.scenes[0].rules.clone();
    open_subject(&mut editor, 16, Some((10, 2)));
    finish_navigation(&mut editor);
    assert_eq!(editor.active_tab(), CenterPanelTab::SceneGraph);
    assert_eq!(graph_state(&editor).sub_view, Page::Rules);
    let mut browser = std::mem::take(&mut editor.rule_browser);
    let subject = browser.view.subject.as_ref().unwrap();
    assert_eq!((subject.id, subject.tile), (16, Some((10, 2))));
    browser.index.refresh(ActionChoices {
        scenes: &editor.scenes,
        dialogs: &Default::default(),
        flags: &[],
    });
    assert_eq!(browser.results(&editor, "06_Rebloom").len(), 3);
    assert!(browser.back(&mut editor));
    editor.rule_browser = browser;
    finish_navigation(&mut editor);
    assert_eq!(editor.active_tab(), CenterPanelTab::SceneViewport);
    assert_eq!(editor.selection, Some(Selection::Entity(16)));
    assert_eq!(editor.scenes[0].rules, before);
    assert!(!commands::can_undo(&editor));
}

#[test]
fn overview_keeps_independent_logic_and_counts_overlapping_references_once() {
    use super::overview::{Grouping, Groups};
    let editor = pond();
    let mut index = index::Index::default();
    index.refresh(ActionChoices {
        scenes: &editor.scenes,
        dialogs: &Default::default(),
        flags: &[],
    });
    let rows = index.rows("06_Rebloom");
    for grouping in [
        Grouping::Triggers,
        Grouping::Entities,
        Grouping::Flags,
        Grouping::Problems,
    ] {
        let groups = Groups::build(rows, grouping);
        let all: std::collections::BTreeSet<_> = groups.0.values().flatten().copied().collect();
        assert_eq!(all.len(), 42);
        assert!(groups
            .0
            .values()
            .all(|ids| ids.len() == ids.iter().collect::<std::collections::BTreeSet<_>>().len()));
    }
    let groups = Groups::build(rows, Grouping::Entities);
    assert_eq!(groups.0["#16"].len(), 3);
    assert!(groups.0["Scene logic"].contains(&0));
    let flags = Groups::build(rows, Grouping::Flags);
    assert_eq!(flags.0["Writes · retries"].len(), 18);
}

fn change_shared_tail(editor: &mut EditorUI) -> bool {
    let name = editor.active_scene.clone().unwrap();
    let before = editor.scenes[0].rules.clone();
    let graph = RuleGraph::from_rule_set(&before);
    editor_ui::set_rule_graph_for_scene(editor, name.clone(), graph.clone());
    let mut next = graph.clone();
    let id = Origins::build(&name, &graph)
        .node("splash_16", RulePart::Action(0))
        .unwrap();
    next.set_action_for_node(
        id,
        toki_core::rules::RuleAction::ClearFlag {
            flag: "retries".into(),
        },
    )
    .unwrap();
    editor_ui::execute_scene_rules_graph_command(
        editor,
        &name,
        editor_ui::SceneRulesGraphCommandData {
            before_rule_set: before,
            after_rule_set: next.to_rule_set().unwrap(),
            before_graph: Some(graph),
            after_graph: next,
            before_layout: None,
            zoom: 1.,
            pan: [16.; 2],
        },
    )
}

#[test]
fn a_shared_node_change_requires_scope_confirmation_before_updating_retry() {
    let mut editor = pond();
    let before = editor.scenes[0].rules.clone();
    assert!(!change_shared_tail(&mut editor));
    assert_eq!(editor.scenes[0].rules, before);
    assert!(!commands::can_undo(&editor));
}

#[test]
fn shared_change_applies_to_the_chosen_chain_or_all_consumers_and_rejects_stale_previews() {
    for count in [1, 18] {
        let mut editor = pond();
        let before = editor.scenes[0].rules.clone();
        assert!(!change_shared_tail(&mut editor));
        let change = editor.rule_browser.shared.take().unwrap();
        assert_eq!(change.affected.len(), 18);
        let scope = (count == 1).then_some("splash_16");
        assert!(change.apply(&mut editor, scope));
        let changed: Vec<_> = editor.scenes[0]
            .rules
            .rules
            .iter()
            .zip(&before.rules)
            .filter(|(new, old)| new != old)
            .map(|(r, _)| r.id.as_str())
            .collect();
        assert_eq!(changed.len(), count);
        if count == 1 {
            assert_eq!(changed, ["splash_16"]);
        }
        assert!(commands::undo(&mut editor, None));
        assert_eq!(editor.scenes[0].rules, before);
    }
    let mut editor = pond();
    change_shared_tail(&mut editor);
    let change = editor.rule_browser.shared.take().unwrap();
    editor.scenes[0].rules.rules[0].priority = 19;
    assert!(!change.apply(&mut editor, None));
    assert_eq!(editor.scenes[0].rules.rules[0].priority, 19);
    assert!(!commands::can_undo(&editor));
}

#[test]
fn visiting_the_full_graph_leaves_a_divergent_draft_and_pristine_layout_alone() {
    let mut editor = pond();
    let scene = editor.active_scene.clone().unwrap();
    let mut draft = RuleGraph::from_rule_set(&editor.scenes[0].rules);
    draft.chains[0].priority += 42;
    editor_ui::set_rule_graph_for_scene(&mut editor, scene.clone(), draft.clone());
    editor_ui::clear_graph_layout_dirty(&mut editor);
    graph_state_mut(&mut editor).sub_view = Page::Graph;
    let ctx = egui::Context::default();
    let _ = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            crate::ui::panels::PanelSystem::render_scene_graph(ui, &mut editor, &[], None);
        });
    });
    let current = editor_ui::rule_graph_for_scene(&editor, &scene).unwrap();
    assert_eq!(current.chains[0].priority, draft.chains[0].priority);
    assert_eq!(current, &draft);
    assert!(!editor_ui::is_graph_layout_dirty(&editor));
    assert!(!commands::can_undo(&editor));
}

fn browser_frame(editor: &mut EditorUI, ctx: &egui::Context, events: Vec<egui::Event>) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(970., 680.),
        )),
        events,
        ..Default::default()
    };
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            crate::ui::panels::PanelSystem::render_scene_graph(ui, editor, &[], None);
        });
    });
}

#[test]
fn typing_a_flag_search_reveals_its_exact_action_even_on_an_already_selected_rule() {
    let mut editor = pond();
    let scene = editor.active_scene.clone().unwrap();
    let ctx = egui::Context::default();
    graph_state_mut(&mut editor).sub_view = Page::Rules;
    editor.rule_browser.view.selected = Some(Location::new(&scene, "splash_16", RulePart::Trigger));
    editor.rule_browser.focus_search = true;
    browser_frame(&mut editor, &ctx, vec![]);
    browser_frame(
        &mut editor,
        &ctx,
        vec![egui::Event::Text("write:retries".to_owned())],
    );
    assert_eq!(editor.rule_browser.view.query, "write:retries");
    let selection = editor.rule_browser.view.selected.as_ref().unwrap();
    assert_eq!(selection.id, "splash_16");
    assert_eq!(selection.part, RulePart::Action(0));
    browser_frame(
        &mut editor,
        &ctx,
        vec![egui::Event::Key {
            key: egui::Key::ArrowDown,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    assert_ne!(
        editor.rule_browser.view.selected.as_ref().unwrap().id,
        "splash_16"
    );
    assert!(!editor.scene_content_changed);
    assert!(!commands::can_undo(&editor));
}

#[test]
fn the_visible_rows_include_object_relationships_and_keep_the_inspector_pinned() {
    let mut editor = pond();
    editor.set_active_tab(CenterPanelTab::SceneViewport);
    editor.set_selection(Selection::Entity(16));
    open_subject(&mut editor, 16, Some((10, 2)));
    finish_navigation(&mut editor);
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(970., 680.),
        )),
        ..Default::default()
    };
    let output = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            crate::ui::panels::PanelSystem::render_scene_graph(ui, &mut editor, &[], None);
        });
    });
    let text = output
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Text(t) => Some(t.galley.text()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(
        text.iter().any(|s| s.starts_with("Reads · OnTileEnter")),
        "{text:?}"
    );
    assert!(text.iter().any(|s| s.starts_with("Writes · OnTileExit")));
    browser_frame(
        &mut editor,
        &ctx,
        vec![egui::Event::Key {
            key: egui::Key::ArrowDown,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );
    assert!(matches!(editor.selection, Some(Selection::Entity(16))));
}

#[test]
fn the_inspector_follows_the_focused_step_after_a_split_and_undo() {
    let mut editor = pond();
    let scene = editor.active_scene.clone().unwrap();
    let ctx = egui::Context::default();
    let rev = revision(&editor.scenes[0].rules);
    reveal_trace(
        &ctx,
        &mut editor,
        &scene,
        &rev,
        "splash_16",
        RulePart::Action(0),
        true,
    )
    .unwrap();
    let old = editor.selection.clone();
    assert!(!change_shared_tail(&mut editor));
    let change = editor.rule_browser.shared.take().unwrap();
    assert!(change.apply(&mut editor, Some("splash_16")));
    browser_frame(&mut editor, &ctx, vec![]);
    let graph = editor_ui::rule_graph_for_scene(&editor, &scene).unwrap();
    let new = Origins::build(&scene, graph)
        .node("splash_16", RulePart::Action(0))
        .unwrap();
    assert_eq!(
        editor.selection,
        Some(Selection::RuleGraphNode {
            scene_name: scene.clone(),
            node_key: format!("node:{new}")
        })
    );
    assert_ne!(editor.selection, old);
    assert!(commands::undo(&mut editor, None));
    browser_frame(&mut editor, &ctx, vec![]);
    assert_eq!(editor.selection, old);
}

#[test]
fn opening_a_flag_group_navigates_to_the_matching_action() {
    let mut editor = pond();
    let name = editor.active_scene.clone().unwrap();
    graph_state_mut(&mut editor).sub_view = Page::Rules;
    editor.rule_browser.view.filter = Some(overview::GroupFilter {
        scene: name,
        group: overview::Grouping::Flags,
        label: "Writes · retries".into(),
    });
    browser_frame(&mut editor, &egui::Context::default(), vec![]);
    assert_eq!(
        editor.rule_browser.view.selected.as_ref().unwrap().part,
        RulePart::Action(0)
    );
}

#[test]
fn shared_graph_review_directs_linked_rules_to_their_instance_settings() {
    use crate::{
        editor_services::{
            behavior::Blueprint,
            behaviors::{self, Edit},
        },
        project::ProjectManager,
    };
    let mut editor = pond();
    let dir = crate::test_support::example("StarfallFerry");
    let mut manager = ProjectManager::new();
    manager.open_project(dir.path().to_owned()).unwrap();
    let p = manager.current_project.as_ref().unwrap();
    editor.project.session = Some(p.session);
    let room = &editor.scenes[0];
    let mut recipe = Blueprint::capture(room, &[16], behaviors::grid(p, room).unwrap()).unwrap();
    recipe.name = "Sinking Pad".into();
    behaviors::preview(&editor, p, Edit::Extract(Box::new(recipe)))
        .unwrap()
        .apply(&mut editor, p)
        .unwrap();
    let history = editor.command_history.undo_len();
    assert!(!change_shared_tail(&mut editor));
    let ctx = egui::Context::default();
    let mut labels = Vec::new();
    for _ in 0..2 {
        let out = ctx.run(Default::default(), |ctx| {
            shortcuts(ctx, &mut editor);
        });
        labels = out
            .shapes
            .into_iter()
            .filter_map(|s| match s.shape {
                egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .collect();
    }
    assert!(
        labels
            .iter()
            .any(|t| t.contains("splash_16") && t.contains("Settings")),
        "{labels:?}"
    );
    assert!(labels.iter().any(|t| t.starts_with("Only splash_17")));
    assert!(!labels
        .iter()
        .any(|t| t.starts_with("Change all") || t == "Only splash_16"));
    assert_eq!(editor.command_history.undo_len(), history);
}
