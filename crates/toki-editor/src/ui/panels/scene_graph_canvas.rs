use super::*;
use crate::rule_graph_ui::{
    rule_graph_action_summary, rule_graph_condition_summary, rule_graph_node_badge_color,
    rule_graph_node_kind_type, rule_graph_trigger_summary, RuleGraphSummaryStyle,
};
use crate::ui::graph_canvas::{
    render_graph_canvas, GraphCanvasAction, GraphCanvasBadge, GraphCanvasEdge, GraphCanvasNode,
    GraphCanvasNodeStyle, GraphCanvasPort, GraphCanvasState,
};

impl PanelSystem {
    pub(super) fn render_graph_canvas(
        ui: &mut egui::Ui,
        graph: &RuleGraph,
        node_badges: &HashMap<u64, String>,
        canvas_state: &mut GraphCanvasState,
        selected_node_id: Option<u64>,
        focus: Option<(u64, Option<egui::Rect>)>,
    ) -> Vec<GraphCanvasAction> {
        let (nodes, edges) = rule_graph_to_canvas(graph, node_badges, selected_node_id);
        let selected_str = selected_node_id.map(|id| id.to_string());
        if let Some((id, window)) = focus.filter(|(id, _)| Some(*id) == selected_node_id) {
            let key = id.to_string();
            if let Some(node) = nodes.iter().find(|node| node.id == key) {
                let canvas = ui.available_rect_before_wrap();
                let visible = canvas.intersect(ui.clip_rect());
                let size = crate::ui::graph_canvas::node_canvas_size(ui.painter(), node, 1.0);
                let offset = focus_position(visible, window, size) - canvas.min;
                canvas_state.zoom = 1.0;
                canvas_state.pan = [offset.x - node.position[0], offset.y - node.position[1]];
            }
        }
        render_graph_canvas(ui, canvas_state, &nodes, &edges, selected_str.as_deref())
    }
}

fn rule_graph_to_canvas(
    graph: &RuleGraph,
    node_badges: &HashMap<u64, String>,
    selected_node_id: Option<u64>,
) -> (Vec<GraphCanvasNode>, Vec<GraphCanvasEdge>) {
    let nodes = graph
        .nodes
        .iter()
        .map(|node| {
            let badge = node_badges
                .get(&node.id)
                .cloned()
                .unwrap_or_else(|| "?".to_string());
            let title = match &node.kind {
                RuleGraphNodeKind::Trigger(t) => {
                    rule_graph_trigger_summary(t.clone(), RuleGraphSummaryStyle::Compact)
                }
                RuleGraphNodeKind::Condition(c) => {
                    rule_graph_condition_summary(c, RuleGraphSummaryStyle::Compact)
                }
                RuleGraphNodeKind::Action(a) => {
                    rule_graph_action_summary(a, RuleGraphSummaryStyle::Compact)
                }
            };
            let (fill, stroke) = node_style_colors(&node.kind);
            GraphCanvasNode {
                id: node.id.to_string(),
                kind_label: rule_graph_node_kind_type(&node.kind).to_string(),
                title,
                summary: String::new(),
                position: node.position,
                badges: vec![GraphCanvasBadge {
                    label: badge,
                    color: rule_graph_node_badge_color(&node.kind),
                }],
                style: GraphCanvasNodeStyle { fill, stroke },
                output_ports: vec![GraphCanvasPort {
                    id: "next".to_string(),
                    label: "Next".to_string(),
                }],
            }
        })
        .collect();

    let edges = graph
        .edges
        .iter()
        .map(|edge| {
            let highlight =
                selected_node_id == Some(edge.from) || selected_node_id == Some(edge.to);
            GraphCanvasEdge {
                from_node_id: edge.from.to_string(),
                from_port_id: "next".to_string(),
                to_node_id: edge.to.to_string(),
                label: None,
                highlight,
            }
        })
        .collect();

    (nodes, edges)
}

fn node_style_colors(kind: &RuleGraphNodeKind) -> (egui::Color32, egui::Color32) {
    match kind {
        RuleGraphNodeKind::Trigger(_) => (
            egui::Color32::from_rgb(45, 122, 199),
            egui::Color32::from_rgb(140, 190, 245),
        ),
        RuleGraphNodeKind::Condition(_) => (
            egui::Color32::from_rgb(139, 92, 46),
            egui::Color32::from_rgb(214, 158, 106),
        ),
        RuleGraphNodeKind::Action(_) => (
            egui::Color32::from_rgb(58, 140, 82),
            egui::Color32::from_rgb(133, 208, 154),
        ),
    }
}

#[test]
fn the_selected_condition_fits_beside_or_below_the_playtest_window() {
    use egui::{pos2, vec2, Rect};
    let size = vec2(256.0, 86.0);
    let viewport = Rect::from_min_max(pos2(258., 166.), pos2(896., 836.));
    for overlay in [
        Rect::from_min_max(pos2(16., 38.), pos2(539., 615.)),
        Rect::from_min_max(pos2(545., 85.), pos2(1060., 809.)),
        Rect::from_min_max(pos2(360., 300.), pos2(844., 800.)),
    ] {
        let center = focus_position(viewport, Some(overlay), size);
        let selected = Rect::from_center_size(center, size);
        assert!(viewport.contains_rect(selected), "{selected:?}");
        assert!(
            !selected.intersects(overlay),
            "{selected:?} covered by {overlay:?}"
        );
    }
    assert_eq!(focus_position(viewport, None, size), viewport.center());
}

/// Pick the space that fits the most of the selected node. This is a
/// one-shot pan, so the creator can still move or zoom the graph afterwards.
fn focus_position(
    viewport: egui::Rect,
    window: Option<egui::Rect>,
    size: egui::Vec2,
) -> egui::Pos2 {
    let Some(window) = window.filter(|w| w.intersects(viewport)) else {
        return viewport.center();
    };
    let covered = window.expand(8.).intersect(viewport);
    let regions = [
        viewport.with_max_x(covered.left()),
        viewport.with_min_x(covered.right()),
        viewport.with_max_y(covered.top()),
        viewport.with_min_y(covered.bottom()),
    ];
    let fit = |r: &egui::Rect| (r.width() / size.x).min(r.height() / size.y);
    regions
        .iter()
        .filter(|r| r.is_positive())
        .max_by(|a, b| fit(a).total_cmp(&fit(b)))
        .map_or_else(|| viewport.center(), |r| r.center())
}
