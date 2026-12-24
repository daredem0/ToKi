use super::compile_scene_schema;
use crate::{project::ProjectAssets, validation::AssetValidator};
use serde_json::{json, Value};
use std::fs;
use toki_core::Scene;

fn validate(validator: &AssetValidator, scene: &Value) -> Result<(), String> {
    let dir = tempfile::tempdir().unwrap();
    let scenes = dir.path().join("scenes");
    fs::create_dir(&scenes).unwrap();
    fs::write(scenes.join("pond.json"), scene.to_string()).unwrap();
    let mut assets = ProjectAssets::new(dir.path().to_owned());
    assets.scan_assets().unwrap();
    let diagnostics = validator.validate_project_assets(&assets).diagnostics();
    if diagnostics.is_empty() {
        Ok(())
    } else {
        Err(diagnostics.join("\n"))
    }
}

fn pond() -> Value {
    json!({"name":"pond","entities":[],"maps":[],
    "rules":{"rules":[{"id":"visit","trigger":"OnStart",
        "conditions":[
            {"EntryReason":{"any_of":["Start","Transition"]}},
            {"WithinRange":{"origin":"Player","target":{"Entity":3},"area":{"Circle":{"radius":32}},"inside":true}},
            {"InteractionFocus":{"target":{"Entity":3},"radius":32,"mode":"Adjacent","focused":true}}
        ],
        "actions":[{"SetFlag":{"flag":"gate","value":{"type":"int","value":2}}}]
    }]}})
}

#[test]
fn typed_flag_and_spatial_rules_round_trip_and_bad_fields_name_the_document_and_location() {
    let schema = compile_scene_schema();
    let validator = AssetValidator::new().unwrap();
    let valid = pond();
    let scene: Scene = serde_json::from_value(valid.clone()).unwrap();
    for doc in [valid, serde_json::to_value(&scene).unwrap()] {
        assert!(schema.is_valid(&doc));
        validate(&validator, &doc).unwrap();
    }
    for (pointer, value) in [
        ("/actions/0/SetFlag/value", json!(2)),
        ("/actions/0/SetFlag/value", json!(false)),
        ("/actions/0/SetFlag/value", json!("open")),
        ("/conditions/0/EntryReason/any_of/0", json!("Spawn")),
        ("/conditions/1/WithinRange/area/Circle/radius", json!(-1)),
        ("/conditions/2/InteractionFocus/mode", json!("Distant")),
    ] {
        let mut scene = pond();
        let pointer = format!("/rules/rules/0{pointer}");
        *scene.pointer_mut(&pointer).unwrap() = value;
        assert!(!schema.is_valid(&scene), "{pointer}");
        assert!(
            serde_json::from_value::<Scene>(scene.clone()).is_err(),
            "{pointer}"
        );
        let report = validate(&validator, &scene).unwrap_err();
        for expected in ["pond.json", "Schema", "Decode", &pointer] {
            assert!(report.contains(expected), "missing {expected} in {report}");
        }
    }
}

#[test]
fn save_upgrade_keeps_reader_compatibility_and_reports_stricter_authoring_errors() {
    let validator = AssetValidator::new().unwrap();
    let schema = compile_scene_schema();
    for (upgrade, schema_ok, reader_ok, field) in [
        (json!({"revision":1}), true, true, ""),
        (
            json!({"revision":1,"retired_entities":[0,4294967295u32]}),
            true,
            true,
            "",
        ),
        (json!({"revision":0}), false, true, "revision"),
        (
            json!({"revision":1,"retired_entities":[7,7]}),
            false,
            true,
            "retired_entities",
        ),
        (json!({"retired_entities":[7]}), false, false, "revision"),
        (
            json!({"revision":1,"retired_entities":[-1]}),
            false,
            false,
            "retired_entities/0",
        ),
        (
            json!({"revision":1,"retired_entities":[4294967296u64]}),
            false,
            false,
            "retired_entities/0",
        ),
    ] {
        let mut scene = pond();
        scene["save_upgrade"] = upgrade;
        assert_eq!(schema.is_valid(&scene), schema_ok, "{scene}");
        let decoded = serde_json::from_value::<Scene>(scene.clone());
        assert_eq!(decoded.is_ok(), reader_ok, "{scene}");
        if schema_ok {
            let upgraded = decoded.unwrap().save_upgrade.unwrap();
            if scene["save_upgrade"].get("retired_entities").is_none() {
                assert!(upgraded.retired_entities.is_empty());
            }
            validate(&validator, &scene).unwrap();
            continue;
        }
        let report = validate(&validator, &scene).unwrap_err();
        assert!(
            report.contains("Schema") && report.contains(field) && report.contains("pond.json"),
            "{report}"
        );
        assert_eq!(report.contains("Decode"), !reader_ok, "{report}");
    }
}

#[test]
fn hud_tile_reference_is_checked_even_when_the_shape_and_reader_accept_it() {
    let dir = crate::test_support::example("Bellwake");
    let validator = AssetValidator::new().unwrap();
    let mut assets = ProjectAssets::new(dir.path().to_owned());
    assets.scan_assets().unwrap();
    let clean = validator.validate_project_assets(&assets);
    assert!(clean.diagnostics().is_empty(), "{:?}", clean.diagnostics());
    let path = dir.path().join("ui/vitals.json");
    let mut layout: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    layout["root"]["children"][0]["kind"]["partial"] = json!("lost_heart");
    fs::write(&path, layout.to_string()).unwrap();
    toki_core::project_assets::load_ui_layout_from_path(&path).unwrap();
    let report = validator
        .validate_project_assets(&assets)
        .diagnostics()
        .join("\n");
    for field in [
        "Reference",
        "vitals.json",
        "hearts",
        "partial",
        "lost_heart",
        "relics",
    ] {
        assert!(report.contains(field), "missing {field} in {report}");
    }
    assert!(
        !report.contains("Schema") && !report.contains("Decode"),
        "{report}"
    );
}

#[test]
fn flag_and_slot_rules_pass_editor_validation_and_keep_their_types_on_reload() {
    let validator = AssetValidator::new().unwrap();
    let mut scene = pond();
    let rule = &mut scene["rules"]["rules"][0];
    rule["conditions"] = json!([{"FlagSet":{"flag":"gate"}}]);
    rule["actions"] = json!([
        {"ClearFlag":{"flag":"gate"}},
        {"SaveGame":{"slot":1}},
        {"LoadGame":{"slot":2}}
    ]);
    let typed: Scene = serde_json::from_value(scene.clone()).unwrap();
    validate(&validator, &scene).unwrap();
    let serialized = serde_json::to_value(&typed).unwrap();
    validate(&validator, &serialized).unwrap();
    let reloaded: Scene = serde_json::from_value(serialized).unwrap();
    assert_eq!(typed.rules, reloaded.rules);
}

#[test]
fn sound_validation_points_to_the_referring_field_and_kind() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    for folder in ["scenes", "assets/audio/cues", "assets/audio/sfx"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    let mut scene = pond();
    scene["atmosphere"] = json!({"audio":{"thunder":"hiss","rain":"missing"}});
    scene["audio"] = json!({"emitters":[{"id":"mill","cue":"hiss","entity":123}]});
    scene["rules"]["rules"][0]["actions"] = json!([{"PlayCue":{"cue":"absent"}}]);
    fs::write(root.join("scenes/pond.json"), scene.to_string()).unwrap();
    fs::write(root.join("assets/audio/sfx/steam.ogg"), []).unwrap();
    for (id, clips) in [("hiss", json!(["steam"])), ("roll", json!(["rumble"]))] {
        let doc = json!({"version":1,"id":id,"kind":"loop","clips":clips});
        fs::write(
            root.join(format!("assets/audio/cues/{id}.json")),
            doc.to_string(),
        )
        .unwrap();
    }
    let mut assets = ProjectAssets::new(root.to_owned());
    assets.scan_assets().unwrap();
    let validator = AssetValidator::new().unwrap();
    let report = validator
        .validate_project_assets(&assets)
        .diagnostics()
        .join("\n");
    for expected in [
        "pond.json",
        "/atmosphere/audio/thunder",
        "expected OneShot",
        "missing cue missing",
        "/audio/emitters/0/entity",
        "/rules/rules/0/actions/0/PlayCue/cue",
        "absent",
        "roll.json",
        "rumble",
    ] {
        assert!(report.contains(expected), "missing {expected} in {report}");
    }
}

#[test]
fn sound_validation_finds_frame_outside_clip_and_reports_exact_paths() {
    let dir = crate::test_support::example("Bellwake");
    let def = dir.path().join("entities/kip.json");
    let mut kip: Value = serde_json::from_slice(&fs::read(&def).unwrap()).unwrap();
    kip["audio"]["cues"] = json!({
        "markers":[
            {"state":"AttackRight","frame":0,"cue":"whoosh"},
            {"state":"AttackRight","frame":999,"cue":"whoosh"},
            {"state":"Walk","frame":1,"cue":"whoosh"}
        ],
        "weapons":[{"item":"blade","swing":"lost"}]
    });
    fs::write(&def, kip.to_string()).unwrap();
    let mut assets = ProjectAssets::new(dir.path().to_owned());
    assets.scan_assets().unwrap();
    let diagnostics = AssetValidator::new()
        .unwrap()
        .validate_project_assets(&assets)
        .diagnostics()
        .join("\n");
    for expected in [
        "/audio/cues/markers/0/cue",
        "/audio/cues/markers/1/frame",
        "/audio/cues/markers/2/state",
        "/audio/cues/weapons/0/swing",
    ] {
        assert!(
            diagnostics.contains(expected),
            "missing {expected} in {diagnostics}"
        );
    }
    assert!(!diagnostics.contains("/audio/cues/markers/0/frame"));
}

#[test]
fn presentation_validation_identifies_a_missing_continuation() {
    let validator = AssetValidator::new().unwrap();
    let mut scene = pond();
    scene["presentation"] = json!({
        "duration_ticks":60,"skip_hold_ticks":30,"next_scene":"city","spawn_point_id":"street",
        "shots":[{"at_tick":0,"camera_origin":[0,0]}]
    });
    let issue = validate(&validator, &scene).unwrap_err();
    assert!(issue.contains("/presentation"), "{issue}");
    assert!(issue.contains("city"), "{issue}");
}
