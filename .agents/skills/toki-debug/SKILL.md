---
name: toki-debug
description: Diagnose a ToKi regression, missing sprite, failed rule, divergent replay, broken save or editor and runtime disagreement. Use when expected behavior already exists and the first failure is unknown.
---

# Find the first failing step

Record the revision, project copy, scene, entity or rule ID, starting slot, input and expected outcome. Read the relevant diff first. Keep a failing copy or route intact. Reduce the case to one changed input or asset at a time.

## Separate authored state from running state

- Check `project.toml` scene mappings and the fallback file. Compare the saved bytes, decoded template and live instance. A restored visit may legitimately differ from a fresh room. Compare editor and runtime loaders in `crates/toki-editor/src/project/assets.rs` and `crates/toki-core/src/project_assets.rs`.
- For a missing sprite, use the checklist in `AGENTS.md`. Compare with a working neighbor. Check collision independently. For a disappearing one-shot, trace both playback paths in `crates/toki-core/src/animation.rs` through completion and a second trigger of the same state.
- For a failed interaction, pause **Inspect play** promptly. The history covers 32 simulation ticks. Leave **Fired only** off, filter by exact rule ID and check **Last blocked** or **Last fired** for this scene and revision. Distinguish an unmatched trigger, disabled rule, spent one-shot, first failed condition and skipped checks.
- Compare the state read during evaluation with the numbered queued actions and eventual resolved commands in `crates/toki-core/src/game/rules/`. A later rule in the same batch can see the earlier state. Check the next tick before blaming a missing effect.

## Turn the finding into a regression test

These tests demonstrate how to trace a teleport and a purchase. Start with the one closest to the failure.

```sh
cargo test --locked -p toki-runtime --test starfall_ferry replay_finds_the_exact_whirlpool_tick_and_the_teleport_that_changed_it
cargo test --locked -p toki-runtime --test bellwake replay_of_flints_offer_links_the_debit_to_the_forge_outcome
```

For replay failures, preserve the reference and trace back from the first divergent frame. Assert the earliest bad transition as well as the visible consequence. If asked to fix it, rerun the reproduction and a nearby unaffected case. For a fix or a new regression test, update `[Unreleased]` in `CHANGELOG.md` with the symptom and what now works or is covered. Report the failing file or rule, evidence, and which explanations remain unverified.
