---
id: 1
type: story
title: "A player joins and stands on Nuketown"
parent: epic-join-and-move
covers: ["E01-REQ-01", "E01-REQ-02", "E01-REQ-03", "E01-REQ-04", "E01-REQ-05", "E01-REQ-06", "E01-REQ-07", "E01-REQ-08", "E01-REQ-09", "E01-REQ-52", "E01-REQ-53", "E01-REQ-54"]
okrs: ["OKR-3"]
invariants: ["INV-1", "INV-2", "INV-4", "INV-5"]
context: ["docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md"]
after: [12]
refined: true
hitl: true
risk: high
---

# A player joins and stands on Nuketown

## Description

One real Plutonium client joins the Rust server by address, stands on Nuketown and stays connected in a still world. The maintainer runs the client.

## Requirements

- **E01-REQ-01 — Join by address:** WHEN an unmodified Plutonium client connects to the server address, the game server shall bring the player onto Nuketown.
- **E01-REQ-02 — Stay connected:** WHILE a client keeps answering, the game server shall send updates that this client accepts and acknowledges.
- **E01-REQ-03 (OKR-3) — Send times:** The game server shall compute the time of each update from a fixed origin and the configured update rate.
- **E01-REQ-04 — Delta baseline:** The game server shall build each delta on an update that the client acknowledged, at most 15 messages old.
- **E01-REQ-05 — No usable baseline:** IF no acknowledged update is at most 15 messages old, THEN the game server shall send a full update.
- **E01-REQ-06 — Unknown field tables:** IF the client's checksum matches no known field tables, THEN the game server shall refuse the client with a message that names the cause.
- **E01-REQ-07 — Lost client:** IF a client sends nothing for 30 seconds, THEN the game server shall remove its player and free the slot.
- **E01-REQ-08 — Undecodable packet:** IF the game server cannot decode a packet, THEN the game server shall drop the packet and keep every connection open.
- **E01-REQ-09 — Simulated client:** The simulated client shall join the game server, acknowledge its updates and leave, without a game installation.
- **E01-REQ-52 — Replaceable clock:** The game server shall read time only from a clock that a test can replace.
- **E01-REQ-53 — Client history model:** IF a delta uses a baseline outside the last 16 updates, THEN the simulated client shall fail its run and name the update.
- **E01-REQ-54 (OKR-3) — First load measurement:** WHILE 18 simulated clients stand in the still world, the game server shall report updates sent on time, CPU and memory.

## Invariants & Boundaries

- Binding invariants: `INV-1` (bit-exact client compatibility), `INV-2` (no game assets shipped), `INV-4` (private server), `INV-5` (player profile untouched)
- Binding architecture decisions: `AD-1` (delta baseline inside the client window), `AD-8` (three clocks), `AD-9` (one thread owns the world), `AD-10` (crate boundaries), `AD-11` (field tables chosen by checksum)
- Must not change: Nothing exists yet; later stories replace the still world and the fixed standing point.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-01 | Real client, `connect <address>` | The player stands on Nuketown | Person with a real client |
| E01-REQ-02 | 10 minutes connected | On a local network: no disconnect, and 0 updates never acknowledged | Person with a real client, server log |
| E01-REQ-03 | One simulated hour at 60 per second | Each send time is within 1 ms of origin + n / rate; no drift | Unit test |
| E01-REQ-04 | Acknowledgements 1 to 15 messages old | The delta names an acknowledged baseline inside the window | Unit test |
| E01-REQ-05 | Newest acknowledgement is 16 messages old; then none at all | A full update in both cases | Unit test |
| E01-REQ-06 | Checksum changed by one bit | Refusal message shown; no player created | Integration test, then a real client once |
| E01-REQ-07 | Client stops sending | Slot freed after 30 seconds | Integration test |
| E01-REQ-08 | Truncated, random and oversized packets | Packets dropped; the connected client stays | Integration test |
| E01-REQ-09 | Simulated client run in the test suite | Join, 60 simulated seconds of updates, clean leave | Integration test |
| E01-REQ-52 | One hour of updates on a test clock | The test ends without waiting; the same inputs give the same updates | Integration test |
| E01-REQ-53 | Random loss, reordering and late acknowledgements; then a baseline 17 updates old on purpose | No failure in the first case; a failed run in the second | Integration test |
| E01-REQ-54 | 18 simulated clients, 60 per second, 10 minutes, maintainer's machine | Figures recorded in the pull request; no pass condition | Command line |
| INV-4 | Every address the server sends to during a simulated session | Only the players' addresses | Integration test |
| INV-5 | Every outgoing message type listed | No stats command; the simulated client fails its run if it receives one | Unit test, then every simulated session |
| INV-2 | Files added by this story | No capture and no game data among them | Command line |

Verify: The maintainer connects a real client by address, stands on Nuketown for 10 minutes, leaves, then joins again.

## References

- parent — docs/initiative-palaestra-v1/tickets/epic-join-and-move/epic-join-and-move.md, section Requirements
- architecture — docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md, section Invariants and decisions (AD-1, AD-8, AD-9, AD-10, AD-11)

## Notes

- Decision (2026-12-22): this story adds the crates `protocol` and `server` to the workspace of story 12, with only what the join needs.
- Decision (2026-12-22): the server generates its whole opening state. It never replays recorded traffic, and no capture serves as a test fixture.
- Decision (2026-12-22): the simulated client starts here, small, with its own model of the client's update history. It makes each later story testable without a person; only a real client proves `INV-1`.
- Decision (2026-12-22): the first load measurement is part of this story, so that a problem with the update path shows before anything is built on it. It is the last step and may have its own pull request.
- Assumption: until story 8, startup options give the port and the update rate (60 by default), and there is no password.
- Assumption: 30 seconds of silence means a lost client.
- Open question: which parts of the opening state does the client require? Settle this first, in this story; it is the largest unknown of the epic. If a part comes only from the game files, add story 2 to `after`.
- Check beyond the criteria (high risk): repeat the join with a second Plutonium account, because the opening state can depend on the account.
- Decision (2026-12-23): each unit check above exists as a failing test before its code. Integration tests come with the code, in the same pull request. Both run after a `git clone`, with no manual setup and no game files.
