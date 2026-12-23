# Project log

The history of Core Rules from its first day, written to be read on
its own: what was done, each decision with its reason, and what each
decision led to. It is the source for posts about the project and for the
project page, and the long form of [decisions.md](decisions.md), which
keeps one row per decision.

This is a living document. [The timeline](#timeline) is built from the
pull requests merged into main; [the decisions](#decisions-with-their-reasons-and-consequences)
are written by hand. See [Keeping this log](#keeping-this-log).

Dates are the owner's local dates (America/Sao_Paulo).

## Core Rules in one paragraph

Core Rules is a Linux, Windows 11 and macOS version of AD&D Core Rules 2.0
and its Expansion (TSR/Evermore, 1998-1999), the character manager and
Dungeon Master's toolkit for AD&D 2nd Edition, written in Rust and reading
and writing the original's own files. One person, Wagner Brahm, decides and
approves; an AI model (Claude) writes the code, the tests and the
documentation. It reached parity with the original in 1.0.0 (2026-10-24),
was released on Windows 11 in 1.0.1 and on macOS in 1.1.0, and 1.2.0
(2026-10-30) began the step that moves it away from the original.

## Why the project exists

In the owner's words, from the project's brief: "Construir uma réplica em
rust multiplataforma do aplicativo Advanced Dungeons & Dragons Core Rules
2.0" (build a cross-platform Rust replica of the AD&D Core Rules 2.0
application). The original is a Windows 98 program that only runs today
under Wine or on old machines, and its users' characters and add-ons are
locked in its formats.

## Timeline

Each change merged into main, newest first, with the description of its
pull request: what was delivered, the decisions it follows or assumed,
and what was left undone. `scripts/records.py` writes it between the
markers. The entries below the markers were written by hand before the
kit 2.0.

<!-- records: begin, after 689e0ad -->
<!-- records: end -->

### 2026-12-09: the project adopts its kit

- Project Kit 1.23.3 installed for Claude only (D-046): the rules in
  `AGENTS.md`, the skills, the checks of `scripts/check-all.sh` and
  `checks.yml`, the records and the automatic review of `review.yml`.
- The decision log moved to `D-nnn` rows; the S and P decisions are
  copied with their old ids and the earlier tables kept (D-047).
- The dashboard is published inside the website by `pages.yml` at
  `/dashboard/`, not by a workflow of its own (D-048).
- `REUSE.toml` marks the box art, the original's screenshots and the
  community add-ons apart from the project's MIT files (D-049).
- The work done so far written as phases P1 to P4, step 4 as P5, and an
  inventory of 48 rows in four tracks (D-052).
- Left undone: the ponytail and security audits of the whole repository
  that adoption asks for (B-001, B-002), now in P6.
- Development paused (D-053): P5 closed with 1.2.0, and P6 holds the rest
  of step 4 and the two audits, unplanned until development resumes.

### 2026-10-09 to 2026-10-30: from the first plan to 1.2.0

Told release by release in the [roadmap](roadmap-history.md#releases): 0.1.0 on
2026-10-10, parity in 0.9.0 (2026-10-23), 1.0.0 on 2026-10-24, Windows 11
in 1.0.1 (2026-10-27), macOS in 1.1.0 (2026-10-29), Import Add-ons in
1.2.0 (2026-10-30), through pull requests #1 to #142.

## Decisions, with their reasons and consequences

The decisions taken before the kit keep their reasons in the
[earlier log](decisions.md#earlier-log-ids-before-the-kit) and in the
[roadmap](roadmap.md); from D-046 on, they are told here.

### D-046: the project adopts Project Kit (2026-12-09)

Decision. The project follows Project Kit 1.23.3, for Claude only.

Why. Wagner Brahm asked for the project to follow the kit.

What followed. Every pull request now updates the inventory, the
dashboard, `HISTORY.md` and this log, and gets an automatic review.

### D-047: the earlier decision ids stay (2026-12-09)

Decision. New decisions are `D-nnn`; the S and P decisions are copied
as `D-001` to `D-045` with their old id, and the catalogues F, B, K and X
keep their tables.

Why. The kit's checks read only `D-nnn` rows, and the old ids are
cited in the README, the roadmap, a workflow and comments of the code;
renumbering them all would touch code for no change of behaviour.
Recommended and chosen by Wagner Brahm.

### D-048: the dashboard inside the website (2026-12-09)

Decision. `pages.yml` builds the dashboard into `_site/dashboard/`.

Why. GitHub Pages serves one deployment per repository: the kit's
`dashboard.yml` would have replaced the website and the Flatpak
repository with the dashboard alone, and the other way round.

### D-049, D-050 and D-052: assumed while adopting (2026-12-09)

Decision. The licence marks of `REUSE.toml` (D-049), the kit's
workflows beside the project's (D-050), and the phases and estimate of
the roadmap (D-052).

Why. The kit needs each of them and the owner had not said, so each
was first recorded as `Current (assumed, not contested)`.

What followed. The same day Wagner Brahm confirmed D-049 ("the
third-party art is used as fair use; the rest is original, made for the
project, or in the public domain") and D-050. D-052 was replaced by D-053
the same day.

### D-053: development paused (2026-12-09)

Decision. P5 closes with 1.2.0; what is left of step 4 waits in P6,
with no plan and no estimate.

Why. In Wagner Brahm's words: "I will not continue development for
now; suspend P5. When I resume development I will restart the planning."

Consequences. The dashboard shows no phase in progress and no
forecast beyond the work done.

### D-056: the two audits run while development is paused (2026-12-23)

Decision. At Wagner Brahm's request to review all the code for bugs,
slow paths and security problems, the two audits that D-053 moved to
P6 (B-001, the audit of the code, and B-002, the security audit) run
now over the whole repository. The confirmed findings whose fix is
small and safe are fixed in the same set of tasks, each with a test
that failed first. The rest of P6 stays paused.

Why. The request names the whole code base and asks for fixes; the
audits were the planned shape of that work, and running them records
the result where the next audit can compare it.

Consequences. The audit report is `docs/audits/2026-12-23.md` and the
security register in `docs/security` holds the run and its 26
records. Twenty-one security findings and about twenty other bugs are
fixed; what needs the maker's decision, a platform this host cannot
build, or a check against the original went to the backlog (B-003 to
B-010), all in P6. The two decisions the audit asks of the maker are
the escaping of the HTML sheet export (B-003) and a bound on what an
encounter template can roll (B-004).

### D-054 and D-055: the kit 2.0 (2026-12-12)

Decision. The project moves to Project Kit 2.0 on the frontier profile
(D-054). The Linux checks move from ci.yml to the kit's project.yml, in a
job still named `test` (D-055).

Why. Wagner Brahm asked for the newest kit. The kit gives Claude Opus the
frontier profile. The kit 2.0 runs a project's own checks from
`scripts/project-checks.sh`, so the Linux job of ci.yml would have run
them twice.

Wagner Brahm confirmed D-055 on 2026-12-13, and it replaced D-050,
whose clause on ci.yml it changes.

What followed. Every kit update brings back `dashboard.yml` and drops the
line-end rules of `.gitattributes`. `scripts/project-checks.sh` now fails
until both are fixed.

## What changed direction, and what it cost

Flathub was dropped for the project's own Flatpak repository (D-022 and
D-023 replaced by D-027, then D-029), and the Linux add-ons installer for
a `.zip` and Import Add-ons (D-026 replaced by D-045).

## Where the project stands, and what comes next

On 2026-12-12: the project follows the kit 2.0. On 2026-12-09: 1.2.0 is the latest release, on the three systems.
Development is paused (D-053); the rest of step 4 waits in P6 until
Wagner Brahm resumes it and plans it again.

## Keeping this log

This log is one of the documents kept throughout the project, with the
inventory, the backlog register, the dashboard and HISTORY.md.

1. The timeline and [HISTORY.md](../HISTORY.md) are written once, as the
   title and the description of each pull request, which become the
   commit message on main when it is merged with squash.
   `python3 scripts/records.py` copies them here; never edit them
   between the markers.
2. When the maker takes a decision, or one is replaced, add it to
   [decisions.md](decisions.md) first, then here with its reason, in the
   maker's words where they exist, and its consequences. Never rewrite an
   old entry to fit a new decision: add the new one and say what it
   replaced.
3. When a consequence only shows later (an estimate missed, a decision
   that cost rework), add it to the decision it belongs to and to "What
   changed direction".
4. Keep the numbers dated.
