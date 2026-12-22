# AGENTS.md

Instructions for AI coding agents working in this repository. `CLAUDE.md`
imports this file; keep a single source of truth here.

## Orientation

Palaestra is an open-source dedicated server for T6 (Black Ops 2) that
Plutonium clients can join. It is a ground-up rewrite in Rust: no Wine, no
original server executable. It ships as Docker images. The project is at a
very early stage.

This is a monorepo:

| Directory    | Content                                                        |
|--------------|----------------------------------------------------------------|
| `server/`    | Rust workspace: dedicated server, GSC virtual machine, fastfile reader |
| `api/`       | management API (not Rust; TypeScript expected)                 |
| `webapp/`    | web interface                                                  |
| `contracts/` | server ↔ API contract (protobuf or OpenAPI)                    |
| `docs/`      | specs, architecture, BMad planning artifacts and stories       |
| `docker/`    | images and Compose files (server, API, stats database)         |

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

## Workflow

- Trunk-based: `main` is protected and only changes through pull requests.
- One task = one session and one short-lived branch. Branch from an
  up-to-date `origin/main`, keep the change small, open a pull request to
  `main`.
- Work on the branch in the main checkout. Use a git worktree only when
  several sessions or agents work on the repository in parallel: a worktree
  copies the whole checkout to disk for nothing otherwise.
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
  Add `Refs:` or `BREAKING CHANGE:` footers when relevant.
- PR titles and descriptions follow the same rules, since they become the
  squashed commit.
- Label every pull request when opening it (`gh pr create --label ...`): one
  `area: <scope>` label per area touched, plus `documentation`,
  `breaking change` or `dependencies` when they apply. Use only existing
  labels; maintainers manage the label set.
- Do not assign yourself or the author to a pull request: reviewers come from
  `.github/CODEOWNERS`. Assignees are for issues (who works on them) and for a
  maintainer who takes charge of a contributor's pull request.
- Always show the full commit message to the user and wait for explicit
  approval before running `git commit`.
- Never add a `Co-Authored-By` line, and never mention Claude, Anthropic, AI or
  AI generation in commits, pull requests, issues or comments.

## Technical principles

- The Plutonium client is frozen: network compatibility must be bit-exact.
  Field tables, encodings and checksums must match what the client expects.
- Write idiomatic Rust. Do not mirror the original engine's structure: the
  original code is a specification of formats and behaviour, not a model to
  copy.
- Game logic runs through a GSC interpreter that executes the original
  scripts; engine builtins are reimplemented in Rust.
- Game scripts and clip maps belong to Activision. The server extracts them at
  startup from the fastfiles of the player's own installation, mounted as a
  volume. Never bundle or distribute them.
- Never send stats commands to the client without an explicit decision from
  the maintainers.

## Never commit or publish

- Executables, DLLs and PDB files.
- GSC dumps, fastfiles (`.ff`) or any other game asset.
- Packet captures (`.pcap`, `.pcapng`): they contain player xuids and account
  checksums.
- The Plutonium server key. Keep it in an untracked `.env`, and never print it
  in logs, terminal output or messages.
- Code from gsc-tool (GPL). It was used only as a reference for formats;
  reimplement from the format, never from its code.
- Anything from the private sibling folders `research/`, `poc/` or `tools/`.

## Conduct

- Do not bypass, weaken or probe Plutonium's anti-cheat.
- Check Plutonium's rules before listing a server publicly.
- Separate what was observed from what is assumed, in code comments, docs and
  reports.
- Remove containers, images and test files once they are no longer needed.

## Out of scope unless explicitly asked

- CI configuration (`.github/workflows/`).
- Release configuration (release-please, the chosen release tool, which will
  need a GitHub App).
- The scope of the first release (V1).
