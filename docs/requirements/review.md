# Implementation review

These observations explain why some draft requirements have narrow conditions. Each decision below is open. If a behavior changes, revise the affected statements and their checks together. A component result alone cannot establish what a player sees.

## Changes since the initial review

The cases below describe the first reconstruction. For the current draft, start with the [workflow evidence](verification.md#editor-refactoring-and-workflow-checks) and the [open decisions](approvals.md#working-draft-evidence). The frozen record remains in [baseline 0.1](baselines/0.1/README.md).

| Earlier observation | Current check |
| --- | --- |
| A draft followed a project switch or a failed save cleared dirty markers. | Each opening has its own identity. A failed replacement retains the previous session. Tests interrupt saves between file replacements and reopen twice. |
| A map layer lost recent paint, or a tileset edit affected another map. | The draft follows the last completed stroke. Local history restores removed entries with their cells. Save checks the map, tileset and atlas before writing. |
| Deleting a flag changed the meaning of the next row. | The inspector previews explicit operations. Deletion lists blocking references. Rename checks scenes, graph drafts, conversations, UI and toolbox presets. |
| A graph change dropped a detached node. | The flat and graph paths preserve unaffected origins and positions. Tests exercise reorder, deletion, a shared suffix, undo, redo and reload. |
| A project scan could hide file errors. | The result includes counts and a first finding. [The file comparisons](formats.md#working-scene-and-layout-checks) document remaining differences between the readers. |
| An exported game could start with different settings. | Moved bundles for both examples were compared with loose launches on the same build. The non-default room policy has separate pack-loader coverage. |

## Which scene does the project mean?

**SYS-018, EDIT-008, EDIT-009, DATA-010, DATA-011.** [Section 8.5 of the architecture description](../SDD_SAD.md#85-scene-discovery-and-save-destinations) describes the working draft. The [editor](../../crates/toki-editor/src/project/scene_files.rs) and [runtime](../../crates/toki-runtime/src/app_bootstrap.rs) now use the [same scene index](../../crates/toki-core/src/project_assets.rs). This matters for cross-document edits. A regression test originally saved a renamed flag to the conventional file while the runtime continued to read the old flag in a nested scene.

The initial review mapped Town to `scenes/nested/town_entry.json`. Both candidate documents declared the name Town and used different maps. The final column gives the current behavior, exercised with disposable fixtures and Bellwake copies.

| Files present | Editor in the initial review | Current editor and runtime |
| --- | --- | --- |
| Only the mapped file | No Town entry | Mapped map |
| Mapped file and `scenes/Town.json` | Conventional map | Mapped map |
| Only `scenes/Town.json` | Conventional map | Conventional map |

Editing a mapped file leaves the conventional one untouched. Opening, confirming an edit and saving check for different failure modes. A mismatched document name stops opening. A newly available mapping can change the target after preview or after confirmation. Either case stops publication and names the conflicting path. If deleting a mapped file would expose a second file with the same ID, the editor asks the creator to resolve the conflict first.

The editor supports JSON scene paths inside `scenes/` and leaves stale entries in `project.toml` intact. Repairing a mapping remains a manual decision. The [desktop checks](verification.md#game-and-desktop-checks) include play and relocated export with both an existing and a missing mapped file.

## Which animation should repeat?

**SYS-035 through SYS-038, CORE-001 through CORE-007, EDIT-078.** [Preview playback and entity playback](../../crates/toki-core/src/animation.rs) use different clocks. I sampled both controllers on the same three-frame clip with 100 ms holds, starting on frame zero and advancing 100 ms between samples.

| Mode | Preview frame indices | Entity controller indices |
|---|---|---|
| Loop | 0, 1, 2, 0, 1 | 0, 1, 2, 0, 1 |
| Ping-pong | 0, 1, 2, 1, 0 | 0, 1, 2, 0, 1 |
| Once | 0, 1, 2, 2, 2 | 0, 1, 2, 3, 3 |

In the once case the entity controller reports completion and a direct tile-name lookup returns an out-of-bounds error. Gameplay can subsequently select another animation. Decide whether to reverse at the endpoints during play and which pose should be visible at completion. Test entity clips separately from animated terrain.

## What did validation actually check?

**SYS-012, SYS-013, EDIT-020 through EDIT-024, DATA-012.** The [schema registry](../../crates/toki-schemas/src/lib.rs) carries nine asset schemas. The [shared validator](../../crates/toki-tools/src/validation.rs) checks scenes, entities, tilemaps, tilesets, atlases, object sheets, layouts and sound cues. Palettes and dialogs use their asset loaders. Component warnings leave the valid count unchanged. Reference resolution and gameplay behavior require additional checks.

The [background worker](../../crates/toki-editor/src/background_tasks.rs) can report successful completion after file errors have been logged. Inspect the error messages and the valid-file count. Decide whether a scan with findings should produce a distinct job result and whether export should depend on that result.

## What does one movement step mean?

**SYS-080 through SYS-085, CORE-042 through CORE-050, EDIT-105.** I used the [core test fixtures](../../crates/toki-core/tests/support.rs) in a temporary Rust integration test. A 16 by 16 solid player started at (0, 0) on a clear 160 by 160 map. I supplied profile input and ran one fixed step. The obstacle, when present, was a 16 by 16 solid entity at (16, 0).

| Speed | can_move | Input | Obstacle | Resulting position |
|---:|:---:|---|:---:|---|
| 2 | true | Right | No | (2, 0) |
| 2 | false | Right | No | (2, 0) |
| 2 | true | Right and Down | No | (2, 2) |
| 2 | true | Right | Yes | (0, 0) |
| 100 | true | Right | Yes | (100, 0) |

[Movement](../../crates/toki-core/src/game/movement.rs) uses speed per axis per standard step. At a nominal 60 steps per second, speed 100 corresponds to about 6,000 pixels per second along one axis on open ground. The [editor default](../../crates/toki-editor/src/ui/entity_kind_policy.rs) for moving kinds is 100. The ordinary core movement default is 2. Speed units, the movement permission and the choice of collision algorithm are independent decisions. This comparison exercised simulation directly, with no keyboard repeat or frame scheduling involved.

## Where do authoring and loading disagree?

**DATA-033, CORE-031, EDIT-137.** I serialized the test human definition and omitted either `tags` or `description`. Both files passed the registered draft-07 entity schema. The Rust reader reported the missing field in each case.

For player precedence I loaded a scene containing a placed player at (0, 0) with ID 88 and a different entry definition at (32, 32). The live player used the entry definition at (32, 32) and ID 88 was absent from the live entity manager. The placed record remained in the stored scene. The [editor overlay tests](../../crates/toki-editor/src/editor_app_tests.rs) cover suppression of the extra entry sprite separately.

## When does terrain animation start?

**CORE-014, CORE-015, RUN-006, RUN-183.** I advanced a fresh [terrain clock](../../crates/toki-core/src/assets/tile_animation.rs) by 100 ms against a two-frame sequence with 100 ms holds. It returned no frame before synchronization, the first frame just after synchronization and the second after another 100 ms. Adding a second atlas with the same animation name and a 1,000 ms hold made both lookups stay on the second frame after the next 100 ms with that atlas last.

I also ran [First Light](../../example_project/StarfallFerry/assets/tilemaps/01_FirstLight.json) in a 480 by 352 runtime window on a private Xvfb display with software Vulkan and an ALSA null device. I compared the pixels of the 32 by 32 on-screen tiles at zero-based cells (5, 1), (10, 1) and (8, 8). These use the four-frame `wave` sequence with 520 ms holds in [pond.json](../../example_project/StarfallFerry/assets/sprites/pond.json). Each series contained 11 screenshots taken over more than two seconds after the splash or transition.

| How First Light was reached | Distinct images per wave tile | Distinct images at control cell (0, 0) |
|---|---:|---:|
| Started directly with `--scene 01_FirstLight` | 1 | 1 |
| Pressed E to retry that same pond | 4 | 1 |
| Started with `--scene 00_Harbor` and pressed E to sail | 4 | 1 |

The [initial clock](../../crates/toki-runtime/src/app.rs) starts empty. The [scene change path](../../crates/toki-runtime/src/app_scene_runtime.rs) registers the definitions. This difference is visible even when the map and atlas are identical.

## Which changes are visible in the same tick?

**CORE-072 through CORE-074, CORE-090 through CORE-094, CORE-124, CORE-125.** I used a temporary integration test with the public rule system and fixed simulation step. A player started with health 8 of 10. Two HealEntity actions of 5 each in one OnStart batch gave health 12. Two DamageEntity actions of 20 each in another batch removed the player once, while an OnDeath rule incremented a counter twice. The single-request [healing test](../../crates/toki-core/src/game/stat_effects.rs) covers a narrower case.

In a separate run OnStart set a flag, requested dialog D1 and saved to slot 1. An OnUpdate rule gated by that flag requested one point of damage once. OnPlayerMove requested another point of damage, dialog D2 and slot 2. I supplied movement only on the first step.

| Observation | First step | Second step |
|---|---|---|
| Health at the end of the step | 8 | 6 |
| Dialog request | D2 | None |
| Persistence request | Save slot 1 | None |

Frame rules collect before applying the flag. The movement reaction queues its damage after that tick's [stat resolution](../../crates/toki-core/src/game/simulation.rs). Both changes resolve on the second step. The [dialog request field](../../crates/toki-core/src/events.rs) can be replaced when a reactive batch selects a dialog. Persistence retains the first request. The test inspected returned requests without opening a dialog or writing a slot.

## Can a successful save be loaded?

**Update.** The following observations describe the original build. The working version now rejects oversized slot writes, stages replacements and preserves the previous visit on preparation failure. See DATA-053 and CORE-146.

**SYS-125 through SYS-130, DATA-053 through DATA-055, CORE-146.** I used the [save test scene](../../crates/toki-core/tests/support.rs) in a temporary directory, saved to slot 1 and read its metadata. I then set a string flag to 8,388,608 ASCII characters and saved to the same slot. This deliberately large value tests the file-size boundary.

| Operation | First file | Replacement |
|---|---:|---:|
| Size in bytes | 3,564 | 8,392,245 |
| Writer result | Success | Success |
| Read slot 1 metadata | Present | FileTooLarge |
| Read the slot | Within limit | FileTooLarge |

The [slot writer](../../crates/toki-core/src/serialization.rs) serializes all registered scenes, so total project state matters too. Listing metadata for all slots also returned FileTooLarge. Individual reads of other slot numbers have independent paths.

In a second test I changed the main scene's snapshot camera scale from 3 to 7, removed the coins flag from the save and selected an absent scene name. The [core restore](../../crates/toki-core/src/game/scene_restore.rs) returned an error. The main scene's stored scale was now 7. The live coins flag remained set. This test reached the core directly. The runtime has an additional [guard for the named room](../../crates/toki-runtime/src/app_lifecycle.rs) when full room persistence is off.

## What survives leaving a room?

**SYS-123, SYS-124, SYS-128, RUN-015, RUN-025.** Selective synchronization uses the tracked scene and entity IDs. A full synchronization replaces the room's stored set with live entities and rules. The two operations occur before a switch attempt. A separate slot call captures the current visit using a full synchronization.

| Setting | Immediately after loading a visit saved with an ordinary NPC removed | After leaving and returning to that room |
|---|---|---|
| Scene persistence off | NPC absent | NPC present from the retained template |
| Scene persistence on | NPC absent | NPC remains absent |

This comparison follows the runtime test `slot_restores_a_visit_without_overriding_the_project_reentry_setting`. A tracked persistent NPC has its own synchronization path. The row for an ordinary NPC assumes the template existed before the slot operation.

## What if music cannot start at the swap?

**RUN-012, RUN-019 through RUN-021.** I used a temporary implementation of the [transition controller's audio interface](../../crates/toki-runtime/src/app_transition.rs) that always returned an error on playback. With a 100 ms fade, a new track and a successful simulation switch, the controller returned an error before entering fade-in. It was still active and fully opaque. Each of three successive 100 ms advances requested the same swap again. The test isolated controller behavior. A missing track name need not cause an audio error on every backend.

## Which conversation conditions take effect?

**SYS-136 through SYS-142, CORE-156 through CORE-163.** I decoded a structurally valid conversation from JSON and started the [dialog controller](../../crates/toki-core/src/dialog_runtime.rs) with a flag absent. A condition requiring that flag was on the branch node itself, on the choice node and on the Go option. The branch's first alternative had no conditions. The player reached the choice, Go was selectable and confirmation reached the end. The [inspector](../../crates/toki-editor/src/ui/panels/dialog_editor.rs) exposes conditions on individual choices. Branch alternatives have their own working condition path.

| Input on a cancellable end with outcome ok | Completion outcome |
|---|---|
| Confirm the primary entry | ok |
| Select Cancel and confirm | None |
| Back | ok |

A second temporary test used automatically traversed branches pointing to an end. With 62 or 63 branches the end appeared. With 64 or 65 the controller closed during startup even though all four trees passed structural validation. The 64-iteration limit includes checking the final visible node.

## Does a validated scene load?

**SYS-012, DATA-038, DATA-041 through DATA-045, DATA-064 through DATA-067.** I used a draft-07 validator with the refreshed [scene schema](../../crates/toki-schemas/schemas/scene.json) and a temporary Rust integration test decoding the same documents as [Scene](../../crates/toki-core/src/scene.rs). The local project samples included edits in progress. These checks cover file structure only.

| Case | Schema | Reader |
|---|---|---|
| Starfall Ferry | 12 of 12 | 12 of 12 |
| NewProject | 0 of 2 | 2 of 2 |
| TestPalette | 1 of 1 | 1 of 1 |
| Bellwake | 12 of 12 | 12 of 12 |
| Individual ShowUi, HideUi, UpdateUiBinding, ClearFlag, SaveGame and LoadGame actions | Rejected | Accepted |
| FlagSet condition | Rejected | Accepted |
| SetFlag with a raw integer value | Accepted | Rejected |

At first only one Ferry scene passed because some instances omitted collision_box. The updated schema now accepts both omission and explicit null. The table shows the rerun. NewProject included null animation controllers and extra rendering fields. For each synthetic rule I used an otherwise valid scene with one OnStart rule. The raw integer was rejected by the rule reader, which accepts a typed literal or expression. The [schema tests](../../crates/toki-schemas/tests/scene_rule_actions_schema.rs) cover a subset of the full action enum.

## Which menu button will Confirm use?

**CORE-167 through CORE-170.** Using the default [menu controller](../../crates/toki-core/src/menu/controller.rs), I opened the pause root, pressed Down and Confirm to reach Inventory with an empty list. Back appeared selected. Confirm left Inventory open. Down followed by Confirm returned to the pause screen.

The view defaults to the first selectable button, but confirmation defaults to source index zero until a selection is recorded. In the default inventory that index is the dynamic list. Pointer selection maps a rendered row back to its source index before activation.

I also evaluated the [layout function](../../crates/toki-core/src/menu/layout.rs) with the default unscaled appearance. The empty inventory's Back row began at y = 216 with height 42. The panel was 430 pixels high in a 160 by 144 viewport and 489.6 pixels high in a 640 by 576 viewport. This compares the layout function's inputs directly. A game's logical resolution alone does not determine the size supplied to the runtime menu.

## Which widget receives the action?

**SYS-165, CORE-196 through CORE-200, RUN-045 through RUN-047.** I composed a button with enabled_if set to false in a temporary Rust test. The [UI controller](../../crates/toki-core/src/ui_layout.rs) returned a disabled hitbox. A pointer click inside the button returned false. Advancing keyboard focus and activating it emitted the button's event.

Next I focused a button on layout a at order 0, registered layout b at order 1 with an overlapping button, and advanced focus. Keyboard activation emitted a's event. A click at the same position emitted b's event. Both retained a focused widget. A menu command and a widget event both reach [pending UI events](../../crates/toki-runtime/src/runtime_menu.rs). I found no consumer that forwards this list into the current rule triggers.

I also used the [viewport presentation functions](../../crates/toki-runtime/src/viewport/presentation.rs) with the sequence of calls in the [runtime menu pointer path](../../crates/toki-runtime/src/runtime_menu.rs). The example uses an 800 by 600 window and 160 by 144 game at automatic integer scale. The displayed viewport starts at (80, 12) with scale 4.

| Drawn logical position | Window click | After menu conversion | After authored UI conversion |
|---|---|---|---|
| (8, 8) | (112, 44) | (32, 32) | Outside viewport |
| (50, 50) | (280, 212) | (200, 200) | (30, 47) |

Applying only the surface-to-logical conversion to the original window click recovered both drawn positions. The test exercised the coordinate functions, without dispatching a window event.

## What values can a slider show?

**CORE-190, CORE-191, EDIT-199, DATA-080.** I supplied a percentage expression of 100, a step of 60 and a visible value. Composition produced a label of 120%. The [quantizer](../../crates/toki-core/src/ui_layout.rs) rounds a clamped value to the nearest step. The rounded output can exceed the track.

A draft 2020-12 check against the [UI layout schema](../../crates/toki-schemas/schemas/ui_layout.json) rejected the Rust-serialized slider tree on its widget kind, null optional style colors and text_wrap. A minimal image kind with an image_id passed the schema. The runtime widget enum has no image variant. A minimal button kind with a label template failed that schema.

## What changes in a relocated export?

**SYS-169 through SYS-186, RUN-053 through RUN-066.** In an isolated workspace I used the [editor exporter](../../crates/toki-editor/src/project/export.rs) on the [Starfall Ferry project](../../example_project/StarfallFerry/project.toml) with the export tests' placeholder executable. The pack contained 52 files including project.toml. I moved the resulting bundle, ran the runtime configuration functions against the new location and separately built the direct and packed startup states with the corresponding flag declarations. No player preference snapshot was applied.

| Observation | Direct project with named scene | Relocated bundle |
|---|---|---|
| Active scene and registered scene count | 00_Harbor, 12 | 00_Harbor, 12 |
| Initial map dimensions | Same | Same |
| Mixer, display and menu settings | Project values | Same values |
| Initial retries flag | Integer 0 | Absent |
| Transition duration per phase | 180 ms | 250 ms |
| Menu font size in UI theme | 40 px | 30 px |

The [launch settings pass](../../crates/toki-runtime/src/main.rs) reads project.toml before the [archive is mounted](../../crates/toki-runtime/src/app_bootstrap.rs). The bundle root has no loose project.toml. The archive's copy remains available to other code such as palette loading. This test covers the writer, configuration and game startup functions. It does not launch a native exported executable.

I repeated the comparison for all four project directories. Each pair below gives **direct then exported** values before player preferences. The selected scene, audio, display and menu groups matched for every pair. The two theme columns compare whole settings groups, independently of the menu data.

| Project | Declared flags | Transition ms | Remember visits | UI theme | Dialog override |
|---|---:|---:|---|---|---|
| Starfall Ferry | 1 → 0 | 180 → 250 | Off → off | Different | Same |
| Bellwake | 24 → 0 | 190 → 250 | Off → off | Different | Different |
| TestPalette | 0 → 0 | 250 → 250 | Off → off | Same | Same |
| NewProject | 2 → 0 | 250 → 250 | On → off | Same | Same |

Both games write flags in their opening rules. A missing declaration at construction can therefore be masked after the player starts. Compare startup state before running any rules, then repeat when starting at a later scene. The [project checks](examples.md) distinguish loading the content from playing a complete route.

A separate test used the command-line parser, metadata pass, working-directory change and project resource discovery with the same project. Both absolute and relative arguments read the 180 ms setting before the directory change. After it, the absolute path found 12 scenes and resolved resources. The unchanged relative path resolved beneath the project directory again and found zero scenes. See the [launch order](startup.md).

## What does a failed window launch report?

**SYS-196, RUN-073, RUN-096.** I ran the Linux runtime built from the reviewed checkout against the Starfall Ferry project with an absolute project path. I removed `DISPLAY`, `WAYLAND_DISPLAY` and `WAYLAND_SOCKET` for that process. The startup line reported version 0.2.5. Event-loop creation failed with a diagnostic about the missing display and the [main function](../../crates/toki-runtime/src/main.rs) logged a fatal error. The process returned status 0. A launcher checking the exit code alone will count that run as successful.

This check exercised the path before window creation. A later [window creation failure](../../crates/toki-runtime/src/systems/platform.rs) and a [GPU initialization failure](../../crates/toki-runtime/src/app_lifecycle.rs) have their own handling. They need separate checks.

## Which music is playing?

**SYS-219 through SYS-225, RUN-117 through RUN-134.** I used the [runtime audio manager](../../crates/toki-runtime/src/systems/audio_manager.rs) with temporary one-second WAV files and an ALSA null device. I inspected the active handles and the computed gain. This checks playback state and routing without a listening test.

| Operation | Observation |
|---|---|
| Request an unknown track on an empty channel | Successful return, zero streams |
| Start scene channel `music_a` and emit a rule music event | One stream on `music_a` and one on `music` |
| Request an unknown replacement on `music` | Successful return, zero streams on `music`, one on `music_a` |
| Request an uncached custom effect | One new decoded effect in the cache |
| Index a WAV and OGG sharing a stem | The path tables selected WAV in both directories |
| Convert the [fallback music request](../../crates/toki-runtime/src/app_lifecycle.rs) of -10.0 as an amplitude | Silence |
| Initialize with a separate deliberately nonexistent ALSA output | Mixer construction returned a device error |

The [application builder](../../crates/toki-runtime/src/app.rs) requires the mixer to initialize. That consequence follows from inspecting the builder. The device test stopped at the returned mixer error. The [transition failure](#what-if-music-cannot-start-at-the-swap) concerns a returned playback error. An absent ID follows the successful-return path instead.

The [definition editor](../../crates/toki-editor/src/ui/panels/entity_editor/io.rs) searches subdirectories for effects. The [shared audio finder](../../crates/toki-core/src/project_assets.rs), used for runtime playback and inspector choices, looks at immediate files only. A selectable nested cue can therefore be missing at runtime.

## How are equal-depth sprites ordered?

**SYS-227, RENDER-032, RENDER-033.** I created a fresh entity manager 128 times with the same two 16 by 16 static actors inserted as A then B. Both were at the origin and had identical layer and ground contact. After [building requests](../../crates/toki-core/src/game/render_queries.rs) and [sorting](../../crates/toki-core/src/sprite_render.rs), A preceded B in 74 instances and B preceded A in 54. Raising B's layer by one put A first in 128 of 128 additional trials.

The sequence comes from [hash map traversal](../../crates/toki-core/src/entity/storage/runtime.rs). The exact counts can change. This comparison concerns newly constructed worlds. It does not imply flicker between consecutive frames of an unchanged world.

## Can one texture draw on both sides of the player?

**SYS-046, RENDER-006, RENDER-052.** I rendered a two-pixel scene to an offscreen RGBA target using software Vulkan. One opaque white quad occupied the left pixel in the lower terrain pass. A second white quad occupied the right pixel in the upper pass. Black was the clear color. No sprites could hide a pixel.

| Submission order | Cache keys | Left | Right |
|---|---|---|---|
| Lower, upper | A, B | White | White |
| Lower, upper | A, A | Black | White |
| Upper, lower | A, A | White | Black |

[Batch preparation](../../crates/toki-render/src/tilemap_batch_prep.rs) keeps two lists of keys. Each key uses one [set of tile vertices](../../crates/toki-render/src/pipelines/tilemap.rs). A later upload to the same key replaces the earlier geometry before either list draws. The editor and runtime call that shared preparation function. The pixel test exercised the offscreen scene renderer. A map's lower and upper batches can have the same atlas path or indexed material key.

## Which colors does Quantize 4 use?

**SYS-210, SYS-211, RENDER-004.** I compared the [core CPU helper](../../crates/toki-core/src/indexed_presentation.rs) with the actual [post-processing shader](../../crates/toki-render/shaders/post_process.wgsl) on software Vulkan. For each opaque pixel I used the same format for both input and output textures and read back the bytes. Each number below is a repeated RGB component unless shown as a triple.

| Mode and input | CPU helper | RGBA8 unorm | RGBA8 sRGB |
|---|---|---|---|
| None, gray 128 | 128 | 128 | 128 |
| Quantize 4, luminance, gray 128 | 170 | 170 | 73 |
| Quantize 4, RGB distance, white, eight-slot grayscale | 255 | 109 | 175 |
| Default tint, gray 128 | (94, 106, 117) | (94, 106, 117) | (119, 131, 142) |
| GB preset, gray 128 | (139, 172, 15) | (139, 172, 15) | (69, 129, 69) |

Two differences matter. The [GPU uniforms](../../crates/toki-render/src/pipelines/post_process.rs) contain four colors. The CPU RGB-distance helper considers the whole palette. Also an sRGB texture changes the transfer function on sampling and output. A threshold applied to the sampled value can select a different band from the same threshold applied to byte values divided by 255.

The [editor image preview](../../crates/toki-editor/src/rendering/preview.rs) itself uses a GPU scene pass and a presentation blit. The CPU column is a direct helper check. The table cannot establish a difference between the editor window and the game window.

## When does the editor preview follow input?

I ran three isolated tests with a fixed [editor viewport](../../crates/toki-editor/src/scene/viewport.rs). These exercised the calls used by the event handler and the [drag implementation](../../crates/toki-editor/src/scene/viewport_input.rs), without synthesizing desktop keyboard events.

- In an idle scene, the F4 path changed the collision flag from false to true. The scene's render request stayed false. Zooming in set it to true. A window repaint alone can reuse the previous offscreen image.
- With pan speed and camera zoom both one, a horizontal 24-point drag held the original world point under the cursor at native display size. When the display was twice the scene resolution, the world x under the pointer moved from 8 to −4. At three times the resolution the error was 16 world pixels.
- At editing scale 0.8, ten successive one-point deltas moved the camera zero pixels. One ten-point delta moved it eight pixels. Each call truncates the scaled displacement.

The observations explain EDIT-263, EDIT-279 and EDIT-282. See A60 and A61 for the proposed changes.

## Which files does a fresh editor need?

**SYS-272, CORE-225, EDIT-283, EDIT-284.** I called the [ordinary fixed and responsive viewport constructors](../../crates/toki-editor/src/scene/viewport.rs) and [open_project_at_path](../../crates/toki-editor/src/editor_app/project_requests.rs) for the same absolute Starfall Ferry path in a temporary working directory. I left graphics initialization out of this check. The project manager could already parse the manifest in both cases.

| Working directory | Constructors | Remembered path | Title in the editor | Scenes in the UI |
|---|---|---|---|---|
| Initially empty | Both failed to load terrain.json | None | No project open | 1 default |
| Three metadata files added | Both succeeded | StarfallFerry directory | Starfall Ferry | 12 |

The [core loader](../../crates/toki-core/src/resources.rs) expects [terrain.json](../../assets/terrain.json), [creatures.json](../../assets/creatures.json) and [new_town_map_64x64_crossings.json](../../assets/maps/new_town_map_64x64_crossings.json) relative to the editor process's working directory. The [desktop packages](../../.github/workflows/ci.yml) and [installer file list](../../packaging/windows/toki-editor.iss) supply binaries and notices but do not place these assets in a launch directory. This check isolates the dependency before any graphics calls. It does not certify the packages on a target machine.

## What ends a background operation?

**SYS-270, EDIT-286, EDIT-287.** I supplied a controlled [worker](../../crates/toki-editor/src/background_tasks.rs) that panicked and waited for its thread to finish. Two polls returned only the original Started message and then an empty list. The manager still reported a running task and rejected the next export. Normal completed and cancelled tasks have separate passing tests. This was an injected failure. I did not establish that ordinary project validation triggers it.

## What identifies the packaged build?

I exercised the two [build scripts](../../crates/toki-editor/build.rs), [tag check](../../scripts/verify-tag-version.sh) and selected [workflow commands](../../.github/workflows/ci.yml) locally in disposable directories. I supplied controlled Git responses and placeholder executables. No tags, releases or packages were published.

- With no exact tag the consistency check skipped comparison. Both 0.2.5 and v0.2.5 passed. The mismatched v0.2.6 failed. Both build scripts used the package version without Git output, stripped the v in v9.7-2-g123, retained versionA and used the trimmed override v4 verbatim.
- The release notes command found the 0.2.5 entry for both tag spellings and rejected a missing version. The local awk also warned about escaped periods in the expression.
- The Linux portable archive was named `toki-editor-0.2.5-linux-x86_64.tar.gz` for the v0.2.5 tag and `toki-editor--linux-x86_64.tar.gz` for main. The untagged awk substitution removed the entire quoted version line. Both archives retained mode 0644 on executables staged with that mode. This establishes that this step depends on the incoming modes.
- The Windows version step drops the first character of any tag. The final release step copies debug binaries first, then release binaries into the same flat directory. Files with identical names are replaced. These last two observations come from inspection.

## Does a palette size preference affect recoloring?

**SYS-287, EDIT-290, RUN-178, RUN-179, RENDER-094.** In an isolated runtime test I loaded project display settings once with interpolate and once with lenient. The [resource accessor](../../crates/toki-runtime/src/systems/resources.rs) reported the expected preference both times. Both lookups selected the built-in four-entry Sepia palette.

I passed a row of eight opaque canonical grays to the [shared recoloring function](../../crates/toki-core/src/palette.rs). In both modes it reported 36, 72, 109, 145, 182 and 218 as invalid shades. Passing an explicitly expanded eight-slot Sepia ramp to the same function succeeded. The [editor descriptions](../../crates/toki-editor/src/ui/inspector/project/palettes.rs) suggest two distinct outcomes. This was a resource and pixel check, separate from the full-screen post-processing comparison.

## Which map changes reach disk?

**SYS-041 through SYS-045, SYS-049, SYS-059, EDIT-083 through EDIT-098, EDIT-306 through EDIT-326.** I ran three temporary editor tests with the existing fixtures and a disposable copy of [Starfall Ferry](../../example_project/StarfallFerry). The tests called the application and editing functions directly. They left the original game untouched.

I began with a two-by-two map of grass and changed the first live cell to water. [Finishing the stroke](../../crates/toki-editor/src/ui/editor_ui_map_editor.rs) recorded both snapshots. The viewport held water while the draft still held grass. I then tried each operation separately from that same starting state.

| Next operation | First cell in the snapshot sent to the viewport |
|---|---|
| Add a layer | Grass |
| Hide the layer | Grass |
| Toggle Above entities | Grass |
| Add one column at the east edge | Grass |
| Undo the stroke | Grass |
| Undo and redo the stroke | Water |

I repeated the layer addition on [00_Harbor](../../example_project/StarfallFerry/assets/tilemaps/00_Harbor.json). I painted the first cell with the second cell's ID, added a layer and applied [the queued update](../../crates/toki-editor/src/editor_app/map_editor.rs). The viewport and the map written by Save Map both contained the original tile. The new layer was present.

In that copy I also gave an entry a distinctive display name in the in-memory tileset. The [project writer](../../crates/toki-editor/src/project/manager.rs) created `assets/tilesets/00_Harbor.json` with that name. The saved map still referenced `lake.json`. The original shared tileset remained byte-identical and reopening the map restored the old label.

A third test populated two draft layers with the same autotile entry, confirmed its removal, and undid once. The ID `AutoGrass/autotile/terrain` returned to the draft while the modified tileset still lacked the entry. A map history entry stores only the two maps. The modified tileset has separate state.

The [map tools](../../crates/toki-editor/src/ui/panels/map_editor_interactions.rs) also use different sources for the selected tile and physical properties. A brush writes to the active layer. Both Pick Tile and the Drag inspector call [get_tile_name](../../crates/toki-core/src/assets/tilemap.rs), which reads layer zero. Solid and trigger checks visit multiple layers. Selecting a foreground cell can show the ground tile's name beside a collision supplied by another layer.

See [A69 through A73](approvals.md#a69--keep-map-paint-through-layer-edits) for the corresponding decisions.

## Which definition does the editor change?

**SYS-060 through SYS-062, EDIT-295, EDIT-301 through EDIT-304, EDIT-327 through EDIT-337, EDIT-350.** Two isolated tests exercised the [definition browser I/O](../../crates/toki-editor/src/ui/panels/entity_editor/io.rs), [placement categories](../../crates/toki-editor/src/ui/hierarchy.rs) and [runtime kinds](../../crates/toki-core/src/entity/category.rs).

I created two temporary definitions, a in `a.json` and b in `b.json`. I loaded a, changed its internal name to b and called the normal validation and save handlers. Both documents now contained b. The browser displayed two b summaries and its selected key remained a. Passing b to the confirmed delete handler removed `b.json`, left `a.json` intact and removed both summaries. Refresh rediscovered a single b with a's display name. The creation dialog's duplicate check does not run on this save path.

In a second fixture all ten names appeared in the definition editor and six in the placement toolbox.

| Category | Runtime kind | Toolbox group |
|---|---|---|
| npc, the new dialog default | Npc | Absent |
| enemy | Npc | Creatures |
| Creature | Npc | Creatures |
| player | Player | Humans |
| item | Item | Items |
| prop | Npc | Decorations |
| decoration | Decoration | Decorations |
| building | Decoration | Absent |
| trigger | Trigger | Absent |
| projectile | Projectile | Absent |

### Three ways to change health

Code inspection identified another difference between entry points. The [definition component editor](../../crates/toki-editor/src/ui/panels/entity_editor/components.rs) sets the legacy health field. Spawning [fills missing stat keys](../../crates/toki-core/src/entity/model.rs) without replacing existing base and current values. With base 10 and current 6, changing the legacy field to 15 can therefore preserve 10 and 6 on spawn.

The [asset inspector](../../crates/toki-editor/src/ui/inspector/assets.rs) saves changes to disk immediately and updates both stat values when the base differs from the requested value. The [placed instance inspector](../../crates/toki-editor/src/ui/inspector/entities/property_apply.rs) writes both stat maps from the draft, even when the edit was to a different property. If only named health stats exist and the legacy value is absent, applying an unchecked Health field can remove them. See [A74 through A77](approvals.md#a74--preserve-definition-identity-on-rename-and-delete).

## What happens to a shared animation atlas?

**EDIT-356 through EDIT-360, EDIT-376 through EDIT-380, CORE-254 through CORE-256, DATA-127.** I exercised the [animation load and save functions](../../crates/toki-editor/src/ui/panels/animation_editor/io.rs) in three isolated editor tests. Each used its own copy of the [starter](../../crates/toki-editor/templates/top_down_starter).

1. I marked `player/walk_0` solid to track metadata. I then changed just the player's idle duration from 260 to 275 ms and saved. The atlas went from twelve names to six, all prefixed with `player/`. The regenerated walk cell lost the solid flag. I reopened the unchanged villager definition. The two clips that had referenced two and four frames now displayed zero frames each.
2. I supplied 27 distinct horizontal positions numbered 0 through 26 to the authoring model. The final three reloaded as 24, 26, 26. The generated suffix stops at z and a later insertion replaces the earlier position. This checks naming independently of image bounds.
3. I moved the atlas away between loading and saving the player. The saved idle clip retained the two grid positions, had zero tile names and left the animation editor clean. The entity schema requires a nonempty name list.

The atlas dictionary is cleared before inserting the current actor's entries. The definition and atlas also have separate write paths. A successful definition write alone clears the dirty flag. See [A79](approvals.md#a79--preserve-shared-animation-assets-on-save) and [A80](approvals.md#a80--check-clips-before-saving-a-definition).

## What survives a sprite save?

**EDIT-385, EDIT-422, EDIT-433 through EDIT-445.** I used the [sprite browser, loader and writer](../../crates/toki-editor/src/ui/sprite_editor/state_file_io.rs) with copies of project art and tiny temporary sheets. The tests called the handlers directly.

| Operation | Observed result |
|---|---|
| Load the [pond atlas](../../example_project/StarfallFerry/assets/sprites/pond.json) and save without painting | Tile names increased from 757 to 768 as unnamed cells received names. All 12 animated tile definitions disappeared. |
| Load the [terrain atlas](../../example_project/NewProject/assets/sprites/terrain.json) and save without painting | The 25 names and one group remained. The single import record disappeared. |
| Hide Show Cell Grid on a 4 by 2 image with two 2 by 2 cells, then save | The draft still looked clean. The saved atlas had one 4 by 2 cell named left. |
| Open an indexed sheet using sepia on the left, open truecolor on the right, switch back and save | The left sheet became truecolor with no assigned palette. |
| Rename b to fresh | Both filenames changed. The JSON still named b.png. Loading fresh and saving recreated b.png beside fresh.png. |
| Lift an opaque pixel, nudge and save with the selection floating | The source pixel was transparent on disk. Cancel restored it in memory while the editor still reported a clean image. |
| Swap named cells, then undo | The pixel returned to the first cell while the name from the second cell stayed there. |

The save operation uses the visible grid switch to decide sheet dimensions. The workspace shares color and autotile settings across sides. History snapshots cover the image alone. A lift removes pixels from that image until commit or cancellation. The [animation editor's atlas writer](#what-happens-to-a-shared-animation-atlas) is a separate path with different risks. See [A83 through A88](approvals.md#a83--preserve-sprite-metadata-during-pixel-edits).

## Which sprite actions reach history?

**EDIT-026, EDIT-395, EDIT-404, EDIT-418 through EDIT-423.** In an isolated egui context I sent a primary press and release to the [sprite canvas](../../crates/toki-editor/src/ui/panels/sprite_editor/canvas.rs). The brush painted one opaque pixel and Undo was unavailable. After a drag the image held four opaque pixels and Undo was available. The [brush handler](../../crates/toki-editor/src/ui/panels/sprite_editor/tools.rs) brackets a drag with history snapshots. A click can paint outside that bracket.

For a separate exercise I activated the sprite tab through `set_active_tab` and appended two 16-pixel rows to a 16-pixel-high image. The [command service](../../crates/toki-editor/src/editor_services/commands.rs) undid one append, reducing the height from 48 to 32. Passing the matching Control+Z key event to the canvas reduced it to 16. The [window handler](../../crates/toki-editor/src/editor_app.rs) passes events to the UI integration before dispatching its own actions. This experiment reproduced both dispatches in sequence. It did not send an operating system keystroke.

The [panel clipboard path](../../crates/toki-editor/src/ui/panels/sprite_editor/shortcuts.rs) looks for letter-key events. Injecting a raw Control+C event directly at this layer both copied the pixels and selected Ellipse. The desktop adapter in the locked egui-winit 0.32.1 translates recognized clipboard chords to clipboard events and returns before emitting the pressed letter. The application separately handles logical Control+C and Control+V on the active canvas, with no corresponding Control+X branch. A direct panel test therefore cannot establish desktop cut support or which canvas receives a paste in every environment. See [A89](approvals.md#a89--give-each-sprite-command-a-single-dispatch-path).

## Which project owns a draft?

**SYS-290, EDIT-007, EDIT-204, EDIT-490 through EDIT-493.** I called the [editor open and save handlers](../../crates/toki-editor/src/editor_app/project_requests.rs) in an isolated working directory with two independent copies of Starfall Ferry. All writes below went to disposable copies.

| Sequence | Observed on disk |
|---|---|
| Give B an existing `ui/ui_1.json`. In A, start an unsaved ui_1 with a different title and an unsaved conversation. Open B, synchronize both registries and choose Save Project. | B's existing title changed to the one from A. A had no layout file. No conversation was written to B. The conversation was still dirty in memory. |
| In a fresh pair, paint the first cell of 00_Harbor in A with its next tile. Open B, synchronize the map list and process map requests. Inspect the active dirty map and save it. | A's map still held `pond/tile/00_Harbor_0_0`. B's map changed to `pond/tile/00_Harbor_0_1`. |

The [layout autosave](../../crates/toki-editor/src/editor_app/runtime.rs) and [map writer](../../crates/toki-editor/src/editor_app/map_editor.rs) obtain the current project manager at write time. Activating a project swaps scene and view data. It can leave older tool drafts in place. The tests used real editor handlers with no window. The layout experiment exercised Save Project. Play and export call the same autosave helper according to source inspection. See [A91](approvals.md#a91--bind-each-draft-to-its-own-project).

### Switching and naming individual documents

In another isolated test I loaded project metadata with a stored conversation layout and a UI view. I created a new conversation and UI layout with the state constructors used by the [hierarchy](../../crates/toki-editor/src/ui/editor_ui_hierarchy_panel.rs), then [copied view data into project metadata](../../crates/toki-editor/src/editor_services/graph_metadata.rs). The old view keys were absent. The UI map contained just the new ui_1 key. The conversation layout map was empty before rendering the new graph.

I also used the [project asset writer](../../crates/toki-editor/src/project/assets.rs) to save a conversation and a UI layout twice under different IDs. Each pair remained in the asset list. Giving the second conversation the existing first ID passed tree validation and replaced the first file's title. These are isolated writer and state tests. See [A92 and A93](approvals.md#a92--protect-conversation-and-layout-drafts).

## Which graph node changes?

**EDIT-148 through EDIT-154, EDIT-469 through EDIT-472.** Two operations on the [rule graph](../../crates/toki-editor/src/ui/rule_graph.rs) illustrate how draft topology and the executable lists can diverge.

* After I added a detached condition to a two-rule graph there were ten nodes. Adding a trigger produced ten nodes again. The detached condition had disappeared and its ID, 10, now denoted the new OnUpdate trigger. Rebuilding the graph regenerated numeric identity from the rule set.
* I gave two rules the same sequence of two final actions. Both ended at node 2. Replacing that action with PlayMusic changed the first rule. The other retained its item spawn at (10, 20).

The rebuild starts from the executable rule lists. Detached nodes have no corresponding list elements, and a shared node can appear in more than one list. A saved position keyed by node number can later describe a different operation. See [A20](approvals.md#a20--make-graph-execution-order-visible) and [A94](approvals.md#a94--retain-unconnected-work-when-editing-rules).

### Working revision on 24 December 2026

The [scope prompt](../../crates/toki-editor/src/ui/rule_browser/shared.rs) identifies affected rules before publishing a change to multiple consumers. In a disposable Rebloom room the retry increment had 18 consumers. Choosing only `splash_16` kept the other 17 on the original node. A regression test follows the inspector onto the new node and back after Undo. A separate [link document](../../crates/toki-editor/src/editor_services/behaviors/document.rs) records deliberate ownership. A shared suffix alone cannot establish that ownership. See [A105](approvals.md#a105--navigate-large-rooms-and-choose-the-scope-of-a-graph-edit) and [A106](approvals.md#a106--share-gameplay-settings-without-losing-local-exceptions).
