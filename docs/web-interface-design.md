# Web interface design rules

These rules keep the design of the web interface and its code the same. They
apply to maintainers, contributors and coding agents. None of the checks below
exists yet: the first web interface stories build them.

## What is the reference

- The repository is the reference: its components, its theme variables and its
  approved screenshots.
- The maintainer designs new screens in a separate design tool. That design is
  a proposal until it is in the repository. A contributor never needs access to
  it.

## From a design to the code

1. The maintainer exports the design.
2. The pull request copies its theme variables, under the shadcn/ui names, and
   builds the screen.
3. The design and the running screen are compared side by side, with the same
   data and the same size.
4. The maintainer approves the result. The screenshots of the running screen
   become the approved screenshots.

## A change from a contributor

1. For a new screen or a visible redesign, open an issue first. A maintainer
   agrees on the idea before the code starts.
2. Reuse the components and theme variables of the repository.
3. Show the result in the pull request: light theme, dark theme and phone
   width.
4. A maintainer reviews the design in the pull request. After the merge, the
   maintainer updates their own design file if needed.

## Checks

| Check | What it blocks |
|---|---|
| Theme variables | A colour, radius or size in the code that differs from the last approved design export |
| Lint | A fixed colour written in a component |
| Screenshots | A screen that differs from its approved screenshot beyond a small tolerance |

- The screenshot check runs in one fixed browser image with fixed data, so that
  two runs give the same result.
- A changed screenshot is never approved by the person or agent who changed the
  screen. A maintainer approves it.
- The first comparison between a design and its screen is a human judgement:
  the two do not share the same code, so a pixel comparison would raise false
  alarms.
