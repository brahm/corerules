# Core Rules history

A short record of what is being done in Core Rules, newest first, for
anyone visiting the repository. Each line is one change. The reasons and
the details are in the [project log](docs/project-log.md), the
[decisions](docs/decisions.md) and the pull requests. The current state is
on the [progress dashboard](docs/dashboard/README.md). The full notes of
each release are on its [GitHub release](https://github.com/brahm/corerules/releases).

Each line is the title of a pull request merged into main, with its
number. `scripts/records.py` writes the lines between the markers below
from the commits of main, and groups them by the tags of the releases. To
change a line, change the title of the pull request before it is merged.
The lines below the markers were written by hand before the kit 2.0.

<!-- records: begin, after 689e0ad -->
<!-- Built by scripts/records.py from the commits of main: edit the pull request, not these lines. -->

## Changes in v1.2.1 (2026-12-24)

* Release 1.2.1: the fixes of the audits, on Linux, Windows 11 and macOS (#153)
* Keep following a linked folder when saving (#152)
* Bound encounter templates and keep the sheet export safe to open (#151)
* Close the findings of the security audit of phase P7 (#150)
* Close the maintenance documentation phase, with its security audit (#149)
* Fix the bugs, slow paths and security findings of the audit of the whole code (#148)
* Maintenance guide, code map and a comment on every file and public item (#147)
* Update the agent kit to version 2.0.10 (#146)
* Update the agent kit to version 2.0.8 (#145)

<!-- records: end -->

## Changes in 1.2.1 (2026-12-24)

A maintenance release: the fixes of the audit of the whole code for bugs,
slow paths and security, the maintenance guide and the code map. Its pull
requests, #145 to #153, are the lines above, between the markers. Before
them:

* Added: The project follows Project Kit: rules for coding agents, the
  backlog, the inventory, the progress dashboard on the website, and an
  automatic review of each pull request.
* Changed: Development is paused after 1.2.0; the plan for the rest of step 4
  will be made again when it resumes. (#144)
* Fixed: Two loops that the clippy of Rust 1.100 refuses (`needless_range_loop`). (#144)

## Changes in 1.2.0 (2026-10-30)

* Added: Import Add-ons… imports a folder of add-ons, with its subfolders
  and ZIP archives, in one go. (#141)
* Changed: The Community Add-ons Collection ships as a `.zip`; the Linux
  add-ons installer is gone. (#140, #141)

## Changes in 1.1.0 (2026-10-29)

* Added: The macOS version, as a `.dmg` for Apple Silicon.

## Changes in 1.0.1 (2026-10-27)

* Added: The Windows 11 version, on the Microsoft Store.
* Added: The project's own signed Flatpak repository.

## Changes in 1.0.0 (2026-10-24)

* Added: The first stable release: everything the AD&D Core Rules 2.0
  Expansion does, on Linux, with the About window and the website.

## Changes in 0.1.0 to 1.0.0-rc2 (2026-10-10 to 2026-10-24)

* Added: Character creation and editing, the DM Toolkit generators, the
  user database editors, packages, the books and help, six interface
  languages, and Extract Data from CD; release by release in the
  [roadmap](docs/roadmap-history.md#releases).
