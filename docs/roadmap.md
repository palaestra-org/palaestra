# Roadmap

What we want, and how we know that we have it. A milestone is ticked once every
check under it is true. There are no dates. The work in progress is in
[todo.md](todo.md), and the decisions are in the
[architecture](architecture/architecture.md).

## V1: a private Ballista match on Nuketown

A complete free-for-all server that a group of players can use for hours without
a problem, managed from a web interface. Anyone who owns the game can host it.

- [ ] **1. Join and move.** Players join by address with a password, see each
  other and move.
  - Two players run around Nuketown together at 60 updates per second, and nobody
    is pulled back.
  - The host sets the name, password, slots and update rate from the command line.
    The web interface comes with milestone 5.
- [ ] **2. Shoot and kill.** The Ballista fires, also through walls. Players die
  and come back.
  - Every hit and every kill is what the original game would give.
- [ ] **3. A complete match.** Classes, perks and equipment, tomahawk, killcam,
  time and score limits, final score, next match. Killstreaks are blocked. **This
  is the alpha:** playable from start to end, but not yet proven stable.
  - A group plays a full match from joining to the final score, and the next one
    starts.
  - With 18 simulated players, the server uses less processor and memory than the
    original server under Wine.
- [ ] **4. Cheat protection.** The server refuses what the game makes impossible,
  such as moving or firing too fast, and closes the known exploits.
  - Each known exploit fails, and honest players notice nothing.
- [ ] **5. Web administration.** The host changes every setting, follows the live
  match, kicks a player and restarts the server from a web page.
  - Running the server from day to day needs no file and no command line.
- [ ] **6. Accounts and history.** The first visit creates the administrator, who
  gives each person an account. The history says who changed what, and when.
  - A change made by a member shows in the history with their name.
- [ ] **7. Hosting.** Docker images, the converter that prepares the host's game
  files, and the documentation.
  - Someone who knows nothing about the project installs a working server from the
    documentation alone.

**V1 is ready when:**

- [ ] Ten full matches in a row have no crash, no unexpected disconnect and no
  problem caused by the server that anyone noticed. The long-term goal is 99
  matches out of 100.
- [ ] Players who know the original notice no difference in movement, shooting
  and hits. The server corrects a player's position less than once per hour of
  normal play.
- [ ] With 18 players, at least 99 % of updates leave on time at 60 per second,
  and the server causes no gap between two updates.
- [ ] Over the Internet, players see the world at most 60 ms late, instead of
  81 ms on the original server.

If a target proves out of reach, it changes here, with the figures that show why.

## Later

Wanted, in no order, and not planned yet:

- moderation: bans and an incident log;
- killstreaks, allowed or blocked by a setting;
- other weapons, maps and modes, and map rotation;
- bots;
- statistics on the matches played;
- detection of suspicious players. An aimbot does nothing impossible, so the
  server cannot refuse it like the cheats of milestone 4. It can only notice that a
  player aims too well, and warn the administrators, who decide;
- an update rate that adapts to each player's connection;
- permissions for web accounts, and the interface in other languages;
- public listing, preferably with Plutonium's written agreement, and without
  touching the player's profile;
- player progression, only with Plutonium's written agreement.
