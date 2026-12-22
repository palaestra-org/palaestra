---
id: 11
type: story
title: "Eighteen simulated players hold 60 updates per second"
parent: epic-join-and-move
covers: ["E01-REQ-49", "E01-REQ-50", "E01-REQ-51"]
okrs: ["OKR-3"]
invariants: ["INV-1", "INV-3"]
context: ["docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md"]
after: [7, 8, 10]
refined: true
hitl: true
risk: high
---

# Eighteen simulated players hold 60 updates per second

## Description

Eighteen simulated clients join and move for a whole match while the server holds its rate within its resource budget. The maintainer measures the original server for comparison.

## Requirements

- **E01-REQ-49 (OKR-3) — Eighteen players:** WHILE 18 simulated clients move, the game server shall send at least 99 % of updates on time at 60 per second.
- **E01-REQ-50 (OKR-3) — Resource budget:** WHILE 18 simulated clients move at 60 updates per second, the game server shall use at most 1 vCPU and 512 MB.
- **E01-REQ-51 — Bad network:** WHEN a person sets a delay and a loss rate, the simulated client shall apply both to its traffic.

## Invariants & Boundaries

- Binding invariants: `INV-1` (bit-exact client compatibility), `INV-3` (server authority)
- Binding architecture decisions: `AD-1` (delta baseline inside the client window), `AD-8` (three clocks), `AD-9` (one thread owns the world)
- Must not change: The game server gets no special path for simulated clients.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-49 | 18 clients, 60 per second, three 10-minute runs after one warm-up | Median of at least 99 % on time, with the range; 0 corrections, disconnects and unusable deltas | Command line |
| E01-REQ-50 | Same runs, container limited to 1 vCPU and 512 MB | No throttling that lowers the share below 99 %; peak memory under the limit | Command line |
| E01-REQ-51 | 50 and 150 ms of delay, 1 % and 5 % loss | No unusable delta; the share of full updates is recorded | Command line |
| Stretch | Same run at 125 per second | Results recorded; no pass condition | Command line |
| Resource gate | Original server with the real players available, same machine; both player counts recorded | Palaestra uses less CPU and less memory | Maintainer, by hand |

Verify: One command runs 18 simulated clients for 10 minutes, three times; the match summaries show at least 99 % of updates on time, within 1 vCPU and 512 MB.

## References

- parent — docs/initiative-palaestra-v1/tickets/epic-join-and-move/epic-join-and-move.md, section Requirements
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Invariants and decisions (AD-1, AD-8, AD-9)

## Notes

- Decision (2026-12-22): simulated players only move here. The load test runs again in E03 with shots, killcam and a full match.
- Decision (2026-12-22): the maintainer adds the results to the epic's Notes, as the answer to PRD questions OQ-2 and, with real players, OQ-3.
- Assumption: 1 vCPU and 512 MB is the spine's own target, marked there as an assumption. If the run misses it, the maintainer decides whether the target moves.
- Decision (2026-12-22): simulated clients never connect to the original server. Real players load it, and the comparison records both player counts.
- Check beyond the criteria (high risk): repeat the run on the smallest server the maintainer would rent.
