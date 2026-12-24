use crate::sprite_batch_order::OrderedDrawBatch;
use std::{borrow::Cow, collections::BTreeMap, path::PathBuf};
use toki_core::graphics::vertex::QuadVertex;
pub(crate) type TileDraw = OrderedDrawBatch<PathBuf>;

use glam::Mat4;
use wgpu::{Device, Queue, TextureFormat};

use crate::per_frame_lru::PerFrameLruCache;
use crate::pipelines::TextureSource;
use crate::{SceneTilemapBatch, TilemapPipeline};

pub(crate) struct TilemapBatchPrepContext<'a> {
    pub device: &'a Device,
    pub queue: &'a Queue,
    pub format: TextureFormat,
    pub projection: Mat4,
}

pub(crate) struct TilemapBatchPrepState<'a> {
    pub pipelines_by_texture: &'a mut PerFrameLruCache<PathBuf, TilemapPipeline>,
    pub tilemap_batches_below: &'a mut Vec<TileDraw>,
    pub tilemap_batches_above: &'a mut Vec<TileDraw>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PreparedTilemapBatch {
    pub texture_key: PathBuf,
    pub above_entities: bool,
}

pub(crate) fn prepared_tilemap_batch(batch: &SceneTilemapBatch) -> PreparedTilemapBatch {
    PreparedTilemapBatch {
        texture_key: tilemap_batch_texture_key(batch),
        above_entities: batch.above_entities,
    }
}

fn tilemap_batch_texture_key(batch: &SceneTilemapBatch) -> PathBuf {
    batch
        .texture_cache_key
        .clone()
        .map(PathBuf::from)
        .or_else(|| batch.texture_path.clone())
        .unwrap_or_default()
}

fn tilemap_batch_texture_source(batch: &SceneTilemapBatch) -> TextureSource<'_> {
    if let Some(image) = batch.texture_image.as_ref() {
        TextureSource::rgba8(image)
    } else if let Some(texture_path) = batch.texture_path.as_deref() {
        TextureSource::path(texture_path)
    } else {
        TextureSource::placeholder()
    }
}

pub(crate) fn prepare_tilemap_batches(
    context: TilemapBatchPrepContext<'_>,
    state: TilemapBatchPrepState<'_>,
    batches: &[SceneTilemapBatch],
) {
    state.pipelines_by_texture.begin_frame();
    state.tilemap_batches_below.clear();
    state.tilemap_batches_above.clear();

    // One atlas may span both sides of the sprite pass. Upload it once and
    // preserve each draw's original range, including nonadjacent repetitions.
    let mut uploads = BTreeMap::new();
    for batch in batches {
        let prepared = prepared_tilemap_batch(batch);
        let start = match uploads.entry(prepared.texture_key.clone()) {
            std::collections::btree_map::Entry::Vacant(slot) => {
                slot.insert((batch, Cow::<[QuadVertex]>::Borrowed(&batch.vertices)));
                0
            }
            std::collections::btree_map::Entry::Occupied(mut slot) => {
                let vertices = slot.get_mut().1.to_mut();
                let start = vertices.len();
                vertices.extend_from_slice(&batch.vertices);
                start
            }
        };
        let draws = if prepared.above_entities {
            &mut *state.tilemap_batches_above
        } else {
            &mut *state.tilemap_batches_below
        };
        draws.push(TileDraw {
            key: prepared.texture_key,
            start,
            count: batch.vertices.len(),
        });
    }

    for (key, (batch, vertices)) in uploads {
        let insert = state
            .pipelines_by_texture
            .get_or_try_insert_with(key.clone(), || {
                TilemapPipeline::new(
                    context.device,
                    context.queue,
                    context.format,
                    tilemap_batch_texture_source(batch),
                )
            });
        let Ok(Some(pipeline)) = insert else {
            if let Err(error) = insert {
                tracing::warn!(texture_key = %key.display(), "Skipping tilemap batch with failed texture pipeline creation: {error}");
            }
            continue;
        };
        pipeline.update_projection(context.queue, context.projection);
        pipeline.update_vertices(context.device, context.queue, &vertices);
    }

    state.pipelines_by_texture.evict_unused_lru();
}

pub(crate) fn render_tilemap_batches<'a>(
    render_pass: &mut wgpu::RenderPass<'a>,
    pipelines: &'a PerFrameLruCache<PathBuf, TilemapPipeline>,
    batches: &[TileDraw],
    lighting: Option<&'a crate::lighting::Resources>,
) {
    for draw in batches {
        if let Some(pipeline) = pipelines.get(&draw.key) {
            pipeline.render_range(
                render_pass,
                lighting,
                draw.start as u32..(draw.start + draw.count) as u32,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_batch(
        texture_path: Option<&str>,
        texture_image: Option<toki_core::graphics::image::DecodedImage>,
        texture_cache_key: Option<&str>,
        above_entities: bool,
    ) -> SceneTilemapBatch {
        SceneTilemapBatch {
            vertices: Vec::new(),
            texture_path: texture_path.map(PathBuf::from),
            texture_image,
            texture_cache_key: texture_cache_key.map(str::to_string),
            above_entities,
        }
    }

    #[test]
    fn prepared_tilemap_batch_prefers_explicit_cache_key() {
        let batch = make_batch(Some("atlas.png"), None, Some("recolored://swamp"), false);

        let prepared = prepared_tilemap_batch(&batch);

        assert_eq!(prepared.texture_key, PathBuf::from("recolored://swamp"));
        assert!(!prepared.above_entities);
    }

    #[test]
    fn prepared_tilemap_batch_falls_back_to_texture_path_then_placeholder() {
        let file_batch = make_batch(Some("terrain.png"), None, None, true);
        let placeholder_batch = make_batch(None, None, None, false);

        assert_eq!(
            prepared_tilemap_batch(&file_batch).texture_key,
            PathBuf::from("terrain.png")
        );
        assert_eq!(
            prepared_tilemap_batch(&placeholder_batch).texture_key,
            PathBuf::new()
        );
    }
}
