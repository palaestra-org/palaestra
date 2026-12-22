# Palaestra V1: web interface design direction

Status: chosen by the maintainer (shadcn/ui style Nova, after comparing all eight styles on the same screen). Input to the shadcn/ui setup, owned by the UX designer (see the open decision in the [architecture spine](../arch-spine-palaestra-v1/arch-spine-palaestra-v1.md)). It covers E05 and E06 and is not a screen design.

## Intent

The host opens the interface during an evening to change a rule, check who is connected, or kick a player. The tool must be fast to scan and calm. Self-hosters who do not know the project must find it welcoming, not technical.

- **Dense, not cramped.** 18 players and every setting with little scrolling, and text stays at 14 px.
- **Neutral surfaces, rare orange.** The primary button is ink. Orange, taken from the logo, only marks what is live or changed.
- **Two themes, light and dark,** equal in quality. No other theme in V1.

Colours come from the logo (slate and orange). Nothing imitates Black Ops 2 or Plutonium.

## shadcn/ui setup

Style and base colour cannot change after setup. The other values can be changed later by editing CSS variables.

| Setting | Value | Note |
|---|---|---|
| Style | **Nova** | "Reduced padding and margins for compact layouts" (shadcn/ui) |
| Base colour | **Zinc** | Cool neutral; fits the slate in the logo |
| Radius | `--radius: 0.625rem` | The shadcn default, as in the comparison the choice was made on |
| Body font | **Inter** | Tabular figures on for scores, pings and counts |
| Heading font | Same as body | No separate heading font |
| Icons | **Lucide**, the only icon library | |
| Primitives | Base UI | As set by the architecture spine; do not mix with Radix |
| CSS | Tailwind CSS, CSS variables on | |

Component values in this document were read from the official style file, [`style-nova.css`](https://github.com/shadcn-ui/ui/blob/main/apps/v4/registry/styles/style-nova.css) in the shadcn/ui repository, on 22 December 2026. The option labels of the shadcn create builder were not checked: at setup, pick the options that give the values above.

## Theme tokens

Tokens are the standard shadcn names plus three additions. Hex values are the design source; the setup may convert them to the format shadcn generates (OKLCH) without changing the colour. Zinc supplies the neutrals. The rows marked **override** differ from a stock Zinc setup.

| Token | Light | Dark | Role |
|---|---|---|---|
| `--background` | `#FAFAFA` | `#0C0C0E` | Page |
| `--foreground` | `#18181B` | `#F4F4F5` | Text |
| `--card`, `--popover` | `#FFFFFF` | `#141417` | Cards, menus, dialogs |
| `--muted` | `#F4F4F5` | `#1F1F23` | Quiet fills, card footers, row hover |
| `--muted-foreground` | `#5F5F68` | `#A1A1AA` | Secondary text |
| `--border` | `#E4E4E7` | `rgb(255 255 255 / 10%)` | Decorative dividers; outline button edges in light |
| `--input` (**override**) | `#8A8A93` | `#777780` | Edges of fields, checkboxes and radios; switch off; outline button edges in dark |
| `--primary` | `#18181B` | `#F4F4F5` | Primary button, switch on |
| `--primary-foreground` | `#FAFAFA` | `#18181B` | Text on primary |
| `--secondary`, `--accent` | `#F4F4F5` | `#27272A` | Hover fills, as in shadcn |
| `--destructive` (**override**) | `#B91C1C` | `#FCA5A5` | Kick, restart confirmation, delete |
| `--ring` (**override**) | `#EA580C` | `#FF8412` | Focus ring |
| `--live` (**addition**) | `#C2410C` | `#FF8412` | Brand orange: live match, changed value |
| `--success` (**addition**) | `#15803D` | `#4ADE80` | Alive, saved, healthy |
| `--warning` (**addition**) | `#8F5A06` | `#FACC15` | Pending, degraded, refused client |

`--accent` keeps its shadcn meaning (hover fill). Brand orange is `--live`, never `--accent`, so components copied from shadcn behave as expected. The three additions must be exposed to Tailwind in the `@theme inline` block.

Two values were changed for contrast after the comparison page: `--input` (stock Zinc field edges are barely visible) and dark `--destructive` (`#F87171` gave 4.03 on the hovered button). Nova also uses `--input` as a tint in the dark theme (field and outline button fills), so dark fields look a little lighter than in stock Zinc.

### Shape, spacing, type

As Nova generates them; do not override `--spacing` or component sizes.

| Element | Value |
|---|---|
| Buttons, fields, select | 32 px high (small button 28 px), radius `lg` 10 px (small button 8 px) |
| Cards and dialogs | radius `xl` 14 px, 16 px inner spacing, 1 px ring of `foreground` at 10 %, no shadow |
| Card footer | `--muted` at 50 % with a top border |
| Tables | header 40 px, cells 8 px padding |
| Forms | 8 px inside a field, 20 px between fields |
| Badges | 20 px high, fully rounded, 12 px text |
| Type | body 14 px, card title 16 px / 500, page title 24 px / 600, helper text 14 px |

## Rules for components

1. **No fixed colour in components.** Use token classes only (`bg-card`, `text-muted-foreground`, `border-input`, `text-live`). No hex, no `rgb()`, no Tailwind palette colours (`bg-zinc-900`, `text-orange-600`). The theme is then the only place that holds colour.
2. **Orange means "live" or "changed", nothing else.** Allowed: the live-match dot, a changed-value label, the focus ring, the active-tab underline if used. Not allowed: decoration, charts, buttons, links in body text.
3. **One primary button per view.** It is ink (`default` variant). Secondary actions use `outline`, tertiary use `ghost`.
4. **Destructive actions** (kick, restart server, delete account) use the style's `destructive` variant (tinted fill, red text) where the action sits on its own row, such as Kick. Restart server is an `outline` button in the page header. All of them ask for confirmation in a dialog that names the target ("Kick Rook_44?"), with the `destructive` variant on the confirm button.
5. **Icons:** Lucide only, at the size the component sets (16 px, 14 px in small buttons), stroke 2, always next to a text label, except in icon-only buttons, which carry an `aria-label`. Decorative icons are `aria-hidden`.
6. **Forms:** label above field, helper text below, one column on narrow screens, two columns from 640 px. A changed field shows "Changed · was X" in `--live`. A card with unsaved changes shows "N changes pending", **Discard** (ghost) and **Save changes** (primary). Fields are not saved on blur.
7. **Applies at the next match.** Every settings view that is subject to INV-8 carries the same notice at its top: an `Alert` in its default variant with the Lucide `info` icon. Never use the warning colour for it: it is not a problem.
8. **Tables** (players, history, accounts): sticky header, numbers right-aligned in tabular figures, row actions right-aligned, `--border` row dividers, no zebra striping. State is a coloured dot plus a word, never colour alone.
9. **Density:** keep Nova's sizes. Do not add padding to make a view look airier; split the view instead.
10. **Elevation:** cards are flat, edged by the ring Nova sets. Menus and dialogs keep what the style gives them.
11. **Motion:** the style's own transitions (about 100 ms) and no added decoration. Honour `prefers-reduced-motion`.
12. **Theme switch:** light, dark and "system", stored per browser; default is "system". No flash of the wrong theme on load.
13. **Restyling:** a future theme changes only the token table, radius and font. A component that needs a change to look right under another theme is a defect in that component.

## States every screen must cover

Empty (no players connected: say how to join, with the server address), loading (skeleton rows, not a spinner on the whole page), error (what failed and what to try; the API is unreachable while a match keeps running, so say so), permission (the account may not act: disable the control and say why), and saved or failed feedback (toast for success; inline message for a failed save, keeping the edited values).

## Accessibility

The target is WCAG 2.2 AA in both themes. Computed ratios; translucent fills are blended over the card:

| Pair | Light | Dark | Required |
|---|---|---|---|
| Text on page | 16.97 | 17.78 | 4.5 |
| Muted text on card | 6.32 | 7.17 | 4.5 |
| Muted text on card footer | 6.05 | 6.77 | 4.5 |
| Primary button label | 16.97 | 16.12 | 4.5 |
| Primary button label, hovered | 9.01 | 10.50 | 4.5 |
| `--live` text on card | 5.18 | 7.50 | 4.5 |
| `--success` text on card | 5.02 | 10.55 | 4.5 |
| `--warning` text on card | 5.78 | 12.01 | 4.5 |
| `--warning` text on `--muted` | 5.26 | 10.73 | 4.5 |
| Destructive button label | 5.45 | 6.44 | 4.5 |
| Destructive button label, hovered | 4.59 | 4.92 | 4.5 |
| Destructive button label, hovered row | 5.26 | 5.97 | 4.5 |
| `--ring` against page | 3.41 | 7.97 | 3 |
| `--input` edge against card | 3.42 | 4.15 | 3 |
| Switch off track against card | 3.42 | 3.09 | 3 |

`--border` and the card ring are decorative only. An edge that identifies a field uses `--input`; buttons are identified by their label. Information is never carried by colour alone. Keep Nova's focus style (a solid `--ring` border plus a soft 3 px halo). Re-run the ratios whenever a token changes.

## Open points

- Match the create builder's options to the setup table.
- Inter must be bundled with the build, with no request to an external font service: the management API serves the interface on one origin (AD-4) and self-hosters may run offline.
- Chart colours are out of scope for V1; no chart is planned.
