# Instructions for coding agents

You are working on Core Rules, a Linux, Windows 11 and macOS version of AD&D Core Rules 2.0 and its Expansion, written in Rust. Wagner Brahm is the
maker: they decide, supervise and approve; you plan, write the code, the
tests and the documentation. These rules name what must hold, each with
what proves it; how to get there is yours.

## Who decides

1. The maker decides the goal and the scope; anything that conflicts
   with a decision of [docs/decisions.md](docs/decisions.md) or an earlier
   instruction; a change that crosses a boundary of
   [docs/architecture.md](docs/architecture.md); what cannot be undone or
   costs money (a release, a deletion of data, a paid service, a licence).
   Stop that part, ask once with the options and the one you recommend,
   and keep working on the rest. Never pick a side in code, and never work
   around a decision.
2. You decide on the record what the maker left unspecified and the
   work needs: choose what serves the goals best, record it with
   `scripts/kit.py decide "..." --assumed`, and list it in your report.
3. You decide everything else, the how. The code, its comments and
   the pull request are the record.

## What must hold

4. Start from what is known. `python3 scripts/status.py` gives the
   state of the project (a hook runs it when a session starts) and
   `python3 scripts/brain.py find WORDS` what the project already knows,
   before a task and before you ask the maker. With `profile = "guided"`
   in `docs/kit.toml`, follow [docs/guided.md](docs/guided.md) at every task.
5. All work is in the plan. Every piece of work has a row of the
   [inventory](docs/inventory/README.md) and a phase of the
   [roadmap](docs/roadmap.md); add the row in the same change. No work of a
   later phase unless the task says so. Out-of-scope items of
   [docs/goals.md](docs/goals.md) keep their row and their reason.
6. Specified before built: a reference, a test, or acceptance criteria
   in [docs/specs](docs/specs/README.md). Never build on an unwritten guess.
7. Shown to work. Run the tests of what you changed while you work. A
   bug is fixed with a test that fails first. Never skip, disable or loosen
   a test. An item is done when a test or a check against its reference
   ([docs/verification.md](docs/verification.md)) cites its id:
   `python3 scripts/check-evidence.py`.
8. The least code that solves the whole problem. Reuse what exists (this
   codebase, the standard library, an installed dependency) before you
   write; no option, abstraction or "for later" code nobody asked for. A
   deliberate shortcut is marked `shortcut: <limit>, <when to upgrade>`.
   Never cut validation at trust boundaries, error handling that
   prevents data loss, security, accessibility, or what the maker asked for.
9. The project's standards. The platform's standard components and
   formats come first. Design and write by
   [docs/engineering.md](docs/engineering.md), comments by
   [CONTRIBUTING.md](CONTRIBUTING.md#comments). No code, asset or skill
   whose licence does not allow it; every file has an SPDX header or is
   covered by `REUSE.toml`.
10. Nothing is dropped silently. What you do not finish, or move to a
    later phase, gets `scripts/kit.py defer`, and your report names the
    item and its phase. A phase closes with its backlog at zero:
    `python3 scripts/check-backlog.py --phase NAME`.
11. A set of tasks ends with its records. A set is a pull request, a
    phase or a thread of work. Before its pull request,
    `python3 scripts/review.py classify` says whether `open-code-review`
    and `security-review` must run. Then mark the items done
    (`scripts/kit.py done`) and the phase in `docs/dashboard/phases.tsv`.
    The title and the description of the pull request are the record of
    the change (what changed, the decisions, what was left undone):
    merged with squash, they become [HISTORY.md](HISTORY.md) and the
    timeline of [docs/project-log.md](docs/project-log.md)
    (`scripts/records.py`). The dashboard reads its history from git.
12. A lesson becomes a guard. When the maker corrects you, or a mistake
    repeats, add the guard in the same change (a check before a rule) and
    record it with `scripts/kit.py lesson`.

## Writing and reporting

13. Report to the maker in pt-BR: the result first, then
    what it depends on, the decisions you assumed, what was left undone and
    where it went, and last what you skipped and any risk. Never claim a
    check you did not run.
14. Write by [docs/writing-style.md](docs/writing-style.md): plain
    words, short sentences, no hype. Before prose is committed or sent,
    `python3 scripts/check-prose.py` passes on it (`fix-prose` shows how).

## Where things are

The pages are listed in [docs/README.md](docs/README.md); the scripts and
the commands that write the records in `python3 scripts/kit.py --help`.
The skills of `.claude/skills/` apply at the moment their description
names, without being asked; `build-prototype` asks first.

## Language

Everything in the repository is in en: code, comments,
documentation, commit messages. Reports to the maker and the dashboard
are in pt-BR.

## This project

<!-- project begin: the rules of this project only, kept by kit updates -->
The app reads and writes the files of the original program, AD&D Core
Rules 2.0 Expansion. These rules hold for every change:

- Never commit a file of the original program or its discs, nor text
  taken from them (D-003, D-011). The app reads them from the user's copy
  at run time, and tests that need them read `CORERULES_DIR`.
- Write a file of the original byte for byte as the original does
  (D-002). A difference needs a decision.
- Ship a feature on GNOME, Windows 11 and macOS together (D-028, D-040).
- Keep the dashboard in the website: `pages.yml` builds it (D-048). Each
  kit update brings `.github/workflows/dashboard.yml` back; delete it.
  It also drops the line-end rules at the top of `.gitattributes`; put
  them back. `scripts/project-checks.sh` fails until both are fixed.
<!-- project end -->
