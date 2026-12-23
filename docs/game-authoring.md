# Building and checking interactions in ToKi

This guide uses [Starfall Ferry](../example_project/StarfallFerry/) and [Bellwake](../example_project/Bellwake/). Open a copy of the project if you want to experiment. **Record and Replay save your editor changes before they start.** Save slots used during inspection live in a temporary directory, separate from a player's slots.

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

In **Scene Viewport**, select pad 16 at (2, 2) in Two Bells and choose **Copy with rules**. Click a new tile on the map. The preview should show a new object and copies of both `sink_16` and `splash_16`. Check the boxes for the rules you want. Sharing a tile only makes a rule a candidate.

- **Place copy** makes one undoable edit. Drag the copy to another tile to choose which triggers follow. A move keeps the object's ID.
- To place the pad in another pond, switch rooms in the hierarchy while the copy window is open. Choose the destination's return dock and resolve any external targets. Review the preview again.
- In **06_Rebloom**, leave the rose rule unchecked and use **Also target copy** if the existing rose should restore this pad too. Copying the whole rose rule would duplicate its other actions.
- **Save to toolbox** stores an independent preset. Open it from **Toolbox → Saved interactions**. Replacing a preset affects future placements. Existing copies keep their local settings.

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

Use **Image** for a named atlas tile and **Icon meter** for repeated segments. Choose an integer pixel scale. A visibility binding can hide an icon. A number binding can select a tile by appending a number to a prefix. Sample the shell count at 9 and 10 to check both digits. Sample values affect only the preview.

Each playable room's `satchel` rule uses `ShowUi` for `vitals`. The title, lifeboat and endings use `HideUi`. The shell sound still comes from the game rules. To check a conversation, open **Dialog Editor → Preview dialogue**, try 640 × 480 and 960 × 720, and select **Widest line**, **Widest speaker** or **Most choices**. Select an overflow warning and use **Edit node** to fix the text.

### Project files and compatibility

- Toolbox presets live in `.toki/toolbox/`. Presets and `.tokiroute` recordings are excluded from exports. Placed objects and their rules travel with the scene.
- Existing projects can continue using their current rules and layouts. Use a matching runtime when adopting the new conditions or widgets.
- Bellwake uses an explicit scene snapshot upgrade. On loading an older snapshot, the game adopts the current room rules and retires only the former display sprites numbered 10 through 45. It preserves the saved gameplay entities. Ordinary scenes without a `save_upgrade` keep their previous restore behavior.
- The [original experience report](game-authoring-feedback.md) and [implementation plan](game-authoring-plan.md) describe the games before these changes. The [Starfall Ferry](../crates/toki-runtime/tests/starfall_ferry.rs) and [Bellwake](../crates/toki-runtime/tests/bellwake.rs) tests exercise the scenarios in this guide.
