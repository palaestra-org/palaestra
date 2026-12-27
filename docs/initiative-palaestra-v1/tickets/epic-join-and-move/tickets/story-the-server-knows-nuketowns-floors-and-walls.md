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

The server reads the map's collision from the converted game files, finds where a line or a standing player meets the map, and reports bad spawn points at startup.

## Requirements

- **E01-REQ-14 — Map collision:** WHEN the game server starts, the game server shall read Nuketown's collision from the converted game files.
- **E01-REQ-15 — First contact:** WHEN the simulation checks a line between two points, the game server shall find the first solid contact and its surface direction.
- **E01-REQ-16 — Ground under spawns:** WHEN the map is read, the game server shall log the number of free-for-all spawn points without walkable ground or room to stand.

## Invariants & Boundaries

- Binding invariants: `INV-2` (no game assets shipped)
- Binding architecture decisions: `AD-10` (crate boundaries), `AD-12` (converted game files read at startup, in memory only)
- Must not change: The scripts and the object list that story 2 reads.
- Must not add: code that opens or decrypts the original game files, the tool that converts them, or a link to that tool.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-14 | Synthetic collision file; then a server with its real game files | The startup log gives the exact count of shapes; then a count above zero | Integration test, then the startup log of a normal server |
| E01-REQ-15 | Two points across a synthetic wall; two points in open air | First contact with position and surface direction, equal to hand-computed values; then no contact | Unit test |
| E01-REQ-16 | One synthetic spawn point over a hole and one under a low ceiling; then a server with its real game files | Both are counted; then a count of 0 | Unit test, then the startup log of a normal server |
| Shapes | Synthetic box, slope, step and corner | Contact points match hand-computed values | Unit test |
| Reader | A small collision file written by the test helpers; then a damaged one | The shapes that were written; then an error, never a crash | Unit test |

Verify: On a server with its real game files, the startup log reports Nuketown's collision and 0 spawn points without ground or room to stand.

## References

- parent — docs/initiative-palaestra-v1/tickets/epic-join-and-move/epic-join-and-move.md, section Requirements
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Invariants and decisions (AD-10, AD-12)

## Notes

- Decision (2026-12-27): the collision comes from its own file in the converted folder (AD-12). This story adds its format to `contracts/game-files/`, with no game content. Before it starts, the maintainer supplies the file and its format notes, outside the repository. If they are missing, stop and ask.
- Decision (2026-12-23): no map check command. The startup log gives the same answer to every host, with nothing to set up. It holds counts, never map data.
- Check beyond the criteria (high risk): in story 4, the maintainer walks along every wall of one house; a hole or an invisible wall reopens this story.
- Decision (2026-12-23): each unit check above exists as a failing test before its code. Integration tests come with the code, in the same pull request. Both run after a `git clone`, with no manual setup and no game files.
