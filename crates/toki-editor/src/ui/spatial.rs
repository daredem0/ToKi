//! Visual editors for the shared pixel-space rules.
use super::EditorUI;
use crate::{editor_viewport::EditorViewportContext, scene::SceneViewport};
use egui::{Color32, Stroke, StrokeKind};
use glam::{IVec2, UVec2};
use std::sync::Arc;
use toki_core::{
    game::spatial::{self, Geometry, DIRECTIONS},
    rules::{InteractionMode, RangeArea, RuleAction, RuleCondition, RuleTarget},
    Scene,
};

#[derive(Clone)]
struct Choice {
    target: RuleTarget,
    name: String,
    center: IVec2,
}
type Choices = Arc<Vec<Choice>>;

pub fn refresh_targets(ctx: &egui::Context, editor: &EditorUI, viewport: Option<&SceneViewport>) {
    let scene = editor
        .active_scene
        .as_deref()
        .and_then(|s| editor.get_scene(s));
    let choices = scene
        .map(|s| {
            let mut list = s
                .entities()
                .iter()
                .map(|e| Choice {
                    target: RuleTarget::Entity(e.id),
                    name: format!("{} #{} · {}", e.category, e.id, e.position),
                    center: spatial::center(e),
                })
                .collect::<Vec<_>>();
            if let Some(player) =
                viewport.and_then(|v| v.game_state().world().entity_manager().get_player())
            {
                list.push(Choice {
                    target: RuleTarget::Player,
                    name: "Player".into(),
                    center: spatial::center(player),
                });
            }
            list
        })
        .unwrap_or_default();
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("range-targets"), Arc::new(choices)));
}

pub(super) fn sound_source(ui: &mut egui::Ui, target: &mut RuleTarget) {
    let choices = ui
        .ctx()
        .data(|d| d.get_temp::<Choices>(egui::Id::new("range-targets")))
        .unwrap_or_default();
    choose(ui, TargetPicker::SoundSource, target, &choices);
    if let RuleTarget::Entity(id) = target {
        ui.add(egui::DragValue::new(id).prefix("Entity #"));
    }
}

enum TargetPicker {
    SoundSource,
    Spatial(&'static str),
}

fn choose(ui: &mut egui::Ui, picker: TargetPicker, value: &mut RuleTarget, choices: &[Choice]) {
    let name = match picker {
        TargetPicker::SoundSource => "Source",
        TargetPicker::Spatial(label) => label,
    };
    let text = choices
        .iter()
        .find(|c| c.target == *value)
        .map(|c| c.name.clone())
        .unwrap_or_else(|| format!("{value:?}"));
    ui.horizontal_wrapped(|ui| {
        ui.label(name);
        egui::ComboBox::from_id_salt(name)
            .selected_text(text)
            .show_ui(ui, |ui| {
                for (key, label) in [
                    (RuleTarget::Player, "Player"),
                    (RuleTarget::TriggerSelf, "Trigger subject"),
                    (RuleTarget::TriggerOther, "Other participant"),
                ] {
                    ui.selectable_value(value, key, label);
                }
                if matches!(picker, TargetPicker::SoundSource) {
                    ui.selectable_value(value, RuleTarget::RuleOwner, "Rule owner");
                    ui.selectable_value(value, RuleTarget::Entity(1), "Entity by ID");
                }
                for c in choices.iter().filter(|c| c.target != RuleTarget::Player) {
                    ui.selectable_value(value, c.target, &c.name);
                }
            });
    });
}

pub fn edit_check(ui: &mut egui::Ui, condition: &mut RuleCondition) -> bool {
    let before = condition.clone();
    let choices = ui
        .ctx()
        .data(|d| d.get_temp::<Choices>(egui::Id::new("range-targets")))
        .unwrap_or_default();
    let point = |target| {
        choices
            .iter()
            .find(|c| c.target == target)
            .map(|c| c.center)
    };
    match condition {
        RuleCondition::WithinRange {
            origin,
            target,
            area,
            inside,
        } => {
            choose(ui, TargetPicker::Spatial("From"), origin, &choices);
            choose(ui, TargetPicker::Spatial("To"), target, &choices);
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(matches!(area, RangeArea::Circle { .. }), "Circle")
                    .clicked()
                {
                    *area = RangeArea::Circle { radius: 32 };
                }
                if ui
                    .selectable_label(matches!(area, RangeArea::Rectangle { .. }), "Rectangle")
                    .clicked()
                {
                    *area = RangeArea::Rectangle {
                        half_width: 24,
                        half_height: 12,
                    };
                }
            });
            match area {
                RangeArea::Circle { radius } => {
                    pixels(ui, "Radius", radius);
                }
                RangeArea::Rectangle {
                    half_width,
                    half_height,
                } => {
                    pixels(ui, "Horizontal reach", half_width);
                    pixels(ui, "Vertical reach", half_height);
                }
            }
            ui.horizontal(|ui| {
                ui.selectable_value(inside, true, "Inside");
                ui.selectable_value(inside, false, "Outside");
            });
            preview(ui, *area, point(*origin).zip(point(*target)));
        }
        RuleCondition::InteractionFocus {
            target,
            radius,
            mode,
            focused,
        } => {
            choose(ui, TargetPicker::Spatial("Character"), target, &choices);
            pixels(ui, "Maximum distance", radius);
            ui.horizontal_wrapped(|ui| {
                for (value, label) in [
                    (InteractionMode::Adjacent, "In reach"),
                    (InteractionMode::Overlap, "Overlap"),
                    (InteractionMode::InFront, "Facing"),
                ] {
                    ui.selectable_value(mode, value, label);
                }
            });
            ui.horizontal(|ui| {
                ui.selectable_value(focused, true, "Selected");
                ui.selectable_value(focused, false, "Not selected");
            });
            ui.small("Use the same settings on the prompt and the held E rule. The nearest active interactable wins. Equal distances favor the lower ID.");
            preview(
                ui,
                RangeArea::Circle { radius: *radius },
                point(RuleTarget::Player).zip(point(*target)),
            );
            ui.small("The interaction also checks the character’s reach and facing.");
        }
        _ => {}
    }
    *condition != before
}

fn pixels(ui: &mut egui::Ui, name: &str, n: &mut u32) {
    ui.horizontal(|ui| {
        ui.label(name);
        ui.add(egui::DragValue::new(n).range(0..=65535).suffix(" px"));
    });
}

fn preview(ui: &mut egui::Ui, area: RangeArea, positions: Option<(IVec2, IVec2)>) {
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width().min(300.), 106.),
        egui::Sense::hover(),
    );
    let painter = ui.painter_at(rect);
    let extent = match area {
        RangeArea::Circle { radius } => radius,
        RangeArea::Rectangle {
            half_width,
            half_height,
        } => half_width.max(half_height),
    };
    let delta = positions.map(|(a, b)| b - a);
    let max = delta
        .map_or(0, |p| p.abs().max_element() as u32)
        .max(extent)
        .max(1);
    let scale = 44. / max as f32;
    let color = Color32::from_rgb(95, 208, 240);
    painter.rect_filled(rect, 4., Color32::from_rgb(24, 33, 45));
    let stroke = Stroke::new(1.5_f32, color);
    match area {
        RangeArea::Circle { radius } => {
            painter.circle_stroke(rect.center(), radius as f32 * scale, stroke);
        }
        RangeArea::Rectangle {
            half_width,
            half_height,
        } => {
            let dimensions = egui::vec2(half_width as f32, half_height as f32) * 2. * scale;
            painter.rect_stroke(
                egui::Rect::from_center_size(rect.center(), dimensions),
                0.,
                stroke,
                StrokeKind::Middle,
            );
        }
    }
    painter.circle_filled(rect.center(), 3., Color32::WHITE);
    if let Some(d) = delta {
        let at = rect.center() + egui::vec2(d.x as f32, d.y as f32) * scale;
        let inside = area.contains(IVec2::ZERO, d);
        painter.line_segment([rect.center(), at], Stroke::new(1.0_f32, Color32::GRAY));
        painter.circle_filled(
            at,
            4.,
            if inside {
                Color32::LIGHT_GREEN
            } else {
                Color32::LIGHT_RED
            },
        );
        ui.small(format!(
            "Center offset {d} · {:.1}px · {}",
            d.as_vec2().length(),
            if inside { "inside" } else { "outside" }
        ));
    } else {
        ui.small("Select two scene objects to preview their center distance.");
    }
}

pub fn draw_scene(
    ui: &egui::Ui,
    editor: &EditorUI,
    viewport: &SceneViewport,
    view: &EditorViewportContext,
) {
    let Some(map) = viewport.tilemap() else {
        return;
    };
    let Some(scene) = editor
        .active_scene
        .as_deref()
        .and_then(|name| editor.get_scene(name))
    else {
        return;
    };
    let entities = viewport.game_state().world().entity_manager();
    let player = entities.get_player();
    let object = editor
        .selected_entity_ids()
        .first()
        .and_then(|&id| scene.entity(id))
        .or(player);
    let Some(object) = object else { return };
    let painter = ui.painter().with_clip_rect(view.display_rect());
    let geometry = Geometry::new(object, map.tile_size);
    let mut notes = vec![format!(
        "#{} · center {} · tile {}",
        object.id, geometry.center, geometry.tile
    )];
    let cyan = Color32::from_rgb(89, 231, 237);
    let yellow = Color32::from_rgb(251, 218, 101);
    let mark = |bounds: spatial::Bounds, color, label: &str| {
        let (p, size) = bounds;
        if let Some(rect) = view.bounds_to_screen(p, size) {
            painter.rect_stroke(rect, 0., Stroke::new(1.6_f32, color), StrokeKind::Inside);
            if !label.is_empty() {
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    label,
                    egui::FontId::proportional(11.),
                    color,
                );
            }
        }
    };
    mark(
        ((geometry.tile * map.tile_size).as_ivec2(), map.tile_size),
        Color32::LIGHT_GRAY,
        "",
    );
    mark(geometry.footprint, cyan, "");
    mark(geometry.effective, yellow, "");
    mark(
        (geometry.center - IVec2::ONE, UVec2::splat(2)),
        Color32::WHITE,
        "",
    );
    notes.push(format!(
        "Footprint {} at {} · effective {} at {}",
        geometry.footprint.1, geometry.footprint.0, geometry.effective.1, geometry.effective.0
    ));
    let source = player.unwrap_or(object);
    let attack = Geometry::new(source, map.tile_size);
    for dir in DIRECTIONS {
        let hit = source.id != object.id && attack.hits(dir, object);
        let color = if hit {
            Color32::LIGHT_GREEN
        } else {
            Color32::from_rgb(245, 141, 117)
        };
        mark(attack.melee(dir), color, &format!("{dir:?}"));
        if hit {
            notes.push(format!("{dir:?} swing overlaps #{}", object.id));
        }
    }
    if source.id != object.id {
        let d = geometry.center - attack.center;
        notes.push(format!(
            "From player · Δ {d} · {:.1}px. Touching edges miss.",
            d.as_vec2().length()
        ));
    }
    let at = |point: IVec2| view.bounds_to_screen(point, UVec2::ONE).map(|r| r.min);
    let circle = |point: IVec2, radius: u32, color| {
        if let Some(center) = at(point) {
            if let Some(pixel) = view.world_rect_to_screen_rect(UVec2::ZERO, UVec2::ONE) {
                painter.circle_stroke(
                    center,
                    radius as f32 * pixel.width(),
                    Stroke::new(1.3_f32, color),
                );
            }
        }
    };
    if let Some(ai) = entities
        .ai(object.id)
        .filter(|a| a.ai_config.detection_radius > 0)
    {
        circle(
            geometry.center,
            ai.ai_config.detection_radius,
            Color32::LIGHT_BLUE,
        );
        notes.push(format!(
            "AI detection · {}px",
            ai.ai_config.detection_radius
        ));
    }
    let resolve = |t: &RuleTarget| match t {
        RuleTarget::Entity(id) => scene.entity(*id),
        RuleTarget::Player => player,
        _ => None,
    };
    let mut ranges = Vec::new();
    for rule in &scene.rules.rules {
        for check in &rule.conditions {
            match check {
                RuleCondition::WithinRange {
                    origin,
                    target,
                    area,
                    ..
                } => {
                    if let Some((a, b)) = resolve(origin).zip(resolve(target)) {
                        if a.id == object.id || b.id == object.id {
                            ranges.push(*area);
                        }
                    }
                }
                RuleCondition::InteractionFocus { target, radius, .. }
                    if resolve(target).is_some_and(|e| e.id == object.id) =>
                {
                    ranges.push(RangeArea::Circle { radius: *radius })
                }
                _ => {}
            }
        }
    }
    ranges.dedup();
    for area in ranges {
        match area {
            RangeArea::Circle { radius } => circle(geometry.center, radius, cyan),
            RangeArea::Rectangle {
                half_width,
                half_height,
            } => {
                let half = UVec2::new(half_width, half_height).min(UVec2::splat(65535));
                mark((geometry.center - half.as_ivec2(), half * 2), cyan, "");
            }
        }
    }
    draw_landings(viewport, scene, &mut notes, &mark);
    for (i, line) in notes.iter().take(9).enumerate() {
        let pos = view.display_rect().min + egui::vec2(8., 8. + i as f32 * 19.);
        let text =
            painter.layout_no_wrap(line.clone(), egui::FontId::monospace(12.), Color32::WHITE);
        painter.rect_filled(
            egui::Rect::from_min_size(pos, text.size()).expand(2.),
            1.,
            Color32::BLACK.gamma_multiply(0.82),
        );
        painter.galley(pos, text, Color32::WHITE);
    }
}

fn draw_landings(
    viewport: &SceneViewport,
    scene: &Scene,
    notes: &mut Vec<String>,
    mark: &impl Fn(spatial::Bounds, Color32, &str),
) {
    let (Some(map), Some(resolver)) = (viewport.tilemap(), viewport.tileset_resolver()) else {
        return;
    };
    let em = viewport.game_state().world().entity_manager();
    for r in scene.rules.rules.iter().filter(|r| r.enabled) {
        for action in &r.actions {
            let RuleAction::TeleportEntity {
                target,
                tile_x,
                tile_y,
            } = action
            else {
                continue;
            };
            let Some((x, y)) = tile_x.as_literal().zip(tile_y.as_literal()) else {
                continue;
            };
            let Some(entity) = (match target {
                RuleTarget::Entity(id) => scene.entity(*id),
                RuleTarget::Player => em.get_player(),
                _ => None,
            }) else {
                continue;
            };
            let tile = IVec2::new(x, y).max(IVec2::ZERO).as_uvec2();
            let clear = spatial::landing_clear(entity, tile, map, &resolver, scene.entities());
            let status = if clear { "Landing" } else { "Blocked" };
            let pos = spatial::landing_position(tile, map.tile_size);
            mark(
                (pos, entity.size),
                if clear {
                    Color32::LIGHT_GREEN
                } else {
                    Color32::LIGHT_RED
                },
                status,
            );
            notes.push(format!("{} · {status} {tile}", r.id));
        }
    }
}
