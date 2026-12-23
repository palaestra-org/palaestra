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

Each pull request to `main` builds the server, runs its tests and shows the result, before any game code exists. The maintainer makes the check mandatory.

## Requirements

- **E01-REQ-58 — Checks on pull requests:** WHEN a pull request to `main` is opened or updated, the pipeline shall run the checks of the areas it touches and report one result on it.
- **E01-REQ-59 — Failed check:** IF the format, lint, build or a test fails, THEN the pipeline shall fail the pull request's check and name the failed step.
- **E01-REQ-60 — Self-contained tests:** The unit and integration tests shall pass after a `git clone` with the documented tools only, start by themselves every service they need, and need no game files.
- **E01-REQ-61 — Same checks locally:** One documented command shall run the same checks on a contributor's machine as the pipeline.

## Invariants & Boundaries

- Binding invariants: `INV-2` (no game assets shipped)
- Binding architecture decisions: `AD-10` (crate boundaries)
- Must not change: The CodeQL analysis that already runs on pull requests.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-58 | A pull request that changes `server/`, then a second push to it; a pull request that changes only documentation | The server's checks run both times; on the second pull request they are skipped, and the single result is still green | Person on GitHub |
| E01-REQ-59 | Four commits on a trial pull request: bad format, a lint warning, a build error, a failing test | A red check each time, with the name of the failed step | Person on GitHub |
| E01-REQ-60 | The documented command on a fresh clone, with no other setup and no game files | Every unit and integration test passes | Command line |
| E01-REQ-61 | The documented command, on the same four commits | The same step fails as in the pipeline | Command line |
| INV-2 | A script dump; then the same file added by force | Git ignores it; then the pipeline check fails and names the file | Command line, then person on GitHub |

Verify: A pull request with a failing test on purpose shows a red check and cannot be merged; the same pull request turns green once the test passes.

## References

- parent — docs/initiative-palaestra-v1/tickets/epic-join-and-move/epic-join-and-move.md, section Requirements
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Invariants and decisions (AD-10)
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Stack

## Notes

- Decision (2026-12-22): this story comes first. Every later story writes its unit tests before its code, so they need a place to run from the first day.
- Decision (2026-12-22): it creates the Rust workspace with one small crate and one real test, the pinned toolchain, and the `.gitignore` entries. It adds no game code.
- Decision (2026-12-23): one workflow always starts, finds the areas touched and gives a single mandatory result. A change to the workflow runs every check. The refusal of forbidden file types runs on every pull request. Every merge to `main` runs everything.
- Decision (2026-12-22): `server/` is the only area for now. The management API and the web interface add their own checks in their first story. The check for breaking contract changes comes with story 8, which creates the contract.
- Decision (2026-12-22): the pipeline never receives game files or the Plutonium server key. No test needs them.
- Assumption: the pipeline runs on GitHub Actions, on GitHub's own machines, which are free for a public repository. Actions are pinned by commit, with read-only rights.
- Assumption: a run that takes more than 10 minutes slows down test-first work. Past that limit, open a ticket.
- The maintainer makes the check mandatory in the settings of `main`; the pull request cannot do it.
