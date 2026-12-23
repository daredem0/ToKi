//! F4 visualizes the same boxes and range checks used by gameplay.
use crate::systems::{GameManager, RenderingSystem, ResourceManager};
use glam::{IVec2, UVec2};
use toki_core::{
    game::spatial::{self, Bounds, Geometry, DIRECTIONS},
    rules::{RangeArea, RuleAction, RuleCondition, RuleTarget},
    text::{TextAnchor, TextItem, TextStyle},
};

const CYAN: [f32; 4] = [0.2, 0.93, 1., 0.92];
const PEACH: [f32; 4] = [1., 0.58, 0.3, 0.95];
const GREEN: [f32; 4] = [0.4, 1., 0.4, 0.92];

fn outline(render: &mut RenderingSystem, (pos, size): Bounds, color: [f32; 4]) {
    render.add_debug_rect(
        pos.x as f32,
        pos.y as f32,
        size.x as f32,
        size.y as f32,
        color,
    );
}

fn ring(render: &mut RenderingSystem, c: IVec2, r: u32, color: [f32; 4]) {
    let count = (r.saturating_mul(2)).clamp(20, 96);
    for i in 0..count {
        let angle = std::f32::consts::TAU * i as f32 / count as f32;
        let p = c.as_vec2() + glam::Vec2::from_angle(angle) * r as f32;
        render.add_filled_debug_rect(p.x, p.y, 1., 1., color);
    }
}

pub(super) fn paint(game: &GameManager, resources: &ResourceManager, render: &mut RenderingSystem) {
    let state = &game.game_state;
    let em = state.world().entity_manager();
    let Some(player) = em.get_player() else {
        return;
    };
    let map = resources.get_tilemap();
    let hero = Geometry::new(player, map.tile_size);
    let resolve = |target: &RuleTarget| match target {
        RuleTarget::Entity(id) => em.get_entity(*id),
        RuleTarget::Player => Some(player),
        _ => None,
    };
    outline(
        render,
        ((hero.tile * map.tile_size).as_ivec2(), map.tile_size),
        [1., 1., 1., 0.75],
    );
    outline(render, hero.footprint, CYAN);
    for dir in DIRECTIONS {
        let hit = em.active_entities_iter().any(|id| {
            id != player.id
                && em.combat(id).is_some()
                && em.get_entity(id).is_some_and(|e| hero.hits(dir, e))
        });
        outline(render, hero.melee(dir), if hit { GREEN } else { PEACH });
    }
    let mut notes = vec![
        format!(
            "Center {}   tile {}   footprint {}   hit box {}",
            hero.center, hero.tile, hero.footprint.1, hero.effective.1
        ),
        "Orange swing · green hit · cyan reach · blue detection".into(),
    ];
    for id in em.active_entities_iter() {
        let Some(e) = em.get_entity(id) else { continue };
        if id != player.id && em.combat(id).is_none() && em.interaction(id).is_none() {
            continue;
        }
        let c = spatial::center(e);
        render.add_filled_debug_rect(c.x as f32 - 1., c.y as f32 - 1., 2., 2., CYAN);
        if let Some(ai) = em.ai(id).filter(|a| a.ai_config.detection_radius > 0) {
            ring(
                render,
                c,
                ai.ai_config.detection_radius,
                [0.45, 0.6, 1., 0.7],
            );
        }
    }
    let mut outlines = Vec::new();
    for rule in state
        .scene()
        .active_rules()
        .rules
        .iter()
        .filter(|r| r.enabled)
    {
        for check in &rule.conditions {
            let (origin, area) = match check {
                RuleCondition::WithinRange {
                    origin,
                    target,
                    area,
                    ..
                } => (
                    if *origin == RuleTarget::Player {
                        target
                    } else {
                        origin
                    },
                    *area,
                ),
                RuleCondition::InteractionFocus { target, radius, .. } => {
                    (target, RangeArea::Circle { radius: *radius })
                }
                _ => continue,
            };
            let Some(actor) = resolve(origin).filter(|e| e.active) else {
                continue;
            };
            let c = spatial::center(actor);
            if outlines.contains(&(c, area)) {
                continue;
            }
            outlines.push((c, area));
            match area {
                RangeArea::Circle { radius } => ring(render, c, radius, CYAN),
                RangeArea::Rectangle {
                    half_width,
                    half_height,
                } => {
                    let half = UVec2::new(half_width, half_height).min(UVec2::splat(65535));
                    outline(render, (c - half.as_ivec2(), half * 2), CYAN);
                }
            }
        }
        for action in &rule.actions {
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
            let Some(actor) = resolve(target) else {
                continue;
            };
            let tile = IVec2::new(x, y).max(IVec2::ZERO).as_uvec2();
            let clear = spatial::landing_clear(
                actor,
                tile,
                map,
                &resources.tileset_resolver(),
                em.active_entities_iter().filter_map(|id| em.get_entity(id)),
            );
            if !clear {
                notes.push(format!("{} · blocked landing {tile}", rule.id));
            }
            outline(
                render,
                (spatial::landing_position(tile, map.tile_size), actor.size),
                if clear { GREEN } else { [1., 0.2, 0.2, 1.] },
            );
        }
    }
    let viewport = render.viewport_surface_size();
    let size = (viewport.x / 54.).clamp(9., 19.);
    let step = size + 4.;
    let bottom = viewport.y * 0.915;
    let rows = ((bottom * 0.4 / step) as usize).max(2);
    if notes.len() > rows {
        let hidden = notes.len() - rows + 1;
        notes.truncate(rows - 1);
        notes.push(format!("+ {hidden} more blocked landings"));
    }
    let top = (bottom - step * notes.len() as f32 - 8.).max(0.);
    render.add_filled_ui_shape(
        0.,
        top,
        viewport.x,
        bottom - top,
        [0.015, 0.022, 0.075, 0.91],
    );
    for (i, line) in notes.into_iter().enumerate() {
        render.add_viewport_text_item(
            TextItem::new_screen(
                line,
                glam::Vec2::new(6., top + 4. + i as f32 * step),
                TextStyle {
                    size_px: size,
                    ..Default::default()
                },
            )
            .with_anchor(TextAnchor::TopLeft)
            .with_layer(2),
        );
    }
}
