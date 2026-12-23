<!--
SPDX-FileCopyrightText: 2026 Wagner Brahm
SPDX-License-Identifier: MIT
-->

# PL-015: documentation for maintaining the project by hand

## Goal

Wagner Brahm asked, on 2026-12-23, for "documentation of the project so
that a human is able to maintain the project by hand". The reader knows
Rust but not this code base. From the pages of `docs` alone, they set up
a machine, build, test and release the app on each system. They find the
file that does a thing, and they make the usual changes.

## Acceptance criteria

- AC-1. `docs/maintenance.md` exists. For Linux, Windows 11 and macOS
  it says what to install, how to build, run and test, and how a release
  is made. Each step names the command or the workflow that does it.
- AC-2. `docs/maintenance.md` tells how the usual changes are made. The
  list: a new action in the three apps, a new interface text and its
  translations, a new field of a file format, a new section of the
  library, a change to a user database editor, a new package of the
  add-ons, and an update of the website and the dashboard.
- AC-3. `docs/code-map.md` lists every source file of the repository
  (Rust, Swift, Python, shell and PowerShell) with what it is for. The
  text comes from the file's own header, and the files are grouped by
  crate or folder.
- AC-4. `scripts/code-map.py --check` fails when a source file is
  missing from the map, listed without existing, or described otherwise
  than its header says. `scripts/code-map.py` writes the map again.
- AC-5. The check of AC-4 runs with the tests, so that a pull request
  that adds a file without updating the map fails.

## Out of this item

- The comments inside the code: PL-016.
- The review of the code for bugs, performance and security: the audits
  B-001 and B-002 of P6, in their own thread of work.
- A rewrite of the pages that already exist (`architecture.md`,
  `formats`, `engineering.md`, `CONTRIBUTING.md`): the guide points to
  them and fills what they leave out.

## How it is checked

`crates/cr-app/tests/docs.rs` cites each criterion: it reads the guide
for the sections AC-1 and AC-2 name, and runs `scripts/code-map.py
--check` for AC-3 to AC-5.

## Assumptions

- The guide is in English, like every page of `docs` (AGENTS.md,
  Language). The report to the maker is in pt-BR.
- The map is written by a script from the headers of the files, not by
  hand, so that it cannot drift from the code without a check failing.

## Questions

None.
