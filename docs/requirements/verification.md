# Evidence for the 0.2.5 draft

The [scope and working copy](README.md#scope-of-the-review) identify the version reviewed on 23 December 2026. A check in a requirement is a procedure for confirming it. This record distinguishes checks actually run from checks still available to run.

## Scene rules and linked behaviours

On 24 December 2026 the working copy contained 1,558 statements, 2,859 parent links, 451 source files and 2,292 distinct test links. All 16 baseline checksums matched. [A105 and A106](approvals.md#a105--navigate-large-rooms-and-choose-the-scope-of-a-graph-edit) remain working proposals.

### Finding a rule

The [headless benchmark](../../crates/toki-editor/src/ui/scene_rules_bench.rs) uses a 970 by 680 point egui panel on Linux. It opens Last Crossing and repeats its rules with unique IDs for the larger rooms. It sends a wheel event, then types `write:retries` and requires the increment action to appear. Times in milliseconds include tessellation. They exclude the window server, GPU and display. These are local observations from an unoptimized build on a shared machine.

| Rules | Previous open | Previous idle | Previous scroll | New open | New idle | New scroll | Search to paint |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 80 | 973.36 | 392.98 | 379.18 | 29.50 | 3.57 | 3.74 | 4.84 |
| 500 | 6,521.71 | 5,258.94 | 4,704.19 | 35.09 | 3.81 | 3.68 | 5.40 |
| 2,000 | 46,705.56 | 30,253.20 | 30,856.65 | 68.81 | 5.41 | 5.42 | 9.48 |

The previous forms were measured once before replacing the default list. They had no equivalent search. The new columns show medians from five runs. Run `cargo test --locked -p toki-editor --bin toki-editor measure_scene_rules -- --ignored --nocapture` to repeat the new measurements. The 500-rule search met the 100 ms goal in all five runs.

### Editor and game checks

All changes below used disposable project copies. The interactive checks used a private Linux X11 display with software rendering.

| Check | Observation |
|---|---|
| Select pad 16 in Rebloom, open its rules, inspect the rose and edit the shared retry increment | The rose restores 17 pads. The shared action has 18 consumers including manual retry. Changing only `splash_16` split its path. Undo restored the path. |
| Create Sinking Pad from the selection, find copies, select exact matches and save | The first pair plus 216 matches covered 434 rules in nine rooms. All 12 scene files remained byte-identical. The editor reopened the links from `.toki/behaviours-v1.json`. |
| Open Last Crossing and search for `write:retries` | Overview grouped 35 pads and listed ten independent rules. Search returned 36 writers out of 80 rules. Down moved from manual retry to the increment on the first splash. Fitting the focused chain kept its destination visible. |
| Record a failed Lotus Lane crossing in Inspect play | At tick 41, `splash_24` passed its inactive-pad check, raised retries from zero to one and requested a return to the dock. Rule inspector selected the increment. Last fired reopened tick 41. Replay matched all 67 frames. |
| Export the saved project using the editor exporter, relocate the bundle and inspect the pack | The pack omitted the editor document. A temporary harness ran all ten Starfall Ferry route tests on both loose and unpacked data. The relocated runtime and loose runtime each matched a separate 71-frame recording, including the failed crossing. |
| [Exercise a shared edit](../../crates/toki-editor/src/editor_app/linked_workflow_tests.rs) | Automated checks kept a local exception and manual retry intact, then exercised undo, redo, save, reopen, stale review rejection and interrupted publication. A sprout and its inactive pickup in Bellwake kept the room's victory threshold independent. |

The Linux **File → Export Game** check used the GTK folder picker on an isolated D-Bus session. The background export produced the same pack bytes as the direct exporter check. A relocated copy matched the scene, revision, state and trace history of all 71 frames.

A timed comparison with a creator unfamiliar with the room is still open. Have the creator find the rose reset, distinguish manual retry from splash, and edit one exception using each workflow. Record elapsed time, wrong turns and unintended changes. Retain the legacy views until that comparison is complete.

## Traceability on 23 December 2026

| Document | Statements | Parent links | With related Rust tests | Check only |
|---|---:|---:|---:|---:|
| NEED | 45 | 0 | 5 | 40 |
| SYS | 294 | 629 | 254 | 40 |
| CORE | 261 | 433 | 236 | 25 |
| EDIT | 510 | 935 | 383 | 127 |
| RUN | 186 | 338 | 118 | 68 |
| RENDER | 95 | 156 | 80 | 15 |
| DATA | 146 | 324 | 129 | 17 |
| **Total** | **1,537** | **2,815** | **1,205** | **332** |

The 420 distinct source files include code, configuration, scripts and sample content. Each need has system children. Each system entry has a parent need and at least one detail child. Each detail entry has at least one system parent. Flags and scene transitions, for example, require multiple components to cooperate.

A test link records relevance. One test can support several statements and can cover only one part of a check. Many needs rely on tests attached to their descendants. Some direct checks require a controlled input file, a real window or an error that must be introduced deliberately. There is no percentage of requirements verified here.

There are 2,221 distinct `file#test` links. Seven other Rust tests exercise helpers local to test code. Two split a creation destination, four update scene positions and one follows the owner of a graph trigger. Their assertions would give weak evidence for the product actions. Run `python3 -B scripts/check_requirements.py --unlinked` to see the current list.

## Editor refactoring and workflow checks

The working draft was exercised on Linux using the lockfile, a temporary build directory and disposable projects. The starting checkout passed 2,085 workspace tests. The earlier runs below document the initial review. The [working proposal record](approvals.md#working-draft-evidence) distinguishes implemented behavior from approval.

The initial refactoring checks on Linux used Rust 1.93.1. The build, tests and documentation shared a temporary target with incremental compilation and debug symbols disabled. Each suite ran separately.

| Check | Result |
| --- | --- |
| `cargo test --locked --offline --workspace --all-targets --no-fail-fast` | All 2,227 tests across 47 targets passed in both the working tree and a freshly assembled source copy. Neither run skipped any tests. |
| `just llm` and `cargo clippy --locked --offline --workspace --all-targets -- -D warnings` | Formatting, Clippy and workspace tests passed. Rustdoc ran one additional example successfully. The existing `EntityBuilder` example is marked ignored. |
| `cargo build --locked --offline -p toki-runtime -p toki-editor` | Both debug executables built from the same sources. |
| `just check-requirements` | All 16 baseline checksums matched. The working proposal list contains 103 open entries. |

The two generated hierarchy helper pages now link to the same `ToolboxTab` enum. The `just quality-docs` build completed without warnings. StrictDoc 0.33.0 exported 28 HTML views. After decoding the compressed sections, the seven document pages contained all 1,537 UIDs, both directions of all 2,815 parent links, every check label and all 7,940 source and related test references.

The license inventory matched a second generation with a frozen lockfile. `just quality-licenses-check` could not identify the custom licenses for `toki-editor` and `toki-runtime`. An unmodified copy of `f99f56e` returned the same two errors.

### Journal lock regression on Linux

The original project file tests reported 12 lock failures in 200 runs with eight test threads. A child process could retain the journal descriptor after the writer unwound. The [regression test](../../crates/toki-editor/src/project/files_tests.rs) keeps a duplicate descriptor open and checks that recovery rejects the live writer, then succeeds as soon as the writer releases the lock. After the fix, all 11 project file tests passed in 500 consecutive parallel runs. The locked workspace suite passed all 2,228 tests across 47 targets using the committed example projects.

### Windows editor tests under Wine

Cross-compiled the Rust test executables for `x86_64-pc-windows-gnu` with the MinGW startup object and ran them in a temporary Wine 11.23 profile. This exercised Windows file replacement and locking APIs on a Linux host. Native Windows and NTFS still require separate verification.

An empty Fonts directory reproduced two dialogue preview failures in the editor and four failures in the text tests. Supplying Noto Sans in that profile allowed all 1,003 editor tests to pass. With the font directory empty again, the updated shared shaper passed all 1,003 editor tests and all 11 text tests. A named face already in the database retained its identity. The fallback covers missing fonts. It does not ensure full glyph coverage for every writing system.

### Editor regression checks

| Failure introduced in a temporary project | Observed outcome after the fix |
| --- | --- |
| Create a nested scene mapping, provide another file for the same room and change the mapping target during a flag edit | The nested file received the edit. The conventional file stayed byte-identical. An arriving target invalidated both a preview and a later save. Deletion stopped if the fallback would reappear. |
| Add a scene after deleting another or replace its file before deletion | The button skipped an occupied number. Save refused duplicate IDs. A replacement used a new destination. A changed file blocked deletion. Undo after save restored the original mapped file and path. |
| Open B with A’s dirty layout or map, make the candidate scan fail or reopen A with its old worker completing | No draft was redirected. Cancel and failed opening kept the prior session. A successful switch retired its workers. Queued Play and Save requests no longer run behind the prompt or on the frame after Cancel. Separate tests covered settings, conversation, graph, sprite, animation and definition edits. |
| Change a destination on disk, fail a replacement or interrupt restoration | The writer checked original bytes and kept the affected drafts retryable. Recovery restored the old group, including created and removed files. An unknown third version retained its contents and blocked new writes. A child process exited after one replacement without running destructors. Two reopens restored the exact file list and bytes, including an unrelated hidden file. A separate check preserved an externally changed staging file. |
| Change a rule with a shared action and a detached condition | The other branch, positions and surviving node identities were preserved. A stale copy of pad 16 left the intervening edit to star 12 intact. |
| Rename a flag with open and unopened references, conflicting names or changed files | The editor applied the valid edit once, rejected conflicts before publication and preserved other drafts through undo, redo, save and reopen. A reloaded Bellwake scene used the new flag when old and new values disagreed. |
| Reopen an unedited project after navigation | NewProject and Starfall Ferry project files remained byte-identical. Personal zoom and pan in Lotus Lane and The Narrows survived restart. An actual pad edit changed the scene, its authored graph data and the saved toolbox preset. The next save was byte-identical. |
| Run a checked fixture through validation, the writer and game reader | All 27 example scenes and all rule variant fixtures loaded again. Negative cases included invalid flag values, slot bounds, unsupported spatial fields, conflicting kinds, upgrade revisions, broken icons and unresolved HUD tiles. |

Two editor processes applied the same `letter` → `gate_open` rename with opposite scene index insertion orders. All 78 files matched byte for byte. In a separate disposable build, the editor process exited with the journal present after each possible number of replacements, from zero to all 11. At every stop, the expected subset of files had changed. Two fresh opens restored all 78 originals, and a fresh retry matched the uninterrupted edit. This experiment covers a process exit during publication on Linux. It does not simulate loss of power to the storage device.

The editor tests use real project directories, handler calls and pointer input in egui. Deliberate mutations in disposable source copies changed action selection, history routing, transition defaults, project templates, AI choices, captured scene bytes and the order of serialized manifest keys. The affected regression tests failed.

### Game and desktop checks

The interactive checks used matching debug builds, an isolated profile, Xvfb, software Vulkan and a null audio device. The source checkout’s game files and normal player slots were outside the write targets. The runtime child used the sibling executable fallback.

With no fonts available through Fontconfig, the Linux runtime logged one load of the bundled font. Flint’s speaker name, full line and all three choices fit at 640 × 480 and 960 × 720. The disposable project files remained byte-identical.

| Workflow | Evidence |
| --- | --- |
| Rename a flag | In Bellwake, previewed `letter` → `gateopen`, confirmed, undid and redid the change. The declaration and all 39 references changed across the manifest, eight scenes, one conversation and the HUD. A second save after reopening matched the first save byte for byte. Inspect play at frame zero reported `flags.gateopen` at integer zero with the old ID absent. |
| Copy with rules | In Two Bells, placed copies at (3, 2) and (5, 2), undid the second and reopened the saved project. Inspect showed both pads active at frame 128, only copy 41 sunk at 144 and original 16 sunk by 153. Replacing the preset without selected rules affected only a future placement. |
| Inspect play | Collected the first star at frame 153. At the next tick the ferry checks passed, failed and skipped in order. Navigated to star 12 in both views. Editing the node invalidated the old trace link. Closing with a paused child removed its scratch directory. |
| Record and Replay | A seven-frame purchase replayed in a new process. Reducing the Shell debit from four to three stopped frame 5 between checkpoints 1 and 7. The trace identified `sunblade` action 1 and Shell count 4 to 1. Cancellation and an invalid starting anchor preserved the recording and normal slots. |
| Old saves | A runtime integration test restored an older Mosswalk visit after a purchase and a defeat, saved to a second slot and loaded it into a fresh game. One HUD, one living sprout, one Reed and one Shell remained. Other tests cover both persistence settings and a scene without an upgrade. |
| Reach | Editor and runtime F4 checks distinguished the Reed at 27 and 28 pixels, Pip at 32 and 33 pixels, a blocked landing at (14, 8) and a clear landing at (9, 8). Tested 640 × 480 and a 1040 × 790 window with a 960 × 720 game view. |
| HUD, dialogue and delivery | At 11 HP, Bellwake displayed five full hearts and a half. Nine and ten Shells showed 9 and 9+. Compared Flint’s dialogue at 640 × 480 and 960 × 720. Exported from File → Export Game, moved the bundles and moved the source projects away. All 52 Starfall Ferry and 78 Bellwake packed files matched the intended source bytes. Both moved executables ran from an empty directory without scene, map or project overrides. The first reports and screenshot pixels matched loose launches. The pack startup test also covers a non-default room policy. |

Two further Bellwake copies mapped `01_Hushport` to `scenes/nested/arrival.json`. One supplied the Overture map at that path. The other omitted the file. Both ran first as loose projects and then from moved exports after moving the sources away. The packaged runs used the saved startup scene. All packed source bytes, initial state values and gameplay pixels matched their loose counterparts after splash playback.

| Mapped file | Map seen in editor and play | References in rename preview | Files in export | Matching state values |
| --- | --- | ---: | ---: | ---: |
| Present | `00_Overture` | 32 | 79 | 33 |
| Absent | `01_Hushport` | 39 | 78 | 45 |

The [creator guide](../game-authoring.md) describes the six workflows. The [session tests](../../crates/toki-editor/src/editor_app/session_tests.rs), [real game fixtures](../../crates/toki-editor/src/editor_app/example_workflow_tests.rs), [Bellwake route](../../crates/toki-runtime/tests/bellwake.rs) and [Starfall Ferry route](../../crates/toki-runtime/tests/starfall_ferry.rs) are repeatable automated checks.

## Earlier runs and observations

The Rust runs used Linux x86-64, rustc and Cargo 1.93.1, the workspace lockfile and disposable source copies. The main command was `cargo test --locked --workspace --all-targets`, with offline resolution, three build jobs and debug symbols disabled locally.

| Exercise | Result and boundary |
|---|---|
| Earlier snapshot `1614741` | 2,002 tests passed across 45 target runs. |
| Reviewed version `b6e4eda`, including Bellwake and the schema and runtime changes | 2,016 tests passed across 47 target runs. No failures or ignored tests were reported. The [example tests](examples.md) are included in this count. |
| Renderer integration tests | The GPU and pipeline targets were also run with a software Vulkan adapter. All 14 passed. This matters because a test can return early on a machine without an adapter. |
| Runtime window | Compared 33 captured frames of Starfall Ferry on Xvfb with software Vulkan, including a retry and a room change. [The wave animation differed](review.md#when-does-terrain-animation-start). A separate run covered event-loop creation with no display. |
| Content loading and export | Selected [27 named scenes and four relocated packs](examples.md#loading-and-export-observations). Compared launch settings and pack loading independently of the desktop launcher. |
| File compatibility | [141 files and 123 focused cases](formats.md) went through schema validation and Rust decoding. Readable values were serialized and checked again. |

Additional temporary probes in disposable copies exercised movement and rule timing, scene discovery, saves, conversations, UI actions, audio, shader output, worker failure, editing, undo and project switching. The [review](review.md) records the inputs and observations. A probe that reproduced a fault confirms the description of that fault. It gives no approval to retain the fault. The temporary probes are outside the repository test count and test links.

## Earlier documentation checks

- The offline checker accepted the baseline. In disposable copies it reported duplicate IDs, wrong or missing parents, missing fields, unknown symbols and tests, invalid paths, broken headings, unknown UIDs in prose and incomplete proposals.
- StrictDoc 0.33.0 exported all seven documents in four views each. I read the generated document pages, including their compressed sections, and matched every UID, source, test reference and check label. Both the parent and child links represented exactly the 2,747 relationships in the source.
- The local editor returned its index, needs and system pages in an in-process request test. This exercised the server without a listening socket. No document edits were submitted through the browser.
- The workspace rustdoc build succeeded with two existing warnings. Qualifying the two type references in a temporary copy also passed with broken links treated as errors. See [A100](approvals.md#a100--repair-the-toolbox-links-in-rustdoc).

## Remaining verification boundaries

- Selected workflows ran in real editor and game windows on a private display. Other cases used egui input, command handlers or direct simulation. A physical keyboard, clipboard, display server or window manager can take a different path.
- Software Vulkan provides one graphics implementation. The ALSA null device checks audio control and decoding without judging audible quality. Physical devices, other drivers and non-Linux desktops require their own checks.
- Windows jobs, deployment, actual release publication and installed packages were reviewed through their configuration and source. No tag, release, upload or system installation was performed. No live project was used for destructive failure tests.
- Automated checks do not prove all combinations, data sizes or long-running behavior. In particular, avoid deliberately nonterminating playback loops, oversized allocations or destructive overwrites in a real project. Reproduce such cases only in bounded, disposable fixtures.

## Developer commands

On 25 December 2026 the following checks exercised [the CLI](../developer-cli.md) on Linux with software Vulkan. The original projects and route references remained untouched.

- The CLI recorded 162 input frames in Two Bells. The windowed runtime replayed all 162 on a private X11 display. A changed star action in a disposable copy produced the first mismatch at frame 154. Restoring the scene restored a full match. An editor running on the virtual display answered selection and inspection requests for Harbor.
- The weather demo replay matched 3,600 frames. At frame 3,120 both 320 by 240 Hushport captures had the same state, recent trace and camera. Comparing decoded RGB pixels at lunchtime and night found 64,084 differences in the 208 world rows. Neither the top nor bottom 16 rows changed. The ambient override preserved the Night caption in both images.
- The Quay script reached world tick 480 at route frame 484. The first checkpoint showed Mother's dialogue. Both the dialogue and gameplay captures were 320 by 192 and used the camera at (216, 360).
- The Nave idle benchmark completed 3,600 fixed updates. A rendered Two Bells run verified all 162 input frames. An explicit zero millisecond budget returned exit 1. These were functional checks in debug builds on a shared machine.
