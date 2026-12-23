# ToKi requirements

This is a **draft reconstruction of ToKi 0.2.5** from the implementation, tests, supplied projects and [architecture description](../SDD_SAD.md). Every statement awaits review. Here, “shall” describes an outcome to check against the reviewed version. It can describe behavior we may decide to change.

[Requirements baseline 0.1](baselines/0.1/README.md) preserves the seven documents, evidence and all 100 open proposals as of 23 December 2026. Use this working directory for edits and [decisions](approvals.md).

The working draft incorporates the [editor refactoring and workflow checks](verification.md#editor-refactoring-and-workflow-checks). The earlier incidents in [the review](review.md) describe the starting revision. [Open decisions](approvals.md) distinguish implementation evidence from owner approval.

Use disposable copies for editing and save tests. [Save and switch guidance](../game-authoring.md#8-save-work-and-switch-projects) covers Save, Discard and Cancel, independent tool saves, conflicts and recovery. Play, inspection, recording, replay and export can all write project changes.

## Read a trace

1. A **need** explains what a creator, player or maintainer can accomplish. For example, NEED-035 is returning to saved progress.
2. A **system requirement** describes what ToKi does across the relevant tools. SYS-128 covers the difference between resuming the current visit and entering the room again later.
3. A **detail requirement** assigns a checkable responsibility. RUN-025 covers retaining the room template during a slot operation when scene persistence is off. Its source is [the runtime slot handler](../../crates/toki-runtime/src/app_lifecycle.rs). Its check compares live and stored room contents before and after a revisit.

```sh
cargo test --locked -p toki-runtime slot_restores_a_visit_without_overriding_the_project_reentry_setting
```

Search by UID in the source files or the HTML site. StrictDoc's Parent relations point from detail to system and from system to need. The reverse links show which lower-level behaviors contribute to an outcome. One requirement can support several parents.

| Document | Responsibility |
|---|---|
| [NEED · User needs](01-needs.sdoc) | System boundary, actors and outcomes |
| [SYS · System requirements](02-system.sdoc) | Project creation through delivery, gameplay and shared constraints |
| [CORE · Simulation](03-core.sdoc) | State, animation, movement, AI, combat, events, expressions, rules, conversation and interface logic |
| [EDIT · Editor](04-editor.sdoc) | Projects, drafts, tools, gestures, undo, validation, preview, play and export |
| [RUN · Runtime](05-runtime.sdoc) | Launch, packs, player input, timing, audio, presentation, persistence, builds and release tooling |
| [RENDER · Presentation](06-render.sdoc) | Cameras, terrain, sprites, effects, text, drawing order and device behavior |
| [DATA · Formats](07-data.sdoc) | Files, defaults, compatibility, schemas, save slots and codec differences |

The detail documents group responsibilities. Several crates can contribute to one responsibility. For example, core computes sprite depth keys and the rendering backend consumes the resulting order. Preserve UIDs when moving statements between sections. Numbers within a document need not follow reading order.

## Look up a behavior

- [Architecture index](architecture.md) maps the SDD/SAD, including all eleven invariants, to the current implementation.
- [Project checks](examples.md) cover controls, the starter, both playable games, palette comparison and multi-scene loading.
- [Rule reference](rules.md) describes trigger participants, conditions, actions, value paths and evaluation order.
- [Startup settings](startup.md) cover the CLI, bundle, project and saved preferences.
- [File comparisons](formats.md) separate schema validity, decoding and the shape written on a round trip.
- [Implementation review](review.md) records observations, conditions and limits of focused checks.
- [Proposed changes](approvals.md) include recommendations and acceptance checks for a future decision. The proposals have no effect on current requirements or software.

## Build and check

From the repository root with Python 3.10 or later and `just`, run the offline check first. It uses only the Python standard library.

```sh
just check-requirements
python3 -B scripts/check_requirements.py --unlinked
```

The [checker](../../scripts/check_requirements.py) checks UID uniqueness, level and parent relationships, child allocation, review links, file paths and named declarations. It compares each frozen snapshot with its own checksums. Only the working documents are checked against the current code.

The checker searches Rust and shader source text. It cannot establish that the referenced path executes, that an assertion covers the whole statement or that all possible behaviors have been discovered. The optional listing shows Rust test declarations without a link. Treat these as review candidates. Some tests exercise helpers local to test code.

For HTML and the local editor, the Bash recipes use a separate virtual environment under `target/`. Installation needs package access. Repeat installation after cleaning the build directory.

```sh
just install-strictdoc
just requirements
just requirements-serve
```

Open `target/requirements/html/index.html` for the static documents, tables, traceability and deep traceability views. The [project configuration](../strictdoc_config.py) selects the seven StrictDoc documents. Read the Markdown guides and decision notes in the repository. The last command is optional. It runs the editor on [localhost](http://127.0.0.1:5111) and edits the same source files. Keep generated output out of source control.

With StrictDoc 0.33.0 already active, the equivalent export command is

```sh
strictdoc export --config docs/strictdoc_config.py --no-parallelization --output-dir target/requirements docs
```

To exercise the Rust suite separately, use `cargo test --locked --workspace --all-targets`. See [the review record](verification.md) for what ran and what remains manual.

## Maintain the working requirements

Keep each frozen directory and its checksums unchanged. Revised working documents carry draft version 0.2. Preserve each later baseline in a separate directory.

- Edit the seven `.sdoc` files directly. Each UID has a level prefix and a zero-padded number. Assign the next unused number in that document. Keep the existing section organization and Markdown markup.
- Use one observable obligation per entry. Identify the actor, triggering conditions and expected result. Distinguish initial load, live changes, save, restore and re-entry when they have different effects.
- Give the **Check** a setup, action and observable comparison. In **Source**, use repository-relative paths with an optional `#symbol`. **Related tests** names actual `path.rs#function` declarations. Use the comma-separated, backtick-quoted format in the existing entries. An omitted test list leaves the check available for inspection or manual execution.
- Keep new entries in Draft until the owner accepts the statement. A passing test does not imply approval. Keep the observed outcome and the proposed replacement separate until the behavior changes. Review other requirements sharing the same parent and update checks, examples and sources together.
- Add a decision under a fresh A-number in [approvals.md](approvals.md) when a change needs discussion. State the affected UIDs, current consequence, recommendation and how a change would be verified. Retain the decision history.

## Scope of the review

The reviewed software revision is `b6e4eda496e0a40a20df75c488e1819bbde456eb` on 23 December 2026. It includes Bellwake and the accompanying changes to object-sheet dimensions, value paths, slot restoration, asset schemas and tests. The local NewProject manifest and two scene files had ordering changes. I compared their parsed TOML and JSON with this commit and found identical values.

The review covers the five workspace members, their host interfaces, templates, authored content contracts, tests, shaders, build and distribution scripts. The example plots and art are inputs. Host services, third-party libraries and tasks listed solely as future plans do not define additional requirements. No performance target, platform certification or promise of compatibility beyond the observed paths is implied.
