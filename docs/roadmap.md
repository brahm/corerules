# Project plan and roadmap

Where the project stands and what comes next. The decisions that shaped
it are in the [decision log](decisions.md). How the plan went from the
first day to 1.2.0 is in [roadmap-history.md](roadmap-history.md).

## Where we are

1.2.1, published on 2026-12-24, is the latest release, on Linux,
Windows 11 and macOS: a maintenance release with the fixes of the audit
of the whole code (D-061). Development has been paused since 2026-12-09
(D-053).
Phases P1 to P5 are done. P6 waits until Wagner Brahm plans it again.
P7, the maintenance documentation and the code comments Wagner Brahm
asked for on 2026-12-23, is done since 2026-12-24 (D-057).

## Phases

The phases of the plan, as the [progress dashboard](dashboard/README.md)
reads them: keep the table's form, one row per phase, the id in bold at the
start of the first cell, the number of rows of the
[inventory](inventory/README.md) it owns (or `-`) and the estimate in days
(or text). Phases P1 to P4 are the work done before the project adopted
its kit (decision D-046), written as phases afterwards; their estimate is
the time they took. The sections below tell each one in full.

| Phase | What it delivers | Inventory rows | Estimate (days) |
| --- | --- | --- | --- |
| **P1** Linux 1.0 | Every feature of the original Expansion on Linux, from the first plan and the parity audits to 1.0.0 (2026-10-09 to 2026-10-24) | 29 | 16 |
| **P2** Confirm 1.0 is stable | Real-user fixes in 1.0.0-rc2, 1.0.0 and the signed Flatpak repository ([step 1](roadmap-history.md#step-1-confirm-that-10-is-stable-done)) | 2 | 2 |
| **P3** Windows 11 | The WinUI 3 app on the Microsoft Store, released as 1.0.1 ([step 2](roadmap-history.md#step-2-windows-11-done)) | 2 | 3 |
| **P4** macOS | The SwiftUI app for Apple Silicon, released as 1.1.0 ([step 3](roadmap-history.md#step-3-macos-done)) | 2 | 2 |
| **P5** Import Add-ons | The first release of step 4: Import Add-ons and the Community Add-ons Collection as a `.zip`, in 1.2.0 ([step 4](#step-4-new-features-and-independence-from-the-original)) | 2 | 1 |
| **P6** Paused: the rest of step 4 | Nothing planned: development is paused, and Wagner Brahm plans this phase again when it resumes (decision D-053). It holds the four independence rows and the two audits, run on 2026-12-23 at the maker's request (D-056, PL-017), and the fixes of the audit of P7 (PL-018) and of the two findings that waited for a decision (D-059, PL-019), and the release 1.2.1 that ships them (D-061, PL-020) | 8 | 0 |
| **P7** Maintenance documentation | A guide for a person maintaining the project by hand, a map of every source file, and every file and public item commented by the standard of CONTRIBUTING.md, each kept so by a check ([P7](#p7-maintenance-documentation)) | 2 | 2 |

**Estimate: 26 working days**, the 24 that P1 to P5 took and the 2 of P7,
estimated at 3.
P6 is paused and has no estimate (decision D-053): its 0 keeps it out of
the forecast until Wagner Brahm plans it.

## How a phase runs

1. Start: list the inventory rows of the phase and, for each, how it
   will be checked ([verification.md](verification.md)) and, when no
   reference defines it, its [specification](specs/README.md). Order them:
   what unblocks other work first, then what the owner asked for first,
   then what carries most risk. Set the phase to `in-progress` in
   [`dashboard/phases.tsv`](dashboard/phases.tsv).
2. Work: each item comes with tests, comments by the standard of
   [CONTRIBUTING.md](../CONTRIBUTING.md), and its inventory row updated.
3. **Anything left undone** gets a row in
   [`backlog/deferred.tsv`](backlog/README.md) in the same pull request,
   and the owner is told which item moved to which phase.
4. End: the backlog of the phase is worked, then
   `scripts/check-backlog.py --phase NAME` and `scripts/check-all.sh` pass.
   The phase is set to `done`, and its estimate is corrected here and in
   [`dashboard/forecast.tsv`](dashboard/forecast.tsv).

## Step 4: new features, and independence from the original

From 1.0 on, the app improves on the original and moves away from it step
by step (D-018). The goal is an app that no longer needs the original's
files. Wagner Brahm chooses what each release contains, from their own
ideas and the users' requests. This is the direction:

1. Add what the original never had, in files it still opens. Users can
   keep both programs.
2. Keep data the original's formats cannot hold in the app's own files,
   beside the original's. The original ignores them.
3. Work with rules content from another source than the discs. Today the
   rules, books, pictures, help and some texts come from the user's disc
   or executable. Another source could be data the user or the community
   writes in the editors and packages, or content under an open license.
   The AD&D 2nd Edition content belongs to Wizards of the Coast and has
   no open license, so the app will still not ship it. This is the main
   open question of the step.
4. Leave the original's formats only when the app no longer depends on
   them. Keep an export to them for as long as users ask for it.

P5 delivered the first release of the step, 1.2.0 on 2026-10-30. Import
Add-ons imports a folder of add-ons in one go, and the Community Add-ons
Collection ships as a `.zip` for it (D-045). The rest of the step is P6,
paused.

## P7: maintenance documentation

Asked for on 2026-12-23, while development stays paused (D-057): the
project documented so that a person can maintain it by hand, without an
agent. Two rows:

- PL-015: a [maintenance guide](maintenance.md) (how to build, test and
  release on each system, where each kind of thing lives, how the usual
  changes are made) and a [map of every source file](code-map.md),
  written by `scripts/code-map.py` from the files' own headers and checked
  against them.
- PL-016: every source file with its header and every public item with
  its doc comment, by the standard of
  [CONTRIBUTING.md](../CONTRIBUTING.md#comments), and a test that fails
  when a new one lacks them.

The review of the code for bugs, performance and security runs beside it,
in its own thread of work, as the audits B-001 and B-002 of P6.

The phase closed on 2026-12-24. Its security audit read what pull
requests #147 and #148 changed. It confirmed 11 findings, one medium and
ten low. The nine that need no decision were fixed the same day, at
Wagner Brahm's choice (PL-018). They then asked for the last two, B-003
and B-004, to be settled too (D-059, PL-019). The audit of the whole code of 2026-12-23
([docs/audits](audits/2026-12-23.md)) stands as the code audit of the phase.

## Decisions pending

- The first features after 1.0, and the source of rules content without
  the discs (step 4, inventory rows PL-009 to PL-012), when development resumes.
