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
- Must not change: The CodeQL settings of the repository.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-58 | A pull request that changes `server/`, then a second push to it; a pull request that changes only documentation | The server's checks run both times; on the second pull request they are skipped, and the single result is still green | Person on GitHub |
| E01-REQ-58 | A pull request that adds a file under a path no area lists | Every check runs | Person on GitHub |
| E01-REQ-58 | A trial pull request where the step that finds the touched areas fails on purpose | The single result is red | Person on GitHub |
| E01-REQ-59 | Four commits on a trial pull request: bad format, a lint warning, a build error, a failing test | A red check each time, with the name of the failed step | Person on GitHub |
| E01-REQ-60 | The documented command on a fresh clone, with no other setup and no game files | Every unit and integration test passes | Command line |
| E01-REQ-61 | The documented command, on the same four commits | The same step fails as in the pipeline | Command line |
| INV-2 | A made-up script dump; then the same file added by force | Git ignores it; then the local command and the pipeline both fail and name the file | Command line, then person on GitHub |
| INV-2 | Three made-up files: a forbidden extension; a forbidden signature under a harmless name; a file above the size limit | Each one is refused, with its name and the reason | Unit test |

Verify: A pull request with a failing test on purpose shows a red check and cannot be merged; the same pull request turns green once the test passes.

## References

- parent — docs/initiative-palaestra-v1/tickets/epic-join-and-move/epic-join-and-move.md, section Requirements
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Invariants and decisions (AD-10)
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Stack

## Notes

- Decision (2026-12-22): this story comes first. Every later story writes its unit tests before its code, so they need a place to run from the first day.
- Decision (2026-12-22): it creates the Rust workspace with one small crate and one real test, the pinned toolchain, and the `.gitignore` entries. It adds no game code.
- Decision (2026-12-23): one workflow always starts, finds the areas touched and gives a single mandatory result. A change to the workflow, or to a path that no area lists, runs every check. Every merge to `main` runs everything.
- Decision (2026-12-23): the final job runs even when an earlier job failed. It fails if finding the touched areas failed, or if an area that had to run failed or was cancelled. It accepts an area that nothing touched.
- Decision (2026-12-23): the refusal of forbidden files runs in the local command and on every pull request. It checks the extension, the signature of known formats and the size. The repository is public, so a pushed file is already published: only the local command, run before the push, prevents it.
- Decision (2026-12-23): the test files of this refusal are made up: a signature followed by invented bytes. No real game file is used, even on a trial pull request.
- Open: the size limit. This story sets it, above the largest file of the repository at that time.
- Decision (2026-12-22): `server/` is the only area for now. The management API and the web interface add their own checks in their first story. The check for breaking contract changes comes with story 8, which creates the contract. The first end-to-end tests also add their triggers, `server/crates/control` and `server/crates/server` included.
- Decision (2026-12-22): the pipeline never receives game files or the Plutonium server key. No test needs them.
- Assumption: the pipeline runs on GitHub Actions, on GitHub's own machines, which are free for a public repository. Actions are pinned by commit, with read-only rights.
- Assumption: a run that takes more than 10 minutes slows down test-first work. Past that limit, open a ticket.
- The maintainer makes the check mandatory in the settings of `main`; the pull request cannot do it.
- Observed (2026-12-23): CodeQL does not run on pull requests now. Its default setup is on, but its list of languages is empty, and its last run on a pull request dates from 2026-12-22.
