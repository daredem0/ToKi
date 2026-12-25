# Play and inspect a ToKi game

Build from the workspace root with `cargo build --locked -p toki-cli`. The examples below use a fresh output directory so repeating them preserves earlier evidence.

```bash
toki="$PWD/target/debug/toki"
out=$(mktemp -d)
"$toki" validate --project Bellwake --json
"$toki" inspect --project Bellwake --scene 01_Hushport --entity 46
"$toki" inspect --project StarfallFerry --scene 03_TwoBells --rule raise_sail
```

Pass a directory containing `project.toml` or use an example directory name from the workspace root. Without `--project`, the CLI searches the working directory and its parents. Use an explicit path when a local project and example have the same name. The commands read saved content. The [live connection](#inspect-unsaved-edits) can read the working scene.

- `validate` uses the editor's asset scan and validator. Findings have a file path and, when available, a JSON pointer. Component warnings are advisory. Both hosts check tilesets, palettes, object sheets, dialogue files and layout event references alongside existing scene, map, entity, audio and HUD checks. It cannot establish that a scene is playable or a puzzle is solvable.
- `inspect` lists scene IDs, maps, anchors and input buttons. Add `--scene` for entity IDs, rules and authored lighting. Select one entity for its stored components and referring rules, or one rule for its trigger, conditions, actions and links.
- `play`, `replay` and route inspection use the runtime's fixed-step Inspect Play session with isolated player storage and silent audio. They need no window, display server or audio output. Only capture and rendered benchmarks require a compatible graphics adapter.

## Record the first star

```bash
route="$out/crossing.tokiroute"
"$toki" play --project StarfallFerry --scene 03_TwoBells --seed 7 \
  --inputs docs/cli/first-star.json --record "$route" --json > "$out/play.json"
"$toki" replay "$route" --project StarfallFerry --headless
"$toki" inspect --project StarfallFerry --route "$route" --checkpoint 1 \
  --rule raise_sail --history 4 --json > "$out/gate.json"
"$toki" render --project StarfallFerry --route "$route" --checkpoint 1 \
  --output "$out/dock.png"
```

The [input script](cli/first-star.json) reaches frame 162. In the last history record the first condition of `raise_sail` passed, the second failed and the third was skipped. The tick's independent activity list still shows star 14 active. A skipped condition supplies no observed read. The `authored` block describes the saved scene. The snapshot, history and optional runtime entity describe the observed visit. Entity IDs are local to the scene and visit.

Open the resulting file with **Open route…** in Inspect Play or run an editor recording with `toki replay`. The format is unchanged. Replay verifies each frame through the requested boundary. A prefix has outcome `running`. A full successful replay has outcome `matched`. A mismatch reports the first differing frame, expected and actual state when available, and the last traced writer when known. Action indices start at zero. By default a changed project revision allows comparison against the same reference. Use `--require-revision` on replay for a strict match before stepping. The fingerprint now includes the palettes directory, so an older recording can report a revision change even if the gameplay still matches.

### Write the next inputs

The [v1 script schema](../crates/toki-schemas/schemas/cli_inputs.json) describes the document shape. The compiler also checks sequencing, button names and total length.

| Step | Effect |
| --- | --- |
| `{"wait":5}` | Advance five input frames. |
| `{"hold":"up","frames":16}` | Press before the first frame and release before any presses on the next step. Finish with a wait or events step to consume the release. |
| `{"events":[{"key":"Confirm","pressed":true},{"key":"Confirm","pressed":false}]}` | Dispatch up to 64 ordered button events in one frame. Use the exact button names from project inspection. Indexed inputs such as `{"Choice":0}` use the recorded dialogue cursor. |
| `{"checkpoint":true}` | Mark the last completed frame without advancing time. |

Use `--anchor` or `--initial start.json` for the Inspect Play starting conditions. For example, `{"inventory":{"Shell":4},"seed":7}` starts with four shells. The command's scene and explicit seed or anchor take precedence. There are no mid-run state writes in an input script.

```bash
printf '%s\n' '{"version":1,"steps":[{"wait":10}]}' > "$out/next.json"
"$toki" play --project StarfallFerry --continue-from "$route" \
  --inputs "$out/next.json" --record "$out/longer.tokiroute"
```

Continuation first verifies the entire prefix and retains its inputs and checkpoints. Existing output files are never replaced. Routes and scripts are limited to 18,000 frames. A route frame can advance while a dialogue or menu pauses world updates. Frame zero describes the initialized world. Checkpoints start at one. Use `--frame` or `--checkpoint` with a route, or `--tick` for completed simulation updates on a scene capture. A scene run that needs player input reports the blocking view and available choices.

### Capture the Quay after the conversation

A direct run of One Fare Short's Quay pauses for Mother at world tick 1. The [Quay script](cli/quay.json) confirms five lines, then waits for world tick 480. That boundary is input frame 484. It records a checkpoint while the first line is visible.

```bash
"$toki" play --project OneFareShort --scene 01_Quay --inputs docs/cli/quay.json \
  --record "$out/quay.tokiroute"
"$toki" render --project OneFareShort --route "$out/quay.tokiroute" \
  --checkpoint 1 --output "$out/mother.png"
"$toki" render --project OneFareShort --route "$out/quay.tokiroute" \
  --frame 484 --output "$out/quay.png"
```

## Compare matched frames

Generate the [Hushport weather loop](../README.md#lighting-and-atmosphere-demos) on a copy. Keep the route and reports with the images.

```bash
python3 -B scripts/lighting_demo.py --weather-loop "$out/weather"
game="$out/weather/Bellwake"
printf '%s\n' '{"version":1,"steps":[{"wait":3600}]}' > "$out/wait.json"
"$toki" play --project "$game" --scene 01_Hushport --inputs "$out/wait.json" \
  --record "$out/weather.tokiroute" --json > "$out/before.json"
for time in lunchtime night
do
  "$toki" render --project "$game" --route "$out/weather.tokiroute" \
    --frame 3120 --daylight "$time" --output "$out/$time.png" --json > "$out/$time.json"
done
"$toki" replay "$out/weather.tokiroute" --project "$game" --json > "$out/after.json"
```

The override changes the final frame's ambient daylight only. The forecast caption, light groups, clock, rules and weather retain their recorded values. Omit the override to see authored daylight. The PNG includes runtime text, UI and post-processing. Compare `result.state`, scene visit, camera and size before interpreting changed pixels. Use `just compare-frames` with two PNG paths to check for differences. Different pixels produce a nonzero exit. To compare a project edit, repeat the captures under new filenames and verify the full original route again.

## Measure a workload

```bash
cargo build --locked --release -p toki-cli
target/release/toki benchmark --project OneFareShort --scene 03_Nave \
  --ticks 3600 --warmup 120 --json > "$out/nave.json"
target/release/toki benchmark --project StarfallFerry --route "$route" \
  --mode rendered --warmup 20 --json > "$out/rendered.json"
```

A scene run idles for the requested world updates. A route run verifies the whole recording first and measures its exact input frames, including pauses. Warmup uses a separate session. The measured session starts fresh with rule tracing disabled. The report separates initial load, update, render preparation and submission with a device wait. It includes sample count, median, p95, p99, worst time and elapsed time in milliseconds. Per-frame samples exclude recording comparisons and PNG encoding. Total loop time includes observation overhead. Rendered mode waits each frame and gives wall-clock costs without a presentation limit. It does not report GPU timestamps.

For a performance comparison, alternate at least five runs of each build with identical route digest, settings, adapter and resolution. Compare median p95 and the range across runs. Treat overlapping noise or an adapter change as inconclusive. Use `--max-p95-ms` for an explicit budget on a controlled machine.

The [comparison example](cli/compare_timings.py) reads successful JSON reports. It checks the recorded workload, final snapshot, build profile, adapter and settings, then compares per-run p95 ranges. Run both builds on the same host and inspect the JSON conclusion. A change in the final snapshot, a different workload, fewer than five runs per group or overlapping ranges produces `inconclusive`.

```bash
python3 -B docs/cli/compare_timings.py --before "$out"/before-*.json --after "$out"/after-*.json
```

## Automation

Add `--json` for one [versioned result](../crates/toki-schemas/schemas/cli_result.json) on stdout. Inspect the process exit code and diagnostics. A run can return useful observations alongside an error. The project revision covers authored content. The rule revision covers active rules. Trace history defaults to four ticks for route inspection, with a maximum of 120. Setting `--history 0` disables the observer. For longer runs use `inspect --route … --trace-output log.jsonl` with tracing enabled. Each line contains the input frame, world tick, scene visit and trace. A paused frame has a null trace.

| Exit | Meaning |
| --- | --- |
| 0 | Success |
| 1 | Validation findings or exceeded p95 budget |
| 2 | Invalid input, selector, project or route |
| 3 | First replay divergence |
| 4 | Blocked session, unavailable rendering, timeout or revision conflict |
| 5 | I/O or internal failure, including an output filename already in use |

## Inspect unsaved edits

Build `toki-editor` and `toki-cli` from the same checkout. In a trusted local session choose a new directory, then run the editor.

```bash
session=$(mktemp -d)/editor
printf '%s\n' "$session"
TOKI_INSPECT_DIR="$session" target/debug/toki-editor
```

Configure one MCP stdio client to launch `target/debug/toki mcp --editor <printed-path>`. Use absolute paths when starting from another directory. The editor creates the private directory only when enabled. It can contain unsaved content in the last response, so keep it private and discard it after closing the editor.

- `editor_selection` returns the active scene, selected IDs and a working revision.
- `editor_inspect` accepts an optional `entity` or `rule` and reads the current scene in memory.
- `editor_trace` returns up to eight recent ticks from the last Inspect Play report, optionally filtered by `rule`. Check `matches_active_rules` before connecting a trace to current edits.

Pass a previous working revision as `revision` to reject a stale scene or selection. The bridge exposes no project writes, game controls, shell commands or network listener.
