---
name: Palaestra
status: final
created: "2026-12-24"
updated: "2026-12-27"
sources:
  - ../prd-palaestra-v1/prd-palaestra-v1.md
  - ../arch-spine-palaestra-v1/arch-spine-palaestra-v1.md
  - ../../brief-palaestra-v1/brief-palaestra-v1.md
  - ../../test-artifacts/test-strategy-palaestra-v1.md
---

# Palaestra — experience

How the V1 web interface behaves, on every screen. [DESIGN.md](DESIGN.md) says how it looks. Epics E05 and E06 build it.

A line tagged `[ASSUMPTION]` was never shown to the maintainer in the mockup. Whoever designs the epic confirms it.

## Foundation

- One responsive web application, in English, for a computer first and a phone second.
- React, Tailwind CSS and shadcn/ui on Base UI, style Vega ([stack](../arch-spine-palaestra-v1/arch-spine-palaestra-v1.md#stack)). shadcn/ui gives keyboard behaviour and accessibility. [DESIGN.md](DESIGN.md) replaces its look.
- Every text goes through the translation library. V1 has one English file.
- Three themes: Light, Dark and System. System follows the device and is the default. The browser remembers the choice. [ASSUMPTION]

## Information Architecture

| Screen | Reached from | What it is for | Who | Epic |
|---|---|---|---|---|
| **Live match** | First screen after sign-in | See the match, share the address, kick a player, restart the server | Every account | E05 |
| **Match settings** | Menu | Change the rules of the next match, with a preview | Every account | E05 |
| **Server settings** | Menu | Change name, password, slots and update rate, with a preview | Every account | E05 |
| **History** | Menu | Read who changed what, and when | Every account | E06 |
| **Accounts** | Menu | Add or delete an account | Administrator only | E06 |
| **Sign in** | Any address without a session | Open a session | Everyone | E06 |
| **Create the administrator** | First visit, while no administrator exists | Enter the setup code, a name and a password | Whoever reads the container's log | E06 |

```mermaid
flowchart LR
    First[Create the administrator] --> Live
    SignIn[Sign in] --> Live[Live match]
    Live --- Match[Match settings] --- Server[Server settings] --- History --- Accounts
    Live -->|server never configured| Server
```

- **Menu.** At the left, in the order above. Its last line holds the account name, the theme icon and the sign-out icon.
- **Two menu modes.** Always visible, or fully hidden. A small handle on its edge switches between them. A hidden menu slides in when the pointer reaches the left edge, or when the keyboard enters it. There is no mode with icons only.
- **Accounts** is absent from a member's menu. A member who opens its address goes to the live match. [ASSUMPTION]
- **The administrator's own account** has no delete button. Without an administrator, the server would ask for a setup code again (AD-15).
- **Screens arrive epic by epic.** The menu shows only the screens that exist. Until the live match exists, sign-in opens History. [ASSUMPTION]
- **One window at a time.** A window never opens another one.
- Each screen has its own address, so that reload and the back button work. [ASSUMPTION]

## Voice and Tone

Plain words, short sentences, sentence case. The interface says what is happening, then what to do.

| Case | Write | Not |
|---|---|---|
| Title | "Kestrel leads", "Waiting for players" | "Dashboard", "Status: waiting" |
| When it applies | "Applies when the next match starts." | "Settings updated successfully!" |
| Error | "The server cannot read mp_nuketown_2020.ff in your game folder, so it refuses players. Check the folder, then restart." | "Error 500", "Something went wrong" |
| Refused value | "Enter a whole number from 1 to 1000." | "Invalid input" |
| Button | A verb and its object: "Kick player", "Copy address" | "OK", "Submit" |
| Question | "Kick Moss?" then what will happen | "Are you sure?" |

- An error gives the cause and the next step.
- No exclamation mark, no emoji, no apology.
- Never show an internal name such as gRPC, API or PostgreSQL.

## Component Patterns

| Component | Rules |
|---|---|
| **Score bars** | Sorted by kills. A kill lengthens the bar and sends one streak of light back along it. A change of rank slides the rows to their new place |
| **Hexagon clock** | Counts the time left. With no time limit, it counts the time played and stays full. While waiting, it fills as players join. After the match, it counts down to the next one |
| **Number field** | Typing, minus and plus. Minus and plus stop at the limits. Score limit and time limit also have an "Unlimited" button beside the field |
| **Password field** | Hidden, with Show and Hide. The hint counts the characters used |
| **Hardcore switch** | Also sets killcam, respawn delay, health and regeneration. Each one can still be changed afterwards |
| **Preview** | Right half of a settings screen. It follows each change before it is saved: clock, finish line, bars and players to start; or server name, slots and update rate |
| **Save bar** | Appears with the first change. Names up to three changed settings, then "and 2 more". Says when they apply. Buttons: Discard, Save changes |
| **Unsaved mark** | An orange diamond in the menu, beside each settings screen with unsaved changes. Changes stay while the person visits other screens |
| **Notification** | Confirms an action for 4 seconds. Its bar shows the time left and stops while the pointer is over it. One at a time. Never for an error |
| **Dialog** | For kick, restart, delete an account and add an account. Enter validates, Escape closes. A window that removes or stops something opens with the keyboard on Cancel, so that Enter pressed by mistake changes nothing |
| **Copy buttons** | Copy the address or the password, then confirm with a notification |
| **History entry** | Time, author, action, then each setting with its old and new value. A password change says "new password", never the value |

## Settings

**Rules for both settings screens**

- One Save changes button sends every change of both screens together. Nothing is saved on its own.
- Match settings, server name, slots and update rate apply when the next match starts (INV-8). A new password applies to the next player who joins.
- Slots lowered below the number of connected players remove nobody (AD-5). New players join once fewer players are connected than there are slots. The screen says so: "10 players are connected. Nobody is removed." The live match shows the real count, such as 10 players for 4 slots. [ASSUMPTION] for both texts.
- Every signed-in account can show and copy the server password: V1 has no permissions, and any account can already change it.
- While a saved value waits for the next match, its row shows the value of the current one: "This match: 30 points". The live match lists the waiting changes under "At the next match".
- A value is checked as soon as it differs from the saved one. The message stands under its name. Save changes opens the screen that holds the first refused value.
- With no score limit and no time limit, the screen warns: "This match never ends on its own."

**Starting values for E05.** The PRD and the architecture give few limits, so the mockup uses these. A value marked [ASSUMPTION] has not been measured in the game. E05 measures it before it builds the setting, and names the measurement as its source.

| Setting | Values in the mockup | Default | Source |
|---|---|---|---|
| Score limit | 1 to 1000 points, or Unlimited | 30 | [ASSUMPTION], with 1 kill = 1 point |
| Time limit | 1 to 1440 minutes, or Unlimited | 10 | [ASSUMPTION] |
| Players to start | 1 to 18, never above the slots | 2 | 2: brief. Range: [ASSUMPTION] |
| Hardcore | On, Off. On sets killcam off, health 30, regeneration None, respawn 7 s | Off | [ASSUMPTION] |
| Killcam | On, Off | On | [ASSUMPTION] |
| Respawn delay | 0 to 30 seconds | 0 | [ASSUMPTION] |
| Player health | 30, 50, 75, 100, 150, 200 percent | 100 | [ASSUMPTION] |
| Health regeneration | None, Slow, Normal, Fast | Normal | [ASSUMPTION] |
| Server name | Not empty | None | E01-REQ-35 refuses an empty name. Longest name: not known |
| Password | 1 to 32 characters, without `\`, `"` or `;` | None | [ASSUMPTION]: limits not checked in a real client |
| Player slots | 1 to 18 | 18 | 18: PRD. 1: maintainer, same as the game server (E01-REQ-40) |
| Update rate | 20, 40, 60, 100, 125 per second | 60 | 60: PRD. List: [ASSUMPTION] |

The game server owns these rules (AD-5). When the game server refuses a value that the interface accepted, the interface shows the server's reason under that setting. [ASSUMPTION]

## State Patterns

**Drawn in the mockup**

| State | What the person sees |
|---|---|
| Match in progress | "Kestrel leads", then "27 kills, 3 to go. First to 30 wins." Before the first kill: "No kills yet" |
| Waiting for players | "Waiting for players". The hexagon shows "1/2" and "joined". Free lanes stay empty |
| Match over | "Kestrel wins". The hexagon counts down to the next match |
| Restarting | "Restarting". "Players can join again once the server is back." |
| Never configured | "Not open yet", and one button: "Set up the server". The first save opens the server |
| Game file missing | "A game file is missing", the name of the file, and "Restart server" |
| Game server does not answer | "No answer". Settings are replaced by "Settings are unavailable". History and accounts still work |
| Player refused | One line under the match, "Refused recently": time and cause, never a name |
| Failed action | The history entry says "Failed." and the cause |
| Empty history | "Nothing has changed yet." |
| Wrong sign-in | "Wrong name or password." It never says which one |

**Not drawn yet.** The epic that builds the screen draws them. The rules below are all [ASSUMPTION].

| State | Rule |
|---|---|
| Two players share the first place | Nobody leads: "Tied at 12 kills", and no orange bar. Rows keep the order that the game server gives |
| Several problems at once | Show the first that is true: no answer, game file missing, never configured |
| Restart that does not end | After 60 seconds, "Restarting" becomes "No answer" |
| Loading | Keep the layout and leave the values empty. Show no spinner before 300 ms. Never show a 0 that is not a real value |
| Management API unreachable | Keep the last values, dimmed, with "Connection lost. Trying again." Disable every action |
| Session ended | Go to Sign in, then return to the same screen. Say "You were signed out." |
| Too many sign-in attempts | Say how long to wait |
| Save in progress | Disable Save changes and Discard until the answer |
| Save failed | Keep every typed value. Show the cause in the save bar |
| One value of a save is refused | Nothing is saved. Show the cause under the refused setting |
| Slots lowered below Players to start | Refuse it under Player slots, and name the other setting |
| Two people change settings | Send only the settings that the person changed. The last save wins, and the history shows both |
| Page closed, or sign-out, with unsaved changes | Ask for a confirmation |
| Player already gone at kick | Close the window and say "Moss had already left" |
| Long history | Load the latest entries first, then older ones on demand |
| Pending history entry | Show "In progress". An entry can stay in this state after a crash (AD-6) |

## Interaction Primitives

- **Enter** saves the settings from a field, submits a form, and validates a window. When the keyboard is on Cancel, Enter cancels.
- **Escape** closes the window or the theme picker that is open.
- **Tab** follows the reading order. A closed window gives the focus back to the button that opened it.
- Pressing a button answers at once: pressed state, then notification or error.
- **Confirmation** only for kick, restart and account deletion. Saving asks nothing: the next match has not started, so a mistake can be corrected.

**Never**

- An action that exists only on hover. The hidden menu also opens with the keyboard, and a phone always shows it.
- A setting that saves itself.
- An error in a notification that disappears.
- A window on top of a window.

## Accessibility Floor

- Text has a contrast of at least 4.5 to 1. The measured pairs and their two exceptions are in [DESIGN.md](DESIGN.md#colors).
- axe-core reports no violation on any screen, in both themes ([test strategy](../../test-artifacts/test-strategy-palaestra-v1.md#management-api-web-interface-and-contracts)).
- Everything works with the keyboard, with a visible focus ring.
- No information depends on colour alone: each bar has a number, each switch a word, the leader the first place.
- The player list is an ordered list. Each entry reads as name, kills and minutes. The bars, the hexagon drawing and the preview are hidden from screen readers.
- A screen reader announces notifications and errors. It does not announce each kill or each second.
- **Reduce Motion.** Everything goes straight to its final state. Notifications still leave after 4 seconds, without the moving bar.

## Responsive & Platform

| Width of the window | What changes |
|---|---|
| Above 1440px | Two full columns on settings screens |
| 1181 to 1440px | Same columns, narrower. The preview hides the numbers on its scale |
| 861 to 1180px | The preview disappears |
| 860px and less | Phone layout |

**Phone layout**

- The menu becomes a bar at the bottom with short names: Live, Match, Server, History, Accounts. Theme and sign-out go to the top.
- Controls are 44px high.
- A player takes two lines: name, kills and minutes, then the bar.
- A setting takes the full width, its control under its name.

A real phone has not been tried yet. The mockup was checked at phone size in a computer browser.

## Inspiration & Anti-patterns

- **Kept from the logo:** the fold, the hexagon, the two metals.
- **Kept from sprint lanes:** everyone races to the same line, so the gap between two players is visible without reading.
- **Refused:** a menu across the top. The maintainer prefers the side menu.
- **Refused:** the stock look of shadcn/ui, and dashboards made of cards.
- **Refused for V1:** the 3D match view. The whole product must work first.

## Key Flows

### Flow 1 — Alex runs an evening (UJ-1)

1. Alex opens the address of the interface and signs in. The live match appears: "Waiting for players".
2. Alex opens Match settings and moves the score limit from 30 to 20. The preview redraws the finish line and the bars. The save bar says "1 change: Score limit".
3. Alex presses Save changes. "Saved for the next match" appears for 4 seconds.
4. Alex goes back to the live match, presses Copy address, then Copy password, and sends both to the group.
5. Players join. Each one lights a part of the hexagon.
6. **Climax:** the second player joins, the match starts on its own, and the first kill makes an orange bar leave the start.

**If it fails:** a friend cannot join. "Refused recently" says "Wrong password" with the time. Alex copies the password again.

### Flow 2 — Robin opens a new server (UJ-3)

1. Robin follows the documentation, starts the images and opens the address. The screen asks for a setup code.
2. Robin copies the code from the management container's log, then chooses a name and a password.
3. The live match says "Not open yet". One button leads to the server settings.
4. Robin types a server name and a password, then saves.
5. **Climax:** the server opens: "Waiting for players" replaces "Not open yet", and the address is ready to copy.
6. Robin opens Accounts and adds one account per person.

**If it fails:** the game folder is wrong. The live match says "A game file is missing" and names the file. Robin corrects the folder and presses Restart server.

### Flow 3 — Sacha removes a player during a match

1. Sacha is a member. The live match shows eight players.
2. Sacha presses Kick on one row. A window asks "Kick Moss?" and says that Moss can join again with the password.
3. Sacha presses Kick player.
4. **Climax:** the row leaves, the others slide up, and "Moss was kicked" appears.
5. The history shows Sacha, the action and the time (INV-7).

**If it fails:** the game server does not answer. The window stays open with the cause, and the history marks the action as failed. [ASSUMPTION]
