---
name: toki-commit
description: Review the ToKi change set, separate unrelated work and prepare a commit message or command using the repository conventions. Use for drafting, commit readiness or an explicitly requested commit.
---

# Prepare a ToKi commit

Read the **Committing** section of `README.md` and inspect fresh state from the repository root.

```sh
git status --short
git diff --cached --stat
git diff --cached
git log -5 --oneline
```

## Choose the scope

- Default to the staged diff for a staged message. If the intended changes are unstaged, inspect `git diff --stat`, `git diff` and the contents of relevant untracked files. Check partially staged paths in both views.
- Group changes by observable purpose. Flag accidental editor saves, generated files, asset pointer changes and work belonging to another task. Offer separate drafts for independent changes. Avoid claims about unreviewed content or unrun tests.
- Verify `CHANGELOG.md` under `[Unreleased]` covers the intended changes. For an explicit commit, add or revise the relevant entry and include only its matching hunks. For a draft or review, flag uncovered changes separately without editing files.
- A draft or command request leaves Git unchanged. For an explicit commit, stage only the intended paths or hunks. Check the resulting index with `git diff --cached --check` and review it again. Keep unrelated staged work out of the commit and preserve existing hooks. If the scope cannot be separated safely, explain the overlap.

## Write the message

Use one of `Add:`, `Change:`, `Fix:`, `Refactor:`, `Doc:` or `chore:` followed by a short summary without a final period. Leave exactly one blank line. Start each bullet with a dash and a space. Keep the bullets parallel, one change and its purpose per bullet, with no blank lines between them. Indent wrapped lines. Reserve more than three bullets for very large changes.

For a message request, return a copyable plain-text block. For an actual commit, verify the resulting revision and remaining status. Never infer permission to push from a commit request.
