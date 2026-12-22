---
id: 6
type: story
title: "The original free-for-all scripts run on the server"
parent: epic-join-and-move
covers: ["E01-REQ-25", "E01-REQ-26", "E01-REQ-27", "E01-REQ-28", "E01-REQ-29"]
okrs: []
invariants: ["INV-2", "INV-5"]
context: ["docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md"]
after: [2]
refined: true
hitl: false
risk: high
---

# The original free-for-all scripts run on the server

## Description

The interpreter runs the original scripts from match start until they wait for players, and lists the engine functions still missing.

## Requirements

- **E01-REQ-25 — Original scripts run:** WHEN a match starts, the game server shall run the original, unmodified free-for-all scripts for Nuketown.
- **E01-REQ-26 — Script clock:** The game server shall run script frames at 20 per second, at every update rate.
- **E01-REQ-27 — Missing engine function:** IF a script calls an engine function that does not exist yet, THEN the game server shall log its name once and continue the script.
- **E01-REQ-28 — Script error:** IF a script thread fails or exceeds its instruction limit, THEN the game server shall stop that thread and log its script and function.
- **E01-REQ-29 — Repeatable run:** WHEN two runs receive the same inputs and random seed, the game server shall produce the same script state.

## Invariants & Boundaries

- Binding invariants: `INV-2` (no game assets shipped), `INV-5` (player profile untouched)
- Binding architecture decisions: `AD-8` (three clocks), `AD-9` (one thread owns the world), `AD-10` (crate boundaries)
- Must not change: Script reading of story 2.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-25 | Real installation, no player | The scripts reach the point where they wait for players | Functional test with game files |
| E01-REQ-26 | 60 seconds at 20, 60 and 125 updates per second | 1,200 script frames each time | Unit test |
| E01-REQ-27 | A script calls an unknown engine function twice | One log line; the script continues | Unit test |
| E01-REQ-28 | A thread that divides by zero; a thread that never waits | Each thread stopped and named; the others continue | Unit test |
| E01-REQ-29 | Two runs with the same seed | Identical script state after 60 seconds | Unit test on small programs, then functional test with game files |
| Language | Small programs written for the tests: each instruction, arrays, strings, waits, notifications, thread end | Expected result for each program | Unit test |
| Original functions | Original utility functions | Expected results; the report gives counts only | Functional test with game files |

Verify: At startup the log shows the free-for-all scripts waiting for players, 0 stopped threads, and the list of missing engine functions.

## References

- parent — docs/initiative-palaestra-v1/tickets/epic-join-and-move/epic-join-and-move.md, section Requirements
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Invariants and decisions (AD-8, AD-9, AD-10)

## Notes

- Decision (2026-12-22): engine functions are added when a story needs them. The log of missing functions is the work list for story 7 and for E02 and E03.
- Decision (2026-12-22): stats functions exist as functions that send nothing (`INV-5`).
- Assumption: a missing engine function returns the script language's undefined value.
- Check beyond the criteria (high risk): run ten minutes with no player and confirm that memory use stays flat.
- Decision (2026-12-22): test first. Each unit and integration check above exists as a failing test before the code that makes it pass. Neither needs a container, an external service or game files.
