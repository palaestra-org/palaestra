---
title: "Palaestra V1 — Test Strategy"
template: test-design-system
label: "Test Strategy"
version: 4.0.0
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

This file is the reference. `test-strategy-palaestra-v1.html` is a shorter view to open in a browser: update both together.

- [Four rules](#four-rules)
- [What V1 must hold](#what-v1-must-hold)
- [Where to test hardest](#where-to-test-hardest)
- [Test levels](#test-levels)
- [Pipelines](#pipelines)
- [When to write the test](#when-to-write-the-test)
- [Game server](#game-server)
- [Management API, web interface and contracts](#management-api-web-interface-and-contracts)
- [Load](#load)
- [What only play proves](#what-only-play-proves)
- [Tools](#tools)
- [Assumptions and open points](#assumptions-and-open-points)

## Four rules

1. **Clone, then run.** Every automated test runs after a `git clone`, with the documented tools and a container engine, the same way for a contributor and in the pipeline. No test needs game files, a private file or a special machine. The final load figures are not a test of the suite: a person launches that measurement on a normal server.
2. **Each test protects a behaviour of ours.** Its name says which one. If no mistake of ours could make it fail, do not write it. So: no unit test on a repository, no mock of Prisma, no test of what a library does.
3. **A green suite does not prove compatibility.** Our code, our tests and our simulated client share one reading of the format, so they share its mistakes. Only the real client, the real scripts and the real map can show them, and that means playing.
4. **Let the server report, not the eye.** The real client drops an update it refuses without an error, and the player may see nothing. The server can count it.

## What V1 must hold

The game behaves correctly throughout a match.

- **During a match:** zero freeze caused by the server, and zero incoherence. Causes outside our control do not count: a player's connection, a failure of the host, a power cut.
- **Over time:** at least 99 matches out of 100 without a problem caused by the server. This is a long-term goal, not a condition to ship V1.

What must stay true in each epic:

| Epic | Always true |
|---|---|
| E01 | **What the client decodes equals what the server meant to send**, field by field. Game time and update numbers never stall or go back. No impossible movement, except at a spawn. No player appears or disappears without a cause. The held weapon never changes. Nobody dies |
| E02 | Each loss of health, death, change of weapon or ammunition has a cause |
| E03 | Score, time, class, killcam and next match stay coherent over full matches |
| E04 | Honest players are never corrected or refused |

- Most of these are integration tests of the server: the test holds both the state the server meant to send and the state the simulated client decoded. The load run repeats what a client can see alone.
- **This list is a minimum.** Each epic adds its own checks. A bug found in play adds one, whenever a test can detect it.
- E03 and E04 each get a test plan before their stories are written.

## Where to test hardest

| # | What could sink V1 | Protects | Automated tests | Left to play |
|---|---|---|---|---|
| 1 | The client refuses or misreads what we send | INV-1, OKR-1 | Catch a break from the format we know | **A wrong reading of the format** |
| 2 | Movement differs, so players are pulled back | OKR-2 | Catch a change to the known rules | **Rules we do not know, and the real map** |
| 3 | Original scripts run almost correctly | OKR-1, OKR-2 | One program per language rule | **Everything the real scripts do** |
| 4 | Hits differ from the original | OKR-2 | Known rules on synthetic walls | **The match with the original** |
| 5 | One thread cannot hold 18 players (AD-9) | OKR-3 | Load from the first story that moves players | Final figures, on a dedicated machine |
| 6 | Cheat checks punish honest players (E04) | OKR-2 | Each forged command has an honest twin that must pass | 0 corrections in every session |
| 7 | A stranger controls the server from the web | INV-7, AD-14, AD-15 | Tests over every route | Nothing |
| 8 | A game file is published | INV-2 | The refusal of forbidden files, in the local command and in the pipeline | **A file pushed without the local command, or one the check does not recognise** |

Risks 1 to 4 are the price of a suite that anyone can run: between two sessions, a regression that only shows with the real client or files goes unseen. Short and frequent sessions limit it.

Risk 8 cannot be closed. The repository is public, so a pushed file is already published when the pipeline refuses it. Only the local command, run before the push, prevents it. The check looks at the extension, the signature of known formats and the size, because a renamed file keeps its content. Script text pasted into an ordinary file still passes: reviewers look for it.

There is no coverage percentage. The list of missing engine functions, in the startup log, must only get shorter.

**Test data** is synthetic, built by test helpers with invented values. No test uses network traffic recorded from the original server. Test output and logs never show script text or asset bytes.

## Test levels

| Level | Covers | Needs |
|---|---|---|
| **Unit** | One crate, service or component | Nothing outside the process |
| **Integration, game server** | Several crates together, with the simulated client and synthetic data | Nothing beyond the machine |
| **Integration, API** | The running API with its database | A real PostgreSQL 18, started by Testcontainers |
| **Integration, web** | Whole screens with a fake API, their accessibility and their screenshots | Nothing outside the process; a fixed browser image for accessibility and screenshots |
| **End to end** | The whole product: web interface, API, PostgreSQL and the real game server, started without game files (AD-12) | The Compose files |
| **Play** | The real client on a normal server with its game files | A person |

Two terms used below:

- **Normal server:** the released server, started as for play, with the game files of the host's own installation.
- **Unusable delta:** an update built on an earlier one that the client no longer holds, so the client cannot decode it.

- One documented command per area runs the same checks locally as in the pipeline, with the refusal of forbidden files.
- Shared machines have uneven speed, so no pipeline test asserts real time. Code reads time from a clock that tests replace.

## Pipelines

A pull request runs only the checks of the areas it touches. The pipeline of the game server opens E01, before any game code.

| Changed files | Forbidden files | Server | API | Web | End to end |
|---|---|---|---|---|---|
| `server/` | Yes | Yes | | | Only for `server/crates/control` and `server/crates/server` |
| `api/` | Yes | | Yes | | Yes |
| `webapp/` | Yes | | | Yes | Yes |
| `contracts/proto/` | Yes | Yes | Yes | | Yes |
| `contracts/web-api/` | Yes | | Yes | Yes | Yes |
| `docker/` | Yes | | | | Yes |
| Root `package.json`, pnpm lock file, `pnpm-workspace.yaml` | Yes | | Yes | Yes | Yes |
| The workflow itself | Yes | Yes | Yes | Yes | Yes |
| `docs/` and Markdown files only | Yes | | | | |
| Any path not listed here | Yes | Yes | Yes | Yes | Yes |

- The refusal of forbidden files runs on every pull request: a game file can be added anywhere. See [risk 8](#where-to-test-hardest) for what it cannot do.
- Every merge to `main` runs everything, because two pull requests can each pass and break together.
- **A red `main` comes first.** Nothing else is merged until a pull request repairs it or reverts the cause.
- GitHub blocks a merge while a mandatory check has not run. So one workflow always starts, finds the areas touched, and ends with a single result. Only that result is mandatory.
- That final job runs even when an earlier job failed (`always()`). It first requires that finding the areas succeeded: otherwise every area is skipped and a broken pull request turns green. It accepts an area that was skipped because nothing touched it. It fails when an area that had to run failed or was cancelled. Without this, a failure would skip the final job, and GitHub counts a skipped job as a success.
- **End-to-end tests** run the real product started by Compose, most of them through a browser. They are slow and break easily, so they stay few, start only when the faster checks pass, and keep a trace when they fail. An unstable one is repaired or removed, never retried until green.
- There is no automated end-to-end test with the real game client. The simulated client is the closest: it joins, moves and leaves over the network, as an integration test of the server.

## When to write the test

- **Unit tests come before the code.** Write the test from the ticket's criterion and see it fail for the expected reason. Then write the smallest code that passes, and clean up.
- **Integration tests come with the code**, before or during, in the same pull request.

Three rules keep this honest when an agent writes both sides:

- **Name the source of each expected value**: format, known value of the original game, invariant or ticket. "What the code returned" is not a source.
- **Never change an expected value or a tolerance to turn a test green** without saying why in the pull request.
- **Explore first when nobody knows the answer**, such as what the client requires at join. Throw that code away, then start again.

## Game server

| What to prove | How | Level |
|---|---|---|
| Messages follow the format as we know it; random bytes never crash a decoder | Bytes worked out by hand from the format; generated cases over every field of every table | Unit |
| Each delta uses a baseline the client still holds (AD-1) | A model of the client's 16-update history, with loss, reordering and late answers | Integration |
| Movement follows the known rules, and nobody enters a wall | Predefined inputs on synthetic floors, ramps, stairs and walls, with the expected final position | Unit |
| The server ignores a false position or hit (INV-3) | A simulated client that lies | Integration |
| Game files are read correctly; damaged ones never crash the server | Small files written by the test helpers | Unit, integration |
| The interpreter runs the language correctly | Small programs written for the tests, one per instruction and rule | Unit |
| Hits, damage and wall penetration follow the known rules (E02) | Predefined shots on synthetic walls, with the expected result | Unit |
| Same inputs, same match (AD-9) | Run the same synthetic inputs twice with the same random seed, compare the state after each one | Integration |
| Settings survive a crash and apply at the right time (AD-5, INV-8) | Kill the server while it saves; change settings during a match | Integration |
| What the client decodes is what the server meant to send, and the rest of [What V1 must hold](#what-v1-must-hold) | Simulated clients move through a synthetic world; each decoded state is compared with the server's own | Integration |
| Updates leave on time; a late one is counted with its cause | A replaced clock, and delays added on purpose | Unit, integration |
| Kick, player list, and a setting that waits for the next match (INV-8) | gRPC calls to the server while simulated clients play in a synthetic world | Integration |
| No stats command, no contact with Plutonium's list (INV-5, INV-4) | List every outgoing message type; record every address the server sends to | Unit, integration |

**Where expected positions and hits come from.** A person works them out from the rules of the original game: speeds, gravity, jump height, step height, damage, wall thickness. The test names the rule and shows the calculation. A value that nobody can explain without running our code is not an expected value.

## Management API, web interface and contracts

| What to prove | How | Level |
|---|---|---|
| Our own logic: validation rules, session limits, what a component shows in each state | Vitest; Testing Library for components | Unit |
| Every route: input checked, response matches its schema, refused without a session unless public (AD-14, AD-16) | HTTP requests to the running API and its real database. The test lists the routes from the API itself, so a new route cannot be forgotten | Integration |
| Sign-in, cookies, session limits, `Origin`, sign-in attempts, setup code used once, no secret in the logs (AD-14, AD-15) | HTTP requests with a replaced clock. Expiry times come from the application, never from `now()` in PostgreSQL, which the test cannot replace | Integration |
| A history entry exists before each action, then ends `applied` or `failed` (AD-6) | The real database, and a fake game server in the test process that accepts, refuses or disappears | Integration |
| Whole screens: loading, error, refused setting, pending for next match | The screen with a fake API whose answers pass the shared schemas | Integration |
| Rules that rest on the database: one account per name, sessions deleted with their account, history kept after it (AD-14) | The same HTTP requests. The database starts from the real migrations | Integration |
| The API and the game server understand each other | Every gRPC call against the real server | End to end |
| The host's journeys (UJ-1, UJ-3) | Playwright: first administrator, new account, changed setting, history | End to end |
| Accessibility, both themes | axe-core on each screen, with a fake API and fixed data | Integration, web |
| Screens match their approved screenshots | Playwright in one fixed browser image, with a fake API and fixed data. A maintainer approves each changed screenshot | Integration, web |
| No breaking contract change | `buf` for gRPC. For the web contract, the build: both sides import one package | Pipeline check |
| Private ports stay private, restart works (AD-2, AD-7) | The real Compose files | End to end |
| HTTPS on a local network, and behind the host's own proxy (AD-13) | The real Compose files, in both modes: local certificate; management API reachable on `127.0.0.1` only; forwarded headers ignored unless they come from the proxy | End to end |

Keep end-to-end journeys to a handful. A rule that an integration test can prove does not get one.

**When a gRPC break is intended:**

1. Prefer to add a new field and stop using the old one.
2. Otherwise, change the server and the API in the same pull request, label it `breaking change` and explain it in a `BREAKING CHANGE:` footer.
3. The `buf` check accepts the break only with that label, and a maintainer confirms it in review. The check runs on pull requests only: after the merge, there is no label to read.

## Load

One command starts 18 simulated clients, built in release mode like the server. It takes an address, which is the local machine by default, and the server's password.

**The clients join Palaestra only, never the original server:** that could look like an attempt to probe the anti-cheat. The command cannot tell the two apart, so its help and its first output line say so.

| Run | Server | Pass condition |
|---|---|---|
| **Pipeline**, 30 seconds | Synthetic world, started by the test, clean network, players apart | No crash, disconnect, unusable delta or correction. No condition on real time |
| **Early measurements**, 10 minutes | Synthetic world, any machine | None. Figures close to the limits go to the architect |
| **Final figures**, launched by a person: end of E01, then E03 with shots, killcam and a full match. Three 10-minute runs after one warm-up | A normal server on a dedicated machine | The table below, for **every** run |
| **CPU limit**, 10 minutes, with the final figures | The same server, limited to 1 vCPU by a quota instead of one core | The table below |
| **Overnight, E03**: matches one after the other | The same normal server | No crash, no disconnect, no gap caused by the server. Memory is recorded; the maintainer sets a limit after the first night. Passes before friends come to count matches for OKR-1 |

| Measure at 60 updates per second | Pass condition |
|---|---|
| **Gap between two updates sent to one player** | No gap above one interval plus 5 ms (about 22 ms) caused by the server |
| Game time | Advances by the expected step in each update |
| Updates sent on time | 99 % or more (Passable), 99.9 % (Good) |
| Unusable deltas, disconnects | 0 |
| What a client can see of [What V1 must hold](#what-v1-must-hold) | No breach |
| Cost | Within 1 vCPU and 512 MB |

The server is pinned to one processor core, and the clients run on others. Runs at 125 per second, and with delay and loss, are recorded with no pass condition beyond 0 unusable deltas. After the first play session, compare the traffic per player in the match summaries, and adjust the simulated client if it is lighter than a real one.

**Why 22 ms.** The client displays the world one interval plus 5 ms behind the server. After a longer gap, it has no data left to display. This is a strict limit, not a freeze that someone has seen. A share is not enough: a 6-second freeze in a 10-minute match still scores 99 % on time.

**What a gap means.** The server measures each gap when it sends, and logs its cause.

| Cause | Result |
|---|---|
| Our work, our threads, the CPU limit, or unknown | The run **fails** |
| The machine was taken away from the server, and the operating system's counters prove it | The run is **invalid**. Report it and repeat it once. Invalid twice: this machine cannot host the test |
| Seen by the client only | Recorded, then investigated |

Nobody has measured our server yet. If zero gaps proves out of reach on a healthy machine, the figures go to the maintainer. The rule is never loosened silently.

**What "on time" means.** An update is on time when it leaves less than **2 ms** after its planned time. The share counts every *planned* update, so a skipped one is late. Of the 5 ms that absorb every delay on the way, the server may use 2 and leaves 3 to the network.

**What zero corrections proves here.** Little. The simulated client may share our movement code, and then it shares its mistakes. A failure shows a real fault; a pass does not show that movement is right. On a normal server the simulated client does not have the map, so corrections are only recorded. Real play judges movement, with a target of zero.

**Comparison with the original server.** Once, at the end of the alpha: during an evening on the original server, read the CPU and memory of all its processes, Wine included, with no limit applied to it. Compare them with the 18-client run on the same machine. State both player counts; never extrapolate.

## What only play proves

No automated test covers these. A mistake here stays invisible until someone plays.

| Not proven automatically | What a person does | What the server reports |
|---|---|---|
| The real client accepts and understands our messages (INV-1) | Joins and plays; looks at what the story changed: stance, animation, text, countdown | Updates never acknowledged |
| Movement matches the original (OKR-2) | Walks, jumps and climbs through the map | Corrections, and the largest difference tolerated |
| The original scripts run | Starts the server, plays a match | Scripts read, functions not decoded, missing engine functions, stopped script threads |
| The real map is read correctly | Walks along walls, uses every kind of spawn point | Map loaded, number of collision shapes, spawn points with no ground or no room |
| Hits match the original (E02) | Fires the same short list of shots on both servers: chosen walls, distances and angles | Nothing useful: a person compares |
| Display delay over the Internet (OKR-4) | Plays a match | Median display delay. The brief's rate test tool, used for OKR-4 in the PRD, first confirms this figure within 5 ms |

**The reports are part of the product**, in the normal startup and match logs. Any host benefits from them, and there is nothing to set up. They may hold counts, slot numbers, distances, and script and function names. They never hold a player's name, account, inputs or positions, and the server never records anyone's play.

**How to read two of them:**

- *Corrections:* the client's own movement code is the original's, so 0 corrections in normal play means the same movement. The target is zero: any pull back counts as a fault. The server must still correct a false position; a test covers that.
- *Updates never acknowledged:* on a local network, 0 is expected, as long as the client sends packets at least as often as the server sends updates. Over the Internet, a loss gives the same count, so it proves nothing.

**When to play:**

| When | What |
|---|---|
| End of each story that changes what the server sends, accepts or simulates | Try what the story changed, on a local network, with two clients when players see each other. No fixed length |
| A change to movement, messages, scripts or map reading outside such a story | The same, before the next release |
| A Plutonium update that changes the client | One short join |
| End of E05 | The full chain, once: from the web interface, kick a real player, read the player list, and change a setting that applies at the next match |
| E07 | A host with a public IP and no domain gets a valid certificate (AD-13). A person checks it, because it needs a public machine |
| From E03 | Evenings with friends |

**Evenings** settle OKR-1 and OKR-2. The maintainer writes one line per evening in `docs/test-artifacts/play-log.md`: date, build, matches, clean streak, and what players said, without names. The question to players is open, "did anything feel different from the original?", because "was it fine?" gets a yes.

A bug found in play becomes a failing test before its fix, whenever synthetic data can show it. This is how the automated suite learns from the real game.

**OKR-5** keeps the PRD's own measure: an agent with no context installs from the documentation on a clean machine.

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
| 2 ms on time, 22 ms between updates | As reasoned in [Load](#load). Not measured on our server yet | Maintainer, after the first load figures |
| Size above which the forbidden files check refuses a file | None yet | Story on the test pipeline |
| Counting refused updates through acknowledgements, still world | Seen with one player | E01 story 1 (a player joins) |
| The same count in a moving world | Not seen. If it fails, play that session at 20 updates per second | E01 story 5 (two players see each other move) |
| Nest 12 with Vitest may need an extra transform for decorators | Not checked | First API story |
