//! Disposable projects and the same map, atlas and rules used by the game.
use crate::project::Project;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::{fs, path::Path};
use tempfile::{tempdir, TempDir};
use toki_core::{
    assets::{
        atlas::AtlasMeta,
        tilemap::TileMap,
        tileset::{TileSetAtlasSource, TileSetMeta, TileSetResolver},
    },
    game::GameSimulation,
    project_assets as assets,
    project_content::build_game_state_from_scene,
    GameState,
};

pub(crate) fn files_in(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn visit(root: &Path, dir: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                visit(root, &path, files);
            } else {
                files.insert(
                    path.strip_prefix(root).unwrap().to_owned(),
                    fs::read(path).unwrap(),
                );
            }
        }
    }
    let mut files = BTreeMap::new();
    visit(root, root, &mut files);
    files
}

pub(crate) fn example(name: &str) -> TempDir {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../example_project")
        .join(name);
    let dir = tempdir().unwrap();
    for (relative, bytes) in files_in(&source) {
        let path = dir.path().join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
    dir
}

pub(crate) fn run_scene(root: &Path, name: &str, player: &str) -> GameState {
    let scene = assets::load_scene_from_path(&assets::scene_file_path(root, name)).unwrap();
    let definition =
        assets::load_entity_definition_from_path(&root.join("entities").join(player)).unwrap();
    let mut state = build_game_state_from_scene(scene, [definition]).unwrap();
    let mut project = Project::new("example".into(), root.to_owned());
    project.load_metadata().unwrap();
    state.apply_flag_defaults(&project.metadata.runtime.flags.declarations);
    state
}

pub(crate) fn tick(
    root: &Path,
    name: &str,
    state: &mut GameState,
) -> toki_core::GameUpdateResult<toki_core::game::AudioEvent> {
    simulation_tick(root, name)(state)
}

pub(crate) fn simulation_tick(
    root: &Path,
    name: &str,
) -> impl Fn(&mut GameState) -> toki_core::GameUpdateResult<toki_core::game::AudioEvent> {
    let path = assets::tilemap_file_path(root, name);
    let map = TileMap::load_from_file(&path).unwrap();
    let path = assets::resolve_tilemap_tileset_path(root, &path, &map).unwrap();
    let tileset = TileSetMeta::load_from_file(&path).unwrap();
    let mut atlases = HashMap::new();
    for path in assets::resolve_tileset_atlas_paths(root, &path, &tileset) {
        let name = path.file_name().unwrap().to_str().unwrap().to_owned();
        let meta = AtlasMeta::load_from_file(&path).unwrap();
        atlases.insert(name.clone(), TileSetAtlasSource { name, meta, path });
    }
    assert!(!atlases.is_empty());
    move |state| {
        let resolver = TileSetResolver::new(&tileset, &atlases);
        GameSimulation::tick_fixed(state, map.size * map.tile_size, &map, &resolver)
    }
}

pub(crate) fn draw_panel(
    ctx: &egui::Context,
    events: Vec<egui::Event>,
    mut draw: impl FnMut(&mut egui::Ui),
) -> BTreeMap<String, egui::Pos2> {
    let input = egui::RawInput {
        events,
        ..Default::default()
    };
    let output = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, &mut draw);
    });
    let mut labels = BTreeMap::new();
    for clipped in output.shapes {
        if let egui::Shape::Text(text) = clipped.shape {
            // The same value can appear again in a read-only summary.
            labels
                .entry(text.galley.text().to_owned())
                .or_insert_with(|| text.visual_bounding_rect().center());
        }
    }
    labels
}

pub(crate) fn click_label(
    ctx: &egui::Context,
    label: &str,
    mut draw: impl FnMut(&mut egui::Ui),
) -> BTreeMap<String, egui::Pos2> {
    use egui::{Event, PointerButton};
    let labels = draw_panel(ctx, vec![], &mut draw);
    let pos = *labels
        .get(label)
        .unwrap_or_else(|| panic!("missing {label} in {:?}", labels.keys()));
    for pressed in [true, false] {
        draw_panel(
            ctx,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
            &mut draw,
        );
    }
    draw_panel(ctx, vec![], draw)
}
