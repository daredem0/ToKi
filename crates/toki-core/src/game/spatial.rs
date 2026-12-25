//! Pixel geometry shared by the simulator, editor and debug renderer.
pub use super::animation::FacingDirection;
use crate::{collision, entity::Entity, rules::RangeArea};
use glam::{IVec2, UVec2};

pub type Bounds = (IVec2, UVec2);

pub const DIRECTIONS: [FacingDirection; 4] = [
    FacingDirection::Up,
    FacingDirection::Down,
    FacingDirection::Left,
    FacingDirection::Right,
];

pub fn center(entity: &Entity) -> IVec2 {
    entity.position + entity.size.as_ivec2() / 2
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Geometry {
    pub center: IVec2,
    pub tile: UVec2,
    pub footprint: Bounds,
    pub effective: Bounds,
}
impl Geometry {
    pub fn new(entity: &Entity, tile_size: UVec2) -> Self {
        let center = center(entity);
        Self {
            center,
            tile: center.max(IVec2::ZERO).as_uvec2() / tile_size.max(UVec2::ONE),
            footprint: entity.footprint_world_bounds(),
            effective: entity.interaction_bounds(),
        }
    }
    pub fn melee(self, dir: FacingDirection) -> Bounds {
        melee_box(self.effective, dir)
    }
    pub fn hits(self, dir: FacingDirection, target: &Entity) -> bool {
        let (p, s) = self.melee(dir);
        let (q, t) = target.interaction_bounds();
        target.active && collision::aabb_overlap(p, s, q, t)
    }
}

pub fn melee_box((origin, size): Bounds, facing: FacingDirection) -> Bounds {
    facing.offset_bounds(origin, size, size.y.max(size.x) as i32)
}

pub fn square_distance(a: IVec2, b: IVec2) -> u128 {
    let dx = u128::from(a.x.abs_diff(b.x));
    let dy = u128::from(a.y.abs_diff(b.y));
    dx * dx + dy * dy
}

impl RangeArea {
    pub fn contains(self, a: IVec2, b: IVec2) -> bool {
        match self {
            Self::Circle { radius } => square_distance(a, b) <= u128::from(radius).pow(2),
            Self::Rectangle {
                half_width,
                half_height,
            } => a.x.abs_diff(b.x) <= half_width && a.y.abs_diff(b.y) <= half_height,
        }
    }
}

pub fn landing_position(tile: UVec2, step: UVec2) -> IVec2 {
    IVec2::new(
        tile.x.saturating_mul(step.x).min(i32::MAX as u32) as i32,
        tile.y.saturating_mul(step.y).min(i32::MAX as u32) as i32,
    )
}

pub fn landing_clear<'a>(
    entity: &Entity,
    tile: UVec2,
    map: &crate::assets::tilemap::TileMap,
    resolver: &crate::assets::tileset::TileSetResolver<'_>,
    others: impl IntoIterator<Item = &'a Entity>,
) -> bool {
    if tile.cmpge(map.size).any() {
        return false;
    }
    let pos = landing_position(tile, map.tile_size);
    let Some(box_) = &entity.collision_box else {
        return true;
    };
    if !collision::can_entity_move_to_position(entity, pos, map, resolver) {
        return false;
    }
    let (a, size) = box_.world_bounds(pos);
    !others.into_iter().any(|e| {
        if e.id == entity.id || !e.solid || !e.active {
            return false;
        }
        let (b, s) = e.interaction_bounds();
        collision::aabb_overlap(a, size, b, s)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distances_include_edges_but_touching_melee_boxes_miss() {
        let origin = IVec2::new(1, -2);
        let circle = RangeArea::Circle { radius: 5 };
        assert!(circle.contains(origin, IVec2::new(-2, 2)));
        assert!(!circle.contains(origin, IVec2::new(-3, 2)));
        let rectangle = RangeArea::Rectangle {
            half_width: 4,
            half_height: 3,
        };
        assert!(rectangle.contains(origin, IVec2::new(-3, 1)));
        assert!(!rectangle.contains(origin, IVec2::new(-3, 2)));
        assert!(!circle.contains(IVec2::MAX, IVec2::MIN));
        let (p, s) = melee_box((IVec2::ZERO, UVec2::splat(8)), FacingDirection::Right);
        assert!(collision::aabb_overlap(
            p,
            s,
            IVec2::new(15, 0),
            UVec2::splat(8)
        ));
        assert!(!collision::aabb_overlap(
            p,
            s,
            IVec2::new(16, 0),
            UVec2::splat(8)
        ));
    }
}
