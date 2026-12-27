---
type: initiative
title: "Palaestra V1: a private Ballista free-for-all that friends play and anyone can host"
okrs: ["OKR-1", "OKR-2", "OKR-3", "OKR-4", "OKR-5"]
sources: ["docs/initiative-palaestra-v1/prd-palaestra-v1/prd-palaestra-v1.md"]
companions: ["docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md", "docs/initiative-palaestra-v1/ux-system-palaestra-v1/ux-system-palaestra-v1.md"]
after: []
risk: high
---

# Palaestra V1

## Description

Palaestra V1 is an independent server that existing clients can join, for one use: a private Ballista free-for-all on Nuketown, with less delay and a web interface. This ticket is the root of the ticket tree. The PRD holds the full text, and the architecture spine holds the technical decisions.

## Outcome

A group of friends plays a whole evening on Palaestra without a problem, and a stranger who owns the game installs it from the documentation alone.

## OKRs

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Children |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-1 | Clean matches: Consecutive full matches with no crash, no unexpected disconnect, no bug that interrupts play, and no server-caused freeze or state change without a cause that anyone noticed | — | 10 | 30 | 100 | Server logs, plus the maintainer's verdict after each match | E01, E02, E03, E04, E05 |
| OKR-2 | Game feel: Players' verdict on movement, shooting and hits; server position corrections during normal play | — | No difference reported; under 1 correction per player per hour | No difference reported; 0 corrections | — | Maintainer's verdict; correction counter in the server logs | E01, E02, E03, E04 |
| OKR-3 | Rate held: Share of network frames sent on time at the configured rate, all players connected; server-caused gaps between two updates to one player | 20 per second, fixed (original server) | 99 % at 60 per second, 0 gaps in the load test | 99.9 % at 60 per second, 0 gaps in the load test | 99.9 % at 125 per second with 18 players, 0 gaps in the load test | Server metric over each match; load test | E01, E02, E03, E05 |
| OKR-4 | Display delay: Median client display delay over the Internet | 81 ms | 60 ms or less | 48 ms or less | 39 ms or less | Same tool as the brief's rate tests | E01 |
| OKR-5 | Install from docs: A working server installed from the documentation alone | — | Succeeds, with at most 1 step not in the documentation | Succeeds with no step outside the documentation, in 30 min or less | 15 min or less | On a clean machine, an AI agent with no project context follows only the documentation, literally, and logs every step it does not cover. The documentation targets a reader who knows neither the domain nor the project and has no AI agent to install for them | E06, E07 |

## Capabilities

| ID | Capability / Workstream | Owning Children | OKRs Moved |
| --- | --- | --- | --- |
| CAP-1 | Join: Join by address, with password and slot limit | E01 | OKR-1 |
| CAP-2 | Movement and updates: Server-checked movement, updates sent at the configured rate | E01, E04 | OKR-2, OKR-3, OKR-4 |
| CAP-3 | Shooting: Ballista hits computed by the server, including wall penetration | E02, E04 | OKR-1, OKR-2 |
| CAP-4 | Match lifecycle: Start threshold, time and score limits, final score, next match | E03 | OKR-1 |
| CAP-5 | Match rules: Player classes, killcam, blocked killstreaks | E03 | OKR-1, OKR-2 |
| CAP-6 | Cheat protection: Checks on client commands, rate of fire and ammunition; fixes for known exploits | E04 | OKR-1, OKR-2 |
| CAP-7 | Settings management: Match settings and server settings changed from the web interface | E05 | OKR-3 |
| CAP-8 | Server administration: The live match, restart and kick from the web interface | E05 | OKR-1 |
| CAP-9 | Accounts: Administrator created at first visit; one account per person | E06 | OKR-5 |
| CAP-10 | Change history: Who changed what, and when | E06 | — |
| CAP-11 | Hosting: Docker images, converted game files mounted, installation documentation | E07 | OKR-5 |

## Invariants

- **INV-1 — Bit-exact client compatibility:** The server shall send only messages that the unmodified Plutonium client accepts, bit for bit.
- **INV-2 — No game assets shipped:** Palaestra shall not bundle or distribute game scripts, fastfiles, clip maps or other game assets.
- **INV-3 — Server authority:** IF a client reports a position, hit or game state that differs from the server simulation, THEN the server shall keep its own result.
- **INV-4 — Private server:** The server shall not register with the Plutonium server list.
- **INV-5 — Player profile untouched:** The server shall not send stats commands to the client.
- **INV-6 — Settings without files:** The web interface shall change every V1 setting without a file edit or a manual container restart.
- **INV-7 — Change history:** WHEN an account changes a setting or runs an administration action, the web interface shall record the account, the change and the time.
- **INV-8 — Settings apply at the next match:** IF the host changes a match setting, the update rate or the slots mid-match, THEN the server shall apply it next match.

## Done when

- OKR-1 to OKR-5 each reach at least their Passable band, graded by the maintainer.
- A group plays an evening of consecutive matches with settings changed from the web interface (`INV-6`, `INV-8`).
- An agent with no project context installs a working server from the documentation alone (OKR-5).

## Boundaries

- Non-goal: killstreaks, other weapons, maps and modes, bots, statistics, bans, account permissions and public listing. The PRD's Later list is complete.
- Touch point: Plutonium client — frozen, outside the project; owner: E01.
- Touch point: converted game files, prepared by the host from their own installation — read-only; owner: E01, then E07 for their documentation.

## References

- prd — docs/initiative-palaestra-v1/prd-palaestra-v1/prd-palaestra-v1.md, section Epic map
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Capability map
- design — docs/initiative-palaestra-v1/ux-system-palaestra-v1/ux-system-palaestra-v1.md, for every screen of E05 and E06

## Notes

- Decision (2026-12-22): the epics, their order and their needs come from the PRD's epic map without change.
- Decision (2026-12-22): only E01 has a ticket and stories. Each later epic gets its ticket when it is prepared, so this tree does not repeat the PRD.
