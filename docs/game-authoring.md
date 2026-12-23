# Building and checking interactions in ToKi

This guide uses [Starfall Ferry](../example_project/StarfallFerry/) and [Bellwake](../example_project/Bellwake/). Open a copy of the project to experiment. **Play Scene, Inspect play, Record, Replay and Export Game first save the working project.** A failed save stops the request. Inspection uses a temporary directory for slots, separate from a player's saves.

For a source checkout, build both programs from the same revision and launch the editor from the repository root.

```sh
cargo build --locked -p toki-runtime -p toki-editor
cargo run --locked -p toki-editor
```

## 1. Find out why the ferry is locked

1. Open Starfall Ferry, select **03_TwoBells** and click **Inspect play** next to Play Scene. Click **Record**.
2. In the game, go six tiles up and four left. Press **F8** when the first star disappears. Use **F9** to advance one tick at a time. You can also use Pause, Step and Resume in the editor.
3. In the editor, search for `star_1`. Move the Tick slider back to the pickup. The fox entered tile (1, 2). The rule hides star 10 and lights slot 11. The update checks had already run for this tick.
4. Advance the slider one tick and search for `raise_sail`. Leave **Fired only** off. Star 10 passes the inactive check. Star 12 is still active, so the second check fails. The game skips the third check. The linked objects at tick start show that star 14 was also active.
5. Click star 12 to mark it on the map. Closing Inspect play hides the marker. **Graph** opens the corresponding node. **Rule inspector** opens the same step in the list of rules. Select an object and use **Follow** to narrow the results to rules that involve it.

The last 32 simulation ticks are available on pause or stop. A blocked rule explains the first failed condition. The remaining entries distinguish a disabled rule, a spent one-shot rule and a trigger that never matched. The inspector warns if a tick exceeds 1,024 evaluations. It also samples the activity of up to 1,024 objects per tick. If you have changed a rule since recording the tick, record again to use the links.

Rules collect actions in batches. Within a trigger, higher priorities run first and ties use the rule ID. A later check in the same batch can still read the old value. Follow the queued action numbers to see what the game actually applied. Hover over the action to inspect the resolved command. A health change can resolve later. The entry shows its source and the resulting health when that happens.

## 2. Copy an interaction

In **Scene Viewport**, select pad 16 at (2, 2) in Two Bells and choose **Copy with rules**. Click the walkable tile (3, 2). The preview should show a new object and copies of both `sink_16` and `splash_16`. Check the boxes for the rules you want. Sharing a tile only makes a rule a candidate.

- **Place copy** makes one undoable edit. Drag the copy to another tile to choose which triggers follow. A move keeps the object's ID.
- To place the pad in another pond, switch rooms in the hierarchy while the copy window is open. Choose the destination's return dock and resolve any external targets. Review the preview again.
- In **06_Rebloom**, leave the rose rule unchecked and use **Also target copy** if the existing rose should restore this pad too. Copying the whole rose rule would duplicate its other actions.
- **Save to toolbox** stores an independent preset. Open it from **Toolbox → Saved interactions**. Replacing a preset affects future placements. Existing copies keep their local settings.

To test the copy, place a second pad at (5, 2), undo once, then save and reopen the project. Walk left along row 2 from the right. The copy at (3, 2) should sink before the original at (2, 2). Placing a pad on a water tile such as (4, 3) leaves the water collision in place.

For loot, open Bellwake's **02_Mosswalk**. Select sprout 54, use **Include objects and inactive pickups** to add pickup 55, then choose the attack and reward rules. Choose **Drop item here** to place the inactive pickup at the victim's center tile when it dies. Adjust the item name, count and damage, then check the shared `won` threshold in `open_road`. Changing that threshold affects the whole room.

## 3. Check an edit by replaying a route

Before recording, choose a scene and optionally a spawn anchor. Expand **Initial flags and inventory** to set item counts, flags and a random seed. Use **Start paused** to inspect the first update.

| In the game | In Inspect play | Effect |
| --- | --- | --- |
| F8 | Pause or Resume | Freeze the simulation or continue playing |
| F9 | Step | Advance a simulation tick, or wait for input at a dialogue or menu |
| F10 | Add checkpoint | Mark the current frame in the recording |
| Close window | Stop | Finish the session and keep its last report in the editor |

After stopping, use **Save route…** to keep a `.tokiroute` file. **Replay** uses the recorded starting conditions and inputs against the current project. **Open route…** loads a previous recording. Replaying leaves the reference untouched. To accept a different outcome, record the new route, then choose **Use new recording as reference**.

Try these two checks on project copies.

- In **04_Undertow**, hold right through the first whirlpool. The landing starts at (144, 32) pixels. Add a checkpoint, stop, change the destination in `current` by one tile and replay. The editor should stop at the first changed position and open the teleport action.
- In **01_Hushport**, start with four `Shell` items. Buy the Sunblade from Flint. Add a checkpoint, stop, then change the debit in `sunblade` to three. Replay should show one shell left. Check the `forge` outcome and the action that removed the shells.

Replay compares every frame, including frames between checkpoints. It checks scene, dialogue position, flags, player inventory, positions, activity, health and gameplay random draws. A frame can include a dialogue choice while the world is paused. Routes are limited to 18,000 frames. Use the keyboard for settings and custom UI. Unsupported pointer input stops recording and identifies the frame. Use ordinary **Play Scene** for a run without inspection or recording.

## 4. Set the rules for a return visit

Select a scene and expand **Room state and reset on visit** in the inspector. Check the persistence setting, expand **Room entities**, then use **Rules that change state** to follow a rule that overrides the defaults.

| Entry reason | What happens by default | Example |
| --- | --- | --- |
| Start | Load the starting room, player and declared defaults | Starting a new voyage clears the retry count through a game rule |
| Transition | Carry the player, gear and flags into a room | Retrying a pond restores its pads because room persistence is off |
| Restore | Load the saved visit, including inventory, flags and surviving entities | Reload Mosswalk after one defeat and `won` stays at one |
| Later | The first simulation tick has passed | A cooldown continues on subsequent updates |

`OnStart` still runs after a slot load. Add **Entry reason** to choose which cases pass. For a new room, **Reset on visit** builds an ordinary start rule from the flags and values you choose. Tick the updates that should skip that reset tick. In Bellwake, inspect the existing `enter_battle` and `tick_charge` rules before adding another reset.

For a quick check, choose **02_Mosswalk**, set the initial `charge` flag to 12 and record with **Start paused**. Step once. The entry rule sets `charge` to 0 and the update guard blocks the decrement. If you remove just that guard in your copy, the update still reads 12, queues the decrement and leaves `charge` at −1. Restore the guard after trying it.

Bellwake expects monsters to return when you revisit a room. If you enable room persistence, review the warning about resetting `won`. A gate that requires three kills could become impossible to open after the first enemy stays gone. The warning looks for death rules that increment a flag and entry rules that set or clear it. Check other kinds of counters yourself.

## 5. Check a missed attack or conversation

Select an object in **Scene Viewport** and enable **Reach**. The entity editor also previews the sprite, footprint and effective collision box. Use **F4** in the game to check moving objects. Review teleport destinations for blocked landings before placing them.

- **Sword range.** In Mosswalk, face left with the Reed. A sprout on Kip's row with centers 27 pixels apart takes four damage. At 28 pixels the boxes only touch. Melee needs an overlap.
- **Enemy range.** Add a **Within range** condition, pick both objects and choose a circle or rectangle. Distances use centers and include the boundary. Rectangles take horizontal and vertical distances from the center. In Inspect play, watch a cooldown flag to find out why a hit was delayed.
- **Conversations.** Use **Nearest interaction** with the same reach and facing settings on the prompt and the action. The closest eligible active character wins, with the smaller entity ID breaking ties. In Hushport, stand to Pip's right. At 32 pixels E opens the conversation. At 33 it does not. Existing `OnInteract` rules can still address multiple characters.

## 6. Share a HUD and check dialogue

In Bellwake, open **UI Editor** and select [vitals](../example_project/Bellwake/ui/vitals.json). Choose `hearts`, then vary **Sample values → Health** through 0, 1, 2, 11 and 12. The six icons use two health units each. A single remaining unit draws the partial tile. Editing the full, partial or empty tile here changes all eight playable rooms. **Reload icon art** refreshes a changed sheet.

Use **Image** for a named atlas tile and **Icon meter** for repeated segments. Choose an integer pixel scale. A visibility binding can hide an icon. A number binding can select a tile by appending a number to a prefix. Sample the shell count at 9 and 10. Bellwake uses tile `num9` for 9 and `num10` for the `9+` picture. Sample values affect only the preview.

Each playable room's `satchel` rule uses `ShowUi` for `vitals`. The title, lifeboat and endings use `HideUi`. The shell sound still comes from the game rules. To check a conversation, open **Dialog Editor → Preview dialogue**, try 640 × 480 and 960 × 720, and select **Widest line**, **Widest speaker** or **Most choices**. Select an overflow warning and use **Edit node** to fix the text.

## 7. Rename a project flag

1. Finish or cancel any pending **Copy with rules** or **Move with rules** operation. In the project inspector, expand **Flags**.
2. On a Bellwake copy, choose **Rename** for `letter`. Enter an unused identifier such as `letter_ready` and select **Preview**. Check the rules, graph nodes, conversation conditions, HUD bindings and toolbox candidates in the list. A quoted word in dialogue stays unchanged.
3. Choose **Edit** to adjust the request, **Cancel** to leave the project alone or **Confirm** to apply the whole change. A changed document, conflicting ID or unreadable file can stop the edit. Resolve the named conflict and preview again.
4. Use **Undo** and **Redo** from the scene or rules workspace, then **Save Project**. Save Dialog and Save UI Layout also request a project save while the change is pending. Reopen the project and exercise a rule that reads the new ID. Undo after a save works in the same editing session and requires another save to publish the reversal.

For a conversation or HUD, use its ID as the filename and a lowercase `.json` extension. Preview identifies conflicting filenames before changing a reference.

Use **Edit default** to change a starting value. **Delete** reports references you need to remove first. **Player slots and saved routes keep their previous flag names.** Decide how to handle older progress before shipping a rename. Record a new route if its starting flags need to change.

## 8. Save work and switch projects

- **Save Project** groups changes to scenes, authored rule graphs, settings, the current map and associated files, dirty conversations and layouts, and pending flag references. An ordinary save with no changes keeps the original file bytes. A first edit can reorder fields or include defaults in the files it touches.
- On a switch with unsaved work, **Save** writes to the original project. Use the sprite, animation or definition editor’s own save control if prompted. **Discard** takes effect when the other project opens successfully. **Cancel** returns to the current work.
- Save the current document before selecting another conversation, layout or map. Changing a conversation or layout ID and saving creates a copy. Choose an unused ID. Changing a shared tileset with a different name creates a private tileset for the edited map if its name is free.
- The editor stores preferences and personal views in the user configuration directory. On Linux this is normally `~/.config/toki/` or `$XDG_CONFIG_HOME/toki/`. When user settings are absent, it imports `toki_editor_config.json` from the launch directory if present. Panning or zooming leaves `project.toml` alone. Authored rule nodes and their positions stay in the project.

### Recover from an interrupted save

If a save fails, keep the editor open while you resolve the reported problem. Preserve any outside edits before retrying. When the editor reports an incomplete save, close other writers and **keep `.toki/pending-save-v1.json` with the project**. Make a copy including hidden files before resolving conflicting revisions. Reopening in this version attempts to restore the previous complete group. A file that matches neither recorded version needs manual review. Preserve both versions and the journal until recovery succeeds, including before switching back to an older editor.

### Project files and compatibility

If you use `[scenes]` in `project.toml`, keep each scene under `scenes/` and match its declared name to the entry. A nested path such as `scenes/harbor/arrival.json` can supply the room named `Town`. When that file exists, editing and play both use it. If it is missing, they use `scenes/Town.json` when available. Saving the fallback keeps the original mapping intact. Resolve duplicate destinations or a second file that would reappear after deletion before continuing.

- Toolbox presets live in `.toki/toolbox/`. Presets and `.tokiroute` recordings are excluded from exports. Placed objects and their rules travel with the scene.
- Existing projects can continue using their current rules and layouts. Use a matching runtime when adopting the new conditions or widgets. The editor and runtime accept `project.toml` up to 8 MiB. Older runtimes can miss settings above 1 MiB when a project has many authored drafts.
- Bellwake uses an explicit scene snapshot upgrade. On loading an older snapshot, the game adopts the current room rules and retires only the former display sprites numbered 10 through 45. It preserves the saved gameplay entities. Ordinary scenes without a `save_upgrade` keep their previous restore behavior.
- The [original experience report](game-authoring-feedback.md) and [implementation plan](game-authoring-plan.md) describe the games before these changes. The [Starfall Ferry](../crates/toki-runtime/tests/starfall_ferry.rs) and [Bellwake](../crates/toki-runtime/tests/bellwake.rs) tests exercise the scenarios in this guide.
