# Goals of Core Rules

*Set on 2026-12-09, when the project adopted its kit, from the decisions
taken since 2026-10-09. Each rule points to its entry in
[decisions.md](decisions.md).*

Core Rules is a Linux, Windows 11 and macOS version of AD&D Core Rules 2.0
and its Expansion, written in Rust.

## The target

Done means two things, in order. First, **parity**: everything the original
AD&D Core Rules 2.0 Expansion (`TSRP3.EXE`, 1999) does, the app does on
Linux, Windows 11 and macOS, the way the original does it, reading and
writing the original's own files byte for byte where possible, except what
a decision took out of scope. Parity was reached with 1.0.0 (2026-10-24) on
Linux and kept on Windows (1.0.1) and macOS (1.1.0). Second,
**independence**: the app improves on the original and moves away from it
step by step, until it no longer needs the original's files to work. The
[inventory](inventory/README.md) turns this into rows; the features of
each release of the second part are chosen by Wagner Brahm.

## The rules of the target

1. **In scope:** everything the original Expansion does; the reference for
   behaviour and for every file is the original program and the files it
   writes (D-002, D-016).
2. **Everything new follows the Expansion.** A Core Rules 2.0 installation
   opens read-only and is imported, the way the Expansion converts a 2.0
   package (D-007).
3. **Out of scope but kept on record:** Map Maker II, the Campaign Mapper,
   the dice roller (D-008), Core Rules 1.0 and the patch files (D-009), a
   `.mon` file (D-010), and the catalogue of the
   [earlier log](decisions.md#left-out-on-purpose). Such rows stay in the
   inventory with their reason.
4. **No TSR or Wizards of the Coast content in the repository.** The app
   reads the rules data, books, pictures, help and the texts kept in the
   executable from a copy the user owns (D-003, D-011).
5. **Every platform the same.** A feature ships only when it works on
   GNOME, Windows 11 and macOS; rules and data stay in the backend
   (D-028, D-040).
6. **After 1.0, independence** step by step, with the original's formats
   kept as an export as long as users ask (D-018).
7. **A new version of the reference** is a review of the inventory, not a
   change of target in the middle of a phase.

## Verification

What the work is checked against, and where: see
[verification.md](verification.md).

## Technology and distribution

Rust (edition 2024, 1.88 or newer) for the backend and the Linux and
Windows apps; GTK 4 and libadwaita on Linux (D-001), WinUI 3 through
windows-reactor on Windows 11 (D-030), SwiftUI over UniFFI on macOS, Apple
Silicon only (D-041, D-042). Linux ships as `.deb`, `.rpm`, pacman package,
Flatpak (also from the project's signed repository) and AppImage; Windows
through the Microsoft Store (D-031); macOS as a `.dmg` on the GitHub
release (D-043). One `v*` tag publishes the three (D-040).

## Documentation and code

The project is documented for outside contributors, human or agent:
architecture, decisions, roadmap, every file format in
[formats](formats/README.md). Every source file is commented so that a
person or an agent understands how it works by reading it alone
([CONTRIBUTING.md](../CONTRIBUTING.md#comments)).

## What is not done

Whatever a set of tasks leaves undone is recorded with its reason in
[backlog](backlog/README.md), and the backlog of a phase is worked at the
end of that phase.
