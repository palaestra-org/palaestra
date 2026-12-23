---
id: 5
type: story
title: "Two players see each other move"
parent: epic-join-and-move
covers: ["E01-REQ-22", "E01-REQ-23", "E01-REQ-24", "E01-REQ-57"]
okrs: ["OKR-3"]
invariants: ["INV-1", "INV-3"]
context: ["docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md"]
after: [4]
refined: true
hitl: true
risk: high
---

# Two players see each other move

## Description

Two real clients share the map and see each other walk, sprint, jump and turn without stutter. Two people, or one person with two clients, run the check.

## Requirements

- **E01-REQ-22 — See the other player:** The game server shall send each player the position, view direction and movement animation of every other player the client must draw.
- **E01-REQ-23 — Arrivals and departures:** WHEN a player joins or leaves, the game server shall show the change to every connected player.
- **E01-REQ-24 — Players block each other:** IF two players move into each other, THEN the game server shall stop them as their clients do.
- **E01-REQ-57 (OKR-3) — Load with moving players:** WHILE 18 simulated clients move and see each other, the game server shall report updates sent on time, CPU and memory.

## Invariants & Boundaries

- Binding invariants: `INV-1` (bit-exact client compatibility), `INV-3` (server authority)
- Binding architecture decisions: `AD-1` (delta baseline inside the client window), `AD-8` (three clocks), `AD-9` (one thread owns the world), `AD-10` (crate boundaries)
- Must not change: Movement results of story 4 with a single player.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-22 | Player A walks, sprints, jumps and turns | Player B sees the right place, direction and animation, with no stutter | Integration test, then real clients |
| E01-REQ-23 | A leaves, then joins again | A disappears for B, then appears again | Integration test, then real clients |
| E01-REQ-24 | A runs into B | Both stop; 0 corrections | Integration test on a synthetic world, then real clients |
| Baseline | B loses 10 % of its packets | B still sees A move; no delta outside the window | Integration test |
| E01-REQ-57 | 18 moving simulated clients: 30 seconds in the test suite, then 10 minutes on the maintainer's machine | No crash, disconnect or unusable delta; the figures of the long run are recorded, with no pass condition | Integration test, then command line |
| Repeatable | Predefined inputs of two simulated players, run twice | The same state after every input | Integration test |

Verify: Two real clients follow each other around Nuketown for 10 minutes at 60 updates per second: the other player looks right and no one is corrected.

## References

- parent — docs/initiative-palaestra-v1/tickets/epic-join-and-move/epic-join-and-move.md, section Requirements
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Invariants and decisions (AD-1, AD-8, AD-9, AD-10)

## Notes

- Decision (2026-12-22): both players start at fixed points here. The original scripts choose the spawn in story 7, so two players meet before the interpreter is finished.
- Decision (2026-12-22): the load measurement of story 1 runs again here, because updates now carry other players. Figures close to the limits go to the architect before story 7.
- Assumption: the animation that others see follows rules stored in the game files, which the reader of story 2 can open. The builder checks this first.
- Check beyond the criteria (high risk): one of the two clients joins over the Internet.
- Decision (2026-12-23): each unit check above exists as a failing test before its code. Integration tests come with the code, in the same pull request. Both run after a `git clone`, with no manual setup and no game files.
