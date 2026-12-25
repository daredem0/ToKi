---
name: toki-visual-review
description: Review ToKi rendering, pixel art, lighting, animation, HUD readability or a visual regression. Use to capture and compare matched game frames and separate art issues from renderer failures.
---

# Review ToKi frames

Specify what should change, what must stay readable and which gameplay state should remain identical. Use the isolated launch procedure in `../toki-playtest/SKILL.md`. Check the original and candidate under the same conditions.

## Make the comparison repeatable

- Record project revision, scene, player and camera position, source resolution, integer scale, input route, tick, random seed if controllable, adapter and display settings. Match weather phase and daylight. Disable stats and editor overlays. If frames cannot be synchronized, label the comparison qualitative.
- A useful lighting fixture is `python3 -B scripts/lighting_demo.py --weather target/weather-review`. Choose an unused destination. Follow the README launch examples for Bellwake's `01_Hushport` or Ashfall. Compare with the relevant effect off, on and at low quality. Check indexed and true-color paths when applicable.
- Prefer deterministic game frames when available. On X11, identify the test window by its process ID and confirm its title and dimensions. Capture only that window with `magick import -window "$window_id" "$run/before.png"`, then take `after.png` under the same conditions. Preserve both originals. Avoid capturing unrelated windows.

## Check pixels and gameplay separately

1. Run `just visual`. It requires a working adapter, includes an exact ground, actor and foreground reference frame, and skips the manual profiling test. Report the adapter and any skips. Software rendering cannot establish hardware frame cost.
2. Use `just compare-frames before.png after.png` with ImageMagick 7. A zero count passes. A nonzero count means pixels differ. Check the diagnostic for dimension or input errors. Inspect the affected region before accepting an intentional difference.
3. View the native frame and an integer nearest-neighbor enlargement. Check silhouettes against the ground, contact points, occlusion, telegraphs, HUD contrast and motion over adjacent ticks. For One Fare Short, `node scripts/one-fare-short/readability.mjs` checks source pixels and scene data separately.
4. Replay the same route if the change could affect gameplay. For rendering, art or test changes, update `[Unreleased]` in `CHANGELOG.md`. Deliver paired frames, state what changed and call out any unmatched conditions, missing captures or unmeasured performance.
