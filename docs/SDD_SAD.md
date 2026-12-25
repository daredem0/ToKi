# Software Design and Architecture Description (SDD/SAD)
## Project: `ToKi`
> Last updated: 2026-04-04

## 1. Purpose

This document describes the implemented architecture of `ToKi` for engineering and maintenance work. It is grounded in the current repository state, not just the roadmap material. The focus is on clear ownership boundaries, especially the split between:

- authored project data
- shared simulation logic
- rendering infrastructure
- runtime orchestration
- editor orchestration

Primary readers:

- engine contributors extending simulation, rendering, or runtime bootstrap
- editor contributors extending project, scene, or map-authoring workflows
- maintainers reviewing whether new work respects existing layer boundaries

### 1.1 Conceptual overview

This subsection provides a narrative introduction before the reference tables that follow. If you already know the codebase, skip to Section 2.

ToKi is a local-first 2D game engine for authoring and playing Game Boy-style top-down games. Two applications share a common substrate: the **editor** lets you author content (scenes, maps, entities, sprites, dialogs, rules), and the **runtime** executes that content as a playable game.

#### The data lifecycle

Content flows through five stages:

1. **Author** — the editor writes structured JSON and TOML files to a project directory.
2. **Persist** — project files (`scenes/*.json`, `entities/*.json`, `assets/tilemaps/*.json`, etc.) are the source of truth for all game content.
3. **Load** — at startup, the runtime (or the editor's preview viewport) reads project files and instantiates live domain objects: `Entity`, `AnimationController`, `RuleRuntimeState`.
4. **Simulate** — `GameState` runs the game loop: movement, collision, rules, AI, dialog, and combat services operate on live state each frame.
5. **Render** — render query services extract sprite requests from live state; these are resolved to UV coordinates, submitted to GPU pipelines, and presented to the screen.

```mermaid
flowchart LR
    A[Author in Editor] --> P[Project Files on Disk]
    P --> L[Load into Domain Objects]
    L --> S[Simulate per Frame]
    S --> R[Render to Screen]
```

Understanding this lifecycle is the key to reading the codebase. Every module participates in one or two of these stages.

#### Why the design-time/runtime split?

Authored data (an `EntityDefinition` on disk) is not the same as live state (an `Entity` in memory). Definitions are reusable templates; entities are mutable instances with position, health, animation progress, and inventory. Keeping them separate means:

- the editor can show a preview without mutating authored data
- scene transitions can re-instantiate entities from definitions without stale state
- save/load operates on runtime state without touching project files
- multiple scenes can reference the same definition with different placements

This split prevents a class of bugs where editing a property in the inspector would silently corrupt the running simulation, or where saving a game would overwrite authored content.

#### Why the service pattern on GameState?

`GameState` is a thin data holder with four focused containers (`WorldState`, `SceneState`, `ProgressState`, `RuntimeState`). Domain logic lives in short-lived services (e.g., `MovementService`, `CombatService`) that borrow only the fields they need. This resolves Rust borrow conflicts — multiple services can borrow disjoint fields simultaneously without `RefCell` or `unsafe` — and keeps each service testable in isolation.

#### Why grouped RuleCommand enums?

Rule actions span many domains (audio, animation, inventory, scene transitions, flags). They are grouped into sub-enums (`AudioCommand`, `EntityCommand`, `ProgressCommand`, etc.) so that adding a new command in one domain requires touching only that domain's sub-enum and its apply function — not the others.

#### Where to start reading code

| Goal | Start here |
|---|---|
| Understanding simulation | `toki-core/src/game/mod.rs` (GameState holder), `toki-core/src/game/simulation.rs` (per-frame tick) |
| Understanding rendering | `toki-core/src/game/render_queries.rs` (what to draw), `toki-render/src/gpu/frame.rs` (how to draw it) |
| Understanding the editor | `toki-editor/src/ui/panels.rs` (center panel dispatch), `toki-editor/src/ui/editor_ui.rs` (state management) |
| Understanding rules | `toki-core/src/rules.rs` (data model), `toki-core/src/game/rules/mod.rs` (execution pipeline) |
| Understanding entities | `toki-core/src/entity/definition.rs` (authored), `toki-core/src/entity/model.rs` (runtime) |

## 2. System Context

`ToKi` is a local-first 2D game-engine workspace for authoring and running Game Boy-style top-down games. The workspace builds three executables.

- `toki-editor`: design-time GUI application for project, scene, map, entity, and object authoring
- `toki-runtime`: runtime application for loading a project or packed game, running the simulation, and presenting audio/video output

- `toki` from `toki-cli` runs [developer commands](developer-cli.md) against saved projects or serves read-only editor requests over stdio.

The applications use these shared libraries.

- `toki-tools` owns safe scene discovery, asset inventory, validation, rule links and inspection queries. The editor retains the document cache, graph editing and save transactions.
- `toki-schemas`: canonical JSON schema payloads
- `toki-core`: domain models, asset models, simulation, collision, scene/rule logic, serialization
- `toki-render`: reusable WGPU rendering infrastructure and text rendering
- `toki-audio` shares cue scheduling, mixing and playback across both applications
- `toki-test-fixtures`: shared test utilities and fixtures for unit/integration testing across crates

High-level context:

```mermaid
flowchart LR
    USER[Developer or Player]
    EDITOR[toki-editor]
    RUNTIME[toki-runtime]
    PROJECT[[Project Directory]]
    PACK[[.toki.pak bundle]]
    SCHEMAS[toki-schemas]
    CORE[toki-core]
    RENDER[toki-render]
    AUDIO[toki-audio]

    USER --> CLI[toki]
    CLI --> TOOLS[toki-tools]
    CLI --> RUNTIME
    EDITOR --> TOOLS
    TOOLS --> SCHEMAS
    TOOLS --> CORE
    TOOLS --> AUDIO
    USER --> EDITOR
    USER --> RUNTIME
    EDITOR --> PROJECT
    EDITOR --> SCHEMAS
    EDITOR --> CORE
    EDITOR --> RENDER
    EDITOR --> AUDIO
    RUNTIME --> AUDIO
    AUDIO --> CORE
    PROJECT --> RUNTIME
    PACK --> RUNTIME
    RUNTIME --> CORE
    RUNTIME --> RENDER
```

The CLI's synchronous host constructs a runtime application with temporary player storage and silent audio. It uses the same fixed-step dispatcher, snapshots and trace as Inspect Play. A window surface or an offscreen texture receives the same runtime passes. A scene query can read an editor snapshot or a saved scene without creating a runtime. The optional editor bridge copies the active scene on demand and processes the request on a worker thread.

Main persisted surfaces:

- `project.toml`: project metadata, runtime settings (display, audio, splash, menu, timing mode, scene transitions)
- `scenes/*.json` holds map references, scene entities, rules, anchors and optional save upgrades.
- `dialogs/*.json` and `ui/*.json` hold conversation trees and interface layouts.
- `.toki/toolbox/` holds reusable interaction presets. The temporary `.toki/pending-save-v1.json` journal supports recovery. The root `.toki/` directory and `.tokiroute` files stay out of packages.
- `entities/*.json`: entity definitions used for placement and spawning
- `assets/tilemaps/*.json`: tilemap assets with tile grid plus map-owned object instances
- `assets/sprites/*.json`: sprite atlases and object sheets
- `assets/palettes/*.json`: 4-color palette definitions for sprite recoloring
- `assets/audio/` contains cue recipes in `cues/`, effect recordings in `sfx/` and tracks in `music/`.
- The per-user ToKi configuration directory holds `toki_editor_config.json` and `views/`. The editor imports the former working-directory configuration once when user preferences are missing.
- `runtime_config.json`: runtime-local persisted settings (audio mix, display) saved per project

## 3. Architectural Overview

The codebase follows a layered architecture with an explicit design-time/runtime split. The most important rule is that authority flows downward:

- schemas define valid serialized shapes
- project files define authored content
- core defines simulation meaning
- render defines GPU execution
- runtime and editor translate external events into core/render calls

### 3.1 Layer stack

```mermaid
flowchart TD
    L1[Schema Layer<br>toki-schemas]
    L2[Project and Persistence Layer<br>project.toml, scenes, entities, tilemaps, atlases, object sheets]
    L3[Core Domain Layer<br>toki-core]
    L4[Presentation Infrastructure<br>toki-render, toki-audio]
    L5[Runtime Shell<br>toki-runtime]
    L6[Editor Shell<br>toki-editor]

    L1 --> L2
    L2 --> L3
    L3 --> L4
    L3 --> L5
    L3 --> L6
    L4 --> L5
    L4 --> L6
```

### 3.2 Layer responsibilities

| Layer | Main artifacts | Responsibility | Must not own |
|---|---|---|---|
| Schema | `crates/toki-schemas/schemas/*.json` | Canonical document shapes | editor flow, runtime simulation |
| Project and persistence | `project.toml`, scene/entity/map/atlas/object-sheet JSON | Authored game content and settings | GPU logic, platform lifecycle |
| Core domain | `toki-core` | Asset models, runtime state, rules, collision, animation, serialization | egui, winit, WGPU orchestration |
| Render infrastructure | `toki-render` | Render targets, pipelines, scene snapshots, text layout | gameplay rules, project scanning |
| Audio infrastructure | `toki-audio` | index clips and cues, schedule requests, mix voices, drive Kira | gameplay and project editing |
| Project tooling | `toki-tools` | validation, document discovery, inspection, live snapshots, input scripts and timing summaries | GUI state, gameplay and GPU execution |
| Developer commands | `toki-cli` | argument parsing, artifact policy, JSON output, exit codes and MCP transport | world updates, evaluation of rules and rendering |
| Runtime shell | `toki-runtime` | startup, resource loading, pack extraction, per-frame execution, audio dispatch | authoring workflows |
| Editor shell | `toki-editor` | project IO, asset scanning, inspector, scene viewport, map editor, validation | authoritative gameplay semantics |

### 3.3 Design-time/runtime split

The key architectural distinction is between authored content and executable state.

Design-time examples:

- `ProjectMetadata`
- `Scene`
- `EntityDefinition`
- `TileMap`
- `AtlasMeta`
- `ObjectSheetMeta`
- `DialogTree`
- `Palette4` (asset form)
- `RuleGraph` (editor-only visual representation)

Runtime examples:

- `GameState`
- `EntityManager`
- `Entity`
- `DialogController`
- `AiRuntimeState`
- `RuleRuntimeState`
- `EffectRuntimeState`
- `GameFlags`
- runtime audio components
- camera follow state
- render snapshots (`SceneData`, `SpriteInstance`, debug shapes)

The editor frequently converts design-time state into runtime-style state for preview and inspection, but the editor does not become the source of truth for simulation semantics. `toki-core` remains authoritative.

## 4. Static View

### 4.1 Workspace dependency view

```mermaid
flowchart TD
    SCHEMAS[crates/toki-schemas]
    CORE[crates/toki-core]
    RENDER[crates/toki-render]
    AUDIO[crates/toki-audio]
    RUNTIME[crates/toki-runtime]
    EDITOR[crates/toki-editor]
    FIXTURES[crates/toki-test-fixtures]

    EDITOR --> SCHEMAS
    EDITOR --> CORE
    EDITOR --> RENDER
    EDITOR --> AUDIO
    RUNTIME --> AUDIO
    AUDIO --> CORE
    RUNTIME --> CORE
    RUNTIME --> RENDER
    FIXTURES --> CORE
```

Practical note:

- the editor depends on `toki-core`, `toki-render`, `toki-audio` and `toki-schemas`
- the runtime depends on `toki-core`, `toki-render` and `toki-audio`
- `toki-test-fixtures` depends on `toki-core` and provides shared test builders and helpers
- project files and schema payloads are the shared contract between both applications

### 4.2 Crate-level decomposition

#### `toki-schemas`

Responsibilities:

- embed canonical schema payloads with `include_str!`
- expose `SCHEMA_FILES` for editor validation
- define the valid serialized shapes for:
  - `scene`
  - `cue`
  - `entity`
  - `atlas`
  - `map`
  - `object_sheet`
  - `palette`
  - `ui_layout`

It intentionally does not:

- scan a project
- validate files itself
- know runtime/editor-specific workflows

#### `toki-core`

`toki-core` is the authoritative domain layer.

Key areas:

| File/module | Responsibility |
|---|---|
| `src/entity/` | runtime `Entity`, `EntityManager`, `EntityBuilder`, `EntityDefinition`, `EntityStorage`, sparse component storage, control roles, AI behavior, movement profiles, entity audio settings, stats, inventory, projectiles, tags |
| `src/game/` | modularized `GameState` with focused submodules (see below) |
| `src/game/rules/` | rule execution engine: trigger collection, condition evaluation, action buffering, command application, entity spawning, target resolution (see below) |
| `src/rules.rs` | rule data model: `Rule`, `RuleTrigger`, `RuleAction`, `RuleCondition`, `RuleTarget`, `RuleSet`, `TriggerContext` |
| `src/flags.rs` | `GameFlags` key-value store with `FlagValue` (Bool, Int, String) for persistent game state |
| `src/ai/` | autonomous entity behavior: `AiSystem`, behavior handlers (wander, chase, run-and-multiply), AI runtime state, separation logic |
| `src/dialog.rs` | `DialogTree`, `DialogNode`, `DialogNodeKind`, `DialogChoice`, `DialogBranch`, `DialogCondition`, validation |
| `src/dialog_runtime.rs` | `DialogController` runtime: start, advance, close dialogs, input handling |
| `src/project_runtime.rs` | shared runtime/project configuration contract: `TimingMode`, `SceneTransitionEffect`, `PostProcessMode`, `ResolvedPostProcessSettings`, `RuntimePostProcessSettings`, `RuntimeSceneTransitionSettings` |
| `src/project_runtime/viewport.rs` | `RuntimeViewportMode` enum: `AspectFit`, `IntegerScale`, `WindowFill` |
| `src/project_assets.rs` | shared project asset discovery, path resolution, and classification helpers |
| `src/project_content.rs` | project content loading helpers |
| `src/menu/` | `MenuSettings`, `MenuAppearance`, `MenuController`, screen/dialog definitions, layout building, visual metrics |
| `src/ui.rs` | generic UI composition blocks plus shared UI action/command model |
| `src/sprite_render.rs` | shared sprite render request, resolution, and failure-reporting pipeline |
| `src/fonts.rs` | `BuiltinFontFamily`, `ProjectFontAsset`, `ProjectFontRegistry`, project-font discovery and built-in family resolution |
| `src/palette.rs` | 4-color palette model, built-in palettes, palette asset I/O, indexed image recoloring |
| `src/scene.rs` | persisted scene document |
| `src/scene_manager.rs` | loaded scene registry and active-scene selection |
| `src/camera.rs` | `Camera`, `CameraController`, `CameraMode` (follow entity or free scroll), projection math, viewport/world coordinate conversion |
| `src/collision.rs` | tile, entity, and map-object collision helpers |
| `src/animation.rs` | `AnimationController`, `ClipPlayback`, `PlayDirection`, `PlaybackEvent`, `LoopMode`, animation clip model |
| `src/sprite.rs` | `SpriteFrame` UV coordinates, sprite definitions |
| `src/events.rs` | `GameEvent` trait, `EventQueue`, `GameUpdateResult`, `SceneSwitchRequest`, `DialogStartRequest`, `PersistenceRequest` |
| `src/timing.rs` | `TimingSystem`, `TimestepIterator`, fixed-timestep accumulator (60 FPS default) |
| `src/serialization.rs` | save/load helpers for runtime and authored data |
| `src/errors.rs` | `CoreError` error type |
| `src/ids.rs` | type-safe ID wrappers: `EntityDefName`, `DialogId`, `SceneId` |
| `src/assets/atlas.rs` | sprite atlas format, tile metadata, `ColorMode` (PaletteIndexed, TrueColor) |
| `src/assets/tilemap.rs` | tilemap format, tile grid, map-owned object instances |
| `src/assets/object_sheet.rs` | named placeable static object definitions |
| `src/asset_cache.rs` | generic `AssetCache<K, V>` for runtime asset caching |
| `src/math/` | coordinate system conversions, camera projection math |
| `src/graphics/` | image data structures, vertex layout definitions |
| `src/resources.rs` | `ResourceManager` for loading atlases and tilemaps from project directories |
| `src/pack.rs` | bundle-manifest and pack-format helpers shared with runtime |

The `src/game/` module is decomposed into focused submodules:

| Submodule | Responsibility |
|---|---|
| `mod.rs` | `GameState` thin holder of `WorldState`, `SceneState`, `ProgressState`, `RuntimeState`, `EffectRuntimeState`; `AudioEvent`, `AudioChannel`; core update loop and audio dispatch |
| `movement.rs` | `MovementService<'a>`: accumulated movement, axis alignment, collision gating, movement audio; borrows entity and scene state directly |
| `combat.rs` | `CombatService<'a>`: stat changes, damage, primary action, hitbox collision detection, projectile updates; borrows world and scene state |
| `interaction.rs` | `InteractionService<'a>`: entity interaction collection, spatial detection (overlap, adjacent, in-front) |
| `scene.rs` | scene loading, entity instantiation, rule initialization |
| `transition.rs` | `SceneTransitionPlanner`: scene transition planning, takes `Scene` by value (no clone); player state preservation across scene switches |
| `animation.rs` | animation state selection, facing direction, locomotion state, directional helpers |
| `input.rs` | input mapping, movement input conversion, `InputSystem` |
| `input_state.rs` | `InputRuntimeState`: key tracking, profile-based input routing, pending action management |
| `ai_runtime.rs` | AI behavior update dispatch |
| `stat_effects.rs` | `StatEffectService<'a>`: stat change requests, capped healing, inventory mutations, entity activation, teleportation, pending despawns |
| `inventory.rs` | pickup collection, item management |
| `render_queries.rs` | `RenderQueryService<'a>`: health bar queries, ground shadows, visible entity collection, sprite render requests, debug data |
| `player_defs.rs` | `PlayerDefinitionConfig` and default player entity definition builder |

Domain logic is implemented as short-lived services that borrow specific fields from `GameState` rather than as `impl GameState` methods. Each service is constructed per-call by borrowing the fields it needs (`&mut WorldState`, `&mut SceneState`, etc.) and dropped immediately after. This keeps `GameState` as a thin data holder and allows disjoint borrows without `RefCell`.

The `src/game/rules/` submodule is decomposed further:

| Submodule | Responsibility |
|---|---|
| `mod.rs` | `RuleRuntimeState`, `RuleSystem`, grouped `RuleCommand` enum, rule update orchestration, fired-once tracking |
| `engine.rs` | rule engine execution pipeline |
| `events.rs` | event types: `CollisionEvent`, `DamageEvent`, `DeathEvent`, `InteractionEvent`, `DialogCompletionEvent`, `TileTransitionEvent` |
| `evaluation.rs` | condition evaluation against runtime state |
| `collectors.rs` | rule command collection by trigger type |
| `actions.rs` | action buffering before application |
| `commands.rs` | command application to game state |
| `transitions.rs` | tile transition detection (enter/exit) |
| `tiles.rs` | tile overlap utilities |
| `spawning.rs` | entity spawning from rule actions |
| `target.rs` | target resolution for rule actions |
| `animations.rs` | animation application from rule actions |
| `reactive.rs` | reactive rule patterns |

Important authority rules:

- `EntityDefinition` defines default entity behavior and presentation
- `Scene` defines scene composition and control-role assignment
- `TileMap` defines map tiles and map-owned objects
- `GameState` owns live runtime truth and is the only authoritative simulation surface

#### `toki-render`

`toki-render` owns WGPU-specific rendering infrastructure.

Key areas:

| File/module | Responsibility |
|---|---|
| `src/backend.rs` | Five focused backend traits: `RenderFrameControl`, `TextureBackend`, `SpriteBackend`, `TextBackend`, `ShapeBackend`; plus `Rect` and `SceneClipRect` |
| `src/scene.rs` | `SceneData`, `SpriteInstance`, `DebugShape`, `OverlayShape`, scene submission; `SceneSpriteBatchKey` uses `PathBuf` for texture keys |
| `src/gpu/mod.rs` | `GpuState` orchestration: WGPU device/queue/surface, multi-pipeline management, sprite batching, post-processing; implements all backend traits |
| `src/sprite_batch_order.rs` | `OrderedDrawBatch` for texture-keyed sprite batch ordering |
| `src/targets.rs` | `RenderTarget`, `OffscreenTarget`, `SurfaceProvider` |
| `src/pipelines/sprite.rs` | `SpritePipeline` for 2D sprite rendering with per-texture batching |
| `src/pipelines/tilemap.rs` | `TilemapPipeline` for tile-based map rendering |
| `src/lighting.rs`, `src/pipelines/airborne.rs` | Shared world lighting, rain and fog composition, depth-ordered leaf and ember instances |
| `src/pipelines/post_process.rs` | `PostProcessPipeline` with effects: tint, brightness/saturation, quantize, ordered dither, Game Boy palette, vignette |
| `src/pipelines/debug.rs` | `DebugPipeline` for debug geometry (used by world underlay, debug overlay, UI shapes) |
| `src/text/mod.rs` | `GlyphonTextRenderer` for glyph-based text layout and anchoring, `TextBackgroundRect`; text buffer keys use `Arc<str>` for clone-free cache sharing |
| `src/per_frame_lru.rs` | `PerFrameLruCache<K, V>` — generic per-frame LRU cache with capacity-bounded eviction; used for texture pipeline cache to prevent unbounded growth |
| `src/texture.rs` | `GpuTexture` loading and management |
| `src/draw.rs` | low-level sprite draw helpers including flip handling |
| `src/vertex.rs` | vertex layout types |
| `src/errors.rs` | `RenderError` error type |
| `src/wgpu_utils.rs` | WGPU helper functions: device/surface creation, texture bindgroups, present mode selection |

Render backend trait surface (five focused traits):

`RenderFrameControl` — frame lifecycle:
- `set_scene_clip_rect`, `update_projection`, `set_post_process_settings`, `set_vsync`, `set_tilemap_render_enabled`, `resize`, `draw`, `update_tilemap_vertices`

`TextureBackend` — asset loading:
- `load_tilemap_texture`, `load_tilemap_texture_rgba8`, `load_sprite_texture`, `load_sprite_texture_rgba8`, `load_font_file`

`SpriteBackend` — sprite submission:
- `clear_sprites`, `add_sprite`, `add_sprite_with_texture`, `add_sprite_with_texture_rgba8`

`TextBackend` — text submission:
- `clear_text_items`, `add_text_item`

`ShapeBackend` — shape submission per render lane (world underlay, debug, UI):
- each lane: `clear_*_shapes`, `add_*_rect`, `add_filled_*_rect`, `finalize_*_shapes`
- all shape methods take `Rect` and `[f32; 4]` color

`GpuState` implements all five traits. Consumers may depend only on the subset of traits they require, following the Interface Segregation Principle.

`GpuState` manages multiple `SpritePipeline` instances keyed by `PathBuf` (`sprite_pipelines_by_texture`) to support multi-atlas entity rendering. `PerFrameLruCache` bounds growth by evicting pipelines for textures not referenced in a recent frame. It also maintains separate `DebugPipeline` instances for world underlay, debug overlay, UI rectangles, and UI debug layers.

Render orchestration:

- `SceneRenderer` is the editor-side rendering abstraction for mixed textures/atlases
- `GpuState` is the runtime rendering path
- both are valid entrypoints; shared sprite extraction and shared UI composition reduce drift, but tilemap/offscreen orchestration is still split between them (see Section 8.2)

#### `toki-runtime`

`toki-runtime` is the runtime shell. It turns project or pack data into a running simulation.

Key areas:

| File/module | Responsibility |
|---|---|
| `src/main.rs` | CLI parsing (`--project`, `--scene`, `--map`, `--pack`, `--splash-duration-ms`, `--splash-hide-branding`), runtime config loading, derived-version startup log |
| `src/app.rs` | runtime shell wiring, `RuntimeLaunchOptions`, `RuntimeDisplayOptions`, `RuntimeAudioMixOptions`, `RuntimeTransitionOptions`, `RuntimeFlagSettings`, top-level `App` state; `AppBuilder` builder pattern for staged initialization |
| `src/app_bootstrap.rs` | startup-state construction from project or pack |
| `src/app_lifecycle.rs` | winit lifecycle, resize/input/redraw handling |
| `src/app_splash.rs` | splash policy, layout, and splash rendering helpers |
| `src/app_tick.rs` | per-frame simulation and render orchestration |
| `src/app_timing.rs` | fixed and delta clocks, stall recovery and automatic pause on window inactivity |
| `src/app_transition.rs` | `SceneTransitionController`, scene-switch orchestration |
| `src/app_presenter.rs` | frame presentation and surface management |
| `src/app_scene_runtime.rs` | scene execution bridge between app and `GameState` |
| `src/app_runtime_settings.rs` | `RuntimeMenuOverlay`, runtime settings integration |
| `src/app_runtime_display_settings.rs` | live display settings: viewport mode switching, zoom, resolution, camera sync |
| `src/app_runtime_persistence.rs` | `runtime_config.json` save/load for persisting audio mix and display settings across sessions |
| `src/pack.rs` | `.toki.pak` extraction and validation |
| `src/runtime_menu.rs` | runtime menu/dialog rendering and UI command application |
| `src/systems/resources.rs` | runtime resource loading for atlases, object sheets, tilemaps, and textures |
| `src/systems/game_manager.rs` | key translation and bridge into `GameState` |
| `src/systems/camera_manager.rs` | follow camera and visible-chunk updates |
| `src/systems/rendering.rs` | render submission and projection updates |
| `src/systems/audio_manager.rs` | single output device, cue session, legacy SFX channels and scene music |
| `src/systems/asset_loading.rs` | preload planning and decoded-project caching |
| `src/systems/frame_limiter.rs` | frame limiting when vsync is disabled |
| `src/systems/platform.rs` | platform/window hooks |
| `src/systems/performance.rs` | HUD/console/frame stats |
| `src/viewport/layout.rs` | viewport layout computation |
| `src/viewport/presentation.rs` | logical-to-physical viewport mapping |
| `src/viewport/runtime_state.rs` | active viewport configuration state |

`RuntimeLaunchOptions` aggregates all runtime configuration:

| Field | Purpose |
|---|---|
| `project_path` / `pack_path` | source of project or pack data |
| `scene_name` / `map_name` | starting scene and map |
| `scene_persistence` | whether to persist scene state |
| `splash` | splash screen duration, branding, custom logo |
| `audio_mix` | master, music, movement, collision and four cue bus percentages |
| `display` | resolution, zoom, viewport mode, vsync, target FPS, timing mode, health bars, shadows, palette override, post-process |
| `transition` | default scene transition effect and duration |
| `flags` | initial game flag settings |
| `menu` | menu screen and dialog definitions |
| `dialog_appearance` | dialog visual styling |

Current runtime boundary:

- runtime can start from a project directory or a packed bundle
- runtime loads a chosen scene/map instead of only a demo bootstrap
- runtime renders multi-atlas entities and map-owned object-sheet instances
- runtime applies project-level audio mix and community splash/version policy
- runtime persists audio and display settings to `runtime_config.json` and restores them on restart

#### `toki-editor`

`toki-editor` is the design-time shell.

Key areas:

| File/module | Responsibility |
|---|---|
| `src/main.rs` | editor bootstrap and logging setup |
| `src/editor_app.rs` | top-level orchestration: `EditorApp`, `EditorCore`, `EditorSessionState`, `EditorResourceCache`, `EditorPlatform` |
| `src/editor_app/session.rs` | scene/map synchronization and viewport loading |
| `src/editor_app/project_requests.rs` | project requests, working document capture and acknowledgement |
| `src/editor_app/project_switch.rs` | Save, Discard or Cancel, candidate setup, session replacement and retirement |
| `src/editor_app/new_project.rs` | new-project creation flow and modal workflow |
| `src/editor_app/runtime.rs` | common save check for play, inspection and export, runtime discovery and launch |
| `src/editor_app/background_tasks.rs` | background job scheduling |
| `src/editor_app/map_editor.rs` | map editing flow orchestration |
| `src/config.rs` | `EditorConfig`: window size, panel settings, grid settings, camera settings, recent projects |
| `src/logging.rs` | `LogCapture` for in-editor log display |
| `src/rendering/window.rs` | `WindowRenderer` (WGPU + egui integration) |
| `src/editor_grid.rs` | snapping and grid visualization |
| `src/editor_types.rs` | common editor types |
| `src/editor_viewport.rs` | editor viewport abstractions |
| `src/editor_sprite_preview.rs` | sprite preview rendering |
| `src/editor_tab_strip.rs` | tab strip UI component |
| `src/project/project_data.rs` | `project.toml` model, runtime settings, project-level audio mixer settings, `SceneGraphLayout` |
| `src/project/manager.rs` | project candidates, session identity, loaded assets and save requests |
| `src/project/save.rs` and `src/project/map_documents.rs` | validation and serialization of changed project documents and associated map files |
| `src/project/files.rs` | project-relative paths, expected file contents, staging, publication and journal recovery |
| `src/project/scene_deletion.rs` | reversible scene removal and the matching saved and working metadata |
| `src/project/assets.rs` | discovery of scenes, tilemaps, sprite atlases, object sheets, audio, entities, palettes |
| `src/project/export.rs` | hybrid bundle export and runtime-config emission |
| `src/project/settings.rs` | project settings management |
| `src/project/templates.rs` | `ProjectTemplateKind` for new project creation |
| `src/editor_services/commands.rs` | shared history routing for menu state, commands and unconsumed shortcuts |
| `src/editor_services/documents.rs` | working document selection, draft ownership and acknowledgement after save |
| `src/editor_services/graph_metadata.rs` | project graph drafts and personal view persistence |
| `src/editor_services/flags.rs`, `flag_refs.rs` and `flag_assets.rs` | explicit flag operations, reference discovery, reversible edits and pending files |
| `src/editor_services/behavior.rs` and `rule_links.rs` | interaction capture, typed rule references, placement preview and commit |
| `src/scene/viewport.rs` | offscreen viewport, scene/map rendering bridge, preview overlays |
| `src/scene/viewport_math.rs` | coordinate transformations |
| `src/scene/viewport_input.rs` | viewport input handling |
| `src/scene/viewport_prepare.rs` | scene preparation for rendering |
| `src/scene/viewport_assets.rs` | asset loading for viewport |
| `src/scene/viewport_ui.rs` | viewport UI overlays |
| `src/scene/overlays.rs` | debug and editing overlays |
| `src/scene/view_models.rs` | scene view model data |
| `src/ui/editor_ui.rs` | editor UI state, tab management, selection model |
| `src/ui/editor_ui_*.rs` | UI sub-modules: `animation_authoring`, `animation_editor`, `asset_palette`, `dialog_editor`, `entity_editor`, `graph`, `hierarchy_panel`, `map_editor`, `menu_editor`, `scene_tree`, `sprite_editor` |
| `src/ui/editor_domain.rs` | shared editor-domain helpers and vocabulary |
| `src/ui/editor_context.rs` | `EditorContext` trait with domain-focused implementations; each context implementation exposes only the references the consumer needs |
| `src/ui/inspector_trait.rs` | `Inspector` trait, `InspectorContext` for domain-specific panels |
| `src/ui/undo_redo.rs` | project commands and bounded history |
| `src/ui/map_history.rs` | map-local strokes and reversible changes to autotile entries |
| `src/ui/action_editor.rs` and `rule_validation.rs` | shared action fields and diagnostics for the flat, graph and scene graph editors |
| `src/ui/rule_graph_edits.rs` | reconciliation of changed rules with existing graph nodes and edges |
| `src/ui/playtest.rs` | Inspect controls, isolated child sessions, route handling and navigation to a recorded evaluation |
| `src/ui/inspector/` | inspector routing across domain-specific inspectors |
| `src/ui/inspector/domain_inspectors/` | type-specific inspectors: entity, entity definition, map, menu, scene, scene anchor, scene commands, scene helpers, scene player entry, rule graph node |
| `src/ui/inspector/entities/` | detailed entity property editing: multi-edit, property editor, property apply, runtime view, helpers, types |
| `src/ui/inspector/menu_editor/` | menu/dialog authoring inspector with appearance, entry, screen, dialog sub-editors, helpers, operations |
| `src/ui/inspector/animation_editor.rs` | animation clip editing in inspector |
| `src/ui/inspector/sprite_editor.rs` | sprite/animation frame editing in inspector |
| `src/ui/inspector/rules_graph/` | visual rule graph node editing: trigger, condition, action, shared editors, context |
| `src/ui/inspector/rules_flat.rs` | flat rule list view |
| `src/ui/inspector/rules.rs` | rule inspector routing |
| `src/ui/inspector/rules_support.rs` | rule editing support helpers |
| `src/ui/inspector/assets.rs` | asset inspector |
| `src/ui/inspector/project/` | project settings and flag operations |
| `src/ui/inspector/dialog_editor.rs` | dialog inspector |
| `src/ui/inspector/map_editor.rs` | map inspector |
| `src/ui/inspector/entity_editor.rs` | entity inspector |
| `src/ui/panels.rs` | central panel routing across scene, map, graph, sprite, animation, dialog, entity, and menu surfaces |
| `src/ui/panels/scene_viewport.rs` | scene viewport rendering panel |
| `src/ui/panels/scene_graph.rs` | scene graph tree visualization |
| `src/ui/panels/scene_graph_canvas.rs` | graph visualization canvas |
| `src/ui/panels/scene_graph_layout.rs` | graph layout algorithm |
| `src/ui/panels/scene_graph_editors.rs` | graph node editors |
| `src/ui/panels/scene_graph_validation.rs` | graph validation |
| `src/ui/panels/map_editor.rs` | tilemap editor panel |
| `src/ui/panels/map_editor_preview.rs` | map preview rendering |
| `src/ui/panels/map_editor_interactions.rs` | map painting and object placement |
| `src/ui/panels/menu_editor.rs` | visual menu/dialog preview surface |
| `src/ui/panels/dialog_editor.rs` | dialog tree visual editor panel |
| `src/ui/panels/animation_editor/` | animation clip authoring: toolbar, clip list, frame sequence, atlas grid, preview, dialogs, I/O |
| `src/ui/panels/entity_editor/` | entity browser and editor: toolbar, browser, components, components core, details, dialogs, I/O, widgets |
| `src/ui/panels/sprite_editor/` | pixel art sprite editor: toolbar, canvas, layout, tools, shortcuts, dialogs |
| `src/ui/entity_editor/` | entity editor state management: state, edit state, defaults, dialogs, toggles, types |
| `src/rule_graph_ui.rs` | `RuleGraph` rendering, `RuleGraphNode`, `RuleGraphEdge`, `RuleGraphChain`, validation |
| `src/ui/rule_graph.rs` | rule graph data structure (re-exported from crate root) |
| `src/ui/hierarchy.rs` | left navigation for scenes, maps, and entity palette |
| `src/ui/menus.rs` | file/edit menu bar |
| `src/ui/panel_layout.rs` | panel layout management |
| `src/ui/interactions/selection.rs` | scene-entity selection and drag-move |
| `src/ui/interactions/placement.rs` | entity placement previews and placement validation |
| `src/ui/interactions/map_paint.rs` | map brush/fill/pick logic |
| `src/ui/interactions/map_objects.rs` | map-object placement, hit-testing, movement, and deletion |
| `src/ui/interactions/sprite_paint.rs` | sprite pixel painting interactions |
| `src/ui/interactions/grid.rs` | grid snapping |
| `src/ui/interactions/camera.rs` | viewport camera pan/zoom |
| `src/ui/sprite_editor/` | pixel art sprite state machine: canvas state, dual canvas, cell editing, file I/O, undo/redo history, floating selection, selection, viewport, types |
| `src/ui/widgets/` | custom egui widgets, separator styles |
| `src/background_tasks.rs` | `BackgroundTaskManager`, `BackgroundTaskUpdate` |
| `src/fonts.rs` | font management for editor and previews |
| `src/validation.rs` and `src/validation/` | file, schema, decode, layout and icon reference checks |

Current editor boundary:

- scene composition and map editing are separate workflows
- project settings, including runtime display/audio settings, are edited in the right-side project panel
- runtime menu and dialog authoring is handled through the dedicated Menu Editor plus the shared right-side inspector
- dialog trees are authored through a dedicated visual dialog editor panel
- entity definitions are authored through a dedicated entity editor panel with browser, component editing, and detail views
- animation clips are authored through a dedicated animation editor panel with atlas grid, frame sequence, and preview
- sprite art is authored through a dedicated pixel art sprite editor with canvas tools and undo/redo
- scene rules can be viewed as a flat list or as a visual node graph with trigger/condition/action nodes
- the map editor operates as an independent asset editor, not a scene-dependent mode

#### `toki-test-fixtures`

Shared test utilities and fixtures for unit/integration testing across crates. Depends on `toki-core` and provides builders and helpers for constructing test entities, scenes, and game state without duplicating setup logic across test suites.

## 5. Domain Model Decomposition

### 5.1 Project and asset model

```mermaid
flowchart TD
    PM[ProjectMetadata]
    PA[ProjectAssets]
    SCN[Scene]
    ED[EntityDefinition]
    TM[TileMap]
    AT[AtlasMeta]
    OS[ObjectSheetMeta]

    PM --> PA
    PA --> SCN
    PA --> ED
    PA --> TM
    PA --> AT
    PA --> OS
```

Key authored asset meanings:

| Model | Meaning |
|---|---|
| `ProjectMetadata` | project-level metadata, runtime splash and audio mix, editor recents/layouts |
| `ProjectAssets` | discovered asset inventory used by editor tooling |
| `Scene` | scene composition: map references, scene entities, scene rules, optional camera overrides |
| `EntityDefinition` | reusable entity archetype: category, visuals, defaults, audio defaults |
| `TileMap` | tile grid plus persisted map-owned object instances |
| `AtlasMeta` | named tile metadata including solid/trigger flags, UV layout, `ColorMode` (PaletteIndexed or TrueColor) |
| `ObjectSheetMeta` | named placeable static object definitions extracted from a sprite sheet |

### 5.2 Entity model

The entity model separates identity from behavior.

Identity and behavior concepts:

| Concept | Owned by | Meaning |
|---|---|---|
| `category` | `EntityDefinition` / `Entity` | generic authored taxonomy such as human or creature |
| `EntityKind` | runtime `Entity` | internal runtime mechanics classification: `Player`, `Npc`, `Item`, `Decoration`, `Trigger`, `Projectile` |
| `control_role` | scene entity / runtime `Entity` | whether a placed entity is the current player character: `LegacyDefault` (resolves to `None`), `None`, `PlayerCharacter` |
| `movement_profile` | entity behavior | how an entity responds to input: `LegacyDefault` (resolves based on control role), `None`, `PlayerWasd` |
| `ai_behavior` | entity behavior via `AiConfig` | autonomous behavior such as `None`, `Wander`, `Chase`, `Run`, `RunAndMultiply` |
| `tags` | `EntityDefinition` / `Entity` | arbitrary string tags for rule conditions and dialog conditions |

This separation matters:

- a creature can be player-controlled
- a human can be AI-controlled
- movement behavior is not equivalent to player identity
- runtime player semantics derive from `control_role`, not from authored category

Entity attribute decomposition:

`EntityAttributes` groups runtime properties into three focused sub-structs:

| Sub-struct | Fields | Purpose |
|---|---|---|
| `EntityGameplay` | `health`, `stats` (`EntityStats` with base/current maps), `speed`, `solid` | gameplay-relevant numeric state |
| `EntityRendering` | `visible`, `has_shadow`, `palette_override`, `animation_controller`, `render_layer`, `static_object_render`, `grounding` (`EntityGrounding` with origin + `EntityFootprint`) | visual presentation state |
| `EntityBehavior` | `active`, `can_move`, `interactable`, `interaction_reach`, `ai_config`, `movement_profile`, `has_inventory` | behavioral flags and configuration |

Entity capabilities beyond identity:

| Concept | Owned by | Meaning |
|---|---|---|
| `EntityStats` | `EntityGameplay` | named stat values (health, attack power, custom stats) with base and current value maps |
| `Inventory` | sparse storage | item collection as `HashMap<String, u32>` (item ID to count) |
| `PickupDef` | sparse storage | defines an entity as a collectible item with `item_id` and `count` |
| `PrimaryProjectileDef` | sparse storage | projectile configuration for entities that can shoot |
| `ProjectileState` | sparse storage | runtime projectile tracking (velocity, lifetime, damage, owner) |
| `CollisionBox` | `Entity` | optional collision shape |
| `interactable` | `EntityBehavior` | whether the entity can be interacted with, plus `interaction_reach` distance |
| `EntityAudioComponent` | `EntityStorage` (separate map) | footstep tracking, per-entity audio runtime state |

Entity storage architecture:

`EntityStorage` uses a hybrid approach with mandatory and sparse components:

| Storage | Contents |
|---|---|
| `entities: HashMap<EntityId, Entity>` | mandatory entity data (position, size, kind, attributes, tags) |
| `audio_components: HashMap<EntityId, EntityAudioComponent>` | per-entity audio runtime state |
| `components: OptionalComponentRegistry` | sparse maps for optional components via `SparseComponentMap<T>` |

`OptionalEntityComponents` bundles the sparse fields: `primary_projectile`, `projectile`, `pickup`, `inventory`.

Entity definition structure:

`EntityDefinition` groups authored properties into focused sub-definitions:

| Sub-definition | Purpose |
|---|---|
| `RenderingDef` | size, render layer, visibility, shadow, palette override, static object rendering |
| `AttributesDef` | health, stats, speed, solidity, interactability, AI config, movement profile, projectile, pickup, inventory |
| `CollisionDef` | collision shape configuration |
| `AudioDef` | movement and collision files, radius, trigger mode and optional actor cues |
| `AnimationsDef` | animation clip definitions per state (via `AnimationClipDef`) |

### 5.3 Map model

`TileMap` owns both terrain tiles and static map objects.

```mermaid
flowchart LR
    TM[TileMap]
    T[tiles: Vec<String>]
    MO[objects: Vec<MapObjectInstance>]
    AT[AtlasMeta]
    OS[ObjectSheetMeta]

    TM --> T
    TM --> MO
    T --> AT
    MO --> OS
```

`MapObjectInstance` currently stores:

- `sheet`
- `object_name`
- `position`
- `size_px`
- `visible`
- `solid`

This means map objects are persisted as part of the map asset, not as scene entities.

### 5.4 Audio model

A project can use raw sound IDs and [cue recipes](../crates/toki-schemas/schemas/cue.json) together. The [authoring guide](game-authoring.md#add-sound-cues) covers the editor workflow. Recordings use a filename stem. The separate cue namespace uses the authored ID inside the JSON file.

| Boundary | Responsibility |
| --- | --- |
| [Core](../crates/toki-core/src/audio/mod.rs) | Portable cue data, validation and typed requests. The simulation owns the order and location of events. |
| [Catalog](../crates/toki-audio/src/catalog.rs) and [clip bank](../crates/toki-audio/src/output.rs) | Resolve files under the selected content root. Prepare playable alternatives, retaining a stream path for long loop recordings. A missing, ambiguous or undecodable clip produces a diagnostic. |
| [Planner](../crates/toki-audio/src/planner.rs) | Use the visit and visual tick for delays. Apply ordered cancellations before draining due events. Track cooldown and variation state per cue and source independently of gameplay randomness. |
| [Mixer](../crates/toki-audio/src/mixer.rs) | Reconcile desired loop slots, allocate up to 64 voices, pan by horizontal displacement and combine distance, trim, event strength, master and bus volume. |
| [Output](../crates/toki-audio/src/output.rs) | Own handles and report individual completions and failures. Runtime music and legacy channels use the same Kira manager. An unavailable device selects silent output. Tests can record commands or render samples through a capture backend. |
| [Editor](../crates/toki-editor/src/ui/audio/window.rs) | Keep a project-scoped library and independent audition session. Check the original file before committing edits or replaying undo. |

**One-shots.** The combat service emits one swing per accepted attack and snapshots the selected impact for each projectile. Stat resolution emits impacts only for weapon damage that actually lowered health. The victim contributes hurt or death before despawn. Movement, AI and rules use the same distance and completed-loop triggers. A footstep or collision cue takes precedence over its corresponding raw file. Frame markers follow every frame entered, including multiple crossings in a tick. Loading a pose does not count as a fresh play.

**Continuous layers.** Each advancing update supplies the current weather mix and enabled scene emitters. Weather samples the simulation's rain level and recent wind velocities. A loop's stable slot identifies it across volume, position and listener changes. Short ramps smooth changes. A disappearing slot fades out and a returning slot can resume the same voice during its fade. Failed starts free their reservations. A failed layer waits until reactivation before retrying.

**Lifetime.** A visit change, clock rewind or explicit restore clears pending audio and stops outgoing voices. A gameplay pause freezes world voices and allows immediate UI cues. Inspect reports recent playback decisions outside the gameplay snapshot. Output completion, failure and mute do not modify game state.

**Compatibility.** Raw `PlaySound` movement still overlaps and collision still replaces the previous sound on its channel. Raw attenuation uses sprite origins and the existing hearing radius. Cues use entity centres and an optional pixel radius. `BackgroundMusic` and the existing scene transition code retain ownership of their music channels. The four additional percentages under `runtime.audio.cues` each default to 100.

### 5.5 Rules model

Rules enable scene-specific behaviors without code changes. Each scene can define rules that respond to triggers and execute actions.

| Component | Purpose |
|---|---|
| `Rule` | named rule with trigger, conditions, actions, priority, one-time flag, enabled flag, log flag |
| `RuleTrigger` | event that activates the rule |
| `RuleCondition` | prerequisite checks before action execution |
| `RuleAction` | effect to apply when rule fires |
| `RuleTarget` | resolution strategy for which entity an action/condition applies to |
| `TriggerContext` | carries `trigger_self` and `trigger_other` entity IDs for contextual resolution |
| `RuleRuntimeState` | per-scene runtime state: fired-once tracking, velocity overrides, per-frame event buffers, tile position tracking |

Rule structure fields:

| Field | Default | Purpose |
|---|---|---|
| `id` | — | unique identifier |
| `enabled` | `true` | whether the rule is active |
| `priority` | `0` | execution order (higher first) |
| `once` | `false` | fire only on first trigger |
| `log_enabled` | `false` | debug logging for this rule |
| `trigger` | — | activation event |
| `conditions` | `[]` | prerequisite checks |
| `actions` | `[]` | effects to apply |

Supported triggers:

- `OnStart` - scene initialization
- `OnUpdate` - every frame
- `OnPlayerMove` - player movement input
- `OnKey { key: RuleKey }` - specific key press (Up, Down, Left, Right, DebugToggle, Interact, AttackPrimary, AttackSecondary, Inventory, Pause)
- `OnCollision { entity }` - entity collision event (optional target filter)
- `OnDamaged { entity }` - entity receives damage (optional target filter)
- `OnDeath { entity }` - entity health reaches zero (optional target filter)
- `OnTrigger` - trigger zone activation
- `OnInteract { mode, entity }` - entity interaction event with spatial mode (Overlap, Adjacent, InFront) and optional target filter
- `OnDialogComplete { dialog_id, outcome_id }` - dialog completed with specific outcome
- `OnTileEnter { x, y }` - entity enters a specific tile
- `OnTileExit { x, y }` - entity exits a specific tile

Supported conditions:

| Condition | Purpose |
|---|---|
| `Always` | unconditionally true |
| `TargetExists { target }` | check that target entity exists |
| `KeyHeld { key }` | check if a key is currently held |
| `EntityActive { target, is_active }` | check entity active state |
| `HealthBelow { target, threshold }` | entity health below threshold |
| `HealthAbove { target, threshold }` | entity health above threshold |
| `TriggerOtherIsPlayer` | the other entity in the trigger context is the player |
| `EntityIsKind { target, kind }` | entity matches an `EntityKind` |
| `TriggerOtherIsKind { kind }` | trigger-other matches an `EntityKind` |
| `EntityHasTag { target, tag }` | entity has a specific tag |
| `TriggerOtherHasTag { tag }` | trigger-other has a specific tag |
| `HasInventoryItem { target, item_id, min_count }` | inventory contains at least N of an item |
| `FlagEquals { flag, value }` | game flag equals a specific `FlagValue` |
| `FlagSet { flag }` | game flag exists and is set |
| `FlagGreaterThan { flag, value }` | integer game flag exceeds threshold |

Supported actions:

| Action | Purpose |
|---|---|
| `PlaySound { channel, sound_id }` | play sound on Movement or Collision channel |
| `PlayCue` | request a one-shot, optionally at a target, with gain, delay and cancellation group |
| `CancelCueGroup` | cancel earlier requests still waiting in the named group |
| `PlayMusic { track_id }` | switch background music |
| `PlayAnimation { target, state }` | change entity animation |
| `SetVelocity { target, velocity }` | apply movement velocity |
| `Spawn { entity_type, position }` | create new entity (PlayerLikeNpc, Npc, Item, Decoration, Trigger) |
| `DestroySelf { target }` | remove entity |
| `SwitchScene { scene_name, spawn_point_id, transition, duration_ms }` | transition to another scene with optional transition effect and duration |
| `StartDialog { dialog_id }` | start a dialog tree |
| `DamageEntity { target, amount }` | apply damage to entity |
| `HealEntity { target, amount }` | heal entity with cap |
| `AddInventoryItem { target, item_id, count }` | add items to inventory |
| `RemoveInventoryItem { target, item_id, count }` | remove items from inventory |
| `SetEntityActive { target, active }` | activate or deactivate an entity |
| `TeleportEntity { target, tile_x, tile_y }` | move entity to tile position |
| `SetFlag { flag, value }` | set a game flag to a `FlagValue` (Bool, Int, or String) |
| `IncrementFlag { flag, amount }` | increment an integer game flag |
| `ClearFlag { flag }` | remove a game flag |
| `SaveGame { slot }` | save game state to a slot |
| `LoadGame { slot }` | load game state from a slot |

Rule targets:

| Target | Resolution |
|---|---|
| `Player` | current player entity |
| `Entity(id)` | specific entity by ID |
| `RuleOwner` | entity that owns the rule |
| `TriggerSelf` | the "self" entity from trigger context |
| `TriggerOther` | the "other" entity from trigger context |

Rules execute in priority order and can be marked `once: true` to fire only on first trigger. The rule runtime tracks per-frame event buffers for collisions, damage, death, interaction, dialog completion, and tile transitions.

### 5.6 Flag model

The flag system provides persistent key-value game state that survives across frames and can be saved/loaded.

| Component | Purpose |
|---|---|
| `GameFlags` | `HashMap<String, FlagValue>` store owned by `ProgressState` |
| `FlagValue` | typed value: `Bool(bool)`, `Int(i32)`, or `String(String)` |

Key capabilities:

- `get`, `set`, `clear`, `increment`, `is_set`, `iter`
- flags are manipulated by rule actions (`SetFlag`, `IncrementFlag`, `ClearFlag`)
- flags are checked by rule conditions (`FlagEquals`, `FlagSet`, `FlagGreaterThan`)
- flags are checked by dialog conditions (`FlagEquals`, `FlagSet`, `FlagGreaterThan`)
- flags are persisted as part of save data via `ProgressState`

The flag system bridges rules, dialogs, and persistence:

- rules can set flags to track quest progress, visited locations, or triggered events
- dialog conditions can branch based on flag state
- rule conditions can gate actions based on flag state
- save/load preserves all flag state

### 5.7 Menu model

The menu system is project-configurable and supports runtime customization.

| Component | Purpose |
|---|---|
| `MenuSettings` | root menu configuration in `project.toml` |
| `MenuAppearance` | visual styling (fonts, colors, spacing, opacity, borders) |
| `MenuScreenDefinition` | screen layout with title, entries, and bindings |
| `MenuDialogDefinition` | modal dialog definitions |
| `MenuBorderStyle` | rendering style for menu borders |
| `UiAction` / `UiCommand` | generic interaction model shared by screens and dialogs |

Appearance settings include:

- font family and size
- five color values (border, text, three backgrounds)
- transparent background toggles
- menu dimensions (width/height percent)
- spacing values (title, button, footer)
- opacity and border style

Menu/dialog rendering is intentionally shared across runtime and editor:

- menu and dialog definitions live in `toki-core::menu`
- generic UI blocks live in `toki-core::ui`
- runtime and editor both compose those definitions into `UiComposition`
- dialogs and screens emit generic `UiAction` values rather than menu-specific commands

### 5.8 Dialog model

The dialog system supports branching conversation trees authored per scene.

| Component | Purpose |
|---|---|
| `DialogTree` | root container: ID, title, entry node, cancel/gate flags, list of nodes |
| `DialogNode` | individual dialog step: ID, optional speaker name, conditions, node kind |
| `DialogNodeKind` | node behavior variant |
| `DialogChoice` | player-selectable option with label, target node, and conditional visibility |
| `DialogBranch` | automatic branch with conditions and target node |
| `DialogCondition` | runtime condition for choices and branches |
| `DialogController` | runtime state machine: start, advance, close, input handling |

Node kinds:

- `Line` - display text, advance to next node
- `Choice` - display text with player-selectable options
- `Branch` - automatic routing based on runtime conditions
- `End` - terminal node with optional outcome ID

Dialog conditions:

| Condition | Purpose |
|---|---|
| `HealthBelow { target, threshold }` | entity health check |
| `HealthAbove { target, threshold }` | entity health check |
| `HasInventoryItem { target, item_id, min_count }` | inventory check |
| `EntityHasTag { target, tag }` | tag check |
| `EntityIsKind { target, entity_kind }` | entity kind check |
| `FlagEquals { flag, value }` | game flag equals a specific `FlagValue` |
| `FlagSet { flag }` | game flag exists and is set |
| `FlagGreaterThan { flag, value }` | integer game flag exceeds threshold |

Condition targets can be `Player`, `Interactor`, or `Speaker`.

Runtime properties:

- `DialogController` manages active dialog state and exposes `MenuDialogView` for rendering through the shared UI composition path
- dialogs can gate gameplay (`gate_gameplay: true`) to pause simulation while open
- dialog completion produces a `DialogCompletion` with optional `outcome_id`, which feeds into the rules system via `OnDialogCompletion` triggers
- the editor provides a visual dialog tree editor for authoring node graphs

### 5.9 AI model

The AI system drives autonomous entity behavior through a behavior-handler architecture.

| Component | Purpose |
|---|---|
| `AiSystem` | top-level update dispatcher |
| `AiRuntimeState` | per-entity runtime state: frame counter, wander phase, wait frames, separation |
| `AiBehavior` | authored behavior type assigned to entity definitions: `None`, `Wander`, `Chase`, `Run`, `RunAndMultiply` |
| `AiConfig` | behavior configuration parameters |
| `AiContext` | movement parameters passed to behavior handlers |

Behavior handlers:

| Handler | Behavior |
|---|---|
| `WanderHandler` | idle/walk cycle with random direction, configurable distance and speed |
| `ChaseHandler` | pursue a target entity |
| `RunHandler` | run-and-multiply: seek mate, spawn offspring, maintain separation distance |

AI update produces an `AiUpdateResult` per entity:

- optional new position
- optional new animation state
- movement distance (for audio triggers)
- optional spawn request (for run-and-multiply behavior)

Wander phase state machine:

- `Waiting` - idle with countdown
- `Walking { direction, remaining_distance }` - moving in chosen direction

Separation logic ensures spawned entities maintain minimum distance from parents and siblings.

### 5.10 Camera model

The camera system provides viewport management for both runtime and editor.

| Component | Purpose |
|---|---|
| `Camera` | position (top-left in world space), viewport size, zoom factor |
| `CameraMode` | `FollowEntity(EntityId)` or `FreeScroll` |
| `CameraController` | mode-driven camera updates |

Key capabilities:

- zoom-aware projection calculation
- viewport-to-world and world-to-viewport coordinate conversion
- world bounds clamping
- centering on arbitrary world positions

The runtime `CameraManager` wraps `CameraController` to handle follow-camera updates and visible-chunk tracking. The editor viewport manages its own camera state for pan/zoom interactions.

### 5.11 Palette model

The palette system supports Game Boy-style 4-color palettes for sprite recoloring and post-processing.

| Component | Purpose |
|---|---|
| `Palette4` | 4-color palette (each color as RGBA) |
| `PaletteAssetFile` | serialized palette asset format |
| built-in palettes | predefined palettes accessible by name |

Key capabilities:

- palette asset loading and saving from project files
- built-in palette registry (`builtin_palettes()`)
- palette resolution by ID with project override support
- indexed image validation (color count, invalid colors)
- indexed image recoloring against a target palette

Palettes are used by:

- entity definitions via `palette_override` in `RenderingDef`
- post-processing pipeline via `quantize_palette` in `ResolvedPostProcessSettings`
- the `palette` JSON schema in `toki-schemas`

### 5.12 Viewport model

The runtime viewport system controls how the logical game viewport maps to the application window.

| Mode | Parameters | Behavior |
|---|---|---|
| `AspectFit` | `fit_percent: u16` | scale viewport to fit window while preserving aspect ratio, with configurable fill percentage |
| `IntegerScale` | `factor: IntegerScaleFactor` | scale by integer multiples only, preserving pixel-perfect rendering |
| `WindowFill` | `zoom_percent: u16` | fill the window completely with configurable zoom level |

Viewport mode is configured in `project.toml` via `RuntimeViewportMode` and can be changed live during runtime through the display settings overlay. Changes are persisted to `runtime_config.json`.

### 5.13 Game state model

`GameState` is decomposed into four focused state containers:

| Container | Fields | Purpose |
|---|---|---|
| `WorldState` | `entity_manager`, `entity_definitions`, `player_id` | entity registry, definitions, and player tracking |
| `SceneState` | `scene_manager`, `active_rules`, `persistent_scene_entities` | scene management, active rule set, cross-scene entity tracking |
| `ProgressState` | `game_flags`, `play_time_ms` | persistent game progress: flags and play time |
| `RuntimeState` | `input`, `debug_collision_rendering`, `ai`, `rules`, `effects` | transient per-session state: input, AI runtime, rule runtime, effect runtime |
| `EffectRuntimeState` | `pending_stat_changes`, `pending_despawns` | deferred stat changes and entity removal queue |

This decomposition ensures:

- world state is serializable for save/load
- scene state resets cleanly on scene transitions
- progress state persists across scenes and save slots
- runtime state is transient and never serialized

### 5.14 Service decomposition model

Domain logic is implemented as short-lived services that borrow fields from `GameState` by reference rather than as `impl GameState` methods. Services are constructed per-call, do their work, and are dropped immediately. This keeps `GameState` as a pure data holder and avoids the single large coupling point.

| Service | Fields borrowed | Responsibility |
|---|---|---|
| `MovementService<'a>` | `&mut WorldState`, `&mut SceneState` | Entity movement, collision gating, axis alignment |
| `CombatService<'a>` | `&mut WorldState`, `&mut SceneState`, `&mut EffectRuntimeState` | Damage, heal, projectile updates, death events |
| `InteractionService<'a>` | `&WorldState`, `&SceneState` | Interaction collection, spatial detection |
| `StatEffectService<'a>` | `&mut WorldState`, `&mut EffectRuntimeState` | Stat mutations, entity activation, teleportation, despawn queue |
| `RenderQueryService<'a>` | `&WorldState`, `&SceneState`, `&RuntimeState` | Visible entity collection, health bars, shadows, sprite requests |
| `RuleEvaluationService<'a>` | `&WorldState`, `&SceneState`, `&ProgressState`, `&RuntimeState` | Condition evaluation against runtime state for rule firing |

The service pattern resolves borrow conflicts: multiple services may borrow disjoint fields simultaneously without requiring `RefCell` or `unsafe`.

### 5.15 RuleCommand group model

`RuleCommand` is structured as a grouped outer enum with eight sub-enums. Each sub-enum owns one domain of effect.

| Outer variant | Sub-enum | Actions |
|---|---|---|
| `Audio(AudioCommand)` | `AudioCommand` | `PlaySound`, `PlayMusic` |
| `Animation(AnimationCommand)` | `AnimationCommand` | `PlayAnimation` |
| `Motion(MotionCommand)` | `MotionCommand` | `SetVelocity` |
| `Entity(EntityCommand)` | `EntityCommand` | `Spawn`, `DestroySelf`, `DamageEntity`, `HealEntity`, `SetEntityActive`, `TeleportEntity` |
| `Inventory(InventoryCommand)` | `InventoryCommand` | `AddInventoryItem`, `RemoveInventoryItem` |
| `Ui(UiCommand)` | `UiCommand` | `ShowUi`, `HideUi`, `UpdateUiBinding` |
| `Scene(SceneCommand)` | `SceneCommand` | `SwitchScene`, `StartDialog` |
| `Progress(ProgressCommand)` | `ProgressCommand` | `SetFlag`, `IncrementFlag`, `ClearFlag`, `SaveGame`, `LoadGame` |

Each group has its own application logic module in `src/game/rules/`. Adding a new command in a domain requires only adding a variant to the relevant sub-enum and extending its apply function, without touching other domains.

## 6. Dynamic View

### 6.1 Runtime startup

Runtime supports both project-directory and packed-bundle startup.

```mermaid
sequenceDiagram
    participant M as main
    participant A as App
    participant P as pack/runtime config
    participant R as ResourceManager
    participant G as GameState
    participant AU as AudioManager
    participant RS as RenderingSystem

    M->>A: run_minimal_window_with_options(options)
    A->>P: resolve project or pack startup inputs
    alt pack startup
        A->>P: extract .toki.pak to temp dir
    end
    A->>P: load persisted runtime_config.json (audio, display)
    A->>R: load sprite atlases, object sheets, tilemap, textures
    A->>G: load selected scene into runtime state
    A->>AU: apply master/channel audio mix
    A->>RS: initialize renderer and splash state
```

Important runtime properties:

- startup is scene/map driven, not only demo-driven
- object sheets are loaded separately from sprite atlases
- derived `TOKI_VERSION` is logged at startup and shown on the splash screen
- persisted runtime settings (audio mix, display options) are restored from `runtime_config.json` if available

### 6.2 Runtime frame loop

```mermaid
sequenceDiagram
    participant W as winit
    participant A as App
    participant G as GameManager/GameState
    participant AU as AudioManager
    participant C as CameraManager
    participant RS as RenderingSystem

    W->>A: platform input / redraw events
    A->>G: translate physical keys to abstract input and movement-profile input
    A->>G: update simulation
    G-->>A: GameUpdateResult<AudioEvent>
    A->>AU: dispatch music and sound events with channel mix and distance attenuation
    A->>C: update follow camera and visible chunks
    A->>RS: submit tilemap plus resolved sprite render instances
    A->>RS: submit text, UI composition, and debug overlays
    A->>RS: draw frame
```

Behavioral notes:

- all movement paths use shared collision gates
- solid map objects, solid entities, and solid tiles all participate in blocking
- left-facing directional animation uses render-time flip state rather than duplicated art
- map-owned object-sheet instances render in runtime as part of the map
- runtime and editor both use the shared sprite-render request pipeline for world sprites
- runtime menus and dialogs render through the shared UI composition path rather than a menu-specific renderer
- AI-driven entities update through `AiSystem` producing movement, animation, and spawn requests
- entity interactions are collected per frame with spatial detection (overlap, adjacent, in-front)
- active dialogs can gate gameplay, pausing simulation while open
- scene transitions are coordinated through `SceneTransitionController` with player state preservation
- post-processing effects (tint, quantize, dither, Game Boy palette, vignette) apply per frame through `PostProcessPipeline`
- rule actions can trigger save/load operations via `PersistenceRequest`
- flag mutations from rules are applied to `ProgressState` and persist across frames

#### Scene atmosphere

The [environment module](../crates/toki-core/src/environment/mod.rs) coordinates daylight and weather inside each scene visit’s `VisualState`. The optional scene `daylight` chooses Morning, Lunchtime, Afternoon or Night, mapped to 08:00, 12:00, 16:00 and 22:00 on a cyclic linear RGB curve. A fixed selection holds its time. No world clock advances. The legacy `day_ticks` cycle applies only without a fixed time. Time commands start at the current visible ambient colour. World-space cloud shadows affect ambient illumination before local lights and palette mapping.

A seeded [storm schedule](../crates/toki-core/src/atmosphere/storm.rs) owns the active strike. Presence of `atmosphere.storm` replaces legacy fixed lightning timing. The visual tick advances before ordered rule commands. Sampling frames leaves the simulation unchanged. `GameUpdateResult<AudioEvent>` delivers rumble and cancellation events to a [shared audio planner](../crates/toki-audio/src/planner.rs) scoped to the visit and visual tick. The editor replays tick-stamped preview commands from checkpoints and discards audio during seeks. Only a deliberate audition opens the editor audio device. Suppressed channels are stored by name and the original six flags are read in their historical order.

Each scheduled flash adds one cool directional light to the scene. The fog shader follows ambient light and the flash envelope. Only a visible `clouds.sky` region receives a luminous discharge. The [cloud shader](../crates/toki-render/shaders/clouds.wgsl) masks the glow and seeded branches with the drifting bank in world coordinates. A top-down map can therefore show reflected light without drawing a channel over the player. Explicit lightning effects and legacy storms keep their local bolts.

The optional scene `atmosphere` block and typed `Atmosphere` rule actions are defined in `toki-core/src/atmosphere/`. Scene entry initializes `VisualState` from the scene seed. The visual tick advances analytic wind fronts, an interpolated history of travel, level transitions and a gust. Rain samples the current air, individual flights use travel since birth with a mass-dependent delay, and fog follows an average of ordinary fronts. The generator never consumes gameplay randomness. Inspect diagnostics travel in the playtest report outside gameplay snapshots.

Both the editor preview and the runtime build a `LightingFrame` using the map bounds. The editor reconstructs seeks from checkpoints. The runtime applies player limits after resolving scene and rule settings. Without enabled lighting the world remains neutral. A scene with neither lighting nor visible effects bypasses composition. Legacy weather keeps its original path until explicitly converted or controlled by a new action.

The renderer submits up to three particle batches around sprites and foreground terrain. Draw ranges preserve the order of tile layers sharing an atlas. World-space rain and mist are composed before palette quantization. Interface elements are drawn separately. The [authoring guide](game-authoring.md#add-atmosphere-to-a-scene) describes the switches and action format.

Timing modes:

The runtime supports two timing modes configured in `project.toml`:

| Mode | Update path | Behavior |
|---|---|---|
| `Fixed` (default) | `GameSimulation::tick_fixed` | 60 fixed steps per second (16.67 ms per tick) |
| `Delta` | `GameSimulation::tick_with_delta` | variable timestep with frame-rate scaling |

In delta mode, movement speeds and animation deltas scale proportionally to elapsed time. Movement uses sub-pixel accumulation per axis with sign-flip reset on direction change.

### 6.3 Editor project-open flow

A project opening has a fresh `SessionId` even when its path is unchanged. The UI, project and asset manager must agree on that identity before saving. Opening a project prepares a candidate before replacing the live session.

```mermaid
sequenceDiagram
    participant U as Creator
    participant EA as EditorApp
    participant PM as Candidate manager
    participant FS as Project files
    participant UI as EditorUI
    U->>EA: Open or create a project
    opt Pending work
        EA->>U: Offer Save, Discard or Cancel
        U-->>EA: Choose how to proceed
    end
    EA->>PM: Prepare the candidate if proceeding
    PM->>FS: Recover an interrupted save on open
    PM->>FS: Read metadata, scan assets and load scenes
    PM-->>EA: Candidate or error
    EA->>EA: Prepare both viewports when rendering is available
    alt Preparation succeeded
        EA->>UI: Install the new session, scenes, graphs and views
        EA->>EA: Retire previous workers and Inspect session
    else Failed or cancelled
        EA-->>U: Keep the previous session available
    end
```

Save during a switch targets the original project. A sprite, animation or definition with unsaved edits requires its own tool’s save action. Discard takes effect on installation. Cancel or failed preparation keeps the current session available. An explicit successful save remains on disk if later preparation fails.

#### Saving a working project

1. `EditorApp::save_working_project` checks ownership and borrows the working scenes, authored graphs and dirty documents. The current map includes the latest live viewport changes. Pending references in unopened documents participate in this save.
2. `project::save` validates the group and plans changed files against their captured input bytes. A semantically unchanged file retains its original representation. Personal navigation uses a separate configuration file. Scene deletion updates its file and corresponding manifest entries through the same file adapter.
3. `project::files` checks project-relative destinations, verifies originals, stages replacements and locks a journal containing the before and after contents. It checks each file again before changing it. Removing the journal commits the group. Failure triggers restoration. If a third version prevents restoration, the journal remains and conflicted data is preserved. After rollback, recovery can remove a leftover staged file only when its private name and exact content match the journal. Earlier entries without a staged name still restore the document.
4. Only a completed save updates caches and clears participating dirty markers. Capture, write and acknowledgement run synchronously. Play, Inspect, Record, Replay and Export use this save path before launch. The journal supports recovery across interruption. It does not isolate a concurrent external reader from replacements already in progress.

#### Editing a flag or rule

The project inspector keeps typed input private until confirmation. A preview scans typed fields and parsed value paths in rules, graph drafts, conversations, UI and toolbox candidates. Confirmation repeats discovery and verifies the inputs. A successful edit enters project history once. Opening a linked file resolves its pending version. Saving checks again for references to retiring IDs. Player slots and route baselines remain outside the operation.

The rule list and graph work from the same executable order. Reconciliation compiles a private candidate and keeps surviving origins, shared paths and detached nodes. Ambiguous changes leave the previous graph intact. The project owns authored drafts and node positions. The user profile stores pan, zoom and document views. Inspect links use the recorded evaluation and check its rule revision before resolving a live node.

### 6.4 Scene workflow

The scene workflow is scene-centric.

Main responsibilities:

- choose active scene
- choose maps referenced by that scene
- place and move scene entities
- edit entity/scene properties and rules
- preview runtime-style rendering through the scene viewport

Scene flow:

```mermaid
sequenceDiagram
    participant UI as EditorUI
    participant EA as EditorApp
    participant GS as GameState
    participant SV as SceneViewport

    UI->>EA: select active scene
    EA->>GS: load scene into runtime-style state
    EA->>SV: load referenced map and entities
    EA->>SV: mark dirty and render offscreen
```

### 6.5 Map editor workflow

The map editor is asset-centric and intentionally independent of the active scene.

Main responsibilities:

- create map drafts in memory
- load existing map assets directly
- paint/fill/pick tiles
- place, move, inspect, and delete map-owned objects
- save back to `assets/tilemaps/*.json`
- maintain its own undo/redo history

```mermaid
sequenceDiagram
    participant U as User
    participant UI as EditorUI
    participant EA as EditorApp
    participant MV as MapEditorViewport
    participant TM as TileMap

    U->>UI: open Map Editor tab
    UI->>EA: request map load or new map draft
    EA->>MV: load tilemap into dedicated viewport
    U->>MV: brush/fill/pick/place object/delete/drag object
    MV->>UI: record edit transaction and mark dirty
    U->>UI: Save Map
    UI->>EA: persist current tilemap to assets/tilemaps/*.json
```

Current map-editor tools:

- `Drag`
- `Brush`
- `Fill`
- `Pick Tile`
- `Place Object`
- `Delete`

### 6.6 Inspector and project panel workflow

The right-side panel has two distinct responsibilities:

- `Inspector`: selection-driven editing of the current selection (entity, scene, map object, menu surface, menu entry)
- `Project`: project-wide settings (metadata, splash duration, audio mixer, display settings)

### 6.7 Runtime menu and dialog workflow

The runtime menu flow is project-authored but executed through shared core types.

```mermaid
sequenceDiagram
    participant U as User
    participant RT as toki-runtime
    participant MC as MenuController
    participant UI as UiComposition

    U->>RT: press Escape
    RT->>MC: open pause root / route menu input
    MC-->>RT: current screen or dialog view
    RT->>UI: build menu/dialog layout and composition
    RT->>RT: render shared UI blocks and text
    U->>RT: confirm selection
    RT->>MC: handle input
    MC-->>RT: UiCommand
```

Current properties:

- project menus are authored in `project.toml`
- the editor previews those menus through the same layout/composition logic used by runtime
- confirmation dialogs are authored separately from menu screens but use the same action model
- runtime currently consumes `UiCommand::ExitRuntime` directly and queues `UiCommand::EmitEvent` for downstream consumers

### 6.8 Runtime dialog workflow

Dialogs are triggered by the rules system or by direct interaction and rendered through the shared UI composition path.

```mermaid
sequenceDiagram
    participant R as Rules / Interaction
    participant G as GameState
    participant DC as DialogController
    participant UI as UiComposition
    participant RT as toki-runtime

    R->>G: DialogStartRequest { dialog_id, context }
    G->>DC: start_dialog(dialog_id, context)
    DC-->>G: active dialog gates gameplay
    loop dialog open
        RT->>DC: handle_input(input)
        DC-->>RT: current_view() -> MenuDialogView
        RT->>UI: build dialog layout and composition
        RT->>RT: render shared UI blocks and text
    end
    DC-->>G: DialogAdvanceResult::Closed(DialogCompletion)
    G->>R: DialogCompletionEvent { dialog_id, outcome_id }
```

Key properties:

- dialog context carries `interactor` and `speaker` entity IDs for condition evaluation
- dialog conditions can check health, inventory, tags, entity kind, and game flags against player, interactor, or speaker
- dialog completion feeds back into the rules system via `OnDialogCompletion` triggers
- the editor provides a visual dialog tree editor for authoring and a runtime-style preview through the shared composition path

### 6.9 Scene transition workflow

Scene transitions are orchestrated by the runtime when a `SwitchScene` rule action fires or the game requests a scene change.

```mermaid
sequenceDiagram
    participant R as Rules
    participant G as GameState
    participant TC as SceneTransitionController
    participant RM as ResourceManager

    R->>G: SceneSwitchRequest { scene_name, spawn_point_id }
    G-->>TC: transition requested
    TC->>RM: load target scene and map assets
    TC->>G: SceneTransitionPlanner::prepare_scene_load()
    Note over TC,G: preserves player entity state across transition
    TC->>G: apply prepared scene (entities, rules, player placement)
```

Key properties:

- player entity state (inventory, stats, attributes, flags) is preserved across transitions
- the target spawn point determines player placement in the new scene
- entity definitions are re-instantiated from the target scene's entity list
- rule runtime state resets per scene
- transitions can specify a visual effect (`SceneTransitionEffect::Fade`) and duration

#### Presentation scenes

An optional [presentation](../crates/toki-core/src/presentation.rs) contains ordered fixed camera cuts, a duration, a skip threshold and a destination anchor. The [scene inspector](../crates/toki-editor/src/ui/presentation.rs) edits this data through an undoable scene change. Save and scene activation check the destination.

For an optional entry screen the [runtime menu coordinator](../crates/toki-runtime/src/runtime_menu.rs) opens the referenced menu once per scene visit. Its root owns the input focus and holds presentation time. Closing the menu releases that gate. Loading an existing save restores the destination directly. The scene file holds only a screen ID. The project still owns its actions and labels.

The simulation uses the visit's visual tick and a transient [skip gesture](../crates/toki-core/src/game/presentation.rs). Presentation ticks advance frame rules, scripted movement and animation without running player controls, interaction, combat or AI. Rendering hides the player and uses the active shot's top left pixel. The host gates time in the pause menu and filters physical key repeats before recording. Inspect play compares the tick, shot and hold progress.

Completion or skip requests a single direct cut through the same transition planner. The planner carries durable player state to the named spawn point. The outgoing set remains unchanged, even for persistent projects. Saves are disabled during presentation playback. See [Stage a live opening](game-authoring.md#stage-a-live-opening).

### 6.10 Save/load workflow

Save and load can be triggered by rule actions (`SaveGame`, `LoadGame`) or by menu commands.

```mermaid
sequenceDiagram
    participant R as Rules / Menu
    participant G as GameState
    participant A as App
    participant D as Disk

    R->>G: PersistenceRequest::SaveSlot { slot }
    G-->>A: persistence request in GameUpdateResult
    A->>D: serialize GameState to save slot
    Note over A,D: saves world state, progress (flags, play time), scene state
```

Key properties:

- `GameFlags` and `play_time_ms` are persisted in `ProgressState`
- save slots are numbered (u8)
- runtime display/audio settings are persisted separately in `runtime_config.json`

### 6.11 End-to-end: Entity definition to rendered sprite

This trace follows a single entity from authored JSON through to pixels on screen.

```mermaid
flowchart TD
    JSON["entities/guard.json"]
    DEF["EntityDefinition (serde)"]
    BUNDLE["EntitySpawnBundle"]
    ENT["Entity + AnimationController"]
    TICK["AnimationController::update(delta_ms)"]
    RQ["sprite_render_requests()"]
    RESOLVE["resolve_sprite_render_requests()"]
    RSRI["ResolvedSpriteRenderInstance: UVs + texture"]
    SUBMIT["add_resolved_sprite() → GpuState"]
    DRAW["SpritePipeline::render_range() → GPU"]

    JSON -->|deserialize| DEF
    DEF -->|create_spawn_bundle| BUNDLE
    BUNDLE -->|EntityManager::spawn| ENT
    ENT -->|each frame| TICK
    TICK --> RQ
    RQ -->|tile name → UV coords| RESOLVE
    RESOLVE --> RSRI
    RSRI -->|batch by texture| SUBMIT
    SUBMIT --> DRAW
```

**Stage 1 — Deserialize.** `EntityDefinition` is loaded from `entities/*.json` via serde. The definition contains `RenderingDef` (size, shadow, palette), `AnimationsDef` (atlas name, clips per state), `AttributesDef`, and `CollisionDef`.

**Stage 2 — Instantiate.** During scene load, `SceneTransitionPlanner::prepare_scene_load()` calls `EntityDefinition::create_spawn_bundle()` for each scene entity. This builds an `AnimationController` from the definition's clip data, sets the initial animation state, and assembles an `EntitySpawnBundle` containing the `Entity` plus any sparse components (inventory, projectile, pickup). `EntityManager::add_spawn_bundle()` inserts the entity into storage.

**Stage 3 — Animate.** Each frame, `EntityManager::update_animations(delta_ms)` advances every entity's `AnimationController`. The controller accumulates elapsed time against the current frame's duration, advances to the next frame when the duration expires, and respects the clip's loop mode.

**Stage 4 — Collect render requests.** `RenderQueryService::sprite_render_requests()` iterates visible entities and builds a `SpriteRenderRequest` per entity. Each request carries the atlas name, the current tile name from the animation controller, the entity's world position, size, palette override, flip state, and a depth-based sort key.

**Stage 5 — Resolve to GPU-ready data.** `resolve_sprite_render_requests()` maps each tile name to `SpriteFrame` UV coordinates by looking up the tile in `AtlasMeta`. The result is a `ResolvedSpriteRenderInstance` with exact UV bounds, the texture file path, and the render material (true-color or palette-indexed).

**Stage 6 — Submit to GPU.** The runtime's `RenderingSystem` calls `add_resolved_sprite()` on `GpuState`. For true-color sprites, the texture is used directly. For palette-indexed sprites, the base image is recolored against the target palette (cached after first recolor). Each sprite becomes a `SpriteInstance` (position, size, UVs, flip, tint) added to the appropriate `SpritePipeline`.

**Stage 7 — Draw.** During `GpuState::draw()`, `render_scene_to_view()` iterates draw batches in submission order. For each batch, `SpritePipeline::render_range()` binds the texture and instance buffers, and issues an indexed draw call. The GPU's vertex shader positions the quad; the fragment shader samples the atlas texture at the resolved UVs.

Key files in order:

| Stage | File |
|---|---|
| Deserialize | `toki-core/src/entity/definition.rs` |
| Instantiate | `toki-core/src/game/transition.rs`, `toki-core/src/entity/builder.rs`, `toki-core/src/entity/manager.rs` |
| Animate | `toki-core/src/animation.rs`, `toki-core/src/entity/manager.rs` |
| Collect | `toki-core/src/game/render_queries.rs` |
| Resolve | `toki-core/src/sprite_render.rs` |
| Submit | `toki-runtime/src/systems/rendering.rs`, `toki-render/src/gpu/mod.rs` |
| Draw | `toki-render/src/gpu/frame.rs`, `toki-render/src/pipelines/sprite.rs` |

### 6.12 End-to-end: Rule authoring to execution

This trace follows a rule from the editor's visual graph through to runtime side effects.

```mermaid
flowchart TD
    GRAPH["RuleGraph (editor visual nodes)"]
    RULESET["RuleSet in Scene JSON"]
    LOAD["RuleSystem::set_rules() on scene load"]
    RRS["RuleRuntimeState (live tracking)"]
    FRAME["Phase A: collect_frame_commands"]
    EVENTS["Buffered events: collision, damage, interaction"]
    REACT["Phase B: collect_reactive_commands"]
    MATCH["Find matching rules by trigger"]
    EVAL["Evaluate all conditions (AND)"]
    BUFFER["Buffer actions → RuleCommand variants"]
    APPLY["apply_rule_commands() per group"]
    EFFECT["Side effects: audio, spawn, flag, scene switch"]

    GRAPH -->|to_rule_set| RULESET
    RULESET -->|scene load| LOAD
    LOAD --> RRS
    RRS --> FRAME
    FRAME --> APPLY
    EVENTS --> REACT
    REACT --> MATCH
    MATCH --> EVAL
    EVAL -->|all pass| BUFFER
    BUFFER --> APPLY
    APPLY --> EFFECT
```

**Stage 1 — Author in editor.** The editor's rule graph represents rules as visual nodes: trigger nodes, condition nodes, and action nodes connected by edges. Each `RuleGraphChain` starts from a trigger node and captures the rule's metadata (ID, priority, enabled, once). `RuleGraph::to_rule_set()` walks the graph and reconstructs `Rule` structs with trigger, conditions, and actions in traversal order.

**Stage 2 — Persist.** Rules are serialized as part of the `Scene` JSON file via the `RuleSet` field. Each `Rule` contains its `RuleTrigger`, `Vec<RuleCondition>`, and `Vec<RuleAction>`, all serialized with serde.

**Stage 3 — Load.** When a scene starts, `SceneTransitionPlanner::prepare_scene_load()` extracts the `RuleSet`. `GameState::apply_prepared_scene_load()` calls `RuleSystem::set_rules()`, which stores the rules in `SceneState::active_rules` and resets `RuleRuntimeState` (clearing fired-once tracking, event buffers, and tile positions).

**Stage 4 — Execute per frame.** The rule pipeline runs in two phases within `GameSimulation::tick()`:

Phase A — frame commands (early in the tick):

1. `RuleSystem::begin_frame()` clears per-frame event buffers.
2. `RuleSystem::collect_frame_commands()` finds rules matching `OnStart` (once per scene), `OnUpdate` (every frame), and `OnKey` (for each held key).
3. For each matching rule: evaluate all conditions; if all pass, buffer each action as a `RuleCommand`.
4. `RuleSystem::apply_commands()` dispatches each `RuleCommand` to its group's apply function.

Phase B — reactive commands (after movement, combat, and AI):

1. Movement, combat, interaction, and AI systems buffer events into `RuleRuntimeState`: `CollisionEvent`, `DamageEvent`, `DeathEvent`, `InteractionEvent`, `DialogCompletionEvent`, `TileTransitionEvent`.
2. `RuleSystem::collect_reactive_commands()` iterates buffered events and finds rules matching each event's trigger type. Rules are sorted by priority (descending), then by ID for stable ordering.
3. Condition evaluation, action buffering, and command application proceed as in Phase A.

**Stage 5 — Command application.** Each `RuleCommand` group has a dedicated apply function:

| Group | Apply function | Side effects |
|---|---|---|
| `Audio` | `apply_audio_command()` | emits `AudioEvent` to frame result |
| `Animation` | `apply_animation_command()` | buffers animation state change |
| `Motion` | `apply_motion_command()` | stores velocity in `RuleRuntimeState` for movement system |
| `Entity` | `apply_entity_command()` | spawns, despawns, damages, heals, activates, teleports |
| `Inventory` | `apply_inventory_command()` | adds/removes inventory items |
| `Ui` | `apply_ui_command()` | queues UI show/hide/binding updates |
| `Scene` | `apply_scene_command()` | buffers scene switch or dialog start for post-tick |
| `Progress` | `apply_progress_command()` | mutates game flags, queues save/load |

Deferred effects (scene switches, dialog starts, persistence requests) are processed after the tick completes, ensuring the current frame's state remains consistent.

Key files in order:

| Stage | File |
|---|---|
| Author | `toki-editor/src/ui/rule_graph.rs` |
| Persist | `toki-core/src/rules.rs`, `toki-core/src/scene.rs` |
| Load | `toki-core/src/game/scene.rs`, `toki-core/src/game/rules/mod.rs` |
| Frame commands | `toki-core/src/game/rules/collectors.rs`, `toki-core/src/game/rules/evaluation.rs` |
| Reactive commands | `toki-core/src/game/rules/reactive.rs`, `toki-core/src/game/rules/events.rs` |
| Action buffering | `toki-core/src/game/rules/actions.rs` |
| Command application | `toki-core/src/game/rules/commands.rs` |

## 7. Layering Rules and Architectural Invariants

### 7.1 Layering rules

1. Schemas define serialized shape only.
2. Project assets define authored content only.
3. `toki-core` defines runtime meaning and simulation rules.
4. `toki-render` consumes prepared render data, not raw project files.
5. Runtime and editor may orchestrate core/render differently, but they must not redefine core semantics.
6. Scene composition and map editing are separate workflows even when they share rendering code.

### 7.2 Invariants

| Invariant | Definition | Enforced by |
|---|---|---|
| I1 | canonical JSON schemas come from one place only | `toki-schemas` |
| I2 | runtime truth lives in `GameState` / `EntityManager`, not in UI or renderer | `toki-core/src/game/`, `toki-core/src/entity/` |
| I3 | player identity derives from `control_role`, not authored category | scene loading and entity manager player tracking |
| I4 | movement behavior derives from `movement_profile`, not player identity | `GameState` input routing |
| I5 | autonomous behavior derives from `ai_behavior`, not category alone | `AiSystem` dispatch path |
| I6 | map objects belong to the map asset, not to the scene entity list | `TileMap::objects`, map-editor persistence |
| I7 | editor placement/drag validation uses the same collision semantics as runtime movement | `toki-core/src/collision.rs`, editor interaction modules |
| I8 | runtime/editor rendering consume renderer-ready snapshots and metadata, not raw project documents directly | `SceneViewport`, runtime rendering system |
| I9 | dialog completion feeds into the rules system, not into ad-hoc game logic | `DialogCompletionEvent`, `OnDialogCompletion` trigger |
| I10 | scene transitions preserve player state and reset rule state | `SceneTransitionPlanner`, `RuleRuntimeState` |
| I11 | game flags are the sole mechanism for cross-rule persistent state | `GameFlags` in `ProgressState`, rule flag actions/conditions |

## 8. Known Seams and Current Debt

The architecture is coherent, but a few seams are still visible and should remain explicit.

### 8.1 Duplicate resource-manager ownership

There are still two `ResourceManager` implementations in the workspace:

- `toki-core::resources::ResourceManager`
- `toki-runtime::systems::resources::ResourceManager`

The runtime manager owns the richer multi-atlas/object-sheet path, while the core manager is used by editor-facing code. Authority is not yet fully unified.

### 8.2 Render entrypoint split

Rendering is still shared across two orchestration styles:

- `SceneRenderer` for editor/offscreen composition
- `GpuState` for runtime-direct rendering

Sprite extraction lives in `toki-core::sprite_render` and menu/dialog composition in `toki-core::ui`, but tilemap/offscreen orchestration and some backend-specific state remain split between the two entrypoints.

### 8.3 Validation depth

The editor records one result per indexed scene, entity definition, tilemap, atlas or UI layout. A file can have separate schema and decode findings. Diagnostics include the stage, source and field where available. HUD checks also resolve supported icon references. The worker reports counts and a first finding, with the full details available in the log. This scan does not cover every file that can ship.

Further checks could cover

- missing atlas tile names referenced by maps
- missing object-sheet object names referenced by map objects
- stale entity definition references in scenes
- cross-asset validation of animation clip frame names

### 8.4 Runtime/editor object editing asymmetry

Map objects are fully editable in the map editor and render in runtime. Scene-viewport editing of map objects has fewer affordances than scene-entity editing.

### 8.5 Scene discovery and save destinations

The editor and runtime use the [project scene index](../crates/toki-core/src/project_assets.rs). A mapped file takes precedence over `scenes/{name}.json`. When the target is missing, the conventional file remains usable. Unlisted scenes directly under `scenes/` are included. The editor checks the scene ID against the document name and requires a distinct project-relative JSON file under `scenes/` for each resolved room.

[Scene file checks](../crates/toki-editor/src/project/scene_files.rs) compare the resolved set with the loaded revisions before saving. Commands and the asset cache share immutable source text. Deleting a scene can retire a destination or restore it during undo. A new scene using a former ID gets its own conventional path. Deletion stops if removing a mapped file would expose a second file under the same ID. See the [resolver comparison](requirements/review.md#which-scene-does-the-project-mean).

## 9. Build, Test, and Release Architecture

The workspace is built and released as a coordinated multi-crate system.

Primary quality surfaces:

- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `just coverage`
- CI workflows in `.github/workflows`

Release structure:

- shared workspace versioning in root `Cargo.toml`
- changelog-driven release prep in `CHANGELOG.md`
- build scripts in editor/runtime derive `TOKI_VERSION`
- derived version displayed in splash screen and startup logs

## 10. Error Handling Strategy

The codebase follows a layered error strategy: typed errors in libraries, `anyhow` at application boundaries, and graceful degradation throughout.

### 10.1 Error types

Each library crate defines focused error types using `thiserror`:

| Crate | Error type | Scope |
|---|---|---|
| `toki-core` | `CoreError` (15 variants) | file/image loading, spatial bounds, entity/asset resolution, animation access |
| `toki-core` | `SerializationError` (6 variants) | JSON encode/decode, save slot validation, file size limits |
| `toki-core` | `SceneLoadError` (5 variants) | scene loading failures with `#[source]` chains |
| `toki-core` | `DialogStartError` | missing or invalid dialog references |
| `toki-core` | `ProjectAssetError` | I/O, core, and validation failures during asset discovery |
| `toki-render` | `RenderError` (9 variants) | GPU device/surface creation, texture loading, adapter unavailability |

Error composition: `RenderError` includes `CoreError` via `#[from]`, and `SceneLoadError` chains source errors with `#[source]`. All error variants carry contextual data (file paths, expected vs. actual values, entity IDs).

### 10.2 Propagation strategy

**Library code** (`toki-core`, `toki-render`): uses `Result<T, SpecificError>` with `?` for propagation. No `unwrap()` or `expect()` in production library paths. All fallible operations return typed `Result` values.

**Binary code** (`toki-runtime`, `toki-editor`): catches errors at the application boundary with `anyhow::Result<()>` and logs them via `tracing::error!`. The application continues or exits gracefully rather than panicking.

**Panics**: zero panics in production code. All panics in the codebase are in test assertions.

### 10.3 Fallback and degradation

The codebase uses defensive defaults to keep the application running when non-critical data is missing:

| Pattern | Usage |
|---|---|
| `unwrap_or_default()` | configuration loading, UI properties, game state defaults |
| `unwrap_or(fallback)` | animation frames, menu layout values, optional fields |
| `if let` / `match` on `Option` | entity lookups, asset resolution, component access |

Examples:

- missing editor config → default window size, grid settings, and camera
- missing tilemap texture → 1×1 white fallback texture
- empty font database → register the bundled Ubuntu Light face when the editor preview or runtime first shapes text
- missing animation clip → no animation (entity renders static frame)
- missing runtime config → default audio mix and display settings

The principle: a missing asset or configuration should degrade the experience, not crash the application.

## 11. Threading and Concurrency Model

### 11.1 Single-threaded simulation

The entire game simulation is single-threaded. `GameState` is owned and mutated in-place on the main thread. There are no concurrent reads or writes to game state, no `Mutex`, no `RwLock`, no `RefCell`. The service pattern (Section 5.14) resolves borrow conflicts at compile time through disjoint field borrowing.

### 11.2 Event loop

Both applications use winit's `ApplicationHandler` trait as the main driver:

**Runtime** (`toki-runtime`):

- `resumed()`: one-time GPU and window initialization
- `window_event()`: input handling (keyboard, mouse, resize, close)
- `about_to_wait()`: main game loop — runs fixed or delta ticks, applies frame limiting, requests redraw

**Editor** (`toki-editor`):

- `resumed()`: GPU, window, and egui initialization
- `window_event()`: input handling and rendering on `RedrawRequested`
- no `about_to_wait()` override — relies on egui's repaint-on-demand model

### 11.3 GPU integration

GPU work is synchronous within the frame. WGPU device and surface are created via async functions wrapped with `pollster::block_on()` at startup — the only async code in the project. There is no tokio or async runtime. After initialization, all GPU operations (command encoding, buffer writes, draw calls, surface presentation) are synchronous calls on the main thread.

`GpuState` is owned as a plain struct, not wrapped in `Arc` or `Mutex`. Frame rendering follows a strict sequence: update buffers → encode render passes → submit → present.

### 11.4 Background tasks (editor only)

The editor spawns OS threads for long-running tasks (bundle export, asset validation) using `std::thread::spawn()`:

| Mechanism | Purpose |
|---|---|
| `std::mpsc::channel()` | worker → main thread message passing |
| `Arc<AtomicBool>` | cooperative cancellation signaling |
| `try_recv()` | non-blocking polling from main thread each frame |
| `JoinHandle::join()` | cleanup after task completion |

The worker receives owned inputs and returns results through its channel. A completed project switch requests cancellation and detaches the old receiver. A late result cannot update a new session, even after the same directory has reopened. A cancellation request can arrive after external work has started.

The editor also retains cleanup handles for retiring Inspect children. It sends Stop, gives the child time to exit and reaps it before releasing its scratch directory. Editor shutdown waits for outstanding cleanup. Ordinary Play Scene launches have a separate lifecycle.

### 11.5 Summary

| Aspect | Model |
|---|---|
| Game simulation | single-threaded, synchronous |
| GPU rendering | synchronous after one-time async init |
| Editor background tasks | OS threads with `mpsc` message passing |
| Shared mutable state | none — message passing only |
| Async runtime | none (no tokio) |

## 12. Performance and Resource Management

### 12.1 Frame timing

The runtime separates game logic timing from render timing:

**Game ticks** use one clock sample per active event-loop pass. Fixed mode consumes whole steps at 60 Hz and keeps the fractional remainder. Delta mode scales a single step by elapsed time. The [runtime clock](../crates/toki-runtime/src/app_timing.rs) treats a gap longer than eleven fixed intervals (about 183 ms) as a stall. Both modes resume with one normal step and discard the gap.

**Window activity** gates ordinary play independently of the pause menu. Losing focus or becoming occluded clears held gameplay input and pointer drags. The runtime restarts both clocks once the window is focused and visible again. Editor-controlled inspection, recording and replay keep polling for commands on their own fixed steps so the user can step the game from the editor.

**Render frame**: decoupled from game tick via `FrameLimiter`. Can be vsync-driven (unlimited), capped to a target FPS, or delta-timed. The frame limiter tracks target time (not actual time) to prevent drift accumulation.

### 12.2 Texture pipeline caching

`PerFrameLruCache<PathBuf, SpritePipeline>` in `toki-render` bounds GPU resource growth:

- **Capacity**: 64 pipelines (one per unique texture)
- **Lifecycle**: `begin_frame()` increments frame counter → `get_or_try_insert_with()` creates pipelines on first use → `evict_unused_lru()` removes entries not touched in the current frame
- **Guarantee**: actively used textures are never evicted; unused textures are cleaned up within one frame

### 12.3 Asset caching

**Runtime**: `DecodedProjectCache` (HashMap-based) caches deserialized scenes, tilemaps, atlases, object sheets, entity definitions, dialogs, and UI layouts. Assets are loaded once and cloned for consumers.

**Decoded images**: `BTreeMap` caches for raw RGBA8 images and palette-recolored variants. Two-level caching for indexed sprites: decode base image → recolor against target palette → cache both levels.

**Preloading**: common SFX assets are preloaded at startup. Music is streamed, not preloaded. A load plan determines what to preload per scene/map.

### 12.4 Sprite batching

Sprites are batched by texture to minimize draw calls:

- one `SpritePipeline` for the default atlas, plus per-texture pipelines for custom textures
- `OrderedDrawBatch` merges consecutive sprite submissions with the same texture key into a single draw range
- non-consecutive submissions with the same key remain separate batches (no reordering)
- vertex buffers are updated only when a `needs_buffer_update` flag is set

### 12.5 Tilemap chunk culling

Tilemaps use 16×16-tile chunks for visibility culling:

- `tilemap.visible_chunks(camera_pos, viewport_size)` computes which chunks overlap the viewport (with a half-viewport margin for smoother scrolling)
- `generate_vertices_for_chunks()` emits geometry only for visible tiles
- `CameraManager` caches the visible chunk set; vertices are regenerated only when the set changes
- projection updates also trigger vertex refresh

### 12.6 Entity visibility

Entity visibility is a linear filter (`visible` flag + `active` flag) over entity storage. There is no spatial index — entity counts in typical Game Boy-style games are small enough that linear iteration is not a bottleneck. If entity counts grow significantly, a spatial structure (grid or quadtree) could be added to `EntityStorage` without changing the service interfaces.

## 13. How to Extend the Engine

This section provides step-by-step guides for three common extension patterns. Each lists the files to modify in order.

### 13.1 Adding a new sparse entity component

Example: adding a `Dialogue` component that tracks per-entity conversation state.

1. **Define the component** — `toki-core/src/entity/components.rs`: add a new struct (e.g., `pub struct DialogueComponent { ... }`).

2. **Add to the bundle** — `toki-core/src/entity/storage/bundle.rs`: add `pub dialogue: Option<DialogueComponent>` to `OptionalEntityComponents`.

3. **Add sparse storage** — `toki-core/src/entity/storage/optional.rs`:
   - Add a `dialogue: SparseComponentMap<DialogueComponent>` field to `OptionalComponentRegistry`.
   - Add getter/setter methods: `dialogue()`, `dialogue_mut()`, `set_dialogue()`, `remove_dialogue()`.
   - Update maintenance methods: `is_empty()`, `optional_components()`, `apply_optional_components()`, `remove_all()`.

4. **Builder support** (if needed) — `toki-core/src/entity/builder.rs`: add a `with_dialogue()` method to `EntityBuilder`.

No changes needed to `SparseComponentMap<T>` — it is generic and reusable.

### 13.2 Adding a new rule action

Example: adding a `PlayEffect { target, effect_name }` action that triggers a visual effect on an entity.

1. **Define the action** — `toki-core/src/rules.rs`: add `PlayEffect { target: RuleTarget, effect_name: String }` to the `RuleAction` enum.

2. **Define the command** — `toki-core/src/game/rules/mod.rs`: add `PlayEffect { entity_id: EntityId, effect_name: String }` to the appropriate sub-enum (e.g., `AnimationCommand`).

3. **Buffer the action** — `toki-core/src/game/rules/actions.rs`: add a match arm in `buffer_rule_action()` that resolves the `RuleTarget` to an `EntityId` and pushes the new `RuleCommand` variant.

4. **Apply the command** — `toki-core/src/game/rules/commands.rs`: add a match arm in the relevant apply function (e.g., `apply_animation_command()`) that executes the effect.

5. **Editor — action kind** — `toki-editor/src/ui/editor_domain.rs`:
   - Add variant to `RuleActionEditorKind`.
   - Add match arms in `rule_action_kind()`, `rule_action_kind_label()`, and `default_rule_action()`.

6. **Editor — parameter UI** — `toki-editor/src/ui/inspector/rules_graph/action_editor.rs`: add a match arm in `render_action_parameters()` with UI controls for `target` and `effect_name`.

### 13.3 Adding a new editor panel

Example: adding a "Sound Browser" panel.

1. **Define the tab** — `toki-editor/src/ui/editor_ui.rs`: add `SoundBrowser` to the `CenterPanelTab` enum.

2. **Register the tab** — `toki-editor/src/ui/panels.rs`: add an `EditorTabSpec` entry to the `center_panel_tabs()` array and increment the array size.

3. **Create the context** — `toki-editor/src/ui/editor_context.rs`: define a `SoundBrowserContext` struct (implementing `Default`) and implement the `EditorContext` trait for it. The `render_center_panel()` method delegates to the panel's render function.

4. **Implement the panel** — create `toki-editor/src/ui/panels/sound_browser.rs` and implement `PanelSystem::render_sound_browser()` as a public static method taking `&mut egui::Ui`, `&mut EditorUI`, and `&mut CenterPanelHost<'_>`.

5. **Register the context** — `toki-editor/src/ui/editor_ui.rs`: instantiate `SoundBrowserContext` in the workspace initialization code where other contexts are registered.

Pattern reference: `MenuEditorContext` is the simplest existing context (empty default state). `MapEditorContext` wraps a single state struct. `SpriteEditorContext` shows a complex context with substantial state management.

## 14. Architecture Summary

The architecture consists of six layers:

1. **Schema layer** (`toki-schemas`) - canonical JSON schema definitions
2. **Persistence layer** - `project.toml`, scene/entity/map/atlas JSON files
3. **Core domain layer** (`toki-core`) - simulation, collision, rules, entity management, flags, dialogs
4. **Presentation infrastructure** includes WGPU rendering and text in `toki-render` and sound cue playback in `toki-audio`.
5. **Runtime shell** (`toki-runtime`) - game execution, audio playback, input handling, settings persistence
6. **Editor shell** (`toki-editor`) - project management, scene/map editing, asset inspection, entity/animation/sprite/dialog/rule authoring

Key architectural decisions:

- `control_role`, `movement_profile`, `ai_behavior`, and `category` are independent concerns
- map editing operates on map assets directly, separate from scene editing
- tile atlases and object sheets are distinct asset types
- project-level configuration (audio, display, menu) is separate from scene/entity settings
- runtime accepts both project directories and packed bundles
- `GameState` is a thin data holder decomposed into `WorldState`, `SceneState`, `ProgressState`, `RuntimeState`, `EffectRuntimeState`; domain logic lives in short-lived services (`MovementService`, `CombatService`, `InteractionService`, `StatEffectService`, `RenderQueryService`, `RuleEvaluationService`) that borrow fields directly
- `RuleCommand` is a grouped outer enum with eight sub-enums (`AudioCommand`, `AnimationCommand`, `MotionCommand`, `EntityCommand`, `InventoryCommand`, `UiCommand`, `SceneCommand`, `ProgressCommand`), each with its own apply module
- render backend is split into five focused traits (`RenderFrameControl`, `TextureBackend`, `SpriteBackend`, `TextBackend`, `ShapeBackend`) implemented by `GpuState`; consumers depend only on what they need
- sprite pipeline cache is bounded by `PerFrameLruCache` to prevent unbounded texture growth
- `EntityAttributes` is decomposed into `EntityGameplay`, `EntityRendering`, and `EntityBehavior` sub-structs
- entity storage uses a hybrid mandatory/sparse pattern: core data in `Entity`, optional components in `SparseComponentMap`
- the rules engine is a full submodule tree with event collection, condition evaluation, action buffering, and command application
- the flag system (`GameFlags` with `FlagValue::Bool/Int/String`) bridges rules, dialogs, and save/load for persistent game state
- timing supports fixed timestep (60 FPS) or delta-scaled modes
- rules system enables declarative scene behaviors without code changes, including dialog triggers, inventory manipulation, entity activation, teleportation, flag management, and save/load
- dialog trees are a first-class domain model with branching, conditions (including flag conditions), and runtime controller, feeding completion events back into rules
- AI behaviors are handled through a behavior-handler architecture with wander, chase, and run-and-multiply handlers
- 4-color palette system supports Game Boy-style sprite recoloring and post-processing effects
- camera system provides zoom-aware viewport with follow-entity and free-scroll modes
- scene transitions preserve player state across scene boundaries with configurable visual effects
- runtime and editor share menu/dialog composition and sprite-render request resolution through `toki-core`
- runtime viewport supports three modes (AspectFit, IntegerScale, WindowFill) with live switching
- runtime audio and display settings are persisted to `runtime_config.json` for cross-session continuity
- the editor provides dedicated authoring panels for entities, animations, sprites, dialog trees, and rule graphs in addition to scene/map editing
