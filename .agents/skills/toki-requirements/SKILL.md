---
name: toki-requirements
description: Maintain ToKi StrictDoc working requirements, parent links, test and source references, decision proposals and verification evidence. Use after a contract change, code move or traceability check failure.
---

# Maintain ToKi requirements

Read `docs/requirements/README.md` first. Work in `docs/requirements/` and keep `baselines/` and its checksums unchanged. Read the current working version in the file. The draft and the frozen review can describe different revisions.

## Follow one trace

1. Search the working files by symbol, test or UID, for example `rg -n 'RUN-025|SYS-128|NEED-035' docs/requirements/*.sdoc`. Check the behavior in the source, tests and a fixture. For a move, search the old path across all seven working files.
2. Follow **Parent** relations from detail through system to need. Review sibling obligations. Use `01-needs` (NEED) for the outcome and `02-system` (SYS) for the contract. Detail belongs in `03-core` (CORE), `04-editor` (EDIT), `05-runtime` (RUN), `06-render` (RENDER) or `07-data` (DATA).
3. Preserve existing UIDs. Assign the next unused zero-padded number for a new entry. Follow neighboring StrictDoc syntax and keep new entries in Draft. State one observable obligation per entry. Give **Check** a setup, action and comparison. Distinguish initial load, live changes, save, restore and re-entry as needed.
4. Use backtick-quoted, comma-separated repository paths in **Source**, with an optional `#symbol`. Use real `path.rs#function` declarations in **Related tests**. Leave a manual check unlinked when no such test exists.

## Verify the evidence

Run the named tests and `just check-requirements` from the repo root. Use `python3 -B scripts/check_requirements.py --unlinked` to identify coverage gaps. Record verification scope, revision and limits in `verification.md` when updating evidence.

For an unresolved behavior choice, use a fresh A-number in `approvals.md`. Include affected UIDs, current consequence, recommendation and verification. Retain the history and record owner decisions only when explicitly made. Summarize repository documentation or tooling changes in `CHANGELOG.md` under `[Unreleased]`. Report changed UIDs, checks run and any open decision.
