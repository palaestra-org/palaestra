# Code and tests

How we write code, how we test it and what we measure. Read this page before you
write or review code. The decisions behind it are in the
[architecture](architecture.md).

- [Code conventions](#code-conventions)
- [Writing a test](#writing-a-test)
- [What the tests prove](#what-the-tests-prove)
- [Quality of the web interface](#quality-of-the-web-interface)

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

## Writing a test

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

## What the tests prove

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

## Quality of the web interface

Two tools, because they see different things:

- **axe-core, in the browser tests,** checks accessibility in every state of a
  screen: a window that is open, an error, the light and dark themes. It must
  report nothing.
- **Lighthouse, on each screen as it loads,** covers the rest.

Every pull request that touches the web interface checks all its screens, not
only those it changes: a shared button or colour can break another screen. The
pipeline opens them with a fake API and invented data.

| Lighthouse category | Target to start with |
|---|---|
| Accessibility | 100, since axe-core already accepts no fault. A lower score fails the check |
| Best practices | 90 or more. A lower score fails the check |
| Performance | 90 or more on a computer, on the median of several runs. Reported, never blocking: shared machines are too uneven |

The other categories are off. The first real screens confirm these targets, which
can then go up. These tools run on our side only: the interface measures nothing
about the people who use it.
