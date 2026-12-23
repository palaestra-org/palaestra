---
id: 9
type: story
title: "A player crouches, lies prone, dives and climbs"
parent: epic-join-and-move
covers: ["E01-REQ-42", "E01-REQ-43"]
okrs: ["OKR-2"]
invariants: ["INV-1", "INV-3"]
context: ["docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md"]
after: [5]
refined: true
hitl: true
risk: medium
---

# A player crouches, lies prone, dives and climbs

## Description

The remaining movements of the original game work without a correction, and the other player sees them. The maintainer judges the feel.

## Requirements

- **E01-REQ-42 (OKR-2) — Other movements:** WHILE a player crouches, lies prone, dives or climbs over an obstacle, the game server shall compute the position that the client predicted.
- **E01-REQ-43 — No room to stand:** IF a player asks to stand where the map leaves no room, THEN the game server shall keep the lower stance.

## Invariants & Boundaries

- Binding invariants: `INV-1` (bit-exact client compatibility), `INV-3` (server authority)
- Binding architecture decisions: `AD-8` (three clocks), `AD-9` (one thread owns the world), `AD-10` (crate boundaries)
- Must not change: Walking, sprinting and jumping results of story 4.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-42 | Crouch, prone, dive, climb through windows and over fences, ladder if the map has one | 0 corrections; no difference felt from the original | Integration test on a synthetic world, then a real client |
| E01-REQ-43 | Stand up under a low obstacle | The player stays low until there is room; 0 corrections | Integration test on a synthetic world, then a real client |
| Seen by others | A second client watches each movement | The right stance and animation | Integration test, then a real client |
| Known stances | Predefined inputs: each stance and climb on synthetic obstacles | The final position equals the one worked out from the original game's known values | Unit test |

Verify: The maintainer spends 10 minutes crouching, lying prone, diving and climbing through windows with 0 corrections; a second client sees each stance.

## References

- parent — docs/initiative-palaestra-v1/tickets/epic-join-and-move/epic-join-and-move.md, section Requirements
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Invariants and decisions (AD-8, AD-9, AD-10)

## Notes

- Decision (2026-12-22): fall damage belongs to E02, with health and death.
- Decision (2026-12-23): each unit check above exists as a failing test before its code. Integration tests come with the code, in the same pull request. Both run after a `git clone`, with no manual setup and no game files.
