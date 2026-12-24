# Which settings reach a running game?

This guide is a lookup for SYS-169 through SYS-186, [RUN-048 through RUN-071](05-runtime.sdoc) and [DATA-082 through DATA-088](07-data.sdoc). It distinguishes three files the runtime can read in one launch. Two share a filename and use different JSON structures.

| File | Located by | Purpose |
|---|---|---|
| Bundle `runtime_config.json` | Executable directory, then working directory | Optional pack, named startup scene, splash duration, mixer, display and menu |
| Project `project.toml` | Loose project or extracted package, up to 8 MiB | Runtime defaults, declarations, UI settings and revisit policy |
| Player `runtime_config.json` | Local save directory, alongside slot files | Versioned snapshot of audio_mix and display |

## Resolution order

1. [Read arguments](../../crates/toki-runtime/src/main.rs). An explicit `--project` skips the search for bundle JSON. An explicit `--pack` alone still allows that search.
2. Apply the first readable and decodable bundle configuration if the search is active. Its parent becomes the project path if unset. Resolve an enabled relative pack path from that directory. A missing, malformed or oversized file allows the next candidate.
3. If both project and pack are still absent, check for `project.toml` in the working directory. Only this route derives a missing scene from the first sorted JSON filename stem under `scenes/`.
4. For loose content, read project runtime metadata from the selected directory. Resolve project, pack and playtest paths to absolute paths before attempting to change the working directory.
5. The [application builder](../../crates/toki-runtime/src/app.rs) reads the [local settings snapshot](../../crates/toki-runtime/src/app_runtime_persistence.rs), resolves splash policy and builds startup state.
6. [Choose the content root](../../crates/toki-runtime/src/app_bootstrap.rs). For a pack, extract into a temporary directory, read runtime settings from the mounted `project.toml` and use the pack for game assets. The resource loader also reads [palette settings from the content root](../../crates/toki-runtime/src/systems/resources.rs).
7. Load content groups, choose resources and construct the selected world. A group error in loose content discards that group. The pack preload propagates the error. A missing scene name or failed game-state construction can still give fallback actors once resources have loaded.

## Field precedence

| Field | Effective behavior before live menu edits |
|---|---|
| Scene | CLI, then bundle startup scene. Automatic project detection can supply a filename stem. The editor passes its active scene explicitly. |
| Map | CLI, then first map of the matching scene, then resource discovery. Editor play can supply the selected map. Export writes the startup scene alone. |
| Lighting and effect limits | Project `[runtime.lighting]` enables the feature. Stored `lighting_preferences` select player limits independently of the display snapshot. CLI `--lighting off\|low\|standard\|high` and `--reduce-flashes` take precedence for the current launch. |
| Window scale and initial statistics visibility | CLI `--window-scale` from 1 through 8 and `--hide-stats`. These leave the logical resolution intact. |
| Splash duration | The CLI or editor can supply milliseconds. Bundle JSON can replace that value. Community policy bounds the result and enforces branding. Project-file application in the standalone launcher does not copy splash duration. |
| Audio and display | Bundle JSON applies individual supplied fields. A whole group that still equals its launch default can be replaced from project metadata. The builder applies a valid player snapshot before mounting a pack. Packed metadata can fill groups still at their complete defaults. |
| Menu, UI theme and dialog override | A supplied bundle menu replaces the menu group. Each group still equal to its default is eligible for the project metadata pass. The external bundle file omits the UI theme and narrative dialog override. |
| Scene persistence, flag declarations and transition duration | Read from the project metadata for loose or mounted content. The external bundle JSON omits these fields. |
| Indexed graphics | Project resource loading reads palettes and mismatch strategy again from the chosen content root. A supplied launch palette override is reapplied to the resources. |

Settings comparisons use the complete audio, display, menu, dialogue override and UI groups independently. A field assigned its default value leaves the group eligible if every other value in the group is also at default. Persistence, flags and transition duration are applied whenever project runtime metadata loads successfully.

During Inspect play, the startup scene can come from the recording. The runtime validates the starting room and anchor, uses fixed steps and writes player slots under the temporary session directory. See RUN-184 through RUN-186 and the [relocation checks](verification.md#editor-refactoring-and-workflow-checks).

## Reproduce direct project selection

From the repository root on Linux, this selects the same scene by name regardless of the initial working directory change made by the runtime.

```sh
cargo run --locked -p toki-runtime -- --project "$PWD/example_project/StarfallFerry" --scene 00_Harbor
```

For a controlled comparison, use a fresh local player-data directory. A prior save-directory settings snapshot can mask project audio and display values. See the [direct and exported comparison](review.md#what-changes-in-a-relocated-export) for the observed differences.
