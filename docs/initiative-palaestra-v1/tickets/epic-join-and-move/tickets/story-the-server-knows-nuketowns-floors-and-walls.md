---
id: 3
type: story
title: "The server knows Nuketown's floors and walls"
parent: epic-join-and-move
covers: ["E01-REQ-14", "E01-REQ-15", "E01-REQ-16"]
okrs: []
invariants: ["INV-2"]
context: ["docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md"]
after: [2]
refined: true
hitl: false
risk: high
---

# The server knows Nuketown's floors and walls

## Description

The server reads the map's collision from the game files, and a command shows where a line or a standing player meets the map.

## Requirements

- **E01-REQ-14 — Map collision:** WHEN the game server starts, the game server shall read Nuketown's collision from the mounted game files.
- **E01-REQ-15 — First contact:** WHEN a person gives the map check command two points, the command shall print the first solid contact between them.
- **E01-REQ-16 — Ground under spawns:** The map check command shall report walkable ground, with room to stand, for each free-for-all spawn point.

## Invariants & Boundaries

- Binding invariants: `INV-2` (no game assets shipped)
- Binding architecture decisions: `AD-10` (crate boundaries), `AD-12` (game files read at startup, in memory only)
- Must not change: The scripts and the object list that story 2 reads.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-14 | Real installation | Startup log gives the count of collision shapes; it is not zero | Functional test with game files |
| E01-REQ-15 | Two points across a house wall; two points in open air | First contact with position and surface direction; then `no contact` | Functional test with game files |
| E01-REQ-16 | All free-for-all spawn points | Each one reports ground below and room to stand | Functional test with game files |
| Shapes | Synthetic box, slope, step and corner | Contact points match hand-computed values | Unit test |
| Reader | A small collision file written by the test helpers; then a damaged one | The shapes that were written; then an error, never a crash | Unit test |

Verify: The map check command finds ground and standing room under every free-for-all spawn point, and stops a line at a known wall.

## References

- parent — docs/initiative-palaestra-v1/tickets/epic-join-and-move/epic-join-and-move.md, section Requirements
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Invariants and decisions (AD-10, AD-12)

## Notes

- Assumption: the map data can only be reached by reading the entries stored before it in the same file. This makes the story larger than story 2; check it first.
- Decision (2026-12-22): the check command prints results only. It never exports the map, so AD-12 holds for tools too.
- Check beyond the criteria (high risk): in story 4, the maintainer walks along every wall of one house; a hole or an invisible wall reopens this story.
- Decision (2026-12-22): test first. Each unit and integration check above exists as a failing test before the code that makes it pass. Neither needs a container, an external service or game files.
