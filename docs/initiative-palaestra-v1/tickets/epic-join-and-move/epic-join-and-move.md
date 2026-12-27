---
type: epic
title: "Join and move"
parent: initiative-palaestra-v1
covers: ["CAP-1", "CAP-2"]
okrs: ["OKR-1", "OKR-2", "OKR-3", "OKR-4"]
invariants: ["INV-1", "INV-2", "INV-3", "INV-4", "INV-5", "INV-8"]
sources: ["docs/initiative-palaestra-v1/prd-palaestra-v1/prd-palaestra-v1.md", "docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md"]
companions: ["docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md"]
after: []
refined: true
risk: high
---

# Join and move

## Description

Two Plutonium clients join the server by address, see each other and move; the server checks movement and sends updates at the configured rate. This epic also builds the technical foundations of the game server, each one inside a story that a person can check.

## Outcome

Two friends move around Nuketown together at 60 updates per second, with less display delay than on the original server and no position correction.

## OKRs

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-1 | Clean matches: Consecutive full matches with no crash, no unexpected disconnect, no bug that interrupts play, and no server-caused freeze or state change without a cause that anyone noticed | — | 10 | 30 | 100 | Server logs, plus the maintainer's verdict after each match | S10, S11 |
| OKR-2 | Game feel: Players' verdict on movement, shooting and hits; server position corrections during normal play | — | No difference reported; under 1 correction per player per hour | No difference reported; 0 corrections | — | Maintainer's verdict; correction counter in the server logs | S4, S9, S10 |
| OKR-3 | Rate held: Share of network frames sent on time at the configured rate, all players connected; server-caused gaps between two updates to one player | 20 per second, fixed (original server) | 99 % at 60 per second, 0 gaps in the load test | 99.9 % at 60 per second, 0 gaps in the load test | 99.9 % at 125 per second with 18 players, 0 gaps in the load test | Server metric over each match; load test | S1, S5, S10, S11 |
| OKR-4 | Display delay: Median client display delay over the Internet | 81 ms | 60 ms or less | 48 ms or less | 39 ms or less | Same tool as the brief's rate tests | S10 |

## Invariants

- **INV-1 — Bit-exact client compatibility:** The server shall send only messages that the unmodified Plutonium client accepts, bit for bit.
- **INV-2 — No game assets shipped:** Palaestra shall not bundle or distribute game scripts, fastfiles, clip maps or other game assets.
- **INV-3 — Server authority:** IF a client reports a position, hit or game state that differs from the server simulation, THEN the server shall keep its own result.
- **INV-4 — Private server:** The server shall not register with the Plutonium server list.
- **INV-5 — Player profile untouched:** The server shall not send stats commands to the client.
- **INV-8 — Settings apply at the next match:** IF the host changes a match setting, the update rate or the slots mid-match, THEN the server shall apply it next match.

## Requirements

- **E01-REQ-01 — Join by address:** WHEN an unmodified Plutonium client connects to the server address, the game server shall bring the player onto Nuketown.
- **E01-REQ-02 — Stay connected:** WHILE a client keeps answering, the game server shall send updates that this client accepts and acknowledges.
- **E01-REQ-03 (OKR-3) — Send times:** The game server shall compute the time of each update from a fixed origin and the configured update rate.
- **E01-REQ-04 — Delta baseline:** The game server shall build each delta on an update that the client acknowledged, at most 15 messages old.
- **E01-REQ-05 — No usable baseline:** IF no acknowledged update is at most 15 messages old, THEN the game server shall send a full update.
- **E01-REQ-06 — Unknown field tables:** IF the client's checksum matches no known field tables, THEN the game server shall refuse the client with a message that names the cause.
- **E01-REQ-07 — Lost client:** IF a client sends nothing for 30 seconds, THEN the game server shall remove its player and free the slot.
- **E01-REQ-08 — Undecodable packet:** IF the game server cannot decode a packet, THEN the game server shall drop the packet and keep every connection open.
- **E01-REQ-09 — Simulated client:** The simulated client shall join the game server, acknowledge its updates and leave, without a game installation.
- **E01-REQ-10 — Scripts and map objects read:** WHEN the game server starts, the game server shall read the free-for-all and Nuketown scripts and the map's object list from the converted game files.
- **E01-REQ-11 — Script report:** WHEN the scripts are read, the game server shall log the number of scripts, functions and functions it cannot decode.
- **E01-REQ-12 — No asset on disk:** The game server shall write no extracted game asset to disk.
- **E01-REQ-13 — Bad game files:** IF a required converted game file is missing or unreadable, THEN the game server shall keep running and log an error that names the file.
- **E01-REQ-14 — Map collision:** WHEN the game server starts, the game server shall read Nuketown's collision from the converted game files.
- **E01-REQ-15 — First contact:** WHEN the simulation checks a line between two points, the game server shall find the first solid contact and its surface direction.
- **E01-REQ-16 — Ground under spawns:** WHEN the map is read, the game server shall log the number of free-for-all spawn points without walkable ground or room to stand.
- **E01-REQ-17 — Input applied on arrival:** WHEN a player input arrives, the game server shall apply its movement before it processes the next message.
- **E01-REQ-18 (OKR-2) — Same movement as the client:** WHILE a player walks, sprints, jumps or falls, the game server shall compute the position that the client predicted.
- **E01-REQ-19 — Solid map:** IF an input moves a player into a solid surface, THEN the game server shall stop or slide the player as the client does.
- **E01-REQ-20 — False position:** IF a client reports a position that differs from the simulation, THEN the game server shall keep its own position and correct the client.
- **E01-REQ-21 (OKR-2) — Correction count:** WHEN the game server corrects a position, the game server shall log the player's slot number, the distance and that player's correction count.
- **E01-REQ-22 — See the other player:** The game server shall send each player the position, view direction and movement animation of every other player the client must draw.
- **E01-REQ-23 — Arrivals and departures:** WHEN a player joins or leaves, the game server shall show the change to every connected player.
- **E01-REQ-24 — Players block each other:** IF two players move into each other, THEN the game server shall stop them as their clients do.
- **E01-REQ-25 — Original scripts run:** WHEN a match starts, the game server shall run the original, unmodified free-for-all scripts for Nuketown.
- **E01-REQ-26 — Script clock:** The game server shall run script frames at 20 per second, at every update rate.
- **E01-REQ-27 — Missing engine function:** IF a script calls an engine function that does not exist yet, THEN the game server shall log its name once and continue the script.
- **E01-REQ-28 — Script error:** IF a script thread fails or exceeds its instruction limit, THEN the game server shall stop that thread and log its script and function.
- **E01-REQ-29 — Repeatable run:** WHEN two runs receive the same inputs and random seed, the game server shall produce the same script state.
- **E01-REQ-30 — Scripted spawn:** WHEN a player picks a class, the original scripts shall spawn the player at a free-for-all spawn point.
- **E01-REQ-31 — Interface from scripts:** WHEN a script creates or changes an interface element, the game server shall send the element to the players it targets.
- **E01-REQ-32 — Hold before the match:** WHILE the scripts hold a player still, the game server shall keep the player in place without a position correction.
- **E01-REQ-33 — Moving map objects:** The game server shall advance each moving map object to the time of the update that carries it.
- **E01-REQ-34 — Settings from the command line:** WHEN the host changes the name, password, slots or update rate with the command-line client, the game server shall save the change.
- **E01-REQ-35 — Refused setting:** IF a setting change is invalid, THEN the game server shall return a typed error and keep the settings file unchanged.
- **E01-REQ-36 — No valid settings:** IF the settings file is missing or unreadable, THEN the game server shall answer gRPC and refuse players until it receives valid settings.
- **E01-REQ-37 — Next-match settings:** WHEN a match starts, the game server shall apply the saved name, slots and update rate.
- **E01-REQ-38 — New password:** WHEN the host changes the password, the game server shall require the new password from the next join.
- **E01-REQ-39 — Wrong password:** IF a player joins with a wrong password, THEN the game server shall refuse the player with a message that names the cause.
- **E01-REQ-40 — Server full:** IF every configured slot is taken, THEN the game server shall refuse the next player with a message that names the cause.
- **E01-REQ-41 — Recent refusals:** WHEN the host asks for recent refusals, the command-line client shall print the time and cause of each refusal.
- **E01-REQ-42 (OKR-2) — Other movements:** WHILE a player crouches, lies prone, dives or climbs over an obstacle, the game server shall compute the position that the client predicted.
- **E01-REQ-43 — No room to stand:** IF a player asks to stand where the map leaves no room, THEN the game server shall keep the lower stance.
- **E01-REQ-44 (OKR-1) — Match summary:** WHEN a match ends, or the game server stops during a match, the game server shall log one summary with unexpected disconnects.
- **E01-REQ-45 (OKR-3) — Rate and gaps in the summary:** The match summary shall give the share of updates sent on time, and each player's gaps above one interval + 5 ms with their cause.
- **E01-REQ-46 (OKR-2) — Corrections in the summary:** The match summary shall give the number of position corrections for each player.
- **E01-REQ-47 (OKR-4) — Display delay in the summary:** The match summary shall give the median display delay of each player.
- **E01-REQ-48 (OKR-3) — Cost in the summary:** The match summary shall give CPU, memory, and bandwidth and mean update size per player.
- **E01-REQ-49 (OKR-3) — Eighteen players:** WHILE 18 simulated clients move, the game server shall send at least 99 % of updates on time at 60 per second.
- **E01-REQ-50 (OKR-3) — Resource budget:** WHILE 18 simulated clients move at 60 updates per second, the game server shall use at most 1 vCPU and 512 MB.
- **E01-REQ-51 — Bad network:** WHEN a person sets a delay and a loss rate, the simulated client shall apply both to its traffic.
- **E01-REQ-52 — Replaceable clock:** The game server shall read time only from a clock that a test can replace.
- **E01-REQ-53 — Client history model:** IF a delta uses a baseline outside the last 16 updates, THEN the simulated client shall fail its run and name the update.
- **E01-REQ-54 (OKR-3) — First load measurement:** WHILE 18 simulated clients stand in the still world, the game server shall report updates sent on time, CPU and memory.
- **E01-REQ-55 — Repeatable movement:** WHEN two runs receive the same inputs, the game server shall produce the same world state after every input.
- **E01-REQ-56 — No game files:** IF a required converted game file is missing or unreadable, THEN the game server shall answer gRPC, report the file and refuse players.
- **E01-REQ-57 (OKR-3) — Load with moving players:** WHILE 18 simulated clients move and see each other, the game server shall report updates sent on time, CPU and memory.
- **E01-REQ-58 — Checks on pull requests:** WHEN a pull request to `main` is opened or updated, the pipeline shall run the checks of the areas it touches and report one result on it.
- **E01-REQ-59 — Failed check:** IF the format, lint, build or a test fails, THEN the pipeline shall fail the pull request's check and name the failed step.
- **E01-REQ-60 — Self-contained tests:** The unit and integration tests shall pass after a `git clone` with the documented tools only, start by themselves every service they need, and need no game files.
- **E01-REQ-61 — Same checks locally:** One documented command shall run the same checks on a contributor's machine as the pipeline.
- **E01-REQ-62 (OKR-3) — No server-caused gap:** WHILE 18 simulated clients move, the game server shall cause no gap above one interval + 5 ms between two updates to one client.
- **E01-REQ-63 (OKR-1) — Coherent game:** IF a simulated client decodes a state that a coherence check forbids, THEN the simulated client shall fail its run and name the update and the check.

## Story Coverage Matrix

| Story | Chunky Vertical Slice | Requirements Covered | Binding Invariants | OKRs Moved |
| --- | --- | --- | --- | --- |
| **S12** | Every pull request runs the server's tests | E01-REQ-58, E01-REQ-59, E01-REQ-60, E01-REQ-61 | INV-2 | — |
| **S1** | A player joins and stands on Nuketown | E01-REQ-01, E01-REQ-02, E01-REQ-03, E01-REQ-04, E01-REQ-05, E01-REQ-06, E01-REQ-07, E01-REQ-08, E01-REQ-09, E01-REQ-52, E01-REQ-53, E01-REQ-54 | INV-1, INV-2, INV-4, INV-5 | OKR-3 |
| **S2** | The server reads the original scripts from the host's game files | E01-REQ-10, E01-REQ-11, E01-REQ-12, E01-REQ-13 | INV-2 | — |
| **S3** | The server knows Nuketown's floors and walls | E01-REQ-14, E01-REQ-15, E01-REQ-16 | INV-2 | — |
| **S4** | A player walks, sprints and jumps without being pulled back | E01-REQ-17, E01-REQ-18, E01-REQ-19, E01-REQ-20, E01-REQ-21, E01-REQ-55 | INV-1, INV-3 | OKR-2 |
| **S5** | Two players see each other move | E01-REQ-22, E01-REQ-23, E01-REQ-24, E01-REQ-57 | INV-1, INV-3 | OKR-3 |
| **S6** | The original free-for-all scripts run on the server | E01-REQ-25, E01-REQ-26, E01-REQ-27, E01-REQ-28, E01-REQ-29 | INV-2, INV-5 | — |
| **S7** | The original scripts bring players into the match | E01-REQ-30, E01-REQ-31, E01-REQ-32, E01-REQ-33 | INV-1, INV-2, INV-3, INV-5 | — |
| **S8** | The host sets up the server from the command line | E01-REQ-34, E01-REQ-35, E01-REQ-36, E01-REQ-37, E01-REQ-38, E01-REQ-39, E01-REQ-40, E01-REQ-41, E01-REQ-56 | INV-4, INV-8 | — |
| **S9** | A player crouches, lies prone, dives and climbs | E01-REQ-42, E01-REQ-43 | INV-1, INV-3 | OKR-2 |
| **S10** | Each match leaves a measured summary | E01-REQ-44, E01-REQ-45, E01-REQ-46, E01-REQ-47, E01-REQ-48 | — | OKR-1, OKR-2, OKR-3, OKR-4 |
| **S11** | Eighteen simulated players hold 60 updates per second | E01-REQ-49, E01-REQ-50, E01-REQ-51, E01-REQ-62, E01-REQ-63 | INV-1, INV-3 | OKR-1, OKR-3 |

## Build order

Story 12 comes first and is short: it gives every later story a pipeline that runs its tests. Then the riskiest unknowns come first, in three lanes that meet in story 7. A real client reaches the map in story 1, and two players meet in story 5.

```mermaid
flowchart LR
    S12[12 Test pipeline] --> S1[1 Join and stand]
    S12 --> S2[2 Read scripts]
    S1 --> S4[4 Walk, sprint, jump]
    S2 --> S3[3 Read map]
    S3 --> S4 --> S5[5 See each other]
    S2 --> S6[6 Run scripts]
    S5 --> S7[7 Scripted spawn]
    S6 --> S7
    S1 --> S8[8 Settings]
    S2 --> S8
    S5 --> S9[9 Other movements]
    S5 --> S10[10 Summary]
    S7 --> S11[11 Load test]
    S8 --> S11
    S10 --> S11
```

| Moment | Stories that can run in parallel |
| --- | --- |
| Start | 12 alone |
| Story 12 done | 1 and 2 |
| Story 2 done | 3 and 6, with 1 |
| Stories 1 and 2 done | 8, with any later story except 11 |
| Stories 1 and 3 done | 4, with 6 and 8 |
| Story 5 done | 7 (once 6 is done), 9 and 10, with 8 |
| Stories 7, 8 and 10 done | 11, with 9 |

## Architecture decisions by story

| Decision | Subject | Stories |
| --- | --- | --- |
| AD-1 | Delta baseline inside the client window | S1, S4, S5, S7, S11 |
| AD-2 | One gRPC service | S8 |
| AD-5 | The game server owns its settings | S8 |
| AD-6 | A history entry exists before the action | S8 |
| AD-8 | Three clocks | S1, S4, S5, S6, S7, S9, S10, S11 |
| AD-9 | One thread owns the world | S1, S4, S5, S6, S7, S8, S9, S10, S11 |
| AD-10 | Crate boundaries | S12, S1, S2, S3, S4, S5, S6, S7, S8, S9 |
| AD-11 | Field tables chosen by checksum | S1, S8 |
| AD-12 | Converted game files read at startup, in memory only | S2, S3, S8 |

## Split review

Each story was challenged from the developer's view (size, testable criteria, needs) and the architect's view (respect of the spine).

| Story | Developer's view | Architect's view |
| --- | --- | --- |
| **S12** | Half a session: one crate, one test, one pipeline file. A red then a green pull request proves it. | It creates the workspace that AD-10 describes, with no game code. The spine leaves the pipeline to the maintainer, who asked for it on 2026-12-22. |
| **S1** | The largest story, but it cannot be cut: nothing is visible before the client accepts the whole chain. The clock, the history model and the load run add little once the simulated client exists; the load run can ship last, in its own pull request. | The still world already lives in its own thread (AD-9), and the send clock is the final one (AD-8), so nothing is rewritten later. The history model checks AD-1 independently of the server's own code. |
| **S2** | Small enough for one session, and it needs no server or client. The undecoded count is a strict, cheap pass or fail. | Only `gamefiles` and the decoding part of `gsc`; neither crate learns about the network (AD-10). |
| **S3** | Kept apart from story 4: both are large, and reading the map can start while story 1 is still open. The startup log makes it verifiable alone. | File reading stays in `gamefiles`, contact tests go to `engine`; `server` passes the data between them (AD-10). |
| **S4** | The largest story after story 1. Crouch, prone, dive and climbing are cut into story 9, because walking alone already proves the approach. | Movement runs on input, not on the send clock (AD-8), and stays free of network types (AD-10). Repeatable movement relies on the single simulation thread (AD-9). |
| **S5** | Fits one session once movement works. It is the first check that needs two real clients. The load run reuses the tool of story 1. | The world gains its second player here, still in one thread (AD-9). Each client has its own baseline (AD-1). |
| **S6** | Large but self-contained, and it can be built while stories 3 to 5 progress. Running real scripts to a known point avoids a story with nothing to show. | `gsc` holds the interpreter and `engine` the engine functions (AD-10). The 20 per second clock is separate from the send clock (AD-8). |
| **S7** | This story joins the two lanes, so its risk is integration. The list of missing engine functions from story 6 bounds the work before it starts. | Scripts act on the world only through `engine` functions (AD-10), inside the simulation thread (AD-9). |
| **S8** | Independent of movement and of running scripts, so it fills any free slot after stories 1 and 2. Name, password, slots and rate share one path and stay together. | The full AD-5 behaviour is built once, here, and missing game files follow the same rule. The gRPC tasks only exchange messages with the simulation thread (AD-9), and the port is never published (AD-2). |
| **S9** | Each movement is a small, separate addition to story 4, checked the same way. | No new decision: the same movement code, on the same clock (AD-8). |
| **S10** | Kept apart from the load test: it needs real clients, and it is useful from the first two-player evening. | Covers every line of the spine's measurement table. The log format follows the spine's log convention: no password, no account checksum. |
| **S11** | Small if the simulated client grew with each story. It comes last because it needs scripts, slots and the summary; stories 1 and 5 already gave early figures. | It tests the one-thread assumption (AD-9). If the rate fails, the architect decides before E02 adds load. |

## Done when

- Two real clients move around Nuketown together at 60 updates per second with 0 position corrections (OKR-2, `INV-1`, `INV-3`).
- The match summary of a two-player Internet session shows at least 99 % of updates on time and a median display delay of 60 ms or less (OKR-3, OKR-4).
- In every load run, eighteen simulated clients get 99 % of updates on time at 60 per second, with 0 server-caused gaps and no failed coherence check, within one core and 512 MB (OKR-1, OKR-3).
- Ten sessions in a row end with no crash, no unexpected disconnect, and no server-caused freeze or state change without a cause that anyone noticed (OKR-1).
- The host sets the name, password, slots and update rate from the command line, and a wrong password is refused.

## Boundaries

- Non-goal: weapon actions (aim, fire, reload, switch), damage, death and respawn; owner: E02.
- Non-goal: start threshold setting, time and score limits, perks, equipment, killcam and next match; owner: E03.
- Non-goal: forged input timing and forged client commands, beyond a false position; owner: E04.
- Non-goal: web interface, player list, restart and kick; owner: E05.
- Non-goal: the tool that converts the game files, a script that runs it or a link to it; owner: the maintainer, before E07 (PRD, OQ-6).
- Non-goal: published Docker images and hosting documentation; owner: E07.
- Touch point: gRPC contract — created here with the server settings; extended by E03 and E05.

## References

- parent — docs/initiative-palaestra-v1/initiative-palaestra-v1.md, section Capabilities
- prd — docs/initiative-palaestra-v1/prd-palaestra-v1/prd-palaestra-v1.md, section Epic map
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Invariants and decisions

## Notes

- Decision (2026-12-22): twelve stories. The epic carries the foundations of the whole server, so it exceeds the usual one to three stories; each story still ends with a check that a person or a test can run.
- Decision (2026-12-22): story 1 does not wait for game file reading, so that a real client tests the protocol as early as possible.
- Decision (2026-12-22): stories 2, 3 and 6 have no player in them, because each one settles a large unknown while story 1 is still open. Each one ends with a log that a person can read.
- Decision (2026-12-22): story 12 creates the workspace file and the `.gitignore` entries for script dumps. Stories 1 and 2 then start together, and each one adds its crates.
- Decision (2026-12-22): stories 3 and 6 may both start the `engine` crate, 3 for contact tests and 6 for engine functions. They share no module.
- Decision (2026-12-22): stories 7 and 9 both follow story 5. Story 7 works on spawning and interface elements, story 9 on movement.
- Decision (2026-12-22): `after` lists true prerequisites only. Story 11 does not wait for story 9, because stances do not change the load.
- Decision (2026-12-22): the inputs of the [test strategy](../../../test-artifacts/test-strategy-palaestra-v1.md) are part of the stories that need them, with no separate test story. Story 12 is the exception: it adds the pipeline, not tests.
- Decision (2026-12-22): every story that changes what the server sends or accepts ends with a check by a person with the real Plutonium client: stories 1, 4, 5, 7, 8 and 9.
- Decision (2026-12-23): every automated test runs after a plain `git clone`. None needs game files, captured traffic or recorded play, and the server never records anyone's play. What needs the real scripts, map or client is checked by playing, with the server's normal logs. Committed fixtures are synthetic.
- Decision (2026-12-22): load is measured in story 1 (still world), story 5 (moving players) and story 11 (scripts and full setup). Only story 11 has a pass condition.
- Decision (2026-12-23): unit tests are written before the code, and fail for the expected reason first. Integration tests come with the code, in the same pull request. Each test protects a behaviour of ours: no test only checks a library or fills the pipeline.
- Decision (2026-12-23): two automated levels in E01. Unit tests cover one crate. Integration tests cover several crates together on one machine, with the simulated client over loopback and synthetic data.
- Decision (2026-12-23): tests are self-contained (E01-REQ-60): nobody starts or configures a service by hand. A test may start its own container with Testcontainers, as the management API's integration tests do with PostgreSQL in later epics. The game server's tests have no such need in E01.
- Decision (2026-12-27): the server reads converted game files, never the original ones (AD-12). For the checks on a normal server, the maintainer supplies the converted folder outside the repository. Automated tests use synthetic files in the same format.
- Assumption: E01 measures position corrections with no weapon action. Aiming slows the player, so a player who aims before E02 can be corrected.
- Decision (2026-12-23): during a match, the server causes no freeze and no incoherence. In a real match, a defect that nobody noticed does not make the match not clean, but it is logged and fixed. The load test stays strict. The checks of story 11 are a minimum: a bug found in play adds a test when a test can detect it. The PRD (OKR-1, OKR-3) and the spine (Measurements) hold the full rule.
