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
| `converter/` | build recipe and patches of the game file converter (E07)      |
| `api/`       | management API (TypeScript, NestJS)                            |
| `webapp/`    | web interface (TypeScript, React)                              |
| `contracts/` | gRPC contract (server ↔ API), zod contract (API ↔ web interface), format of the converted game files |
| `docs/`      | specs, architecture, BMad planning artifacts and stories       |
| `docker/`    | images and Compose files (server, API, PostgreSQL, Caddy)      |

Most directories do not exist yet. Create them only when the task needs them.

## Language

- Write everything that lands in the repository in English: code, comments,
  docs, specs, tickets, commit messages and pull requests.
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

## Specs and code

- **Merged code and its tests are the reference** for what the software does:
  values, formats, behaviour. When a document disagrees, the document is out
  of date.
- **Invariants (INV) and architecture decisions (AD) are rules, not
  descriptions.** Code that breaks one is a bug. To change a rule, change it in
  the same pull request, with a maintainer's agreement.
- **A change to existing code needs no ticket and no spec.** Write the code, its
  tests and a clear pull request description. With BMad, call `bmad-build`
  directly with the request.
- **Write tickets first only** for a new epic, or for a change to an invariant,
  an architecture decision or the scope.
- **From E02 on, a story is one entry in `tickets.toml`:** title, what it
  brings, how to check it, and the fields the tools need. Write a separate story
  file only when the story is high risk. E01 keeps its detailed files.
- **Prepare an epic just before building it,** with what the previous one
  taught. Do not write the stories of later epics in advance.
- **The pull request is the record of a feature.** Do not go back through the
  brief, PRD, epic and stories to describe it again.
- **A delivered story or plan is an archive.** Do not update it when the code
  changes.
- **After V1, three documents stay up to date:** this file, the architecture
  spine and `DESIGN.md`. The invariants then move from the PRD to the spine. The
  brief, PRD, epics and stories become archives.
- **Do not copy a rule from one document to another.** Link to it, except where
  a ticket template needs the text.
- **BMad is recommended for contributors, not required.** Suggest `bmad-build`
  for anything beyond a small fix. Never block a pull request only because
  it was built without BMad: the pull request template already asks for the
  record of the change.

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
- Write idiomatic Rust with our own structure. Work only from written interface
  notes (formats, field sizes, message order) and from measurements made in the
  game.
- Never open, copy or translate original, decompiled or leaked code, or debug
  symbols, while writing Palaestra code. If the notes lack something, stop and
  ask the maintainer.
- Follow the
  [consistency conventions](docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md#consistency-conventions)
  of the architecture spine: file size, repeated code, logs, dependencies.
- Game logic runs through a GSC interpreter that executes the original
  scripts; engine builtins are reimplemented in Rust.
- Game scripts and clip maps belong to Activision. The converter prepares them
  from the host's own copy of the game (AD-17). The server reads the converted
  files into memory at startup, from a mounted volume (AD-12). Never bundle or
  distribute them, original or converted.
- Palaestra's own code does not decrypt game files. Do not write code that does.
  The converter is an existing open-source tool, built on the host's machine.
  E07 adds it; no earlier task does.
- Never send stats commands to the client without an explicit decision from
  the maintainers.

## Testing

- **Tests prove that the feature does what was asked.** Start from what was
  wanted, not from the code. A green pipeline is not the goal.
- **Test the edges, not only the normal case:** nothing, one, the exact limit and
  one past it, too long, cut short, repeated, out of order, refused. Before you
  finish, break the code on purpose: a test must fail.
- **Test first.** Write the unit test, see it fail for the expected reason, then
  write the smallest code that passes, and clean up. A bug fix starts with a
  test that shows the bug.
- **Unit tests** cover our own logic, one part at a time, without network or
  database.
- **Integration tests** cover several parts together, in the same pull request
  as the code. They never depend on outside infrastructure: no shared server, no
  remote service, no account. A test that needs a database starts its own, for
  example with Testcontainers, and removes it at the end.
- Mark the parts of each test with `// Arrange`, `// Act` and `// Assert`.
- One behaviour per test, and its name says which one. If no mistake of ours
  could make a test fail, do not write it.
- Work out expected values by hand. Never copy them from what the code returned,
  and never change one to turn a test green without saying why.
- Use invented data only. Every test runs after a `git clone`, without game
  files.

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
- Check Plutonium's rules before listing a server publicly.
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
