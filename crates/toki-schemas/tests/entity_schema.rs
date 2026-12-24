use serde_json::json;

mod common;
use common::{assert_invalid, assert_valid, compile_schema};

fn compile_entity_schema() -> jsonschema::JSONSchema {
    compile_schema(toki_schemas::ENTITY_SCHEMA, "entity")
}

#[test]
fn entity_schema_accepts_authored_health_and_attack_power_stats() {
    let schema = compile_entity_schema();
    let doc = json!({
        "name": "fighter",
        "display_name": "Fighter",
        "description": "Stat-authored fighter",
        "rendering": {
            "size": [16, 16],
            "render_layer": 0,
            "visible": true
        },
        "solid": true,
        "active": true,
        "components": {
            "movement": {
                "speed": 2,
                "movement_profile": "legacy_default",
                "can_move": true
            },
            "combat": {
                "health": 30,
                "stats": {
                    "base": {
                        "health": 30,
                        "attack_power": 17
                    },
                    "current": {
                        "health": 30,
                        "attack_power": 17
                    }
                }
            }
        },
        "collision": {
            "enabled": true,
            "offset": [0, 0],
            "size": [16, 16],
            "trigger": false
        },
        "audio": {
            "footstep_trigger_distance": 16.0,
            "movement_sound": "step"
        },
        "animations": {
            "atlas_name": "players",
            "clips": [
                {
                    "state": "idle",
                    "frame_tiles": ["fighter/idle_0"],
                    "frame_duration_ms": 150.0,
                    "loop_mode": "loop"
                }
            ],
            "default_state": "idle"
        },
        "category": "human",
        "tags": []
    });

    assert_valid(&schema, &doc);
}

#[test]
fn entity_schema_rejects_negative_authored_stats() {
    let schema = compile_entity_schema();
    let doc = json!({
        "name": "fighter",
        "display_name": "Fighter",
        "description": "Invalid fighter",
        "rendering": {
            "size": [16, 16],
            "render_layer": 0,
            "visible": true
        },
        "solid": true,
        "active": true,
        "components": {
            "movement": {
                "speed": 2,
                "movement_profile": "legacy_default",
                "can_move": true
            },
            "combat": {
                "health": 30,
                "stats": {
                    "base": {
                        "attack_power": -1
                    },
                    "current": {
                        "attack_power": -1
                    }
                }
            }
        },
        "collision": {
            "enabled": true,
            "offset": [0, 0],
            "size": [16, 16],
            "trigger": false
        },
        "audio": {
            "footstep_trigger_distance": 16.0,
            "movement_sound": "step"
        },
        "animations": {
            "atlas_name": "players",
            "clips": [
                {
                    "state": "idle",
                    "frame_tiles": ["fighter/idle_0"],
                    "frame_duration_ms": 150.0,
                    "loop_mode": "loop"
                }
            ],
            "default_state": "idle"
        },
        "category": "human",
        "tags": []
    });

    assert_invalid(&schema, &doc);
}

#[test]
fn entity_schema_accepts_primary_projectile_authoring() {
    let schema = compile_entity_schema();
    let mut doc = json!({
        "name": "ranger",
        "display_name": "Ranger",
        "description": "Projectile-capable ranger",
        "rendering": {
            "size": [16, 16],
            "render_layer": 0,
            "visible": true
        },
        "solid": true,
        "active": true,
        "components": {
            "movement": {
                "speed": 2,
                "movement_profile": "legacy_default",
                "can_move": true
            },
            "combat": {
                "health": 30,
                "stats": {
                    "base": {
                        "attack_power": 8
                    },
                    "current": {
                        "attack_power": 8
                    }
                }
            },
            "primary_projectile": {
                "sheet": "fauna",
                "object_name": "rock",
                "size": [16, 16],
                "speed": 4,
                "damage": 8,
                "lifetime_ticks": 20,
                "spawn_offset": [0, 0]
            }
        },
        "collision": {
            "enabled": true,
            "offset": [0, 0],
            "size": [16, 16],
            "trigger": false
        },
        "audio": {
            "footstep_trigger_distance": 16.0,
            "movement_sound": "step"
        },
        "animations": {
            "atlas_name": "players",
            "clips": [
                {
                    "state": "idle",
                    "frame_tiles": ["ranger/idle_0"],
                    "frame_duration_ms": 150.0,
                    "loop_mode": "loop"
                }
            ],
            "default_state": "idle"
        },
        "category": "human",
        "tags": []
    });

    let scene: serde_json::Value = serde_json::from_str(toki_schemas::SCENE_SCHEMA).unwrap();
    let embedded =
        jsonschema::JSONSchema::compile(&scene["definitions"]["entityPrimaryProjectile"]).unwrap();
    assert_valid(&schema, &doc);
    for distance in [0, 8, 65535, -1, 65536] {
        doc["components"]["primary_projectile"]["launch_distance"] = json!(distance);
        let check = if (0..=65535).contains(&distance) {
            assert_valid
        } else {
            assert_invalid
        };
        check(&schema, &doc);
        check(&embedded, &doc["components"]["primary_projectile"]);
    }
}

#[test]
fn entity_schema_rejects_invalid_primary_projectile_lifetime() {
    let schema = compile_entity_schema();
    let doc = json!({
        "name": "ranger",
        "display_name": "Ranger",
        "description": "Projectile-capable ranger",
        "rendering": {
            "size": [16, 16],
            "render_layer": 0,
            "visible": true
        },
        "solid": true,
        "active": true,
        "components": {
            "movement": {
                "speed": 2,
                "movement_profile": "legacy_default",
                "can_move": true
            },
            "combat": {
                "health": 30,
                "stats": {
                    "base": {
                        "health": 30
                    },
                    "current": {
                        "health": 30
                    }
                }
            },
            "primary_projectile": {
                "sheet": "fauna",
                "object_name": "rock",
                "size": [16, 16],
                "speed": 4,
                "damage": 8,
                "lifetime_ticks": 0
            }
        },
        "collision": {
            "enabled": true,
            "offset": [0, 0],
            "size": [16, 16],
            "trigger": false
        },
        "audio": {
            "footstep_trigger_distance": 16.0,
            "movement_sound": "step"
        },
        "animations": {
            "atlas_name": "players",
            "clips": [
                {
                    "state": "idle",
                    "frame_tiles": ["ranger/idle_0"],
                    "frame_duration_ms": 150.0,
                    "loop_mode": "loop"
                }
            ],
            "default_state": "idle"
        },
        "category": "human",
        "tags": []
    });

    assert_invalid(&schema, &doc);
}

#[test]
fn entity_schema_accepts_pickup_authoring() {
    let schema = compile_entity_schema();
    let doc = json!({
        "name": "coin_pickup",
        "display_name": "Coin Pickup",
        "description": "Collectible coin",
        "rendering": {
            "size": [16, 16],
            "render_layer": 0,
            "visible": true
        },
        "solid": false,
        "active": true,
        "components": {
            "movement": {
                "speed": 0,
                "movement_profile": "legacy_default",
                "can_move": false
            },
            "pickup": {
                "item_id": "coin",
                "count": 3
            }
        },
        "collision": {
            "enabled": true,
            "offset": [0, 0],
            "size": [16, 16],
            "trigger": true
        },
        "audio": {
            "footstep_trigger_distance": 16.0,
            "movement_sound": "pickup"
        },
        "animations": {
            "atlas_name": "items",
            "clips": [
                {
                    "state": "idle",
                    "frame_tiles": ["coin/idle_0"],
                    "frame_duration_ms": 150.0,
                    "loop_mode": "loop"
                }
            ],
            "default_state": "idle"
        },
        "category": "item",
        "tags": []
    });

    assert_valid(&schema, &doc);
}

#[test]
fn entity_schema_rejects_invalid_pickup_count() {
    let schema = compile_entity_schema();
    let doc = json!({
        "name": "coin_pickup",
        "display_name": "Coin Pickup",
        "description": "Collectible coin",
        "rendering": {
            "size": [16, 16],
            "render_layer": 0,
            "visible": true
        },
        "solid": false,
        "active": true,
        "components": {
            "movement": {
                "speed": 0,
                "movement_profile": "legacy_default",
                "can_move": false
            },
            "pickup": {
                "item_id": "coin",
                "count": 0
            }
        },
        "collision": {
            "enabled": true,
            "offset": [0, 0],
            "size": [16, 16],
            "trigger": true
        },
        "audio": {
            "footstep_trigger_distance": 16.0,
            "movement_sound": "pickup"
        },
        "animations": {
            "atlas_name": "items",
            "clips": [
                {
                    "state": "idle",
                    "frame_tiles": ["coin/idle_0"],
                    "frame_duration_ms": 150.0,
                    "loop_mode": "loop"
                }
            ],
            "default_state": "idle"
        },
        "category": "item",
        "tags": []
    });

    assert_invalid(&schema, &doc);
}

#[test]
fn entity_schema_accepts_static_object_render_without_animation_clips() {
    let schema = compile_entity_schema();
    let doc = json!({
        "name": "coin_pickup",
        "display_name": "Coin Pickup",
        "description": "Collectible coin",
        "rendering": {
            "size": [16, 16],
            "render_layer": 0,
            "visible": true,
            "static_object": {
                "sheet": "items",
                "object_name": "coin"
            }
        },
        "solid": false,
        "active": true,
        "components": {
            "movement": {
                "speed": 0,
                "movement_profile": "legacy_default",
                "can_move": false
            },
            "pickup": {
                "item_id": "coin",
                "count": 1
            }
        },
        "collision": {
            "enabled": true,
            "offset": [0, 0],
            "size": [16, 16],
            "trigger": true
        },
        "audio": {
            "footstep_trigger_distance": 16.0,
            "movement_sound": ""
        },
        "animations": {
            "atlas_name": "",
            "clips": [],
            "default_state": ""
        },
        "category": "item",
        "tags": []
    });

    assert_valid(&schema, &doc);
}

#[test]
fn actor_cues_validate_in_definitions_and_instances() {
    for (schema, key) in [
        (toki_schemas::ENTITY_SCHEMA, "audio"),
        (toki_schemas::SCENE_SCHEMA, "sceneEntity"),
    ] {
        let mut schema: serde_json::Value = serde_json::from_str(schema).unwrap();
        schema["$ref"] = json!(if key == "audio" {
            "#/definitions/audio/properties/cues"
        } else {
            "#/definitions/sceneEntity/properties/audio/properties/cues"
        });
        let schema = compile_schema(&schema.to_string(), "actor cues");
        assert_valid(
            &schema,
            &json!({"swing":"swing","death":"glass","collision":"bump","footstep":"walk","markers":[{"state":"WalkRight","frame":1,"cue":"step"}],"weapons":[{"item":"blade","impact":"cut"}]}),
        );
        for bad in [
            json!({"markers":[{"state":"WalkRight","frame":-1,"cue":"foot"}]}),
            json!({"markers":[{"state":"Step","frame":1,"cue":"foot"}]}),
            json!({"weapons":[{"item":"a","impact":""}]}),
            json!({"swing":"../path"}),
            json!({"hurt":"a","spell":"b"}),
        ] {
            assert_invalid(&schema, &bad);
        }
    }
}

#[test]
fn cue_only_actor_audio_inherits_defaults_without_relaxing_legacy_readers() {
    use toki_core::entity::{AudioDef, EntityAudioSettings};
    let short = json!({"cues":{"swing":"blade"}});
    for (schema, reference) in [
        (toki_schemas::ENTITY_SCHEMA, "#/definitions/audio"),
        (
            toki_schemas::SCENE_SCHEMA,
            "#/definitions/sceneEntity/properties/audio",
        ),
    ] {
        let mut schema: serde_json::Value = serde_json::from_str(schema).unwrap();
        schema["$ref"] = json!(reference);
        let schema = compile_schema(&schema.to_string(), "actor audio");
        assert_valid(&schema, &short);
        for bad in [
            json!({}),
            json!({"movement_sound":"step"}),
            json!({"cues":{"footstep":""}}),
            json!({"cues":{"hurt":"ouch"},"footstep_trigger_distance":null}),
        ] {
            assert_invalid(&schema, &bad);
        }
    }
    let def: AudioDef = serde_json::from_value(short.clone()).unwrap();
    let instance: EntityAudioSettings = serde_json::from_value(short).unwrap();
    assert_eq!(def.footstep_trigger_distance, 32.);
    assert_eq!(def.hearing_radius, 192);
    assert_eq!(def.movement_sound, "");
    assert_eq!(instance.cues, def.cues);
    assert_eq!(instance.footstep_trigger_distance, 32.);
    assert_eq!(
        serde_json::from_value::<EntityAudioSettings>(serde_json::to_value(&instance).unwrap())
            .unwrap(),
        instance
    );
    for legacy in [
        json!({"movement_sound":"step"}),
        json!({"footstep_trigger_distance":16.}),
        json!({"footstep_trigger_distance":16.,"movement_sound":null}),
    ] {
        assert!(serde_json::from_value::<AudioDef>(legacy).is_err());
    }
    assert!(serde_json::from_value::<EntityAudioSettings>(
        json!({"cues":{"hurt":"ouch"},"footstep_trigger_distance":null})
    )
    .is_err());
}
