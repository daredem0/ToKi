# ToKi requirements baseline 0.1

This snapshot records **1,506 draft requirements** and **2,747 parent links** on 23 December 2026, before the first round of decisions. All [100 proposals](approvals.md) remained open. The freeze preserves the observed behavior for comparison. Each requirement still awaits owner review.

## Scope of the review

Baseline 0.1 describes **ToKi 0.2.5** at commit `b6e4eda496e0a40a20df75c488e1819bbde456eb`. The requirement document version is independent of the software release. The [verification record](verification.md) describes the checks performed on that revision and their limits.

| Frozen StrictDoc source | Entries | Parent links |
|---|---:|---:|
| [User needs](01-needs.sdoc) | 45 | 0 |
| [System](02-system.sdoc) | 290 | 617 |
| [Simulation](03-core.sdoc) | 256 | 424 |
| [Editor](04-editor.sdoc) | 494 | 898 |
| [Runtime](05-runtime.sdoc) | 183 | 333 |
| [Rendering](06-render.sdoc) | 94 | 154 |
| [Data formats](07-data.sdoc) | 144 | 321 |

The [architecture index](architecture.md), [implementation observations](review.md), [examples](examples.md), [rules](rules.md), [startup settings](startup.md) and [file comparisons](formats.md) preserve the context for the requirements. Paths to code and assets refer to the reviewed revision.

## Check the snapshot

From the repository root, verify the archived files against [SHA256SUMS](SHA256SUMS).

```sh
(cd docs/requirements/baselines/0.1 && sha256sum --check SHA256SUMS)
```

For a separate HTML view, use the local StrictDoc installation from the [working guide](../../README.md#build-and-check).

```sh
target/strictdoc/bin/strictdoc export --no-parallelization --project-title "ToKi requirements 0.1" --output-dir target/requirements-0.1 docs/requirements/baselines/0.1/*.sdoc
```

Keep this directory unchanged. Record subsequent decisions in the [working register](../../approvals.md) and revise the [working requirements](../../README.md).
