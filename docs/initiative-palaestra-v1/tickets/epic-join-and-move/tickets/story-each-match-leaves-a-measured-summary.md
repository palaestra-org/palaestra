---
id: 10
type: story
title: "Each match leaves a measured summary"
parent: epic-join-and-move
covers: ["E01-REQ-44", "E01-REQ-45", "E01-REQ-46", "E01-REQ-47", "E01-REQ-48"]
okrs: ["OKR-1", "OKR-2", "OKR-3", "OKR-4"]
invariants: []
context: ["docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md"]
after: [5]
refined: true
hitl: true
risk: medium
---

# Each match leaves a measured summary

## Description

When a match ends, one log summary tells the maintainer whether the rate, corrections, display delay and cost meet the targets. The maintainer plays one session over the Internet.

## Requirements

- **E01-REQ-44 (OKR-1) — Match summary:** WHEN a match ends, or the game server stops during a match, the game server shall log one summary with unexpected disconnects.
- **E01-REQ-45 (OKR-3) — Rate and gaps in the summary:** The match summary shall give the share of updates sent on time, and each player's gaps above one interval + 5 ms with their cause.
- **E01-REQ-46 (OKR-2) — Corrections in the summary:** The match summary shall give the number of position corrections for each player.
- **E01-REQ-47 (OKR-4) — Display delay in the summary:** The match summary shall give the median display delay of each player.
- **E01-REQ-48 (OKR-3) — Cost in the summary:** The match summary shall give CPU, memory, and bandwidth and mean update size per player.

## Invariants & Boundaries

- Binding invariants: none beyond the epic's
- Binding architecture decisions: `AD-8` (three clocks), `AD-9` (one thread owns the world)
- Must not change: Send times: measuring must not delay an update. The figures of the earlier load runs stay comparable.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-44 | Server stopped during a match; one client killed before that | One summary; one unexpected disconnect | Integration test |
| E01-REQ-45 | Sending delayed on purpose for 1 % of updates | The share drops by 1 point | Integration test |
| E01-REQ-45 | Replaced clock; the server's own work holds back one update to one of two clients by 30 ms | One gap for this player, 0 for the other; cause: server; the log gives the four times of the spine | Integration test |
| E01-REQ-45 | Same delay, with the thread woken late: with stolen CPU time, then with no evidence | Cause: machine, then unknown | Integration test |
| E01-REQ-46 | Simulated client forced into 3 corrections | 3 for this player, 0 for the other | Integration test |
| E01-REQ-47 | Real client over the Internet | Median within 5 ms of the rate test tool used for the brief | Integration test with a known delay, then a real client |
| E01-REQ-48 | Two simulated clients; then a load run | Bandwidth and update size equal what the clients received; then CPU and memory within 5 % of the operating system's counters | Integration test, then command line |

Verify: After a 10-minute session with two real clients over the Internet, one summary line gives every measure of the spine, and the median display delay is 60 ms or less.

## References

- parent — docs/initiative-palaestra-v1/tickets/epic-join-and-move/epic-join-and-move.md, section Requirements
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Invariants and decisions (AD-8, AD-9)

## Notes

- Decision (2026-12-22): the summary is written at match end and at a requested stop. In E01 most matches end with a stop; E03 adds the final score and reuses the same summary.
- Decision (2026-12-23): "on time" and "gap" follow the PRD (OKR-3); the four times and the causes of a gap follow the spine (Measurements). An unknown cause is logged as a server defect.
- Assumption: 5 ms after the interval, the client has no data left. It is not a proven visible freeze. The limit follows the configured rate: about 22 ms at 60 updates per second.
- Decision (2026-12-23): the summary reports every gap, noticed or not, and the longest one. A defect that nobody noticed does not make the match not clean (PRD, OKR-1), but it is a bug to fix.
- Assumption: a crash leaves no summary. The exit code shows it, as the spine says.
- Decision (2026-12-23): each unit check above exists as a failing test before its code. Integration tests come with the code, in the same pull request. Both run after a `git clone`, with no manual setup and no game files.
