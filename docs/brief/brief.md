# Palaestra in brief

Palaestra is an open-source dedicated server for T6 (Black Ops 2), written from
scratch in Rust. Players join it with the Plutonium client they already have. It
needs neither Wine nor the original server executable.

What we build, and in which order, is in the [roadmap](../roadmap.md).

## The problem

Hosting a private T6 server on Linux means running the original Windows server
through Wine. It is heavy and awkward to configure.

**It sends 20 updates per second.** The client is not the limit: it accepts far
more. The fewer the updates, the later players see the world:

| Updates per second | 20 | 60 | 100 | 125 |
|---|---|---|---|---|
| Median delay, local network | 59 ms | 25 ms | 18 ms | 16 ms |
| Median delay, Internet | 81 ms | 48 ms | 42 ms | 39 ms |

These figures show the trend, not the delay of a full match. Players feel this
delay most in a sniper match, where each duel depends on timing.

**House rules rest on trust.** A group that plays without killstreaks has to rely
on everyone remembering it.

## The answer

- **A game server** that runs the original game scripts and simulates the match
  itself. It decides where players are, what a shot hits and which rules apply.
- **A web interface** where the host changes the settings, manages the server and
  gives other people their own account.
- **Docker images** to install both. The host supplies the game files from their
  own copy. Palaestra never ships them.

| | Original server under Wine | Palaestra |
|---|---|---|
| Updates sent to players | 20 per second, fixed | 60 per second by default, set by the host |
| House rules | Partly left to the players | Enforced by the server |
| Configuration | Files and console commands | Web interface |
| Code | Closed | Open source, AGPL-3.0 |

The original server has one clear advantage: it already runs every map, mode and
weapon. Palaestra does not compete on content. It competes on delay, game feel
and ease of hosting.

## Who it is for

**First, a small group of friends** who play Ballista free-for-all on Nuketown in
the evening. They know exactly how the game should feel, and notice a wrong jump,
a missed hit or a player who stutters. They want to join and play.

**Then, anyone who wants to host a private server.** They own the game, can run
Docker, and have never spoken to the project's authors. The documentation has to
be enough for them.
