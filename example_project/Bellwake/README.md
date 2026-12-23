# Bellwake

The sea stopped moving last night. Kip, a hare who delivers the harbor mail, has one job before the next tide. Find the two missing notes of a sky whale's song.

![Kip in Hushport between the grove and the mine](preview.png)

## Play

Run the game with Cargo from the repository root.

```sh
cargo run -p toki-runtime -- --project "$PWD/example_project/Bellwake" --scene 00_Overture --window-scale 3 --hide-stats
```

Use the runtime from this checkout. Bellwake uses scene entity references and center coordinates in rule expressions. The default window is 960 × 720. Change `--window-scale` to 2 for a smaller display.

| Key | Action |
| --- | --- |
| E | Start, talk when the prompt appears, use your special attack in battle, or continue from an ending |
| W A S D | Move and face a direction |
| Space | Tap to swing your blade in the direction you're facing |
| W / S or ↑ / ↓ | Choose a reply or menu option |
| Enter or Space | Read the next line, confirm an answer or choose a menu item |
| Esc | Back out of a conversation, pause, open the satchel, adjust audio or quit |
| F5 / F6 | Save to slot 1 / load slot 1 |

## Your first delivery

1. **Start in Hushport.** Talk to Iona by the north gate. The grove is west and the mine is east. Either route works. The grove is gentler.
2. **Clear a path.** Face one foe and tap Space. When enemies crowd around, press E. The five blue bars beside your weapon refill between uses. Hold E to use it again as soon as it's ready.
3. **Watch the floor.** Step out of the red warning before it bursts. Move diagonally to escape a cross. Once the road opens, walk past the arrow to challenge the guardian.
4. **Pick up what drops.** Walk over shells to collect them. A guardian's bright note takes you home. You can also retreat along the bridge where you entered. Monsters return on your next visit.
5. **Head north with both notes.** The sockets at the top right light up as you collect them. At the tower, listen to Vesper and choose which song she should sing.

![Kip casting a bell attack while exploring Mosswalk](combat.png)

## People and gear

| Who | Where | What they offer |
| --- | --- | --- |
| Iona | By the north gate | Directions, combat tips and a reminder of which note you still need |
| Flint | Red roof | A Sunblade for four shells, then a choice of charms for three more |
| Dill | Green roof | Free tea to refill six hearts. Two shells buy a bottled tonic if you're out |
| Pip | Southwest lawn | A missing letter, a better bell and a reason to visit the south pier |

The **Reed** deals four damage. The **Sunblade** deals seven. **Ward** gives you longer protection after a hit. **Ember** adds two damage to your special attack. Once you own a charm, Flint swaps it for free.

The bronze **Bell** hits nearby monsters for five. **Echo** hits for seven and recharges twice as fast. The optional **Starbow** shoots through every target along your row and column for nine. Ask Pip to switch between Echo and the Starbow.

**Tonics** open automatically at two hearts or fewer and restore three. If you fall, the mail boat takes you back with your earned gear, recovered notes and a fresh tonic. Loose shells and an undelivered letter are lost. Look for the letter in the grove again. Saving is manual. F5 replaces the previous save.

## Explore in ToKi

Open this directory as a project and start with `00_Overture`. The twelve scenes use 20 × 15 maps of 16-pixel tiles. The project includes its sprites, effects, seven original music loops and sound cues. All game-specific behavior lives in project data.

- [The status strip](ui/vitals.json) shares heart, charge and item art across all eight playable rooms. The [creator guide](../../docs/game-authoring.md) shows how to preview it, copy a loot drop and replay a purchase.
- [Kip](entities/kip.json) defines the four-direction movement, attack animation, equipment bag, health and base damage.
- [Flint's dialogue](dialogs/smith.json) checks what the player can afford. Follow the `forge` outcome to the `sunblade` rule in [Hushport](scenes/01_Hushport.json) to see how a purchase changes the inventory and combat.
- [Mosswalk](scenes/02_Mosswalk.json) shows how a death rule positions an inactive pickup at the fallen enemy. [Glassworks](scenes/05_Glassworks.json) shows how to mark a tile first and test for damage later, so a player can dodge.
- [The Sunken Post](scenes/11_SunkenPost.json) is a small sequence puzzle with sound and visual feedback. [The Belfry](scenes/07_Belfry.json) uses health thresholds for dives and dialogue outcomes to choose an ending.

Run `cargo test --locked -p toki-runtime --test bellwake` to replay the [gameplay tests](../../crates/toki-runtime/tests/bellwake.rs). The routes contain spoilers. See the [authoring notes](../../docs/game-authoring-feedback.md) for what worked well and what took extra effort in this game and Starfall Ferry.
