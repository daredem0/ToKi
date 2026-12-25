//! Preview authored dialogue nodes at actual window sizes. The report uses
//! the same controller view, composition, viewport and font shaper as play.
use std::collections::BTreeMap;
use toki_core::{
    dialog::{DialogNodeKind, DialogTree},
    dialog_runtime::dialog_node_view,
    menu::{build_dialog_layout, compose_dialog_output, resolve_dialog_appearance},
    project_runtime::RuntimeSettings,
    ui::{runtime_ui_text_scale, UiRect},
    ui_layout::UiLayoutOutput,
    viewport::compute_layout_for_mode,
};
use toki_render::TextPreview;

#[derive(Debug)]
struct Issue {
    node: String,
    part: String,
    rect: UiRect,
}

struct Report {
    frames: BTreeMap<String, UiLayoutOutput>,
    issues: Vec<Issue>,
    widest_line: Option<String>,
    most_choices: Option<String>,
    widest_speaker: Option<String>,
    origin: glam::Vec2,
    viewport: glam::Vec2,
}

impl Report {
    fn build(
        renderer: &mut TextPreview,
        tree: &DialogTree,
        settings: &RuntimeSettings,
        size: glam::UVec2,
    ) -> Self {
        let display = &settings.display;
        let base = glam::uvec2(display.resolution_width, display.resolution_height);
        let layout = compute_layout_for_mode(size, base, display.viewport);
        let rect = layout.viewport_rect;
        let viewport = glam::vec2(rect.width, rect.height);
        let scale = runtime_ui_text_scale(layout.logical_viewport_size.as_vec2(), viewport);
        let appearance =
            resolve_dialog_appearance(&settings.ui.theme, &settings.dialog_theme_override)
                .scaled(scale);
        let mut report = Self {
            frames: BTreeMap::new(),
            issues: vec![],
            widest_line: None,
            most_choices: None,
            widest_speaker: None,
            origin: glam::vec2(rect.x, rect.y),
            viewport,
        };
        let (mut widest_line, mut widest_speaker, mut most) = (0., 0., 0);
        for node in &tree.nodes {
            if matches!(node.kind, DialogNodeKind::Branch { .. }) {
                continue;
            }
            let view = dialog_node_view(tree, node, 0);
            let layout = build_dialog_layout(&view, &appearance, viewport);
            let output = compose_dialog_output(&layout, &appearance);
            if let DialogNodeKind::Choice { choices, .. } = &node.kind {
                if choices.len() > most {
                    most = choices.len();
                    report.most_choices = Some(node.id.clone());
                }
            }
            let bounds = UiRect {
                x: 0.,
                y: 0.,
                width: viewport.x,
                height: viewport.y,
            };
            if !fits(layout.panel, bounds) {
                report.issues.push(Issue {
                    node: node.id.clone(),
                    part: "Panel".into(),
                    rect: layout.panel,
                });
            }
            // Each dialog contains the panel, speaker, body and optional rows.
            for (i, block) in output.composition.blocks.iter().enumerate().skip(1) {
                let Some(text) = &block.text else { continue };
                if text.content.is_empty() {
                    continue;
                }
                let mut item = text.to_text_item();
                let measured = renderer.measure(&item, viewport);
                let mut exceeds = !fits(measured, block.rect);
                if i <= 2 {
                    item.max_width = Some(1_000_000.);
                    let width = renderer.measure(&item, viewport).width;
                    if i == 1 && width > widest_speaker {
                        widest_speaker = width;
                        report.widest_speaker = Some(node.id.clone());
                    }
                    if i == 2 && width > widest_line {
                        widest_line = width;
                        report.widest_line = Some(node.id.clone());
                    }
                    exceeds |= i == 1 && width > block.rect.width;
                }
                if exceeds || !fits(measured, bounds) {
                    let part = match i {
                        1 => "Speaker".to_owned(),
                        2 => "Body".to_owned(),
                        _ => format!("Choice {}", i - 2),
                    };
                    report.issues.push(Issue {
                        node: node.id.clone(),
                        part,
                        rect: block.rect,
                    });
                }
            }
            report.frames.insert(node.id.clone(), output);
        }
        report
    }
    fn frame(&self, id: &str) -> Option<&UiLayoutOutput> {
        self.frames.get(id)
    }
}

fn fits(inner: UiRect, outer: UiRect) -> bool {
    inner.x >= outer.x - 0.5
        && inner.y >= outer.y - 0.5
        && inner.x + inner.width <= outer.x + outer.width + 0.5
        && inner.y + inner.height <= outer.y + outer.height + 0.5
}

use crate::ui::editor_ui::DialogEditorState;
use egui::{Color32, Stroke, StrokeKind, Ui};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

struct PreviewCache {
    root: PathBuf,
    fonts: TextPreview,
    tree: DialogTree,
    settings: RuntimeSettings,
    size: glam::UVec2,
    report: Report,
    text: Option<(String, egui::TextureHandle)>,
    font_errors: Vec<String>,
}

fn preview_size(window: glam::UVec2, available: egui::Vec2) -> egui::Vec2 {
    let size = egui::vec2(window.x as f32, window.y as f32);
    let scale = (available.x / size.x)
        .min(available.y / size.y)
        .clamp(0., 1.);
    (size * scale).min(available.max(egui::Vec2::ZERO))
}

impl PreviewCache {
    fn new(root: &Path, tree: &DialogTree, settings: &RuntimeSettings, size: glam::UVec2) -> Self {
        let mut fonts = TextPreview::new();
        let mut font_errors = Vec::new();
        for path in toki_core::fonts::find_font_files(&root.join("assets/fonts")) {
            if let Err(e) = fonts.load_font_file(&path) {
                font_errors.push(format!("{} · {e}", path.display()));
            }
        }
        let report = Report::build(&mut fonts, tree, settings, size);
        Self {
            root: root.to_owned(),
            fonts,
            report,
            tree: tree.clone(),
            settings: settings.clone(),
            size,
            text: None,
            font_errors,
        }
    }

    fn show(&mut self, ui: &mut Ui, state: &mut DialogEditorState) {
        let Some(first) = self.report.frames.keys().next() else {
            ui.label("Add a line, choice or ending to preview.");
            return;
        };
        let mut selected = state
            .selected_node_id
            .as_ref()
            .filter(|id| self.report.frames.contains_key(*id))
            .unwrap_or(first)
            .clone();
        let initial = selected.clone();
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("dialog_preview_node")
                .selected_text(&selected)
                .show_ui(ui, |ui| {
                    for id in self.report.frames.keys() {
                        ui.selectable_value(&mut selected, id.clone(), id);
                    }
                });
            for (text, node) in [
                ("Widest line", &self.report.widest_line),
                ("Most choices", &self.report.most_choices),
                ("Widest speaker", &self.report.widest_speaker),
            ] {
                if let Some(id) = node {
                    if ui.button(text).on_hover_text(id).clicked() {
                        selected = id.clone();
                    }
                }
            }
            if ui.button("Edit node").clicked() {
                state.select_dialog_node(selected.clone());
            }
        });
        for warning in &self.font_errors {
            ui.colored_label(ui.visuals().warn_fg_color, warning);
        }
        if self.report.issues.is_empty() {
            ui.small("All lines and choices fit this window.");
        } else {
            egui::ScrollArea::vertical()
                .id_salt("overflow_report")
                .max_height(90.)
                .show(ui, |ui| {
                    for issue in &self.report.issues {
                        let label = format!("{} · {} exceeds its bounds", issue.node, issue.part);
                        if ui
                            .link(egui::RichText::new(label).color(ui.visuals().warn_fg_color))
                            .clicked()
                        {
                            selected = issue.node.clone();
                            state.select_dialog_node(selected.clone());
                        }
                    }
                });
        }
        if initial != selected {
            state.select_dialog_node(selected.clone());
        }
        let Some(frame) = self.report.frame(&selected) else {
            return;
        };
        if self.text.as_ref().is_none_or(|(id, _)| id != &selected) {
            let mut image = egui::ColorImage::filled(
                [self.size.x as usize, self.size.y as usize],
                Color32::TRANSPARENT,
            );
            for text in frame
                .composition
                .blocks
                .iter()
                .filter_map(|b| b.text.as_ref())
                .filter(|t| !t.content.is_empty())
            {
                self.fonts
                    .draw(&text.to_text_item(), self.report.viewport, |x, y, color| {
                        let x = (x + self.report.origin.x.round() as i32) as usize;
                        let y = (y + self.report.origin.y.round() as i32) as usize;
                        if x < image.size[0] && y < image.size[1] && color[3] > 0 {
                            image[(x, y)] = Color32::from_rgba_unmultiplied(
                                color[0], color[1], color[2], color[3],
                            );
                        }
                    });
            }
            let texture =
                ui.ctx()
                    .load_texture("dialog_glyphs", image, egui::TextureOptions::NEAREST);
            self.text = Some((selected.clone(), texture));
        }
        let area = preview_size(self.size, ui.available_size());
        let scale = area.x / self.size.x as f32;
        let (screen, _) = ui.allocate_exact_size(area, egui::Sense::hover());
        let target = |bounds: UiRect| {
            egui::Rect::from_min_size(
                screen.min
                    + egui::vec2(
                        bounds.x + self.report.origin.x,
                        bounds.y + self.report.origin.y,
                    ) * scale,
                egui::vec2(bounds.width, bounds.height) * scale,
            )
        };
        let painter = ui.painter_at(screen);
        painter.rect_filled(screen, 0., Color32::BLACK);
        painter.rect_filled(
            target(UiRect {
                x: 0.,
                y: 0.,
                width: self.report.viewport.x,
                height: self.report.viewport.y,
            }),
            0.,
            Color32::from_rgb(41, 53, 70),
        );
        for block in &frame.composition.blocks {
            if let Some(fill) = block.fill_color {
                painter.rect_filled(target(block.rect), 0., linear_rgba(fill));
            }
            if let Some(border) = block.border_color {
                painter.rect_stroke(
                    target(block.rect),
                    0.,
                    Stroke::new(block.border_thickness.max(1.) * scale, linear_rgba(border)),
                    StrokeKind::Inside,
                );
            }
        }
        if let Some((_, texture)) = &self.text {
            painter.image(
                texture.id(),
                screen,
                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
                Color32::WHITE,
            );
        }
        for issue in self.report.issues.iter().filter(|i| i.node == selected) {
            painter.rect_stroke(
                target(issue.rect),
                0.,
                Stroke::new(1.5_f32, ui.visuals().error_fg_color),
                StrokeKind::Inside,
            );
        }
    }
}

fn linear_rgba([r, g, b, a]: [f32; 4]) -> Color32 {
    egui::Rgba::from_rgba_unmultiplied(r, g, b, a).into()
}

pub(super) fn show(
    ui: &mut Ui,
    state: &mut DialogEditorState,
    tree: &DialogTree,
    root: &Path,
    settings: &RuntimeSettings,
) {
    let id = egui::Id::new("dialog_inspection");
    let mut open = ui.ctx().data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    ui.toggle_value(&mut open, "Preview dialogue");
    if open {
        let mut size = ui
            .ctx()
            .data(|d| d.get_temp::<glam::UVec2>(id))
            .unwrap_or(glam::uvec2(640, 480));
        egui::Window::new("Dialogue preview")
            .open(&mut open)
            .default_width(664.)
            .default_height(570.)
            .min_size(egui::vec2(320., 310.))
            .show(ui.ctx(), |ui| {
                ui.horizontal_wrapped(|ui| {
                    for dimensions in [glam::uvec2(640, 480), glam::uvec2(960, 720)] {
                        ui.selectable_value(
                            &mut size,
                            dimensions,
                            format!("{} × {}", dimensions.x, dimensions.y),
                        );
                    }
                    ui.label("Window");
                    ui.add(egui::DragValue::new(&mut size.x).range(160..=3840));
                    ui.label("×");
                    ui.add(egui::DragValue::new(&mut size.y).range(144..=2160));
                });
                let cache = ui.ctx().data_mut(|d| {
                    d.get_temp_mut_or_default::<Arc<Mutex<Option<PreviewCache>>>>(id)
                        .clone()
                });
                let mut slot = cache.lock().unwrap_or_else(|e| e.into_inner());
                if slot.as_ref().is_none_or(|c| c.root != root) {
                    *slot = Some(PreviewCache::new(root, tree, settings, size));
                }
                if let Some(cache) = slot.as_mut() {
                    if cache.size != size || cache.tree != *tree || cache.settings != *settings {
                        cache.report = Report::build(&mut cache.fonts, tree, settings, size);
                        cache.tree = tree.clone();
                        cache.settings = settings.clone();
                        cache.size = size;
                        cache.text = None;
                    }
                    cache.show(ui, state);
                }
            });
        ui.ctx().data_mut(|d| d.insert_temp(id, size));
    }
    ui.ctx().data_mut(|d| d.insert_temp(id, open));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_whole_dialogue_is_visible_in_a_short_editor_window() {
        for window in [glam::uvec2(640, 480), glam::uvec2(960, 720)] {
            let available = egui::vec2(640., 368.);
            let area = preview_size(window, available);
            assert!(area.x <= available.x && area.y <= available.y);
            assert!((area.y - 368.).abs() < 0.01);
            assert!((area.x / area.y - 4. / 3.).abs() < 0.001);
        }
    }
    #[test]
    fn preview_scores_the_actual_speaker_and_choices_and_points_to_overflowing_nodes() {
        let mut renderer = TextPreview::new();
        let mut tree: DialogTree = serde_json::from_str(include_str!(
            "../../../../../example_project/Bellwake/dialogs/smith.json"
        ))
        .unwrap();
        let settings = toml::from_str::<toki_core::project_runtime::ProjectRuntimeMetadata>(
            include_str!("../../../../../example_project/Bellwake/project.toml"),
        )
        .unwrap()
        .runtime;
        let mut speaker = tree
            .nodes
            .iter()
            .find(|n| !matches!(n.kind, DialogNodeKind::Branch { .. }))
            .unwrap()
            .clone();
        speaker.id = "long_speaker".into();
        speaker.speaker_name = Some("The Archivist of the Tide ".repeat(20));
        tree.nodes.push(speaker);
        let mut body = tree.nodes.last().unwrap().clone();
        body.id = "long_line".into();
        body.speaker_name = None;
        body.kind = DialogNodeKind::End {
            body: "Waves break over the old pier. ".repeat(60),
            outcome_id: None,
        };
        tree.nodes.push(body);
        for size in [glam::uvec2(640, 480), glam::uvec2(960, 720)] {
            let report = Report::build(&mut renderer, &tree, &settings, size);
            assert_eq!(report.widest_speaker.as_deref(), Some("long_speaker"));
            assert_eq!(report.widest_line.as_deref(), Some("long_line"));
            assert!(report.most_choices.is_some());
            assert!(report
                .issues
                .iter()
                .any(|issue| issue.node == "long_speaker" && issue.part == "Speaker"));
            assert!(report
                .issues
                .iter()
                .any(|issue| issue.node == "long_line" && issue.part == "Body"));
            let frame = report.frame("offer").unwrap();
            assert!(frame.composition.blocks.iter().any(|block| block
                .text
                .as_ref()
                .is_some_and(|text| text.content == "Cancel")));
            assert!(report.frame("start").is_none(), "branches have no panel");
        }
    }

    #[test]
    fn preview_positions_bellwake_dialogue_at_both_play_sizes() {
        let tree: DialogTree = serde_json::from_str(include_str!(
            "../../../../../example_project/Bellwake/dialogs/opening.json"
        ))
        .unwrap();
        let settings = toml::from_str::<toki_core::project_runtime::ProjectRuntimeMetadata>(
            include_str!("../../../../../example_project/Bellwake/project.toml"),
        )
        .unwrap()
        .runtime;
        let mut renderer = TextPreview::new();
        for size in [glam::uvec2(640, 480), glam::uvec2(960, 720)] {
            let report = Report::build(&mut renderer, &tree, &settings, size);
            let start = report.frame("start").unwrap();
            assert!(report.issues.is_empty(), "{:?}", report.issues);
            let panel = start.composition.blocks[0].rect;
            assert_eq!(panel.center_x(), size.x as f32 * 0.5);
            assert_eq!(panel.y + panel.height, size.y as f32 - 8.);
            let mut ink = 0;
            let surface = size.as_vec2();
            for text in start
                .composition
                .blocks
                .iter()
                .filter_map(|b| b.text.as_ref())
            {
                renderer.draw(&text.to_text_item(), surface, |_, _, a| {
                    ink += usize::from(a[3] > 0)
                });
            }
            assert!(ink > 300);
        }
    }
}
