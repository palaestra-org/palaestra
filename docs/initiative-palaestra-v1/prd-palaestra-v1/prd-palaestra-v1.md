---
title: "Palaestra V1"
template: prd
label: "Initiative PRD"
version: 1.10.0
status: final
created: "2026-12-21"
updated: "2026-12-27"
sources:
  - ../../brief-palaestra-v1/brief-palaestra-v1.md
---

# Palaestra V1

## Table of Contents

- [Problem and users](#problem-and-users)
- [OKRs](#okrs)
- [Scope and non-goals](#scope-and-non-goals)
- [Invariants](#invariants)
- [Shared nouns and seams](#shared-nouns-and-seams)
- [Journeys](#journeys)
- [Capabilities Matrix](#capabilities-matrix)
- [Epic map](#epic-map)
- [Deferred decisions and risks](#deferred-decisions-and-risks)

## Problem and users

This document is for the maintainers, contributors and coding agents who build Palaestra V1. It builds on the [V1 product brief](../../brief-palaestra-v1/brief-palaestra-v1.md), which holds the full problem statement and the rate measurements.

**Problem.** A private T6 server on Linux today runs the original Windows server under Wine. That setup is heavy to configure. The original server also sends only 20 updates per second, so the client displays the world about 59 ms late on a local network and 81 ms late over the Internet (brief measurements, one player, frozen world). Players feel this delay most in sniper matches, where each duel depends on timing. House rules such as "no killstreaks" rest on trust.

**What V1 is.** A dedicated server written in Rust that Plutonium clients join, runs a private Ballista free-for-all on Nuketown at 60 updates per second by default, and is configured from a web interface. It ships as Docker images. The host supplies the game files from their own installation.

**Who it serves.**

- **The friend group (first).** They play Ballista free-for-all on Nuketown in the evening. They know how the original feels and notice a wrong jump, a missed hit or a stuttering player. Their job: join and play a whole evening.
- **Any self-hoster (then).** They own the game, can run Docker, and have never talked to the authors. Their job: install and run a private server from the documentation alone.
- **Not served by V1:** public-server operators, players who want other maps, modes or weapons, and anyone who needs moderation or statistics.

## OKRs

The maintainer grades V1 alone. Each key result has three bands: **Passable** is the floor to ship, **Good** is the target for V1, **Excellent** is the long-horizon stretch the architecture must leave room for.

**Objective 1 — An evening of play that feels like the original, with less delay.**

| ID | Measure | Today | Passable | Good | Excellent | How it is measured | Epics |
|---|---|---|---|---|---|---|---|
| **OKR-1 — Clean matches** | Consecutive full matches with no crash, no unexpected disconnect, no bug that interrupts play, and no server-caused freeze or state change without a cause that anyone noticed | — | 10 | 30 | 100 | Server logs, plus the maintainer's verdict after each match | E01, E02, E03, E04, E05 |
| **OKR-2 — Game feel** | Players' verdict on movement, shooting and hits; server position corrections during normal play | — | No difference reported; under 1 correction per player per hour | No difference reported; 0 corrections | — | Maintainer's verdict; correction counter in the server logs | E01, E02, E03, E04 |
| **OKR-3 — Rate held** | Share of network frames sent on time at the configured rate, all players connected; server-caused gaps between two updates to one player | 20 per second, fixed (original server) | 99 % at 60 per second, 0 gaps in the load test | 99.9 % at 60 per second, 0 gaps in the load test | 99.9 % at 125 per second with 18 players, 0 gaps in the load test | Server metric over each match; load test | E01, E02, E03, E05 |
| **OKR-4 — Display delay** | Median client display delay over the Internet | 81 ms | 60 ms or less | 48 ms or less | 39 ms or less | Same tool as the brief's rate tests | E01 |

**How OKR-1 and OKR-3 are graded.** During a match, the server causes no freeze and no incoherence. Causes outside the server do not count: a player's own connection, a failure of the host's machine, a power cut.

- **On time (OKR-3)** means less than 2 ms after the planned time. A skipped update counts as late. This share measures regularity, not freezes: 1 % of late updates in a row would be a 6-second freeze in a 10-minute match.
- **A gap (OKR-3)** is more than one interval + 5 ms between two updates to one player, about 22 ms at 60 per second. The load test accepts 0 server-caused gaps, in every band. Real matches count them per player, with 0 as the target.
- **A gap is not a proven visible freeze.** [ASSUMPTION: past this limit the client has nothing new to display. It comes from the brief's measurements, with one player in a frozen world.]
- **What nobody noticed (OKR-1).** A server-caused freeze or a state change without a cause makes a match not clean when someone, the maintainer included, noticed it. If nobody did, the match counts. The defect stays in the logs and is a bug to fix. The same holds for a position correction: OKR-2 counts it, with 0 as the target.
- **A state change without a cause (OKR-1)** is, for example, a player visibly thrown back, a weapon that changes by itself or a death that nothing explains. Each epic adds its own checks. A bug found in play adds a test when a test can detect it.
- **Long-term goal:** at least 99 clean matches out of 100. It is not a condition to ship V1, and 10 clean matches do not prove it.
- Nobody has measured the Palaestra server yet. If the first figures show that 0 gaps cannot be held on a healthy machine, the maintainer decides. No one loosens the rule without that decision.

**Objective 2 — An owner of the game hosts their own server without help.**

| ID | Measure | Today | Passable | Good | Excellent | How it is measured | Epics |
|---|---|---|---|---|---|---|---|
| **OKR-5 — Install from docs** | A working server installed from the documentation alone | — | Succeeds, with at most 1 step not in the documentation | Succeeds with no step outside the documentation, in 30 min or less | 15 min or less | On a clean machine, an AI agent with no project context follows only the documentation, literally, and logs every step it does not cover. The documentation targets a reader who knows neither the domain nor the project and has no AI agent to install for them | E06, E07 |

**Counter-metrics.**

- Server CPU and bandwidth per player keep **OKR-3** honest: the rate must not be held by spending without limit.
- False positives from cheat checks keep **OKR-2** honest: E04 must not add position corrections to normal play.

## Scope and non-goals

**In V1** — as listed in the brief's [Scope](../../brief-palaestra-v1/brief-palaestra-v1.md#in-v1): Nuketown free-for-all from join to final score and next match; Ballista only; player classes with perks and equipment including the tomahawk; killcam (can be turned off); killstreaks blocked by the server; server-checked movement and server-computed hits, including wall penetration; cheat protection on movement, rate of fire, ammunition and client commands, with fixes for known exploits; update rate 60 per second by default, set by the host; custom-game match settings; administration (name, password, up to 18 slots, restart, kick); the live match in the web interface; accounts with one administrator and one account per person; a change history; private server joined by address; Docker images and hosting documentation. The web interface is in English.

**Later** — player progression (XP, rank, unlocks) written to the Plutonium profile, which needs Plutonium's written agreement and an explicit maintainer decision on stats commands (see INV-5); killstreaks and their setting; automatic per-player rate; account permissions; bans, incident log, cheat detection; other weapons, maps, modes and map rotation; bots; statistics; public listing; web interface in other languages.

**Never** — Palaestra never ships game assets (see INV-2).

## Invariants

- **INV-1 — Bit-exact client compatibility:** The server shall send only messages that the unmodified Plutonium client accepts, bit for bit.
- **INV-2 — No game assets shipped:** Palaestra shall not bundle or distribute game scripts, fastfiles, clip maps or other game assets.
- **INV-3 — Server authority:** IF a client reports a position, hit or game state that differs from the server simulation, THEN the server shall keep its own result.
- **INV-4 — Private server:** The server shall not register with the Plutonium server list.
- **INV-5 — Player profile untouched:** The server shall not send stats commands to the client.
- **INV-6 — Settings without files:** The web interface shall change every V1 setting without a file edit or a manual container restart.
- **INV-7 — Change history:** WHEN an account changes a setting or runs an administration action, the web interface shall record the account, the change and the time.
- **INV-8 — Settings apply at the next match:** IF the host changes a match setting, the update rate or the slots mid-match, THEN the server shall apply it next match.

## Shared nouns and seams

| Noun | What it is | Major states | Record held by |
|---|---|---|---|
| **Match** | One free-for-all game on Nuketown, from start threshold to final score | Waiting for players, in progress, ended | Game server |
| **Player** | A Plutonium client connected to the server | Connecting, alive, dead, watching the killcam, disconnected | Game server (in memory) |
| **Player class** | The loadout a player picks in their own client: perks and equipment | — | Player's client; the server reads it and does not store it |
| **Match settings** | The custom-game settings for this mode: limits, health, respawn, hardcore, killcam, start threshold | Current, pending for the next match | Game server |
| **Server settings** | Server name, password, player slots, update rate | — | Game server |
| **Update rate** | Number of updates per second the server sends to each player | — | Server settings |
| **Account** | A person who signs in to the web interface | Administrator, member | Management API |
| **Change history entry** | One record of who changed what, and when | — | Management API |
| **Game files** | Scripts, fastfiles and clip maps from the host's own installation | Original | Host; the server never reads them |
| **Converted game files** | One folder with the scripts, the map's object list and the map's collision, prepared once by the host from their own game files with a separate tool | Mounted, read | Host's machine (mounted volume) |

```mermaid
flowchart LR
    Client[Plutonium client] <-->|game protocol, frozen| Server[Game server]
    Game[Host's game installation] -->|separate tool, run once| Files[Converted game files]
    Files -->|mounted volume, read at startup| Server
    Server <-->|server-API contract| API[Management API]
    Web[Web interface] <-->|HTTP| API
```

The game server owns Match settings and Server settings, so it starts and runs without the management API. The management API reads and changes them through the server-API contract.

V1 has no seam with Plutonium's services: a private server needs no Plutonium server key. The key matters only for public listing, which is out of V1.

| Seam | What crosses | Owner of the other side |
|---|---|---|
| Plutonium client | Game protocol: connection, player input, updates | Plutonium (frozen, outside the project) |
| Converted game files | Game scripts, map object list, map collision, read at startup | The host |
| Server-API contract (`contracts/`) | Reading and changing settings, administration actions, match state | Palaestra; shared by E01-E03 and E05-E06 |

## Journeys

- **UJ-1 — The host runs an evening.** The host opens the web interface (E06), adjusts the match settings (E05) and shares the server address. Players join (E01) and the match runs (E02, E03). When it ends, changed settings apply to the next match (E03, E05).
- **UJ-2 — A player plays a match.** A player from the group joins by address and password (E01) and picks a class (E03). They move, shoot, die, watch the killcam and respawn (E01, E02, E03). They see the final score, then the next match starts (E03).
- **UJ-3 — A self-hoster sets up a server.** A game owner unknown to the project follows the documentation, prepares and mounts their converted game files and starts the images (E07; how they get the tool is OQ-6). The first visit creates the administrator (E06), who creates one account per person (E06). From there, UJ-1 applies.

```mermaid
flowchart LR
    S[Self-hoster installs from docs - E07] --> A[First visit creates the administrator - E06]
    A --> H[Host adjusts match settings - E05]
    H --> J[Players join by address - E01]
    J --> M[Match: move, shoot, killcam, respawn - E01 E02 E03]
    M --> F[Final score - E03]
    F -->|changed settings apply| M
```

## Capabilities Matrix

| ID | Capability | Owning Epics | OKRs Moved |
|---|---|---|---|
| **CAP-1 — Join** | Join by address, with password and slot limit | E01 | OKR-1 |
| **CAP-2 — Movement and updates** | Server-checked movement, updates sent at the configured rate | E01, E04 | OKR-2, OKR-3, OKR-4 |
| **CAP-3 — Shooting** | Ballista hits computed by the server, including wall penetration | E02, E04 | OKR-1, OKR-2 |
| **CAP-4 — Match lifecycle** | Start threshold, time and score limits, final score, next match | E03 | OKR-1 |
| **CAP-5 — Match rules** | Player classes, killcam, blocked killstreaks | E03 | OKR-1, OKR-2 |
| **CAP-6 — Cheat protection** | Checks on client commands, rate of fire and ammunition; fixes for known exploits | E04 | OKR-1, OKR-2 |
| **CAP-7 — Settings management** | Match settings and server settings changed from the web interface | E05 | OKR-3 |
| **CAP-8 — Server administration** | The live match, restart and kick from the web interface | E05 | OKR-1 |
| **CAP-9 — Accounts** | Administrator created at first visit; one account per person | E06 | OKR-5 |
| **CAP-10 — Change history** | Who changed what, and when | E06 | — |
| **CAP-11 — Hosting** | Docker images, converted game files mounted, installation documentation | E07 | OKR-5 |

## Epic map

**Alpha.** The alpha covers E01 to E03: a complete free-for-all match, playable end to end. It replaces the brief's narrower alpha ("two players see each other, move and exchange shots"). E04 to E07 complete V1.

Epics stay functional. Technical foundations (converted game file reading, the GSC interpreter, the network layer) are not epics of their own: the architecture defines them, and the first stories of E01 build them.

**Order.** Epics are taken in order, or in parallel where their needs allow. An epic never starts before an epic it needs. E01 comes first: every other game epic builds on it, and it carries the technical foundations.

**Can run in parallel.** E06 can start at any time. The server-settings part of E05 can start once E01 is done, alongside E02 to E04. The maintainer decides when the time comes.

```mermaid
flowchart LR
    E01 --> E02 --> E03 --> E04
    E01 --> E05
    E03 --> E05
    E06
    E05 --> E07
    E06 --> E07
    E04 --> E07
```

### E01: Join and move

- Owns CAP-1, CAP-2.
- Delivers: two Plutonium clients join the server by address, see each other and move; the server checks movement and sends updates at the configured rate.
- Done when: two players move around Nuketown together at 60 updates per second with no position correction.
- Moves OKR-1, OKR-2, OKR-3, OKR-4.
- Needs: nothing.

### E02: Shoot and kill

- Owns CAP-3.
- Delivers: the Ballista fires, the server computes hits including wall penetration, players die and respawn.
- Done when: two players exchange shots and every kill matches what the original game would give.
- Moves OKR-1, OKR-2, OKR-3.
- Needs: E01.

### E03: Complete free-for-all match

- Owns CAP-4, CAP-5.
- Delivers: start threshold, time and score limits, player classes (perks, equipment, tomahawk), killcam, blocked killstreaks, final score and next match. Closes the alpha.
- Done when: a group plays a full match from join to final score, and the next match starts.
- Moves OKR-1, OKR-2, OKR-3.
- Needs: E02.

### E04: Cheat hardening

- Owns CAP-6; hardens CAP-2 and CAP-3.
- Delivers: checks on client commands, rate of fire and ammunition; fixes for the known game exploits.
- Done when: each known exploit and each forged command fails against the server without adding position corrections to normal play.
- Moves OKR-1, OKR-2.
- Needs: E03.

### E05: Web administration

- Owns CAP-7, CAP-8.
- Delivers: match settings and server settings changed from the web interface, applied at the next match; the live match, with its players, scores and time; server restart and kick.
- Done when: the host changes every V1 setting from the web interface and sees it applied at the next match, with no file edit.
- Moves OKR-1, OKR-3.
- Needs: E01 for server settings, E03 for match settings.

Saved for this epic:
- The live match shows the current match only. It stores nothing: statistics stay out of V1.
- Password change during a match: the server checks the password only at join, so connected players stay and only new players need the new password.
- Recent players refused because their client is not supported: the web interface shows them.
- Kick should cost little: bring the player list up to the web interface. This is the maintainer's estimate from domain knowledge, not verified; unknowns may appear.

### E06: Accounts and change history

- Owns CAP-9, CAP-10.
- Delivers: the first visit creates the administrator, who creates one account per person; a history records who changed what, and when.
- Done when: the administrator creates an account, that account changes a setting, and the history shows the change with its author and time.
- Moves OKR-5.
- Needs: nothing to start; E05 for the actions it records.

### E07: Hosting

- Owns CAP-11.
- Delivers: Docker images, converted game files mounted from the host's machine, and documentation an outsider can install from.
- Done when: OKR-5 reaches Passable.
- Moves OKR-5.
- Needs: E04, E05, E06 for the final images and documentation.

## Deferred decisions and risks

| ID | Decision or question | Settled by | Needed by |
|---|---|---|---|
| **OQ-1 — Rate rules** | Do Plutonium's rules allow a third-party server running above 20 updates per second? | Maintainer | Before any public release |
| **OQ-2 — Update cost** | How large is an update in a live 18-player match, and what does it cost in bandwidth and server CPU? | E01, measured during the alpha | Before the 60 per second default is final |
| **OQ-3 — Rate under real conditions** | How does the rate hold for real players at 50 to 150 ms of ping, with packet loss? | E01, measured during the alpha | Before automatic per-player rate is planned |
| **OQ-4 — Player progression** | Should matches write XP, rank and unlocks to the Plutonium profile, and through which stats commands? Only with Plutonium's written agreement. | Maintainer | Before a version after V1 plans progression |
| **OQ-5 — Display delay bands** | Do the OKR-4 bands, taken from one player in a frozen world, still hold with field data from real matches? Revise them if they cannot. | Maintainer | After the alpha |
| **OQ-6 — Conversion tool** | How does a host get the tool that converts their game files? UJ-3 and OKR-5 depend on it: without the tool, a host unknown to the project cannot install a server. | Maintainer | Before E07 is sliced |

**Working agreement for story slicing.** The Product Owner (Sofia), the developer (Amelia) and the architect (Winston) slice each epic into stories together, so that the stories and the build do not drift apart.

**Risks to the whole.**

| Risk | What is done |
|---|---|
| A Plutonium update changes what the client expects and breaks INV-1 | Follow Plutonium updates (brief, Not to forget) |
| The client keeps only the last 16 updates: an update built on an older one fails | Architecture decision before E01 stories (brief, notes for the architecture) |
| An 18-player load test has never run | Load test during the alpha, feeding OQ-2 |
