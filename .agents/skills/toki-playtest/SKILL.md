---
name: toki-playtest
description: Launch an isolated ToKi project, exercise gameplay, inspect a rule, record or replay a route, or verify a save or relocated export. Use for live sessions and deterministic route tests.
---

# Playtest a ToKi project

Choose a start scene, input sequence and observable pass condition. Read `docs/game-authoring.md` sections 1, 3 and 8. Play, Inspect, Record, Replay and Export can save pending editor changes. Keep the original game, player profile and reference route intact.

## Start clean

Build both binaries from the same revision with `cargo build --locked -p toki-runtime -p toki-editor`. Use the actual target directory if customized. From the repository root on Linux, this example creates a disposable game, including hidden authoring files, and isolates saves and settings for one process tree.

```bash
(
  set -eu
  bin="$PWD/target/debug"
  run=$(mktemp -d)
  cp -a example_project/OneFareShort "$run/game"
  export XDG_DATA_HOME="$run/data" XDG_CONFIG_HOME="$run/config"
  cd "$run"
  printf 'Playtest project %s/game\n' "$run"
  "$bin/toki-runtime" --project "$run/game" --scene 00_Menu --window-scale 2 --hide-stats
)
```

For inspection, replace the runtime line with `"$bin/toki-editor"` and open the printed project copy. Starting outside the checkout avoids importing the legacy config from the repository root. Retain the same temporary profile when checking a restart. On other platforms use an isolated test profile.

Ordinary play pauses when the window loses focus or is occluded. On a private Xvfb display without a window manager, the splash can stay visible indefinitely. Find the visible window by the test process ID and use `xdotool windowfocus --sync "$window_id"` on that display. Confirm the title menu appears before sending input or comparing frames. Editor-controlled sessions use their own pause controls.

## Inspect and replay

1. For a known case, copy `example_project/StarfallFerry` instead. Open **03_TwoBells → Inspect play → Record**. Walk six tiles up and four left. Press F8 on pickup, F9 to step once, and F10 to mark a checkpoint.
2. Check `star_1` then `raise_sail`. After pickup, star 10 is inactive, star 12 blocks the sail and the check of star 14 is skipped. Keep **Fired only** off.
3. Stop and use **Save route…** to preserve the `.tokiroute`. Keep recordings within 18,000 frames and use keyboard input for settings. Replay the reference after changes. Record the first divergent frame, rule and state delta. Keep intentional changes in a separate recording.
4. For a save test include load, exit and re-entry. For a delivery test move the exported copy and launch from a different working directory.

If the task changes a project, fixture or test, update `[Unreleased]` in `CHANGELOG.md`. Run `just games` for automated coverage. If a display is unavailable, state which route tests ran and what still needs live input. Report the project revision, scene, actions, observed outcome and paths to useful recordings or captures.
