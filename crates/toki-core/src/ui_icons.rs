//! Resolve pixel artwork once for both the canvas and runtime. A row of
//! identical pixels becomes one quad in the existing ordered UI batch.
use crate::{
    assets::atlas::AtlasMeta,
    graphics::image::DecodedImage,
    indexed_presentation::{load_materialized_indexed_image, IndexedPresentationSettings},
    palette::Palette,
    project_assets::{
        discover_sprite_metadata, load_project_palettes, normalize_asset_name, ProjectAssetError,
    },
    ui::{UiBlock, UiComposition, UiImage, UiRect},
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone)]
struct Strip {
    x: u32,
    y: u32,
    width: u32,
    color: [u8; 4],
}

#[derive(Debug, Clone)]
struct Sheet {
    meta: AtlasMeta,
    texture: PathBuf,
    pixels: Option<Result<DecodedImage, String>>,
    strips: BTreeMap<String, Vec<Strip>>,
}

#[derive(Debug, Clone, Default)]
pub struct UiIconCache {
    sheets: BTreeMap<String, Sheet>,
    palettes: BTreeMap<String, Palette>,
    settings: IndexedPresentationSettings,
}

impl UiIconCache {
    pub fn from_project(
        project: &Path,
        palette: Option<String>,
    ) -> Result<Self, ProjectAssetError> {
        let mut sheets = BTreeMap::new();
        for path in discover_sprite_metadata(&project.join("assets/sprites"))?.sprite_atlas_paths {
            let Some(name) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let meta = AtlasMeta::load_from_file(&path)?;
            let texture = path.with_file_name(&meta.image);
            sheets.insert(
                name.to_owned(),
                Sheet {
                    meta,
                    texture,
                    pixels: None,
                    strips: BTreeMap::new(),
                },
            );
        }
        Ok(Self {
            sheets,
            palettes: load_project_palettes(project)?,
            settings: IndexedPresentationSettings {
                indexed_palette_override: palette,
                ..Default::default()
            },
        })
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.sheets.keys().map(String::as_str)
    }

    pub fn atlas(&self, name: &str) -> Option<&AtlasMeta> {
        self.sheets
            .get(normalize_asset_name(name))
            .map(|sheet| &sheet.meta)
    }

    fn strips(&mut self, icon: &UiImage) -> Result<&[Strip], String> {
        let sheet = if icon.atlas.is_empty() {
            let mut matching = self
                .sheets
                .values_mut()
                .filter(|s| s.meta.tiles.contains_key(&icon.tile));
            let only = matching.next().ok_or("tile not found")?;
            if matching.next().is_some() {
                return Err("select an atlas, this tile name is ambiguous".into());
            }
            only
        } else {
            self.sheets
                .get_mut(normalize_asset_name(&icon.atlas))
                .ok_or("atlas not found")?
        };
        let tile = sheet.meta.tiles.get(&icon.tile).ok_or("tile not found")?;
        let decoded = sheet
            .pixels
            .get_or_insert_with(|| {
                load_materialized_indexed_image(
                    &sheet.texture,
                    sheet.meta.color_mode,
                    &self.palettes,
                    &self.settings,
                    None,
                    sheet.meta.palette.as_deref(),
                    false,
                )
                .map(|p| p.image)
            })
            .as_ref()
            .map_err(Clone::clone)?;
        if !sheet.strips.contains_key(&icon.tile) {
            let runs = cut_tile(decoded, tile.position, sheet.meta.tile_size)?;
            sheet.strips.insert(icon.tile.clone(), runs);
        }
        Ok(&sheet.strips[&icon.tile])
    }

    /// Expand in logical coordinates, before either renderer applies the viewport transform.
    pub fn materialize(&mut self, composition: &mut UiComposition) -> Vec<String> {
        self.expand(composition, |color| color.map(|c| c as f32 / 255.))
    }

    /// The runtime draws quads into an sRGB surface. Decode RGB just like
    /// sampling the sprite texture does, leaving the alpha channel linear.
    pub fn materialize_linear(&mut self, composition: &mut UiComposition) -> Vec<String> {
        static CHANNEL: std::sync::LazyLock<[f32; 256]> = std::sync::LazyLock::new(|| {
            std::array::from_fn(|i| {
                let c = i as f32 / 255.;
                if c <= 0.04045 {
                    c / 12.92
                } else {
                    ((c + 0.055) / 1.055).powf(2.4)
                }
            })
        });
        self.expand(composition, |[r, g, b, a]| {
            [
                CHANNEL[r as usize],
                CHANNEL[g as usize],
                CHANNEL[b as usize],
                a as f32 / 255.,
            ]
        })
    }

    fn expand(
        &mut self,
        composition: &mut UiComposition,
        convert: impl Fn([u8; 4]) -> [f32; 4],
    ) -> Vec<String> {
        if !composition.blocks.iter().any(|b| b.image.is_some()) {
            return vec![];
        }
        let mut warnings = Vec::new();
        for block in std::mem::take(&mut composition.blocks) {
            let Some(icon) = &block.image else {
                composition.push(block);
                continue;
            };
            let runs = match self.strips(icon) {
                Ok(runs) => runs,
                Err(why) => {
                    warnings.push(format!(
                        "Widget {} · {}/{} · {why}",
                        icon.widget_id, icon.atlas, icon.tile
                    ));
                    continue;
                }
            };
            let scale = f32::from(icon.scale);
            composition.blocks.reserve(runs.len());
            for run in runs {
                composition.push(UiBlock {
                    rect: UiRect {
                        x: block.rect.x + run.x as f32 * scale,
                        y: block.rect.y + run.y as f32 * scale,
                        width: run.width as f32 * scale,
                        height: scale,
                    },
                    image: None,
                    fill_color: Some(convert(run.color)),
                    border_color: None,
                    border_thickness: 0.,
                    text: None,
                });
            }
        }
        warnings
    }
}

fn cut_tile(
    image: &DecodedImage,
    tile: glam::UVec2,
    size: glam::UVec2,
) -> Result<Vec<Strip>, String> {
    if size.min_element() == 0 || tile.x >= image.width / size.x || tile.y >= image.height / size.y
    {
        return Err("tile is outside the atlas texture".into());
    }
    let origin = tile * size;
    let mut runs = Vec::<Strip>::new();
    for y in 0..size.y {
        let start = 4 * ((origin.y + y) as usize * image.width as usize + origin.x as usize);
        let row = &image.data[start..start + size.x as usize * 4];
        let (pixels, _) = row.as_chunks::<4>();
        for (x, &pixel) in pixels.iter().enumerate() {
            if pixel[3] == 0 {
                continue;
            }
            let x = x as u32;
            if let Some(previous) = runs
                .last_mut()
                .filter(|r| r.y == y && r.x + r.width == x && r.color == pixel)
            {
                previous.width += 1;
            } else {
                runs.push(Strip {
                    x,
                    y,
                    width: 1,
                    color: pixel,
                });
            }
        }
    }
    Ok(runs)
}
