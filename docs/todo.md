# To do

The current milestone of the [roadmap](roadmap.md): **join and move**. Tick or
change a line in the pull request that does the work. When the milestone is done,
replace this list with the next one. Later milestones are not detailed in
advance.

## First

- [ ] **Ask Plutonium** whether it accepts a private third-party server that is
  not on its server list, with a password, at more than 20 updates per second.
  Its public pages do not say. The answer comes before more code, since a refusal
  would change the project

## In progress

**A player joins and stands on Nuketown**

- [x] Connection messages, packets, blocks, pieces and compression
- [x] Send times, silence limit, baseline of each update, checksum of the field
  tables
- [ ] Merge what is written and not merged yet: the stream of bits, the player's
  input, the content of an update
- [ ] Receive and send on the network, with one thread that owns the world
- [ ] Send the opening state that a client needs to appear on the map. Which parts
  it requires is the largest unknown: settle it first. The server generates it and
  never replays traffic
- [ ] Send a large message again when a piece is lost
- [ ] Refuse a client whose field tables are unknown, with a message the player
  can read. How the client shows it is not known yet
- [ ] Drop a packet that cannot be read and keep every connection open. Free the
  slot of a client that is silent for 30 seconds
- [ ] A simulated client that joins, acknowledges updates and leaves. It fails on
  an update it could not decode or a stats command. Move the model of the client's
  history there
- [ ] Check that the server only sends to players' addresses
- [ ] First load figures with 18 simulated clients in a still world: updates on
  time, processor, memory. No target yet
- [ ] With a real client: join by address, stand on Nuketown, leave, join again.
  Repeat with a second account

**The server reads the original scripts**

- [x] Read the object list and the compiled scripts from the converted files
- [ ] Count the functions that cannot be decoded. The instructions are not
  described yet
- [ ] At startup, log the number of scripts, functions and undecoded functions,
  and the spawn points found. Log counts only, never the text of a script
- [ ] When a file is missing or damaged, keep running and name it
- [ ] With real converted files: no missing script, 0 undecoded functions

## Next

- [ ] **Floors and walls.** Read the map's collision and find where a line or a
  standing player meets it. Describe the format in `contracts/game-files/`; ask
  the maintainer for it before starting. Done when the startup log shows no spawn
  point without ground or room to stand
- [ ] **Walk, sprint and jump.** Each input is applied when it arrives, with the
  result the client predicted. Log each correction. Done when a player goes
  through both houses and the street with 0 corrections, also at 20 and 125
  updates per second
- [ ] **Two players see each other.** Position, view, animation, arrivals and
  departures; players block each other. Measure the load again with 18 moving
  clients
- [ ] **The original scripts run** until they wait for players. A missing engine
  function is logged once and gives an undefined value. A failing script thread
  stops alone, with its name in the log. The same inputs give the same state
- [ ] **The scripts bring players in.** Class menu, countdown, spawn, moving map
  objects. Done when ten joins in a row, some during the countdown, leave nobody
  stuck
- [ ] **Settings from the command line.** Create the gRPC contract, its check for
  breaking changes and the settings file. Refuse a wrong password, a full server
  and an invalid value with a clear message. Show recent refusals. Assumption:
  the update rate goes from 20 to 125, and an empty password is refused
- [ ] **Crouch, lie prone, dive and climb,** with 0 corrections, and stay low
  where there is no room to stand
- [ ] **A summary after each match:** updates on time, gaps and their cause,
  corrections, display delay, disconnects, cost
- [ ] **18 simulated players for 10 minutes, three times,** on a dedicated
  machine: at least 99 % of updates on time, 0 gaps caused by the server, no
  impossible state. Target to confirm: one processor core and 512 MB. Also try
  delay and loss

Words used above:

- **On time:** less than 2 ms after the planned time. A skipped update is late.
- **Gap:** more than one interval plus 5 ms between two updates to one player,
  about 22 ms at 60 per second.

## Keep in mind

- Follow Plutonium updates: they can change what the client expects.
- Weapon actions, damage and death belong to the next milestone. A player who
  aims slows down, so aiming may cause corrections until then.
