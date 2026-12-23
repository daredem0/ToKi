# Making games easier to build in ToKi

This is the original plan based on [Starfall Ferry and Bellwake](game-authoring-feedback.md). The [creator guide](game-authoring.md) walks through the six workflows in the editor.

Start with a question a creator can ask while playing. *I picked up a star. Why is the ferry still locked?* The editor should let me point at the ferry, find the two missing stars, and follow the rule back to their positions on the map.

[ToKi's goal](../README.md) is to let people make small, top-down pixel-art games in a visual editor and ship them with the same runtime. A creator should be able to explain a missed attack, reuse a working interaction and check a change without reading Rust, writing a script or editing JSON. Keep [simulation in the shared core](SDD_SAD.md#11-conceptual-overview) and decisions such as prices, damage and quest outcomes in project data.

## What to build first

| Order | What the creator can do | First proof |
| --- | --- | --- |
| [1. Inspect a tick](#1-show-why-something-happened) | Pause play, see what a rule read and follow the result back to the editor | Explain a locked ferry and a stuck cooldown |
| [2. Reuse an interaction](#2-copy-the-behavior-with-the-object) | Place an entity and its rules together, change its settings and undo the placement | Move a sinking pad and copy a monster with its loot |
| [3. Replay a short route](#3-record-a-playtest-without-writing-a-rust-test) | Record a few inputs and check the same outcome after an edit | Catch a changed whirlpool landing and an incorrect purchase |
| [4. Explain room resets](#4-tell-a-new-visit-from-a-loaded-save) | Choose what resets on a new visit and what survives a load | Keep the kill count without a hidden marker |
| [5. Preview reach](#5-show-what-can-hit-talk-or-trigger) | See where an attack lands and which character will answer | Explain a one-pixel miss and show the right prompt |
| [6. Share pixel-art UI](#6-share-a-pixel-art-hud-and-preview-dialogue) | Bind icons once and preview them with real dialogue at the intended window size | Replace eight copies of Bellwake's status display |

**First milestone.** Ship the inspector as soon as it explains the ferry and the cooldown. The copy tool can start alongside it. Replay reuses the recorded ticks. These three workflows correspond to proposals A96–A98 in the draft requirements review. Steps 4–6 can then proceed independently, each with a recorded route to check the result. [Measure the editor workflow](#how-to-decide-whether-it-helped) before and after each change.

### Why these examples

I counted the [project files](../example_project/) at `b6e4eda` and checked the ferry, whirlpool, cooldown, smith, sword and conversation examples below with temporary simulation tests. The numbers below describe that baseline. Bellwake now shares [one HUD](../example_project/Bellwake/ui/vitals.json) and uses entry reasons, range checks and nearest interaction.

- **Starfall Ferry** has 217 pads across nine ponds. Each has a matching `sink_*` and `splash_*` rule. Together they account for **434 of 526 rules**. The cost is keeping the sprite, two tile triggers and the target ID together when moving a pad.
- **Bellwake** repeats 74 identical rules in eight rooms, or **592 of 1,022 rules** in those rooms. Of these, 72 per room toggle 36 sprites. The other two, `found_shell` and `paid`, track shell changes for a sound cue. A shared HUD can remove **576 visual rules** while keeping the cue.

The atlas and object sheet fixes, entity center expressions, save slot repair, schema updates and runtime launch options are already in the [baseline](game-authoring-feedback.md#changes-that-these-projects-prompted). Keep their tests. The remaining work is to make the same tasks understandable and repeatable in the editor.

## 1. Show why something happened

**First pull request.** Use the [Starfall route test](../crates/toki-runtime/tests/starfall_ferry.rs) to trace `star_1` and `raise_sail` in [Two Bells](../example_project/StarfallFerry/scenes/03_TwoBells.json). From the dock go six tiles up and four left. Stop when the first star disappears, then step once. Capture the results as the real simulation evaluates them.

| Moment | What the creator should see |
| --- | --- |
| Enter tile (1, 2) | `star_1` hides star 10 and lights slot 11. The update check for this tick already ran. |
| Next update | Star 10 is inactive. Star 12 is still active, so the second condition fails. The third condition was skipped. |
| Select the failed check | Highlight star 12 on the map. Show star 14 as another live dependency, separately from what was evaluated. |
| Collect star 14 at (13, 4) | Boat 39 is still visible on the collection tick. The next update replaces it with sail 40 and enables departure. |

Add a test for this sequence with tracing enabled and disabled. Compare the same player position, active entities, flags and emitted requests. This first change needs no new project fields.

**Next, make it usable during play.** Add an opt-in **Inspect play** action beside Play Scene. The [editor launches a separate runtime](../crates/toki-editor/src/editor_app/runtime.rs). Let that runtime own Pause, Step and Resume. One step advances one simulation tick, even if rendering runs at another rate. Keep a bounded history for the selected scene, entity or rule. On pause or stop, write a snapshot to a temporary session file the editor can read. Include the scene revision so a changed graph cannot silently select the wrong node. Leave recording off in ordinary play.

- Instrument the existing [rule collectors](../crates/toki-core/src/game/rules/collectors.rs), [conditions](../crates/toki-core/src/game/rules/evaluation.rs) and [command application](../crates/toki-core/src/game/rules/commands.rs). Distinguish a missing trigger, disabled or already spent rule, failed condition, unresolved target, and a queued, applied or deferred action. Record values once, including random draws. Re-evaluating a condition for display could change the game.
- Show trigger participants, priority, tie order, reads and writes in the [actual tick order](../crates/toki-core/src/game/simulation.rs). Connect the rule ID and condition or action index to the flat inspector and [rule graph](../crates/toki-editor/src/ui/rule_graph.rs). Show the compiled order for shared nodes. Warn about unavailable participants and explain that Space requests an attack while E is a held interaction.
- Reproduce the cooldown failure in [Mosswalk](../example_project/Bellwake/scenes/02_Mosswalk.json). Start with charge 12 and remove only the first condition of `tick_charge` in a test copy. `enter_battle` queues a reset on start. The update still reads 12 and queues a decrement. Applying both produces **−1**. With the original condition, an inactive firefly marks a fresh room, so the decrement is skipped and the result is **0**. Show both writers and why the guard worked.

## 2. Copy the behavior with the object

Start with **Copy with rules** in the scene viewport. A creator selects a pad, sees the linked rules highlighted, and drops a copy on a different tile. Show the proposed changes before placement. Save ordinary scene entities and rules so the first version needs no new runtime format.

1. **Find the links.** Share a reference lookup between the inspector and copy tool. List incoming and outgoing references, including tile triggers, explicit entity targets, parsed [expression paths](../crates/toki-core/src/expression.rs), flags, dialogue outcomes and destination anchors. Offer rules on the same tile as candidates. A coordinate match alone does not establish ownership.
2. **Preview a copy.** Allocate new entity and rule IDs. In Two Bells, move both `sink_16` and `splash_16` from (2, 2) to the chosen tile and retarget both to the new pad. Keep the original in place. Across ponds, ask which dock a failed crossing should return to. Flag incoming references such as the rose in [Rebloom](../example_project/StarfallFerry/scenes/06_Rebloom.json) for an explicit choice.
3. **Commit one edit.** Update selected entities, rule lists, tile coordinates and graph metadata together. Remap parsed entity paths, never digits inside strings or item names. Reject unresolved required links or out-of-bounds placements before modifying the scene. Undo and redo the whole operation, including the allocated identities. When the copy moves later, offer to move its linked triggers in the same edit.
4. **Try the same tool on loot.** Select Mosswalk's sprout 54, pickup 55 and attack and reward rules. Offer a **Drop item here** preset that places an inactive pickup at the victim's center tile on death, before despawn. Derive the tile size from the destination map. Let the creator change item, count and damage. Show that the room's kill counter and gate threshold are shared design decisions.

**Acceptance.** Place two pads, cross each independently, undo the last placement and reopen. A missing pad still causes a retry. The rose restores only the chosen pads. Kill two copied sprouts on different tiles. Each drops its own reward once, and the gate opens at the chosen count. Check that the copied attack reads its own position.

Once these cases pass, save a working selection to the toolbox with named parameters. Start with independent copies. If a change must reach existing copies, offer an explicit preview of affected instances and local overrides before applying it. Avoid adding live inheritance to every scene to solve the first placement problem.

## 3. Record a playtest without writing a Rust test

Add **Record**, **Add checkpoint** and **Replay** to the inspection session. Start from a named scene and spawn with fixed timing and known initial flags and inventory. Record logical presses, holds, releases, primary actions and ordered dialogue choices. Dialogue can pause the simulation, so record the node and choice order even when the tick number stays the same.

Replay through the same [input handling](../crates/toki-runtime/src/systems/game_manager.rs) and [runtime tick](../crates/toki-runtime/src/app_tick.rs). Record the project revision and random draws from startup onward, including AI. If a draw or input cannot be reproduced, identify the first unsupported step. Keep recordings out of exports and isolate all slot operations in a disposable save directory.

| Record | Check | Change in a test copy |
| --- | --- | --- |
| Enter the [Undertow](../example_project/StarfallFerry/scenes/04_Undertow.json) whirlpool going right | After eight ticks of the last move the center enters (7, 6). The fox lands at tile (9, 2), pixel origin (144, 32). Hold right for eight more ticks and the origin is (152, 32). | Move the landing one tile. Replay should stop at the first changed position and open the `current` rule. |
| Buy the Sunblade from [Flint](../example_project/Bellwake/dialogs/smith.json) | With four shells, `forge` leads to `sunblade`, zero shells and one sword. With three, keep the purse and the Reed. | Change the debit in [Hushport](../example_project/Bellwake/scenes/01_Hushport.json). Show the first inventory mismatch and the dialogue outcome that led to it. |

Let creators deliberately replay after an edit. Show the expected and actual values side by side and keep the original checkpoints until the creator accepts new ones.

## 4. Tell a new visit from a loaded save

Keep the existing `OnStart` behavior and command order. Add an **Entry reason** condition to the [rule model](../crates/toki-core/src/rules.rs) and both rule editors. On the first tick distinguish project start, scene transition and slot restore. Clear the reason on subsequent ticks. Set it at [scene installation](../crates/toki-core/src/game/scene.rs) or [restore](../crates/toki-core/src/game/scene_restore.rs). Show it next to the project's room persistence setting. A transition can lead back to a persistent room.

Give the creator a **Reset on visit** preset. In Bellwake, run `enter_battle` only on start or transition and skip timer decrements on that same tick. When restoring a save, skip the reset and let the timers advance. Show which flags, inventory items and scene entities survive each operation, with links to rules that override the result. Verify the following in a copy before removing the firefly check.

| Action | Expected result |
| --- | --- |
| Retry a pond | Pads and stars return. The voyage's retry count increases once. A new voyage clears it. |
| Enter a guardian room while recharging | Charge starts at zero and the bell works immediately. |
| Save after defeating one sprout and reload | One sprout stays defeated, `won` stays at one and the existing cooldown advances normally. Two more kills open the gate. |
| Leave and return with room persistence off | Monsters return and the kill count resets. Delivered notes and purchased gear remain. Repeat with persistence on to check the selected policy. |
| Return by lifeboat | Gear and notes remain, the letter and loose shells are lost, and Kip receives one tonic. Show the rules responsible for that choice. |

## 5. Show what can hit, talk or trigger

Extend the [collision preview](../crates/toki-editor/src/ui/panels/entity_editor/collision_preview.rs) and runtime F4 overlay with the same geometry queries used in play. Label sprite center, current tile, grounding footprint, effective collision bounds and four [melee attack areas](../crates/toki-core/src/game/combat.rs). Show when the [entity definition](../crates/toki-core/src/entity/definition.rs) uses a footprint in place of the collision settings. For a teleport, draw the destination and warn about a blocked landing.

- **Sword.** Face left with the Reed equipped. Put sprout 54 on the same row, 27 pixels from Kip's center. A swing takes its health from 6 to 2. At 28 pixels the boxes only touch and health stays at 6. The overlay should explain the difference.
- **Enemy attacks.** A chaser can stop before it produces a collision. Offer circle and rectangle distance checks with a target picker, live range preview and a watched cooldown. Compare standing in the Glass Eye's cross with dodging both axes. Trace simultaneous hits through the winning damage amount, keeping Bellwake's strongest-hit choice in game data.
- **Conversation.** Offer an opt-in nearest eligible target using the [interaction system](../crates/toki-core/src/game/interaction.rs). Evaluate reach, active state and any facing constraint once for the prompt and the action. Break equal distances by stable entity ID. Keep existing multi-target rules available. Stand to Pip's right. At 32 pixels the prompt appears and E opens `post`. At 33 neither happens. Also check the space between Pip and Flint and an inactive villager.

## 6. Share a pixel-art HUD and preview dialogue

**First align validation with play.** I tried three small files. The [layout schema](../crates/toki-schemas/schemas/ui_layout.json) accepted an `image` widget that the [reader](../crates/toki-core/src/project_assets.rs) rejected with “Invalid atlas JSON”. The [scene schema](../crates/toki-schemas/schemas/scene.json) rejected `ShowUi` and `HideUi` even though both loaded. Test each file through both readers. Agree on the atlas and tile fields for an icon, support the two visibility actions, and report layout errors with the file and widget ID. Extend the example schema test to include the new `ui/` directory.

Start with one atlas icon and an existing `visible_if` binding. The [layout system](../crates/toki-core/src/ui_layout.rs) already provides expressions and persistent surfaces. Extend the [shared UI composition](../crates/toki-core/src/ui.rs) and its editor and runtime renderers to draw a named tile at integer scale. Support atlas selection, a clear missing-tile warning and sample values in the layout inspector.

1. Rebuild one heart with empty, half and full states. Turn the pattern into a reusable meter with six hearts driven by `player.health`. Test 0, 1, 2, 11 and 12 health and change the art once.
2. Share a single layout across the eight playable rooms using existing `ShowUi` and `HideUi` actions. Bind five charge segments, weapon, charm, tonic, notes and shell digits. Test 9 and 10 shells, all three recharge rates, a weapon swap, rescue and a direct slot load. Keep the HUD off the title, lifeboat and endings. Verify the coin chime plays on gain and stays silent on spending.
3. Use the same theme, font metrics and viewport transform as [runtime dialogue](../crates/toki-runtime/src/runtime_menu.rs). Preview the widest line, the most choices and a long speaker name at 640 × 480 and 960 × 720. Highlight clipping and let the creator select the offending line. Compare with play at both sizes.

**Migration check.** Change a heart in one layout and see it in Hushport and the Belfry. Remove the 576 visual rules and their display entities only after comparing captures. Preserve gameplay IDs and check old saves for stale entity or rule snapshots. If an old snapshot would restore a second HUD, keep the example migration separate until that case is handled.

## How to decide whether it helped

Run the same short session before and after each relevant change on disposable project copies. Ask someone unfamiliar with the internals to explain the ferry, place and move a pad, find a sword miss, change a loot count and replay the shop purchase. Give them the editor and game guides. Record completion, time, manual reference edits, failed attempts and where they needed help. The baseline was file-based authoring, so measure the editor workflow before claiming a speedup.

The target is **zero hand-edited IDs, source lookups or scripts** for these tasks. Ask the creator to predict the result before pressing Play. If a test passes but the creator still needs to read code, revisit the explanation or controls.

For each change, run the [Starfall Ferry](../crates/toki-runtime/tests/starfall_ferry.rs) and [Bellwake](../crates/toki-runtime/tests/bellwake.rs) playthroughs and [example validation](../crates/toki-schemas/tests/example_projects.rs). For new saved fields, check old files, save and reopen through the editor, validate the schema, and compare the same route from the project directory and a relocated export. Keep the current files usable until the creator explicitly adopts a new feature.

```sh
cargo test --locked -p toki-runtime --test starfall_ferry --test bellwake
cargo test --locked -p toki-schemas --test example_projects
```
