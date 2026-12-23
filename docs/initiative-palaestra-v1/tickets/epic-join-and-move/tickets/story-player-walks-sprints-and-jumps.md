---
id: 4
type: story
title: "A player walks, sprints and jumps without being pulled back"
parent: epic-join-and-move
covers: ["E01-REQ-17", "E01-REQ-18", "E01-REQ-19", "E01-REQ-20", "E01-REQ-21", "E01-REQ-55"]
okrs: ["OKR-2"]
invariants: ["INV-1", "INV-3"]
context: ["docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md"]
after: [1, 3]
refined: true
hitl: true
risk: high
---

# A player walks, sprints and jumps without being pulled back

## Description

A real player moves around Nuketown while the server simulates each input on the real map and agrees with the client. The maintainer judges the feel.

## Requirements

- **E01-REQ-17 — Input applied on arrival:** WHEN a player input arrives, the game server shall apply its movement before it processes the next message.
- **E01-REQ-18 (OKR-2) — Same movement as the client:** WHILE a player walks, sprints, jumps or falls, the game server shall compute the position that the client predicted.
- **E01-REQ-19 — Solid map:** IF an input moves a player into a solid surface, THEN the game server shall stop or slide the player as the client does.
- **E01-REQ-20 — False position:** IF a client reports a position that differs from the simulation, THEN the game server shall keep its own position and correct the client.
- **E01-REQ-21 (OKR-2) — Correction count:** WHEN the game server corrects a position, the game server shall log the player's slot number, the distance and that player's correction count.
- **E01-REQ-55 — Repeatable movement:** WHEN two runs receive the same inputs, the game server shall produce the same world state after every input.

## Invariants & Boundaries

- Binding invariants: `INV-1` (bit-exact client compatibility), `INV-3` (server authority)
- Binding architecture decisions: `AD-1` (delta baseline inside the client window), `AD-8` (three clocks), `AD-9` (one thread owns the world), `AD-10` (crate boundaries)
- Must not change: The connection and the send clock of story 1.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-17 | One packet with several inputs | Each input applied once, in order; the next update shows the result | Integration test |
| E01-REQ-18 | 10 minutes of walk, strafe, sprint, jump, fall and stairs | 0 corrections; no difference felt from the original | Person with a real client |
| E01-REQ-19 | Run into walls, corners and fences at several angles | The player slides or stops with no correction | Integration test on a synthetic world, then a real client |
| E01-REQ-20 | Simulated client reports a position 100 units away | The server position stays; the client receives the correction | Integration test |
| E01-REQ-21 | Same case | One log line with slot number, distance and count | Integration test |
| E01-REQ-55 | The same predefined inputs, run twice | The same state after every input, both times | Integration test on a synthetic world |
| No tunnelling | Random inputs on synthetic boxes, ramps and stairs | The player never enters a solid | Unit test |
| Known movements | Predefined inputs: walk, sprint, jump and fall on a flat floor and a ramp | The final position equals the one worked out from the original game's known speeds, gravity and jump height | Unit test |

Verify: The maintainer walks, sprints and jumps through both houses and the street for 10 minutes; the log shows 0 position corrections.

## References

- parent — docs/initiative-palaestra-v1/tickets/epic-join-and-move/epic-join-and-move.md, section Requirements
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Invariants and decisions (AD-1, AD-8, AD-9, AD-10)

## Notes

- Decision (2026-12-22): the server never adopts the position that a client reports, even as a temporary step, so `INV-3` holds from the first movement.
- Decision (2026-12-23): the server never records anyone's play. Tests use predefined inputs and expected positions.
- Assumption: a position counts as corrected when an update overrides the client's own prediction. The builder states in the plan the smallest difference that triggers it.
- Assumption: speeds match a player who carries the Ballista and does not use it; see the epic's note on weapon actions.
- Check beyond the criteria (high risk): repeat the session at 20 and 125 updates per second; the result must not change with the rate.
- Decision (2026-12-23): each unit check above exists as a failing test before its code. Integration tests come with the code, in the same pull request. Both run after a `git clone`, with no manual setup and no game files.
