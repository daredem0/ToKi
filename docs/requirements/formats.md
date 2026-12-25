# Which files pass each check?

A schema error and a loading failure are different findings. This comparison covers SYS-012, SYS-289, DATA-012, DATA-064 through DATA-067, DATA-080, DATA-081 and DATA-113 through DATA-142. The [approval notes](approvals.md) discuss changes separately.

## Working scene and layout checks

The comparison tables below describe baseline 0.1. In the working draft, [27 example scenes](../../crates/toki-schemas/tests/example_projects.rs) from all four projects passed input validation, game loading, output validation and a second load. The [rule fixtures](../../crates/toki-schemas/tests/scene_rule_actions_schema.rs) cover all 12 triggers, 19 conditions and 22 actions.

- DATA-065 and DATA-066 now cover typed flags, expressions, `FlagSet`, `ClearFlag`, byte-sized slot indices and UI actions. Both readers reject bare values in `SetFlag`.
- DATA-067, DATA-134 and DATA-135 cover optional controllers, shadows, legacy control roles, numeric bounds and the two spellings of entity kind. A document may use one spelling. Ambiguous or unknown kinds fail.
- DATA-080 covers the current image, icon meter, button and slider forms. The [layout tests](../../crates/toki-schemas/tests/ui_layout_schema.rs) check both accepted and invalid icons. Editor validation can also report a missing atlas tile in a structurally valid layout.
- DATA-145 records an intentional compatibility difference. An omitted retirement list means no IDs. The reader accepts repeated IDs and revision zero. The schema requires unique IDs and a positive revision. Missing revisions and IDs outside the unsigned 32-bit range fail both checks.

## Three checks on the same JSON

I compared the eight entries in [SCHEMA_FILES](../../crates/toki-schemas/src/lib.rs) with the Rust types in a temporary Rust test. The results include the atlas and scene schemas from the [reviewed version](README.md#scope-of-the-review). The comparison left the source files untouched.

1. Parse the source into a JSON value and run `jsonschema::JSONSchema::compile` and `validate` as in the [schema tests](../../crates/toki-schemas/tests/common/mod.rs).
2. Independently feed that JSON to `serde_json::from_str` for the type in the table below, even if the schema failed.
3. For each readable case, call `serde_json::to_value` and validate that output against the same schema. This isolates what the codec writes. A successful result here gives no guarantee that all input fields survived.

| Content | Files | Pass input schema | Readable | Pass output schema among readable |
|---|---:|---:|---:|---:|
| [Starfall Ferry](../../example_project/StarfallFerry) | 31 | 31 | 31 | 15 / 31 |
| [Bellwake](../../example_project/Bellwake) | 31 | 31 | 31 | 20 / 31 |
| [NewProject](../../example_project/NewProject) | 54 | 47 | 54 | 39 / 54 |
| [TestPalette](../../example_project/TestPalette) | 11 | 10 | 10 | 9 / 10 |
| [Starter template](../../crates/toki-editor/templates/top_down_starter) | 7 | 7 | 7 | 5 / 7 |
| [Legacy sample maps](../../assets/maps) | 5 | 0 | 5 | 5 / 5 |
| [Creatures](../../assets/creatures.json) and [terrain](../../assets/terrain.json) | 2 | 2 | 2 | 0 / 2 |
| **Files** | **141** | **128** | **140** | **93 / 140** |
| Additional focused cases, including intentionally invalid inputs | 123 | 58 | 89 | 29 / 89 |

Of the 128 files that passed the input schema, 40 failed the same schema after serialization. All five sample maps under `assets/maps` went in the other direction. The [TestPalette file named terrain.json](../../example_project/TestPalette/assets/tilemaps/terrain.json) has a tile dictionary in the map directory. Both the map schema and the map decoder rejected it.

I selected immediate `.json` files in the following directories. For sprites the `sheet_type` marker distinguishes the two kinds. Conversation files, TOML, image data and audio have other readers. At the time of this comparison the editor used five of these schemas. See the [current shared validator](../../crates/toki-tools/src/validation.rs) for coverage added since then. This table counts every chosen file independently of editor discovery.

| Directory | Rust type | Files | Editor schema scan | Examples of differences |
|---|---|---:|:---:|---|
| `assets/tilemaps` and legacy sample maps | [TileMap](../../crates/toki-core/src/assets/tilemap.rs) | 41 | Yes | Legacy atlas paths and simultaneous tiles and layers can decode. Short arrays require a separate length check. |
| `assets/tilesets` | [TileSetMeta](../../crates/toki-core/src/assets/tileset.rs) | 14 | No | The reader accepts empty source names. The schema requires a nonempty name. |
| `assets/sprites` and the two sample atlases | [AtlasMeta](../../crates/toki-core/src/assets/atlas.rs) | 23 | Yes | The writer emits a null palette when none was supplied. The schema permits omission or a nonempty string. |
| `assets/sprites` with `sheet_type = objects` | [ObjectSheetMeta](../../crates/toki-core/src/assets/object_sheet.rs) | 10 | No | The writer includes color mode and palette. The schema rejects these extra fields. |
| `palettes` | [Palette](../../crates/toki-core/src/palette.rs) | 8 | No | Five entries with no size pass the schema and fail to decode. Eight entries with size four decode to an eight-color palette. |
| `entities` | [EntityDefinition](../../crates/toki-core/src/entity/definition.rs) | 16 | Yes | Missing tags, description or movement sound, null movement sound and unknown movement profiles can pass validation and fail to decode. |
| `scenes` | [Scene](../../crates/toki-core/src/scene.rs) | 28 | Yes | An absent controller becomes a null field on write. The schema requires an object when present. See the [rule examples](review.md#does-a-validated-scene-load). |
| `ui` | [UiLayoutAsset](../../crates/toki-core/src/ui_layout.rs) | 1 | Yes | An omitted root can be defaulted by the reader. Serialized styles can contain null colors and a wrap flag outside the schema. |

## Reproduce the differences

Use a disposable copy. The [scene saver](../../crates/toki-editor/src/project/assets.rs), [sprite metadata saver](../../crates/toki-editor/src/ui/sprite_editor/state_file_io.rs) and [UI layout writer](../../crates/toki-core/src/project_assets.rs) use the corresponding Rust serializers. An editor operation can also change the object before it reaches the serializer. The counts above came from the direct codecs.

| Start with | Change or operation | Expected observation |
|---|---|---|
| `{"image":"a.png","tile_size":[8,8],"tiles":{}}` | Read as an atlas and write it again | The input validates. The output contains `"palette":null` and fails the palette type check. |
| `{"sheet_type":"objects","image":"a.png","tile_size":[8,8],"objects":{"fern":{"position":[0,0],"size_tiles":[1,1]}}}` | Read as an object sheet and write it again | Added color metadata violates the root property restriction. |
| `{"id":"hud","root":{"id":"root"}}` | Read as a UI layout and write it again | Four null colors and `text_wrap` fail style validation. |
| [Skipper](../../example_project/StarfallFerry/entities/skipper.json) | Remove only `audio.movement_sound`, then replace it with null | Each version passes the schema and fails to decode. |
| A valid one-cell map | Set `collision_overrides` to `{"oops":true}`, then `{"100":true}` | Both pass the schema. The unsigned index parser rejects the first. Index 100 decodes outside the map. |
| An entity with a named clip | Replace the names with an empty list and supply `frame_positions` | The Rust type accepts the positions. The schema requires at least one tile name. |
| A minimal scene containing a static actor | Omit the actor's rendering controller, then read and serialize the scene | The actor gains a null controller, which fails schema validation. |
| A valid scene | Duplicate a spawn point ID or point the player entry at a missing name | Both structural checks can succeed. Resolving a destination and building a playable scene are later steps. |

A direct `TileMap` round trip can discard a legacy objects array. The [scene loader](../../crates/toki-core/src/project_assets.rs) reads the original map for migration into decorations. Testing the map type alone misses that path. Likewise, successful entity decoding precedes building a controller or loading the referenced images.
