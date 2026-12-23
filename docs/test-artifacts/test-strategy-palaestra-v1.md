---
title: "Palaestra V1 — Test Strategy"
template: test-design-system
label: "Test Strategy"
version: 2.1.0
status: draft
created: "2026-12-22"
updated: "2026-12-23"
sources:
  - ../initiative-palaestra-v1/prd-palaestra-v1/prd-palaestra-v1.md
  - ../initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md
  - ../initiative-palaestra-v1/tickets/epic-join-and-move/epic-join-and-move.md
---

# Palaestra V1 — Test Strategy

For whoever builds or slices a V1 story. It says which test proves what, where it runs, and what stays with a person. Tickets hold the exact cases.

- [Four rules](#four-rules)
- [Test levels](#test-levels)
- [When to write the test](#when-to-write-the-test)
- [Game server](#game-server)
- [Management API, web interface and contracts](#management-api-web-interface-and-contracts)
- [Load](#load)
- [What people do by hand](#what-people-do-by-hand)
- [Where to test hardest](#where-to-test-hardest)
- [Forbidden material](#forbidden-material)
- [Tools](#tools)
- [Assumptions and open points](#assumptions-and-open-points)

## Four rules

1. **Each test protects a behaviour of ours.** Its name says which one. If no mistake of ours could make it fail, do not write it. So: no unit test on a repository, no mock of Prisma, no test of what a library does.
2. **Our own code cannot prove compatibility.** A codec, a test vector and a simulated client written from the same reading of the format share the same mistakes. Proof comes from outside: bytes made by the original server, or the reactions of the real client.
3. **Let the server judge, not the eye.** The real client drops an update it refuses without an error, and the player may see nothing. The server can count it.
4. **Ask a person once, then automate.** What a person shows by hand becomes a recording (open point) or an expected value that later runs check alone.

## Test levels

| Level | Covers | May use | Runs |
|---|---|---|---|
| **Unit** | One crate, service or component | Nothing outside the process | Every pull request, and locally |
| **Integration, game server** | Several crates together, synthetic data | The machine's own loopback. No container, no game files | Every pull request, and locally |
| **Integration, API** | The running API with its database | A real PostgreSQL 18 started by Testcontainers | Every pull request that touches `api/` or `contracts/`, and locally with a container engine |
| **Integration, web** | Whole screens with a fake API | Nothing outside the process | Every pull request that touches `webapp/` or `contracts/`, and locally |
| **Functional, web side** | The whole product: API, PostgreSQL, web interface and the real game server, started without game files (AD-12) | The Compose files | Every pull request that touches `api/`, `webapp/`, `contracts/` or `server/crates/control` |
| **Functional, game side** | The server with the real scripts and map | The contributor's own game files | On a contributor's machine only. By hand or automated: open point |
| **Load** | Rate and cost with 18 players | Game files, a quiet machine | On the maintainer's machine only |
| **Person** | What no program can judge | A real client | At the end of the stories that name it |

- The pipeline opens E01, before any game code. The API and the web interface add their checks in their first story.
- If the game side is automated, its tests are ordinary Rust tests in one place, named `local_*` and ignored by default. One command runs them, with the installation path in `PALAESTRA_GAME_FILES`. Without the path, that command fails; it never reports a pass.
- Shared machines have uneven speed, so no pipeline test asserts real time. Code reads time from a clock that tests replace.

## When to write the test

- **Unit tests come before the code.** Write the test from the ticket's criterion and see it fail for the expected reason. Then write the smallest code that passes, and clean up.
- **Integration tests come with the code**, before or during, in the same pull request.

Three rules keep this honest when an agent writes both sides:

- **Name the source of each expected value**: format, original behaviour, invariant or ticket. "What the code returned" is not a source.
- **Never change an expected value or a tolerance to turn a test green** without saying why in the pull request.
- **Explore first when nobody knows the answer**, such as what the client requires at join. Throw that code away, then start again.

## Game server

| What to prove | How | Level |
|---|---|---|
| **We write the format as the original does** (INV-1) | Compare our bytes with the original's (see [local captures](#two-ideas-in-plain-words); open point) | Functional, game side |
| Encoders and decoders agree, and random bytes never crash a decoder | Generated cases over every field of every table | Unit |
| Each delta uses a baseline the client still holds (AD-1) | A model of the client's 16-update history, with loss, reordering and late answers | Integration |
| **The real client accepts our updates** (INV-1) | The acceptance session below | Person, judged by the server |
| Movement follows the known rules, and nobody enters a wall | Synthetic floors, ramps and stairs; generated inputs | Unit |
| **Movement matches the original** (OKR-2) | Corrections counted in the acceptance session; replay of that session (see [below](#two-ideas-in-plain-words); open point) | Person, then functional, game side |
| The server ignores a false position or hit (INV-3) | A simulated client that lies | Integration |
| The interpreter runs the language correctly | Small programs written for the tests, one per instruction and rule | Unit |
| The original scripts run | Match start to waiting for players; 0 stopped threads; the list of missing engine functions only gets shorter | Functional, game side |
| Hits and wall penetration match the original (E02) | Table of expected results, filled once from the original (see [by hand](#what-people-do-by-hand)) | Functional, game side |
| Same inputs, same match (AD-9) | Run the same synthetic inputs twice, compare the state after each one | Integration |
| Settings survive a crash and apply at the right time (AD-5, INV-8) | Kill the server while it saves; change settings during a match | Integration |
| No stats command, no contact with Plutonium's list (INV-5, INV-4) | List every outgoing message type; record every address the server sends to | Unit, integration |

**Acceptance session.** The client's own movement code is the original's, and it reports the position it predicted. So a session with a real client gives two measures without the original server:

- **Refused updates.** On a local network, the client acknowledges every update it accepts, as long as it sends packets at least as often as the server sends updates. The pass condition is 0 updates never acknowledged. Over the Internet, a missing acknowledgement can be a loss or a slow client, so it proves nothing there.
- **Corrections.** 0 during normal play. The server also logs the largest difference it tolerated, so that a wide tolerance cannot hide an error.

An accepted update can still show the wrong thing. The person therefore looks at what the story changed: stance, animation, text, countdown.

### Two ideas in plain words

The maintainer has not decided on either one.

**Local captures: checking our spelling against the original's.** Our server must write each message exactly as the original server did. If we misread one detail of the format, our encoder and our tests are wrong together, and everything is green. A capture is a recording of the network traffic while someone plays on the original server. The test reads those original messages, writes them again with our code, and compares. One different byte shows a mistake, and where it is. *Without it,* only the real client can reveal the mistake, one session at a time. The file stays on the contributor's machine and is never committed.

**Session replay: playing once, checking many times.** During an acceptance session, the server saves what the player pressed and where the player's client believed it was. Later, someone changes the movement code. The test feeds the same key presses to the new code and checks that the player ends up at the same places. Nobody has to play again to learn that a jump broke. *Without it,* each change to movement needs a new session by hand. The file holds no account data and stays on the machine.

## Management API, web interface and contracts

| What to prove | How | Level |
|---|---|---|
| Our own logic: validation rules, session limits, what a component shows in each state | Vitest; Testing Library for components | Unit |
| Every route: input checked, response matches its schema, refused without a session unless public (AD-14, AD-16) | HTTP requests to the running API and its real database. The test lists the routes from the API itself, so a new route cannot be forgotten | Integration |
| Sign-in, cookies, session limits, `Origin`, sign-in attempts, setup code used once, no secret in the logs (AD-14, AD-15) | HTTP requests with a replaced clock | Integration |
| A history entry exists before each action, then ends `applied` or `failed` (AD-6) | The real database, and a fake game server in the test process that accepts, refuses or disappears | Integration |
| Whole screens: loading, error, refused setting, pending for next match | The screen with a fake API whose answers pass the shared schemas | Integration |
| Rules that rest on the database: one account per name, sessions deleted with their account, history kept after it (AD-14) | The same HTTP requests. The database starts from the real migrations | Integration |
| The API and the game server understand each other | Every gRPC call against the real server | Functional, web side |
| The host's journeys (UJ-1, UJ-3) | Playwright: first administrator, new account, changed setting, history | Functional, web side |
| Accessibility, both themes | axe-core on each screen | Functional, web side |
| Screens match their approved screenshots | Playwright in one fixed browser image with fixed data. Rules and approval: the web interface design rules | Functional, web side |
| No breaking contract change | `buf` for gRPC. For the web contract, the build: both sides import one package | Pipeline check |
| Private ports stay private, restart works (AD-2, AD-7, AD-13) | The real Compose files | Functional, web side |

Keep Playwright to a handful of journeys. A rule that an integration test can prove does not get a browser test.

## Load

**The simulated client** joins Palaestra only, never the original server: that could look like an attempt to probe the anti-cheat. It must cost the server as much as a real one. After the first real session, compare packets per second and bandwidth per player in both directions, and adjust it.

| Run | Pass condition |
|---|---|
| **In the pipeline** (from the story with two moving players): 18 clients, 30 seconds, synthetic world | No crash, disconnect or unusable delta |
| **Early measurements**: still world, then moving players, 10 minutes | None. Figures close to the limits go to the architect |
| **End of E01**: 18 clients, three 10-minute runs after one warm-up | The table below |
| **E03**: same run with shots, killcam and a full match | The table below |
| **E03, overnight**: simulated matches one after the other | No crash, no disconnect, flat memory. Passes before friends are invited to count matches for OKR-1 |

| Measure at 60 updates per second | Pass condition |
|---|---|
| Updates sent on time | Median of the runs at 99 % or more (Passable), 99.9 % (Good) |
| **Longest gap between two updates to one player** | 50 ms or less |
| Corrections, unusable deltas, disconnects | 0 |
| Cost | Within 1 vCPU and 512 MB |

Runs at 125 per second, and with delay and loss, are recorded with no pass condition beyond 0 unusable deltas. The clients run on other processor cores than the server.

**What "on time" means.** An update is on time when it leaves less than **2 ms** after its planned time. The share counts every *planned* update, so a skipped one is late.

- *Why 2 ms:* the client displays the world one interval plus 5 ms behind the server. Those 5 ms absorb every delay on the way. The server may use 2 and leaves 3 to the network.
- *Why the longest gap too:* a share hides freezes. A 6-second freeze in a 10-minute match still scores 99 %. 50 ms is the original server's normal interval, so Palaestra never does worse than the original.

**Display delay (OKR-4)** needs a real client: the match summary gives it, and the brief's tool checks that figure once.

**Comparison with the original server.** Once, at the end of the alpha: during an evening on the original server, record the CPU and memory of all its processes, Wine included. Compare them with the 18-client run on the same machine, under the same limits. State both player counts; never extrapolate.

## What people do by hand

| What | When | What it leaves behind |
|---|---|---|
| **Acceptance session** with a real client, two when players see each other | End of each story that changes what the server sends or accepts; one short join after a Plutonium update that changes the client | The server's counts; a recording, if replay is kept |
| **Shot list** on the original server: chosen walls, distances and angles, two clients | Once, in E02 | Expected values for the hit tests |
| **Resource comparison** | Once, end of the alpha | One table |
| **Load runs**, one command | At the moments listed above | Figures in the pull request |
| **Screenshot approval** | When a screen changes | The approved image |
| **Play evenings** | From E03 | One line per evening |

**Play evenings** settle OKR-1 and OKR-2. The match summaries already hold the counts, so the maintainer writes one line: date, build, number of matches, clean streak, and what players said. No player names. The question to players is open, "did anything feel different from the original?", because "was it fine?" gets a yes. Lines go to `docs/test-artifacts/play-log.md`, several evenings in one pull request.

A bug found in play becomes a failing test before its fix, whenever a test can show it.

**OKR-5** keeps the PRD's own measure: an agent with no context installs from the documentation on a clean machine.

## Where to test hardest

| # | What could sink V1 | Protects | Main answer |
|---|---|---|---|
| 1 | The client refuses or misreads what we send | INV-1, OKR-1 | Acceptance sessions; local captures, if kept |
| 2 | Movement differs, so players are pulled back | OKR-2 | Acceptance sessions; their replay, if kept |
| 3 | Original scripts run almost correctly | OKR-1, OKR-2 | One program per language rule; the list of missing functions |
| 4 | One thread cannot hold 18 players (AD-9) | OKR-3 | Load measured from the first story, not at the end |
| 5 | Hits differ from the original | OKR-2 | Shot list |
| 6 | Cheat checks punish honest players (E04) | OKR-2 | Each forged command has an honest twin that must pass; 0 corrections in every acceptance session |
| 7 | A stranger controls the server from the web | INV-7, AD-14, AD-15 | Tests over every route |
| 8 | A game file or capture is published | INV-2 | Next section |

There is no coverage percentage. Two lists do the job: fields never sent in an acceptance session, and engine functions still missing.

## Forbidden material

- Committed test data is synthetic, built by test helpers with invented values.
- Captures, recordings of real sessions (if either is kept) and anything read from game files stay in `server/local-fixtures/`, which git ignores.
- The pipeline never receives game files or keys.
- Test output gives counts and names, never script text or asset bytes.
- A pipeline check refuses forbidden file types. `.gitignore` alone does not stop a forced add.

## Tools

Vitest, Playwright and buf are already in the spine's stack; Rust tests use `cargo test`. Additions, checked on npm and crates.io on 2026-12-22 and 23:

| Tool | Why |
|---|---|
| proptest 1.12 | Generated cases for codecs and movement |
| Testing Library for React 16.3, jsdom 31.3 | Component and screen tests. Supports React 19 and Node 26 |
| Testcontainers 12.2 (`testcontainers`, `@testcontainers/postgresql`) | A real PostgreSQL 18 for the API integration tests. Needs Node 22.22 or later and a container engine |
| `@axe-core/playwright` 4.14 | Accessibility |

Nothing else until a need shows. In particular: no contract-testing service (one repository, shared packages) and no snapshot library in Rust (too easy to approve without reading). A fuzzer for the decoders is worth a look in E04.

## Assumptions and open points

| Point | Current choice | Settled by |
|---|---|---|
| **Local captures**: keep them? | Proposed, not decided | Maintainer, before the first E01 join story |
| **Session replay**: keep it? | Proposed, not decided | Maintainer, before the first E01 movement story |
| **Tests with game files**: by hand in the game, or automated on the maintainer's machine? | Not decided. By hand suits what a player sees; automated suits script loading, collision and replay | Maintainer, before the first E01 story on game files |
| 2 ms and 50 ms | As reasoned above | Maintainer, after the first load figures |
| Counting refused updates through acknowledgements | Seen with one player in a still world. If a moving world breaks it, run the session at 20 updates per second | First E01 join story |
| Nest 12 with Vitest may need an extra transform for decorators | Not checked | First API story |
