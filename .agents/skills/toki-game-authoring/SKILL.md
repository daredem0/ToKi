---
name: toki-game-authoring
description: Build or edit a ToKi game using project data, scenes, rule graphs, assets, dialogue and HUDs. Use for content work in One Fare Short, Bellwake, Starfall Ferry or another editable project.
---

# Author a game in ToKi

Read `docs/game-authoring.md` and the chosen project's README. Confirm the intended project and review its pending edits. Use disposable copies for editor experiments. Keep the deliverable editable in ToKi.

## Build one playable interaction

1. Write down the starting state, player action, cue, consequence and return path. Use existing data and rules. If a necessary capability is missing, isolate the engine request from the content edits.
2. Resolve `[scenes]` in `project.toml`, the declared room name and actual JSON under `scenes/`. Check the spawn, walkable area, collision, return gate and target landing with **Reach** and F4. Verify atlas names, sheet objects, tile dimensions and frame references.
3. Trace an existing interaction. Try `03_TwoBells` in Starfall Ferry for pickup gates, `02_Mosswalk` in Bellwake for loot or `01_Quay` in One Fare Short for nearby prompts. Allocate local entity and rule IDs and resolve references after copying. Check flag producers, consumers and reset behavior across rooms.
4. Within a trigger, higher priorities run first and ties use rule ID. Checks in the same batch can see the old state. Test the next tick, a held button, a second press and an attempted repeat after leaving the room.
5. Keep authored graphs, linked definitions in `.toki/behaviours-v1.json` when present, and concrete scene rules in sync. Prefer editor operations for linked changes. Review pending drafts and overrides before saving. Check undo before saving and verify the resulting links after reopening.

## Preserve authored assets

For One Fare Short, `scripts/one-fare-short/art.mjs` rewrites multiple sheets and maps relative to the script. Reconcile hand edits before regeneration. Use an isolated copy containing both the scripts and the example project and review the generated diff. Check `node scripts/one-fare-short/check.mjs` and `node --test scripts/one-fare-short/*.test.mjs` from that root.

Update `[Unreleased]` in `CHANGELOG.md` with the player-facing or authoring change. Run `just games` and exercise the edited route in a copy. Verify a fresh start, failure or retry, saved progress and backtracking where relevant. Report the changed rooms, route inputs, outcomes, and any art or sound still needing review.
