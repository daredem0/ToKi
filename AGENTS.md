# Working on ToKi

## Progress updates

Keep the user informed during longer tasks. Aim for a brief update about once a minute while actively working. Explain what you completed or learned, why it matters and what comes next. Flag blockers and changes of direction promptly. Skip repetitive updates when nothing has changed.

## Before editing

- Check `git status --short` and the relevant diff. Preserve unrelated work, including editor saves in `example_project/`. Use disposable project copies for save, export and playtest experiments. Record and Replay can save pending editor changes.
- Keep simulation and shared data in `toki-core`, JSON schemas in `toki-schemas`, GPU drawing in `toki-render`, cue planning, mixing and playback in `toki-audio`, application and input handling in `toki-runtime`, and authoring tools in `toki-editor`.
- Use `docs/SDD_SAD.md` for architecture and `docs/game-authoring.md` for current workflows. Verify behavior in the implementation and tests when the documents differ.

## ToKi workflows

Use the relevant workflow in `.agents/skills/` when it helps. Start with `toki-feature` for engine changes, `toki-game-authoring` for project content or `toki-debug` for a regression. Use `toki-playtest` for isolated runs, `toki-visual-review` for frame comparisons, `toki-requirements` for traceability and `toki-commit` for commit preparation.

If given a backlog ID, read its entry and linked evidence in `.local-notes/BACKLOG.md` when available. Local notes are Git-ignored. Check implemented behavior against the current checkout.

## Changes and review

- Reproduce a bug with a focused failing test when practical. Make the smallest fix that passes it. Keep public behavior stable during refactors.
- Prefer early returns, borrowed inputs and typed errors. When a Rust function exceeds 40 nonempty body lines or two levels of control-flow nesting, look for a meaningful helper. Group parameters that describe a single concept.
- For a data format change, check the schema, Rust reader and writer, editor validation and runtime loader. Exercise an existing file and a save/reload round trip. A schema pass alone cannot establish compatibility.
- For review requests, lead with concrete risks in severity order. Give the file and line, observable consequence, evidence and suggested fix. Distinguish reproduced failures from hypotheses.

## Changelog required for every project change

- Whenever you change ToKi, update `CHANGELOG.md` under `## [Unreleased]` in the same task. This includes engine and editor code, games and assets, fixes, refactors, tests, tooling and documentation. Read-only work and private notes alone need no release entry.
- Re-read the current section and its diff before editing. Add or refine a concise bullet in the matching subsection. Describe the observable effect for players, creators or contributors, including migration steps when relevant. Consolidate follow-up work into the existing bullet. Keep other contributors’ entries and released sections intact.
- Before handoff or commit, compare the entry with the final changes. Include it with the corresponding changes when committing. Mention the updated entry in the handoff. For review or message-only requests, flag missing coverage without editing files.

## Debug a missing sprite

1. Confirm the project, scene and entity ID. Check `[scenes]` in `project.toml` and the fallback `scenes/<name>.json`. Compare `crates/toki-core/src/project_assets.rs` with `crates/toki-editor/src/project/assets.rs` if play and preview disagree.
2. Compare the saved entity with the live instance and a working neighbor. In `crates/toki-core/src/game/render_queries.rs`, check visibility and activity. Inactive decorations can still draw.
3. Trace `sprite_render_requests` through animation, static object or projectile selection. An invalid animated frame can skip the sprite even when a static object is present.
4. Follow resolution in `crates/toki-core/src/sprite_render.rs`. Check the image, atlas tile or sheet object under `assets/sprites/`, then size, camera bounds, ground contact and layer order. Report the first failing step.

## Verification

Run commands from the repository root. Start with the narrowest relevant test, for example `cargo test --locked -p toki-core --test scene`. Use `just doctor` to diagnose missing tools, LFS assets, disk space or graphics support.

| Change | Focused checks |
| --- | --- |
| Rust iteration | `just quick` checks formatting and compilation |
| Simulation, rules or data model | `just check-core` runs Clippy and core tests |
| Editor UI, save or export | `just check-editor` runs Clippy and editor tests |
| Audio planning, mixing or playback | `cargo test --locked -p toki-audio` and audition the affected cue when possible |
| Runtime or input | `cargo test --locked -p toki-runtime` or select one integration test |
| Gameplay, content or formats | `just games` runs Starfall Ferry, Bellwake, One Fare Short and the schema fixtures |
| Rendering or shaders | `just visual` requires an adapter. Use `just compare-frames before.png after.png` for matched PNGs with ImageMagick 7 |
| Requirements or linked paths | `just check-requirements` |

- To run one game, use `cargo test --locked -p toki-runtime --test one_fare_short`, substituting `starfall_ferry` or `bellwake` as needed.
- For editor playtests, build both applications from the same revision with `cargo build --locked -p toki-runtime -p toki-editor`. Use Inspect play to follow rule execution and replay a failing route.
- Before handing off implementation work, run `just llm` for formatting, Clippy and workspace tests. `just important` also builds the workspace. See `.github/workflows/ci.yml` for the exact locked CI commands. Report what ran, any failures, and which live UI, audio or physical GPU checks remain unverified.

## Requirements and commits

- Follow `docs/requirements/README.md`. Preserve UIDs and check parent links. Edit working documents only and leave `docs/requirements/baselines/` unchanged. Record proposed changes and owner decisions in `docs/requirements/approvals.md`. Run `just check-requirements` after changing requirements or moving referenced code or tests.
- For commit messages, inspect `git diff --cached --stat`, `git diff --cached` and `git log -5 --oneline` afresh. For an unstaged change set, inspect the working diff and untracked files in scope. Follow the Committing section in `README.md` and separate unrelated changes. A request for a message or command leaves Git unchanged.
