# Screens

How the web interface behaves. [dromos.md](dromos.md) says how it looks.

This is a living document. It says what each screen is for and the rules that
hold everywhere. Once a screen exists, its code is the reference for texts,
limits and exact values. A pull request that changes a rule changes this file.

- [Screens and menu](#screens-and-menu)
- [Words](#words)
- [The live match](#the-live-match)
- [Settings](#settings)
- [Windows, notifications and errors](#windows-notifications-and-errors)
- [Keyboard and accessibility](#keyboard-and-accessibility)
- [Phone and small windows](#phone-and-small-windows)
- [To confirm when the screen is built](#to-confirm-when-the-screen-is-built)

## Screens and menu

One responsive web application, for a computer first and a phone second.

| Screen | What it is for | Who |
|---|---|---|
| **Live match** | See the match, share the address and password, kick a player, restart the server. Opens first | Every account |
| **Match settings** | Change the rules of the next match, with a preview | Every account |
| **Server settings** | Change the name, password, slots and update rate, with a preview | Every account |
| **History** | Read who changed what, and when | Every account |
| **Accounts** | Add or delete an account | Administrator |
| **Sign in** | Open a session | Everyone |
| **Create the administrator** | On the first visit, enter the setup code, a name and a password | Whoever can read the container's log |

- The menu is at the left, in this order. Its last line holds the account name,
  the theme and sign-out. It is always visible or fully hidden, never reduced to
  icons.
- The administrator's own account cannot be deleted.
- Three themes: Light, Dark and System, which follows the device and is the
  default.

## Words

Plain words and short sentences. The interface says what is happening, then what
to do.

| Case | Write | Not |
|---|---|---|
| Title | "Waiting for players" | "Dashboard" |
| When it applies | "Applies when the next match starts." | "Settings updated successfully!" |
| Refused value | "Enter a whole number from 1 to 1000." | "Invalid input" |
| Button | "Kick player" | "OK" |
| Question | "Kick Moss?", then what will happen | "Are you sure?" |

- An error gives the cause and the next step.
- No exclamation mark, no emoji, no apology.
- No internal name such as gRPC, API or PostgreSQL.

## The live match

- **Score bars** are sorted by kills. A kill lengthens the bar. A change of rank
  slides the rows to their new place.
- **The hexagon** counts the time left, or the time played when there is no
  limit. While waiting, it fills as players join. After the match, it counts down
  to the next one.
- **Refused players** appear in one line, with the time and the cause, never a
  name.
- **Settings that wait** for the next match are listed under the match.

| State | What the person sees |
|---|---|
| Match in progress | "Kestrel leads", then "27 kills, 3 to go. First to 30 wins." |
| Waiting | "Waiting for players", and how many have joined |
| Match over | "Kestrel wins", and the time before the next match |
| Restarting | "Restarting", and when players can join again |
| Never configured | "Not open yet", and a button to set up the server. The first save opens it |
| Game file missing | "A game file is missing", its name, and a button to restart |
| Game server silent | "No answer". Settings are unavailable; history and accounts still work |

## Settings

- **One Save button** sends every change of both settings screens together.
  Nothing saves itself. A bar names what changed and when it applies.
- Changes stay while the person visits other screens. A mark in the menu shows
  where they are.
- **Everything applies when the next match starts,** except the password, which
  applies to the next player who joins. Until then, the row also shows the value
  of the current match.
- **Fewer slots than connected players** removes nobody, and the screen says so.
- A value is checked as it is typed, and the message stands under its name. The
  game server owns the rules: when it refuses a value, its reason appears there.
- The preview follows each change before it is saved.
- With no score limit and no time limit, the screen warns that the match never
  ends on its own.
- Every account can show and copy the server password.
- "Unlimited" is a word in the interface, never a 0.

Starting values, until the settings exist in the code. "To check" means that the
value may differ in the original game.

| Setting | Values | Default | |
|---|---|---|---|
| Score limit | 1 to 1000 points, or Unlimited | 30 | To check |
| Time limit | 1 to 1440 minutes, or Unlimited | 10 | To check |
| Players to start | 1 to 18, never above the slots | 2 | Our own setting |
| Hardcore | On, Off. On also sets killcam off, health 30, no regeneration, respawn 7 s; each can still be changed | Off | To check |
| Killcam | On, Off | On | To check |
| Respawn delay | 0 to 30 seconds | 0 | To check |
| Player health | 30, 50, 75, 100, 150, 200 percent | 100 | To check |
| Health regeneration | None, Slow, Normal, Fast | Normal | To check |
| Server name | Not empty | None | Longest name: unknown |
| Password | 1 to 32 characters, without `\`, `"` or `;` | None | To check |
| Player slots | 1 to 18 | 18 | Decided |
| Update rate | 20, 40, 60, 100, 125 per second | 60 | List: to confirm |

## Windows, notifications and errors

- **Confirmation** only to kick, restart or delete an account. The window opens
  with the keyboard on Cancel, so that Enter pressed by mistake changes nothing.
- **One window at a time.** A window never opens another one.
- **A notification** confirms an action for 4 seconds, and waits while the
  pointer is over it. It never carries an error.
- **An error stays beside its cause.** A failed action also appears in the
  history, with the cause.
- **A history entry** gives the time, the author, the action, and each old and
  new value. A password change says "new password", never the value.
- A wrong sign-in never says which of the name or the password was wrong.

## Keyboard and accessibility

- Enter saves or validates, Escape closes, Tab follows the reading order.
- Everything works with the keyboard, with a visible focus. No action exists only
  under the pointer.
- Text has a contrast of at least 4.5 to 1, and axe-core reports nothing on any
  screen, in both themes.
- No information depends on colour alone: a bar has a number, a switch has a word.
- A screen reader hears notifications and errors, not each kill or each second.
- When the device asks for less motion, everything goes straight to its final
  state.

## Phone and small windows

| Width | What changes |
|---|---|
| Above 1180px | Settings and preview side by side |
| 861 to 1180px | The preview disappears |
| 860px and less | Phone: the menu becomes a bar at the bottom, controls are 44px high, a player takes two lines, and a setting takes the full width |

## To confirm when the screen is built

Proposals, not decisions.

| Situation | Proposal |
|---|---|
| Two players share the first place | Nobody leads: "Tied at 12 kills", and no orange bar |
| Several problems at once | Show the first that is true: no answer, game file missing, never configured |
| A restart that does not end | After 60 seconds, "No answer" |
| Loading | Keep the layout with empty values. Never show a 0 that is not real |
| Connection lost | Keep the last values, dimmed, say so, and disable every action |
| Session ended | Sign in, then return to the same screen |
| A save fails, or one value is refused | Save nothing, keep what was typed, show the cause |
| Slots lowered below the players to start | Refuse it, and name the other setting |
| Two people change settings | Send only what each one changed. The last save wins, and the history shows both |
| Leaving with unsaved changes | Ask for a confirmation |
| The player already left when kicked | Close the window and say so |
| A history entry left pending by a crash | Show "In progress" |
| A member opens the Accounts address | Go to the live match |
