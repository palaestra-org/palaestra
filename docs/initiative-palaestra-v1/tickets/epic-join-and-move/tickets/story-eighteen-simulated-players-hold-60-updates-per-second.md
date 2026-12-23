---
id: 11
type: story
title: "Eighteen simulated players hold 60 updates per second"
parent: epic-join-and-move
covers: ["E01-REQ-49", "E01-REQ-50", "E01-REQ-51", "E01-REQ-62", "E01-REQ-63"]
okrs: ["OKR-1", "OKR-3"]
invariants: ["INV-1", "INV-3"]
context: ["docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md"]
after: [7, 8, 10]
refined: true
hitl: true
risk: high
---

# Eighteen simulated players hold 60 updates per second

## Description

Eighteen simulated clients join and move for a whole match while the server holds its rate within its resource budget. The maintainer measures the original server for a first comparison.

## Requirements

- **E01-REQ-49 (OKR-3) — Eighteen players:** WHILE 18 simulated clients move, the game server shall send at least 99 % of updates on time at 60 per second.
- **E01-REQ-50 (OKR-3) — Resource budget:** WHILE 18 simulated clients move at 60 updates per second, the game server shall use at most 1 vCPU and 512 MB.
- **E01-REQ-51 — Bad network:** WHEN a person sets a delay and a loss rate, the simulated client shall apply both to its traffic.
- **E01-REQ-62 (OKR-3) — No server-caused gap:** WHILE 18 simulated clients move, the game server shall cause no gap above one interval + 5 ms between two updates to one client.
- **E01-REQ-63 (OKR-1) — Coherent game:** IF a simulated client decodes a state that a coherence check forbids, THEN the simulated client shall fail its run and name the update and the check.

## Invariants & Boundaries

- Binding invariants: `INV-1` (bit-exact client compatibility), `INV-3` (server authority)
- Binding architecture decisions: `AD-1` (delta baseline inside the client window), `AD-8` (three clocks), `AD-9` (one thread owns the world)
- Must not change: The game server gets no special path for simulated clients.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-49 | Dedicated machine, server pinned to one core, clients on other cores; 18 clients, 60 per second, three 10-minute runs after one warm-up | Every run: at least 99 % on time, 0 disconnects and 0 unusable deltas. Corrections are recorded, with no pass condition | Command line |
| E01-REQ-62 | Same runs | Every run: 0 server-caused gaps, by the FAIL and INVALID rules of the spine. The gaps seen by the clients are recorded | Command line |
| E01-REQ-63 | Same runs | Every run: no failed check (list below) | Command line |
| E01-REQ-63 | One forbidden state on purpose for each check | The run fails and names the check | Unit test |
| Decoded state | 18 clients on a synthetic world; the test holds both ends | What each client decoded equals what the server meant to send, for every update | Integration test |
| Corrections | 18 clients kept apart on an open synthetic world, clean network | 0 corrections | Integration test |
| E01-REQ-50 | Same runs | Peak memory under 512 MB, on one core | Command line |
| CPU quota | One separate run, with a quota of 1 vCPU instead of a pinned core | Share on time, throttling and gaps recorded; no pass condition | Command line |
| E01-REQ-51 | 50 and 150 ms of delay, 1 % and 5 % loss | No unusable delta; the share of full updates and the corrections are recorded | Command line |
| Stretch | Same run at 125 per second | Results recorded; no pass condition | Command line |
| First comparison | Original server with the real players available, same machine, no limit on the original; both player counts recorded | CPU and memory of both servers recorded; indicative, no pass condition | Maintainer, by hand |

Coherence checks of E01, on what each simulated client decodes:

- game time and update numbers always move forward by the expected step;
- no player moves farther than the rules allow between two updates, except at a spawn;
- on an open synthetic world, no player appears or disappears without a join or a leave;
- the held weapon never changes, and no player dies.

Verify: One command runs 18 simulated clients for 10 minutes, three times, on a dedicated machine; every run shows at least 99 % of updates on time, 0 server-caused gaps and no failed coherence check.

## References

- parent — docs/initiative-palaestra-v1/tickets/epic-join-and-move/epic-join-and-move.md, section Requirements
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Invariants and decisions (AD-1, AD-8, AD-9)

## Notes

- Decision (2026-12-22): simulated players only move here. The load test runs again in E03 with shots, killcam and a full match.
- Decision (2026-12-22): the maintainer adds the results to the epic's Notes, as the answer to PRD questions OQ-2 and, with real players, OQ-3.
- Assumption: 1 vCPU and 512 MB is the spine's own target, marked there as an assumption. If the run misses it, the maintainer decides whether the target moves.
- Decision (2026-12-22): simulated clients never connect to the original server. Real players load it, and the comparison records both player counts.
- Decision (2026-12-23): the server causes 0 gaps and 0 incoherence, and every run must pass, not the median. The checks above are a minimum.
- Decision (2026-12-23): 0 corrections is a pass condition on the synthetic world only. The simulated client has no map (E01-REQ-09), so its corrections on Nuketown prove nothing. The real client proves them, in stories 4, 5, 7 and 9.
- Decision (2026-12-23): the real comparison with the original server closes the alpha, with shots, killcam and a full match. The one made here would flatter Palaestra.
- Assumption: 0 gaps can be held on a healthy machine. Nobody has measured the server yet. If it cannot, the maintainer decides; no one loosens the rule alone.
- Assumption: a 1 vCPU quota in Docker can pause a process with several threads for tens of milliseconds, which is why it has its own run. If it causes gaps, the hosting documentation (E07) says how to avoid it.
- Assumption: the server may leave out a player that a client cannot see. The simulated client has no map to tell, so that check runs on an open synthetic world.
- Check beyond the criteria (high risk): repeat the run on the smallest server the maintainer would rent.
