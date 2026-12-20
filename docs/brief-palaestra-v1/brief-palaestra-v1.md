---
title: "Palaestra V1"
template: brief
label: "Product Brief"
version: 1.4.0
status: final
created: "2026-12-20"
updated: "2026-12-20"
sources: []
---

# Palaestra V1

## Executive summary

Palaestra is an open-source dedicated server for T6 (Black Ops 2), written from scratch in Rust. Players join it with the Plutonium client they already have. It needs neither Wine nor the original server executable.

V1 does one thing and does it well: a private free-for-all match on Nuketown with the Ballista. It should feel like the original game, with less latency than today's servers. The host sets up the match from a web page, much like a custom game in the game's own menus.

V1 succeeds when a group of friends plays a whole evening on it without a problem and has no reason to go back to their old server. It is built for that group first, and packaged so that anyone who owns the game can host it.

## Problem

Hosting a private T6 server on Linux today means running the original Windows server through Wine. That setup is heavy and awkward to configure. Above all, it cannot go faster than the original engine allows.

**The original server is locked at 20 updates per second.** Its main loop advances the game by a fixed 50 ms per frame. Plutonium runs this loop unchanged. The client is not the limit: in our tests it accepted every rate from 20 to 1000 updates per second without an error.

**That lock costs display delay.** The client stays behind the server by about the interval between two updates, plus 5 ms. Measured with the real client:

| Updates per second | 20 | 60 | 100 | 125 |
|---|---|---|---|---|
| Median delay, local network | 59 ms | 25 ms | 18 ms | 16 ms |
| Median delay, Internet (8 ms ping) | 81 ms | 48 ms | 42 ms | 39 ms |

These figures come from one player in a frozen world. They show the trend, not the delay of a full match. Players feel this delay most in a sniper match, where each duel depends on timing.

**The original engine does all its work in one loop.** Scripts, physics and updates run together in each frame, so a faster rate would multiply the whole load. This design probably suited the weaker hosts of 2012, such as players' consoles (not verified). A server written today can run each part at its own pace.

Some house rules also rest on trust. A group that plays without killstreaks has to rely on everyone remembering not to use them.

## Solution

Palaestra replaces the whole server side:

- **A game server** that runs the original game scripts and simulates the match itself. It decides where players are, what a shot hits and which rules apply.
- **A web interface** where the host changes the match settings, manages the server and gives other people their own account.
- **Docker images** to install both. The host supplies the game files from their own copy; Palaestra never ships them.

A typical evening:

```mermaid
flowchart LR
    A[Host opens the web interface] --> B[Adjusts the match settings]
    B --> C[Shares the server address]
    C --> D[Players join]
    D --> E[Match starts]
    E --> F[Match ends]
    F -->|Changed settings apply to the next match| E
```

The match waits until enough players have joined. A setting changed during a match applies to the next one.

## What makes it different

| | Original server under Wine | Palaestra V1 |
|---|---|---|
| Updates sent to players | 20 per second, fixed | 60 per second by default, set by the host |
| House rules | Partly left to the players | Enforced by the server |
| Configuration | Files and console commands | Web interface |
| Code | Closed | Open source, AGPL-3.0 |

The existing server has one clear advantage: it already runs every map, mode and weapon. V1 does not compete on content. It competes on latency, game feel and ease of hosting.

## Who it serves

**First, a small group of friends.** They meet in the evening for Ballista free-for-all on Nuketown. They know exactly how the game should feel and will notice a wrong jump, a missed hit or a player who stutters. They want to join and play.

**Then, anyone who wants to host their own private server.** They own the game, can run Docker, and have never spoken to the project's authors. The documentation has to be enough for them.

## Success criteria

- The group plays a whole evening on Palaestra with no crash, no unexpected disconnect and no bug that interrupts play.
- Players who know the original find that movement, shooting and hits feel right. Normal play does not pull them back to an earlier position.
- The server holds its configured rate, 60 updates per second by default, for the whole evening with every player connected.
- The host changes the match settings without editing a file or restarting a container by hand.
- Someone outside the project installs a working server from the documentation alone.

Before V1, an **alpha** proves the riskiest part: two players on the same server see each other, move and exchange shots.

## Scope

### In V1

| Area | What V1 delivers |
|---|---|
| Match | Free-for-all on Nuketown, from joining to the final score and the next match. A match starts once two players have joined; the host can change that number |
| Weapon | The Ballista is the only firearm; the secondary weapon slot stays empty |
| Loadout | Perks and equipment, including the tomahawk, chosen in the player's own class |
| Killcam | Included, and can be turned off |
| Killstreaks | Blocked by the server |
| Movement | Checked by the server, faithful to the original |
| Shooting | Hits computed by the server, including bullet penetration through walls exactly as in the original game |
| Cheat protection | The server checks movement, rate of fire, ammunition and every command the client sends, and fixes the known game exploits |
| Update rate | 60 updates per second by default; the host can lower or raise it, for example to 40 on a small connection |
| Match settings | The custom game settings that apply to this mode: time and score limits, health, respawn, hardcore, killcam and similar |
| Administration | Server name, password, player slots up to 18, restart, kick |
| Accounts | The first visit creates the administrator, who can then create one account per person. No permission management: every account can do everything except manage accounts |
| Traceability | A history of who changed what, and when |
| Privacy | Private server, joined by address, never announced to the Plutonium server list |
| Installation | Docker images and hosting documentation |

### Not in V1

- Killstreaks, including the setting to allow them
- Automatic per-player rate, for example rising to 100 updates per second on a good connection
- Permission management for web accounts
- Bans, an incident log and cheat detection
- Other weapons, maps and modes, and map rotation
- Bots
- Player statistics and dashboards
- Public listing

### Open questions

| Question | Why it matters | Revisit |
|---|---|---|
| Do Plutonium's rules allow a third-party server running above 20 updates per second? | It affects the main promise of V1 | Before any public release |
| How large is an update in a live 18-player match, and what does it cost in bandwidth and server CPU? | It sets the server budget and confirms the 60 updates per second default; later modes and maps reuse it | During the alpha |
| How does the rate hold for real players at 50 to 150 ms of ping, with packet loss? | It sets the limits of the automatic per-player rate | During the alpha |

## Notes for the architecture

These points come from the rate tests. They belong to the architecture, not to this brief:

- The client keeps only the last 16 updates. The server must build each update on one the client has acknowledged within that window, or send a full state.
- Running the scripts at 20 frames per second, applying movement on each player input, and sending updates at the chosen rate are worth deciding early, since the rate only pays off if each part runs at its own pace.

## Roadmap

Milestones, not dates. The order after V1 is a starting point for the product plan.

| # | Milestone | What it proves or adds |
|---|---|---|
| 0 | Foundations | Reading the host's game files, the network layer, the script interpreter |
| 1 | Alpha | Two players see each other, move and exchange shots |
| 2 | **V1** | A whole evening of free-for-all on Nuketown, with the web interface, accounts and Docker images |
| 3 | Moderation | Bans and an incident log |
| 4 | Killstreaks | Allowed or blocked by a setting |
| 5 | Content | Other weapons, maps and modes, map rotation |
| 6 | Bots | Computer-controlled players |
| 7 | Statistics | Dashboards on the matches played |
| 8 | Cheat detection | Suspicious players flagged to administrators, built on the statistics |
| 9 | Public listing | Only if Plutonium's rules allow it |

**Cheat detection rule.** A detection only flags a player to the administrators. It never kicks or bans on its own: a person decides. Aim statistics can be wrong about a lucky player, and whether this detection is reliable enough is still open.

### Not to forget

These items have no milestone yet:

- Follow Plutonium updates, which can change what the client expects
- Load test with 18 players, for V1 and for later modes and maps
- Automatic per-player update rate
- Permissions for web accounts
- Check Plutonium's rules for third-party servers
- Explain why the project exists in the organization's README
- Choose how the project and its images are versioned
