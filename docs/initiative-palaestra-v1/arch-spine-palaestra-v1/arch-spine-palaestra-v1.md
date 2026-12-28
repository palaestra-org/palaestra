---
title: "Palaestra V1 — Architecture Spine"
template: arch-spine
label: "Architecture Spine"
version: 1.5.0
status: final
created: "2026-12-21"
updated: "2026-12-27"
sources:
  - ../prd-palaestra-v1/prd-palaestra-v1.md
  - ../../brief-palaestra-v1/brief-palaestra-v1.md
---

# Palaestra V1 — Architecture Spine

## Table of Contents

- [Context and inherited invariants](#context-and-inherited-invariants)
- [Coupling radar](#coupling-radar)
- [Design paradigm and boundaries](#design-paradigm-and-boundaries)
- [Invariants and decisions](#invariants-and-decisions)
- [Consistency conventions](#consistency-conventions)
- [Stack](#stack)
- [Structural seed and operations](#structural-seed-and-operations)
- [Contract index](#contract-index)
- [Capability map](#capability-map)
- [Explicitly deferred decisions](#explicitly-deferred-decisions)
- [Open questions](#open-questions)

## Context and inherited invariants

This spine holds the technical decisions that epics E01 to E07 of the [Palaestra V1 PRD](../prd-palaestra-v1/prd-palaestra-v1.md) build under. It covers only what two builders could decide in incompatible ways. The first stories of E01 build the foundations: game file reading, the GSC interpreter and the network layer.

**Bounds that every decision must clear** ([OKRs](../prd-palaestra-v1/prd-palaestra-v1.md#okrs)):

| OKR | Passable | Good | Excellent (room to leave) |
|---|---|---|---|
| Clean matches (OKR-1) | 10 matches | 30 matches | 100 matches |
| Game feel (OKR-2) | < 1 correction per player per hour | 0 corrections | — |
| Rate held (OKR-3) | 99 % on time at 60 per second | 99.9 % at 60 per second | 99.9 % at 125 per second, 18 players |
| Display delay (OKR-4) | ≤ 60 ms | ≤ 48 ms | ≤ 39 ms |
| Install from docs (OKR-5) | ≤ 1 undocumented step | 0 steps, ≤ 30 min | ≤ 15 min |

**Inherited invariants** ([full text](../prd-palaestra-v1/prd-palaestra-v1.md#invariants)): bit-exact client compatibility (INV-1), no game assets shipped (INV-2), server authority (INV-3), private server (INV-4), player profile untouched (INV-5), settings without files (INV-6), change history (INV-7), settings apply at the next match (INV-8).

Nouns come from the PRD's [Shared nouns and seams](../prd-palaestra-v1/prd-palaestra-v1.md#shared-nouns-and-seams). The repository holds no code yet, so there is no convention to ratify.

## Coupling radar

| Saved note (E05) | Effect on other epics |
|---|---|
| The server checks the password only at join | The password applies to new joins at once. It is not a next-match setting (AD-5) |
| The live match shows players, scores and time, and kick needs the player list | The gRPC contract carries the connected players, their scores and the match time from the game server to the management API (AD-2). How often is an E05 decision |

## Design paradigm and boundaries

Palaestra has two independent parts. The **game server** simulates the match and works without the other part. The **management API** adds people: accounts, sessions, change history and the web interface.

```mermaid
flowchart LR
    Client[Plutonium client] <-->|game protocol, UDP| Server[Game server]
    Original[(Host's game files)] -->|read-only mount| Converter[Converter, runs once]
    Converter --> Files[(Converted game files)]
    Files -->|read-only mount| Server
    Server --- Settings[(Settings file)]
    Browser -->|HTTPS| Proxy[Caddy, or the host's own proxy]
    Proxy -->|HTTP, private| API[Management API]
    API -->|gRPC, internal network| Server
    API --> DB[(PostgreSQL)]
```

| Data | Owner |
|---|---|
| Match, players, current and next settings | Game server |
| Accounts, sessions, change history | Management API |
| Player class | Player's client |
| Original and converted game files | Host |

**Inside the game server**, code depends in one direction. A crate is Rust's unit of code; the compiler blocks any dependency that a crate does not declare.

```mermaid
flowchart TD
    server[server: binary, assembles everything] --> control[control: gRPC service, settings file]
    server --> protocol[protocol: messages, field tables, connections]
    server --> engine[engine: world, movement, hits, script builtins]
    server --> gamefiles[gamefiles: converted game file reading]
    engine --> gsc[gsc: script interpreter]
```

## Invariants and decisions

### AD-1 — Delta baseline inside the client window [ADOPTED]
- **Binds:** E01, E02, E03, E04
- **Prevents:** updates that the client drops because their baseline left its history.
- **Rule:** The game server shall build each delta on an update that the client acknowledged and that is at most 15 messages old. IF no such update exists, THEN the game server shall send a full update.
- **Why:** the client keeps 16 updates. It does not report a refused update; it only skips its acknowledgement. The window covers 250 ms at 60 per second and 120 ms at 125 per second.

### AD-2 — gRPC between the management API and the game server
- **Binds:** E01, E03, E05, E06
- **Prevents:** two transports or two schemas for the same exchange.
- **Rule:** The game server shall expose one gRPC service, described in `contracts/proto/`. The management API shall be its only client, with one exception: a command-line client in the game server image. The Compose files shall never publish the gRPC port.
- **Why:** the service has no authentication of its own. The management API decides who may act. The command-line client lets the alpha (E01 to E03) set the game server up before the web interface exists, and requires access to the machine.

### AD-3 — PostgreSQL belongs to the management API
- **Binds:** E05, E06
- **Prevents:** a later database migration, and a database shared by two services.
- **Rule:** The management API shall store accounts, sessions and the change history in PostgreSQL. The game server shall never connect to PostgreSQL.
- **Why:** statistics are planned after V1 and will use the same database.

### AD-4 — The management API is the only backend of the web interface
- **Binds:** E05, E06, E07
- **Prevents:** a browser that reaches the game server or the database.
- **Rule:** The web interface shall call only the management API, on the same origin. The management API shall serve the built web interface and its REST routes on one port. The management API shall enable no CORS.

### AD-5 — The game server owns its settings
- **Binds:** E01, E03, E05, E07
- **Prevents:** a game server that needs the management API to start, and two copies of the settings that disagree.
- **Rule:**
  - The game server shall keep the current settings and the next-match settings in one TOML file, in its own volume.
  - Only the game server shall write this file, with an atomic replace.
  - The game server shall validate each change before it writes the change, and shall return a typed error for a refused change.
  - The management API shall read and change settings only through gRPC, and shall store no copy.
  - The game server shall apply next-match settings when a match starts (INV-8). It shall apply a new password to the next join.
  - The slots limit who may join, never who may stay. IF a match starts with fewer slots than connected players, THEN the game server shall remove nobody, and shall refuse each new player until fewer players are connected than there are slots.
  - IF the settings file is missing or unreadable, THEN the game server shall start, answer gRPC and refuse players until it receives valid settings.
- **Why:** the management API only configures. A match must survive its absence (OKR-1). Refusing players avoids an open server without a password. A first start has no file, so the host saves settings from the web interface before anyone can join. Lowering the slots removes nobody, because any choice of who leaves would be unfair. A player who disconnects then waits like the others. A host who wants fewer players at once kicks them or restarts the server.

### AD-6 — A history entry exists before the action
- **Binds:** E05, E06
- **Prevents:** an action that the change history misses (INV-7).
- **Rule:** The management API shall write the history entry as `pending` before it calls the game server, then mark it `applied` or `failed`. Each gRPC call that changes state shall carry the entry identifier and the account name. The game server shall log both. A change made with the command-line client shall carry the name `command-line` and no entry identifier. It shall appear in the game server logs, not in the change history.
- **Why:** a crash between the two steps leaves a visible `pending` entry instead of a missing one.

### AD-7 — Restart is a process exit
- **Binds:** E05, E07
- **Prevents:** access to the Docker socket, and state left over from an in-process reset.
- **Rule:** WHEN the management API requests a restart, the game server shall exit with a dedicated code. The Compose files shall set the restart policy `unless-stopped`.
- **Why:** crash recovery and requested restarts share one tested path. The exit code separates them in the logs.

### AD-8 — Three clocks
- **Binds:** E01, E02, E03, E04
- **Prevents:** scripts that change behaviour with the update rate, and updates that carry an old world.
- **Rule:**
  - The game server shall run script frames at a fixed 20 per second.
  - The game server shall apply movement and shots when it processes each player input, and shall run the script damage callback at the moment of the hit.
  - The game server shall send updates at the configured rate, and shall advance moving objects to the time of each update.
  - The game server shall compute send times from a fixed origin, never from the previous send.
- **Why:** the original scripts expect 50 ms frames. Movement and shots carry the delay that players feel (OKR-4).

### AD-9 — One thread owns the world
- **Binds:** E01, E02, E03, E04, E05
- **Prevents:** locks around the world state, and results that change from run to run.
- **Rule:** One simulation thread shall own the world state. Network and gRPC tasks shall exchange messages with this thread and shall never touch the world state.
- **Why:** one owner keeps a match replayable in a test. [ASSUMPTION: one thread holds the rate with 18 players; the alpha load test checks it.]

### AD-10 — Crate boundaries
- **Binds:** E01, E02, E03, E04, E05
- **Prevents:** game logic mixed with network code.
- **Rule:** The `engine` and `gsc` crates shall not depend on `protocol`, `control` or an async runtime. The `engine` crate shall use `gsc`. Only the `server` binary shall connect the other crates.

### AD-11 — Compatibility comes from the field tables, not the version
- **Binds:** E01, E05
- **Prevents:** a refusal caused only by a new Plutonium version number, and updates decoded with the wrong tables.
- **Rule:** The game server shall choose its field tables from the checksum that the client sends when it connects. IF the checksum matches no known tables, THEN the game server shall refuse the client with a clear message. The gRPC service shall expose recent refusals, and the web interface shall show them.
- **Why:** the checksum changes only when the tables change, so a Plutonium update that leaves them alone keeps working.

### AD-12 — The server reads converted game files
- **Binds:** E01, E07
- **Prevents:** game assets that leave the host's machines (INV-2), and stories built on different input files.
- **Rule:** The game server shall read the converted game files at startup from a read-only mount and keep the result in memory. The game server shall never open the original game files. The game server shall write no game asset to disk. IF a required converted file is missing or unreadable, THEN the game server shall start, answer gRPC, report the file and refuse players.
- **Input:** the converted game files are one folder with the scripts, the map's object list and the map's collision. The converter (AD-17) prepares it once, before the first start, from the host's own copy of the game. The repository describes the format of the folder (see [Contract index](#contract-index)), never its content.
- **Why:** a clear message helps the host more than a container that restarts in a loop. API and web tests can run the real game server without a game installation. Opening the original files stays out of Palaestra's own code: the converter does it.

### AD-13 — HTTPS everywhere, plug and play second
- **Binds:** E06, E07
- **Prevents:** an administrator password sent in clear text.
- **Rule:** The default Compose file shall start Caddy as the only public web entry, with HTTPS. In external-proxy mode, the Compose file shall publish the management API on `127.0.0.1` only. The management API shall trust forwarded headers only from its proxy.
- **Why:** the maintainer accepts plug and play only where it costs no security. Game traffic never crosses the proxy.

| Host's situation | Certificate |
|---|---|
| Has a domain | Public certificate for the domain |
| Public IP, no domain | Public short-lived certificate for the IP (to prove in E07) |
| Local network only | Caddy's own certificate; the browser shows a warning |
| Has a reverse proxy | The host's proxy provides it |

### AD-14 — Sessions live on the server
- **Binds:** E05, E06
- **Prevents:** access that outlives a deleted account, and a new route left unprotected.
- **Rule:**
  - The management API shall store sessions in PostgreSQL and shall send the browser only a random identifier.
  - The session cookie shall be `HttpOnly`, `Secure` and `SameSite=Strict`.
  - The management API shall create a new identifier at sign-in and delete the session at sign-out.
  - The management API shall delete an account's sessions with the account.
  - Each session shall have an idle limit and an absolute limit.
  - One global guard shall refuse every route without a session, except routes marked public.
  - The management API shall check the `Origin` header on each request that changes state.
  - The management API shall hash passwords with argon2id and limit sign-in attempts per address and per account.

### AD-15 — The first administrator proves access to the machine
- **Binds:** E06, E07
- **Prevents:** a stranger who opens a public address first and becomes the administrator.
- **Rule:** WHILE no administrator exists, the management API shall print a one-time setup code in its logs and require the code to create the administrator. A command in the management API container shall reset an administrator password.

### AD-16 — One shared contract between the web interface and the management API
- **Binds:** E05, E06
- **Prevents:** a web interface and an API that disagree on a route or a field.
- **Rule:**
  - `contracts/web-api/` shall define each route once: method, path, and zod schemas for request and response.
  - Both sides shall import this package.
  - The management API shall validate each request with the shared schema.
  - The web interface shall call routes only through one typed client.
  - A test shall fail WHEN a route that accepts input has no schema.
- **Why:** a contract change breaks the build, not a running page. No code is generated.

### AD-17 — The converter is packaged like a Linux distribution package
- **Binds:** E07
- **Prevents:** a copy of another project to maintain, and a host who runs a version that nobody checked.
- **Rule:**
  - The converter shall be an existing open-source tool, built from its source at one fixed commit, with the project's patches.
  - `converter/` shall hold only the build recipe, the patches and their licence, which is the tool's licence.
  - The default Compose file shall build the converter on the host's machine and run it once, before the game server.
  - The converter shall run with no network access, the original game files read-only, and one writable folder for its output.
  - The project shall publish no built converter and no copy of the tool's source.
  - No story before E07 shall add the converter.
- **Why:** the tool already exports the scripts, and a patch adds the collision. A fixed commit gives every host the version that the maintainer tested; an update is a deliberate change.

## Consistency conventions

| Concern | Convention |
|---|---|
| Language | English for code, documents and the web interface |
| File size | One subject per file, under 500 lines. Generated files and tables of data are exempt |
| Rust unit tests | In a `tests` module at the end of the file that they test. When they take the file past 500 lines, the same module moves to its own file, such as `connection/tests.rs` |
| Repeated code | Look for an existing helper before writing one. Code that two modules need is written once. Tests may repeat themselves when that keeps them easy to read |
| Interface text | Every text goes through the translation library, with one English file in V1 |
| Colours | Components use theme variables only, never a fixed colour. V1 has a light and a dark theme |
| API data in the web interface | TanStack Query holds it; components never fetch in `useEffect` |
| Generated files | Commit a generated file only when its tool requires it, such as `routeTree.gen.ts`. The gRPC code is generated at build time and stays out of git |
| Dependencies | Before adoption, check that the project is active, has a stable release and supports the pinned stack. No experimental library |
| Package manager | pnpm only, in development, images and pipelines, with `--frozen-lockfile` in the last two |
| Dates and durations | UTC, ISO 8601 in REST. Durations carry their unit in the field name |
| Logs | Structured lines on standard output. Never a password, setup code after use, session identifier or player account checksum |
| Stats script functions | They send nothing to the client (INV-5) |

## Stack

Versions checked on 2026-12-22 against npm, crates.io, nodejs.org and endoflife.date. Lockfiles pin the exact versions.

| Name | Version | Note |
|---|---|---|
| Rust | 1.100 | Game server |
| tokio | 1.55 | Network and gRPC tasks |
| tonic, tonic-prost-build | 0.14 | gRPC server and build-time generation |
| Node.js | 26 LTS | Management API |
| TypeScript | 6.0 | Not 7: typescript-eslint 8 accepts versions below 6.1 only |
| NestJS, with Express | 12.7 | Built-in validation with zod schemas |
| ts-proto, buf | 2.25, 1.76 | gRPC client generation |
| zod | 4.6 | Shared contract |
| Prisma | 7.10 | Not 8, which is a release candidate; the npm default tag points to it |
| PostgreSQL | 18 | Not 19, which has only its first release |
| React | 19.3 | Web interface |
| Vite | 8.4 | Web interface build |
| TanStack Query | 5.108 | API data |
| TanStack Router | 1.171 | File-based routes |
| shadcn/ui, Tailwind CSS | 4.24, 4.3 | Components copied into the repository, on Base UI, with CSS variables. Style Vega, base colour `zinc` ([design](../ux-system-palaestra-v1/DESIGN.md#colors)) |
| Base UI | 1.10 | The shadcn/ui default. Do not mix with Radix components |
| Lucide | 1.95 | The only icon library |
| react-i18next | 18.0 | Interface text |
| ESLint, Prettier | 10.17, 3.10 | |
| Vitest, Playwright | 5.1, 1.66 | Unit tests, browser tests |
| pnpm | 12.30 | |
| Caddy | 2.11 | |

## Structural seed and operations

```text
contracts/
  proto/          gRPC contract
  web-api/        shared TypeScript package
  game-files/     format of the converted game files
server/           Cargo workspace
  crates/         protocol, gamefiles, gsc, engine, control, server
converter/        build recipe and patches of the converter (E07)
api/              NestJS
webapp/           React
docker/           images and Compose files
package.json, pnpm-workspace.yaml    api, webapp and contracts/web-api
```

```mermaid
erDiagram
    ACCOUNT ||--o{ SESSION : opens
    ACCOUNT ||--o{ CHANGE_HISTORY_ENTRY : authors
```

A history entry keeps its author's name after the account is deleted.

**Containers.** The default Compose file starts four containers on one host, after a converter that runs once and stops (AD-17).

| Container | Public port | Volume |
|---|---|---|
| Game server | Game port, UDP | Settings file; converted game files, read-only |
| Converter, runs once | None, no network | Original game files, read-only; converted game files |
| Management API | None | None |
| PostgreSQL | None | Database |
| Caddy | 80 and 443, TCP | Certificates |

**Environments.** Development runs on the contributor's machine. Production is the host's machine. V1 has no shared staging environment and no paid service.

**Measurements for the maintainer.** At the end of each match, the game server logs one summary. It serves to grade V1 and does not appear in the web interface.

| Measure | Proves |
|---|---|
| Share of updates sent on time: less than 2 ms after the planned time, a skipped update counts as late | OKR-3 |
| Gaps above one interval + 5 ms between two updates, per player, with their cause; longest gap | OKR-1, OKR-3 |
| Position corrections per player | OKR-2 |
| Median display delay per player | OKR-4 |
| Unexpected disconnects; crashes, read from exit codes | OKR-1 |
| CPU, memory and bandwidth per player | OKR-3 counter-metric |

**Gaps between updates.** The game server measures a gap when the update leaves. The simulated client also records the gaps it sees. A gap seen only by the client is investigated, but it does not count against the server: the load tool can stall too. For each gap, the game server logs the planned time, when the simulation thread woke, when the work ended and when the update left, with the container's CPU throttling and the machine's stolen CPU time.

| Cause shown by the log | Load test | Real match |
|---|---|---|
| The server's work, its threads or its own CPU limit | FAIL | Logged as a server defect to fix |
| The machine was taken away from the server | INVALID: reported, then repeated once. A second INVALID means that this machine cannot host the test | Logged, not a server defect |
| Unknown | FAIL | Logged as a server defect to fix |

The limit means "the client has no data left". It is not a proven visible freeze: in a real match, a server defect makes the match not clean only when someone noticed it (PRD, OKR-1). The load test accepts none. Shared pipeline machines pause at random, so the pipeline checks the send logic with a replaced clock and never asserts real time.

**Coherence checks.** The load test fails on a state that the rules of the game forbid. Most of these rules are also tests of the server, where the cause is known. The list is a minimum: each epic adds its own when it is sliced, and a bug found in play adds a test when a test can detect it.

| Epic | First checks |
|---|---|
| E01 | Game time and update numbers always move forward by the expected step; no player moves farther than the rules allow, except at a spawn; on an open synthetic world, no player appears or disappears without a join or a leave; the held weapon never changes; no death. In the test suite, what each client decoded equals what the server meant to send |
| E02 | Each weapon or ammunition change follows a command or a game event; each health loss follows a hit; each death has a cause; each respawn follows a death |
| E03 | Score, time, class, killcam and next match stay coherent over full matches |
| E04 | An honest player is never corrected or refused |

**Resource gate.** In the alpha load test, 18 simulated clients play a match at 60 updates per second. On the same machine, the game server uses less CPU and memory than the original server under Wine with the real players available. The original server runs with no CPU or memory limit. This comparison closes the alpha; the one made at the end of E01 is only indicative, because Palaestra then runs neither shots nor killcam. The comparison records both player counts. The simulated client never connects to the original server: it could look like an attempt to probe the anti-cheat. The simulated client is a tool in the `server/` workspace: the test needs no real players, and V1 has no bots.

[ASSUMPTION: the target is 1 vCPU and 512 MB for the game server, and 1 GB of memory for all containers.] One reading of the original server showed about 90 % of one core and 1 GB, with an unknown number of players.

## Contract index

| Contract | Status | Owning epic | Canonical path |
|---|---|---|---|
| Game server control (gRPC) | To create | E01 creates it with server settings; E03 and E05 extend it | `contracts/proto/` |
| Converted game files: folder layout and file formats | To create | E01: story 2 describes the scripts and the object list, story 3 the collision | `contracts/game-files/` |
| Web interface routes | To create | E06 creates it with accounts; E05 extends it | `contracts/web-api/` |

## Capability map

| Epic | Location | Governed by |
|---|---|---|
| E01 Join and move | `protocol`, `gamefiles`, `gsc`, `engine`, `control` | AD-1, AD-2, AD-5, AD-8 to AD-12 |
| E02 Shoot and kill | `engine` | AD-1, AD-8, AD-9, AD-10 |
| E03 Complete free-for-all match | `gsc`, `engine`, `control` | AD-1, AD-2, AD-5, AD-8, AD-9, AD-10 |
| E04 Cheat hardening | `protocol`, `engine` | AD-1, AD-8, AD-9, AD-10 |
| E05 Web administration | `control`, `api/`, `webapp/`, `contracts/` | AD-2 to AD-7, AD-9 to AD-11, AD-14, AD-16 |
| E06 Accounts and change history | `api/`, `webapp/`, `contracts/web-api/` | AD-2, AD-3, AD-4, AD-6, AD-13 to AD-16 |
| E07 Hosting | `docker/`, `converter/`, documentation | AD-4, AD-5, AD-7, AD-12, AD-13, AD-15, AD-17 |

## Explicitly deferred decisions

| Decision | Owner | Trigger |
|---|---|---|
| Format of the converted game files, script interpreter design, field table storage and update procedure | E01 | First E01 stories |
| How hits account for each player's delay | E02 | E02 design |
| How the server records and replays the killcam | E03 | E03 design |
| The tool's name and fixed commit, written with the recipe after a review of the parts it uses, and how it detects files that are already converted | E07 | E07 design |
| Form library | E05 | First settings screen |
| Session library, session limits, sign-in attempt limits | E06 | E06 design |
| Compose mechanism that switches to external-proxy mode | E07 | E07 design |
| Database backup and upgrade procedure | E07 | Before the hosting documentation |
| Automatic rate per player, at high update rates and high ping | After V1 | PRD question OQ-3 answered |

## Open questions

- Does Let's Encrypt issue an IP certificate to Caddy without a manual step? [Caddy issue 7399](https://github.com/caddyserver/caddy/issues/7399) reported a refusal and was closed as completed in April 2026. E07 confirms it with a test; without it, a host with no domain gets the browser warning.
- Do 18 players at 60 updates per second fit one simulation thread, with 0 server-caused gaps? The E01 load test answers it, with PRD question OQ-2.
