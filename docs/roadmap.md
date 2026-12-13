# Project plan and roadmap

Where the project stands and what comes next. The decisions that shaped
it are in the [decision log](decisions.md). How the plan went from the
first day to 1.2.0 is in [roadmap-history.md](roadmap-history.md).

## Where we are

1.2.0, published on 2026-10-30, is the latest release, on Linux,
Windows 11 and macOS. Development has been paused since 2026-12-09 (D-056).
Phases P1 to P5 are done. P6 waits until Wagner Brahm plans it again.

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
| **P6** Paused: the rest of step 4 | Nothing planned: development is paused, and Wagner Brahm plans this phase again when it resumes (decision D-053). It holds the four independence rows and the two audits | 4 | 20 |

**Estimate: about 44 working days**, between 34 and 64: the 24 that P1
to P5 took, and 20 for P6, between 10 and 40. The P6 part is a
placeholder: P6 is paused, and gets a real estimate when Wagner Brahm
plans it (decision D-056).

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

## Decisions pending

- The first features after 1.0, and the source of rules content without
  the discs (step 4, inventory rows PL-009 to PL-012), when development resumes.
