<!--
SPDX-FileCopyrightText: 2026 Wagner Brahm
SPDX-License-Identifier: MIT
-->

# Code comments and the code map

> Every source file opens with a header and every public Rust item has a doc comment. A test keeps it so. `docs/code-map.md` comes from the headers, by `scripts/code-map.py`, never by hand.

Tags: maintenance, documentation
Updated: 2026-12-24

## What we know

- The standard is the Comments section of `CONTRIBUTING.md`. The rows
  are PL-015 and PL-016. The decision is D-057: maintenance goes on
  while development is paused.
- `crates/cr-app/tests/docs.rs` fails when a file has no header, a
  public item has no doc comment, the maintenance guide loses a
  section, or the code map is stale. It names the file and the line.
  It skips the bodies of `#[cfg(test)] mod … {` and of `macro_rules!`,
  and the files under a `tests` folder.
- A doc comment sits right above its item or its attributes. A `//`
  note between them hides it from the test. This happened on the
  `Class` enum of `cr-formats`.
- The scripts the kit owns (`docs/kit-files.tsv`) are not commented
  here. A kit update replaces them.
- Hex numbers in comments are routines of `TSRP3.EXE`, or of
  `EVERMORE.EXE` for Core Rules 2.0. `IDD nnn` is a dialog id.
  `unknown_0x2c` is a member by offset. The section "Reading the code"
  of [maintenance.md](../maintenance.md) lists these conventions.
- A comment written from the signature alone is often wrong. The
  review of the first comment pass found 21 that said more or other
  than the code does: a default, a fallback, which dialog a view is.
  Read the body before writing the comment.
- Phase P7, which held this work, closed on 2026-12-24. New code still
  has to pass the test, and the map is written again with the script.

## Related

- [Glossary](glossary.md)
