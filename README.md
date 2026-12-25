# ToKi — Top-down Kit for Game Boy–Style Games

[![CI](https://github.com/daredem0/toki/actions/workflows/ci.yml/badge.svg)](https://github.com/daredem0/toki/actions/workflows/rust.yml)
[![Coverage](https://codecov.io/gh/daredem0/toki/graph/badge.svg?branch=main)](https://codecov.io/gh/daredem0/toki)
[![Docs](https://img.shields.io/badge/docs-github%20pages-2ea44f?logo=github)](https://daredem0.github.io/toki/)
[![Release](https://img.shields.io/github/v/release/daredem0/toki)](https://github.com/daredem0/toki/releases)
[![License](https://img.shields.io/badge/license-MPL--2.0%20libs%20%7C%20ToKi%20License%20apps-blue)](./LICENSE.md)
[![Rust Edition](https://img.shields.io/badge/rust-2021%20edition-black?logo=rust)](https://www.rust-lang.org/)

<p align="center">
  <img src="./assets/TokiLogo.png" alt="ToKi Logo" width="320" />
</p>

**ToKi** is a fully data-driven 2D game engine and editor for Game Boy-style top-down games. Design your entire game — entities, scenes, rules, AI, maps, menus, dialogs, UI, and all gameplay logic — inside a visual editor, then export a ready-to-play build. **No programming required.**

The runtime is a generic interpreter: it reads JSON project data and a `.toki.pak` archive at startup and executes the game from that data alone. The same runtime binary runs any ToKi game without recompilation. Shipping a game is pairing editor-authored data with the pre-built runtime.

ToKi targets small, self-contained pixel-art projects that want an integrated workflow for asset authoring, scene editing, map editing, runtime UI, and export — all from one tool. It is built as a modular Rust workspace and stays focused on retro-style top-down games rather than being a general-purpose engine.

ToKi is under active development. Try the [lighting and atmosphere demos](#lighting-and-atmosphere-demos) to see how the same gust of wind moves rain, leaves and embers.

---

## Current Capabilities

### Engine & Runtime
- Modular workspace: `toki-core`, `toki-render`, `toki-runtime`, `toki-editor`, `toki-schemas`
- Pixel-art runtime with configurable resolution, zoom, and optional frame limiting
- Viewport modes: `AspectFit`, `IntegerScale`, `WindowFill` with live display-menu controls
- Runtime post-processing: Game Boy palette, ordered-dither quantization, tint, brightness/saturation, vignette
- Scene lighting with ambient and point lights, shadows, reflections and animated effects
- Independent wind, rain, fog, leaves, embers and lightning with scene settings and rule actions
- Project-level palette system with palette files, indexed atlas color-mode metadata, and palette conversion tooling
- Animated sprite-atlas rendering and static object-sheet rendering with correct depth-sorted draw order
- Tilemap rendering with chunk caching and camera-follow support
- Grounding-based fake-depth sorting: entities and decorations sort by ground contact point, not sprite bounds
- Sprite drop shadows anchored at the grounded footprint
- FPS-independent movement via sub-pixel accumulators for smooth projectile and entity motion

### Entity & Scene System
- Unified entity type system: `Creature`, `Human`, `Item`, `Decoration` with capability-based optional components
- Optional capability components: `MovementComponent`, `AiComponent`, `InteractionComponent`, `CombatComponent`
- `EntityKind::Decoration` for static scenery (no movement/AI/combat overhead unless promoted)
- `EntityKind::Item` with `PickupDef` for first-class item/pickup semantics
- Animated decorations with idle-state animation clips
- AI behaviors: `Wander`, `Chase`, `Run`, `RunAndMultiply` with authored detection radius and behavior parameters
- Projectile, pickup, and inventory runtime support
- JSON-based project assets with schema validation

### Narrative & Gameplay Logic
- Rule graph and flat rule authoring: event-condition-action pipelines with visual graph editor
- Rule triggers: `OnTileEnter`, `OnTileExit`, entity collision, damage, death, dialog events
- Rule conditions: flag queries, entity state/stat queries, expression conditions
- Rule actions: entity stat modification, velocity, teleport, spawn, emit particles (preset), scene switch, audio, UI, save/load
- Expression language: arithmetic, comparisons, logical operators, `flags.*`/`self.*`/`target.*` variable paths, `min()`, `max()`, `random()`, `abs()`
- Dynamic action fields backed by expressions: damage/heal amounts, flag values, velocity, teleport targets, spawn positions
- Game flags: `Bool`, `Int`, `String` values, persisted across scene transitions
- Dialog system: standalone dialog assets, branching on flags, line/end node conditions, placement and styling controls
- Save/load: stable `SaveData` with scene, player state, flags, camera, and authored-entity persistence; 3+ slots with timestamp metadata; `SaveGame`/`LoadGame` rule actions and menu actions
- Scene transitions: fade with configurable duration, project-level defaults, authored per-`SwitchScene` override

### Editor
- **Scene Viewport**: unified spatial canvas for entity, decoration, item, and spawn-point placement, move, delete, and selection — single undo/redo history for all spatial operations
- **Toolbox panel**: kind-first placement surface (`Creatures`, `Humans`, `Items`, `Decorations`) — the left-side Assets list is browse/inspect-only
- **Map Editor**: tile-only (brush, fill, pick); decoration/object placement moved to the Scene Viewport
- **Inspector**: capability-driven — shows only the sections relevant to the selected entity's kind and component presence; promoted decorations keep movement/AI/combat editing surface
- **Sprite Editor**: full pixel-level editor with brush, eraser, fill, line, rectangle, ellipse, magic erase, color picker, outline tool, selection (drag, float, paste preview), symmetry, dithered painting, undo/redo, dual-canvas, canvas resize/crop, import/merge, palette conversion
- **Animation Editor**: atlas preview, clip management, frame duration editing, live playback preview
- **Entity Editor**: entity browsing, category filtering, property editing, sprite/audio dropdown selection
- **Sound cues** let you audition recordings, vary attacks and reactions, and mix positional effects with continuous weather.
- **Dialog Editor**: standalone dialog asset authoring with node graph, branching conditions, and styling controls
- **UI Layout Editor**: visual canvas for authoring runtime HUD layouts with drag/resize, widget inspection, and shared editor/runtime scaling
- **Rule Graph Editor**: visual node-based rule authoring with expression validation and flag condition editing
- **Flag Manager**: project-level flag registry with list, create, rename, delete
- **Menu Editor**: visual menu preview with inspector-driven editing for screens, entries, submenus, and dialogs
- **Project Export**: hybrid bundle export with `.toki.pak` packaging and generated `runtime_config.json`
- **Asset Validation**: schema compliance checking for all project assets
- Per-frame LRU pipeline cache for textured sprites to reduce GPU state churn
- F11 borderless fullscreen toggle; scrollable tab bar

### Runtime UI
- Generic widget backbone: `Label`, `ProgressBar`, `GridContainer`, `Button`, `Slider`
- Anchored layout system with margin/padding; data binding via expression-based value paths
- `UiTheme` as the shared base; thin per-menu/dialog layout overrides
- HUD composition for persistent on-screen UI; rule actions: `ShowUi`, `HideUi`, `UpdateUiBinding`
- Project-wide UI event registry with editor validation for authored event identifiers
- Pause menu, confirmation dialogs, inventory view, and runtime settings overlays all rendered through the shared widget pipeline
- Runtime mouse hover/click interaction for menus, dialogs, submenus, and settings overlays

---

## Workspace Layout

```bash
toki/
├── crates/
│   ├── toki-core       # Shared game logic, asset/runtime models, UI composition, rules
│   ├── toki-schemas    # Canonical JSON schemas for asset validation
│   ├── toki-render     # WGPU rendering backend and low-level GPU integration
│   ├── toki-audio      # Shared cue playback, mixing and editor audition
│   ├── toki-runtime    # Runtime app shell, input loop, audio, loading, pack startup
│   ├── toki-tools      # Shared editor and CLI validation, inspection and project paths
│   ├── toki-cli        # Developer command line (toki)
│   └── toki-editor     # GUI editor, viewport tools, inspectors, project workflow
├── example_project/    # Playable games and sample projects for testing
├── docs/               # Design and architecture documentation
└── assets/             # Workspace assets such as logo and documentation images
```

---

## Running & Testing

### Play Starfall Ferry

Run `just starfall` from the repository root. Guide a ferry fox through ten ponds, collect the fallen stars and reach the boat. Each lily pad sinks after one crossing.

Press **E** to set sail, move with **WASD**, and press **E** during play to retry a pond. See the [game guide](example_project/StarfallFerry/README.md) for the Cargo command and editor notes.

### Bellwake example

[Bellwake](example_project/Bellwake/README.md) is an example action RPG with branching dialogue, equipment and boss fights. Its guide includes the Cargo command and controls.

The [game authoring notes](docs/game-authoring-feedback.md) compare what worked well and what took extra effort while building these two examples.

### Lighting and atmosphere demos

| Hushport · Bellwake | Ashfall · Forest after a fire |
| --- | --- |
| ![Kip rings the bell in Hushport as rain and leaves cross the market](docs/images/atmosphere/hushport.png) | ![Embers rise from three smoldering stumps above a misty forest path](docs/images/atmosphere/ashfall.png) |
| Press **Enter** twice to finish Iona's conversation, then **E** to ring the bell. The rain tilts first and the leaves follow. | Walk with **WASD** and press **E** to stir the ashes. Fine sparks race ahead of the heavier cinders while the fog drifts slowly. |

From the repository root, build the runtime and generate the demos with Python 3.9 or newer. The script creates editable copies of Bellwake and Starfall Ferry plus a standalone Ashfall project. It leaves the original games untouched and refuses to overwrite an existing directory.

```bash
cargo build --locked -p toki-runtime
python3 -B scripts/lighting_demo.py target/atmosphere-demo
```

Once `target/atmosphere-demo` exists, run either scene directly.

```bash
# Hushport
target/debug/toki-runtime --project "$PWD/target/atmosphere-demo/Bellwake" --scene 01_Hushport --window-scale 2 --hide-stats

# Ashfall
target/debug/toki-runtime --project "$PWD/target/atmosphere-demo/Ashfall" --scene Ashfall --window-scale 2 --hide-stats
```

During play, open **F2 → Atmosphere**. Turn **Wind** off in Hushport to see the rain fall straight down, or turn **Embers** off in Ashfall to isolate the fog. Choose **Scene** to follow the scene's rules again.

To experiment, open a generated project in the editor and select **Scene Viewport → Weather & Daylight → Test gust**. The [authoring guide](docs/game-authoring.md#add-atmosphere-to-a-scene) covers particle sources, windbreaks and rule actions. The generated projects also include [lighting demos in Glassworks and Two Bells](docs/game-authoring.md#try-it-in-hushport-and-ashfall).

#### Try weather and daylight

Generate a second set of projects to keep the scenes above available for comparison.

```bash
python3 -B scripts/lighting_demo.py --weather target/weather-demo
target/debug/toki-runtime --project "$PWD/target/weather-demo/Bellwake" --scene 01_Hushport --window-scale 2 --hide-stats
target/debug/toki-runtime --project "$PWD/target/weather-demo/Ashfall" --scene Ashfall --window-scale 2 --hide-stats
```

In Hushport, finish the conversation and ring the bell with **E**. Afternoon fades into night over three seconds as the rain continues. In Ashfall, watch cloud banks drift across the moon. Press **E** to stir the embers and trigger a dry lightning strike. The rumble follows after a distance-dependent delay.

#### Watch one minute in Hushport

This copy of Bellwake skips the opening conversation. Leave it running to watch the weather change, or walk around with **WASD**. Generate it once in a new directory.

```bash
python3 -B scripts/lighting_demo.py --weather-loop target/weather-loop
target/debug/toki-runtime --project "$PWD/target/weather-loop/Bellwake" --scene 01_Hushport --hide-stats --window-scale 2
```

Morning mist lifts into a clear day. A lunchtime breeze carries leaves and clouds across the square. Afternoon showers turn into a thunderstorm. By the 50-second mark the sky is clear and the lanterns light the two bridge entrances. The last four seconds fade back to morning.

The strip along the bottom shows the current conditions and elapsed time. Each cycle takes 60 seconds of play. The scene stays loaded, so wind and particles keep moving across the minute boundary. **F2 → Atmosphere** can hide individual effects. Use **Reduce flashes** to skip the lightning. The [authoring guide](docs/game-authoring.md#watch-one-minute-in-hushport) shows how to edit the sequence using scene rules.

#### Hear the sound cues

The generator includes [recordings for the demos](scripts/demo_audio/README.md). If you have an earlier copy, generate a fresh one. Use the forecast clock in Hushport to follow the mix. The breeze picks up at 11 seconds, rain begins at 28 seconds and the downpour starts at 34 seconds. Thunder follows the flashes at 38 and 44 seconds.

```bash
python3 -B scripts/lighting_demo.py --weather-loop target/sound-loop
target/debug/toki-runtime --project "$PWD/target/sound-loop/Bellwake" --scene 01_Hushport --hide-stats --window-scale 2

python3 -B scripts/lighting_demo.py --weather target/sound-demo
target/debug/toki-runtime --project "$PWD/target/sound-demo/Bellwake" --scene 05_Glassworks --hide-stats --window-scale 2
target/debug/toki-runtime --project "$PWD/target/sound-demo/Ashfall" --scene Ashfall --hide-stats --window-scale 2
```

In Glassworks, tap **Space** at the entrance for a miss. Approach the guardian with **WASD** and attack again. Listen for the warning, impact, creature response and loot. In Ashfall, press **E** to hear the thunder without rain.

In Bellwake, **Esc → Audio** adjusts Combat and Environment independently. Open the generated project in the editor and choose **View → Audio · Sound cues** to [edit or audition a cue](docs/game-authoring.md#add-sound-cues).

### Inspect and play from the command line

Build the developer tool and exercise a saved project from the workspace root.

```bash
cargo build --locked -p toki-cli
target/debug/toki validate --project Bellwake --json
target/debug/toki inspect --project StarfallFerry --scene 03_TwoBells --rule raise_sail
target/debug/toki benchmark --project OneFareShort --scene 03_Nave --ticks 3600
```

The [developer CLI guide](docs/developer-cli.md) walks through scripted play, replaying an editor route, capturing the same frame at noon and night, reading JSON results and connecting to a running editor.

### Using `just` (recommended)
```bash
just help
just build
just run-editor
just run-runtime
just test
```

To run the runtime directly against the sample project:
```bash
cargo run -p toki-runtime -- --project "$PWD/example_project/NewProject" --scene "Main Scene"
```

### Git hooks

Install Python's [pre-commit](https://pre-commit.com/) 4.4 or newer, [Gitleaks](https://github.com/gitleaks/gitleaks) with `git --staged` support, `just`, Git LFS and the Rust components `rustfmt` and `clippy`. Run `just install-hooks` once per clone. This keeps the Git LFS pre-push hook and installs isolated environments for ShellCheck, shfmt, Ruff and markdownlint-cli2.

Run `just check-hooks` to check staged changes. Gitleaks scans staged additions and redacts matches. The [hooks](.pre-commit-config.yaml) also detect private keys, validate JSON, TOML and YAML, check script permissions and limit new files outside Git LFS to 5 MiB. Shell, Python, Markdown and Justfile changes trigger their respective checks. Review and stage any whitespace or shell formatting fixes before retrying.

Rust changes trigger workspace formatting checks on commit. Changes to requirements and their tooling trigger reference and baseline integrity checks. Automatic formatters skip frozen snapshots.

If you installed the previous push checks, run `pre-commit uninstall --hook-type pre-push` once to restore the previous Git LFS hook. Run `just clippy`, `just test` and `just check-requirements` manually as needed.

### Quality & Important Targets
```bash
just fmt-check
just clippy
just quality-docs
just quality-licenses-check
just quality-licenses-generate
just important
just llm
```

### Code Coverage
```bash
just install-llvm-cov
just coverage-open
```

### Dependency License Hygiene
```bash
just install-cargo-deny
just install-cargo-about
just quality-licenses-check
just quality-licenses-generate
```

### Release Workflow (`cargo release`)
```bash
just install-cargo-release
just release-dry-run 0.2.5
just release-execute 0.2.5
```

Release behavior:
- Uses a shared workspace version for all crates.
- Allows releases from `main` and `develop`.
- Creates Git tags like `v0.2.5`.
- Expects `CHANGELOG.md` to be prepared before running release commands.
- Does not publish crates, but does push the release commit/tag automatically when executed.

### Direct Cargo Commands (equivalent)
```bash
cargo build
cargo run -p toki-editor
cargo run -p toki-runtime
cargo test --workspace
cargo install cargo-llvm-cov
cargo llvm-cov -p toki-core --open
cargo install cargo-deny
cargo deny check licenses
cargo install cargo-about
./scripts/generate-third-party-licenses.sh
cargo install cargo-release
cargo release 0.2.5 --workspace --no-publish
cargo release 0.2.5 --workspace --no-publish --execute
```

---

## Runtime Hotkeys

- `W` / `A` / `S` / `D`: Move player
- `Space`: Trigger primary action
- `Escape`: Open or close the runtime menu / dialog flow
- `F2` opens Graphics for projects that use lighting or atmosphere
- `F3`: Toggle in-window performance HUD text
- `F4`: Toggle collision debug rendering
- `F7`: Toggle console performance log output

---

## Documentation

- The [requirements guide](docs/requirements/README.md) connects user needs to current behavior, code and tests. Run `just check-requirements` to check the links. Run `just install-strictdoc` once and `just requirements` to build the HTML views.
- [Implementation observations](docs/requirements/review.md) and [proposed changes for review](docs/requirements/approvals.md) are separate from the current requirements.
- `just quality-docs` builds workspace rustdoc with Mermaid support.
- The `toki_core` rustdoc landing page includes both `README.md` and `docs/SDD_SAD.md`.

---

## Committing

Commit Message Shape Rules:

1. First line format: `<Prefix>: Brief summary` (no trailing period).
2. Allowed prefixes: `Add:`, `Change:`, `Fix:`, `Refactor:`, `Doc:`, `chore:`.
3. Leave exactly one blank line after the first line.
4. Start each body bullet with a dash and a space. Use one change per line with no blank lines between bullets.
5. Keep bullets short and parallel in structure; wrap only if needed and indent continuation lines.
6. Use bullets to state what changed and why; avoid long prose paragraphs.
7. Only use more than 3 bullets for very large commits.

Example:
```text
Change: Add tile trigger editing and viewport cursor readout

- Add `OnTileEnter` and `OnTileExit` rule editing in the core and inspector
- Migrate the example project rule graph and scene data to the new trigger shape
- Show the scene viewport cursor position in the toolbar with a `P/T` tile toggle
- Remove the dead selected-entity viewport stub and keep cursor state persistent
```

---

## Future Scope

Work is organized into phases. Phases 1 (Playable Narrative Game), 3.1 (In-Game UI Framework), 3.2 (Expression Language), 6 (Unified Scene Authoring), and 7 (Entity Capability Decomposition) are complete or largely complete. Active and upcoming work:

**Phase 2 — Rich World Presentation**
- Multiple tilemap layers (`ground`, `detail`, `above_entity`, `collision_only`)
- Auto-tiling (4-bit and 8-bit bitmask rules)
- Animated tiles with frame sequences
- Particle system with emitter presets

**Phase 3 (remaining) — Deeper Authoring Without Code**
- Advanced AI: patrol waypoints, guard behavior, line of sight, A* pathfinding
- Advanced animation: frame events, transition durations, animation layers, tween system
- Camera: smooth follow with dead zone, camera shake, bounds, scripted sequences
- Audio: adaptive music and acoustic zones

**Phase 4 — Reliable Shipping**
- Asset packing into `.toki.pak`
- Standalone export for Linux, Windows, macOS
- Web export via wasm-pack + WebGPU
- CI packaging and artifact verification

**Phase 5 — Ecosystem**
- Networking / multiplayer
- Plugin and mod system
- Accessibility features
- GPU particle rendering, texture atlas auto-packing, profiler overlay

---

## License

ToKi uses a mixed licensing model. See [LICENSE.md](./LICENSE.md) for the quick-reference overview.

### Open components — MPL-2.0

- `toki-core`
- `toki-render`
- `toki-schemas`

These crates are licensed under the [Mozilla Public License 2.0](https://www.mozilla.org/en-US/MPL/2.0/).

### Application layer — ToKi License

- `toki-audio`
- `toki-runtime`
- `toki-editor`

These components are governed by [LICENSE-TOKI.md](./LICENSE-TOKI.md).

**Non-commercial use is free.** This includes learning, hobby projects, school projects, game jams without monetization, and free game releases with no paid access or monetized features.

**Commercial use is permitted under LICENSE-TOKI.md without a separate written agreement**

If your game earns commercial revenue, read [LICENSE-TOKI.md](./LICENSE-TOKI.md) for reporting, payment, attribution, and release-notice requirements.

See each crate's `Cargo.toml` for the authoritative package license field.

### Logo Rights

The ToKi logo at `assets/TokiLogo.png` is **not** covered by the source-code licenses above. All rights to the ToKi logo are reserved.
