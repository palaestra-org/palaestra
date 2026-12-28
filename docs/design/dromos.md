---
name: Dromos
description: Dromos, the design system of the Palaestra web interface. shadcn/ui (Vega, on Base UI) gives behaviour and structure; this file replaces its look.
colors:
  # Light value under the plain name, dark value under the same name + "-dark".
  # A colour without a "-dark" twin has the same value in both themes.
  side: '#DDE1E8'
  side-dark: '#0C0D10'
  ground: '#F4F5F8'
  ground-dark: '#14161A'
  raised: '#FFFFFF'
  raised-dark: '#1C1F25'
  hover: '#E3E6EC'
  hover-dark: '#1F2228'
  selected: '#D3D8E1'
  selected-dark: '#343942'
  ink: '#16181D'
  ink-dark: '#F1F3F6'
  ink-2: '#4A505C'
  ink-2-dark: '#A9B0BD'
  line: '#D0D5DE'
  line-dark: '#272B32'
  edge: '#7F8695'
  edge-dark: '#6A7181'
  accent: '#FF7F11'
  accent-hover: '#FF9A3D'
  on-accent: '#0C0D10'
  accent-ink: '#B93900'
  accent-ink-dark: '#FF8412'
  danger: '#C4243C'
  danger-hover: '#AE1C33'
  danger-hover-dark: '#D63A51'
  on-danger: '#FFFFFF'
  danger-ink: '#B4122B'
  danger-ink-dark: '#FF6B7A'
  steel-1: '#A3ABBA'
  steel-1-dark: '#DDE1E8'
  steel-2: '#8A91A0'
  steel-2-dark: '#B9BFCB'
  steel-3: '#6B7382'
  steel-3-dark: '#858D9C'
  steel-4: '#4A505C'
  orange-1: '#FFB545'
  orange-2: '#FF8F1A'
  orange-3: '#FF6200'
  orange-4: '#B93900'
typography:
  headline:
    fontFamily: Archivo
    fontSize: 76px
    fontWeight: '600'
    lineHeight: '0.9'
    fontVariation: "'wdth' 70"
  title:
    fontFamily: Archivo
    fontSize: 40px
    fontWeight: '600'
    lineHeight: '0.95'
    fontVariation: "'wdth' 70"
  dialog-title:
    fontFamily: Archivo
    fontSize: 28px
    fontWeight: '600'
    lineHeight: '1'
    fontVariation: "'wdth' 70"
  score:
    fontFamily: Archivo
    fontSize: 22px
    fontWeight: '600'
    lineHeight: '1'
    fontVariation: "'wdth' 70"
  intro:
    fontFamily: Archivo
    fontSize: 15px
    fontWeight: '400'
    lineHeight: 22px
  body:
    fontFamily: Archivo
    fontSize: 14px
    fontWeight: '400'
    lineHeight: 20px
  label:
    fontFamily: Archivo
    fontSize: 14px
    fontWeight: '550'
    lineHeight: 20px
  small:
    fontFamily: Archivo
    fontSize: 13px
    fontWeight: '400'
    lineHeight: 18px
rounded:
  sm: 3px
  md: 5px
  lg: 7px
spacing:
  '1': 4px
  '2': 8px
  '3': 12px
  '4': 16px
  '6': 24px
  '9': 36px
  control: 34px
  control-phone: 44px
  margin-phone: 20px
components:
  button-primary:
    backgroundColor: '{colors.accent}'
    textColor: '{colors.on-accent}'
    rounded: '{rounded.md}'
    height: '{spacing.control}'
  button-primary-hover:
    backgroundColor: '{colors.accent-hover}'
  button-outline:
    borderColor: '{colors.edge}'
    textColor: '{colors.ink}'
    rounded: '{rounded.md}'
    height: '{spacing.control}'
  button-quiet:
    textColor: '{colors.ink-2}'
    rounded: '{rounded.md}'
    height: '{spacing.control}'
  button-danger:
    backgroundColor: '{colors.danger}'
    textColor: '{colors.on-danger}'
    rounded: '{rounded.md}'
    height: '{spacing.control}'
  button-danger-hover:
    backgroundColor: '{colors.danger-hover}'
  field:
    backgroundColor: '{colors.raised}'
    borderColor: '{colors.edge}'
    textColor: '{colors.ink}'
    rounded: '{rounded.md}'
    height: '{spacing.control}'
  segmented-choice-selected:
    backgroundColor: '{colors.selected}'
    textColor: '{colors.ink}'
    rounded: '{rounded.sm}'
  switch-on:
    backgroundColor: '{colors.accent}'
    thumbColor: '{colors.on-accent}'
    rounded: '{rounded.md}'
  menu-item-current:
    backgroundColor: '{colors.selected}'
    textColor: '{colors.ink}'
    iconColor: '{colors.accent-ink}'
    rounded: '{rounded.md}'
  theme-picker:
    backgroundColor: '{colors.raised}'
    borderColor: '{colors.edge}'
    thumbColor: '{colors.selected}'
    rounded: '{rounded.lg}'
  save-bar:
    backgroundColor: '{colors.raised}'
    borderColor: '{colors.edge}'
  notification:
    backgroundColor: '{colors.raised}'
    borderColor: '{colors.edge}'
    timeBarColor: '{colors.accent}'
    rounded: '{rounded.lg}'
  dialog:
    backgroundColor: '{colors.ground}'
    borderColor: '{colors.edge}'
    rounded: '{rounded.lg}'
    padding: '{spacing.6}'
  score-bar:
    startColor: '{colors.steel-4}'
    middleColor: '{colors.steel-3}'
    endColor: '{colors.steel-2}'
  score-bar-leader:
    startColor: '{colors.orange-3}'
    middleColor: '{colors.orange-2}'
    endColor: '{colors.orange-1}'
    numberColor: '{colors.accent-ink}'
  hexagon-clock:
    backgroundColor: '{colors.side}'
  slot-taken:
    startColor: '{colors.orange-2}'
    endColor: '{colors.orange-3}'
  slot-free:
    backgroundColor: '{colors.selected}'
---

# Dromos — the Palaestra design system

Dromos is the running track of a palaestra: the score bars run along it to the finish line. This file says how the web interface looks. [screens.md](screens.md) says how it behaves, and `dromos.html`, opened in a browser, draws the shapes and components live. A token such as `{colors.ground}` means its light value in the light theme, and its `-dark` value in the dark theme when one exists.

This file is the reference until the web interface has its theme file. From then on, the code holds the exact values, and this file keeps the names, the roles and the rules. A pull request that changes a rule, such as what orange means, changes this file too. A visible change shows the light theme, the dark theme and phone width in its pull request.

## Brand & Style

The interface runs a Black Ops 2 server. It is a control panel for one match, not an office dashboard.

Everything comes from the logo: a hexagon folded from two strips of metal, one silver, one orange. Four shapes come out of it.

| Shape | What it means |
|---|---|
| **Slices** | A score is a strip of metal cut into slices. More kills, more slices |
| **Hexagon** | The clock. The lit part is the time left |
| **Finish line** | One orange vertical line that starts at the lowest point of the hexagon. Reaching it wins the match |
| **Slant** | 22.8 degrees, the same for the slices, the player slots and the end of each bar |

These shapes belong to the match, the settings preview and the sign-in screens. Settings, history and accounts stay calm: text, thin lines, fields.

The interface is flat, in two dimensions.

## Colors

The page is almost black or almost white, with cool greys. Orange is the only bright colour.

| Token | Use |
|---|---|
| `side`, `ground`, `raised` | Menu; page and windows; fields, save bar and notifications |
| `hover`, `selected` | Under the pointer; current or chosen |
| `ink`, `ink-2` | Text; text that a reader can skip |
| `line`, `edge` | Separates; surrounds what can be typed in or pressed |
| `accent`, `on-accent` | The one main action of a screen, and its text |
| `accent-ink` | Orange as text, icon, thin line or focus ring. Darker in the light theme, so that it stays readable |
| `danger`, `danger-ink` | A button that removes or stops; an error message |
| `orange-1` to `orange-4` | Leader and time left. Bars, slots and hexagon only |
| `steel-1` to `steel-4` | Every other player. Bars and hexagon only |

**Contrast, measured on the values above.**

| Pair | Dark | Light |
|---|---|---|
| `ink` on `ground` | 16.3 | 16.3 |
| `ink-2` on `ground` | 8.3 | 7.4 |
| `on-accent` on `accent` | 7.7 | 7.7 |
| `accent-ink` on `ground` | 7.4 | 5.3 |
| `accent-ink` on `side` | 7.9 | **4.4** |
| `accent-ink` on `selected` | 4.7 | **4.0** |
| `danger-ink` on `ground` | 6.6 | 6.3 |
| `on-danger` on `danger` | 5.7 | 5.7 |
| `edge` on `ground` | 3.7 | 3.4 |

- In the light theme, `accent-ink` on `side` or `selected` is for icons and lines only, never for text.
- In the light theme, `accent`, `orange-1` to `orange-3` and `steel-1` to `steel-2` are below 3 to 1 on `ground`. A bar therefore always shows its number in text.

**shadcn/ui variables.** The style is Vega on Base UI (`base-vega`), with the `zinc` base colour. Its colours do not reach the screen: these tokens replace every one of them. A variable left out would keep its `zinc` value.

| shadcn/ui variable | Token |
|---|---|
| `--background`, `--popover` | `ground` |
| `--card`, `--secondary` | `raised` |
| `--foreground`, `--card-foreground`, `--popover-foreground`, `--secondary-foreground`, `--accent-foreground`, `--sidebar-foreground`, `--sidebar-accent-foreground` | `ink` |
| `--muted` | `hover` |
| `--muted-foreground` | `ink-2` |
| `--accent`, `--sidebar-accent` | `selected` |
| `--primary`, `--sidebar-primary` | `accent` |
| `--primary-foreground`, `--sidebar-primary-foreground` | `on-accent` |
| `--destructive` | `danger` |
| `--border`, `--sidebar-border` | `line` |
| `--input` | `edge` |
| `--ring`, `--sidebar-ring` | `accent-ink` |
| `--sidebar` | `side` |
| `--radius-sm`, `--radius-md`, `--radius-lg` | `{rounded.sm}`, `{rounded.md}`, `{rounded.lg}` |
| `--chart-1` to `--chart-5` | Removed: there is no chart |

`--accent` in shadcn/ui is the background of a menu entry. It is not the orange of the brand.

shadcn/ui computes its corner sizes from `--radius`, and its medium size is 0.8 times that value. Set the three sizes directly, or a button gets 4px instead of 5px.

## Typography

One family, Archivo, with its width axis. It gives two voices.

- **Titles and numbers** are condensed to 70 %, weight 600, with tight lines.
- **Everything else** is at normal width, 14px, weight 400 to 550.

| Role | Use |
|---|---|
| `headline` | The live match only. 46px to 76px with the window, 38px on a phone |
| `title` | Top of every other screen. 32px on a phone |
| `dialog-title` | Title of a window |
| `score` | Number beside a bar. 34px for the leader |
| `intro` | The sentence under the headline |
| `body`, `label`, `small` | Text, names of settings, hints |

- Numbers that change use tabular figures, so that they do not jump.
- The application serves the font files itself. The browser asks no other site for them.

## Layout & Spacing

- Steps: 4, 8, 12, 16, 24 and 36px. Page margin: `{spacing.9}`, or `{spacing.margin-phone}` on a phone.
- Controls are `{spacing.control}` high, and `{spacing.control-phone}` on a phone.
- The menu is 216px wide.
- A settings screen has two columns: the settings at the left, 640px at most, and what they give at the right.
- Lists are rows with a thin line between them, never cards.
- On the live match, a player row takes the height available, from 36px to 60px. When the rows no longer fit, the page scrolls.

Breakpoints are in [screens.md](screens.md#phone-and-small-windows).

## Elevation & Depth

Depth comes from the three backgrounds. A shadow exists only on what floats: a window, a notification, the theme picker, the menu shown on hover. A window also darkens the page behind it.

## Shapes

- Corners are square to the eye: `{rounded.sm}` inside a control, `{rounded.md}` for a control, `{rounded.lg}` for what floats.
- No pills, no circles, no large radius.
- The slant is for the match shapes and the theme picker. A button or a field is never slanted.

## Components

Built from shadcn/ui, with the look above:

| Component | Look |
|---|---|
| **Button** | `button-primary` once per screen. `button-outline` for a second action, `button-quiet` for a repeated one, `button-danger` to confirm a removal or a stop |
| **Field** | `raised` background, `edge` border, `ink` border under the pointer, `danger-ink` border when refused |
| **Number field** | One frame: minus, value with its unit, plus. The value is centred. "Unlimited" is a word in the field, never a 0 |
| **Segmented choice** | One frame, one choice filled with `selected` |
| **Switch** | A square switch, orange when on, with the word On or Off beside it |
| **Menu entry** | Icon and label. The background slides to the current entry |
| **Theme picker** | Light, Dark, System in one frame. A slanted plate slides under the choice |
| **Save bar** | Across the bottom of a settings screen: what changed at the left, two buttons at the right |
| **Notification** | Top right. An orange bar along its bottom edge shows the time left |
| **Dialog** | 440px wide at most, in the colours of the current theme |

Ours to write, because shadcn/ui has nothing like them:

**Score bar.** The kills of one player.

- Its length is the score divided by the score limit. With no limit, the scale ends a little above the best score.
- A gradient runs along the bar, dark at the start and bright at the tip. Slices cut it at the slant, each with a bright left edge and a darker right edge.
- The number of slices for a full bar depends on the score limit: 3 per point up to 12 points, 2 up to 20, 1 up to 40. Above 40, one slice stands for several points, so that slices stay visible.
- The leader is `score-bar-leader` and taller. The others are `score-bar`.
- The number stands after the tip. For a leader beyond 93 % of the scale, it moves inside the bar in `on-accent`.
- With hardcore on, both gradients start one tone darker.
- After the match, every bar except the winner's fades to 45 %. The winner's bar crosses the finish line only when the score limit was reached.

**Hexagon clock.** A folded hexagon, 212px, or 132px on a phone.

- The lit part is orange and drains clockwise from the top. The rest is steel at 42 %.
- Its lowest point touches the finish line.
- The middle shows one value and one word, such as "1:44" and "left".

**Slot meter.** One slanted plate for each player slot, `slot-taken` or `slot-free`. The count is always written beside it.

**Icons.** Lucide, 16px, 2px stroke, in the colour of the text beside them. An icon stands alone only for the theme, signing out, closing, the menu handle, and minus and plus. Each one has an accessible name.

**Logo.** Two colour versions, for dark and for light backgrounds, and two single-colour versions. Never redraw it. The files are not in the repository yet.

## Do's and Don'ts

| Do | Don't |
|---|---|
| Use orange for the leader, the time left and one main action | Use orange as decoration |
| Use red only for removing, stopping and errors | Make a confirmation window red all over |
| Use a theme variable for every colour | Write a colour value in a component |
| Keep the match shapes on the match, its preview and the sign-in screens | Put slices or hexagons on history or accounts |
| Separate rows with a thin line | Put every group in a card with a shadow |
| Show a number beside every bar | Let a length or a colour carry the information alone |
| Move something when the match changed or someone acted | Animate for decoration, or loop an animation |
