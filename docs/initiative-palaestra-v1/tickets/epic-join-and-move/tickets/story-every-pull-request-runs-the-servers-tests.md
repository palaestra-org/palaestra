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

- **E01-REQ-58 — Checks on pull requests:** WHEN a pull request to `main` is opened or updated, the pipeline shall build the server, run its tests and report the result on it.
- **E01-REQ-59 — Failed check:** IF the format, lint, build or a test fails, THEN the pipeline shall fail the pull request's check and name the failed step.
- **E01-REQ-60 — No infrastructure:** The unit and integration tests shall pass with no container, no external service, no network beyond the machine and no game files.
- **E01-REQ-61 — Same checks locally:** One documented command shall run the same checks on a contributor's machine as the pipeline.

## Invariants & Boundaries

- Binding invariants: `INV-2` (no game assets shipped)
- Binding architecture decisions: `AD-10` (crate boundaries)
- Must not change: The CodeQL analysis that already runs on pull requests.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-58 | A pull request, then a second push to it | The check runs both times and shows its result on the pull request | Person on GitHub |
| E01-REQ-59 | Four commits on a trial pull request: bad format, a lint warning, a build error, a failing test | A red check each time, with the name of the failed step | Person on GitHub |
| E01-REQ-60 | The suite on a fresh clone, dependencies already downloaded, network cut except loopback, no container engine | Every unit and integration test passes | Command line |
| E01-REQ-61 | The documented command, on the same four commits | The same step fails as in the pipeline | Command line |
| Skipped tests | One empty `local_` test, with `PALAESTRA_GAME_FILES` absent | The run reports it as skipped, not as passed | Command line, pipeline log |
| INV-2 | A script dump and a file in `server/local-fixtures/` | Git ignores both | Command line |

Verify: A pull request with a failing test on purpose shows a red check and cannot be merged; the same pull request turns green once the test passes.

## References

- parent — docs/initiative-palaestra-v1/tickets/epic-join-and-move/epic-join-and-move.md, section Requirements
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Invariants and decisions (AD-10)
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Stack

## Notes

- Decision (2026-12-22): this story comes first. Every later story is built test first, so its tests need a place to run from the first day.
- Decision (2026-12-22): it creates the Rust workspace with one small crate and one real test, the pinned toolchain, and the `.gitignore` entries. It adds no game code.
- Decision (2026-12-22): the pipeline covers `server/` only. The management API and the web interface add their own checks in their first story. The check for breaking contract changes comes with story 8, which creates the contract.
- Decision (2026-12-22): the pipeline never receives game files or the Plutonium server key. Tests that need game files stay local.
- Assumption: the pipeline runs on GitHub Actions, on GitHub's own machines, which are free for a public repository. Actions are pinned by commit, with read-only rights.
- Assumption: a run that takes more than 10 minutes slows down test-first work. Past that limit, open a ticket.
- The maintainer makes the check mandatory in the settings of `main`; the pull request cannot do it.
