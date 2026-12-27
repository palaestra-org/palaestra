---
id: 8
type: story
title: "The host sets up the server from the command line"
parent: epic-join-and-move
covers: ["E01-REQ-34", "E01-REQ-35", "E01-REQ-36", "E01-REQ-37", "E01-REQ-38", "E01-REQ-39", "E01-REQ-40", "E01-REQ-41", "E01-REQ-56"]
okrs: []
invariants: ["INV-4", "INV-8"]
context: ["docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md"]
after: [1, 2]
refined: true
hitl: true
risk: medium
---

# The host sets up the server from the command line

## Description

The host sets the name, password, slots and update rate with a command-line client, and only friends with the password can join. The maintainer checks the messages in a real client.

## Requirements

- **E01-REQ-34 — Settings from the command line:** WHEN the host changes the name, password, slots or update rate with the command-line client, the game server shall save the change.
- **E01-REQ-35 — Refused setting:** IF a setting change is invalid, THEN the game server shall return a typed error and keep the settings file unchanged.
- **E01-REQ-36 — No valid settings:** IF the settings file is missing or unreadable, THEN the game server shall answer gRPC and refuse players until it receives valid settings.
- **E01-REQ-37 — Next-match settings:** WHEN a match starts, the game server shall apply the saved name, slots and update rate.
- **E01-REQ-38 — New password:** WHEN the host changes the password, the game server shall require the new password from the next join.
- **E01-REQ-39 — Wrong password:** IF a player joins with a wrong password, THEN the game server shall refuse the player with a message that names the cause.
- **E01-REQ-40 — Server full:** IF every configured slot is taken, THEN the game server shall refuse the next player with a message that names the cause.
- **E01-REQ-41 — Recent refusals:** WHEN the host asks for recent refusals, the command-line client shall print the time and cause of each refusal.
- **E01-REQ-56 — No game files:** IF a required converted game file is missing or unreadable, THEN the game server shall answer gRPC, report the file and refuse players.

## Invariants & Boundaries

- Binding invariants: `INV-4` (private server), `INV-8` (settings apply at the next match)
- Binding architecture decisions: `AD-2` (one gRPC service), `AD-5` (the game server owns its settings), `AD-6` (a history entry exists before the action), `AD-9` (one thread owns the world), `AD-10` (crate boundaries), `AD-11` (field tables chosen by checksum), `AD-12` (converted game files read at startup, in memory only)
- Must not change: The join of story 1 for a client with the right password.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-34 | Change each of the four settings | The command prints the saved value; it survives a restart | Integration test, then command line |
| AD-6 | A change with the command-line client | The server log gives the change with the name `command-line` | Integration test |
| E01-REQ-35 | 0 and 19 slots; rate 0; empty name | A typed error for each; the file is unchanged | Integration test |
| E01-REQ-36 | No file; a damaged file | gRPC answers; players are refused; valid settings open the server | Integration test |
| E01-REQ-37 | New name, slots and rate during a match | No change now; applied when the server starts its next match | Integration test |
| E01-REQ-38 | Password changed with one player connected | The player stays; the next join needs the new password | Integration test |
| E01-REQ-39 | Wrong password | The real client shows the cause | Integration test, then a real client |
| E01-REQ-40 | Slots set to 1; a second player joins | The real client shows that the server is full | Integration test, then a real client |
| E01-REQ-41 | After the refusals above and one unknown checksum | Each refusal with its time and cause; no password | Integration test |
| E01-REQ-56 | No converted game files mounted; then one damaged file | gRPC answers and names the file; players are refused | Integration test |
| Interrupted write | Server killed 100 times while it saves | The file holds the old or the new settings, never a part | Integration test |
| Contract check | A trial pull request that removes a field from the contract | The pipeline fails and names the field | Person on GitHub |

Verify: On a server with no settings file, the maintainer sets everything from the command line, joins with the password and is refused with a wrong one.

## References

- parent — docs/initiative-palaestra-v1/tickets/epic-join-and-move/epic-join-and-move.md, section Requirements
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Invariants and decisions (AD-2, AD-5, AD-6, AD-9, AD-10, AD-11, AD-12)

## Notes

- Decision (2026-12-22): this story creates the gRPC contract in `contracts/proto/` and the `control` crate. The server settings are the first content; E03 and E05 extend it.
- Decision (2026-12-22): the start without game files is built here (AD-12). Later tests of the management API and the web interface use the real server this way.
- Decision (2026-12-22): in E01 a match starts when the server starts, or when a server without settings receives valid ones. E03 adds the next match.
- Assumption: the accepted update rates are 20 to 125 per second. The PRD names 60 as the default and 125 as the stretch, but no limits.
- Assumption: the server refuses an empty password, because AD-5 rules out an open server without a password.
- Decision (2026-12-22): the contract carries a history entry identifier and an account name for each change. The command-line client sends the name `command-line` and no identifier; the change appears in the logs only (AD-6).
- Decision (2026-12-23): each unit check above exists as a failing test before its code. Integration tests come with the code, in the same pull request. Both run after a `git clone`, with no manual setup and no game files.
- Decision (2026-12-22): this story creates the gRPC contract, so it also adds the contract's lint and breaking-change check to the pipeline of story 12.
