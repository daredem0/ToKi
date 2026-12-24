# One Fare Short

Three fares have been paid. Only two passengers are waiting.

Cross **Widow’s Quay**, explore **the Wash House**, find the second passenger in **the Sunken Nave** and follow the spring through **the Drowned Grove**. The preview ends at the stair beyond the roots. Press **E** on the result card for a fresh voyage.

## Play

Run from the ToKi repository root with Git LFS assets available.

```sh
XDG_DATA_HOME="$PWD/target/quay-playtest" cargo run --locked -p toki-runtime -- \
  --project "$PWD/example_project/OneFareShort" --scene 00_Opening --window-scale 4 --hide-stats
```

The 24-second opening plays in the engine. Hold **Enter** for half a second to skip, or press **Esc** to pause. The conversation at the ferry waits for five fresh confirmations. For a direct start at the rail use `--scene 01_Quay`.

To start in a later room, use `--scene 02_WashHouse`, `--scene 03_Nave` or `--scene 03b_Grove`. Each starts with five hearts and an empty pulse. The Nave starts with one fare aboard and the Grove with two. The full route carries health, memories and any unused charge between rooms.

| Key | Action |
| --- | --- |
| WASD | Walk and face |
| 1 | Cast an ivory crescent straight ahead |
| 2 | Release a pulse when the 2 key lights up |
| Space | Spring back from the direction Kit faces, even while standing still. Walls block the move. |
| E | Ring the bell showing E, read a carving, inspect an object, speak or retry |
| Enter or Space | Advance a conversation |
| Esc | Pause, check controls or adjust audio and graphics |

The bar along the bottom shows the oar, pulse and backstep. A grey ring means the pulse is empty. A mint ring means charged. When the **2** key itself lights up, an enemy is in range. For a counterattack, face the Drowned with room behind you, tap **1**, then **Space**, then **1** on landing. Kit keeps aiming through the backstep. There are no invulnerable frames.

Look for **E** over a bell. Walk close and tap once to ring it. Walking or backstepping past a bell leaves it silent. To repeat a note, release E and wait for the bell to settle. Try the puzzle with the sound off.

The lanterns count passengers aboard the ferry. **Memories** appear beside the skills when you find a piece of Kit’s past. These are optional story discoveries. They can change what someone says, and you keep them on retry. They grant no combat bonus. You can see the ones you found on the result card until you start a fresh voyage.

<details>
<summary>Route and spoilers</summary>

Walk north from the rail, between the fishmonger and the flower stall. At the water’s edge, press **E** by the bell. The hood wakes when the third row rises. Fight or slip around it and climb the stair. On a retry the road stays open and the pulse keeps its charge.

For the longer route, turn west just above the ferry. Follow the boards down to the tide post and the cottage. Check the stove, then leave by the boot mat. The path north leads to the memorial. On the way east, stop by the swinging fish. Cross the market and follow the planks to the moon above the boathouse. Check the ledger under the lantern. Both doors return to their own thresholds. These discoveries are optional.

From the Wash House entrance the bell sign to the east takes Kit back to the north landing of the Quay. To find the first passenger, follow the south bank west. When the veil rises, leave the large circle before the inner ring closes. Space moves Kit back two tiles if there is room.

At the west end of the water, turn north toward the little brass bell. Ring the west bell with **E** to raise the crossing. An optional dry lane continues north and then east to a basket. Press **E** by the yellow cuff and finish reading. Double back to the bell. The two guards give chase from different posts on the bridge. Try drawing them apart or using the recess on the north edge to slip past.

On the east island, press **E** by the folded sheets or go straight to the drain stairs. The first fare boards after the last line. Take the stairs to the Nave. A death in the Wash House returns Kit there on retry with full hearts, the current charge, any remembered cuff and any raised crossing intact.

In the Nave, step sideways when the Rusher tightens the ropes. From beside its landing spot, face it and cast twice while it rests. You can also slip past. Read either carving with **E**. Ring the centre fish, right reed and left moon in order. The carved sockets light as you go. A wrong note resets the phrase and calls the Rusher back, even if you defeated it. Step sideways out of the marked lane, interrupt it with a charged pulse or hit it twice. You can finish the phrase after dodging. The correct phrase sends it away.

Follow the raised aisle. Spend the pulse near the guard or slip along the edge and around the pews. Talk to the boy under the rose window. Look for his boat on the way to the eastern stair. Going straight to the stair starts the conversation if you missed him. Once the second fare boards, take the stairs into daylight.

Read the stone by the waterfall with **E**. Walk along the lower edge of the path to get past the tree. Watch the foam and copper petals. The stream doubles back on itself beyond the roots. Ring reed, moon, reed and fish, using a fresh tap of **E** each time. The sockets above the bells remember the phrase. A wrong note sounds a wooden knock and clears the sockets. You can walk back to the waterfall at any time. Cross the roots and step onto the stair to finish the preview.

</details>

## Explore the project

Open a disposable copy in the editor. Choose **00_Opening** as the startup scene for export. **01_Quay** leads to **02_WashHouse**, **03_Nave** and **03b_Grove**. **02_Landing** and **03_Adrift** are the success and retry cards for this preview.

- Select **00_Opening** and open **Presentation** in the scene inspector. Each camera cut moves to another set on the Lowbank map. Frame rules cue the actors, lights and sounds. The landing uses a crop from the same artwork as the playable Quay. If you move the start, update the crop in `opening.mjs` and the actors in the fifth shot together.
- Look for **Quay · Ring bell and raise road** in the scene rules. A fresh press of **E** with the bell in focus starts a single counter. The prompt and action use the same nearest-object test within 55 pixels. The three rows break water at 6, 14 and 23 ticks. The crossing opens at 30. The Drowned begins moving at 48.
- The **quay_peal** light timeline follows the raised path. The sprite sequence also works with lighting suppressed.
- In **02_WashHouse**, **Veil · Take aim** snapshots the floor tile. **Veil · Strike once** checks the original circle 45 ticks later. **Bell · Strike** starts the five spans. **Crossing · Chase from post** releases each guard.
- In **03_Nave**, follow **Rusher · Mark the aisle**, **Charge** and **Fall**. The warning lasts 36 ticks and the rush covers 80 pixels. **Socket 1** through **Socket 3** advance the phrase. Each bell has its own sound, ripple and reset rule. **Echo · Call back the Rusher** reuses the same enemy and always warns before the charge. **Aisle · Lift the bell** clears the centre of the path.
- Edit `dialogs/laundress.json` and `dialogs/sailcloth.json` to compare the two conversations. Both end with the same `aboard` outcome. The sleeve changes the exchange and has no effect on access to the stairs.
- **Project → Player controls** includes **Backstep away from facing** and sets distance, duration and cooldown. Try changing 32 px to 16 px. Save and reopen the project. Reset it before comparing routes.
- In **03b_Grove**, the **Canopy** rules fade the shower in and out on the first walk under the fig. The **Spillway** rules fill the four sockets. The **Roots** rules lift the crossing in four sections.
- **Scene Viewport → Weather & Daylight** controls the mist, clouds, wind and loose leaves. Ferns and vines use fixed attachment points and staggered animation clips. Their sway runs independently of the weather. **Lighting** controls the sconces, moonlight and the bell. In play, **Esc → Graphics** lets you compare atmosphere and lighting settings.
- The river uses non-solid reflection sprites with staggered animation. Keep displacement off the ferry and the bridge. The skill bar uses the `skills` atlas and the `vitals` HUD. Its keycaps are drawn for this project's bindings.
- **Kit → Projectile Settings** sets the crescent origin and travel. The projectile does the damage. At seven pixels of forward displacement it can touch a nearby enemy.
- Edit `dialogs/mother.json` or open Mother’s conversation in the dialogue editor to change the exchange by the rail.
- In **03b_Grove**, the moving water uses the exposed river pixels under each sprite. After moving a current or reflection, rebuild the artwork to update its edges. Each sprite in `petals.json` needs a unique set of eight frames named `east_<id>_<phase>`, `west_<id>_<phase>` or `eddy_<id>_<phase>` with phases 0–7.

## Assets and checks

Original pixel art and source masks live under [scripts/one-fare-short](../../scripts/one-fare-short/). The example contains ready-to-use transparent sprite sheets and metadata. Running the art source **replaces** the sheets, tilesets and maps. Preserve editor changes first.

```sh
node scripts/one-fare-short/art.mjs
node scripts/one-fare-short/check.mjs
node scripts/one-fare-short/readability.mjs
node scripts/one-fare-short/prologue.test.mjs
node scripts/one-fare-short/harbour.test.mjs
node scripts/one-fare-short/wash-house.test.mjs
node scripts/one-fare-short/nave.test.mjs
node scripts/one-fare-short/grove.test.mjs
cargo test --locked -p toki-runtime --test one_fare_short
cargo test --locked -p toki-schemas --test example_projects
```

The opening uses seven scene cues. The Sound plugin supplied the submerged water, snapping linen, mooring and two copper contacts. Existing wind and a distant moon bell complete the sequence. The Quay bed starts when the camera hands control to the playable scene.

The music bed, bell, stone splashes and foley were created for this demo with the Sound plugin. The Ogg bed uses a loop crossfade. The bell sample combines a bronze strike and three delayed splashes so the water can break without interrupting the decay. The preview uses the existing scene music and sound actions. The Wash House uses an original loop of dripping water and moving air, with a separate veil warning and glass boarding cue. Those effects were generated with the Sound plugin and trimmed, faded and levelled for play. The Sunken Nave uses a separate Sound recording of water in a stone chamber and three isolated bell strikes. The unpitched ambience leaves room for the puzzle.

The Grove uses two new Sound plugin recordings. The canopy loop covers the whole room. The waterfall fades with distance from the spring. Both loops were trimmed, crossfaded and levelled for this scene. The wind, gust and rain loops come from the ToKi weather demo. Each has a separate environment cue in `assets/audio/cues`.
