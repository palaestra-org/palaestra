---
title: "The server reads the original scripts from the host's game files"
type: feature
ticket: '2'
created: '2026-12-27'
status: in-progress
baseline_revision: '62e7a263416e843b61e04dbb301a24cb9e4899e0'
route: oneshot
route_source: pinned
risk: high
review: none
review_source: pinned
lenses_ran: []
review_loop_iteration: 0
context: ['docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md']
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

First part of the story: the map's object list and bad files. The compiled
scripts come later.

**Traces:** E01-REQ-10 (object list only), E01-REQ-12, E01-REQ-13 (library
part), INV-2

**Problem:** The server cannot read anything from the host's converted game
files, so later stories cannot find the spawn points.

**Approach:** A `gamefiles` crate that reads the object list of a converted
folder into memory, read-only, returns the objects in file order with their
keys and values, and gives a typed error that names the file when the file is
missing, unreadable or cut. `contracts/game-files/` describes the format with
an invented example.

</frozen-after-approval>

## Implementation Notes

- Short route although the change is over 100 lines with its tests: the
  format is small and the task asked for a light run.
- 2026-12-27: `gamefiles` crate, its tests (written before the code) and the
  contract written. Self-review found that CRLF line ends were accepted
  against the contract; fixed with a test case.
- 2026-12-27, architect: layout `maps/<map>/map.ents`; map names limited to
  `a-z0-9_`; one LF or none after the last `}`; a small `MapObject` type
  with access by key.
- An independent review ran afterwards. On this part, errors are now compared
  with the path as the system displays it. The object list has 13 tests.
- 2026-12-27, second part (second pull request): compiled scripts read and
  followed from a first set, with counts and missing names.
- Left to do in this story: the count of functions that cannot be decoded
  (rest of E01-REQ-11; the instructions are not described yet), and the
  startup log in the `server` binary (E01-REQ-11, E01-REQ-13 "keeps
  running").
- On the compiled scripts, the review found two defects, now corrected: the
  copies of names and texts had no limit, and a missing `scripts` folder gave
  an empty result. Tests were added where a broken reader still passed. The
  compiled scripts have 23 tests.

## Verification

**Commands** (in `server/`):
- `cargo fmt --all --check` -- expected: no difference
- `cargo clippy --workspace --all-targets --locked -- --deny warnings` -- expected: no warning
- `cargo test --workspace --locked` -- expected: all tests pass
