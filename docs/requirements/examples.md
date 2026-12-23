# Checking ToKi with example projects

These examples give concrete ways to exercise the [requirements](README.md). The games decide what a crossing costs, when a bell recharges and which ending appears. The engine provides movement, rules, inventory, conversations, transitions and saving. A change to a story does not by itself change those contracts.

## Start here

Use the repository root, actual Git LFS assets and a writable local data directory. Use disposable project copies for any edits or export checks. F5 replaces the first save slot. See [saving and switching](../game-authoring.md#8-save-work-and-switch-projects) before opening a second project with work in progress.

```sh
cargo test --locked -p toki-runtime --test starfall_ferry
cargo test --locked -p toki-runtime --test bellwake
cargo test --locked -p toki-schemas --test example_projects
```

The two route suites run fixed simulation steps with project resources and the runtime keyboard adapter. They dispatch scene changes through the core scene service. Bellwake also feeds choices into the conversation controller and writes temporary slot data. Test a real window separately for input priority, splash, audio, fades, player preferences and frame output. In particular, RUN-025 concerns the runtime's additional handling of a slot operation.

The [asset schema test](../../crates/toki-schemas/tests/example_projects.rs) covers the games' scene, definition, tilemap, tileset and sprite directories. The sprite check selects the object sheet schema for object sheets. The tests also check HUD layouts and round-trip every scene in all four projects. See [formats.md](formats.md) for codec and round-trip results beyond that test.

## Inputs to try

| Input | Ordinary play | When a menu or conversation is open | Requirements |
|---|---|---|---|
| W A S D | Profile movement, also available to key rules | Directions | RUN-007, RUN-035 |
| Arrow keys | No ordinary movement binding | Directions | RUN-007, RUN-035 |
| E | Held Interact, interpreted by project rules and nearby interactions | Suppressed for gameplay | RUN-007, CORE-052, CORE-090 |
| Tab | Advance authored UI focus when possible | No ordinary focus advance | RUN-045 |
| Enter or Space | Try the focused widget first. Unconsumed Space requests a primary action. | Confirm | RUN-008, RUN-035, RUN-045 |
| Escape | Pause | Back | RUN-034, CORE-163, CORE-166 |
| F3 or F7 | Toggle HUD or console statistics respectively | Same | RUN-091 |
| F4 | Toggle collision diagnostics | Suppressed for gameplay | RUN-135, RUN-035 |
| F5 or F6 | Save or load slot 1 respectively | Handled before the open screen | RUN-039 |

The [window handler](../../crates/toki-runtime/src/app_lifecycle.rs) and [gameplay bindings](../../crates/toki-runtime/src/systems/game_manager.rs) operate at different stages. Key rules observe the logical held set. A press that confirms a choice may never reach gameplay.

## Starfall Ferry

Run `just starfall` for the [playable puzzle](../../example_project/StarfallFerry/README.md). The [route tests](../../crates/toki-runtime/tests/starfall_ferry.rs) spell paths as U, D, L and R for W, S, A and D. Each direction lasts 16 fixed steps. A trailing `!` shortens the preceding move to eight steps for a whirlpool. The center of a sprite can cross into the next tile before a full-tile walk finishes.

| Test | Observable checkpoint | Engine contracts |
|---|---|---|
| `sail_from_harbor_to_dawn_and_replay` | Follow all ten ponds, arrive at Dawn with five stars and a perfect marker, then replay into First Light with three visible stars | CORE-103, CORE-104, CORE-118, CORE-123, RENDER-027 |
| `ferry_waits_and_lost_crossings_are_replayable` | One star lights a slot without releasing the ferry. A manual retry and a return to a sunken pad restore their ponds and leave two retries. | CORE-106, CORE-115, CORE-128, SYS-124 |
| `roses_restore_a_crossing_only_once` | Using the rose restores the pad count. The flower disappears until a fresh visit. | CORE-093, CORE-104, CORE-115 |
| `retry_changes_the_ending_and_replay_clears_the_counter` | A retry gives a four-star ending and the replay resets the flag to zero. | CORE-110, CORE-127, CORE-128 |

For a small rule trace, start with [Two Bells](../../example_project/StarfallFerry/scenes/03_TwoBells.json). Pick a star ID, find the tile-entry rule that deactivates it and follow the ferry's conditions. Compare a retry with a normal departure. For the rendering path, [compare three ways to enter First Light](review.md#when-does-terrain-animation-start).

## Bellwake

Start the [courier RPG](../../example_project/Bellwake/README.md) with the Cargo command below. In the [route tests](../../crates/toki-runtime/tests/bellwake.rs), a number is a duration in fixed steps, `X` taps Space and `.` waits. A route stops for conversation input. The tests use E for interactions and project-specific attack rules.

```sh
cargo run --locked -p toki-runtime -- --project "$PWD/example_project/Bellwake" --scene 00_Overture --window-scale 3 --hide-stats
```

| Test | Observable checkpoint | Engine contracts |
|---|---|---|
| `characters_and_pickups_pass_the_editors_component_checks` | Kip's definition and each stored scene entity produce no component warnings | CORE-249 through CORE-251, EDIT-022 |
| `both_songs_and_a_clean_restart` | A mid-fight restore retains the kill count. A save before the boss permits both endings. A new voyage restores the starter inventory and health. | CORE-073, CORE-102, CORE-120, CORE-143 through CORE-148 |
| `both_notes_can_be_recovered_mine_first_with_the_starting_gear` | Visit the mine before the grove and cross the bridge with both notes and the starting gear | CORE-034, CORE-109, CORE-123 |
| `smith_charges_once_for_the_choice_of_charms` | Buying Ward leaves two shells. Swapping to Ember keeps those two shells and changes the effect of an attack. | CORE-109, CORE-120, CORE-157, CORE-162 |
| `post_office_puzzle_weapon_swap_and_rescue` | A wrong stamp resets the sequence. A later solution unlocks the bow. At low health a tonic restores six points. Rescue keeps the acquired gear and clears loose shells. | CORE-071 through CORE-074, CORE-104, CORE-119, CORE-120, CORE-133 |
| `the_locked_gate_and_empty_purse_have_dialogue` | The locked gate has a reply. Standing between the villagers gives no conversation. An empty purse yields no sword. | CORE-052 through CORE-054, CORE-112, CORE-155 through CORE-157 |
| `glass_eye_marks_the_original_tile_so_the_cross_can_be_dodged` | After 79 steps, standing still leaves nine health and moving off both axes leaves twelve | CORE-119, CORE-129, CORE-133, CORE-138 |

Follow the `forge` outcome from [Flint's conversation](../../example_project/Bellwake/dialogs/smith.json) into the [Hushport rules](../../example_project/Bellwake/scenes/01_Hushport.json). A reply, a completion event and the commands that change inventory occur at separate stages.

## Other starting points

| Project | Exercise | Checks |
|---|---|---|
| [Top-Down Starter](../../crates/toki-editor/templates/top_down_starter) | Create a fresh project through the editor, start the village and compare the files with an Empty project. The template supplies content and the creator supplies the manifest. | SYS-001 through SYS-003, EDIT-001 through EDIT-005 |
| [TestPalette](../../example_project/TestPalette) | Change the global indexed palette in a copy. Compare the indexed player, the NPC with an override and the true-color control. Start the selected map even though another file in the map directory is invalid. | SYS-032 through SYS-034, RENDER-001 through RENDER-004, RUN-178, RUN-179 |
| [NewProject](../../example_project/NewProject) | Open Main Scene, follow the second scene, inspect the menu, a dialog and the authored layout. Compare revisiting a room before and after export. | SYS-124, SYS-133, SYS-143, SYS-154, RUN-058 |

For both older projects use `--project` with an absolute path. For example, from a POSIX shell in the repository root run

```sh
cargo run --locked -p toki-runtime -- --project "$PWD/example_project/TestPalette" --scene "Main Scene"
cargo run --locked -p toki-runtime -- --project "$PWD/example_project/NewProject" --scene "Main Scene"
```

## Loading and export observations

The figures below come from the original review. For the working draft see the [moved bundle and desktop checks](verification.md#editor-refactoring-and-workflow-checks). Bellwake now shares [one HUD layout](../../example_project/Bellwake/ui/vitals.json) across rooms. The [creator guide](../game-authoring.md) uses the current rules.

In a temporary checkout I selected each of the 27 scene files by name using the runtime startup builder. All 27 produced terrain batches. I also used the editor's bundle writer with a placeholder executable, moved each bundle, then used the runtime's pack loader on the requested start scene. The direct and mounted content agreed on the following observations.

| Project | Scene files | Authored rules | Selected scene | Map size in tiles | Conversations | UI layouts |
|---|---:|---:|---|---|---:|---:|
| Starfall Ferry | 12 | 526 | 00_Harbor | 15 × 11 | 0 | 0 |
| Bellwake | 12 | 1,030 | 00_Overture | 20 × 15 | 10 | 0 |
| TestPalette | 1 | 0 | Main Scene | 10 × 9 | 0 | 0 |
| NewProject | 2 | 8 | Main Scene | 24 × 24 | 1 | 1 |

The rule counts come from the scene JSON and include repeated patterns across rooms. An authored rule can remain untriggered on a route. Compare effective flags, theme and scene persistence separately in the [export findings](review.md#what-changes-in-a-relocated-export).
