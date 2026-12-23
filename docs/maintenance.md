<!--
SPDX-FileCopyrightText: 2026 Wagner Brahm
SPDX-License-Identifier: MIT
-->

# Maintenance guide

How to keep Core Rules working and change it by hand, without a coding
agent. It is written for a person who knows Rust and has never read this
code. It does not repeat the pages it points to: the
[architecture](architecture.md) says how the parts fit, the
[formats](formats/README.md) describe every file of the original, and
[CONTRIBUTING.md](../CONTRIBUTING.md) says what a change needs. The
[map of the code](code-map.md) lists every source file with what it is
for.

## The lay of the land

| Folder | What is in it |
| --- | --- |
| `crates/` | The Rust workspace: the backend crates, the three apps and the `cr` command, one crate each ([architecture](architecture.md#the-parts)) |
| `macos/` | The SwiftUI app, its smoke test and the scripts that build the `.dmg` ([macos/README.md](../macos/README.md)) |
| `data/` | The desktop file, the AppStream metainfo with the release notes, the icons and the logo of the Linux app |
| `packaging/` | The `.deb`, `.rpm`, pacman, Flatpak and AppImage builds, the staging script every one of them uses, and the smoke test the release runs on clean systems |
| `addons/` | The Community Add-ons Collection and the scripts that bundle it as a `.zip` |
| `site/` | The landing page and the Flatpak repository published on GitHub Pages |
| `tests/fixtures/` | Files the project made for the round-trip tests, none from the original discs |
| `docs/` | The pages listed in [docs/README.md](README.md), the inventory, the backlog and the dashboard |
| `scripts/` | The checks, the records and the dashboard of the project, all Python 3 with no dependency beyond the standard library |
| `.github/workflows/` | CI, the packages, the website, the add-ons and the checks of the records |

Three rules shape every file ([architecture](architecture.md#the-boundaries)):

1. The backend crates (`cr-formats`, `cr-i18n`, `cr-store`, `cr-app`)
   hold no interface code. Each app (`cr-gtk`, `cr-win`, `cr-mac-ffi`
   with `macos/`) only draws what they return and calls them back.
2. Every game rule and every data access is in the backend. When the
   three apps do the same thing, the code that decides it lives once.
3. A file of the original is written byte for byte as the original
   writes it (D-002). A test reads a file, writes it back and compares.

## Set up a machine

### Linux

Rust 1.88 or newer, GTK 4.14 or newer and libadwaita 1.5 or newer. The
package names for Fedora, Ubuntu and Arch Linux are in the
[README](../README.md#building).

```sh
cargo build --release          # corerules, cr and the backend
cargo run -p cr-gtk            # the GNOME app from the checkout
cargo test                     # the tests of the default members
scripts/check-all.sh           # everything CI checks, in the same order
```

`scripts/check-all.sh` runs `scripts/project-checks.sh` first: `cargo fmt
--check`, `cargo clippy -D warnings` and `cargo test` over the workspace.
Without GTK on the machine it leaves `cr-gtk` out and says so. Then it
runs the checks of the records, listed under
[The records a change keeps](#the-records-a-change-keeps).

### Windows 11

Rust (rustup) and the Windows App Runtime 2.4, which the Windows app
loads at start. Visual Studio Build Tools give the linker. The GTK crate
does not build on Windows and is not needed there:

```powershell
cargo clippy -p cr-formats -p cr-store -p cr-i18n -p cr-app -p cr-cli -p cr-win --all-targets -- -D warnings
cargo test -p cr-formats -p cr-store -p cr-i18n -p cr-app -p cr-cli -p cr-win
cargo run -p cr-win
cargo build --release -p cr-win
crates\cr-win\package\make-msix.ps1 -Version 1.2.0 -Out target\package
```

The MSIX needs `makeappx` from the Windows SDK. It is not signed: the
Microsoft Store signs it. To install the unsigned layout for a test, turn
Developer Mode on and run `Add-AppxPackage -Register target\msix\AppxManifest.xml`.
The job `windows` of `ci.yml` does all of this on every pull request.

### macOS

An Apple Silicon Mac with macOS 14 or newer, the Xcode command line tools
and Rust. There is no Xcode project: `swiftc` builds the app.

```sh
cargo test -p cr-formats -p cr-store -p cr-i18n -p cr-app -p cr-cli -p cr-mac-ffi
macos/scripts/make-bindings.sh    # the bridge and its Swift side, in target/swift
macos/scripts/smoke-test.sh       # a Swift program that calls the bridge
macos/scripts/make-app.sh         # Core Rules.app and the .dmg, in target/macos
open "target/macos/Core Rules.app"
```

The app is signed ad hoc, with no developer account. macOS asks once
before it opens, as `macos/Package/Read Me First.txt` tells the user. The
job `macos` of `ci.yml` runs the three scripts on every pull request.

### The data the app needs

The app ships no content of TSR or Wizards of the Coast (D-003). It
reads the user's own copy: an installation of the original, its CD or
ISO image, or the data package that Extract Data from CD… makes from
them. The package lives in `~/.local/share/corerules/data` on Linux, in
`~/Library/Application Support/Core Rules/data` on the Mac and in
`Documents\Core Rules\data` on Windows (`data_package_dir` in
`crates/cr-store/src/lib.rs`). The `cr extract-data` command makes the
same package from a terminal.

For development, keep an installation of the Expansion under Wine, or a
data package made from the Expansion CD, and point the tests at it. A
Core Rules 2.0 installation opens read only; everything the app writes is
in the Expansion's layouts.

## Tests

The tests run in three layers:

- Unit tests inside the modules (`#[cfg(test)]`) test the rules with
  values from the books and from files the project made.
- Integration tests in `crates/*/tests/` open the fixtures of
  `tests/fixtures/` (characters of both programs, made by the project)
  and round-trip them byte for byte.
- Tests against the original's own data run only when the environment
  names it. Without the variables they pass and print that they skipped.

| Variable | What it points at | Who reads it |
| --- | --- | --- |
| `CORERULES_DIR` | An installation of the original or a data package (the folder that holds `Database/`) | Most integration tests of `cr-formats`, `cr-store` and `cr-app` |
| `CORERULES_GOLDEN` | A folder of files the original programs wrote, for comparison: exports, levelled characters, user databases | `cr-formats/tests/export.rs`, `cr-store/tests/advance.rs`, `party.rs`, `userdb.rs` |
| `CORERULES_ADDONS` | A folder of community add-ons | The import test of `cr-app/src/addons.rs` |
| `CORERULES_PRINT_TEXTS` | Set to `1`: the GNOME app prints every label it shows, for the language test of the packages | `cr-gtk/src/main.rs`, `packaging/smoke-test.sh` |

```sh
CORERULES_DIR="$HOME/.wine/drive_c/Program Files/AD&D Core Rules 2.0" cargo test
```

The generators (NPC, treasure, encounter) must give the same result as
the original for the same seed. `cr_store::encounter::Rand` is the MSVC
`rand()`, and the tests of `cr-store/tests/npc.rs`, `treasure.rs` and
`encounter.rs` compare with results read from the original.
[verification.md](verification.md) says what counts as a check.

Three tests guard the structure of the code itself:

- `crates/cr-app/tests/parity.rs`: every action of `cr_app::action` is
  in every app.
- `crates/cr-app/tests/docs.rs`: every source file has a header, every
  public item a doc comment, and `docs/code-map.md` matches the sources.
- `crates/cr-i18n/tests/catalogs.rs`: every text wrapped for translation
  has its translation in the six languages.

## Reading the code

The code ports a Win32 MFC program whose source was never published. Its
comments cite the evidence, in a few conventions:

- A hexadecimal address, `0x4bf418` or `5cde66`, is the address in
  `TSRP3.EXE` (the Expansion) of the routine that does the same thing.
  "2.0" before an address, or `EVERMORE.EXE`, means the Core Rules 2.0
  program. A dialog is cited by its resource id, `IDD 290`.
- A field named `unknown_0x2c` is the member at offset `0x2c` of the
  original's C++ object. Its meaning is not established; the
  [formats](formats/README.md) pages use the same names.
- `Tx(0x820924, 0x6c451c)` is a text the app reads from the program file
  at run time, at those addresses in the two programs
  (`cr_store::npc::texts`). The texts never enter the repository.
- "With no toolkit in it" in a header of `cr-app` means the module holds
  a screen's logic and state, which each app draws.
- A row id in parentheses, `(F-104)`, `(D-003)`, cites the inventory or
  the [decision log](decisions.md).

Each format module of `cr-formats` is a `record!` of fields in archive
order (`cr-formats/src/field.rs`). The macro writes the reader and the
writer from one list, so a field cannot be read and written otherwise.
`cr_store::Installation` opens a folder, finds its files with case
ignored, and hands out the catalog, the rules and the editors. The
`cr-app` modules take an `Installation` and return what to show.

The `cr` command (`crates/cr-cli`) is the quickest way to see what the
backend does without an interface: `cr survey DIR` lists the files and
their record counts, `cr chars`, `cr sheet`, `cr npc --seed`, `cr
treasure`, `cr encounter` and `cr table` run the generators and the
sheet. `cargo run -p cr-store --example catalog -- DIR` prints the
catalog.

## The usual changes

Each recipe names the files to touch, in the order to touch them. Every
change also needs its tests, its row and its record
([CONTRIBUTING.md](../CONTRIBUTING.md#what-a-change-needs)).

### A new action in the three apps

1. Declare it once in `crates/cr-app/src/action.rs`, in the `actions!`
   list, with a doc comment when the name is not enough.
2. GNOME: register it in `crates/cr-gtk/src/main.rs` with
   `gio::ActionEntry::builder(action::NAME.name)`, and add it to the
   menu or button that offers it.
3. Windows: handle `action::NAME` in the match of `crates/cr-win/src/app.rs`
   and offer it on the page or command bar.
4. Mac: add `static let NAME = Action("NAME")` to `macos/CoreRules/Action.swift`
   and the menu item or button that sends it. The bridge
   (`crates/cr-mac-ffi`) gets a method when the action needs the backend.
5. Until an app has it, list it in `NOT_YET_ON_WINDOWS` or
   `NOT_YET_ON_MACOS`. `cargo test -p cr-app` runs `parity.rs`, which
   fails when an app refers to no constant of the list, or to one that
   is not declared. A release waits until both lists are empty (D-028).

### A new interface text, or a translation

1. Write the text in American English where it is shown, wrapped:
   `tr("Save")`, `tr!("Deleted {name}", name)` or
   `trn!("{n} entry", "{n} entries", n)` in Rust, `tr("…")` in Swift.
   Game data (names of spells, monsters, items) is never wrapped.
2. Run `cargo run -p cr-i18n --example update-po`. It finds every
   wrapped text in the Rust and Swift sources, adds the new ones to
   `crates/cr-i18n/po/*.po` and drops the ones no longer used.
3. Translate the new entries in the five catalogs (`pt_BR`, `es`, `it`,
   `fr`, `de`). Keep the placeholders and the `_` of the mnemonic.
4. `cargo test -p cr-i18n` fails while an entry lacks a translation.

The catalogs are built into the program, so no file is installed for
them. The language is chosen in Preferences (Settings on Windows), and
the `cr` command and the exports stay in English.

### A new field of a file format

1. Find the field in the original: its offset in the object, the
   version that introduced it, and the files that carry it. Write it in
   the page of [formats](formats/README.md) that describes the file,
   with the evidence.
2. Add it to the `record!` of the module in `crates/cr-formats/src/` at
   its position in archive order. A field a version predates gets the
   condition the original's load code uses.
3. Run the round trips: `cargo test -p cr-formats` on the fixtures, and
   with `CORERULES_DIR` on the installation's own files. A byte of
   difference fails them.
4. Give the field its meaning in `cr-store` (the catalog, an editor, a
   rule) only once the round trip holds.

A difference from what the original writes is a decision of the maker
(D-002), not a fix.

### A new section of the library

1. Build the section in `crates/cr-store/src/catalog.rs`: a `Section`
   with a stable `id`, its title and icon, and its entries as groups of
   label and value rows.
2. In `crates/cr-app/src/library.rs`, say which filters and commands
   its entries offer; in `crates/cr-app/src/records/mod.rs`, map the
   section to a record kind when a user database backs it.
3. The three apps list the sections from `cr_app::library` and draw
   the groups generically. A section needs app code only for an icon
   (`crates/cr-win/src/app/section_icons.rs`,
   `macos/CoreRules/SectionIcon.swift`, the GNOME icon names in the
   catalog) or for a detail the generic view cannot show.
4. Add the section to the parity of the three apps with a screenshot of
   each, as [verification.md](verification.md#parity-documents) asks.

### A change to a user database editor

The editors of `cr-store/src/userdb/` describe each record kind as a list
of `FieldDesc` (`cr-store/src/userdb.rs`): the field's label, kind, how
to read and write it in the record, its page, and when it is enabled or
visible. `cr_app::records::form` turns the list into pages and asks the
original's questions; each app draws the fields by kind.

1. Add or change the `FieldDesc` in the kind's module (`races.rs`,
   `classes/`, `parts/`, `spells.rs`, `monsters.rs`, `powers.rs`,
   `traps.rs`, `tables.rs`, `templates.rs`).
2. If the field needs a new `FieldKind`, add it there and draw it in the
   three apps (`cr-gtk/src/userdb/widgets.rs`, `cr-win/src/app/record.rs`,
   `macos/CoreRules/Record.swift` through `cr-mac-ffi/src/record.rs`).
3. Test it in `crates/cr-store/tests/userdb.rs`: a record written by the
   editor must match the one the original writes for the same input
   (`CORERULES_GOLDEN`).

### A new screen on the three systems

A feature ships on GNOME, Windows 11 and macOS together (D-028, D-040).
Write it from the inside out:

1. The rules and the files in `cr-store`, with their tests.
2. The screen's state and steps in a module of `cr-app` "with no toolkit
   in it": what it shows, what the user may do, and the questions it
   asks through `cr_app::prompt`.
3. The GNOME dialog or page in `cr-gtk`, the Windows page in
   `cr-win/src/app/`, and for the Mac a session type in `cr-mac-ffi`
   that exposes the module as a form (`cr-mac-ffi/src/form.rs`), drawn
   by a view in `macos/CoreRules/`.
4. The actions that open it, as above.

### The Community Add-ons Collection

The add-ons are in `addons/`: `Comunidade.xpx.xz` holds the records,
`Comunidade-extras.xz` the pictures and the authors' texts, and the CSV
files the compatibility and conflict reports. `addons/tools/addons_zip.py`
builds the `.zip` that Import Add-ons… reads. The workflow `addons.yml`
builds it on every change under `addons/` and, on `main`, publishes it on
the release `addons`, whose tag follows `main` so that the download link
never changes. `addons/README.md` tells how the collection was made and
how to add to it.

### The website and the dashboard

`site/build.py` builds the landing page from `site/index.html` and the
screenshots; `scripts/dashboard.py` builds the progress dashboard from
the inventory, the roadmap, the backlog and git. The workflow `pages.yml`
runs both, adds the Flatpak repository (`packaging/flatpak/repo.sh`, signed
with the key in the `FLATPAK_GPG_PRIVATE_KEY` secret) and deploys the
site on every push to `main`. Only this workflow deploys Pages (D-048).
To see the page locally: `python3 site/build.py _site && python3
scripts/dashboard.py --out _site/dashboard/index.html`.

### A new dependency

Prefer the standard library and what is already in `Cargo.lock`. A new
crate needs a reason in the pull request, a licence that fits MIT, and
its entry in `REUSE.toml` or `LICENSES/` when it brings files into the
repository ([engineering.md](engineering.md#dependencies)). Pin the
version in the crate's `Cargo.toml` and commit `Cargo.lock`.

## A release

1. Set the version in `Cargo.toml` (`[workspace.package]`); every crate
   and the packages read it from there. Add the release to
   `data/io.github.brahm.CoreRules.metainfo.xml` and write the notes in
   `packaging/release-notes.md`. The Windows and Mac packages take the
   version from Cargo at build time.
2. Make sure `NOT_YET_ON_WINDOWS` and `NOT_YET_ON_MACOS` are empty.
3. Merge to `main` and push the tag `vX.Y.Z`. The workflow `release.yml`
   builds the `.deb`, `.rpm`, pacman package, Flatpak and AppImage, the
   MSIX and the `.dmg`, installs each on clean containers of the
   supported releases, starts the app there in every language
   (`packaging/smoke-test.sh`), and publishes them as a GitHub release.
4. The Flatpak repository on the website updates itself from the newest
   release on the next run of `pages.yml`.
5. Upload the MSIX to the Microsoft Store by hand: the Store signs and
   publishes it. The `.dmg` is downloaded from the release.
6. Record the release: the roadmap and the README's version paragraph
   by hand; `HISTORY.md` groups its lines by the tags, so
   `python3 scripts/records.py` after the tag puts the changes under
   the release.

Running `release.yml` by hand with a tag name does the same for a commit
that has no tag yet.

## The records a change keeps

The project keeps its plan and its history in files of `docs`, checked
by scripts, so that a person can read where it stands without asking
anyone. A change by hand keeps them as an agent would:

| Record | File | Script |
| --- | --- | --- |
| The item the change belongs to | `docs/inventory/*.tsv` | `python3 scripts/kit.py done ID` when it is finished |
| What was left undone | `docs/backlog/deferred.tsv` | `python3 scripts/kit.py defer "…" --reason … --to PHASE` |
| A decision of the maker | `docs/decisions.md` | `python3 scripts/kit.py decide "…"` |
| The phase | `docs/roadmap.md`, `docs/dashboard/phases.tsv` | by hand; `scripts/dashboard.py --check` keeps them in step |
| The history | `HISTORY.md`, `docs/project-log.md` | `scripts/records.py`, from the titles of the merged pull requests |
| The map of the code | `docs/code-map.md` | `python3 scripts/code-map.py` after adding, moving or re-describing a file |

`scripts/check-all.sh` runs every check before a pull request, and the
workflows `checks.yml` and `project.yml` run the same ones on GitHub.
The pull request's title becomes the line of `HISTORY.md`, so write it as
the record of the change. [docs/kit.md](kit.md) describes the whole
mechanism and the optional automatic review (`review.yml`), which needs a
Claude token; without the token, the review step says so and the other
checks still run (the step "Look for the key" of `review.yml`).

## When something breaks

- A file the app wrote no longer opens in the original: run the round
  trip of its format with `CORERULES_DIR`, then compare the bytes with
  `cmp -l`. Every write keeps the previous file as `<file>.bak` beside
  it, so the user's data is recoverable (B10 in the
  [decision log](decisions.md#behavior-that-differs-from-the-original)).
- A generator gives another result than the original: fix the seed with
  `--seed` in `cr npc`, `cr treasure` or `cr encounter`, and compare
  stage by stage. The stages draw from one `Rand` in the original's
  order, so a draw added or skipped shifts everything after it.
- A text shows in English in another language: the entry is missing or
  fuzzy in its `.po`; `cargo test -p cr-i18n` names it.
- A package fails on a clean system: the job of `release.yml` for that
  system prints the smoke test's output. Run `packaging/smoke-test.sh
  corerules` in a container of that release to see it.
- The GNOME app is left out of a local check: GTK 4 or libadwaita is
  missing on the machine; CI has them.
