# Making two games in ToKi

These notes describe the games at `b6e4eda`, before the tools in the [game authoring plan](game-authoring-plan.md). Follow the [creator guide](game-authoring.md) to try the changes in the editor.

I built [Starfall Ferry](../example_project/StarfallFerry/README.md), a route puzzle, and [Bellwake](../example_project/Bellwake/README.md), an action RPG. I wrote project files, generated original pixel art and audio, and played the results in the runtime. I also ran the simulation with keyboard inputs. These are observations about authoring games and testing them. I didn't build either game entirely through the editor, so I can't judge how long an editor-only workflow would take.

**Designing the next encounter was easy. Finding out why an encounter played differently from what I expected was hard.** I could change a reward, move an enemy or rewrite a conversation in the project data. When a sword missed, figuring out why meant reading Rust.

## How difficult was it, bugs aside?

- **Starfall Ferry felt approachable after the first pond.** I had to learn how ToKi handles a step, a tile change and a scene restart. After that, the hard part was designing interesting routes. I'd recommend a small puzzle like this as a first project.
- **Bellwake was straightforward to prototype and demanding to finish.** I could get a monster chasing the player, a working sword and a branching conversation quite quickly. The effort grew when I combined them. Even a small purchase needed a price check, an outcome, a change to the inventory, a visible result and a decision about what happens after defeat.

Both projects benefited from generating repeated data. That matters when judging ease of use. I wrote the status display once, then generated it in each room. **The same 74 rules appear in all eight playable rooms in Bellwake.** That's 592 of the 1,022 rules in those rooms. A creator editing individual scenes would have to keep those copies in sync. The current [UI widgets](../crates/toki-core/src/ui_layout.rs) include progress bars and text. I wanted pixel-art hearts and equipment that matched my sprites, so I built them as scene entities.

## Starfall Ferry

Once I had one pond working, making nine more felt much like designing puzzles on paper. I could keep the same movement, pieces and rules and spend my time deciding which path would tempt a player into a dead end.

| What I wanted to do | What felt good | Where I got stuck |
| --- | --- | --- |
| Make a pad sink after crossing | Tile exit was exactly the event I wanted. Deactivating the pad exposed the water underneath. | A vanished pad still needs a rule on the tile to make the next crossing fail. I had to keep the picture, entity ID and two tile coordinates together. |
| Teach a new mechanic | A rose could reactivate the same pads. A whirlpool could send the fox directly to a landing. No new movement code was necessary. | Moving a whirlpool meant checking its exit, collision, and landing separately. The player can still be holding a direction after the teleport. |
| Make retries instant | Reloading a scene with persistence off restored the board. A separate flag counted retries across the voyage. | Finding the right scope for state took experimentation. A collected star, the matching lit slot and the ending reward each have a different lifetime. |
| Polish and verify a board | I could start any pond directly and test a solution with the actual collision map. This made it safe to rearrange tricky routes. | A static picture couldn't tell me when the engine considered a tile entered. The fox's center crosses the boundary halfway through a 16-pixel step. |

**An example I would keep in a tutorial** is [Two Bells](../example_project/StarfallFerry/scenes/03_TwoBells.json). Pick a star, follow its ID to the collection rule, then see how the boat checks which stars are inactive. It's a small, complete example of a puzzle made from state changes. The [route tests](../crates/toki-runtime/tests/starfall_ferry.rs) show how to play through actual maps, including the half-step around a whirlpool.

## Bellwake

The RPG was harder even setting bugs aside. In the puzzle I usually had one question, such as whether a pad was still there. In the RPG I needed to know who had been hit, what they carried, how far away they were, and which state should survive a trip back to town.

### What worked well

- **Conversations felt like writing.** In [Flint's dialogue](../example_project/Bellwake/dialogs/smith.json), a branch checks the purse before offering a sword. The conversation returns an outcome. The [harbor scene](../example_project/Bellwake/scenes/01_Hushport.json) spends the shells and gives the weapon. I can change the smith's lines without touching the transaction.
- **The existing combat pieces were useful.** A directional attack animation, a health stat and an attack stat gave the courier a working sword. Townsfolk can have an interaction component and no health, so talking to someone doesn't make them a combat target.
- **It was easy to give the world a memory.** Flags remember which notes I returned. Inventory stores what I can spend. Re-entering a hunting ground brings back the monsters while the people in town remember my deliveries.
- **Small changes to assets went a long way.** The same burst can read as a warning or a hit through timing, color and sound. I could tune a warning in the scene and replay just that room.
- **I could reuse a puzzle idea in a different genre.** At the [Sunken Post](../example_project/Bellwake/scenes/11_SunkenPost.json), stepping on a stamp advances a sequence, plays a note and lights a marker. A mistake clears the sequence. The reward goes straight into the same inventory that handles shells and tonics.

### What took work

| What I saw as a creator | What I learned | What would have helped |
| --- | --- | --- |
| A monster could chase me all the way to my feet without hurting me. | The chase logic checks a proposed move and can stop before it produces a blocked-movement event. A collision event isn't a reliable measure of proximity. | An attack range preview with a highlighted target and a countdown to the next hit. |
| A sword swung across a monster but missed. | The player definition's grounding footprint takes precedence over its collision offset and size. My small foot strip also became my melee hitbox. Matching the two rectangles fixed the reach. | Draw the effective collision box and all four attack areas together. Say which property supplies them. |
| A monster died and I wanted its loot to land there. | An authored pickup can be moved and activated at death. The missing piece was reading the victim's position before it disappears. | A reusable “drop item here” action with the item and quantity as parameters. |
| A chat prompt looked reasonable in the file but the text was tiny during play. | At the default 960 × 720 window, the dialogue and menu used different font settings from the pixel art. I adjusted the speaker, body and choice sizes separately. | A preview at the intended window size showing the longest line and the most choices. |
| I could stand between two villagers and reach both with E. | The engine checks interaction against the sprite rectangles plus reach. My prompt used a circle. I made the conversation check the very same radius as the prompt. | Let a prompt and a conversation share the result of a nearest-character check. |
| The same status display appeared in multiple rooms. | Heart halves, a charge meter and equipment indicators all need state changes. Maintaining that many copies by hand would be error-prone. | A shared HUD with atlas icons bound to a value, including a way to preview zero, half and full. |
| I entered a boss room with the bell still recharging. It never rang again. | On the first frame, `OnStart` queued a reset to zero and `OnUpdate` saw the old positive cooldown and queued a decrement. The result was −1. I use an initially inactive firefly as a marker for a fresh encounter. | Show the values conditions read and the order in which buffered actions will change them. |
| I loaded a save with one defeated sprout. The sprout stayed gone, but the gate expected three kills again. | Loading also runs `OnStart`. The firefly is active in a saved encounter, so now I can skip initialization and keep the kill count. | A way to distinguish a new visit from resuming a save, plus a preview of which state survives each operation. |

### What I noticed while playing

The best teaching moment in the puzzle is the first pad disappearing behind the fox. I understood the cost of the move immediately. A teleport was harder to read because holding a key could take me beyond the landing. I'd want a way to single-step the transition with the destination highlighted.

In the RPG, a red warning on the floor gave me a chance to react. I could tell why I was hurt if I stayed put. When several monsters were close together, I couldn't always tell which hit counted. I gave hits, healing and special attacks different effects and made simultaneous attacks resolve to the strongest hit. I also made Vesper dive across the arena twice after a test run showed I could win the entire fight by standing still with the upgraded sword and bell.

The [Bellwake playthrough tests](../crates/toki-runtime/tests/bellwake.rs) use the actual movement keys, collision maps and conversation choices. The most useful checks compare two things a player can try, such as standing in the Glass Eye's cross versus moving out of both beams, or choosing Ward versus Ember at the smith.

## Changes that these projects prompted

I would separate a capability that was missing from an implementation defect when planning the next iteration.

- **New capability for Bellwake.** [Value paths](../crates/toki-core/src/value_path.rs) now support a scene entity by numeric ID and expose sprite centers in world pixels. A scene can check `abs(player.center_y - entity.42.center_y)` for a horizontal beam. A death rule can use `self.center_x / 16` and `self.center_y / 16` for a drop on a 16-pixel map. Check that the entity exists before reading it after a possible despawn.
- **Rendering fixes.** The first game exposed the problem with [partly filled tile atlases](../crates/toki-core/src/assets/atlas.rs). The RPG hit the same problem in [multi-tile object sheets](../crates/toki-core/src/assets/object_sheet.rs). The last row of my effects sheet had two narrow columns. The widest row was above them. Deriving both dimensions from the last row compressed a circular spell into a strip. Measuring the widest and tallest extents independently fixed it.
- **Saving and revisiting.** I could reproduce a separate issue by saving after killing one enemy, walking home, then returning. The saved version of the room had replaced the starting layout, even with scene persistence off. The [runtime slot handling](../crates/toki-runtime/src/app_lifecycle.rs) now keeps the starting layout for the next visit when that setting is off. Loading still resumes the fight I saved.
- **Project validation.** My conversations ran, but the [scene schema](../crates/toki-schemas/schemas/scene.json) rejected the interact key, starting a conversation and handling its outcome. It also rejected typed flags and a null collision box. I made these fields explicit in Bellwake and updated the schema to accept them. Checking Starfall Ferry uncovered 14 files that the validator rejected because the game relies on runtime defaults for collision boxes and [tile properties](../crates/toki-schemas/schemas/atlas.json). The schemas now accept those defaults. A [regression test](../crates/toki-schemas/tests/example_projects.rs) checks the scenes, entities, maps, tilesets and sprite sheets of both games.
- **Playtesting convenience.** The first game prompted launch options for initial window scale and hiding the performance display. Both examples now open at a predictable integer scale with an unobstructed view.

## What I'd want next, in order

1. **Show me why a rule fired or failed.** Let me pause on a frame, click a character and see the trigger, participants, condition results and resulting changes. In both games this would have saved more time than another rule action.
2. **Let me reuse a working interaction.** I want to place a sinking pad or a monster with its loot in another scene without rebuilding its references. An instance should let me change a destination, reward or damage while keeping the behavior.
3. **Make a short playthrough repeatable.** Record movement, button presses and dialogue choices, then replay them from a known scene. My automated routes are useful now, but writing Rust tests is a high bar for someone making a game entirely in the editor.
