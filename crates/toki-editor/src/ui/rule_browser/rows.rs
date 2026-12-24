//! Clip each line independently so a long title never hides a relationship.
use egui::{Color32, Response, TextStyle, Ui, WidgetInfo, WidgetType};

pub(super) fn two_lines(
    ui: &mut Ui,
    title: &str,
    detail: &str,
    selected: bool,
    height: f32,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height),
        egui::Sense::click(),
    );
    response.widget_info(|| {
        WidgetInfo::selected(
            WidgetType::Button,
            ui.is_enabled(),
            selected,
            format!("{title}\n{detail}"),
        )
    });
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact_selectable(&response, selected);
        ui.painter().rect_filled(rect, 3., visuals.weak_bg_fill);
        let color = visuals.text_color();
        let secondary = if selected {
            color
        } else {
            ui.visuals().text_color()
        };
        let draw = |text: &str, style: TextStyle, color: Color32, offset: f32| {
            let font = style.resolve(ui.style());
            let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
            job.wrap = egui::text::TextWrapping::truncate_at_width((rect.width() - 16.).max(0.));
            let galley = ui.painter().layout_job(job);
            let start = rect.left_center() + egui::vec2(8., offset - galley.size().y * 0.5);
            ui.painter().galley(start, galley, color);
        };
        draw(title, TextStyle::Button, color, -8.);
        draw(detail, TextStyle::Body, secondary, 9.);
    }
    response.on_hover_text(format!("{title}\n{detail}"))
}
