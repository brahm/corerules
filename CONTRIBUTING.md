# Contributing to Core Rules

Thank you for looking. Read [docs/README.md](docs/README.md) first: it
points to the goals, the architecture and the roadmap. Coding agents follow
the same rules, stated for them in [AGENTS.md](AGENTS.md).

## Build and test

```sh
# How to build and run the project: fill in.
scripts/check-all.sh          # every check the CI runs
```

While you work, run the tests of what you changed; run
`scripts/check-all.sh` once before you send the change.

## What a change needs

1. **A row to point to.** Work belongs to a row of the
   [inventory](docs/inventory/README.md). Name the rows in the pull request
   and in the tests.
2. **Its behaviour written down.** What no reference defines has
   acceptance criteria in a page of [docs/specs](docs/specs/README.md),
   written before the code.
3. **Tests.** Engine code has unit tests; behaviour that a reference defines
   is compared with a reference case ([docs/verification.md](docs/verification.md));
   each acceptance criterion has a test that cites it; the interface is
   tested the way the docs describe.
4. **The architecture and the standards kept.** See
   [docs/architecture.md](docs/architecture.md) and
   [docs/engineering.md](docs/engineering.md), which also has the list
   for reviewing a change before it is sent.
5. **Extensions documented.** Anything that extends a standard (a format,
   a protocol, a component library) is documented in the same change.
6. **Nothing dropped silently.** What you meant to do and did not gets a
   row in [docs/backlog/deferred.tsv](docs/backlog/README.md) in the same
   pull request.
7. **Licenses.** Every file has an SPDX header or is covered by
   `REUSE.toml`. Nothing whose licence forbids it enters the repository.

## Comments

Code is read by people and by agents, often one file at a time, without
the rest of the project at hand. Comment so that either one understands a
file from the file itself, and never say what the code already says.

- **Each source file** opens with a short header, one to three lines:
  what the file is for and where it fits (what calls it, what it relies
  on). A named pattern it uses is named there.
- **Each public or exported item** (a function, class, type or endpoint
  that other code calls) has a short doc comment in the form its language
  expects: what it does, its inputs and output, the errors it raises and
  any side effect. Leave out what the name and the types already say. A
  private helper whose name says it all needs none.
- **Inside a body**, a comment says only the why the code cannot show: a
  limit, an order that matters, a workaround, the reason for the less
  obvious way, in a line or two. Cite the row or decision that explains a
  behaviour: `(F-104)`, `(D-003)`. When the reason needs more, point to
  the page of `docs`.
- A deliberate shortcut says its limit and when to upgrade:
  `shortcut: <the limit>, <when to upgrade>`.
- No comment that repeats the code, no commented-out code, and no notes
  about the history of a change: that belongs in the commit message. A
  comment the change makes false is fixed in the same change.
- Comments are in en.

## Commits and pull requests

A commit message says what changed and why, in the imperative, with a
subject of at most 72 characters. A pull request names the inventory rows
it covers, says how it was tested and whether a revert can undo it, and
lists what it left undone (the
[template](.github/pull_request_template.md) asks for each).
