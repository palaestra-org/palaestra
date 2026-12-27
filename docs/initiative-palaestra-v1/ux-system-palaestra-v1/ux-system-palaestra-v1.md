---
title: "Palaestra V1 — Web interface design"
template: ux-system
label: "System UX Design"
version: 1.1.0
status: final
created: "2026-12-24"
updated: "2026-12-27"
companions:
  - DESIGN.md
  - EXPERIENCE.md
sources:
  - ../prd-palaestra-v1/prd-palaestra-v1.md
  - ../arch-spine-palaestra-v1/arch-spine-palaestra-v1.md
  - ../../brief-palaestra-v1/brief-palaestra-v1.md
  - ../../test-artifacts/test-strategy-palaestra-v1.md
---

# Palaestra V1 — Web interface design

For whoever designs, builds or reviews a screen of the web interface. Start here, then open the file you need.

| File | Answers |
|---|---|
| [DESIGN.md](DESIGN.md) | What does it look like? Colours, type, sizes, components |
| [EXPERIENCE.md](EXPERIENCE.md) | How does it behave? Screens, words, states, keyboard, phone |
| `ux-system-palaestra-v1.html` | A page to open in a browser, with the shapes and components drawn live. A picture of the validated design |

## Table of Contents

- [Design brief and foundation](#design-brief-and-foundation)
- [Visual identity and tokens](#visual-identity-and-tokens)
- [Information architecture](#information-architecture)
- [Component and state patterns](#component-and-state-patterns)
- [Interaction and accessibility](#interaction-and-accessibility)
- [Key system flows](#key-system-flows)
- [Artifacts and handoffs](#artifacts-and-handoffs)
- [Open questions](#open-questions)

## Design brief and foundation

The maintainer validated an interactive mockup of every V1 screen on 2026-12-24. These files write it down.

- **Goal:** the host sees the match and changes every V1 setting without a file. The interface belongs to the game and does not look like a stock template.
- **Form:** a responsive web application, computer first, then phone.
- **Base:** shadcn/ui, style Vega on Base UI, base colour `zinc`. The [architecture](../arch-spine-palaestra-v1/arch-spine-palaestra-v1.md#stack) holds this choice too.
- **V1 is in 2D.** A 3D match view waits for V2.

## Visual identity and tokens

The design system is called **Dromos**, after the running track of a palaestra.

A folded hexagon of silver and orange metal, taken from the logo. Black, steel and one orange. One font, Archivo, condensed for titles and numbers. Square corners, thin lines, no cards. Details: [Colors](DESIGN.md#colors), [Typography](DESIGN.md#typography), [Shapes](DESIGN.md#shapes).

## Information architecture

Five screens behind sign-in, in a side menu that can hide: Live match, Match settings, Server settings, History, Accounts. The live match comes first. Details: [Information Architecture](EXPERIENCE.md#information-architecture).

## Component and state patterns

Three components are ours to write: the score bar, the hexagon clock and the slot meter. The rest comes from shadcn/ui with our look. Details: [Components](DESIGN.md#components), [Component Patterns](EXPERIENCE.md#component-patterns), [Settings](EXPERIENCE.md#settings), [State Patterns](EXPERIENCE.md#state-patterns).

## Interaction and accessibility

One Save button for all settings. Enter validates, Escape closes. The keyboard reaches everything, and axe-core finds nothing. Details: [Interaction Primitives](EXPERIENCE.md#interaction-primitives), [Accessibility Floor](EXPERIENCE.md#accessibility-floor).

## Key system flows

| Flow | PRD journey |
|---|---|
| [Alex runs an evening](EXPERIENCE.md#flow-1--alex-runs-an-evening-uj-1) | UJ-1 |
| [Robin opens a new server](EXPERIENCE.md#flow-2--robin-opens-a-new-server-uj-3) | UJ-3 |
| [Sacha removes a player during a match](EXPERIENCE.md#flow-3--sacha-removes-a-player-during-a-match) | Part of UJ-1 |

UJ-2 happens in the game, not in the web interface.

## Artifacts and handoffs

- **Before the code exists,** these files are the reference. The maintainer draws in a separate tool. A drawing is a proposal until it is here. Nobody needs access to that tool to contribute.
- **Once the code exists, the code is the reference** for exact values: colours, sizes, limits, texts. The pull request that creates the theme file removes these values from DESIGN.md, which keeps names, roles and rules.
- **If the files disagree,** DESIGN.md and EXPERIENCE.md win over any mockup and over the HTML page.
- **A visible change** shows the light theme, the dark theme and phone width in its pull request. It updates these files only when a rule changes, such as what orange means.
- **The HTML page** shows the design validated on 2026-12-24. It stops being updated once the theme file exists.
- **Next:** E05 and E06 design their own screens from here, with their missing states.

## Open questions

None of these blocks the setup of the web interface.

| Question | Who decides | Before |
|---|---|---|
| Which address does the live match show? The server does not know its public address | Architect | E05 screens |
| How does the live match receive scores and time, and how often? | Architect | E05 screens |
| "Show" and "Copy password" need the API to send the server password to every signed-in account. Is that accepted? | Maintainer, with the architect | E05 screens |
| Are the [starting values](EXPERIENCE.md#settings) of the settings right, and which limits does the client impose? | Maintainer, in the game | E05 settings stories |
| When a match starts with fewer slots than connected players, who leaves? | Architect | E03 stories |
| Can a member change their own password? V1 scope does not say. Today the only way is to delete the account and add it again | Product manager | E06 design |
| Where do the logo files go in the repository? | Maintainer | First web interface story |
