---
id: 12
type: story
title: "Every pull request runs the server's tests"
parent: epic-join-and-move
covers: ["E01-REQ-58", "E01-REQ-59", "E01-REQ-60", "E01-REQ-61"]
okrs: []
invariants: ["INV-2"]
context: ["docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md"]
after: []
refined: true
hitl: true
risk: low
---

# Every pull request runs the server's tests

## Description

Each pull request to `main` builds the server, runs its tests and shows the result, before any game code exists.

## Requirements

- **E01-REQ-58 — Checks on pull requests:** WHEN a pull request to `main` is opened or updated, the pipeline of each application shall run its checks if the pull request touches it, and report one result.
- **E01-REQ-59 — Failed check:** IF the format, lint, build or a test fails, THEN the pipeline shall fail the pull request's check and name the failed step.
- **E01-REQ-60 — Self-contained tests:** The unit and integration tests shall pass after a `git clone` with the documented tools only, start by themselves every service they need, and need no game files.
- **E01-REQ-61 — Same tests locally:** `cargo test` in `server/` shall run the same tests on a contributor's machine as the pipeline.

## Invariants & Boundaries

- Binding invariants: `INV-2` (no game assets shipped)
- Binding architecture decisions: `AD-10` (crate boundaries)
- Must not change: The CodeQL settings of the repository.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-58 | A pull request that changes `server/`, then a second push to it; a pull request that changes only documentation | The server's checks run both times; nothing runs on the second pull request | Person on GitHub |
| E01-REQ-59 | Four commits on a trial pull request: bad format, a lint warning, a build error, a failing test | A red check each time, with the name of the failed step | Person on GitHub |
| E01-REQ-60 | `cargo test` in `server/` on a fresh clone, with no other setup and no game files | Every unit and integration test passes | Command line |
| E01-REQ-61 | `cargo test` in `server/`, on the commit with a failing test | The same test fails as in the pipeline | Command line |
| INV-2 | A made-up script dump | Git ignores it | Command line |

Verify: A pull request with a failing test on purpose shows a red check; the same pull request turns green once the test passes.

## References

- parent — docs/initiative-palaestra-v1/tickets/epic-join-and-move/epic-join-and-move.md, section Requirements
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Invariants and decisions (AD-10)
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Stack

## Notes

- Decision (2026-12-22): this story comes first. Every later story writes its unit tests before its code, so they need a place to run from the first day.
- Decision (2026-12-22): it creates the Rust workspace with one small crate, the pinned toolchain, and the `.gitignore` entries. It adds no game code. The crate, `protocol`, is empty: story 1 adds its first code and tests.
- Decision (2026-12-27): one workflow per application, `.github/workflows/<application>-ci.yml`, which starts only when a file of that application changes. No check is mandatory, because GitHub blocks a merge when a mandatory check does not start: the maintainer does not merge a red pull request. This replaces the single mandatory workflow decided on 2026-12-23.
- Decision (2026-12-27): no local command that repeats the pipeline. Running the checks before a pull request is the contributor's choice; the pipeline runs them anyway.
- Decision (2026-12-27): no automated refusal of forbidden files. `.gitignore` blocks the usual ones, and reviewers look for the others. This replaces the check decided on 2026-12-23.
- Decision (2026-12-22): `server/` is the only area for now. The management API and the web interface add their own checks in their first story. The check for breaking contract changes comes with story 8, which creates the contract. The first end-to-end tests also add their triggers, `server/crates/control` and `server/crates/server` included.
- Decision (2026-12-22): the pipeline never receives game files or the Plutonium server key. No test needs them.
- Assumption: the pipeline runs on GitHub Actions, on GitHub's own machines, which are free for a public repository. Actions are pinned by commit, with read-only rights.
- Assumption: a run that takes more than 10 minutes slows down test-first work. Past that limit, open a ticket.
- Observed (2026-12-23): CodeQL does not run on pull requests now. Its default setup is on, but its list of languages is empty, and its last run on a pull request dates from 2026-12-22.
