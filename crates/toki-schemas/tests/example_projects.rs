//! Check the same project files that the runtime playthroughs load.
use jsonschema::JSONSchema;
use serde_json::Value;
use std::{collections::HashMap, fs, path::Path};

#[test]
fn game_examples_match_the_asset_schemas() {
    let schemas: HashMap<_, _> = toki_schemas::SCHEMA_FILES
        .into_iter()
        .map(|(name, source)| {
            let schema = serde_json::from_str(source).unwrap();
            (name, JSONSchema::compile(&schema).unwrap())
        })
        .collect();
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../example_project");
    for game in ["StarfallFerry", "Bellwake", "OneFareShort"] {
        for (dir, kind) in [
            ("scenes", "scene"),
            ("entities", "entity"),
            ("assets/tilemaps", "map"),
            ("assets/tilesets", "tileset"),
            ("assets/sprites", "atlas"),
            ("ui", "ui_layout"),
        ] {
            if dir == "ui" && !examples.join(game).join(dir).exists() {
                continue;
            }
            for entry in fs::read_dir(examples.join(game).join(dir)).unwrap() {
                let path = entry.unwrap().path();
                if path.extension().is_none_or(|ext| ext != "json") {
                    continue;
                }
                let doc: Value = serde_json::from_slice(&fs::read(&path).unwrap())
                    .unwrap_or_else(|err| panic!("{}: {err}", path.display()));
                let kind = match kind {
                    "atlas" if doc["sheet_type"] == "objects" => "object_sheet",
                    _ => kind,
                };
                if kind == "ui_layout" {
                    let loaded =
                        toki_core::project_assets::load_ui_layout_from_path(&path).unwrap();
                    let saved = serde_json::to_value(loaded).unwrap();
                    schemas[kind].validate(&saved).unwrap_or_else(|mut errors| {
                        panic!("Reopening {}: {}", path.display(), errors.next().unwrap())
                    });
                }
                schemas[kind].validate(&doc).unwrap_or_else(|mut errors| {
                    let err = errors.next().unwrap();
                    panic!("{} at {}: {err}", path.display(), err.instance_path);
                });
            }
        }
    }
}

#[test]
fn every_shipped_scene_round_trips_through_the_schema_and_game_reader() {
    use toki_core::project_assets::load_scene_from_path;
    let definition = serde_json::from_str(toki_schemas::SCENE_SCHEMA).unwrap();
    let schema = JSONSchema::compile(&definition).unwrap();
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../example_project");
    let temp = tempfile::tempdir().unwrap();
    let saved = temp.path().join("saved.json");
    for project in [
        "StarfallFerry",
        "Bellwake",
        "OneFareShort",
        "NewProject",
        "TestPalette",
    ] {
        let scenes = examples.join(project).join("scenes");
        let mut count = 0;
        for entry in fs::read_dir(scenes).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|ext| ext != "json") {
                continue;
            }
            let original: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            let scene = load_scene_from_path(&path).unwrap();
            let serialized = serde_json::to_value(&scene).unwrap();
            for doc in [&original, &serialized] {
                schema.validate(doc).unwrap_or_else(|mut errors| {
                    let err = errors.next().unwrap();
                    panic!("{} at {}: {err}", path.display(), err.instance_path);
                });
            }
            fs::write(&saved, serialized.to_string()).unwrap();
            let reopened = load_scene_from_path(&saved).unwrap();
            assert_eq!(
                serde_json::to_value(reopened).unwrap(),
                serialized,
                "{}",
                path.display()
            );
            count += 1;
        }
        assert!(count > 0, "No scenes in {project}");
    }
}
