# AGENTS.md

Instructions for AI coding agents working in this repository. `CLAUDE.md`
imports this file; keep a single source of truth here.

## Orientation

Palaestra is an open-source dedicated server for T6 (Black Ops 2) that
Plutonium clients can join. It is an independent server written in Rust: no
Wine, no original server executable. It ships as Docker images. The project is
at a very early stage.

This is a monorepo:

| Directory    | Content                                                        |
|--------------|----------------------------------------------------------------|
| `server/`    | Rust workspace: dedicated server, GSC virtual machine, converted game file reader |
| `converter/` | build recipe and patches of the game file converter            |
| `api/`       | management API (TypeScript, NestJS)                            |
| `webapp/`    | web interface (TypeScript, React)                              |
| `contracts/` | gRPC contract (server ↔ API), zod contract (API ↔ web interface), format of the converted game files |
| `docs/`      | roadmap, to-do list, architecture, design and brief            |
| `docker/`    | images and Compose files (server, API, PostgreSQL, Caddy)      |

Most directories do not exist yet. Create them only when the task needs them.

## Language

- Write everything that lands in the repository in English: code, comments,
  docs, commit messages and pull requests.
- Talk with the user in the language they write in, unless their personal
  rules say otherwise.

## BMad Method

- BMad skills are vendored in `.agents/skills/`, which Codex and OpenCode
  read, and pinned in `skills-lock.json`. `.claude/skills/` holds one link per
  skill for Claude Code. Update them with the `bmad` skill (`bmad setup`),
  never by hand-editing skill files.
- On Windows, Git may check the links out as text files. Turn on Developer
  Mode, then run `git config core.symlinks true` and
  `git checkout -- .claude/skills`.
- Shared BMad settings live in `_bmad/config.toml`; team overrides in
  `_bmad/custom/*.toml`. Personal overrides go in `_bmad/custom/*.user.toml`,
  which is gitignored. Never commit a `*.user.toml` file.
- BMad writes planning output to `docs/` and test artifacts to
  `docs/test-artifacts/`.

## Documents and decisions

| Document | Holds |
|---|---|
| [`docs/roadmap.md`](docs/roadmap.md) | What we want, and the checks that prove it |
| [`docs/todo.md`](docs/todo.md) | What remains in the current milestone |
| [`docs/architecture/architecture.md`](docs/architecture/architecture.md) | The rules never broken, the decisions taken and why |
| [`docs/architecture/code-and-tests.md`](docs/architecture/code-and-tests.md) | How we write and test code |
| [`docs/design/`](docs/design/screens.md) | The Dromos design system and the behaviour of the screens |
| [`docs/brief/brief.md`](docs/brief/brief.md) | The problem, and who the project is for |

- **Merged code and its tests are the reference** for values, formats and
  behaviour. When a document disagrees, the document is out of date.
- **The rules and decisions of the architecture are binding.** Code that breaks
  one is a bug. To change one, change the page in the same pull request, with a
  maintainer's agreement.
- **Decide as we go.** Write a decision down in the pull request that takes it,
  in the architecture or the design. Tick or change `docs/todo.md` in the pull
  request that does the work.
- **No detailed specification.** For a big subject, agree on a short plan before
  coding, and do not commit it. For the rest, write the code, its tests and a
  clear pull request description, which is the record of the change.
- **Important code gets an independent review** before its pull request is ready:
  the protocol, the simulation, the scripts, accounts and security. The reviewer
  is not the one who wrote it.
- Keep these documents short and high level. Do not copy a rule from one to
  another: link to it.

## Workflow

- Trunk-based: `main` is protected and only changes through pull requests.
- One task = one session and one short-lived branch. Branch from an
  up-to-date `origin/main`, keep the change small, open a pull request to
  `main`.
- Work on the branch in the main checkout. Use a git worktree only when
  several sessions or agents work on the repository in parallel: a worktree
  copies the whole checkout to disk for nothing otherwise.
- Never rebase or amend a branch once it is pushed: the old and new commits
  end up side by side in the pull request. To bring in `main`, run
  `git merge origin/main`, and only when the branch conflicts with it or needs
  something from it.
- Pull requests are squash-merged: the PR title becomes the commit subject and
  the PR description becomes the commit body.
- Never merge a pull request; a maintainer does.

## Commits and pull requests

- Use Conventional Commits: `<type>(<optional scope>): <subject>`.
  Types: `feat`, `fix`, `docs`, `style`, `refactor`, `test`, `chore`, `perf`,
  `ci`, `build`, `revert`.
- Scopes name the area the change touches: `server`, `api`, `webapp`,
  `contracts`, `infra` (Docker, CI/CD, releases, deployment, repository
  settings) or `tooling` (BMad, agent instructions, dev scripts). Leave the
  scope out when a change spans several areas.
- Subject: lowercase, no trailing period, at most 72 characters.
- Always write a detailed body: what changed and why, wrapped at 72 columns.
  Add a `BREAKING CHANGE:` footer when relevant.
- Say things in plain words. No ticket, requirement or rule number in code
  comments, tests, commit messages or pull requests: a reader cannot look them
  up. Link to the document when it helps.
- PR titles and descriptions follow the same rules, since they become the
  squashed commit.
- Label every pull request when opening it (`gh pr create --label ...`): one
  `area: <scope>` label per area touched, plus `documentation`,
  `breaking change` or `dependencies` when they apply. Use only existing
  labels; maintainers manage the label set.
- Do not assign yourself or the author to a pull request: reviewers come from
  `.github/CODEOWNERS`. Assignees are for issues (who works on them) and for a
  maintainer who takes charge of a contributor's pull request.

## Technical principles

- The Plutonium client is frozen: network compatibility must be bit-exact.
  Field tables, encodings and checksums must match what the client expects.
- Write idiomatic Rust with our own structure.
- Never open, copy or translate original, decompiled or leaked code, or debug
  symbols, while writing Palaestra code. When a format or a behaviour is not
  known, stop and ask the maintainer.
- Game logic runs through a GSC interpreter that executes the original
  scripts; engine builtins are reimplemented in Rust.
- Game scripts and clip maps belong to Activision. The converter prepares them
  from the host's own copy of the game. The server reads the converted files
  into memory at startup, from a mounted volume. Never bundle or distribute them,
  original or converted.
- Palaestra's own code does not decrypt game files. Do not write code that does.
  The converter is an existing open-source tool, built on the host's machine. It
  arrives with the hosting milestone, not before.
- Never send stats commands to the client without an explicit decision from
  the maintainers.

## Code and tests

Before you write, test or review any code, read
@docs/architecture/code-and-tests.md in full. It is not optional: it holds the
code conventions, how to write a test and what each test must prove.

Before you choose how something works, read
[`architecture.md`](docs/architecture/architecture.md) too.

## Never commit or publish

- Executables, DLLs and PDB files.
- GSC dumps, fastfiles (`.ff`), converted game files or any other game asset.
- Packet captures (`.pcap`, `.pcapng`): they contain player xuids and account
  checksums.
- The Plutonium server key. Keep it in an untracked `.env`, and never print it
  in logs, terminal output or messages.
- Decompiled or leaked code, debug symbols, and code translated from them.
- Decryption keys of game files.
- Code from other projects, such as gsc-tool (GPL), unless its license allows
  it here and a maintainer agrees.
- Anything from private working folders outside this repository.

## Conduct

- Do not bypass, weaken or probe Plutonium's anti-cheat.
- Do not list a server publicly. It is planned for later, preferably with
  Plutonium's written agreement.
- In code comments and docs, say what the code or the format does. Start a
  guess with "Assumption:", and say when something is not known.
- When you report to the maintainer, say what you checked and what you only
  assume.
- Remove containers, images and test files once they are no longer needed.

## Out of scope unless explicitly asked

- CI configuration (`.github/workflows/`).
- Release configuration (release-please, the chosen release tool, which will
  need a GitHub App).
- The scope of the first release (V1).
