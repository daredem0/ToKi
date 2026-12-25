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

### Find the rule behind a tile

Select lily **#16** in **06_Rebloom** at (10, 2) and click **Show rules**. This pins the object in the Scene Editor. Read each rule as **When**, **If**, **Do**, then **Then** in execution order.

| Rule | Relationship to pad 16 | What happens |
|---|---|---|
| `sink_16` | Writes | Leaving the tile deactivates the pad. |
| `splash_16` | Reads | Re-entering an inactive pad adds a retry, plays the splash and returns to the dock. |
| `bloom_33` | Writes | Picking the rose restores 17 pads, including this one. |

A **Same tile only** result shares the coordinates. A rule using a participant chosen at runtime appears under **Trigger participants** in the object overview. Neither relationship links the rule to a behaviour. IDs are local to the room. In Last Crossing, object 16 is a star.

Choose **Selection** to pin the current object, **Scene** to unpin, **Project** to search across working rooms, or **Clear** to remove a filter. Ctrl+F focuses the Scene Editor search. Ctrl+Shift+F opens project search. Combine words with spaces. Use Up and Down to move through results, Enter to inspect a match and **Hide list** to give the form more space.

| Search | Try it in |
|---|---|
| `write:retries` | In **10_LastCrossing**, find 36 writers. Compare the manual `retry` trigger with the 35 splash rules. |
| `#16` or `tile:10,2` | Compare explicit references with tile triggers in **06_Rebloom**. |
| `read:won`, `write:won`, `flag:won` | In Bellwake, follow consumers and producers of a flag across rooms. |
| `trigger:ontileenter if:active action:playsound` | Find a combination of steps on one rule. |
| `to:03_TwoBells`, `id:splash`, `disabled`, `enabled`, `issue`, `dynamic` | Narrow by destination, ID, state, validation or runtime participants. |

**Overview** groups the room by trigger, object, flag or problem. One rule can appear in several groups. **Rules** lists matches in scene order. Select **Edit rule** to edit that rule, duplicate it or move it. **+ Rule** starts a new one. Use the ID field to give it a unique name. Priorities and ID tie-breaking determine execution within a trigger.

Click a step and **Focus graph**. **Fit chain** shows the path. **Shared by** lists other rules using the selected node. The same action can belong to both a splash and a manual retry. Check the scope prompt before changing a shared node. Choosing just one independent rule splits its path. A linked rule offers **Settings** instead. This discards the proposed graph edit and opens the instance so you can override a value or detach. **Full graph** shows all connections and supports layout changes. Inspect unfinished nodes in the draft section. **Back** and **Forward** return to previous views, including a search interrupted by a playtest jump. The older **All chains** view and **Edit all rules here** in the scene inspector remain available.

After recording a crossing, pause the game. Click **Last fired** in the selected rule to see the recorded checks and effects for that tick. If the recent history only contains failed checks for the rule, use **Last blocked**. Both links are limited to the same room and revision. The Inspect play filter accepts an exact ID such as `id:splash_16`.

## 2. Copy an interaction

In **Scene Viewport**, select pad 16 at (2, 2) in Two Bells and choose **Copy with rules**. Click the walkable tile (3, 2). The preview should show a new object and copies of both `sink_16` and `splash_16`. Check the boxes for the rules you want. Sharing a tile only makes a rule a candidate.

- **Place copy** makes one undoable edit. Drag the copy to another tile to choose which triggers follow. A move keeps the object's ID.
- To place the pad in another pond, switch rooms in the hierarchy while the copy window is open. Choose the destination's return dock and resolve any external targets. Review the preview again.
- In **06_Rebloom**, leave the rose rule unchecked and use **Also target copy** if the existing rose should restore this pad too. Copying the whole rose rule would duplicate its other actions.
- **Save to toolbox** stores an independent preset. Open it from **Toolbox → Saved interactions**. Replacing a preset affects future placements. Existing copies keep their local settings.

To test the copy, place a second pad at (5, 2), undo once, then save and reopen the project. Walk left along row 2 from the right. The copy at (3, 2) should sink before the original at (2, 2). Placing a pad on a water tile such as (4, 3) leaves the water collision in place.

For loot, open Bellwake's **02_Mosswalk**. Select sprout 54, use **Include objects and inactive pickups** to add pickup 55, then choose the attack and reward rules. Choose **Drop item here** to place the inactive pickup at the victim's center tile when it dies. Adjust the item name, count and damage, then check the shared `won` threshold in `open_road`. Changing that threshold affects the whole room.

### Link a reusable behaviour

1. In a disposable Starfall Ferry project, select lily 16 in **03_TwoBells** and open **Copy with rules**. Keep just `sink_16` and `splash_16` checked. Enter **Sinking Pad** in **Name** and choose **Create linked behaviour**. Review and apply. This links the selection in place.
2. Open **Edit shared defaults** and **Find copies**. Check **03_TwoBells** and **06_Rebloom** first. Click **Find matches**. Expand a room to inspect the proposed bindings. A difference in an exposed value can become a local override. A missing half, conflicting bindings, or a duplicate match requires inspection. Rooms with unfinished graph changes appear in the exclusions. Nothing is adopted during the search.
3. To cover the supplied project, select **All rooms**, search again and choose **Select exact only**. Expect 216 further matches. Review the nine affected rooms, then **Apply changes**. The first pad brings the total to 217. Undo once to reverse the entire batch. In **10_LastCrossing**, **Overview** now shows a group of 35 pads and ten room rules. **Rules** still has all 80.
4. Open a pad from its inspector button or the expanded behaviour group. Select **Override** for the retry increment, enter 7, review and apply. An explicit override remains local even when it equals the default. **Reset to default** resumes inheritance.
5. Open **Edit shared defaults** and change the increment from 1 to 3. **Review shared change** should show 216 affected instances and one exception. Check manual retry and the rose before saving. To make a structural change to just one pair, **Detach** it first. Its ordinary scene rules and object IDs remain.
6. Use **Behaviours** in the Scene Editor or **Linked behaviours** in the Toolbox for the project library. Choose **Place linked**, choose a tile and return anchor and review the placement. To make an independent variation, use **Place copy** or **Save to toolbox** instead.

In Bellwake's **02_Mosswalk**, try the same process with sprout 54 and its existing inactive pickup 55. Include both objects and their attack and reward rules. Leave the room-wide `open_road` check outside the selection. Compare the match for objects 56 and 57. Edit damage and reward count separately. Use the existing pickup when extracting, since **Drop item here** builds a new drop for an independent copy.

**Save Project** publishes the definitions, bindings, overrides and applied revisions in `.toki/behaviours-v1.json` with the affected scenes and authored graphs. Include this hidden file in project copies and version control. The runtime and exported packs use ordinary rules and pickup components. A missing file leaves them playable but loses the links. Restore the file from the same project revision to recover those links. An unreadable or newer file is left intact. Resolve diverged rules, changed maps, unfinished graph edits and external file changes before applying a shared edit. Reopen and review again if the files changed on disk.

## 3. Check an edit by replaying a route

The [developer CLI](developer-cli.md) can record and verify the same routes without opening an editor window. It reads the saved project. Use the optional live connection to inspect unsaved edits.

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

## 9. Light a scene and play an effect

### Try it in Hushport and Ashfall

Run these commands from the repository root. The script creates three disposable projects and refuses to replace an existing destination. The original examples retain their existing look.

```sh
cargo build --locked -p toki-runtime -p toki-editor
demo=$(mktemp -d)/lighting
python3 -B scripts/lighting_demo.py "$demo"
target/debug/toki-runtime --project "$demo/Bellwake" --scene 01_Hushport --hide-stats
```

Press **Enter** twice to finish Iona's conversation. Walk toward the Grove sign and watch the warm light follow Kip. Press **E** to ring the bell. Rain leans first, then the leaves lift and turn. Press **F2** outside a conversation and change **Lighting** to **Off** to compare daylight. Open the copy in the editor to change the lamps. In Hushport, choose **Lighting → Effects → harbor_bell** to scrub the wave and edit its keys. Use **File → Save Project** to keep those changes.

Close Bellwake and launch the second atmosphere scene from the same shell.

```sh
target/debug/toki-runtime --project "$demo/Ashfall" --scene Ashfall --hide-stats
```

Walk through the clearing with **WASD** and press **E** to stir the embers. Fine sparks pull ahead of the cinders. Mist stays low and moves slowly through the gust. Try hiding **Embers** from **F2 → Atmosphere** and then switch them back to **Scene**. Use **Esc** to back out through the menus.

| Scene | What to check |
| --- | --- |
| Bellwake · 01_Hushport | Four lanterns mark the two bridges. Switch off Wind to straighten the rain, or switch off Rain to see leaves on their own. |
| Ashfall · Ashfall | Sparks rise from three stumps. Check how the foreground trunks hide some flights, then try hiding Fog on its own. |
| Bellwake · 05_Glassworks | The marker charges at pulse 93. At 144 a bolt replaces the charge at the marked position. The original guard, hit and death rules still control the fight. |
| Starfall Ferry · 03_TwoBells | Each star sparkles where it was collected. The sail gets its own ring when the boat changes. |

### Watch one minute in Hushport

Generate a separate copy of Bellwake to watch a full day of weather without ringing the bell or starting a conversation.

```sh
loop=$(mktemp -d)/weather-loop
python3 -B scripts/lighting_demo.py --weather-loop "$loop"
target/debug/toki-runtime --project "$loop/Bellwake" --scene 01_Hushport --hide-stats --window-scale 2
```

The forecast strip shows the current conditions and elapsed time. Watch the mist lift, leaves blow across the square and clouds gather. At 28 seconds the rain starts. At 38 seconds lightning flashes. By 50 seconds the sky has cleared and the four lanterns light the bridge entrances. Morning mist returns at 56 seconds. The loop repeats without reloading the scene, so you can keep walking with **WASD**.

To change the sequence, open `01_Hushport` in the editor and search the scene rules for `weather_`. The `weather_clock` rule counts 60 ticks per second. For example, edit `weather_squall` to change how hard the wind blows during the downpour.

### Author a look

1. Enable world lighting under **Project → Display → Lighting**. Choose a default style and quality. **Palette** limits the world to the style's four colours or a custom palette of 4, 8, 16, 32, 64 or 256 colours. The existing whole-frame filter can still change colours after this step.
2. Select the scene, then open **Lighting** in the scene viewport. **Environment** controls ambient colour and strength. Follow **Weather & Daylight** to set time and weather.
3. In **Lamps**, click empty space to place a lamp. Drag the centre to move the lamp and the handle on the right to resize it. Adjust softness to shape the edge. For a **Warm Lantern** point light, radius sets the outer limit. Most light stays close to the wick. Setting a custom colour switches back to the standard soft edge. **Duplicate lamp** copies its settings and nudges the copy eight pixels along each axis. For a line, X and Y are endpoint offsets. For a rectangle they are half extents. A ring uses Width for the band. **Reset colour** follows the preset again.
4. To carry a lamp, select an entity before opening the tool, then attach the lamp. X and Y now give offsets from the entity centre. For a player created on entry, use an **OnStart** rule with **Lighting → Set entity light → Player**.
5. In **Paint**, choose terrain, sprites or both. Drag a rectangle across as many tiles as needed. Paint applies to that world location, including objects moving through it. Later rectangles take precedence. Erase removes the top rectangle at the click. A scene holds up to 128 regions. Use the **Materials** and **LightMap** preview views to check the result.
6. **Loop**, the scrubber, preview quality and **Original** only affect the editor view. Close the window to resume ordinary selection. Undo and redo operate on authored scene edits.

Stone receives light normally. Unlit terrain protects a label from light and weather. Emissive paint keeps a surface bright. Add a lamp to illuminate its surroundings. Metal accentuates highlights, Water samples a local reflection, and Blocker cuts off lamps with shadows enabled. Under **Surface ramps**, choose four palette indices per material from dark to bright. Ramps use illuminated luminance. Dither is anchored in world pixels.

### Add atmosphere to a scene

Open **Scene Viewport → Weather & Daylight**, or select a scene and follow the link in its inspector. The panel works even if project lighting is disabled. Choose a time, enable weather and select a layer name to edit its settings. **Weather enabled** controls the whole group, including leaves and embers. Switching it off keeps the individual settings, time, lamps and spell effects.

**Morning**, **Lunchtime**, **Afternoon** and **Night** hold a fixed time until a rule changes it. Choose **Use existing lighting** for interiors or the original scene lighting. An older day cycle continues unchanged until you explicitly apply a fixed time. The old cycle stays available when you switch back. **Rule fade** is the default duration for time changes during play.

Morning starts dim and warm even with fog off. Lunchtime shows the scene at its base brightness. Afternoon warms the light, and Night leaves a faint blue fill at about 3% of noon’s luminance. Fog follows the ambient light. Preview Night with the player away from lamps to check the route, then use local lights to guide the eye toward doors or landmarks.

| Layer | What to adjust |
| --- | --- |
| Wind | Drag the arrow to point left or right. Set typical speed from 0 to 100%. The graph shows signed velocity and the average absolute speed in world pixels per second. Open **Advanced wind** for gustiness, squall frequency, squall strength and the scene seed. Draw windbreaks on trees or buildings. |
| Rain | Set density, drop tint and wind response. With Wind off the drops fall straight down. |
| Fog | Position the band with its top and height. Adjust colour, density, ground mist, breakup, edge fade and response. The broad layer follows prevailing wind and ignores brief gusts. |
| Leaves | Choose a green or autumn palette, amount, flutter, fall speed, wind response and depth. |
| Embers | Adjust amount, heat, ambient share, cinders, depth and wind response. Enable glints to let nearby hot cinders catch water or metal paint. |
| Clouds | Set cover, shadow strength, softness and wind response. Shadows move with the prevailing wind. Enable the cloud bank and set a world rectangle to show clouds over a sky or moon. |
| Thunder | Choose strike frequency. At 0%, only **Trigger strike** and **Test strike** start a strike. Enable Lightning to light the landscape, Rumble for delayed audio, or both. Rain and clouds are independent. |

For a top-down scene like Hushport, leave **Show a cloud bank in the sky** off. Lightning briefly lights the terrain and actors from above. For a scene with visible sky like Ashfall, enable the bank under **Clouds** and fit its rectangle to the sky in world pixels. Use **Test strike** to see light spread through the folds. Occasional forks appear only inside the bank.

With **Leaves** or **Embers** selected, choose **Draw source** and drag a rectangle on the map. Drag a region to move it or its bottom right corner to resize it. **Esc** cancels a drag. Use up to 64 rectangles per layer in world pixels, each at least one pixel wide and tall. Without sources, leaves enter from above and embers rise from scattered ground points. Mixed depth assigns each flight a fixed position behind sprites, in front of sprites but behind foreground tiles, or in front of both.

Scrub the one-minute preview, pause, advance one tick with **+1**, or enable Wind and press **Test gust**. **Solo**, **Mute**, playback and the test gust affect only the preview. Use **File → Save Project** to keep authored changes. Undo also works for a completed drag or a weather conversion.

**Clear preview** hides weather while editing. **Clear tests** removes preview commands such as gusts and strikes. Scrubbing is silent. **Test strike** auditions the assigned thunder cue or the first selected project recording. The runtime varies delay and gain with distance. A cue controls its own variations. With no cue you can still choose up to 16 project recordings. Missing audio leaves the flash visible. Disabling Thunder, Rumble or weather cancels pending thunder, as does leaving the scene. **Reduce flashes** keeps sound available.

**Weather presets** offers Clear, Breezy, Overcast, Rain and Thunderstorm. **Save current** writes a reusable JSON preset. **Load** selects a custom preset and **Apply weather preset** copies its settings into this scene in one undoable edit. This preserves time, seed, windbreaks, sky rectangle, leaves, embers and particle sources.

#### Change one effect during play

In the flat or graph rule editor, add an **Atmosphere** action. Choose **Set atmosphere** to switch a layer, adjust intensity, or both. Intensity controls typical wind speed, flash strength, rain or fog density, particle amount, cloud cover, thunder frequency or rumble volume. **Keep switch** changes the stored level without enabling a disabled layer. **Reset channel** returns one layer to its scene settings. **Gust** adds a passing wind pulse when wind is enabled. No target entity is required.

**Set time of day** and **Reset time of day** use the scene fade unless overridden. **Weather switch** controls the weather group. **Trigger strike** requires Thunder. These actions share the same ordering as other rules. A direct ambient light command takes precedence until the next explicit time change. Reset time returns to the authored setting.

This scene starts on a rainy afternoon with wind and a canopy source.

```json
{
  "daylight": { "time": "afternoon", "fade_ticks": 180 },
  "atmosphere": {
    "seed": 28,
    "clouds": { "enabled": true, "cover": 55 },
    "storm": { "enabled": true, "frequency": 50, "rumble": false },
    "lightning": { "enabled": true },
    "wind": { "enabled": true, "direction": "left", "strength": 52 },
    "rain": { "enabled": true, "density": 100, "wind_response": 85 },
    "leaves": { "enabled": true, "amount": 36,
      "sources": [{ "position": [272, 27], "size": [49, 26] }] }
  }
}
```

Use these actions individually or combine them in a rule. For example, a bell can summon a gust and a strike as the harbour fades to night.

```json
[
  { "Atmosphere": { "Gust": { "strength": 65, "ticks": 84 } } },
  { "Atmosphere": { "SetTime": { "time": "night" } } },
  { "Atmosphere": "TriggerStrike" },
  { "Atmosphere": { "SetWeather": { "enabled": false, "fade_ticks": 60 } } },
  { "Atmosphere": { "ResetTime": {} } },
  { "Atmosphere": { "Set": { "channel": "rain", "enabled": false, "fade_ticks": 90 } } },
  { "Atmosphere": { "Reset": { "channel": "rain", "fade_ticks": 30 } } }
]
```

Amounts and responses range from 0 to 100. At 60 fixed ticks per second the example gust lasts 1.4 seconds. A fade of zero applies immediately. Interrupting a fade starts from the current level. Turning a layer off preserves its intensity. Pausing freezes the effects. Scene entry restores authored defaults. Use an entry rule and a flag for weather that follows story progress. In **Inspect play**, expand **Weather & Daylight** to check the ambient source and levels and see why a layer is hidden.

#### Open an older scene

Scenes without an atmosphere block keep their original weather until a weather action runs or you convert them. Setting the time alone leaves legacy weather intact. **Preview conversion** shows the independent layers. **Apply conversion** clears the old weather and saves the new settings in one undoable edit. When both are present the atmosphere block takes precedence. The first weather action in an unconverted scene starts from its current weather for that visit. Legacy lightning keeps its fixed cadence until conversion. Enabling Thunder in a scene with legacy lightning offers a preview and a choice to apply or cancel.

After conversion, **Set environment** still changes style. Its weather choice affects rain, fog and automatic lightning. Clear turns all three off, Mist adds fog alone, Rain includes light haze, and Storm also adds lightning. Wind, leaves and embers keep their settings.

### Trigger a spell

**Effects** previews a built-in lightning strike, charge, bell, sparkle, beam or explosion. Click the map for the preview position. **New timeline** stores a named effect in this scene. Give the first light a preset and shape, then add keys for radius and strength. Keys use ticks relative to the track start. Add a delayed burst, mute or duplicate tracks and step through the result. A timeline may contain 32 tracks with up to 64 keys per light over 3,600 ticks.

In either rule editor, choose **Lighting**. Play the built-in effect or enter the timeline ID with **Play timeline**. Pick a target or choose **Fixed point** to enter a position. Following uses the current target centre. A snapshot stays at the original position. Starting again on the same target and channel replaces the previous effect unless stacking is enabled. **Stop effect** cancels the entire channel including delayed tracks. Keep attack markers and damage in ordinary gameplay rules so players who reduce effects can still see the warning.

A timeline belongs to its scene. After a rename, update the timeline ID in each rule that uses it. Save checks lamp attachments and timeline references before writing the project. If it reports a missing reference, correct the indicated lamp or rule and save again.

**Set light group** fades lamps with a matching group. **Set ambient light** fades towards a colour and strength. **Set environment** switches style and weather. Visual overrides and bursts reset when entering or restoring a scene. Use game flags and entry rules for durable changes.

### Player settings

F2 opens Graphics for projects that use lighting, atmosphere or atmosphere rules. In **Atmosphere**, choose **Scene** to follow the level and its rules or **Off** to hide an individual layer. Choose **Effects → Off** for all temporary effects. The player's quality, temporary effect strength, reduced flashes, particle density and shake are stored with the runtime preferences. **Reset lighting** clears those overrides, including the individual layer choices. Low, Standard and High allow up to 8, 32 and 64 visible light contributions, with 0, 4 and 8 shadow casters. A branching bolt uses several contributions. Low also skips reflections. Use `--lighting off`, `--lighting low`, `--lighting standard`, `--lighting high` or `--reduce-flashes` for one run. These switches leave stored choices unchanged.

## Add sound cues

A **clip** is a recording. A **cue** gives one or more clips a reusable name and playback settings. A rule, actor or weather layer can refer to that name. Try this in a [freshly generated Bellwake](../README.md#hear-the-sound-cues) to start with a working library.

### Make and audition a cue

1. Open a project and choose **View → Audio · Sound cues**. Choose `reed_swing` from the list and click **Audition** several times. **Listen** plays one individual clip. A loop audition runs for up to 12 seconds or until **Stop**.
2. Click **New**. Give the cue a unique ID such as `short_swing`. Use letters, digits, underscores and hyphens. **Import clip…** copies an OGG, WAV or MP3 into `assets/audio/sfx/`. **Refresh** finds recordings added outside ToKi. Each filename without its extension must identify one recording.
3. Use **Add clip** to choose alternatives. Select a one-shot for a single action or a loop for a continuous layer. Choose **Combat** as the bus for a weapon. A bus groups sounds under one volume control.
4. Choose **Shuffle bag** to hear each take once before another cycle. **Sequential** follows the list in order. Change it with **Up** and **Down**. **Random** allows immediate repeats. Try a pitch range of −45 to 45 cents and a gain variation of 2 dB.
5. **Save cue** writes the recipe immediately. **Undo cue save** and **Redo cue save** apply to these files. Save any rule, actor or scene changes separately. Finish or discard a cue draft before switching projects.

If a recording is missing or damaged, **Audition** reports its name and plays any working alternatives. Replace the file and use **Refresh** to reload it. Missing or ambiguous names must be resolved before saving the cue.

For example, save this recipe as `assets/audio/cues/short_swing.json` in the generated project. The ID inside the file is the reference that actors and rules use.

```json
{
  "version": 1,
  "id": "short_swing",
  "kind": "one_shot",
  "bus": "combat",
  "clips": ["bw_swing_a", "bw_swing_b"],
  "gain_db": -6,
  "gain_variation_db": 2,
  "pitch_cents": [-45, 45],
  "radius_px": 220,
  "cooldown_ticks": 2,
  "limit": { "scope": "source", "voices": 3, "overflow": "replace_oldest" }
}
```

### Put sound on an actor

Open the actor's audio settings in the Entity Editor or the inspector. Under **Combat sounds**, give Kip a **Swing** and an **Impact**. On the enemy choose **Hurt** and **Death**. A miss plays the swing. A hit plays an impact at each victim. A lethal hit plays death in place of hurt. A damage rule can still add a flash or a loot sound. Remove an old **PlaySound** action if it duplicates a reaction.

When editing JSON, a single binding is enough for an actor definition or a scene instance. For example, `{"audio":{"cues":{"swing":"short_swing"}}}` uses the default footstep distance of 32 pixels and hearing radius of 192 pixels. If the actor already has an `audio` block, add `cues` inside it to keep existing settings.

Use **Weapon overrides** to add an inventory item such as `Sunblade`. The first item the attacker owns in the list wins. Empty slots inherit the actor defaults. A projectile keeps the impact chosen when fired, even if the inventory changes in flight.

**Movement sounds** replaces a matching raw movement or collision file only while a cue is assigned. Footsteps follow the existing distance or animation-loop trigger. For exact timing choose **Animation sounds → Add frame sound**, select the animation and set the frame, counting from 0. A marker plays on every visit to that frame. Choose one footstep method per step to avoid doubling it.

### Trigger an effect or place a loop

Use **PlayCue** in a rule. Leave **At entity** off for a global sound. A targeted sound takes its position from the entity at the time of the request. Enable **Spatial** on the cue to pan and attenuate within its radius in world pixels. A listener at the edge hears silence.

These are two separate rule actions. An attack rule can schedule a warning, and an interrupt rule can cancel pending warnings in that group. At 60 ticks per second the delay below lasts half a second. Cancellation leaves sounds already playing alone.

```json
[
  { "PlayCue": { "cue": "enemy_warning", "target": "TriggerSelf", "delay_ticks": 30, "cancel_group": "charge" } },
  { "CancelCueGroup": { "group": "charge" } }
]
```

For persistent sound, use **Sound emitters** in the scene inspector. Choose a loop and **Everywhere**, **Point** or **Entity**. An entity source follows its active actor. An optional Boolean flag gates playback. For example, with a loop called `fire` that has a spatial radius, this scene field places a fire at a fixed point while the flag is true.

```json
{
  "audio": {
    "emitters": [
      { "id": "forge", "cue": "fire", "position": [96, 80], "gain": 70, "while_flag": "lit" }
    ]
  }
}
```

### Connect weather and tune the mix

In **Weather & Daylight**, choose **Rain loop** and optionally **Heavy rain**. Set **Breeze** and **Gust** under Wind. The mix follows the simulated rain and air speed, including shelter from windbreaks. Under Thunder, enable **Rumble** and select a one-shot **Thunder cue**. In the generated Ashfall weather demo, press **E** to hear a strike without rain.

**Project → Audio → Sound cues** sets defaults for Effects, Combat, Environment and UI. In Bellwake press **Esc → Audio** to change the player mix. Other games can expose the same panel with the `open_audio_settings` menu action. Set Environment to zero to mute the weather while keeping the rain visible. Old Movement, Collision and Music sliders still control their original channels.

Use **Inspect play → Sound cues** to see recent decisions, including the tick, source, chosen recording, bus and reasons for skipped requests. If a rapid attack sounds crowded, increase the enemy hurt cue's cooldown before reducing the volume of every combat sound. Set the voice limit by source to let different creatures speak independently. A higher priority protects important warnings when the overall budget fills.

## Player actions

In **Project → Player controls**, the Classic layout uses Space for primary attacks. **1 / 2 / Space** gives separate keys to the primary attack, secondary rule and dodge. Pick distinct keys. WASD still moves, E interacts, and Space still confirms menus. Inspect play records the actions, so the same recording can use a different physical layout.

The [One Fare Short preview](../example_project/OneFareShort/) uses these settings in `project.toml`.

```toml
[runtime.controls]
primary = "digit1"
secondary = "digit2"
dodge = "space"
backstep = true
distance = 32
duration = 9
cooldown = 36
```

- A primary press starts an attack clip for the facing direction or the generic attack clip. In **Entity editor → Projectile Settings**, set the spawn offset from the upper left of the actor, then optionally set the launch distance along its facing. Omit the distance to keep the sprite width or height. For a 32 px actor and a 12 px shot, an offset of (10, 10) centres the shot before the forward displacement. Kit uses 7 px of displacement. The initial movement step also counts toward reach. To deal damage only with the projectile, set both current and base attack power to zero.
- An assigned secondary key reaches **On Key → AttackSecondary** once per press. The scene decides whether to spend a charge. An empty press can safely do nothing.
- By default a movable WASD player dodges in the held direction. Enable **Backstep away from facing** on a player with directional clips to retreat while keeping aim. Press Dodge at a standstill or while moving. For example, Kit faces left, steps back to the right and can cast left again on landing.
- One press travels up to the configured distance in pixels. Timing is in 60 Hz ticks. Cooldown starts at launch. The visible lift leaves the collider on the ground, so walls, actors and tile entries still matter. A dodge takes priority over attack presses during the move.
- Custom menu hints and HUD keycaps are authored assets. Update them when changing bindings.

## Stage a live opening

1. Place an arrival spawn in the first playable room. Create a separate scene containing the sets, lights and actors. Use fixed timing for predictable cue lengths. At 60 updates per second, 300 ticks gives a five-second shot.
2. Select the new scene in the hierarchy. Expand **Presentation** in the inspector and choose **Create presentation**. Choose the destination room and spawn. Set the total duration and how long the player must hold Enter. A one-tick hold accepts a tap that spans an update.
3. Set the upper left of each shot in **world pixels**. Use **Add cut** to append a shot, then edit its start tick and position. The first shot begins at zero. Cuts are instantaneous and the camera clamps to the edges of the map. Leave room around each set if the game supports larger viewports.
4. Use **OnStart** and **OnUpdate** rules for sound cues, lighting, actor activation, animation and scripted velocities. An integer flag initially at zero, incremented once per update, reads 299 during the update that reaches tick 300. Reset this flag before replaying the scene. The rule editor collects conditions before applying actions.
5. Put required story changes and dialogue in the destination. A player can skip past any remaining presentation rules. The presentation owns the only scene change. Avoid additional scene switches, dialogue or saves in its rules.
6. In **Inspect play**, start paused and step across a cut. Compare the presentation tick, camera position, hold progress and arrival between full playback and skip. Record and replay the route, then try **Play Scene** in the destination to test direct entry.

For a title screen, create a project menu with a **Close UI** button named New Game. In the scene inspector, set **Presentation → Entry menu** to that screen. The runtime keeps the first shot on screen and places the menu on the right. Back returns from nested screens and stays at the root. Closing the root starts the sequence. A Load Game action can instead restore a saved slot. Select **Play immediately** to remove the gate.

One Fare Short uses a separate one-tick scene for the title painting. Its `presentation.entry_menu` is `"title"` and its destination is `00_Opening`. Only the opening initializes a fresh voyage. Returning to the title after the ending lets the player choose again.

A 320 × 192 example with two stacked sets uses this scene field.

```json
{
  "presentation": {
    "duration_ticks": 600,
    "skip_hold_ticks": 30,
    "next_scene": "Harbour",
    "spawn_point_id": "pier",
    "shots": [
      {"at_tick": 0, "camera_origin": [0, 0]},
      {"at_tick": 300, "camera_origin": [0, 192]}
    ]
  }
}
```

During playback the player sprite and HUD are hidden. Use a staged actor to depict the player. Frame rules, scripted movement, effects and animation continue while combat, input movement, pickups and AI are suspended. For sounds heard across several sets use a global **PlayCue**. Spatial cues still measure from the player. The next scene clears active and scheduled cues.

Escape opens the pause menu and freezes playback. Releasing Enter cancels the hold. After the cut, release held keys before confirming a line, walking or using an action. Saving is disabled during playback. Re-entry restores the original set even when scene persistence is enabled. Project flags retain their values.
