use std::path::PathBuf;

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
    pub tilemap_batches_below: &'a mut Vec<PathBuf>,
    pub tilemap_batches_above: &'a mut Vec<PathBuf>,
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

    for batch in batches {
        let prepared_batch = prepared_tilemap_batch(batch);
        let insert = state.pipelines_by_texture.get_or_try_insert_with(
            prepared_batch.texture_key.clone(),
            || {
                TilemapPipeline::new(
                    context.device,
                    context.queue,
                    context.format,
                    tilemap_batch_texture_source(batch),
                )
            },
        );
        let Ok(Some(pipeline)) = insert else {
            if let Err(error) = insert {
                tracing::warn!(
                    texture_key = %prepared_batch.texture_key.display(),
                    "Skipping tilemap batch with failed texture pipeline creation: {error}"
                );
            }
            continue;
        };
        pipeline.update_projection(context.queue, context.projection);
        pipeline.update_vertices(context.device, context.queue, &batch.vertices);
        if prepared_batch.above_entities {
            state.tilemap_batches_above.push(prepared_batch.texture_key);
        } else {
            state.tilemap_batches_below.push(prepared_batch.texture_key);
        }
    }

    state.pipelines_by_texture.evict_unused_lru();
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
