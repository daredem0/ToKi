# Starfall Ferry

Skipper has one night to ferry the fallen stars home. Find a path through ten ponds, from the first wooden dock to the last crossing at dawn.

![Skipper crossing a pond of lily pads under the stars](preview.png)

## Play

From the repository root, run `just starfall`. With Cargo alone, run the following from the same directory.

```sh
cargo run -p toki-runtime -- --project "$PWD/example_project/StarfallFerry" --scene 00_Harbor --window-scale 4 --hide-stats
```

| Key | Action |
| --- | --- |
| E | Set sail on the title screen, retry the current pond during play, or replay at dawn |
| W A S D | Walk up, left, down, right |
| Esc | Pause, adjust audio, resume or quit |
| F3 | Toggle performance statistics |

The game opens at 960 × 704. Change `--window-scale` to an integer from 1 to 8 to fit your screen.

## Find a route

Walk over each star to light its matching slot at the top. When the sail goes up, step onto the ferry. Take your time. There's no clock or life limit.

- **Wood and stone** stay put. You can turn around and cross them again.
- **Green pads** sink when you step off. Walking back into the ripples restarts that pond. Look for a loop before taking a branch.
- **Whirlpools** carry you one way to the pink landing stone.
- **Roses** regrow every sunken pad once per flower. Save a rose for the return trip.

Reach dawn without a splash or manual retry to earn the fifth star.

## Explore in ToKi

Open this folder in the editor and start with `00_Harbor`. The ponds are independently playable scenes. Each has a 15 × 11 tilemap and a `dock` spawn anchor. The maps share the `lake` tileset and the `pond` atlas. The signs and star counter are part of the 240 × 176 playfield.

Scene rules collect stars on tile entry, sink pads on exit and raise the sail when every star has been collected. Scene persistence is off so retrying restores that pond. The `retries` flag lasts until the next voyage.

Run `cargo test -p toki-runtime --test starfall_ferry` to replay the solution routes and check the game rules. The playthrough test contains spoilers.
