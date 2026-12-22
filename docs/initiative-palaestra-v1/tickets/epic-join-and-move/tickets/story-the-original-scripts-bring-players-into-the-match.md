---
id: 7
type: story
title: "The original scripts bring players into the match"
parent: epic-join-and-move
covers: ["E01-REQ-30", "E01-REQ-31", "E01-REQ-32", "E01-REQ-33"]
okrs: []
invariants: ["INV-1", "INV-2", "INV-3", "INV-5"]
context: ["docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md"]
after: [5, 6]
refined: true
hitl: true
risk: high
---

# The original scripts bring players into the match

## Description

A player who joins sees the class menu, picks a class, waits through the countdown and spawns where the original scripts decide. Two people check it in game.

## Requirements

- **E01-REQ-30 — Scripted spawn:** WHEN a player picks a class, the original scripts shall spawn the player at a free-for-all spawn point.
- **E01-REQ-31 — Interface from scripts:** WHEN a script creates or changes an interface element, the game server shall send the element to the players it targets.
- **E01-REQ-32 — Hold before the match:** WHILE the scripts hold a player still, the game server shall keep the player in place without a position correction.
- **E01-REQ-33 — Moving map objects:** The game server shall advance each moving map object to the time of the update that carries it.

## Invariants & Boundaries

- Binding invariants: `INV-1` (bit-exact client compatibility), `INV-2` (no game assets shipped), `INV-3` (server authority), `INV-5` (player profile untouched)
- Binding architecture decisions: `AD-1` (delta baseline inside the client window), `AD-8` (three clocks), `AD-9` (one thread owns the world), `AD-10` (crate boundaries)
- Must not change: Movement and visibility of stories 4 and 5; the fixed starting points disappear.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-30 | Two players pick a class | Each spawns at a free-for-all spawn point, not on the other | Integration test with a small test script, then real clients |
| E01-REQ-31 | Countdown before the match | Both clients show the same countdown, down to its end | Integration test with a small test script, then real clients |
| E01-REQ-32 | Movement keys held during the countdown | The player stays in place; 0 corrections | Integration test with a small test script, then real clients |
| E01-REQ-33 | Moving map object watched at 60 updates per second | Its position matches the time of each update | Integration test |
| Leave | A player leaves during the countdown | The scripts drop the player; the match continues for the other | Integration test with a small test script |
| Replay | A recorded join, countdown and spawn replayed twice | The same state after every script frame | Functional test with game files |

Verify: Two real clients join, pick a class, see the countdown and spawn at different free-for-all spawn points, then move with 0 corrections.

## References

- parent — docs/initiative-palaestra-v1/tickets/epic-join-and-move/epic-join-and-move.md, section Requirements
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Invariants and decisions (AD-1, AD-8, AD-9, AD-10)

## Notes

- Decision (2026-12-22): the class choice only has to let the player spawn. Perks, equipment and the start threshold setting belong to E03.
- Assumption: a client that joins alone may move while the scripts wait for a second player, as in the original.
- Check beyond the criteria (high risk): ten joins in a row, some during the countdown, with no stuck player.
- Decision (2026-12-22): test first. Each unit and integration check above exists as a failing test before the code that makes it pass. Neither needs a container, an external service or game files.
