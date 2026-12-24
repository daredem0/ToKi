use crate::assets::atlas::AtlasMeta;
use crate::assets::tilemap::TileMap;
use crate::assets::tileset::TileSetResolver;
use crate::entity::{Entity, EntityId, EntityKind, EntityManager};
use crate::project_assets::normalize_asset_name;
use crate::sprite::SpriteFrame;
use crate::sprite_render::{
    SpriteRenderOrigin, SpriteRenderRequest, SpriteRenderSize, SpriteSortKey, SpriteVisualRef,
};
use std::collections::HashSet;

use super::{EntityHealthBar, GameState};

#[derive(Debug, Clone, PartialEq)]
pub struct GroundShadow {
    pub position: glam::Vec2,
    pub size: glam::Vec2,
    pub color: [f32; 4],
}

pub struct RenderQueryService<'a> {
    entity_manager: &'a EntityManager,
    player_id: Option<EntityId>,
    debug_collision_rendering: bool,
    player_lift: i32,
    hide_player: bool,
}

fn entity_shadow_visual(entity: &Entity) -> Option<SpriteVisualRef> {
    if let Some(controller) = &entity.rendering.animation_controller {
        let atlas_name: String = controller.current_atlas_name().ok()?;
        let tile_name: String = controller.current_tile_name().ok()?;
        let atlas_clean = normalize_asset_name(&atlas_name);
        let object_source = entity
            .rendering
            .static_object_render
            .as_ref()
            .filter(|r| normalize_asset_name(&r.sheet) == atlas_clean);
        return Some(if let Some(static_render) = object_source {
            SpriteVisualRef::ObjectSheetObject {
                sheet_name: static_render.sheet.clone(),
                object_name: tile_name,
            }
        } else {
            SpriteVisualRef::AtlasTile {
                atlas_name,
                tile_name,
            }
        });
    }
    entity
        .rendering
        .static_object_render
        .as_ref()
        .map(|static_render| SpriteVisualRef::ObjectSheetObject {
            sheet_name: static_render.sheet.clone(),
            object_name: static_render.object_name.clone(),
        })
}

impl<'a> RenderQueryService<'a> {
    pub fn new(
        entity_manager: &'a EntityManager,
        player_id: Option<EntityId>,
        debug_collision_rendering: bool,
    ) -> Self {
        Self {
            entity_manager,
            player_id,
            debug_collision_rendering,
            player_lift: 0,
            hide_player: false,
        }
    }

    pub fn for_game(game: &'a GameState) -> Self {
        let runtime = game.runtime();
        Self {
            hide_player: game.is_presenting(),
            player_lift: runtime.dodge.lift(runtime.controls),
            ..Self::new(
                game.world().entity_manager(),
                game.world().player_id(),
                runtime.debug_collision_rendering(),
            )
        }
    }

    pub fn entity_sprite_frame(
        &self,
        entity_id: EntityId,
        atlas: &AtlasMeta,
        texture_size: glam::UVec2,
    ) -> Option<SpriteFrame> {
        tracing::trace!(
            "Getting sprite frame for entity {} with texture size {}x{}",
            entity_id,
            texture_size.x,
            texture_size.y
        );

        if let Some(entity) = self.entity_manager.get_entity(entity_id) {
            tracing::trace!("Found entity {} for sprite frame lookup", entity_id);

            if let Some(animation_controller) = &entity.rendering.animation_controller {
                tracing::trace!("Entity {} has animation controller", entity_id);

                if let Ok(tile_name) = animation_controller.current_tile_name() {
                    tracing::trace!("Entity {} requesting tile: '{}'", entity_id, tile_name);

                    if let Some(uvs) = atlas.get_tile_uvs(&tile_name, texture_size) {
                        tracing::trace!(
                            "Found UVs for tile '{}': [{:.3}, {:.3}, {:.3}, {:.3}]",
                            tile_name,
                            uvs[0],
                            uvs[1],
                            uvs[2],
                            uvs[3]
                        );
                        return Some(SpriteFrame {
                            u0: uvs[0],
                            v0: uvs[1],
                            u1: uvs[2],
                            v1: uvs[3],
                        });
                    }

                    tracing::warn!(
                        "Tile '{}' not found in atlas for entity {}",
                        tile_name,
                        entity_id
                    );
                    tracing::trace!(
                        "Atlas contains tiles: {:?}",
                        atlas.tiles.keys().collect::<Vec<_>>()
                    );
                } else {
                    tracing::trace!(
                        "Entity {} animation controller failed to provide tile name",
                        entity_id
                    );
                }
            } else {
                tracing::trace!("Entity {} has no animation controller", entity_id);
            }
        } else {
            tracing::warn!("Entity {} not found when getting sprite frame", entity_id);
        }
        None
    }

    pub fn entity_current_atlas_name(&self, entity_id: EntityId) -> Option<String> {
        self.entity_manager
            .get_entity(entity_id)
            .and_then(|entity| entity.rendering.animation_controller.as_ref())
            .and_then(|controller| controller.current_atlas_name().ok())
    }

    pub fn entity_sprite_flip_x(&self, entity_id: EntityId) -> bool {
        self.entity_manager
            .get_entity(entity_id)
            .and_then(|entity| entity.rendering.animation_controller.as_ref())
            .map(|controller| GameState::animation_state_flip_x(controller.current_clip_state))
            .unwrap_or(false)
    }

    // Static decorations are deliberately inactive so simulation skips them.
    fn is_visible(&self, entity: &Entity) -> bool {
        entity.rendering.visible && !(self.hide_player && self.player_id == Some(entity.id))
    }

    fn visible_world_entities(&self) -> impl Iterator<Item = &Entity> {
        self.entity_manager
            .storage()
            .entities()
            .values()
            .filter(|entity| {
                self.is_visible(entity)
                    && (entity.active || entity.entity_kind == EntityKind::Decoration)
            })
    }

    pub fn renderable_entities(&self) -> Vec<(EntityId, glam::IVec2, glam::UVec2)> {
        let entity_count = self.entity_manager.storage().entities().len();
        let projectile_ids = self
            .entity_manager
            .storage()
            .components()
            .projectile_ids()
            .collect::<HashSet<_>>();
        tracing::trace!("Checking {} entities for renderability", entity_count);

        let renderable = self
            .visible_world_entities()
            .filter_map(|entity| {
                let entity_id = entity.id;
                let is_renderable = entity.rendering.animation_controller.is_some()
                    || entity.rendering.static_object_render.is_some()
                    || projectile_ids.contains(&entity_id);

                tracing::trace!(
                    "Entity {}: visible={}, is_renderable={}",
                    entity_id,
                    true,
                    is_renderable
                );

                if is_renderable {
                    tracing::trace!(
                        "Entity {} is renderable at ({}, {}) with size {}x{}",
                        entity_id,
                        entity.position.x,
                        entity.position.y,
                        entity.size.x,
                        entity.size.y
                    );
                    return Some((entity_id, entity.position, entity.size));
                }
                None
            })
            .collect::<Vec<_>>();

        tracing::trace!(
            "Found {} renderable entities out of {} entities",
            renderable.len(),
            entity_count
        );
        renderable
    }

    pub fn entity_health_bars(&self) -> Vec<EntityHealthBar> {
        self.entity_manager
            .active_entities()
            .iter()
            .filter_map(|&entity_id| {
                let entity = self.entity_manager.get_entity(entity_id)?;
                if !self.is_visible(entity) || !entity.active {
                    return None;
                }

                let combat = self.entity_manager.combat(entity_id)?;
                let current = combat.current_stat(crate::entity::HEALTH_STAT_ID)?;
                let max = combat
                    .base_stat(crate::entity::HEALTH_STAT_ID)
                    .or(Some(current))
                    .filter(|value| *value > 0)?;

                Some(EntityHealthBar {
                    entity_id,
                    position: entity.position,
                    size: entity.size,
                    current: current.clamp(0, max),
                    max,
                })
            })
            .collect()
    }

    pub fn entity_ground_shadows(&self) -> Vec<GroundShadow> {
        let projectile_ids = self
            .entity_manager
            .storage()
            .components()
            .projectile_ids()
            .collect::<HashSet<_>>();
        self.visible_world_entities()
            .filter_map(|entity| {
                let entity_id = entity.id;
                if !entity.rendering.has_shadow {
                    return None;
                }
                if projectile_ids.contains(&entity_id) {
                    return None;
                }
                if entity.rendering.animation_controller.is_none()
                    && entity.rendering.static_object_render.is_none()
                {
                    return None;
                }

                let (footprint_pos, footprint_size) = entity.footprint_world_bounds();
                let ground_origin = entity.resolved_ground_origin();
                let footprint_width = footprint_size.x.max(1) as f32;
                let footprint_height = footprint_size.y.max(1) as f32;
                let sprite_width = entity.size.x.max(1) as f32;
                let shadow_width = if footprint_width >= sprite_width * 0.9 {
                    (sprite_width * 0.8).round().max(4.0)
                } else {
                    (footprint_width + 4.0)
                        .max((sprite_width * 0.55).round())
                        .min((sprite_width * 0.8).round())
                        .round()
                        .max(4.0)
                };
                let shadow_height = (shadow_width * 0.25).round().clamp(2.0, 16.0);
                let shadow_x = ground_origin.x as f32 - shadow_width * 0.5;
                let shadow_y = footprint_pos.y as f32 + footprint_height - shadow_height;

                Some(GroundShadow {
                    position: glam::Vec2::new(shadow_x, shadow_y),
                    size: glam::Vec2::new(shadow_width, shadow_height),
                    color: [0.0, 0.0, 0.0, 0.28],
                })
            })
            .collect()
    }

    pub fn drop_shadow_sprite_requests(&self) -> Vec<SpriteRenderRequest> {
        let projectile_ids: HashSet<_> = self
            .entity_manager
            .storage()
            .components()
            .projectile_ids()
            .collect();
        let mut sequence = 0_u32;

        self.visible_world_entities()
            .filter_map(|entity| {
                let entity_id = entity.id;
                if !entity.rendering.has_drop_shadow {
                    return None;
                }
                if projectile_ids.contains(&entity_id) {
                    return None;
                }
                let visual = entity_shadow_visual(entity)?;
                let flip_x = entity
                    .rendering
                    .animation_controller
                    .as_ref()
                    .map(|c| GameState::animation_state_flip_x(c.current_clip_state))
                    .unwrap_or(false);
                let seq = sequence;
                sequence += 1;
                Some(SpriteRenderRequest {
                    origin: SpriteRenderOrigin::StaticEntity(entity_id),
                    sort_key: SpriteSortKey {
                        primary: entity.ground_contact_y(),
                        secondary: entity.rendering.render_layer - 1,
                        sequence: seq,
                    },
                    visual,
                    position: entity.position + glam::IVec2::new(2, 4),
                    size: SpriteRenderSize::Explicit(entity.size),
                    palette_override: None,
                    flip_x,
                })
            })
            .collect()
    }

    pub fn sprite_render_requests(&self) -> Vec<SpriteRenderRequest> {
        let mut requests = Vec::new();
        let mut animated_sequence = 0_u32;
        let mut static_sequence = 0_u32;
        let mut projectile_sequence = 0_u32;

        for entity in self.visible_world_entities() {
            let entity_id = entity.id;
            if let Some(animation_controller) = &entity.rendering.animation_controller {
                let Ok(atlas_name) = animation_controller.current_atlas_name() else {
                    continue;
                };
                let Ok(tile_name) = animation_controller.current_tile_name() else {
                    continue;
                };
                let atlas_name_clean = normalize_asset_name(&atlas_name);
                let object_sheet_source = entity
                    .rendering
                    .static_object_render
                    .as_ref()
                    .filter(|render| normalize_asset_name(&render.sheet) == atlas_name_clean);

                requests.push(SpriteRenderRequest {
                    origin: SpriteRenderOrigin::AnimatedEntity(entity_id),
                    sort_key: SpriteSortKey {
                        primary: entity.ground_contact_y(),
                        secondary: entity.rendering.render_layer,
                        sequence: animated_sequence,
                    },
                    visual: if let Some(static_render) = object_sheet_source {
                        SpriteVisualRef::ObjectSheetObject {
                            sheet_name: static_render.sheet.clone(),
                            object_name: tile_name,
                        }
                    } else {
                        SpriteVisualRef::AtlasTile {
                            atlas_name,
                            tile_name,
                        }
                    },
                    position: if self.player_id == Some(entity_id) {
                        entity.position - glam::IVec2::Y * self.player_lift
                    } else {
                        entity.position
                    },
                    size: SpriteRenderSize::Explicit(entity.size),
                    palette_override: entity.rendering.palette_override.clone(),
                    flip_x: GameState::animation_state_flip_x(
                        animation_controller.current_clip_state,
                    ),
                });
                animated_sequence += 1;
                continue;
            }

            if let Some(static_render) = &entity.rendering.static_object_render {
                requests.push(SpriteRenderRequest {
                    origin: SpriteRenderOrigin::StaticEntity(entity_id),
                    sort_key: SpriteSortKey {
                        primary: entity.ground_contact_y(),
                        secondary: entity.rendering.render_layer,
                        sequence: static_sequence,
                    },
                    visual: SpriteVisualRef::ObjectSheetObject {
                        sheet_name: static_render.sheet.clone(),
                        object_name: static_render.object_name.clone(),
                    },
                    position: entity.position,
                    size: SpriteRenderSize::Explicit(entity.size),
                    palette_override: None,
                    flip_x: false,
                });
                static_sequence += 1;
                continue;
            }

            if let Some(projectile) = self
                .entity_manager
                .storage()
                .components()
                .projectile(entity_id)
            {
                requests.push(SpriteRenderRequest {
                    origin: SpriteRenderOrigin::Projectile(entity_id),
                    sort_key: SpriteSortKey {
                        primary: entity.ground_contact_y(),
                        secondary: entity.rendering.render_layer,
                        sequence: projectile_sequence,
                    },
                    visual: SpriteVisualRef::ObjectSheetObject {
                        sheet_name: projectile.sheet.clone(),
                        object_name: projectile.object_name.clone(),
                    },
                    position: entity.position,
                    size: SpriteRenderSize::Explicit(entity.size),
                    palette_override: None,
                    flip_x: false,
                });
                projectile_sequence += 1;
            }
        }

        requests
    }

    pub fn current_sprite_frame(
        &self,
        atlas: &AtlasMeta,
        texture_size: glam::UVec2,
    ) -> SpriteFrame {
        if let Some(player_id) = self.player_id {
            if let Some(frame) = self.entity_sprite_frame(player_id, atlas, texture_size) {
                return frame;
            }
        }

        SpriteFrame {
            u0: 0.0,
            v0: 0.0,
            u1: 0.25,
            v1: 1.0,
        }
    }

    pub fn player_position(&self) -> glam::IVec2 {
        self.player_id
            .and_then(|player_id| self.entity_manager.get_entity(player_id))
            .map(|player| player.position)
            .unwrap_or(glam::IVec2::ZERO)
    }

    pub fn entity_collision_boxes(&self) -> Vec<(glam::IVec2, glam::UVec2, bool)> {
        if !self.debug_collision_rendering {
            return Vec::new();
        }

        let mut boxes = Vec::new();
        for entity_id in self.entity_manager.entity_ids_iter() {
            if let Some(entity) = self.entity_manager.get_entity(entity_id) {
                if let Some(collision_box) = &entity.collision_box {
                    let (world_pos, size) = collision_box.world_bounds(entity.position);
                    boxes.push((world_pos, size, collision_box.trigger));
                }
            }
        }
        boxes
    }

    pub fn solid_tile_positions(
        &self,
        tilemap: &TileMap,
        tileset: &TileSetResolver<'_>,
    ) -> Vec<(u32, u32)> {
        if !self.debug_collision_rendering {
            return Vec::new();
        }

        let mut solid_tiles = Vec::new();
        for y in 0..tilemap.size.y {
            for x in 0..tilemap.size.x {
                if let Ok(is_solid) = tilemap.is_tile_solid_at(tileset, x, y) {
                    if is_solid {
                        solid_tiles.push((x, y));
                    }
                }
            }
        }
        solid_tiles
    }

    pub fn trigger_tile_positions(
        &self,
        tilemap: &TileMap,
        tileset: &TileSetResolver<'_>,
    ) -> Vec<(u32, u32)> {
        if !self.debug_collision_rendering {
            return Vec::new();
        }

        let mut trigger_tiles = Vec::new();
        for y in 0..tilemap.size.y {
            for x in 0..tilemap.size.x {
                if tileset.is_tile_trigger_at(tilemap, x, y).unwrap_or(false) {
                    trigger_tiles.push((x, y));
                }
            }
        }
        trigger_tiles
    }
}

#[cfg(test)]
mod tests {
    use super::{GroundShadow, RenderQueryService};
    use crate::entity::{
        CombatComponent, EntityFootprint, EntityGrounding, EntityManager, EntityRendering,
        EntityStats, OptionalEntityComponents, ProjectileState, StaticObjectRenderDef,
    };
    use crate::sprite_render::SpriteVisualRef;

    struct TestEntitySpec {
        entity_kind: crate::entity::EntityKind,
        position: glam::IVec2,
        size: glam::UVec2,
        rendering: EntityRendering,
        solid: bool,
        active: bool,
        components: OptionalEntityComponents,
    }

    fn spawn_test_entity(
        entity_manager: &mut EntityManager,
        spec: TestEntitySpec,
    ) -> crate::entity::EntityId {
        entity_manager.spawn_entity(
            spec.entity_kind,
            spec.position,
            spec.size,
            spec.rendering,
            spec.solid,
            spec.active,
            spec.components,
        )
    }

    #[test]
    fn health_bar_queries_filter_invisible_and_inactive_entities() {
        let mut entity_manager = EntityManager::new();
        let visible_id = spawn_test_entity(
            &mut entity_manager,
            TestEntitySpec {
                entity_kind: crate::entity::EntityKind::Npc,
                position: glam::IVec2::new(4, 8),
                size: glam::UVec2::new(16, 16),
                rendering: EntityRendering::default(),
                solid: true,
                active: true,
                components: OptionalEntityComponents {
                    combat: Some(CombatComponent {
                        health: Some(20),
                        stats: EntityStats::from_legacy_health(Some(20)),
                    }),
                    ..Default::default()
                },
            },
        );
        let hidden_id = spawn_test_entity(
            &mut entity_manager,
            TestEntitySpec {
                entity_kind: crate::entity::EntityKind::Npc,
                position: glam::IVec2::new(20, 8),
                size: glam::UVec2::new(16, 16),
                rendering: EntityRendering {
                    visible: false,
                    ..EntityRendering::default()
                },
                solid: true,
                active: true,
                components: OptionalEntityComponents {
                    combat: Some(CombatComponent {
                        health: Some(20),
                        stats: EntityStats::from_legacy_health(Some(20)),
                    }),
                    ..Default::default()
                },
            },
        );
        let inactive_id = spawn_test_entity(
            &mut entity_manager,
            TestEntitySpec {
                entity_kind: crate::entity::EntityKind::Npc,
                position: glam::IVec2::new(36, 8),
                size: glam::UVec2::new(16, 16),
                rendering: EntityRendering::default(),
                solid: true,
                active: false,
                components: OptionalEntityComponents {
                    combat: Some(CombatComponent {
                        health: Some(20),
                        stats: EntityStats::from_legacy_health(Some(20)),
                    }),
                    ..Default::default()
                },
            },
        );

        let facade = RenderQueryService::new(&entity_manager, None, false);
        let bars = facade.entity_health_bars();

        assert_eq!(bars.len(), 1);
        assert_eq!(bars[0].entity_id, visible_id);
        assert_ne!(bars[0].entity_id, hidden_id);
        assert_ne!(bars[0].entity_id, inactive_id);
    }

    #[test]
    fn ground_shadow_queries_filter_non_renderable_entities() {
        let mut entity_manager = EntityManager::new();
        spawn_test_entity(
            &mut entity_manager,
            TestEntitySpec {
                entity_kind: crate::entity::EntityKind::Npc,
                position: glam::IVec2::new(10, 20),
                size: glam::UVec2::new(16, 16),
                rendering: EntityRendering {
                    static_object_render: Some(StaticObjectRenderDef {
                        sheet: "objects".to_string(),
                        object_name: "crate".to_string(),
                    }),
                    ..EntityRendering::default()
                },
                solid: true,
                active: true,
                components: Default::default(),
            },
        );
        spawn_test_entity(
            &mut entity_manager,
            TestEntitySpec {
                entity_kind: crate::entity::EntityKind::Npc,
                position: glam::IVec2::new(30, 20),
                size: glam::UVec2::new(16, 16),
                rendering: EntityRendering {
                    static_object_render: Some(StaticObjectRenderDef {
                        sheet: "objects".to_string(),
                        object_name: "hidden".to_string(),
                    }),
                    visible: false,
                    ..EntityRendering::default()
                },
                solid: true,
                active: true,
                components: Default::default(),
            },
        );
        spawn_test_entity(
            &mut entity_manager,
            TestEntitySpec {
                entity_kind: crate::entity::EntityKind::Npc,
                position: glam::IVec2::new(50, 20),
                size: glam::UVec2::new(16, 16),
                rendering: EntityRendering {
                    static_object_render: Some(StaticObjectRenderDef {
                        sheet: "objects".to_string(),
                        object_name: "inactive".to_string(),
                    }),
                    has_shadow: true,
                    has_drop_shadow: true,
                    ..EntityRendering::default()
                },
                solid: true,
                active: false,
                components: Default::default(),
            },
        );
        let projectile_id = spawn_test_entity(
            &mut entity_manager,
            TestEntitySpec {
                entity_kind: crate::entity::EntityKind::Projectile,
                position: glam::IVec2::new(70, 20),
                size: glam::UVec2::new(8, 8),
                rendering: EntityRendering {
                    static_object_render: Some(StaticObjectRenderDef {
                        sheet: "objects".to_string(),
                        object_name: "bullet".to_string(),
                    }),
                    ..EntityRendering::default()
                },
                solid: true,
                active: true,
                components: Default::default(),
            },
        );
        entity_manager
            .storage_mut()
            .components_mut()
            .set_projectile(
                projectile_id,
                Some(ProjectileState {
                    impact_cue: None,
                    sheet: "objects".to_string(),
                    object_name: "bullet".to_string(),
                    size: [8, 8],
                    velocity: [1, 0],
                    remaining_ticks: 10,
                    damage: 1,
                    owner_id: None,
                    position_accumulator: [0.0, 0.0],
                    tick_accumulator: 0.0,
                }),
            );

        let facade = RenderQueryService::new(&entity_manager, None, false);
        let shadows = facade.entity_ground_shadows();

        assert_eq!(facade.renderable_entities().len(), 2);
        assert_eq!(facade.sprite_render_requests().len(), 2);
        assert!(facade.drop_shadow_sprite_requests().is_empty());
        assert_eq!(shadows.len(), 1);
    }

    #[test]
    fn ground_shadow_queries_project_flattened_shadow_at_entity_base() {
        let mut entity_manager = EntityManager::new();
        spawn_test_entity(
            &mut entity_manager,
            TestEntitySpec {
                entity_kind: crate::entity::EntityKind::Npc,
                position: glam::IVec2::new(10, 20),
                size: glam::UVec2::new(16, 16),
                rendering: EntityRendering {
                    static_object_render: Some(StaticObjectRenderDef {
                        sheet: "objects".to_string(),
                        object_name: "crate".to_string(),
                    }),
                    ..EntityRendering::default()
                },
                solid: true,
                active: true,
                components: Default::default(),
            },
        );

        let facade = RenderQueryService::new(&entity_manager, None, false);
        let shadows = facade.entity_ground_shadows();

        assert_eq!(
            shadows,
            vec![GroundShadow {
                position: glam::Vec2::new(11.5, 33.0),
                size: glam::Vec2::new(13.0, 3.0),
                color: [0.0, 0.0, 0.0, 0.28],
            }]
        );
    }

    #[test]
    fn ground_shadow_queries_follow_narrow_footprint_instead_of_full_sprite_width() {
        let mut entity_manager = EntityManager::new();
        spawn_test_entity(
            &mut entity_manager,
            TestEntitySpec {
                entity_kind: crate::entity::EntityKind::Npc,
                position: glam::IVec2::new(10, 20),
                size: glam::UVec2::new(32, 48),
                rendering: EntityRendering {
                    static_object_render: Some(StaticObjectRenderDef {
                        sheet: "objects".to_string(),
                        object_name: "tree".to_string(),
                    }),
                    grounding: EntityGrounding {
                        origin: Some([16, 47]),
                        footprint: Some(EntityFootprint::new([8, 40], [16, 8])),
                    },
                    ..EntityRendering::default()
                },
                solid: true,
                active: true,
                components: Default::default(),
            },
        );

        let facade = RenderQueryService::new(&entity_manager, None, false);
        let shadows = facade.entity_ground_shadows();

        assert_eq!(
            shadows,
            vec![GroundShadow {
                position: glam::Vec2::new(16.0, 63.0),
                size: glam::Vec2::new(20.0, 5.0),
                color: [0.0, 0.0, 0.0, 0.28],
            }]
        );
    }

    #[test]
    fn ground_shadow_queries_keep_small_footprint_entities_readable() {
        let mut entity_manager = EntityManager::new();
        spawn_test_entity(
            &mut entity_manager,
            TestEntitySpec {
                entity_kind: crate::entity::EntityKind::Npc,
                position: glam::IVec2::new(10, 20),
                size: glam::UVec2::new(16, 16),
                rendering: EntityRendering {
                    static_object_render: Some(StaticObjectRenderDef {
                        sheet: "objects".to_string(),
                        object_name: "player".to_string(),
                    }),
                    grounding: EntityGrounding {
                        origin: Some([8, 15]),
                        footprint: Some(EntityFootprint::new([4, 12], [8, 4])),
                    },
                    ..EntityRendering::default()
                },
                solid: true,
                active: true,
                components: Default::default(),
            },
        );

        let facade = RenderQueryService::new(&entity_manager, None, false);
        let shadows = facade.entity_ground_shadows();

        assert_eq!(
            shadows,
            vec![GroundShadow {
                position: glam::Vec2::new(12.0, 33.0),
                size: glam::Vec2::new(12.0, 3.0),
                color: [0.0, 0.0, 0.0, 0.28],
            }]
        );
    }

    #[test]
    fn sprite_render_requests_sort_entities_by_ground_contact_y() {
        let mut entity_manager = EntityManager::new();
        let lower_id = spawn_test_entity(
            &mut entity_manager,
            TestEntitySpec {
                entity_kind: crate::entity::EntityKind::Npc,
                position: glam::IVec2::new(0, 0),
                size: glam::UVec2::new(32, 48),
                rendering: EntityRendering {
                    static_object_render: Some(StaticObjectRenderDef {
                        sheet: "objects".to_string(),
                        object_name: "lower".to_string(),
                    }),
                    grounding: EntityGrounding {
                        origin: Some([16, 47]),
                        footprint: Some(EntityFootprint::new([8, 40], [16, 8])),
                    },
                    ..EntityRendering::default()
                },
                solid: true,
                active: true,
                components: Default::default(),
            },
        );
        let upper_id = spawn_test_entity(
            &mut entity_manager,
            TestEntitySpec {
                entity_kind: crate::entity::EntityKind::Npc,
                position: glam::IVec2::new(0, 24),
                size: glam::UVec2::new(32, 48),
                rendering: EntityRendering {
                    static_object_render: Some(StaticObjectRenderDef {
                        sheet: "objects".to_string(),
                        object_name: "upper".to_string(),
                    }),
                    grounding: EntityGrounding {
                        origin: Some([16, 47]),
                        footprint: Some(EntityFootprint::new([8, 40], [16, 8])),
                    },
                    ..EntityRendering::default()
                },
                solid: true,
                active: true,
                components: Default::default(),
            },
        );

        let facade = RenderQueryService::new(&entity_manager, None, false);
        let mut requests = facade.sprite_render_requests();
        crate::sprite_render::sort_sprite_render_requests(&mut requests);

        assert_eq!(requests.len(), 2);
        assert_eq!(
            requests[0].origin,
            crate::sprite_render::SpriteRenderOrigin::StaticEntity(lower_id)
        );
        assert_eq!(
            requests[1].origin,
            crate::sprite_render::SpriteRenderOrigin::StaticEntity(upper_id)
        );
        assert!(requests[0].sort_key.primary < requests[1].sort_key.primary);
    }

    #[test]
    fn sprite_render_requests_prefer_animation_when_entity_also_has_static_object_render() {
        let mut entity_manager = EntityManager::new();
        let mut controller = crate::animation::AnimationController::new();
        controller.add_clip(crate::animation::AnimationClip {
            state: crate::animation::AnimationState::Idle,
            atlas_name: "decor".to_string(),
            frame_tile_names: vec!["torch/idle_a".to_string()],
            frame_positions: None,
            frame_duration_ms: 120.0,
            frame_durations_ms: None,
            loop_mode: crate::animation::LoopMode::Loop,
        });
        controller.play(crate::animation::AnimationState::Idle);

        let entity_id = spawn_test_entity(
            &mut entity_manager,
            TestEntitySpec {
                entity_kind: crate::entity::EntityKind::Decoration,
                position: glam::IVec2::new(10, 20),
                size: glam::UVec2::new(16, 32),
                rendering: EntityRendering {
                    animation_controller: Some(controller),
                    static_object_render: Some(StaticObjectRenderDef {
                        sheet: "objects".to_string(),
                        object_name: "torch".to_string(),
                    }),
                    ..EntityRendering::default()
                },
                solid: true,
                active: true,
                components: Default::default(),
            },
        );

        let facade = RenderQueryService::new(&entity_manager, None, false);
        let requests = facade.sprite_render_requests();

        assert_eq!(requests.len(), 1);
        assert_eq!(
            requests[0].origin,
            crate::sprite_render::SpriteRenderOrigin::AnimatedEntity(entity_id)
        );
        assert_eq!(
            requests[0].visual,
            SpriteVisualRef::AtlasTile {
                atlas_name: "decor".to_string(),
                tile_name: "torch/idle_a".to_string(),
            }
        );
    }

    #[test]
    fn sprite_render_requests_use_object_sheet_visual_when_animation_source_matches_static_sheet() {
        let mut entity_manager = EntityManager::new();
        let mut controller = crate::animation::AnimationController::new();
        controller.add_clip(crate::animation::AnimationClip {
            state: crate::animation::AnimationState::Idle,
            atlas_name: "HouseM".to_string(),
            frame_tile_names: vec!["object_1".to_string()],
            frame_positions: None,
            frame_duration_ms: 120.0,
            frame_durations_ms: None,
            loop_mode: crate::animation::LoopMode::Loop,
        });
        controller.play(crate::animation::AnimationState::Idle);

        spawn_test_entity(
            &mut entity_manager,
            TestEntitySpec {
                entity_kind: crate::entity::EntityKind::Decoration,
                position: glam::IVec2::new(10, 20),
                size: glam::UVec2::new(64, 64),
                rendering: EntityRendering {
                    animation_controller: Some(controller),
                    static_object_render: Some(StaticObjectRenderDef {
                        sheet: "HouseM".to_string(),
                        object_name: "object_0".to_string(),
                    }),
                    ..EntityRendering::default()
                },
                solid: true,
                active: true,
                components: Default::default(),
            },
        );

        let facade = RenderQueryService::new(&entity_manager, None, false);
        let requests = facade.sprite_render_requests();

        assert_eq!(requests.len(), 1);
        assert_eq!(
            requests[0].visual,
            SpriteVisualRef::ObjectSheetObject {
                sheet_name: "HouseM".to_string(),
                object_name: "object_1".to_string(),
            }
        );
    }

    #[test]
    fn sprite_render_requests_use_object_sheet_visual_when_animation_source_has_json_suffix() {
        let mut entity_manager = EntityManager::new();
        let mut controller = crate::animation::AnimationController::new();
        controller.add_clip(crate::animation::AnimationClip {
            state: crate::animation::AnimationState::Idle,
            atlas_name: "HouseM.json".to_string(),
            frame_tile_names: vec!["object_1".to_string()],
            frame_positions: None,
            frame_duration_ms: 120.0,
            frame_durations_ms: None,
            loop_mode: crate::animation::LoopMode::Loop,
        });
        controller.play(crate::animation::AnimationState::Idle);

        spawn_test_entity(
            &mut entity_manager,
            TestEntitySpec {
                entity_kind: crate::entity::EntityKind::Decoration,
                position: glam::IVec2::new(10, 20),
                size: glam::UVec2::new(64, 64),
                rendering: EntityRendering {
                    animation_controller: Some(controller),
                    static_object_render: Some(StaticObjectRenderDef {
                        sheet: "HouseM".to_string(),
                        object_name: "object_0".to_string(),
                    }),
                    ..EntityRendering::default()
                },
                solid: true,
                active: true,
                components: Default::default(),
            },
        );

        let facade = RenderQueryService::new(&entity_manager, None, false);
        let requests = facade.sprite_render_requests();

        assert_eq!(requests.len(), 1);
        assert_eq!(
            requests[0].visual,
            SpriteVisualRef::ObjectSheetObject {
                sheet_name: "HouseM".to_string(),
                object_name: "object_1".to_string(),
            }
        );
    }
}
