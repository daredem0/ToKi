# Evidence for the 0.2.5 draft

The [scope and working copy](README.md#scope-of-the-review) identify the version reviewed on 23 December 2026. A check in a requirement is a procedure for confirming it. This record distinguishes checks actually run from checks still available to run.

## Traceability

| Document | Statements | Parent links | With related Rust tests | Check only |
|---|---:|---:|---:|---:|
| NEED | 45 | 0 | 5 | 40 |
| SYS | 290 | 617 | 246 | 44 |
| CORE | 256 | 424 | 231 | 25 |
| EDIT | 494 | 898 | 344 | 150 |
| RUN | 183 | 333 | 114 | 69 |
| RENDER | 94 | 154 | 79 | 15 |
| DATA | 144 | 321 | 122 | 22 |
| **Total** | **1,506** | **2,747** | **1,141** | **365** |

The 390 distinct source files include code, configuration, scripts and sample content. Each need has system children. Each system entry has a parent need and at least one detail child. Each detail entry has at least one system parent. Flags and scene transitions, for example, require multiple components to cooperate.

A test link records relevance. One test can support several statements and can cover only one part of a check. Many needs rely on tests attached to their descendants. Some direct checks require a controlled input file, a real window or an error that must be introduced deliberately. There is no percentage of requirements verified here.

There are 2,009 distinct `file#test` links. Seven other Rust tests exercise helpers local to test code. Two split a creation destination, four update scene positions and one follows the owner of a graph trigger. Their assertions would give weak evidence for the product actions. Run `python3 -B scripts/check_requirements.py --unlinked` to see the current list.

## Runs and observations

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

## Documentation checks

- The offline checker accepted the baseline. In disposable copies it reported duplicate IDs, wrong or missing parents, missing fields, unknown symbols and tests, invalid paths, broken headings, unknown UIDs in prose and incomplete proposals.
- StrictDoc 0.33.0 exported all seven documents in four views each. I read the generated document pages, including their compressed sections, and matched every UID, source, test reference and check label. Both the parent and child links represented exactly the 2,747 relationships in the source.
- The local editor returned its index, needs and system pages in an in-process request test. This exercised the server without a listening socket. No document edits were submitted through the browser.
- The workspace rustdoc build succeeded with two existing warnings. Qualifying the two type references in a temporary copy also passed with broken links treated as errors. See [A100](approvals.md#a100--repair-the-toolbox-links-in-rustdoc).

## Remaining verification boundaries

- The entire editor workflow has not been driven through a desktop window. Editor checks combine source inspection, existing tests, calls to state and command handlers, and focused input exercises. A physical keyboard or clipboard can take a different path.
- Software Vulkan provides one graphics implementation. The ALSA null device checks audio control and decoding without judging audible quality. Physical devices, other drivers and non-Linux desktops require their own checks.
- Windows jobs, deployment, actual release publication and installed packages were reviewed through their configuration and source. No tag, release, upload or system installation was performed. No live project was used for destructive failure tests.
- Automated checks do not prove all combinations, data sizes or long-running behavior. In particular, avoid deliberately nonterminating playback loops, oversized allocations or destructive overwrites in a real project. Reproduce such cases only in bounded, disposable fixtures.
