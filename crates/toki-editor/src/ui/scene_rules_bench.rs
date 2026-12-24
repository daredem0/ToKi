use super::{
    editor_ui::{CenterPanelTab, SceneEditorSubView},
    panels::PanelSystem,
    EditorUI,
};
use std::time::Instant;

fn make_scene(count: usize) -> toki_core::Scene {
    let mut scene: toki_core::Scene = serde_json::from_str(include_str!(
        "../../../../example_project/StarfallFerry/scenes/10_LastCrossing.json"
    ))
    .unwrap();
    let sample = scene.rules.clone();
    while scene.rules.rules.len() < count {
        let i = scene.rules.rules.len();
        let mut rule = sample.rules[i % sample.rules.len()].clone();
        rule.id = format!("copy_{i}_{}", rule.id);
        scene.rules.rules.push(rule);
    }
    scene
}

#[derive(PartialEq)]
enum Input {
    Idle,
    Scroll,
    Search,
}

fn frame(editor: &mut EditorUI, ctx: &egui::Context, event: Input) -> f64 {
    let start = Instant::now();
    let mut input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(970., 680.),
        )),
        ..Default::default()
    };
    if event == Input::Search {
        ctx.memory_mut(|m| m.request_focus(egui::Id::new("rule_search")));
        input
            .events
            .push(egui::Event::Text("write:retries".to_owned()));
    }
    if event == Input::Scroll {
        input
            .events
            .push(egui::Event::PointerMoved(egui::pos2(105., 294.)));
        input.events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0., -180.),
            modifiers: Default::default(),
        });
    }
    let output = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            PanelSystem::render_scene_graph(ui, editor, &[], None);
        });
    });
    if event == Input::Search {
        // Require an actual query and a revealed action, even in a timing run.
        assert!(output
            .shapes
            .iter()
            .any(|s| matches!(&s.shape, egui::Shape::Text(t)
            if t.galley.text().starts_with("IncrementFlag(retries"))));
    }
    std::hint::black_box(ctx.tessellate(output.shapes, output.pixels_per_point));
    start.elapsed().as_secs_f64() * 1000.
}
#[test]
#[ignore = "manual headless UI timings"]
fn measure_scene_rules() {
    for n in [80, 500, 2000] {
        let mut editor = EditorUI::new();
        editor.load_scenes_from_project(vec![make_scene(n)]);
        editor.set_active_tab(CenterPanelTab::SceneGraph);
        editor.rule_graph_context_mut().graph.sub_view = SceneEditorSubView::Rules;
        let ctx = egui::Context::default();
        let open = frame(&mut editor, &ctx, Input::Idle);
        let idle = frame(&mut editor, &ctx, Input::Idle);
        let scroll = frame(&mut editor, &ctx, Input::Scroll);
        let search = frame(&mut editor, &ctx, Input::Search);
        println!("rules={n}, open={open:.2} ms, idle={idle:.2} ms, scroll={scroll:.2} ms, search={search:.2} ms");
    }
}

#[test]
fn the_rule_list_can_be_browsed_without_materializing_or_publishing_a_graph() {
    let mut editor = EditorUI::new();
    editor.load_scenes_from_project(vec![make_scene(80)]);
    editor.set_active_tab(CenterPanelTab::SceneGraph);
    editor.rule_graph_context_mut().graph.sub_view = SceneEditorSubView::Rules;
    let ctx = egui::Context::default();
    let before = editor.scenes[0].rules.clone();
    frame(&mut editor, &ctx, Input::Idle);
    frame(&mut editor, &ctx, Input::Scroll);
    assert_eq!(editor.scenes[0].rules, before);
    assert!(editor
        .rule_graph_context_mut()
        .graph
        .rule_graphs_by_scene
        .is_empty());
    assert!(!editor.scene_content_changed);
    assert!(!crate::editor_services::commands::can_undo(&editor));
}
