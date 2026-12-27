---
title: "Every pull request runs the server's tests"
type: feature
ticket: '12'
created: '2026-12-27'
status: built
baseline_revision: 'efbcdd5570f1a7f3be76d214670880ec04dc223d'
route: oneshot
route_source: pinned
risk: low
review: thorough
review_source: pinned
lenses_ran: [blind-hunter, edge-case-hunter, verification-gap, intent-alignment]
review_loop_iteration: 0
context: ["docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md"]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E01-REQ-58, E01-REQ-59, E01-REQ-60, E01-REQ-61, INV-2

**Problem:** Nothing runs on a pull request yet, so a broken build or a failing test can reach `main` unseen. Every later story writes its tests first and needs a place to run them.

**Approach:** Create the Rust workspace with one empty crate, `protocol`. One GitHub Actions workflow, `server-ci.yml`, starts when a file of the server changes and runs format, build, lint and tests. No game code, no release configuration, and no change to the CodeQL settings.

</frozen-after-approval>

## Implementation Notes

- One-shot because the ticket already holds every decision.
- The maintainer removed the refusal of forbidden files on 2026-12-27: `.gitignore` and the review are enough. A first version of that check was built and reviewed, then deleted.
- On 2026-12-27 the maintainer asked for one workflow per application, no local script, and a path filter instead of a mandatory check.
- Build runs before lint, because lint also stops on a build error.

## Review Triage Log

Four lenses, one pass, on the version that still held the forbidden files check. Its findings on that check are void. The others:

| Finding | Verdict | Outcome |
| --- | --- | --- |
| No run when a pull request is retargeted to `main` | low | Rejected: no check is mandatory, so nothing stays blocked, and the merge runs the checks |
| README omits the C compiler that Rust needs on Linux | medium | Patched |
| No Dependabot entry for cargo | low | Left to story 1, which adds the first dependency |
| No run when the branch conflicts with `main` | false | GitHub already blocks the merge until the conflict is solved |

## Verification

**Commands, in `server/`:**
- The four commands of `server-ci.yml` -- expected: they pass, on a fresh clone too
- The same with, one at a time, bad format, a build error, a lint warning and a failing test -- expected: the matching command fails

**On GitHub, with trial pull requests:**
- The cases of the ticket's Verification table.
