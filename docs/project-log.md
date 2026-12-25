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
(2026-10-30) began the step that moves it away from the original. 1.2.1
(2026-12-24) fixed what an audit of the whole code found, while
development stays paused.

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
<!-- Built by scripts/records.py from the commits of main: edit the pull request, not these lines. -->

### 2026-12-24

#### Release 1.2.1: the fixes of the audits, on Linux, Windows 11 and macOS (#153) (v1.2.1)

_Requested by **Brahm** · [project thread](https://claude.ai/code/project/chan_01URWbQAptjwtgLsyXiAiWtn?thread=cmsg_01URWbQAptjwtgLsyXiAiWtn4h8ZLnCWKZ8UaEijWA6w6Q)_

##### What this changes

Core Rules 1.2.1, a maintenance release with the fixes of the audits of 2026-12-23 and 2026-12-24 (#145 to #152), is ready to be tagged. The version is 1.2.1 in Cargo, the lock file and the PKGBUILD; the release notes, the metainfo and the rpm changelog say what the release holds; the README and the landing page link the 1.2.1 files and tell what changed; the roadmap, the project log and HISTORY.md record it. No line of code changes.

The README also lists the three differences from the original that the audits brought and that it did not have yet: a file that asks for too much is refused or cut short (D-058, D-059), the HTML export of the sheet escapes its cells and the portrait's path (D-059), and every file is saved through a new file.

After the merge, the tag `v1.2.1` on `main` runs `release.yml`, which builds the Linux packages, the MSIX and the `.dmg`, tests each on clean systems and publishes the GitHub release; `pages.yml` then republishes the site with the new Flatpak. The MSIX still goes to the Microsoft Store by hand.

##### Inventory rows and decisions

- PL-020 (Maintenance, P6), new in this change, with its line in the scope ledger. Follows D-053 (development stays paused: this is maintenance), D-028 and D-040 (the three systems together), D-048 (the site is deployed by `pages.yml` alone).

##### Decisions assumed

- D-061 (assumed): the fixes ship as 1.2.1, the third number, because nothing new was added and no file format changed. 1.3.0 would promise a feature the version does not have.

##### How it was tested

- `cargo test -p cr-app --lib about` passes: the newest release of the metainfo is the version of Cargo, and its notes are one HTML paragraph. `cargo test -p cr-i18n --test catalogs metainfo` passes.
- `cargo metadata --locked` accepts the lock file with the new versions.
- `scripts/check-prose.py`, `check-docs.py`, `check-backlog.py`, `dashboard.py --check`, `security.py check`, `brain.py check` and `check-evidence.py` pass. The README carries a whole-file prose exception (B-018, below).
- The local review is recorded (14 of 14 files, 2 low findings: one deferred, one dismissed).
- Not run here: the full `scripts/check-all.sh` (no code changed; clippy and the tests of the workspace were not rerun), `reuse lint`, and `site/build.py`, which fetches the art from Wikimedia and this host cannot reach it. The CI runs all three. The packages themselves are built by `release.yml` on the tag.

##### Risk of merging

The merge is a two-way door: a revert takes the version back. The tag and the release that follow are not: a published release and its Flatpak in the website's repository stay. Nothing in the app changes with this pull request, so a wrong line in the notes or the README is fixed by another pull request.

##### Left undone

- B-018 (P6): shorten the README's long sentences. 83 of its 222 sentences pass 25 words (37%, the limit is 30%), almost all of them the feature lists written before `docs/writing-style.md`; the failure predates this change, which only touches the version, the downloads and the differences. Until then a prose exception on the README's first line covers the file.
- The tag `v1.2.1`, the upload of the MSIX to the Microsoft Store and the record of the release in HISTORY.md (`scripts/records.py` after the tag) come after the merge.

##### Records updated

- [x] Inventory rows and `docs/dashboard/phases.tsv` (no phase changed)
- [x] `docs/backlog/deferred.tsv` (and `scripts/check-backlog.py` passes)
- [x] The title, one change in plain words: it becomes the line of `HISTORY.md`
- [x] This description: it becomes the entry of the project log (`scripts/records.py`)
- [x] `docs/decisions.md` (D-061, assumed)
- [ ] `docs/lessons.md`: nothing to correct

#### Keep following a linked folder when saving (#152)

_Requested by **Brahm** · [project
thread](https://claude.ai/code/project/chan_01URWbQAptjwtgLsyXiAiWtn?thread=cmsg_01URWbQAptjwtgLsyXiAiWtnLKh3AtvPHYRmSfeBb22cqV)_

##### What this changes

Nothing in how the app works. It records two decisions Wagner Brahm
confirmed on 2026-12-24, and adds a test for one of them.

- D-060: when `Chars`, `UserDbas` or `UserBMP` is a link to another
  folder, the app goes on saving there. A new test keeps it so.
- D-058, the limits on what a file may ask for, is no longer assumed.
- `scripts/records.py` counts only version tags as releases. The
`addons`
  tag moves with the add-ons, and it was about to open a release section
  of its own in `HISTORY.md`.

##### Inventory rows and decisions

No row changes. B-017 is closed and S-038 is accepted as intended
behaviour (D-060).

##### Decisions assumed

None. D-054, D-056 and D-057 are still marked as assumed.

##### How it was tested

- The tests of `edit.rs` pass on Linux, the new one among them. It runs
  on Linux and macOS, not on Windows.
- The record checks pass. `records.py` was run with the moved tag, and
the
  extra section is gone.

##### Risk of merging

A two-way door. The accepted risk of D-060: an installation received
from
someone else can carry a link that sends its saves to another folder of
the user.

##### Left undone

Nothing of B-017. A kit update can drop the change to `records.py`.

##### Records updated

- [x] `docs/backlog/deferred.tsv` and `docs/security/findings.tsv`
- [x] The title: it becomes the line of `HISTORY.md`
- [x] This description: it becomes the entry of the project log
- [x] `docs/decisions.md` (D-058, D-060)

---
_Generated by [Claude Code](https://claude.ai/code)_

---------

#### Bound encounter templates and keep the sheet export safe to open (#151)

_Requested by **Brahm** · [project
thread](https://claude.ai/code/project/chan_01URWbQAptjwtgLsyXiAiWtn?thread=cmsg_01URWbQAptjwtgLsyXiAiWtnVEjCdy2aPGkjftxZcCa5H9)_

##### What this changes

A character sheet exported as HTML no longer runs a script or calls a
server that a file from someone else names. An encounter template that
asks for too much work is cut short, and a message says so, instead of
hanging the app.

- Injection, sheet export (S-024, low): `<` and `>` in a table cell and
a quote in the portrait's path are escaped. A portrait that is not on a
drive becomes the "not available" picture in the export. The app still
shows it.
- Business logic, encounters (S-018, low): one limit counts the work of
a Generate, in dice. Rolling the hit points of a package has the same
limit. The printout has limits of its own.

##### Inventory rows and decisions

PL-019 (Maintenance, phase P6), closing B-003 and B-004. Wagner Brahm
asked on 2026-12-24 to settle both now. D-059 is a difference from
D-002, which asks for the original's bytes. The fixes are in the shared
crate, so the three apps have them (D-028).

##### Decisions assumed

- D-059 (assumed): the rules and the values. A Generate stops at
100,000,000 dice. A character to generate counts as 100,000 dice and an
NPC as 1,000. A hit point value past the first thousand of a package
counts as 100, and a monster's record as one for each byte. A printout
lists about 100 MB of containers and 1,000 hit point values of a
package.

##### How it was tested

- New tests cover each limit and each escape. They were seen to fail, or
not to end, with the fix taken out. The cut of a long list of hit points
is the exception: its test was not tried that way.
- Compared with main on the original's data: 23,796 encounters from its
887 templates, with their printouts, and 44 sheet exports. All are the
same, and no limit was reached.
- `scripts/check-all.sh` passes on Linux: 629 tests.
- Two agents that did not write the change reviewed it. The second ran
cases that still took minutes or all the memory. The same cases now end
in less than two seconds. No agent reviewed those last corrections.
- Not run here: the GTK, Windows and macOS builds, the licence check,
which the CI runs, and opening an export in a browser.

##### Risk of merging

A two-way door: a revert restores the old behaviour, and no file format
changes. If a limit is too low, a very large encounter stops early and
says so. A portrait kept on a network share, by its server's name, no
longer shows in the HTML export.

##### Left undone

Nothing of B-003 and B-004. The other rows of the backlog are as they
were.

##### Records updated

- [x] Inventory rows and `docs/dashboard/phases.tsv` (no phase changed)
- [x] `docs/backlog/deferred.tsv` (and `scripts/check-backlog.py`
passes)
- [x] The title, one change in plain words: it becomes the line of
`HISTORY.md`
- [x] This description: it becomes the entry of the project log
(`scripts/records.py`)
- [x] `docs/decisions.md`, if a decision was taken or assumed (D-059)
- [x] `docs/lessons.md`, if the maker had to correct something (nothing
new: L-001 covers it)

---
_Generated by [Claude Code](https://claude.ai/code)_

---------

#### Close the findings of the security audit of phase P7 (#150)

_Requested by **Brahm** · [project
thread](https://claude.ai/code/project/chan_01URWbQAptjwtgLsyXiAiWtn?thread=cmsg_01URWbQAptjwtgLsyXiAiWtnLKh3AtvPHYRmSfeBb22cqV)_

##### What this changes

The app no longer writes, reads or allocates more than it should when a
folder, a CD image, a package or an add-on comes from someone else. This
fixes the nine findings of the security audit of phase P7 that need no
decision, one medium and eight low. An export or a save of a package on
Linux no longer damages the old file when it fails half way.

It builds on #149, which registered the findings.

- Business logic, `crates/cr-store/src` (S-033 medium, S-037): files are
saved and backed up through a new file, and pictures are looked for only
inside the installation. On Linux and macOS a saved file keeps the
permissions of the one it replaces.
- Resource and file handling, `crates/cr-store/src`, `crates/cr-app/src`
and `crates/cr-win/src` (S-029 to S-032, S-034, S-035, S-039): limits on
nested records, help files, scrolls, CD images, imported pictures and
data files.
- Business logic, `crates/cr-app/src` (S-036): a limit on the treasure
types one treasure rolls.
- GTK: `write_package` uses the same safe write as the other apps
(B-014).

##### Inventory rows and decisions

PL-018 (Maintenance, phase P6), closing B-011 to B-014. Follows D-002:
the bytes written do not change, and below the limits a roll makes the
same random draws. D-028: the fixes are in the shared crates, except the
one of the GTK app, which the other two already had.

##### Decisions assumed

- D-058 (assumed): the values of the limits. One treasure rolls 100,000
types and makes 1,000,000 items, a scroll row writes 100 spells, an
import writes 10,000 pictures and 1 GiB, and an extraction copies 50,000
files and folders and 2 GiB.

##### How it was tested

- Each finding has a test in the shared crates that fails, or does not
end, with its fix taken out. The change of the GTK app has no test of
its own.
- `scripts/check-all.sh` passes on Linux: 617 tests, with clippy and the
build of the GTK app. `reuse` is not installed here; the CI runs it.
- Stack for each nested record, measured in a release build: from 107
KiB to 14 KiB at most.
- An agent that did not write the fixes tried to get around them, by
reading. It found gaps in the help reader, the CD images, the lists of
pictures and the treasure. They are closed here, each with a test
(lesson L-003).
- Not run: the Windows and macOS apps, which the CI builds, a save
through the file dialog of the Flatpak, and the new limit of the help
reader against the original's own help files, which are not on this
machine.

##### Risk of merging

A two-way door: a revert restores the old behaviour, and no file format
changes. If a limit is too low, a very large treasure, import or
extraction stops early and says so. If the help limit is too low, a help
file does not open.

##### Left undone

- B-017 (P6): whether saving follows a link in place of a whole folder
of the installation (S-038, low). It waits for the maker.
- B-003 and B-004 (P6) still wait for the maker.
- B-015 and B-016 (P6), the code the quick audit did not check and the
hardening, are as they were.

##### Records updated

- [x] Inventory rows and `docs/dashboard/phases.tsv` (no phase changed)
- [x] `docs/backlog/deferred.tsv` (and `scripts/check-backlog.py`
passes)
- [x] The title, one change in plain words: it becomes the line of
`HISTORY.md`
- [x] This description: it becomes the entry of the project log
(`scripts/records.py`)
- [x] `docs/decisions.md`, if a decision was taken or assumed
- [x] `docs/lessons.md`, if the maker had to correct something (L-003,
from the review)

https://claude.ai/code/session_01NiPLVRXfCEAn4S7xThB4DJ

---
_Generated by [Claude Code](https://claude.ai/code)_

---------

#### Close the maintenance documentation phase, with its security audit (#149)

_Requested by **Brahm** · [project
thread](https://claude.ai/code/project/chan_01URWbQAptjwtgLsyXiAiWtn?thread=cmsg_01URWbQAptjwtgLsyXiAiWtnLKh3AtvPHYRmSfeBb22cqV)_

##### What this changes

Phase P7, the maintenance documentation, is closed: its two items are
done, its backlog is empty and its security audit is recorded. Only
records and one rule of `docs/engineering.md` change. No code changes.

The audit read what #147 and #148 changed. It confirmed 11 findings, one
medium and ten low, none high or critical. Each one has a backlog row.

##### Inventory rows and decisions

- PL-015 and PL-016, both done in #147. Phase P7 was opened by D-057.
- The profile and scope of the audit are those of
`docs/security/README.md` for the close of a phase: `quick`, on what
changed since the last audit.

##### Decisions assumed

- The audit of the whole code of 2026-12-23
(`docs/audits/2026-12-23.md`) stands as the code audit of this phase. It
is one day old, and #147 and #148, which came after it, were each
reviewed. No second one was run.
- The 11 findings wait in P6 instead of being fixed here. The rules of
the project ask for a fix before the close only for high and critical
ones, and P7 is documentation only.

##### How it was tested

- `scripts/check-all.sh` passed with the records of the close. The
lesson L-002, its rule and an update of a brain note came after it. The
checks of the pages, prose, backlog, dashboard, security and brain
passed again on them.
- `check-backlog.py --phase P7` and `security.py check --phase P7` pass.
- Audit: 12 of 16 units checked. Both validators of the audit skill
pass. Three readers looked for problems, and three others, who had not
found them, judged each one. Tests in a sandbox without network measured
14 of the 15 candidates.
- Not run: the GTK, Windows and macOS code was read, not built. No real
hang or memory exhaustion was provoked, only growth at small sizes. The
reconnaissance was done by one agent, not four.

##### Risk of merging

A two-way door: a revert restores the records. Nothing a user runs
changes.

##### Left undone

All in P6, which is paused:

- B-011: the medium finding. Saving follows a symbolic link planted in a
folder from a third party.
- B-012: three bounds in the package and help readers.
- B-013: five bounds and path checks in add-ons, CD images, treasure and
pictures.
- B-014: the GTK app still writes packages in place. #148 fixed this for
the other two apps and `cr` only.
- B-015: the code this quick audit did not check.
- B-016: small hardening changes.
- B-003 and B-004 wait for a decision of the maker. Both are now
confirmed as low.

B-005 is closed: three fixes of #148 were measured against the old code.

The message of #148 says 23 security findings are fixed, each with a
test that failed first. The right figures are 23 confirmed and 22 fixed,
with S-028 open in B-007. The fixes of the GTK, Windows and Swift code
and of the workflows have no test of their own. The project log says so.

##### Records updated

- [x] Inventory rows and `docs/dashboard/phases.tsv`
- [x] `docs/backlog/deferred.tsv` (and `scripts/check-backlog.py`
passes)
- [x] The title, one change in plain words: it becomes the line of
`HISTORY.md`
- [x] This description: it becomes the entry of the project log
(`scripts/records.py`)
- [x] `docs/decisions.md`: no decision taken
- [x] `docs/lessons.md`: L-002, a fix is searched for in its siblings

---
_Generated by [Claude Code](https://claude.ai/code)_

---------

#### Fix the bugs, slow paths and security findings of the audit of the whole code (#148)

_Requested by **Brahm** · [project
thread](https://claude.ai/code/project/chan_01URWbQAptjwtgLsyXiAiWtn?thread=cmsg_01URWbQAptjwtgLsyXiAiWtnVEjCdy2aPGkjftxZcCa5H9)_

##### What this changes

The whole code was audited for bugs, slow paths and security (the two
audits B-001 and B-002 that waited for a pause of development, D-056).
23 confirmed security findings and about 20 bugs are fixed, each with a
test that failed first; 5 leads that need a fact and the larger items
went to the backlog (B-003 to B-010). The report of the audit is
`docs/audits/2026-12-23.md`; the register is
`docs/security/findings.tsv`.

The main fixes:

- cr-formats: a depth bound on nested objects (a deep package overflowed
the stack), a bound of five classes, bounds on the sizes and counts that
help, book and picture files declare (WinHelp phrases, Hall counts,
topic chains, bitmap pixels, RTF tab stops, WMF records, BMP rows); the
help file keeps its bytes once and pictures are ranges into it.
- cr-store: ISO 9660 entry names checked as path components and record
sizes bounded (Extract Data); `Installation::path`/`read` refuse
`.`/`..`/`:` components; deleting a character is confined to `Chars/`;
`.cnt` includes read once per tree; NPC level clamped to 1..100;
treasure sub-table recursion under the depth limit and bounded roll
counts; letter counts limited to 1000; `grant` one past its list; spell
level clamped to 10; the money pouch no longer duplicates a gem;
saturating arithmetic on file values; `write_file` writes through a
temporary name and leaves none on failure.
- cr-app: add-ons scan bounds zip entries and folder files at 64 MiB,
does not follow links to folders, skips pipes and devices, places
pictures only under `Bitmaps`/`UserBMP` and keeps going after one it
cannot place; help `Inet(...)` macros open only http/https; font names
escaped in the help page's style; packages written through a temporary
name.
- GTK, Windows and macOS: markup escaped in the combat kit rows;
memorized-spell bound; help tree index checked; two `GlobalLock` null
checks, the clipboard handle freed on failure and the error read before
`GlobalFree`; on the Mac, reloading the library no longer closes the
help, tables, treasure and encounter windows.
- CI, site and kit: `pages.yml` and `release.yml` no longer expose the
Flatpak signing key to pull-request runs; `addons.yml` publishes from a
separate job with the write token, the scan job runs read-only; `ci.yml`
has a permissions block; `review.yml` removes the pull request's
settings and `.mcp.json` before the review; `site/build.py` refuses to
delete a folder it did not build; `status.py` reports a check that could
not run; `review.py gate` catches a path-qualified `gh`.
- Lesson L-001: a count, size, depth or name a file declares is bounded
or refused (rule in `docs/engineering.md`).

##### Inventory rows and decisions

PL-017 (Maintenance, phase P6; evidence `object.rs`). Follows D-002
(byte-for-byte writes: every new bound was checked against what the
original writes, the largest values are in the comments), D-003/D-011
(no text of the original), D-028/D-040 (the three platforms together),
D-048 (one deployment of the site).

##### Decisions assumed

- D-056 (assumed): the two audits of the backlog (B-001, B-002) run now,
at the maker's request, while development is paused.

Two decisions for the maker, each with a backlog row:
- B-003: whether the sheet HTML export escapes table cells and the
portrait path (S-024). It changes the bytes written, so D-002 decides.
- B-004: a bound on the dice and counts of an encounter template
(S-018): which value.

A question of the review, not changed here: an exported package written
over an existing file at the path the user chose keeps no `.bak`, as
before. The destination is the one the save dialog asked about; say if
the `.bak` rule should cover it.

##### How it was tested

- Every fix has a test that failed first (cr-formats, cr-store, cr-app,
cr-i18n, site, kit scripts). `cargo test` of cr-formats, cr-store,
cr-app and cr-i18n with `CORERULES_DIR` pointing at the data package
passes, except two pre-existing tests that need `Help/*.hlp` and
`Bitmaps/`, which the data package here does not have.
- `scripts/check-all.sh` passes (reuse not installed here; the CI runs
it).
- Local review recorded (`docs/dashboard/reviews.tsv`): 61/61 files, 15
findings, 13 fixed, 1 deferred (S-028, B-007), 1 dismissed; security
review with a fresh verifier for the candidates (S-027 fixed, S-028 to
B-007).
- Not run here: cr-gtk, cr-win and the Swift code cannot be built on
this host. The CI builds them. The `windows` crate API used
(`Error::from_thread`, `Error::from_hresult`) was checked from memory,
not from the vendored source.
- The real `Treasure.dat` was read to set the bounds (largest sub-table
roll 30, largest quantity 100, 3,553 rows).

##### Risk of merging

A two-way door: a revert undoes it. If a new bound is too tight for a
real file, that file is refused with a message instead of read; the
bounds are far above what the original writes (values in the code
comments and the audit page). The workflow changes move the Flatpak
signing to tag and main runs only; pull-request Flatpak bundles are
unsigned test bundles.

##### Left undone

- B-003 (P6): sheet HTML escaping, the maker's decision.
- B-004 (P6): encounter template bound, the maker's decision.
- B-005 (P6): three security leads that need an observation (S-011,
S-021, S-026).
- B-006 (P6): pinning of the AppImage tools, PKGBUILD checksum and
release containers.
- B-007 (P6): hardening (Content-Security-Policy on help and book pages,
the total bytes an add-ons scan keeps (S-028), include guard keyed on
file identity, signing key in a protected environment, Commons sha1).
- B-008 (P6): four rules to check against the original before a change.
- B-009 (P6): platform bugs that need a GTK, Windows or Xcode build.
- B-010 (P6): slow paths (repeated parsing on import, save and reload).

##### Records updated

- [x] Inventory rows and `docs/dashboard/phases.tsv`
- [x] `docs/backlog/deferred.tsv` (and `scripts/check-backlog.py`
passes)
- [x] The title, one change in plain words: it becomes the line of
`HISTORY.md`
- [x] This description: it becomes the entry of the project log
(`scripts/records.py`)
- [x] `docs/decisions.md`, if a decision was taken or assumed
- [x] `docs/lessons.md`, if the maker had to correct something

https://claude.ai/code/session_01NiPLVSvWuBQRh1yFPSSBff

---
_Generated by [Claude Code](https://claude.ai/code)_

---------

#### Maintenance guide, code map and a comment on every file and public item (#147)

_Requested by **Brahm** · [project thread](https://claude.ai/code/project/chan_01URWbQAptjwtgLsyXiAiWtn?thread=cmsg_01URWbQAptjwtgLsyXiAiWtnLKh3AtvPHYRmSfeBb22cqV)_

##### What this changes

A person can now maintain the project by hand from the repository alone. `docs/maintenance.md` says how to set up a machine, build, run, test and release on Linux, Windows 11 and macOS, and how each usual change is made. `docs/code-map.md` lists every source file with what it is for; `scripts/code-map.py` writes it from the files' own headers. Every source file opens with a header and every public item of the Rust crates has a doc comment: about 1,100 were added, across the eight crates, the Swift app and the Python scripts. `crates/cr-app/tests/docs.rs` fails, naming the file and line, when a file or an item goes without, when the guide loses a section, or when the map is stale.

No line of code changed outside the new script and the new test. A scan of the diff confirmed that the other files changed only in comment lines.

##### Inventory rows and decisions

- PL-015, `docs/specs/PL-015-maintenance-documentation.md`: the guide, the map and its check.
- PL-016, `docs/specs/PL-016-code-comments.md`: the headers, the doc comments and the test.
- Both in phase P7, opened by D-057. Follows D-003 and D-011 (no text of the original program is quoted: the comments cite routines by address) and D-028 (the three apps commented alike).

##### Decisions assumed

- D-057 (assumed): maintenance work goes on while development stays paused (D-053). The documentation and the comments Wagner Brahm asked for on 2026-12-23 are phase P7, with the rows PL-015 and PL-016. The review of bugs, performance and security runs in its own thread of work, as the audits B-001 and B-002 of P6.
- The scripts the kit owns (`docs/kit-files.tsv`) keep the comments the kit gives them: a kit update replaces them. Recorded in the assumptions of PL-016.
- Items under `#[cfg(test)]` and inside `macro_rules!` bodies need no doc comments (PL-016 assumptions).

##### How it was tested

- `cargo test --workspace` passes, with the six tests of `crates/cr-app/tests/docs.rs` (PL-015 AC-1 to AC-5, PL-016 AC-1 to AC-3).
- `scripts/check-all.sh` passes: formatting, clippy with `-D warnings` on the workspace, the tests, the backlog, dashboard, security and brain registers, the pages, the prose and the evidence of the items done. `reuse` is not installed here; the CI runs it.
- PL-016 AC-4, the reading: two independent reads checked every added comment against the code it describes and flagged 21 that said more or other than the code does (the mastery cost, the HTML escape, the About window's place, and so on). All are corrected in this branch. The review is recorded in `docs/dashboard/reviews.tsv` (27 findings, all fixed, 197 files reviewed).
- Security review: the change touches no trust boundary (comments, a script that reads the repository's own files and writes one page, and a test that runs it). Nothing to register.
- Not run: the GTK, WinUI and SwiftUI apps were not built or opened, since no code changed in them; the Windows and macOS CI jobs will build them.

##### Risk of merging

A two-way door: a revert removes documentation and comments only. If the test is wrong, it fails `cargo test` for a contributor until the comment or the map is fixed, and the message says which file and line. The review thread's pull request (bugs, performance, security) changes function bodies in some of the same files; its doc comment lines are above the signatures, so a merge joins both sides, with a trivial conflict at most.

##### Left undone

- Phase P7 stays in progress: closing it (`close-phase`, with its audits) waits for the review thread's pull request, whose audits B-001 and B-002 cover what this change touched.
- The scripts the kit owns are commented only by the kit (see the assumptions).

##### Records updated

- [x] Inventory rows and `docs/dashboard/phases.tsv`
- [x] `docs/backlog/deferred.tsv` (and `scripts/check-backlog.py` passes)
- [x] The title, one change in plain words: it becomes the line of `HISTORY.md`
- [x] This description: it becomes the entry of the project log (`scripts/records.py`)
- [x] `docs/decisions.md`, if a decision was taken or assumed
- [ ] `docs/lessons.md`, if the maker had to correct something (nothing to correct)

---
_Generated by [Claude Code](https://claude.ai/code)_

### 2026-12-13

#### Update the agent kit to version 2.0.10 (#146)

##### What this changes

The project moves from Project Kit 2.0.8 to 2.0.10. `scripts/update-kit.py` changed six files of the kit and kept everything the project fitted. It left `dashboard.yml` out again (D-048), and `.gitattributes` kept its line-end rules.

- `scripts/setup-github.sh` now puts the required checks in a ruleset of their own, `agent-kit: main checks`, which nobody bypasses. Before, the bypass that lets the maker merge a change waiting for the Code Owner also covered the checks, so a pull request with red checks could be merged.
- `scripts/check-evidence.py` counts as a test only a `#[cfg(test)] mod name { ... }` written in the file, and files named `tests.rs`. Before, the code after `#[cfg(test)]` counted as a test to the end of the file. The project's evidence still passes under the stricter rule.
- `close-phase`, `update-from-template`, `docs/guided.md` and `docs/kit.md` say that a newer kit is the maker's choice, not a step to take.

##### Inventory rows and decisions

No inventory row: the kit is tooling, not a feature of the app. It follows D-048 and D-055.

##### Decisions assumed

None.

##### How it was tested

`scripts/check-all.sh` passed on the whole workspace, cr-gtk included. `scripts/review.py classify --require` says no local review is needed (no code lines, nothing sensitive).

##### Risk of merging

A revert undoes it. The ruleset change only takes effect when the maker runs `scripts/setup-github.sh` again in their own terminal.

##### Left undone

The maker runs `scripts/setup-github.sh` again, so the required checks move to the new ruleset. An agent here cannot write rulesets.

##### Records updated

- [x] The title, one change in plain words
- [x] This description

---
_Generated by [Claude Code](https://claude.ai/code)_

#### Update the agent kit to version 2.0.8 (#145)

_Requested by **Brahm** · [project thread](https://claude.ai/code/project/chan_01URWbQAptjwtgLsyXiAiWtn?thread=cmsg_01URWbQAptjwtgLsyXiAiWtnK1UQaNHD5Wbyc4Qr56B5ar)_

##### What this changes

The project moves from Project Kit 1.23.3 to 2.0.8. The kit's script `tools/migrate-1x.py` took it to 2.0.1, and `scripts/update-kit.py` then took it to 2.0.8. I put back what is the project's.

- The project's rules now sit in the project block of `AGENTS.md`. That block survives kit updates.
- `.gitattributes` gets its line-end rules back at the top: LF everywhere, CRLF kept in the add-on lists.
- The Linux checks (fmt, clippy, tests) move to `scripts/project-checks.sh`. The job `test` of `project.yml` runs them, and `ci.yml` keeps the Windows and macOS jobs. The required check `test` keeps its name.
- The kit's `dashboard.yml` is deleted again (D-048). `pages.yml` now checks out the full history, which the dashboard reads.
- `scripts/project-checks.sh` fails if a future kit update brings back `dashboard.yml` or drops the line-end rules.
- HISTORY.md and the project log now take their entries from the squash commits of merged pull requests (`scripts/records.py`). The entries written by hand stay below the markers.
- `docs/review.toml` turns on `ci_review`, since the repository now has the review token.
- Every action of the project's workflows is pinned by its commit SHA, as the kit 2.0.7 asks. Each pin is the version its tag pointed to today. `dtolnay/rust-toolchain` now names `toolchain: stable` in its inputs.
- `project.yml` gets `timeout-minutes: 30`, as the kit 2.0.5 asks.
- The dated story of the plan moves to `docs/roadmap-history.md`, kept as it was written. `docs/roadmap.md` now holds the current plan only. Links to the old sections point to the new page.
- Without GTK 4 and libadwaita, `scripts/project-checks.sh` leaves cr-gtk out and calls `skip`, so the local run is recorded as partial, not as a pass.
- The docs index lists the formats page again, which the kit's index had dropped.

##### Inventory rows and decisions

No inventory row changes. P6 is now marked `paused`, a status the kit 2.0.8 added. Its estimate is 0, so the forecast leaves it out, as D-053 says.

##### Decisions assumed

- D-054 (assumed): the project uses the `frontier` profile, the one `docs/profiles.tsv` gives Claude Opus. Switch to `guided` in `docs/kit.toml` for a weaker model.
- D-055, confirmed by Wagner Brahm: the Linux checks run from `project.yml` in the job `test`, not from `ci.yml`. It replaces D-050 and keeps its rule on the names of the workflows.

##### How it was tested

`scripts/check-all.sh` passes on the whole workspace, `cr-gtk` included. The local review is recorded in `docs/dashboard/reviews.tsv`. It reviewed the 22 files the project owns and skipped the 60 files the kit wrote as they are.

##### Risk of merging

A revert undoes it. Three things can break. A pinned action could behave differently from the version its tag gave before; each pin is that same version. If GitHub reports `project.yml`'s job under a name other than `test`, main will wait for a check that never comes. If so, change the rule. The other is the new prose and evidence checks, which may flag later changes to pages written under 1.x.

##### Left undone

Nothing new. B-001 and B-002 stay in P6.
- Tell me if your home folder has the old skills `defer-work`, `record-decision`, `capture-lesson`, `humanizer`, `interview-owner` and `report-to-owner`. The kit 2.0 removed or renamed them.

https://claude.ai/code/session_01NiPLVTcoaHMQqGMX78b61y

---
_Generated by [Claude Code](https://claude.ai/code)_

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

### D-057: maintenance while paused (2026-12-23)

Decision. The maintenance documentation and the code comments Wagner
Brahm asked for are phase P7, in progress, with the rows PL-015 and
PL-016. Development stays paused: P6 and its features do not move.

Why. On 2026-12-23 Wagner Brahm asked for the whole code to be reviewed
for bugs, performance and security, for documentation that lets a person
maintain the project by hand, and for the whole code to be commented.
D-053 pauses development, not maintenance, and rule 5 of AGENTS.md wants
every piece of work in a phase. Assumed by the agent, to be confirmed.

Consequences. The dashboard showed P7 in progress with an estimate of
three days. It took two and closed on 2026-12-24.

What the close found. The security audit of what #147 and #148 changed
confirmed 11 findings, one medium and ten low, now B-003, B-004 and B-011
to B-013 in P6. It measured three fixes of #148 against the old code and
closed B-005. The message of #148 says 23 security findings are fixed,
each with a test that failed first. The right figures are 23 confirmed
and 22 fixed, with S-028 open in B-007. The fixes of the GTK, Windows and
Swift code and of the workflows have no test of their own. The GTK app
also still wrote packages in place (B-014). PL-018 fixed B-011 to B-014
the same day.

### D-058: limits on what a file may ask for (2026-12-24)

Decision. A treasure, an add-on import and an extraction stop at limits
the original does not have. The values are in D-058.

Why. Wagner Brahm chose on 2026-12-24 to fix the findings of the audit
of phase P7 now. Four of them are a number in a file that drives a loop,
so each needs a limit. Each value is well above what is known: 1,081
monsters in the largest encounter, 668 pictures in the largest
collection of add-ons, 7 spells in the largest scroll row. Assumed by
the agent, to be confirmed.

Consequences. A file within the limits gives what it gave before, with
the same random draws. Past a limit, a treasure ends with a line that
says so, an import with a warning and an extraction with an error.

Wagner Brahm confirmed D-058 on 2026-12-24.

### D-059: two differences from the original for safety (2026-12-24)

Decision. The HTML export of a sheet escapes `<` and `>` in table cells
and the quote in the portrait's path, and leaves out a portrait that is
not on a drive. A template, a package and a printout stop at limits. The
values are in D-059.

Why. The original writes a name as it is and rolls any number of dice.
With a file from someone else, the first can run a script or call a
server when the exported page is opened (S-024), and the second can hang
the app (S-018). Both change what the original does, so they waited for
Wagner Brahm, who asked on 2026-12-24 to settle them now. The rules and
the values were chosen by the agent, to be confirmed. The largest
template of the original draws 58,097 random numbers, makes 2,982 NPCs
and lists 6,852 containers.

What followed. The first limits counted only dice and NPCs, and one was
lower than the original's largest template needs. A second review ran
cases that stayed under them and still took minutes or all the memory: a
long list of characters, a huge monster record, a full container carried
by many monsters. So one limit now counts all the work, in dice, with a
cost for each kind measured or taken from its size. The same cases end
in less than two seconds.

Consequences. The 44 sheet exports compared with the version before are
the same, byte for byte. So are 23,796 encounters rolled from the
original's 887 templates, with their printouts. A portrait on a network
drive given by its server's name shows in the app, but not in the export.

### D-060: a linked folder is followed when saving (2026-12-24)

Decision. When `Chars`, `UserDbas` or `UserBMP` is itself a symbolic
link to another folder, the app saves there. A link in place of a file is
still replaced and never followed.

Why. A user may link one of these folders to a synced one on purpose, and
refusing the link would break that installation. Recommended and
confirmed by Wagner Brahm.

Consequences. S-038 is accepted and B-017 is closed. The risk that stays:
an installation received from someone else can carry such a link and send
its saves to another folder of the user. A test in `edit.rs` keeps the
behaviour.

### D-061: the fixes of the audits ship as 1.2.1 (2026-12-24)

Decision. The fixes of the audits of 2026-12-23 and 2026-12-24 (#145 to
#152) ship as 1.2.1, a maintenance release on Linux, Windows 11 and
macOS. The third number changes, because nothing new was added and no
file format changed. Assumed by the agent when Wagner Brahm asked for
new packages for the three systems on 2026-12-24.

Why. Development stays paused (D-053), and a release of what was fixed
is maintenance, not development. A second number would promise a new
feature the version does not have.

Consequences. PL-020 in P6: the version, the release notes, the metainfo,
the packages, the README, the site and the records of this page.

## What changed direction, and what it cost

Flathub was dropped for the project's own Flatpak repository (D-022 and
D-023 replaced by D-027, then D-029), and the Linux add-ons installer for
a `.zip` and Import Add-ons (D-026 replaced by D-045).

## Where the project stands, and what comes next

On 2026-12-24: 1.2.1, a maintenance release with the fixes of the audits,
is prepared (D-061, PL-020). P7, the maintenance documentation, is done
(D-057), in 2 days of the 3 estimated, and the findings of its security
audit are fixed (PL-018, PL-019). On 2026-12-23: P7 started.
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
