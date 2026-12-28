# Architecture

The rules Palaestra never breaks, the decisions taken, and why. It stays high
level: values, formats and exact behaviour live in the code and its tests.

This is a living document. A pull request that takes or changes a decision also
changes this page, with a maintainer's agreement. Code that breaks a rule or a
decision written here is a bug.

- [Rules](#rules)
- [The parts](#the-parts)
- [Game server](#game-server)
- [Settings](#settings)
- [Game files](#game-files)
- [Management API and web interface](#management-api-and-web-interface)
- [Hosting](#hosting)
- [Tests and measurements](#tests-and-measurements)
- [Code conventions](#code-conventions)
- [Technologies](#technologies)
- [Not decided yet](#not-decided-yet)

## Rules

- **Exact compatibility.** Players join with the Plutonium client they already
  have and install nothing else. The server adapts to the client: it sends only
  messages that the client accepts, bit for bit.
- **No game content.** Palaestra never bundles or distributes game scripts,
  fastfiles, maps or any other game asset, original or converted.
- **The server decides.** When a client reports a position, a hit or a game
  state that differs from the server's own result, the server keeps its own.
- **The player's profile is never touched.** The server sends no stats command
  to the client. Script functions that write stats exist and send nothing.
  Changing this needs Plutonium's written agreement and a maintainer's explicit
  decision.
- **Private by default.** Players join by address, and the server does not
  register with the Plutonium server list. A public listing is planned for
  later, preferably with Plutonium's written agreement. It must not touch the
  player's profile.
- **No file to edit.** The host changes every setting from the web interface,
  without editing a file or restarting a container by hand.
- **Every change leaves a trace.** The web interface records who changed a
  setting or ran an administration action, what it was, and when.
- **Settings apply at the next match.** A match keeps the settings it started
  with. The password is the one exception, see [Settings](#settings).

## The parts

```mermaid
flowchart LR
    Client[Plutonium client] <-->|game protocol, UDP| Server[Game server]
    Original[(Host's game files)] -->|read-only| Converter[Converter, runs once]
    Converter --> Files[(Converted game files)]
    Files -->|read-only| Server
    Server --- Settings[(Settings file)]
    Browser -->|HTTPS| Proxy[Caddy, or the host's own proxy]
    Proxy -->|HTTP, private| API[Management API]
    API -->|gRPC, internal network| Server
    API --> DB[(PostgreSQL)]
```

The **game server** simulates the match and works alone. The **management API**
adds people: accounts, sessions, history and the web interface. A match survives
the absence of the management API.

| Data | Owner |
|---|---|
| Match, players, current and next settings | Game server |
| Accounts, sessions, change history | Management API |
| A player's classes | The player's client; the server reads them and stores nothing |
| Original and converted game files | The host |

## Game server

**The code depends in one direction.** A Rust crate can only use the crates it
declares, so the compiler enforces it. The simulation and the script interpreter
know nothing about the network or about async tasks.

```mermaid
flowchart TD
    server[server: assembles everything] --> control[control: gRPC, settings file]
    server --> protocol[protocol: messages, field tables, connections]
    server --> engine[engine: world, movement, hits, script builtins]
    server --> gamefiles[gamefiles: converted game files]
    engine --> gsc[gsc: script interpreter]
```

**One thread owns the world.** Network and gRPC tasks exchange messages with it
and never touch the world. This avoids locks, and the same inputs always give
the same match, so a test can replay it. Assumption: one thread is enough for 18
players at 60 updates per second. The load test checks it.

**Three clocks.** Each one runs at its own pace, so the update rate never changes
how the game behaves:

- the original scripts run 20 times per second, the pace they expect;
- movement and shots are applied as soon as a player's input arrives, because
  that is the delay players feel. The scripts learn of a hit at that moment;
- updates leave at the rate the host chose, with moving objects advanced to the
  time of each update. Send times are planned from a fixed origin, so that delays
  never add up.

**An update builds only on one the client still holds.** The client keeps its
last 16 updates and stays silent when it cannot decode one. The server builds on
a recent update that the client acknowledged, or sends a full one.

**Field tables decide compatibility, not the version number.** The server picks
its field tables from the checksum the client sends, and refuses an unknown one
with a clear message. A Plutonium update that leaves the tables alone keeps
working. The web interface shows recent refusals.

**A restart is a process exit.** The server exits with a dedicated code and the
container's restart policy brings it back. Crashes and requested restarts share
one tested path, no state is left over, and nothing needs access to Docker.

## Settings

**The game server owns its settings.** They live in one file that only the
server writes, in one atomic step. It checks each change first and explains a
refusal. The management API reads and changes settings through gRPC and keeps no
copy, so two copies can never disagree.

- **Password:** a new one applies to the next player who joins. Connected
  players stay.
- **Slots limit who may join, never who may stay.** With fewer slots than
  connected players, nobody is removed: any choice of who leaves would be unfair.
  New players wait until there is room.
- **No valid settings, no players.** The server starts, answers gRPC and refuses
  players until it receives valid settings. It is never open without a password
  by accident.

## Game files

**The server reads converted files, never the original ones.** It reads them at
startup, read-only, keeps them in memory and writes no game asset to disk. The
format is described in [`contracts/game-files/`](../../contracts/game-files/README.md).
When a file is missing or unreadable, the server starts anyway, names the file
and refuses players: a clear message helps more than a container that restarts in
a loop.

**The converter is an existing open-source tool.** It is built on the host's
machine from its source, at one fixed commit, with our patches. It runs once
before the game server, with no network, the original files read-only and one
folder to write to. The repository holds only the build recipe, the patches and
their licence. We publish neither a built converter nor a copy of its source.
It arrives with the hosting milestone, not before.

## Management API and web interface

**gRPC links the API and the game server.** The contract is in
`contracts/proto/`. The service has no authentication of its own, so its port is
never published. The API is its only client, apart from a command-line client in
the server's image, which requires access to the machine.

**The API is the only backend of the web interface.** It serves the pages and
the routes on one port, on the same origin, without CORS. The browser never
reaches the game server or the database.

**The web interface and the API share one contract.** `contracts/web-api/`
defines each route once, with zod schemas. Both sides import it, so a change
breaks the build and not a running page. The API checks every request with it,
and the web interface calls routes only through one typed client. A test fails
when a route that accepts input has no schema.

**PostgreSQL belongs to the API.** The game server never connects to it.
Statistics, planned for later, will use the same database.

**History first, action second.** The API writes a pending entry, calls the game
server, then marks the entry applied or failed. A crash in between leaves a
visible entry, not a missing one. The server logs the author's name with each
change. An entry keeps this name after the account is deleted. A change made
with the command-line client appears in the server's logs only.

**Sessions live on the server.**

- The browser holds only a random identifier, in a cookie that is `HttpOnly`,
  `Secure` and `SameSite=Strict`. It changes at each sign-in.
- A session ends at sign-out, with its account, after a time without use, and
  after a maximum time.
- Every route needs a session unless it is marked public.
- Requests that change something have their `Origin` checked.
- Passwords are hashed with argon2id. Sign-in attempts are limited per address
  and per account.

**The first administrator proves access to the machine.** While no administrator
exists, the API prints a one-time setup code in its logs and asks for it.
Otherwise a stranger could open the address first. A command in the API's
container resets an administrator's password.

## Hosting

- **One command starts everything:** the converter once, then the game server, the
  management API and the database, from one Compose file.
- **An IP address is enough.** Players join the game by address, and the host
  opens the web interface the same way. A domain name is optional.
- **Over a network, the web interface always uses HTTPS,** so that a password
  never travels in clear text. Caddy, a small web server, is there only for that.
- **Caddy is optional.** It starts by default, for a host who has nothing in
  place. Without it, the web interface answers on the machine itself only, so it
  is never exposed without HTTPS by mistake.

| Situation | Caddy | The web interface opens at |
|---|---|---|
| A server with nothing in place | Ours | `https://` and the server's domain or IP address |
| A server that already has Caddy, nginx or another proxy | Theirs. Ours does not start, since both would need the same ports | The address chosen in their proxy |
| A test on one's own computer | None | `http://localhost` |

- With a domain, or a public address when possible, the browser trusts our Caddy
  at once. Otherwise, such as on a local network, it shows a warning to accept.
- The API trusts forwarded headers only from the proxy in front of it.
- Only the game port and the web ports are open to the outside.
- Production is the host's machine. There is no shared staging environment and
  no paid service.

### Known weakness: game traffic is not encrypted

The client imposes the form of the traffic between a player and the game server.
Palaestra cannot encrypt it, since the client could not read it. Someone placed
between the two, such as on the same public Wi-Fi, can read it, game password
included, and could try to change it.

- **Recommendation:** unless everyone is on the same private network, play through
  a VPN shared by the group, and join with the server's address on that VPN.
  Nothing changes in Palaestra.
- The game password only keeps strangers out of a match and opens nothing else.
  Use one that serves nowhere else.
- The hosting documentation says all of this to hosts.

The web interface is not concerned: it uses HTTPS and has its own accounts.

## Tests and measurements

How to write a test is in [`AGENTS.md`](../../AGENTS.md#testing). These points
come on top:

- **A green suite does not prove compatibility.** The code, the tests and the
  simulated client share one reading of the format, and its mistakes. Work that
  changes what the server sends, accepts or simulates ends with a person playing
  with the real client.
- **A simulated client** joins, plays and leaves like a real one. It fails its
  run when it receives an update it could not decode, a stats command, or a state
  the rules of the game forbid, such as a player who jumps across the map.
- **Simulated clients never connect to the original server.** That could look
  like an attempt to probe the anti-cheat.
- **Real time is judged on a dedicated machine only.** Shared pipeline machines
  pause at random, so the server reads time from a clock that tests replace.
- **The server reports, not the eye.** At startup it logs what it read and what
  is missing. After each match it logs the share of updates sent on time, gaps
  and their cause, position corrections, display delay, disconnects and cost.
- **These reports never identify anyone:** no player name, account, input or
  position. The server never records anyone's play.
- **A gap in the updates is the server's fault unless the log proves
  otherwise,** for example a machine taken away by its host.
- **One pipeline per application.** It runs only when a pull request touches that
  application or a contract it uses. No check is mandatory for GitHub, since one
  that does not start would block the merge. Maintainers do not merge a red pull
  request, and a red `main` is repaired first.
- **End-to-end tests stay few.** An unstable one is repaired or removed, never
  retried until green.

## Code conventions

| Subject | Convention |
|---|---|
| File size | One subject per file, under 500 lines. Generated files and tables of data are exempt |
| Rust unit tests | In a `tests` module at the end of the file they test. When they take it past 500 lines, the module moves to its own file, such as `connection/tests.rs` |
| Repeated code | Look for an existing helper before writing one. Code that two modules need is written once. Tests may repeat themselves when that keeps them easy to read |
| Interface text | Every text goes through the translation library. English is the only language for now |
| Colours | Components use theme variables, never a fixed colour |
| Data in the web interface | TanStack Query holds what comes from the API. Components never fetch in `useEffect` |
| Generated files | Committed only when their tool requires it. The gRPC code is generated at build time |
| Dependencies | Before adoption, check that the project is active, has a stable release and works with the rest. No experimental library |
| Packages | pnpm only, with `--frozen-lockfile` in images and pipelines |
| Dates and durations | UTC, ISO 8601 in REST. A duration carries its unit in its name |
| Logs | Structured lines on standard output. Never a password, a setup code after use, a session identifier or a player's account checksum |

## Technologies

The lock files and toolchain files hold the versions. Take the newest stable
version that the rest supports, never a release candidate.

| Part | Choice |
|---|---|
| Game server | Rust, tokio for the network, tonic for gRPC |
| Management API | Node.js LTS, TypeScript, NestJS with Express, Prisma, PostgreSQL, ts-proto |
| Contracts | buf for gRPC, zod for the web |
| Web interface | React, Vite, TanStack Query and Router, react-i18next |
| Look | shadcn/ui on Base UI, not mixed with Radix; Tailwind CSS; Lucide, the only icon library |
| Checks | ESLint, Prettier, Vitest, Testing Library, Testcontainers, Playwright, axe-core |
| Hosting | Docker Compose, Caddy |

## Not decided yet

| Question | Decide |
|---|---|
| How hits account for each player's delay | Before shots |
| How the server records and replays the killcam | Before the killcam |
| Which address the live match shows: the server does not know its public one | Before the live match screen |
| How often the live match receives scores and time | Before the live match screen |
| Form library | With the first settings screen |
| Session library, session limits and sign-in limits | Before accounts |
| Can a member change their own password? | Before accounts |
| Which certificate a host with a public address and no domain gets without a manual step | With hosting |
| How a host starts the Compose file without our Caddy | With hosting |
| How the converter knows that files are already converted | With hosting |
| How the database is saved and upgraded | Before the hosting documentation |
| How images and releases are numbered | Before the first release |
