use serde_json::{json, Value};

mod common;
use common::{assert_invalid, assert_valid, compile_schema};

fn compile_scene_schema() -> jsonschema::JSONSchema {
    compile_schema(toki_schemas::SCENE_SCHEMA, "scene")
}

fn scene_with_actions(actions: Vec<Value>) -> Value {
    json!({
        "name": "SchemaActionTest",
        "maps": [],
        "entities": [],
        "anchors": [],
        "rules": {
            "rules": [
                {
                    "id": "rule_1",
                    "enabled": true,
                    "priority": 0,
                    "once": false,
                    "trigger": "OnStart",
                    "conditions": [
                        {"Expression": {"expression": "flags.score > 0"}}
                    ],
                    "actions": actions
                }
            ]
        }
    })
}

#[test]
fn scene_schema_accepts_all_rule_action_payload_variants() {
    let schema = compile_scene_schema();
    let doc = scene_with_actions(vec![
        json!({"PlaySound": {"channel": "Movement", "sound_id": "sfx_step"}}),
        json!({"PlayMusic": {"track_id": "lavandia"}}),
        json!({"PlayAnimation": {"target": "Player", "state": "Walk"}}),
        json!({"SetVelocity": {"target": {"Entity": 3}, "velocity": {"x": {"expr": "1 + 1"}, "y": -1}}}),
        json!({"Spawn": {"entity_type": "Npc", "position": {"x": 64, "y": {"expr": "16 * 2"}}}}),
        json!({"DestroySelf": {"target": {"Entity": 3}}}),
        json!({"SwitchScene": {"scene_name": "Main Scene", "spawn_point_id": "from_forest"}}),
        json!({"StartDialog": {"dialog_id": "smith"}}),
        json!({"ShowUi": {"ui_id":"vitals"}}),
        json!({"HideUi": {"ui_id":"vitals"}}),
        json!({"UpdateUiBinding": {"ui_id":"vitals","binding_key":"charge","value":{"type":"int","value":2}}}),
        json!({"DamageEntity": {"target": "Player", "amount": {"expr": "2 + 3"}}}),
        json!({"AddInventoryItem": {"target": "Player", "item_id":"Shell", "count":1}}),
        json!({"RemoveInventoryItem": {"target": "Player", "item_id":"Shell", "count":1}}),
        json!({"SetEntityActive": {"target": {"Entity":3}, "active":false}}),
        json!({"HealEntity": {"target": "Player", "amount": 4}}),
        json!({"TeleportEntity": {"target": "Player", "tile_x": {"expr": "5"}, "tile_y": 6}}),
        json!({"SetFlag": {"flag": "quest_done", "value": {"expr": "player.active"}}}),
        json!({"IncrementFlag": {"flag": "coins", "amount": {"expr": "2 + 1"}}}),
        json!({"ClearFlag": {"flag":"coins"}}),
        json!({"SaveGame": {"slot":0}}),
        json!({"LoadGame": {"slot":255}}),
    ]);
    check_reader_and_writer(&schema, doc);
}

fn check_reader_and_writer(schema: &jsonschema::JSONSchema, doc: Value) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("room.json");
    std::fs::write(&path, doc.to_string()).unwrap();
    let scene = toki_core::project_assets::load_scene_from_path(&path).unwrap();
    assert_valid(schema, &doc);
    let output = serde_json::to_value(&scene).unwrap();
    assert_valid(schema, &output);
    std::fs::write(&path, output.to_string()).unwrap();
    let reloaded = toki_core::project_assets::load_scene_from_path(&path).unwrap();
    assert_eq!(scene.rules, reloaded.rules);
}

#[test]
fn scene_schema_accepts_all_rule_conditions_before_and_after_a_save() {
    let schema = compile_scene_schema();
    let mut scene = scene_with_actions(vec![]);
    scene["rules"]["rules"][0]["conditions"] = json!([
        "Always",
        {"EntryReason":{"any_of":["Start","Transition","Restore","Later"]}},
        {"WithinRange":{"origin":"Player","target":{"Entity":3},"area":{"Circle":{"radius":32}},"inside":true}},
        {"InteractionFocus":{"target":{"Entity":3},"radius":32,"mode":"Adjacent","focused":true}},
        {"Expression":{"expression":"flags.coins > 0"}},
        {"TargetExists":{"target":"TriggerSelf"}},
        {"KeyHeld":{"key":"Interact"}},
        {"EntityActive":{"target":"Player","is_active":true}},
        {"HealthBelow":{"target":"Player","threshold":6}},
        {"HealthAbove":{"target":"Player","threshold":3}},
        "TriggerOtherIsPlayer",
        {"EntityIsKind":{"target":"Player","kind":"Player"}},
        {"TriggerOtherIsKind":{"kind":"Npc"}},
        {"EntityHasTag":{"target":"Player","tag":"arrived"}},
        {"TriggerOtherHasTag":{"tag":"arrival"}},
        {"HasInventoryItem":{"target":"Player","item_id":"Shell","min_count":1}},
        {"FlagEquals":{"flag":"coins","value":{"type":"int","value":2}}},
        {"FlagSet":{"flag":"arrived"}},
        {"FlagGreaterThan":{"flag":"coins","value":0}}
    ]);
    check_reader_and_writer(&schema, scene);
}

#[test]
fn scene_schema_accepts_all_rule_triggers_before_and_after_a_save() {
    let schema = compile_scene_schema();
    for trigger in [
        json!("OnStart"),
        json!("OnUpdate"),
        json!("OnPlayerMove"),
        json!({"OnKey":{"key":"Up"}}),
        json!({"OnCollision":{}}),
        json!({"OnDamaged":{"entity":{"Entity":2}}}),
        json!({"OnDeath":{"entity":"Player"}}),
        json!("OnTrigger"),
        json!({"OnInteract":{}}),
        json!({"OnDialogComplete":{"dialog_id":"smith","outcome_id":"deal"}}),
        json!({"OnTileEnter":{"x":2,"y":1}}),
        json!({"OnTileExit":{"x":2,"y":1}}),
    ] {
        let mut scene = scene_with_actions(vec![]);
        scene["rules"]["rules"][0]["trigger"] = trigger;
        check_reader_and_writer(&schema, scene);
    }
}

#[test]
fn invalid_flag_and_slot_payloads_fail_both_scene_readers() {
    let schema = compile_scene_schema();
    for action in [
        json!({"ClearFlag":{}}),
        json!({"ClearFlag":{"flag":3}}),
        json!({"SaveGame":{}}),
        json!({"LoadGame":{"slot":-1}}),
        json!({"SaveGame":{"slot":256}}),
        json!({"LoadGame":{"slot":"1"}}),
    ] {
        let scene = scene_with_actions(vec![action]);
        assert_invalid(&schema, &scene);
        assert!(serde_json::from_value::<toki_core::Scene>(scene).is_err());
    }
    let mut scene = scene_with_actions(vec![]);
    scene["rules"]["rules"][0]["conditions"] = json!([{"FlagSet":{"flag":false}}]);
    assert_invalid(&schema, &scene);
    assert!(serde_json::from_value::<toki_core::Scene>(scene).is_err());
}

#[test]
fn scene_schema_checks_interaction_dialog_outcomes_and_typed_flags() {
    let schema = compile_scene_schema();
    let mut scene = scene_with_actions(vec![json!({"StartDialog": {"dialog_id": "smith"}})]);
    scene["entities"] = json!([{
        "id": 1, "entity_kind": "Item", "position": [0, 0], "size": [16, 16],
        "rendering": {"visible": true, "render_layer": 1},
        "collision_box": null, "solid": false, "active": true
    }]);
    scene["rules"]["rules"][0]["trigger"] = json!({"OnKey": {"key": "Interact"}});
    scene["rules"]["rules"].as_array_mut().unwrap().push(json!({
        "id": "forge",
        "trigger": {"OnDialogComplete": {"dialog_id": "smith", "outcome_id": "forge"}},
        "conditions": [
            {"FlagEquals": {"flag": "forged", "value": {"type": "bool", "value": false}}},
            {"FlagGreaterThan": {"flag": "coins", "value": 3}}
        ],
        "actions": [
            {"SetFlag": {"flag": "power", "value": {"type": "int", "value": 7}}},
            {"SetFlag": {"flag": "blade", "value": {"type": "string", "value": "Sunblade"}}}
        ]
    }));
    assert_valid(&schema, &scene);

    for (pointer, invalid) in [
        ("/entities/0/collision_box", json!({})),
        ("/rules/rules/0/trigger/OnKey/key", json!("MissingKey")),
        ("/rules/rules/0/actions/0/StartDialog/dialog_id", json!("")),
        (
            "/rules/rules/1/trigger/OnDialogComplete/outcome_id",
            json!(""),
        ),
        (
            "/rules/rules/1/conditions/0/FlagEquals/value/value",
            json!(1),
        ),
        (
            "/rules/rules/1/conditions/1/FlagGreaterThan/value",
            json!(false),
        ),
        ("/rules/rules/1/actions/0/SetFlag/value/value", json!("7")),
    ] {
        let mut malformed = scene.clone();
        *malformed.pointer_mut(pointer).unwrap() = invalid;
        assert_invalid(&schema, &malformed);
    }
}

#[test]
fn scene_schema_rejects_invalid_rule_action_payload_combinations() {
    let schema = compile_scene_schema();
    let invalid_actions = vec![
        json!({"PlaySound": {"channel": "Ambience", "sound_id": "sfx_step"}}),
        json!({"PlaySound": {"channel": "Movement"}}),
        json!({"PlayMusic": {"track_id": ""}}),
        json!({"PlayAnimation": {"target": "Player", "state": "Run"}}),
        json!({"SetVelocity": {"target": {"Entity": 0}, "velocity": [1, 2]}}),
        json!({"SetVelocity": {"target": "Player", "velocity": [1, 2, 3]}}),
        json!({"SetVelocity": {"target": "Player", "velocity": {"x": 1}}}),
        json!({"Spawn": {"entity_type": "Enemy", "position": [1, 2]}}),
        json!({"Spawn": {"entity_type": "Npc", "position": {"x": "", "y": 2}}}),
        json!({"DestroySelf": {}}),
        json!({"SwitchScene": {"scene_name": ""}}),
        json!({"SwitchScene": {"scene_name": "Main Scene"}}),
        json!({"SwitchScene": {"scene_name": "Main Scene", "spawn_point_id": ""}}),
        json!({"DamageEntity": {"target": "Player", "amount": {"expr": ""}}}),
        json!({"SetFlag": {"flag": "", "value": true}}),
        json!({"IncrementFlag": {"flag": "coins", "amount": {"expr": ""}}}),
        json!({"UnknownAction": {"foo": "bar"}}),
        json!({"PlayMusic": {"track_id": "a"}, "PlaySound": {"channel": "Movement", "sound_id": "b"}}),
    ];

    for action in invalid_actions {
        let doc = scene_with_actions(vec![action]);
        assert_invalid(&schema, &doc);
    }
}

#[test]
fn scene_schema_accepts_scene_anchors_and_background_music() {
    let schema = compile_scene_schema();
    let doc = json!({
        "name": "AnchorScene",
        "maps": [],
        "entities": [],
        "background_music_track_id": "lavandia",
        "anchors": [
            {
                "id": "from_forest",
                "kind": "SpawnPoint",
                "position": [128, 96],
                "facing": "Right"
            }
        ]
    });

    assert_valid(&schema, &doc);
}

#[test]
fn scene_schema_accepts_optional_scene_player_entry() {
    let schema = compile_scene_schema();
    let doc = json!({
        "name": "PlayerEntryScene",
        "maps": [],
        "entities": [],
        "anchors": [
            {
                "id": "spawn_1",
                "kind": "SpawnPoint",
                "position": [0, 0]
            }
        ],
        "player_entry": {
            "entity_definition_name": "player",
            "spawn_point_id": "spawn_1"
        }
    });

    assert_valid(&schema, &doc);
}

#[test]
fn scene_schema_rejects_invalid_scene_anchor_payloads() {
    let schema = compile_scene_schema();
    let invalid_docs = vec![
        json!({
            "name": "InvalidScene",
            "maps": [],
            "entities": [],
            "anchors": [{"id": "", "kind": "SpawnPoint", "position": [0, 0]}]
        }),
        json!({
            "name": "InvalidScene",
            "maps": [],
            "entities": [],
            "anchors": [{"id": "spawn", "kind": "SpawnPoint"}]
        }),
        json!({
            "name": "InvalidScene",
            "maps": [],
            "entities": [],
            "anchors": [{"id": "spawn", "kind": "Unknown", "position": [0, 0]}]
        }),
        json!({
            "name": "InvalidScene",
            "maps": [],
            "entities": [],
            "player_entry": {"entity_definition_name": "", "spawn_point_id": "spawn"}
        }),
        json!({
            "name": "InvalidScene",
            "maps": [],
            "entities": [],
            "player_entry": {"entity_definition_name": "player"}
        }),
    ];

    for doc in invalid_docs {
        assert_invalid(&schema, &doc);
    }
}

fn stored_item() -> Value {
    let mut scene = scene_with_actions(vec![]);
    scene["entities"] = json!([{
        "id": 42, "entity_kind": "Item", "position": [3, 5], "size": [16, 16],
        "rendering": {"visible":true,"render_layer":1},
        "solid":false,"active":true
    }]);
    scene
}

#[test]
fn older_scene_entity_aliases_and_current_writer_output_are_valid() {
    let schema = compile_scene_schema();
    let mut legacy = stored_item();
    let item = &mut legacy["entities"][0];
    item["entity_type"] = item.as_object_mut().unwrap().remove("entity_kind").unwrap();
    item["control_role"] = json!("legacy_default");
    item["rendering"]["has_drop_shadow"] = json!(true);
    item["rendering"]["animation_controller"] = Value::Null;
    for doc in [stored_item(), legacy] {
        let scene: toki_core::Scene = serde_json::from_value(doc.clone()).unwrap();
        assert_valid(&schema, &doc);
        let saved = serde_json::to_value(&scene).unwrap();
        assert_valid(&schema, &saved);
        let reopened: toki_core::Scene = serde_json::from_value(saved).unwrap();
        assert_eq!(
            reopened.entity(42).unwrap().rendering.has_drop_shadow,
            scene.entity(42).unwrap().rendering.has_drop_shadow
        );
    }
}

#[test]
fn ambiguous_unknown_or_unreadable_entity_fields_are_rejected_by_both_readers() {
    let schema = compile_scene_schema();
    let mut invalid_shadow = stored_item();
    invalid_shadow["entities"][0]["rendering"]["has_drop_shadow"] = json!(1);
    assert_invalid(&schema, &invalid_shadow);
    assert!(serde_json::from_value::<toki_core::Scene>(invalid_shadow).is_err());
    for (field, invalid) in [
        ("entity_kind", json!("Missing")),
        ("entity_type", json!("Player")),
        ("id", json!(4294967296u64)),
        ("position", json!([2147483648u64, 1])),
        ("size", json!([1, 4294967296u64])),
        ("control_role", json!("missing")),
    ] {
        let mut scene = stored_item();
        scene["entities"][0][field] = invalid;
        assert!(
            serde_json::from_value::<toki_core::Scene>(scene.clone()).is_err(),
            "{field}"
        );
        assert!(!schema.is_valid(&scene), "{field}");
    }
}

#[test]
fn lighting_accepts_a_lamp_and_an_effect_but_rejects_bad_geometry() {
    let schema = compile_scene_schema();
    let mut doc = scene_with_actions(vec![
        json!({"Lighting":{"target":"Player","command":{"PlayEffect":{"effect":"lightning","channel":"attack","stack":false,"follow":false}}}}),
    ]);
    doc["lighting"] = json!({"lights":[{"id":"lamp","position":[12,30],"radius":48.0}],"paint":[{"position":[0,0],"size":[8,16],"material":"water"}]});
    assert_valid(&schema, &doc);
    let scene: toki_core::Scene = serde_json::from_value(doc.clone()).unwrap();
    assert_valid(&schema, &serde_json::to_value(scene).unwrap());
    doc["lighting"]["lights"][0]["radius"] = json!(-1);
    assert_invalid(&schema, &doc);
}

#[test]
fn atmosphere_is_optional_and_round_trips_with_typed_scene_actions() {
    let schema = compile_scene_schema();
    let mut scene = scene_with_actions(vec![]);
    let old: toki_core::Scene = serde_json::from_value(scene.clone()).unwrap();
    assert!(serde_json::to_value(old)
        .unwrap()
        .get("atmosphere")
        .is_none());
    scene["atmosphere"] = json!({
        "seed":17,
        "wind":{"enabled":true, "direction":"left", "strength":35, "gustiness":60,
                "windbreaks":[{"position":[45,14],"size":[8,97]}]},
        "rain":{"enabled":true,"density":75,"wind_response":70},
        "fog":{"enabled":false,"color":"#999aaa"},
        "leaves":{"enabled":true,"amount":25,"sources":[{"position":[248,8],"size":[64,18]}]},
        "embers":{"enabled":false, "glints":true},
        "lightning":{"enabled":false}
    });
    let parsed: toki_core::Scene = serde_json::from_value(scene.clone()).unwrap();
    assert_eq!(
        serde_json::to_value(parsed).unwrap()["atmosphere"]["wind"]["strength"],
        35
    );
    scene["rules"]["rules"][0]["actions"] = json!([
        {"Atmosphere":{"Gust":{"strength":65,"ticks":84}}},
        {"Atmosphere":{"Set":{"channel":"rain","enabled":false,"fade_ticks":90}}},
        {"Atmosphere":{"Set":{"channel":"fog","intensity":35}}},
        {"Atmosphere":{"Reset":{"channel":"embers"}}}
    ]);
    check_reader_and_writer(&schema, scene);
}

#[test]
fn atmosphere_rejects_bad_sources_ranges_and_commands_in_schema_and_reader() {
    let schema = compile_scene_schema();
    let reject = |doc: Value| {
        assert_invalid(&schema, &doc);
        assert!(
            serde_json::from_value::<toki_core::Scene>(doc.clone()).is_err(),
            "{doc}"
        );
    };
    for data in [
        json!({"wind":{"strength":101}}),
        json!({"wind":{"direction":"sideways"}}),
        json!({"fog":{"density":-1}}),
        json!({"ember":{}}),
        json!({"leaves":{"sources":[{"position":[1,2],"size":[0,1]}]}}),
        json!({"embers":{"extra":0}}),
    ] {
        let mut scene = scene_with_actions(vec![]);
        scene["atmosphere"] = data;
        reject(scene);
    }
    for action in [
        json!({"Set":{"channel":"wind"}}),
        json!({"Set":{"channel":"rain","enabled":true,"intensity":101}}),
        json!({"Gust":{"strength":10,"ticks":0}}),
        json!({"Reset":{"channel":"snow"}}),
    ] {
        reject(scene_with_actions(vec![json!({"Atmosphere":action})]));
    }
}

#[test]
fn weather_daylight_and_rules_round_trip_without_implicit_conversion() {
    let schema = compile_scene_schema();
    let mut scene = scene_with_actions(vec![
        json!({"Atmosphere":{"SetTime":{"time":"afternoon","fade_ticks":30}}}),
        json!({"Atmosphere":{"ResetTime":{}}}),
        json!({"Atmosphere":{"SetWeather":{"enabled":false,"fade_ticks":90}}}),
        json!({"Atmosphere":{"Set":{"channel":"clouds","intensity":42}}}),
        json!({"Atmosphere":{"Set":{"channel":"thunder","enabled":true}}}),
        json!({"Atmosphere":{"Set":{"channel":"rumble","enabled":false}}}),
        json!({"Atmosphere":"TriggerStrike"}),
    ]);
    scene["daylight"] = json!({"time":"night","fade_ticks":120});
    scene["atmosphere"] = json!({
        "clouds":{"enabled":true,"cover":55,"sky":{"position":[4,0],"size":[320,46]}},
        "storm":{"enabled":true,"sounds":["distant"],"rumble":true}
    });
    check_reader_and_writer(&schema, scene.clone());
    for (field, bad) in [
        ("daylight", json!({"time":"midnight"})),
        ("atmosphere", json!({"clouds":{"cover":101}})),
        (
            "atmosphere",
            json!({"clouds":{"sky":{"position":[0,0],"size":[0,1]}}}),
        ),
        ("atmosphere", json!({"storm":{"sounds":[""]}})),
    ] {
        let mut doc = scene.clone();
        doc[field] = bad;
        assert_invalid(&schema, &doc);
        assert!(serde_json::from_value::<toki_core::Scene>(doc).is_err());
    }
}

#[test]
fn animation_rules_can_enter_every_state_that_can_hold_a_frame_cue() {
    let schema = compile_scene_schema();
    let scene: Value = serde_json::from_str(toki_schemas::SCENE_SCHEMA).unwrap();
    let entity: Value = serde_json::from_str(toki_schemas::ENTITY_SCHEMA).unwrap();
    let states = &scene["definitions"]["animationState"]["enum"];
    assert_eq!(*states, entity["definitions"]["animationState"]["enum"]);
    assert_eq!(states.as_array().unwrap().len(), 15);
    for state in states.as_array().unwrap() {
        let marker = json!({"state":state,"frame":0,"cue":"step"});
        let _: toki_core::audio::FrameCue = serde_json::from_value(marker).unwrap();
        let action = json!({"PlayAnimation":{"target":{"Entity":12},"state":state}});
        check_reader_and_writer(&schema, scene_with_actions(vec![action]));
    }
}

#[test]
fn audio_recipes_and_bindings_reject_invalid_values_and_roundtrip() {
    let recipe = compile_schema(toki_schemas::CUE_SCHEMA, "cue");
    let source = json!({"version":1,"id":"swing","kind":"one_shot","clips":["a","b"]});
    assert_valid(&recipe, &source);
    let mut invalid = source.clone();
    invalid["clips"] = json!(["a", "a"]);
    assert_invalid(&recipe, &invalid);
    let cue: toki_core::audio::Cue = serde_json::from_value(source).unwrap();
    assert_valid(&recipe, &serde_json::to_value(cue).unwrap());
    let scene = compile_scene_schema();
    check_reader_and_writer(
        &scene,
        scene_with_actions(vec![
            json!({"PlayCue":{"cue":"swing","target":"Player","gain":88,"delay_ticks":8}}),
            json!({"PlayCue":{"cue":"bell","cancel_group":"wave"}}),
            json!({"CancelCueGroup":{"group":"wave"}}),
        ]),
    );
    for action in [
        json!({"cue":""}),
        json!({"cue":"swing","gain":201}),
        json!({"cue":"swing","target":"unknown"}),
    ] {
        assert_invalid(&scene, &scene_with_actions(vec![json!({"PlayCue":action})]));
    }
}

#[test]
fn sound_emitters_and_weather_bindings_survive_scene_roundtrip() {
    let scene = compile_scene_schema();
    let mut doc = scene_with_actions(vec![]);
    doc["audio"] =
        json!({"emitters":[{"id":"ferry","cue":"wood","position":[8,18],"while_flag":"active"}]});
    doc["atmosphere"] = json!({"audio":{"rain":"light","heavy_rain":"storm","wind":"wind","gust":"wind_heavy","thunder":"roll"}});
    check_reader_and_writer(&scene, doc.clone());
    doc["audio"]["emitters"][0]["entity"] = json!(4);
    assert_invalid(&scene, &doc);
    doc["audio"] = json!({"emitters":[]});
    doc["atmosphere"]["audio"]["wind"] = json!("../path");
    assert_invalid(&scene, &doc);
}

#[test]
fn presentation_requires_integer_pixel_cuts_and_a_named_continuation() {
    let schema = compile_scene_schema();
    let mut doc = scene_with_actions(vec![]);
    doc["presentation"] = json!({
        "entry_menu":"title","duration_ticks":60,"skip_hold_ticks":20,"next_scene":"port","spawn_point_id":"rail",
        "shots":[{"at_tick":0,"camera_origin":[0,0]}]
    });
    assert_valid(&schema, &doc);
    for (path, value) in [
        ("/entry_menu", json!("  ")),
        ("/duration_ticks", json!(0)),
        ("/skip_hold_ticks", json!(0)),
        ("/next_scene", json!("  ")),
        ("/shots", json!([])),
        ("/shots/0/at_tick", json!(2)),
        ("/shots/0/camera_origin", json!([1.2, 0])),
        ("/shots/0/camera_origin", json!([-1, 0])),
    ] {
        let mut bad = doc.clone();
        *bad["presentation"].pointer_mut(path).unwrap() = value;
        assert_invalid(&schema, &bad);
    }
}
