<!--
SPDX-FileCopyrightText: 2026 Wagner Brahm
SPDX-License-Identifier: MIT
-->

# PL-016: the whole code commented

## Goal

Wagner Brahm asked, on 2026-12-23, to "comment the whole code of the
project to explain it to whoever is reading the code". The standard is
the one of [CONTRIBUTING.md](../../CONTRIBUTING.md#comments): a header on
every file, a doc comment on every public item, and inside a body only
the why the code cannot show.

## Acceptance criteria

- AC-1. Every source file of the repository (Rust, Swift, Python, shell
  and PowerShell) opens with a header comment that says what the file is
  for.
- AC-2. Every public function, struct, enum, trait and type alias of the
  Rust crates has a doc comment (`///`), including `pub(crate)` and
  `pub(super)` items. A constant whose name is its whole meaning (the
  address tables of `cr-store/src/npc/texts.rs`, the widths of
  `cr-app/src/pdf/helvetica.rs`) is covered by its module's header
  instead.
- AC-3. A test fails when a file or an item that AC-1 or AC-2 covers
  lacks its comment, naming the file and the line.
- AC-4. No comment repeats the code, and no comment the change makes
  false is left: a reading of each file touched, recorded in the pull
  request.

## Out of this item

- Comments on test code's private helpers: a test's name and its
  assertion are its comment.
- Changes to the code itself, even where a comment would be easier with
  a rename: those are the review thread's, or a later item.

## How it is checked

`crates/cr-app/tests/docs.rs` walks the sources and cites AC-1 to AC-3.
AC-4 is a reading, named in the pull request.

## Assumptions

- The macOS code is commented in Swift's form (`///` on declarations,
  `//` in bodies), the scripts in Python's docstrings and shell's `#`.
- The items under `#[cfg(test)]` need no doc comments: they are not
  public to any caller.
- The scripts the kit owns (`docs/kit-files.tsv`) keep the comments the
  kit gives them: a kit update replaces them, so a comment added here
  would be lost. Their module docstrings are what the code map shows.
- The reading of AC-4 is the review of the pull request
  (`open-code-review`), whose record in `docs/dashboard/reviews.tsv`
  names each comment it corrected.

## Questions

None.
