# Architecture and implementation

Use this index to go from the [SDD/SAD](../SDD_SAD.md) to a behavior, its implementation and a check. The design describes intent. The [requirements](README.md) follow the code paths in this checkout. Items in the [decision list](approvals.md) remain open.

## Ownership and dependencies

The [Cargo workspace](../../Cargo.toml) has five members. A game consists of data read by the same runtime used for other games. Editing the source project, running that project and running an exported copy are distinct operations. A setting saved in one place can have a different effective value in another. See the [startup lookup](startup.md).

| SDD/SAD sections | What to follow in this version | Requirements |
|---|---|---|
| 1–3, 7.1, 14 | An author prepares files, an editor starts or packages the runtime, the runtime chooses content and advances gameplay, and a player can save locally | SYS-015, SYS-019, SYS-169 through SYS-186, SYS-265 through SYS-274 |
| 4.1–4.2, schemas | [Embedded schemas](../../crates/toki-schemas/src/lib.rs) describe shapes. The editor validates a subset. Core loaders decode their own Rust types. | DATA-012, DATA-103 through DATA-106, DATA-113 through DATA-142, EDIT-020 through EDIT-022 |
| 4.2, core | [GameState](../../crates/toki-core/src/game/mod.rs) and services own world updates, events and queries. The library can run without a window or device. | CORE-214 through CORE-224, CORE-228 through CORE-234 |
| 4.2, render | [Backends](../../crates/toki-render/src/backend.rs) receive prepared geometry, images and text. The renderer can also decode texture paths. | RENDER-047 through RENDER-068, RENDER-089 through RENDER-092 |
| 4.2, runtime | [Application](../../crates/toki-runtime/src/app.rs) owns startup, inputs, clocks, loading, audio and presentation. | RUN-048 through RUN-096, RUN-117 through RUN-146 |
| 4.2, editor | [Application](../../crates/toki-editor/src/editor_app.rs) owns the project session, windows, views, requests, caches and tool state. | EDIT-001 through EDIT-030, EDIT-238 through EDIT-257, EDIT-283 through EDIT-305, EDIT-490 through EDIT-493 |
| 4.2, fixtures | [Fixture source](../../crates/toki-test-fixtures/src/lib.rs) sits outside the workspace members. For the actual core integration test helpers see [support.rs](../../crates/toki-core/tests/support.rs). | RUN-147, RUN-159 |

## Domain model

| SDD/SAD | Current contracts |
|---|---|
| 5.1 Project and assets | DATA-001 through DATA-014, DATA-108 through DATA-110, RUN-001 through RUN-004 |
| 5.2 Definitions, instances and sparse components | DATA-033 through DATA-040, DATA-111, CORE-018 through CORE-039, CORE-247 through CORE-251, EDIT-327 through EDIT-352 |
| 5.3 Terrain, layers and legacy objects | DATA-024 through DATA-032, CORE-008 through CORE-017, CORE-243 through CORE-246, EDIT-080 through EDIT-100, EDIT-306 through EDIT-326 |
| 5.4 Audio | DATA-096 through DATA-098, CORE-207 through CORE-213, EDIT-228 through EDIT-232, RUN-117 through RUN-134 |
| 5.5–5.6 Rules and flags | DATA-041 through DATA-046, DATA-064 through DATA-067, CORE-088 through CORE-140, CORE-201, [trigger, condition and action tables](rules.md) |
| 5.7–5.8 Menus, conversations and authored displays | DATA-059 through DATA-063, DATA-068 through DATA-080, CORE-149 through CORE-200, RUN-028 through RUN-047 |
| 5.9 Autonomous behavior | CORE-075 through CORE-087, CORE-252, CORE-253 |
| 5.10–5.12 Camera, color and viewport | RENDER-001 through RENDER-005, RENDER-010 through RENDER-026, RENDER-093, RENDER-094, RUN-097 through RUN-116, DATA-089 through DATA-095, DATA-107 |
| 5.13–5.15 State, services and command groups | CORE-089 through CORE-096, CORE-113 through CORE-128, CORE-214 through CORE-224, RUN-009, RUN-146 |

For the current rule path, start with the [compiled modules](../../crates/toki-core/src/game/rules/mod.rs) and [rule engine](../../crates/toki-core/src/game/rules/engine.rs). The adjacent file `target.rs` remains outside the module list. Command grouping is an implementation choice. The timing and order of actions are observable in play.

## Dynamic views

| SDD/SAD | Path to exercise | Where to check the result |
|---|---|---|
| 6.1 | Start with a directory, bundle settings or a pack | RUN-048 through RUN-080, RUN-178 through RUN-181, DATA-082 through DATA-088 |
| 6.2 | Hold input through fixed and elapsed-time updates, interrupts and redraws | RUN-007, RUN-008, RUN-081 through RUN-094, CORE-089 through CORE-094, CORE-202 through CORE-206 |
| 6.3 | Create, open, switch and save projects with pending changes | EDIT-001 through EDIT-019, EDIT-283 through EDIT-285, EDIT-478, EDIT-486 through EDIT-493, EDIT-495 through EDIT-501 |
| 6.4 | Select a scene, arrange instances, anchors and entries, then preview | EDIT-101 through EDIT-138, EDIT-258 through EDIT-282, EDIT-447 through EDIT-458, EDIT-502 through EDIT-504, EDIT-508 |
| 6.5 | Change a terrain asset in a separate map view and reopen it | EDIT-080 through EDIT-100, EDIT-306 through EDIT-326, [map observations](review.md#which-map-changes-reach-disk) |
| 6.6 | Change the selection and inspect shared settings and per-item properties | EDIT-016, EDIT-017, EDIT-220 through EDIT-237, EDIT-291 through EDIT-304, EDIT-478 through EDIT-485 |
| 6.7–6.8 | Pause, navigate, choose a conversation branch, consume a result | RUN-028 through RUN-040, CORE-149 through CORE-179, CORE-102, EDIT-509, EDIT-510 |
| 6.9 | Cross an anchor, change resources and arrive during a fade | CORE-031 through CORE-039, RUN-010 through RUN-021 |
| 6.10 | Leave, revisit, save, change rooms, reload and revisit again | CORE-141 through CORE-148, RUN-022 through RUN-027, DATA-048 through DATA-058, DATA-145, CORE-257, CORE-258 |
| 6.11 | Turn a definition into a live sprite and draw it | CORE-019, CORE-026, CORE-030, CORE-255, RENDER-027 through RENDER-036, RENDER-049, RENDER-050 |
| 6.12 | Edit a graph, generate the rule list and follow a two-batch tick | EDIT-139 through EDIT-160, EDIT-205, EDIT-206, EDIT-460 through EDIT-477, EDIT-505 through EDIT-507, CORE-259, CORE-260, RUN-184 through RUN-186, [tick example](review.md#which-changes-are-visible-in-the-same-tick) |

The [sprite draw call](../../crates/toki-render/src/pipelines/sprite.rs) uses six vertices per sprite in a non-indexed range. At 6.11, inspect the range and the texture batch when diagnosing an unexpected sprite.

## Invariants in section 7.2

| Invariant | Scope in the implementation | Checks |
|---|---|---|
| I1 | One embedded registry supplies eight JSON schemas. A passing schema check alone cannot establish that the game can read the file. | SYS-289, [format comparisons](formats.md) |
| I2 | The game state owns live entities. The host owns interface controllers and presentation. The editor maintains drafts and a separate preview. | CORE-215, CORE-216, RUN-041, RUN-182, EDIT-285 |
| I3 | Explicit role governs player tracking. A scene entry can replace placed players, and travel can carry a player. Category alone cannot select one. | CORE-023, CORE-031 through CORE-035 |
| I4 | Explicit movement profile governs input. The legacy profile consults the role. The profile path reads speed even when `can_move` is false. | CORE-040 through CORE-044 |
| I5 | AI dispatch uses the configured behavior of eligible actors. | CORE-075 through CORE-087 |
| I6 | Map ownership is historical. The [scene loader](../../crates/toki-core/src/project_assets.rs) migrates recoverable legacy objects into decorations. The [current map](../../crates/toki-core/src/assets/tilemap.rs) stores layers. | SYS-057, SYS-067, DATA-032, CORE-028, EDIT-450, EDIT-451 |
| I7 | Placement and dragging share terrain checks when map context exists. Runtime movement also clamps to the world and tests blocking entities. A permitted placement does not establish a clear movement path. | EDIT-122, EDIT-127, CORE-045 through CORE-050 |
| I8 | Runtime and editor prepare render input. The two paths have different cache lifetimes and error handling. | SYS-269, RENDER-008, RENDER-009, RENDER-062 through RENDER-066 |
| I9 | A completed conversation can feed an exact dialog ID and outcome to rules. Traversal and cancellation decide which result reaches the queue. | CORE-102, CORE-158 through CORE-163, RUN-033 |
| I10 | Activation resets rule execution state. The destination can replace the player definition. The carried components and possible ID changes have narrower preservation rules. | CORE-033 through CORE-038, CORE-088, RUN-025 |
| I11 | Flags store general typed progress across rules. Rules can also observe prior changes to inventory, health and active entities. An active scene's once IDs and velocity overrides have a shorter lifetime. | CORE-096, CORE-106 through CORE-110, CORE-116, CORE-127, CORE-128, DATA-050 |

## Other design boundaries

| SDD/SAD | Finding in the source |
|---|---|
| 8.1–8.2 | The preview's [core resource manager](../../crates/toki-core/src/resources.rs) still starts from sample assets. The [runtime manager](../../crates/toki-runtime/src/systems/resources.rs) loads project resources. Offscreen and direct compositing also remain separate. See CORE-225, RUN-002, RENDER-063 and RENDER-065. |
| 8.3–8.5 | Validation depth, ownership of old objects and scene paths need separate checks. The runtime and editor share scene discovery. The editor checks the resolved paths and file revisions before publication. See [the resolver comparison](review.md#which-scene-does-the-project-mean), DATA-010, DATA-011 and DATA-032. |
| 9 | RUN-147 through RUN-177 follow the actual workspace, version sources, CI jobs and packaging scripts. The [release review](review.md#what-identifies-the-packaged-build) distinguishes configured behavior from observed package names. |
| 10 | [Core errors](../../crates/toki-core/src/errors.rs) and [render errors](../../crates/toki-render/src/errors.rs) supply typed failure paths. A blanket guarantee of panic-free execution would be stronger than the implementation. For example, [palette construction](../../crates/toki-core/src/project_runtime.rs) uses an assertion about a built-in value. Check specific paths such as CORE-226, RUN-063, RUN-096, RENDER-061 and EDIT-240. |
| 11 | Simulation runs on the runtime event loop. Device creation uses async functions, and the editor also initializes preview targets. The editor worker communicates through a channel and a shared cancellation flag. See SYS-267, EDIT-023, EDIT-024, EDIT-286, EDIT-287 and [the interrupted worker case](review.md#what-ends-a-background-operation). |
| 12.1 | Fixed-step catch-up, elapsed-time scaling, gameplay time and redraw pacing have distinct rules. See CORE-202 through CORE-206 and RUN-084 through RUN-090. |
| 12.2–12.4 | The [per-frame cache](../../crates/toki-render/src/per_frame_lru.rs) evicts older entries only while above the target. Entries can survive many idle frames and a busy frame can exceed 64 entries. Consecutive sprite batches preserve order. See RENDER-050 through RENDER-055, RUN-067 and RUN-139. |
| 12.5–12.6 | Visible chunks include extra space toward the high coordinates. The renderer can request the whole map. Visible decorations can render while inactive. See RUN-005, RUN-100, RENDER-007, RENDER-027 and CORE-024. |
| 13 | Extension examples illustrate possible work. A new component would affect CORE-020 and DATA-035, a new action would affect CORE-113 and DATA-064 through DATA-067, and a new panel would affect EDIT-243 through EDIT-245. The examples create no current feature obligations. |
