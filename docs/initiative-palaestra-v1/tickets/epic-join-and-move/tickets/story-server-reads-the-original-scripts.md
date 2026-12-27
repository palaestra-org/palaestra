---
id: 2
type: story
title: "The server reads the original scripts from the host's game files"
parent: epic-join-and-move
covers: ["E01-REQ-10", "E01-REQ-11", "E01-REQ-12", "E01-REQ-13"]
okrs: []
invariants: ["INV-2"]
context: ["docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md"]
after: [12]
refined: true
hitl: false
risk: high
---

# The server reads the original scripts from the host's game files

## Description

The server opens the host's converted game files and finds every script and map object that free-for-all on Nuketown needs. It reports them at startup.

## Requirements

- **E01-REQ-10 — Scripts and map objects read:** WHEN the game server starts, the game server shall read the free-for-all and Nuketown scripts and the map's object list from the converted game files.
- **E01-REQ-11 — Script report:** WHEN the scripts are read, the game server shall log the number of scripts, functions and functions it cannot decode.
- **E01-REQ-12 — No asset on disk:** The game server shall write no extracted game asset to disk.
- **E01-REQ-13 — Bad game files:** IF a required converted game file is missing or unreadable, THEN the game server shall keep running and log an error that names the file.

## Invariants & Boundaries

- Binding invariants: `INV-2` (no game assets shipped)
- Binding architecture decisions: `AD-10` (crate boundaries), `AD-12` (converted game files read at startup, in memory only)
- Must not change: The host's converted game files: the mount is read-only.
- Must not add: code that opens or decrypts the original game files, or the converter, which belongs to E07 (AD-17).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-10 | Synthetic converted files; then a server with its real game files | Every script they import and the object list are found; then no script is missing and spawn points are listed | Integration test, then the startup log of a normal server |
| E01-REQ-11 | Synthetic files with one function that cannot be decoded; then a server with its real game files | One log line with the exact counts; then an undecoded count of 0 | Integration test, then the startup log of a normal server |
| E01-REQ-12 | Server started with synthetic files in an empty temporary folder | No file exists afterwards except the settings file | Integration test |
| E01-REQ-13 | One file absent; one file cut in half | The server keeps running; the error names the file | Integration test with synthetic files |
| Reader | A small game file written by the test helpers, with two scripts and one object list | Both scripts and the object list are found | Unit test |
| Damaged data | Random bytes given to the readers | An error, never a crash | Unit test |

Verify: With a real converted folder mounted read-only, the startup log gives the number of scripts and functions read, with 0 functions it cannot decode.

## References

- parent — docs/initiative-palaestra-v1/tickets/epic-join-and-move/epic-join-and-move.md, section Requirements
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Invariants and decisions (AD-10, AD-12)

## Notes

- Decision (2026-12-27): the block of 2026-12-24 is lifted. The server reads a folder that is already converted (AD-12). Palaestra's own code still never decrypts game files; E07 adds the converter (AD-17).
- Decision (2026-12-27): this story describes the folder layout, the scripts and the object list in `contracts/game-files/`, with no game content. Before it starts, the maintainer supplies a converted folder and its format notes, outside the repository. If they are missing, stop and ask.
- Decision (2026-12-22): the map's object list is read here, not in story 3, because the scripts look for spawn points as soon as they start. Story 6 can then start without story 3.
- Assumption: the object list can be read without decoding the collision. If not, it moves to story 3, and story 6 adds 3 to its `after`.
- Decision (2026-12-22): a bad game file does not stop the server (AD-12). Story 8 adds the answer over gRPC and the refusal of players.
- Decision (2026-12-22): logs and test output give counts, never the text of a script.
- Decision (2026-12-22): once the server needs game files, the join tests of story 1 receive a synthetic world from the test helpers. The released server has no option for it.
- Check beyond the criteria (high risk): compare the list of scripts with a second installation, in another language if one is available.
- Decision (2026-12-23): each unit check above exists as a failing test before its code. Integration tests come with the code, in the same pull request. Both run after a `git clone`, with no manual setup and no game files.
