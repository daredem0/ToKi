//! Only the transient focused projection can wrap onto further rows. A title
//! has a minimum font size, so node widths cannot be scaled from a fixed box.
use super::{PanelSystem, RuleGraph};
use crate::ui::graph_canvas::{graph_canvas_node_size, measured_title_width, GraphCanvasState};
use egui::{Ui, Vec2};

pub(super) fn arrange(
    ui: &Ui,
    graph: &mut RuleGraph,
    camera: &mut GraphCanvasState,
    wrap: bool,
    fit: bool,
) {
    graph.apply_auto_layout_positions();
    graph
        .nodes
        .sort_by(|a, b| a.position[0].total_cmp(&b.position[0]));
    let titles = graph
        .nodes
        .iter()
        .map(|n| PanelSystem::node_title(&n.kind))
        .collect::<Vec<_>>();
    let size = ui
        .available_rect_before_wrap()
        .intersect(ui.clip_rect())
        .size();
    let width = if wrap { size.x * 0.87 } else { f32::INFINITY };
    let measure = |zoom| Layout::measure(ui, &titles, width, zoom);
    let mut layout = measure(camera.zoom);
    if fit {
        for zoom in [
            1., 0.9, 0.8, 0.75, 0.7, 0.65, 0.6, 0.55, 0.5, 0.45, 0.4, 0.35,
        ] {
            layout = measure(zoom);
            camera.zoom = zoom;
            if layout.size.x + 24. <= size.x && layout.size.y + 24. <= size.y {
                break;
            }
        }
        let pan = (size - layout.size) * 0.5;
        camera.pan = [pan.x, pan.y];
    }
    for (node, center) in graph.nodes.iter_mut().zip(layout.centers) {
        let position = center / camera.zoom;
        node.position = [position.x, position.y];
    }
}

struct Layout {
    centers: Vec<Vec2>,
    size: Vec2,
}

impl Layout {
    fn measure(ui: &Ui, titles: &[String], limit: f32, zoom: f32) -> Self {
        let height = graph_canvas_node_size(1, zoom).y;
        let mut centers = Vec::with_capacity(titles.len());
        let mut size = Vec2::ZERO;
        let mut start = Vec2::ZERO;
        for title in titles {
            let width = measured_title_width(ui.painter(), title, zoom);
            if start.x > 0. && start.x + width > limit {
                // Leave room for the returning edge and its two handles.
                start.x = 0.;
                start.y += height * 2.15;
            }
            let node = egui::vec2(width, height);
            centers.push(start + node * 0.5);
            size = size.max(start + node);
            start.x += width + 36. * zoom;
        }
        Self { centers, size }
    }
}
