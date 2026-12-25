---
name: toki-feature
description: Implement or extend reusable ToKi engine and editor features. Use for new rules, serialized fields, rendering, audio or runtime behavior that must work across projects.
---

# Implement a ToKi feature

Start at the repository root. Read `AGENTS.md`, check the diff and find the nearest working feature. If the task names a backlog ID, pull just that item and its linked example from `.local-notes/BACKLOG.md` when available. Treat a plan as a proposal until verified in source.

## Trace one visible outcome

1. Name the smallest change a creator or player could observe. Pick a real scene, an input and an expected result. Identify the behavior an existing project must retain.
2. Follow an analogous value from its authoring surface to its consumer. Search for `PlayCue` across `crates/` for an example of a rule that crosses several boundaries. Change only the boundaries the feature actually touches.
3. Add a focused test first where practical. Exercise the default or missing value as well as the new value. Keep game names, dialogue and puzzle solutions in project data and fixtures.

| If changing | Trace through |
| --- | --- |
| Rules | `toki-core/src/rules.rs` and `game/rules/` for collection, checks, queued actions and resolved commands. Check inspector traces and editor graph round trips. |
| Authored data | `toki-schemas/schemas/`, the Rust codec and defaults, editor validation and controls, runtime loading, then save and reopen. Check undo and an old fixture. |
| Presentation | Shared visual settings in `toki-core/src/lighting/visual.rs`, scene preparation in `toki-render/src/scene.rs` and passes in `gpu/frame.rs`. Compare preview and runtime at the same tick. |
| Sound | Shared definitions and events in `toki-core`, selection, mixing and output in `toki-audio`, then host playback and editor audition. Check silent fallback and existing raw channels. |

Paths in the table start under `crates/`. Test shared behavior below the application boundary, then verify the route that consumes it.

## Close the change

Update `CHANGELOG.md` under `[Unreleased]` with the feature and any compatibility impact. Run `just quick` during iteration, the relevant checks in `AGENTS.md` and `just llm` before handoff. Update authoring guidance and working requirements when their observable contract changes. Report the scenario, compatibility evidence and any untested host or UI path.
