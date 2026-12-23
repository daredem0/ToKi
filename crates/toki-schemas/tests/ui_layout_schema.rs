use serde_json::json;

mod common;
use common::{assert_invalid, assert_valid, compile_schema};

fn compile_ui_layout_schema() -> jsonschema::JSONSchema {
    compile_schema(toki_schemas::UI_LAYOUT_SCHEMA, "ui layout")
}

#[test]
fn ui_layout_schema_accepts_valid_layout_documents() {
    let schema = compile_ui_layout_schema();
    let doc = json!({
        "id": "hud",
        "title": "HUD",
        "startup_visible": true,
        "z_order": 5,
        "root": {
            "id": "root",
            "title": "Root",
            "layout": {
                "anchor": "stretch",
                "size": [320.0, 180.0]
            },
            "kind": {
                "kind": "grid_container",
                "columns": 2,
                "spacing": { "left": 4, "top": 4 }
            },
            "children": [
                {
                    "id": "health",
                    "title": "Health",
                    "kind": {
                        "kind": "progress_bar",
                        "value": {
                            "mode": "percent",
                            "percent": {
                                "kind": "expression",
                                "expression": "75"
                            }
                        }
                    }
                },
                {
                    "id": "inventory",
                    "title": "Inventory",
                    "kind": {
                        "kind": "scroll_list",
                        "collection": { "kind": "player_inventory" },
                        "row_height": 24,
                        "row_spacing": 4,
                        "row_template": {
                            "segments": [
                                { "kind": "item_id" },
                                { "kind": "literal", "text": " x" },
                                { "kind": "item_count" }
                            ]
                        }
                    }
                },
                {
                    "id": "label",
                    "title": "Coins",
                    "style": {
                        "typography": {
                            "font_family": "Monospace",
                            "font_size_px": 18,
                            "weight": "Bold",
                            "slant": "Italic",
                            "anchor": "Center"
                        }
                    },
                    "kind": {
                        "kind": "label",
                        "content": {
                            "segments": [
                                { "kind": "literal", "text": "Coins: " },
                                { "kind": "binding", "binding": {
                                    "kind": "value_path",
                                    "path": "flags.coins"
                                }}
                            ]
                        }
                    }
                }
            ]
        }
    });

    assert_valid(&schema, &doc);
}

#[test]
fn ui_layout_schema_rejects_invalid_layout_documents() {
    let schema = compile_ui_layout_schema();
    let invalid_docs = vec![
        json!({}),
        json!({"id": "", "root": {"id": "root"}}),
        json!({
            "id": "hud",
            "root": {
                "id": "",
                "kind": {"kind": "grid_container", "columns": 0, "spacing": {}}
            }
        }),
        json!({
            "id": "hud",
            "root": {
                "id": "root",
                "kind": {"kind": "image", "image_id": ""}
            }
        }),
        json!({
            "id": "hud",
            "root": {
                "id": "root",
                "kind": {
                    "kind": "progress_bar",
                    "value": {
                        "mode": "percent",
                        "percent": { "kind": "expression", "expression": "" }
                    }
                }
            }
        }),
    ];

    for doc in invalid_docs {
        assert_invalid(&schema, &doc);
    }
}

#[test]
fn atlas_icons_load_and_round_trip_through_the_runtime_reader() {
    use toki_core::project_assets::load_ui_layout_from_path;
    let schema = compile_ui_layout_schema();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vitals.json");
    for kind in [
        json!({"kind":"image","image_id":"relics/half"}),
        json!({"kind":"image","atlas":"relics","tile":"half","scale":2}),
        json!({"kind":"image","atlas":"relics","tile":"num","index":{"kind":"expression","expression":"min(10, player.inventory.Shell)"}}),
        json!({"kind":"icon_meter","atlas":"relics","full":"heart","partial":"half","empty":"empty","count":6,"units":2,"stride":15,"value":{"kind":"value_path","path":"player.health"}}),
        json!({"kind":"button","label":{"segments":[]}}),
        json!({"kind":"slider","value":{"mode":"percent","percent":{"kind":"expression","expression":"80"}},"step_percent":5,"show_value":true}),
    ] {
        let doc = json!({"id":"hud","root":{"id":"root","children":[{"id":"hearts","kind":kind}]}});
        std::fs::write(&path, doc.to_string()).unwrap();
        assert_valid(&schema, &doc);
        let loaded = load_ui_layout_from_path(&path).unwrap();
        assert_valid(&schema, &serde_json::to_value(&loaded).unwrap());
    }
}

#[test]
fn broken_icons_report_the_file_and_widget() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vitals.json");
    let schema = compile_ui_layout_schema();
    for kind in [
        json!({"kind":"image","atlas":"relics"}),
        json!({"kind":"image","atlas":"relics","tile":"","scale":0}),
        json!({"kind":"image","atlas":"relics","tile":"half","scale":1.5}),
        json!({"kind":"icon_meter","atlas":"relics","full":"heart","count":0,"units":1,"stride":15,"value":{"kind":"value_path","path":"player.health"}}),
    ] {
        let doc =
            json!({"id":"hud","root":{"id":"root","children":[{"id":"broken_heart","kind":kind}]}});
        std::fs::write(&path, doc.to_string()).unwrap();
        assert_invalid(&schema, &doc);
        let why = toki_core::project_assets::load_ui_layout_from_path(&path)
            .unwrap_err()
            .to_string();
        assert!(
            why.contains("broken_heart") && why.contains("vitals.json"),
            "{why}"
        );
    }
}

#[test]
fn scene_surface_actions_load_in_the_schema_and_game() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("room.json");
    let schema = compile_schema(toki_schemas::SCENE_SCHEMA, "scene");
    for action in [
        json!({"ShowUi":{"ui_id":"vitals"}}),
        json!({"HideUi":{"ui_id":"vitals"}}),
        json!({"UpdateUiBinding":{"ui_id":"vitals","binding_key":"charge","value":{"type":"int","value":2}}}),
    ] {
        let doc = json!({"name":"Room","maps":[],"entities":[],"rules":{"rules":[{"id":"welcome","trigger":"OnStart","conditions":[],"actions":[action]}]}});
        let mut invalid = doc.clone();
        if let Some(value) = invalid.pointer_mut("/rules/rules/0/actions/0/UpdateUiBinding/value") {
            *value = json!(2);
            assert_invalid(&schema, &invalid);
        }
        std::fs::write(&path, doc.to_string()).unwrap();
        let scene = toki_core::project_assets::load_scene_from_path(&path).unwrap();
        assert_valid(&schema, &doc);
        assert_valid(&schema, &serde_json::to_value(&scene).unwrap());
    }
}
