---
title: "Palaestra V1 — Test Strategy"
template: test-design-system
label: "Test Strategy"
version: 1.0.0
status: draft
created: "2026-12-22"
updated: "2026-12-22"
sources:
  - ../initiative-palaestra-v1/prd-palaestra-v1/prd-palaestra-v1.md
  - ../initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md
---

# Palaestra V1 — Test Strategy

## Table of Contents

- [How to use this document](#how-to-use-this-document)
- [Principles](#principles)
- [What proves what](#what-proves-what)
- [Testing without forbidden material](#testing-without-forbidden-material)
- [The 18-player load test](#the-18-player-load-test)
- [What only real players can judge](#what-only-real-players-can-judge)
- [Risks that get the most tests](#risks-that-get-the-most-tests)
- [Tools](#tools)
- [Story checklist for E01](#story-checklist-for-e01)
- [Assumptions and open points](#assumptions-and-open-points)

## How to use this document

This is the system-level test plan for V1. It serves the developer who starts E01 and whoever slices stories: each story names the test kinds it needs from the table below. It decides what each kind of test proves, what runs without game files, and where tests cannot replace people. It adds no test code and no CI configuration (CI belongs to the maintainer, see the spine's deferred decisions). Epic-level plans can refine it later.

## Principles

1. **Lowest level that proves the claim.** Unit before integration before end to end. A match-level test exists only for what a lower level cannot show.
2. **Our own client cannot prove INV-1.** A simulated client is written from our reading of the format, so it shares our mistakes. Only the real Plutonium client proves bit-exact compatibility. Simulated clients prove self-consistency, load and regression.
3. **Time is injected.** Engine and protocol code take a clock; tests never sleep and never read the wall clock. Timing claims (rate, CPU) are measured only in the local performance runs below, never asserted in the shared test suite, because a timing assertion on a shared machine is a flaky test.
4. **Same input, same result.** AD-9 (one thread owns the world) and AD-8 (fixed clocks) make a match replayable. A replay that diverges is a bug, not noise.
5. **Observed versus assumed.** A test's expected value comes from the format specification, from the original server's measured behaviour, or from an invariant. Each test says which, in a comment.
6. **A test that passes only on the author's machine is not done.** Anything marked `local_` needs the host's own files and says so.

## What proves what

| Area | What it must prove | Test kind | Needs game files |
|---|---|---|---|
| **Messages and field tables** (`protocol`) | Each message encodes to the exact bytes the format requires; decoding then encoding returns the same bytes (INV-1) | Unit tests on hand-built byte vectors; property tests (round trip for every field of every table; decoders never panic on arbitrary bytes) | No |
| | The server only sends what the real client accepts (INV-1) | **Real-client acceptance**, local: the maintainer's Plutonium client joins, moves and plays; the client log shows no rejection | Yes |
| | A delta is built on an acknowledged update at most 15 messages old, otherwise a full update (AD-1) | Property test against a **reference client model** that keeps a 16-update history; random loss, reordering and delayed acknowledgements; invariant: the baseline is always inside the model's history | No |
| | Unknown field-table checksum is refused with a clear message; known ones pick their tables (AD-11) | Unit tests with synthetic tables | No |
| | No stats command ever leaves the server (INV-5) | Unit test that enumerates every outgoing message type and fails on a stats type; the simulated client fails a run if it receives one | No |
| **Script interpreter** (`gsc`) | Each opcode, thread, `wait`, `notify`, `endon` and builtin call behaves as specified; execution is deterministic; a runaway script stops at a step budget | Unit tests on small programs **we write and assemble ourselves** with a test builder, never original scripts | No |
| | The original scripts load and run (opcode coverage, no unknown opcode, mode initialisation reaches the first frame) | Local smoke on the mounted installation; reports counts only (opcodes seen, opcodes missing), never script content | Yes |
| **Engine: movement** (`engine`) | Movement and collision follow the original rules; bounds on speed and step; no tunnelling; no position correction in normal play (OKR-2) | Unit and property tests on a **synthetic collision world** (boxes, ramps, stairs) with scripted inputs | No |
| | Same behaviour as the original on Nuketown | Differential scenario (see [comparison](#how-to-compare-with-the-original-server)): a person with a real client plays the same written route on both servers and compares | Yes |
| **Engine: hits** (`engine`) | Hit zones, damage, wall penetration by material and thickness, kills, respawn (CAP-3) | Unit tests on synthetic geometry and materials; table-driven cases | No |
| | "Every kill matches what the original would give" (E02 done-when) | Differential scenario: people with real clients play the same written shot list on both servers and compare outcomes | Yes |
| **Replayable matches** (AD-8, AD-9) | A recorded input stream reproduces the same world state, tick for tick | Replay test: the recording holds player inputs, control commands and the seed, never game data. The test runs it twice and compares a state hash per tick. Recordings made on the synthetic world are committed; recordings made on real maps stay local | Both |
| **Match lifecycle and rules** (E03) | Start threshold, limits, final score, next match, class perks, killcam, blocked killstreaks | Replay tests on the synthetic world for the logic; local full match with the simulated clients for the real scripts | Both |
| **Control surface** (`control`, AD-5) | Validation before write; typed error on refusal; atomic settings file (kill the process during a write, the file is old or new, never torn); next-match settings apply at match start (INV-8); password applies at the next join; a missing settings file or game file means answer gRPC and refuse players, and a missing game file is reported (AD-5, AD-12) | Unit tests plus a **crash loop** that kills the process during writes | No |
| **Management API** (`api/`) | Services and guards behave; routes accept only schema-valid input | Vitest unit tests | No |
| | Real database behaviour: sessions, accounts, history, migrations | Integration tests on a **real PostgreSQL 18** in a throwaway container. No in-memory database, no mocked Prisma | No |
| | AD-14 and AD-15 hold (see [risks](#risks-that-get-the-most-tests)) | HTTP-level tests on the running Nest app with supertest | No |
| | AD-6: history entry exists before the call and ends `applied` or `failed` | Integration test with a fake gRPC server that succeeds, fails, or is killed mid-call. A game server test checks that a command-line change is logged under `command-line` with no entry identifier, and it creates no history entry | No |
| **Web interface** (`webapp/`) | Components render states, call the typed client, use theme variables only, route all text through i18n | Vitest component tests with Testing Library | No |
| | The journeys work: first visit creates the administrator (UJ-3), settings change and show as pending for the next match (UJ-1), history shows the change | Playwright against the built interface, the real API and a real PostgreSQL. The game server is the real binary started without game files (AD-12) | No |
| | Accessibility and both themes | Playwright with axe-core on the main screens, in light and dark | No |
| **gRPC contract** (`contracts/proto/`) | The two sides agree; no breaking change slips in | `buf lint`, and `buf breaking` against `main`. A **contract test** starts the real game server and calls every RPC through the generated TypeScript client | No |
| **Web-API contract** (`contracts/web-api/`) | Every route has a schema (AD-16); every API response parses with its own response schema | A test that fails when a route that accepts input has no schema (already required by AD-16), and an assertion in each API integration test that parses the response with the shared schema | No |
| **Deployment** (E07) | gRPC port not published, PostgreSQL not published, external-proxy mode binds `127.0.0.1` (AD-2, AD-13); restart exits with the dedicated code and Compose brings the server back (AD-7) | Tests that parse `docker compose config`, plus one local restart test | No |
| | A stranger can install from the documentation (OKR-5) | The measurement the PRD defines: an agent with no context follows only the documentation on a clean machine. Not automated | Yes |

## Testing without forbidden material

**Rules (INV-2, AGENTS.md).** Nothing from the host's installation, and nothing derived from a capture, enters the repository.

- **Committed fixtures are synthetic.** Byte vectors, tables, programs, collision worlds and recordings are built by test helpers from the specification, with invented values: invented player identifiers and checksums, never ones read from a client. A fixture that someone could mistake for a real capture is not allowed.
- **Never committed:** `.ff` files, script dumps, extracted assets, clip maps, `.pcap` and `.pcapng`, the Plutonium server key, and any recording made on real game data. Local recordings and captures live in a git-ignored folder (proposed: `server/local-fixtures/`).
- **No extracted asset on disk (AD-12).** A local test starts the server on a read-only root filesystem with a temporary directory and fails if any file other than the settings file appears.
- **Test output holds no game content.** Local conformance reports print counts and identifiers (opcodes seen, tables matched), never script text or asset bytes. Logs follow the spine's rule: no password, setup code, session identifier or player account checksum.
- **Before every commit** the contributor checks the staged file list for forbidden extensions. Today `.gitignore` covers `*.ff`, `*.pcap`, `*.pcapng`, executables and debug symbols. It does not cover script dumps or the local fixture folder: **E01's first story adds them** (outside this document's scope).

**What runs without game files.** Everything marked "No" above, on a fresh clone, with only the toolchain and Docker (for PostgreSQL and the end-to-end suite). This is the suite that a contributor, a coding agent and any future CI run. It must be deterministic and fast enough to run before every commit.

**What a contributor runs locally with their own files.** Tests whose name starts with `local_` and that carry an `#[ignore = "needs game files"]` attribute. They read the mount named by `PALAESTRA_GAME_FILES` and skip with a visible message when it is unset. They cover: script loading and opcode coverage, real-map movement and hit scenarios, real-client acceptance, the full-match run with simulated clients, and the load test. Proposed commands (to confirm in E01):

```bash
cargo nextest run                                   # no game files
PALAESTRA_GAME_FILES=/path/to/game cargo nextest run --run-ignored only   # local suite
```

A story that needs a `local_` test says so in its acceptance criteria, and its pull request states which local tests the author ran. Pull requests never include their output beyond counts.

## The 18-player load test

**Tool.** A simulated client in the `server/` workspace (spine, resource gate). It connects to Palaestra only, **never to the original server**: that could look like an attempt to probe the anti-cheat. It speaks the game protocol, keeps its own 16-update history like the real client, replays seeded input scripts (walk, strafe, jump, fire at a fixed rate) and can impair its link (added delay, jitter, loss) in-process, so no root rights are needed. The same inputs sent twice give the same run.

**Two variants, because timing cannot be asserted on a shared machine.**

| Variant | Where | Asserts | Gate |
|---|---|---|---|
| **Smoke** | Any machine, synthetic world, 18 clients for 30 s | Structure only: no crash, no panic, no unexpected disconnect, no unusable delta, no stats command, no growth in memory beyond a loose bound | Part of the no-game-files suite |
| **Measured run** | The maintainer's reference machine, real Nuketown, 18 clients for one full match | The measurements below | The alpha's resource gate and OKR-3 evidence |

**What the measured run records.**

| Measure | Source | Pass condition |
|---|---|---|
| Updates sent on time at 60 per second (OKR-3) | Server end-of-match summary | At least 99 % (Passable); 99.9 % is Good. "On time" means sent less than 2 ms after its scheduled instant, computed from the fixed origin (AD-8). The 2 ms tolerance is an assumption |
| Update arrival at each simulated client | Client log: gap between updates, median, 99th percentile, maximum | Median gap within 1 ms of 16.7 ms; no gap above 3 frames (50 ms) except under injected loss |
| Unusable deltas (AD-1) | Client history model | Zero. Full-update fallbacks counted and reported |
| Position corrections for legal scripted movement (OKR-2) | Server log counter | Zero |
| Crashes and unexpected disconnects (OKR-1) | Exit codes, server log | Zero |
| CPU of the game server, average and 99th percentile of one core | cgroup counters | At most 1 vCPU; **less than the original server with real players** (resource gate) |
| Resident memory | cgroup counters | At most 512 MB; **less than the original server with real players** (resource gate) |
| Bandwidth per player, update size | Server summary | Recorded, no gate. Feeds OQ-2 |
| Same run at 125 per second | Same tool | Recorded, no gate. Shows the room that OKR-3 Excellent needs |
| Same run with 50 to 150 ms delay and 1 to 5 % loss | Client impairment | Recorded, no gate. Feeds OQ-3; deltas stay valid (AD-1) |

The run is repeated three times after one warm-up match. The report gives the median and the range, never one run.

**What the load test does not measure.** Display delay (OKR-4) is what the player's screen shows, and a simulated client has no screen. The server's end-of-match summary gives the median display delay per player (spine, measurements table), measured with a real client; the brief's tool then confirms it. The maintainer's verdict completes it.

### How to compare with the original server

Palaestra runs with 18 simulated clients. The original server runs with the real players available, using real clients. The player counts differ, so every result states both.

1. **Same machine, one server at a time.** Never both at once. Fix the CPU governor, close other loads, record kernel, CPU model, container runtime and image versions in the report.
2. **Same limits.** Run each server in a container with the same CPU and memory limits (start with 1 vCPU and 1 GB, from the spine's assumption). For the original, count the whole process tree under Wine, including its helper processes.
3. **Same method.** Read CPU and memory from the container's cgroup counters for both, sampled once per second over a full match. Subtract nothing, but also record the idle figure before the first client joins.
4. **Read the gap honestly.** The gate is met when Palaestra, with 18 simulated clients at 60 per second, uses less CPU and memory than the original with the real players at its fixed 20 per second. Record CPU per player and per update sent next to the totals. Never extrapolate the original to 18 players.
5. **Same result format.** One table: server, rate, player count, CPU average and 99th percentile, memory, bandwidth, on-time share. Stored under `docs/test-artifacts/` with no game content.
6. **Differential movement and shots.** Real clients only. A person follows a written route or shot list on both servers, and compares what they see: where they can and cannot go, which shots kill. This is coarser than an automated comparison, so it covers a short list of cases that matter (jumps, ledges, stairs, wall penetration by surface). Only differences that the original rules do not explain are findings.

## What only real players can judge

Automated tests cannot judge game feel, how a hit registers to the shooter, whether a jump is "wrong", or whether the display delay is noticeable. They also cannot find a bug in a situation nobody scripted. OKR-1's verdict and OKR-2 rest on people.

**Protocol.**

- **Who and when.** The friend group, in evening sessions. At least one session is **blind and alternating**: matches alternate between the original server and Palaestra without telling players which is which. Players report differences, and the maintainer unblinds afterwards. A claimed "no difference" means nothing if players knew.
- **Per match, the maintainer records** (one row each, in `docs/test-artifacts/playtests/<date>.md`, committed through a pull request):

| Field | Content |
|---|---|
| Match | Date, build (commit hash), server (Palaestra or original), blind or not |
| Players | Count only. No names, accounts, addresses or xuids |
| Outcome | Full match played: yes or no. Crash, unexpected disconnect, interrupting bug: counts and a one-line description |
| Counters | From the end-of-match summary: on-time share, corrections per player, median delay, CPU and memory |
| Verdict | Movement, shooting, hits: `same`, `better`, `worse`, or `bug`, each with a sentence. Player quotes, anonymised |
| OKR-1 streak | Consecutive clean matches after this one; reset to zero on any failure |
| Follow-up | Issue opened, or none |

- **Reading the log.** OKR-1 counts consecutive rows with no crash, no unexpected disconnect and no interrupting bug (10, 30, 100). OKR-2 Passable needs "no difference reported" and under one correction per player per hour. A `worse` verdict opens an issue and breaks the streak when it interrupts play.
- **Feeding back.** A reproducible problem found by players becomes an automated test (a replay or a unit test) in the same pull request that fixes it. The log keeps the human verdict; the test keeps the regression.

## Risks that get the most tests

Score is probability times impact, each from 1 (low) to 3 (high). Risks scoring 6 or more get deep coverage. R8 and R11 score lower but are kept: R8 because one failure is irreversible, R11 because its tests are cheap.

| # | Risk | Ties to | P | I | Score | Where the tests go |
|---|---|---|---|---|---|---|
| R1 | A message the real client rejects, or a delta built on a baseline it dropped | INV-1, AD-1, OKR-1 | 3 | 3 | 9 | Byte vectors, round-trip properties, reference client model, real-client acceptance after every protocol-touching story |
| R2 | The interpreter runs original scripts differently (wrong opcode, scheduling, builtin), so rules are subtly wrong | E03, OKR-1, OKR-2 | 3 | 3 | 9 | Opcode unit tests, determinism tests, local script-load coverage, local full match |
| R3 | One simulation thread cannot hold 60 per second with 18 players | OKR-3, OQ-2, AD-9 | 2 | 3 | 6 | Measured load run early in the alpha, repeated after every change to the update path. Run it as soon as the first update is sent, not at the end of E03 |
| R4 | Movement differs from the original, so players are corrected or feel wrong | OKR-2, INV-3 | 3 | 3 | 9 | Movement properties, differential scenarios with real clients, counter in every playtest |
| R5 | Hits or wall penetration differ from the original | CAP-3, E02 | 3 | 2 | 6 | Table-driven geometry tests, differential shot lists with real clients |
| R6 | Cheat checks (E04) punish legal play | OKR-2 counter-metric | 2 | 3 | 6 | Every forged-command and exploit test is paired with a legal-play test that must pass unchanged; zero corrections in the measured run |
| R7 | A Plutonium update changes what the client expects | INV-1, AD-11 | 2 | 3 | 6 | Unknown-checksum refusal test; after each Plutonium update the maintainer reruns real-client acceptance |
| R8 | A game asset or capture reaches the repository or the images | INV-2 | 1 | 3 | 3 | Not scored for volume but guarded: fixture rules above, no-asset-on-disk test, staged-file check, image content check in E07 |
| R9 | The management API is breached: unauthenticated route, session theft, setup-code bypass | AD-14, AD-15, OKR-5 trust | 2 | 3 | 6 | Below |
| R10 | A settings change is lost, torn, or applied at the wrong time | INV-6, INV-8, AD-5 | 2 | 3 | 6 | Crash loop on the settings file, next-match and next-join tests, restart test (AD-7) |
| R11 | An action missing from the change history | INV-7, AD-6 | 2 | 2 | 4 | Fake-gRPC success, failure and kill tests; command-line changes logged as `command-line` |
| R12 | Matches differ run to run, so bugs cannot be replayed | AD-8, AD-9 | 2 | 3 | 6 | Replay-twice test on every stateful story; any divergence blocks the story |

**R9 test list (API).** Every route is enumerated from the running app and refused without a session unless marked public; cookie is `HttpOnly`, `Secure`, `SameSite=Strict`; session identifier changes at sign-in; sign-out and account deletion remove the session; idle and absolute limits expire sessions (clock injected); a state-changing request with a foreign `Origin` is refused; no CORS headers appear; sign-in attempts are limited per address and per account; setup code is required, single use, and absent from later logs; log capture finds no password, session identifier or setup code. Passwords hash with argon2id.

**Invariant checks that cost almost nothing, so they always run.** INV-4: the server's test run on an internal Docker network, with no outbound connection attempted. INV-5: the stats-command enumeration. INV-6: a test that lists every V1 setting and changes each through the web interface or API alone. INV-3: a test where the client claims a different position or hit and the server keeps its own result.

## Tools

Already chosen: Rust's own test tools, Vitest 5.1 and Playwright 1.66. Versions checked on 2026-12-22 against npm and crates.io.

| Tool | Use | Check |
|---|---|---|
| cargo-nextest 0.9 | Runs the Rust suite, filters `local_` tests, shows skips | Active (release 2026-12-14). Test runner only; no effect on the code |
| proptest 1.12 | Property tests for codecs, movement, delta baseline | Stable 1.x, very widely used; last release 2026-10 |
| insta 1.49 | Snapshots of replay state summaries and end-of-match reports, reviewed on change | Stable 1.x; last release 2026-10. Use for text summaries only, never for packet bytes (write those vectors by hand) |
| cargo-fuzz 0.13 | Optional local fuzzing of decoders | Active, but needs a nightly toolchain: **local only**, not part of the standard suite |
| Testcontainers for Node 12 + `@testcontainers/postgresql` | Real PostgreSQL 18 per test run | Active (2026-12-14). Needs Node 22.22 or later (Node 26 is pinned) and Docker on the contributor's machine |
| supertest 7 | HTTP tests on the Nest app | Stable, last release 2026-11. Nest's own testing package 12.7 is current |
| `@grpc/grpc-js` 1.14 | A fake game server in API tests | Active; the runtime library that ts-proto output already needs |
| Testing Library (`@testing-library/react` 16.3, `user-event` 14.6) | Component tests | Peer React range includes 19 |
| `@axe-core/playwright` 4.14 | Accessibility checks | Active; accepts any Playwright |
| buf 1.76 | gRPC `lint` and `breaking` | Already pinned in the spine |

**Not adopted, with reasons.**

- **Pact and `@seontechnologies/pactjs-utils`.** Contract tests between separate consumer and provider teams add nothing here: one repository, one maintainer, and both sides import one zod package (AD-16) so a contract change already breaks the build. The gRPC side is covered by `buf breaking` plus a real-server contract test, and Pact does not cover gRPC without an experimental plugin. Revisit if the web API gets an external consumer.
- **`@seontechnologies/playwright-utils`.** Healthy (4.7.0, December 2026; peers `@playwright/test` 1.54 or later, `zod` 3 or later). Not installed at the start: V1 has a single cookie-session sign-in that one Playwright fixture covers. If E06's tests outgrow that, adopt it and use it for everything it covers.
- **Coverage percentages.** No numeric gate. Coverage is tracked by inventory instead: every message and field in the tables has a round-trip case; every opcode the original scripts use has a unit test or an entry on a known-missing list.
- **Mutation testing, criterion or divan benchmarks.** Not needed: the load test measures what matters. Revisit if a hot path needs micro-measurement (divan is less active than the others).
- **Jest.** Vitest is the chosen runner. Nest's decorators need metadata that Vitest's default transform does not emit; if Nest 12 still requires it, add `unplugin-swc` (2.0, active, `@swc/core` peer) in the first API story. I did not confirm Nest 12's own guidance.

## Story checklist for E01

A story is done when it has:

1. **The test kinds from [What proves what](#what-proves-what)** for the area it touches, passing without game files.
2. **A `local_` test** when the claim cannot be shown on synthetic data, with its run stated in the pull request.
3. **A replay test** when it changes world state.
4. **Its expected values sourced**: specification, measured original behaviour, or invariant.
5. **No fixture that comes from a capture or from game data.**

E01 also delivers, early, because every later epic needs them:

- The injected clock and the replay recorder.
- The reference client model and the simulated client (first as a joiner, then as the load generator).
- The end-of-match summary the maintainer uses (on-time share, corrections, delay, CPU, memory).
- The first load measurement as soon as updates are sent, so R3 shows up before E02.
- The `.gitignore` additions and the `local_` convention.
- The start without game files (AD-12), so API and web tests can run the real game server.

## Assumptions and open points

| # | Assumption or question | Why it matters | Settled by |
|---|---|---|---|
| A1 | The 2 ms "on time" tolerance | It defines OKR-3's measure. The PRD says "on time" without a number | E01, from the first measurements; the maintainer confirms |
| A2 | Reference machine and limits: 1 vCPU and 512 MB for Palaestra, 1 GB for the comparison | Copied from the spine's assumption | Maintainer, after the first measured run |
| A3 | Blind alternation with the original server is acceptable to the friend group | OKR-2 "no difference reported" needs a fair test | Maintainer |
| A4 | Real-client acceptance after each protocol story is feasible by hand | It is the only INV-1 proof, so it cannot be skipped | Maintainer; a scripted launch of the real client may reduce the cost later |
| A5 | No shared CI in V1, so "run before every commit" is the contributor's duty | CI is out of scope until the maintainer asks | Maintainer |
| A6 | Nest 12 with Vitest needs `unplugin-swc` | Affects the first API story | First API story |
