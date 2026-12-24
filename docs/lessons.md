# Lessons

What went wrong in Core Rules, and the guard that now prevents it.
The rules of [AGENTS.md](../AGENTS.md) were born this way: a complication
or a failure that the owner caught became a rule. This page keeps that
going without the owner having to write the rule.

A row is added when the owner corrects an agent or has to repeat an
instruction, when a check or a review catches what a rule should have
prevented, when the same mistake happens twice, or when work is redone
because something was not specified.

## The register

| Id | Date | What went wrong | Cause | Guard | Status |
| --- | --- | --- | --- | --- | --- |
| L-001 | 2026-12-23 | Parsers of the original's files checked every read against the buffer but trusted the counts, sizes and depths the file declared, so a hostile file could exhaust memory or the stack, and two write paths trusted names from a file | No rule asked for a bound on what a file declares, only on what it holds; the parity tests use the original's own files, which are well formed | The hostile-input tests added by the audit of 2026-12-23 in cr-formats, cr-store and cr-app, and docs/engineering.md: a count, size, depth or name read from a file is bounded or refused before it drives an allocation, a loop, a recursion or a path | guarded |
| L-002 | 2026-12-24 | Fixes of the audit of 2026-12-23 closed a hole in one place and left it open in a sibling: the book reader and not the help reader, two apps and not the GTK one, the text parsers and not the roller; one bound was tested with a small record only | Each finding was fixed where it was reported, with a test of that place; nothing asked for a search of the same pattern elsewhere or for the largest case | docs/engineering.md: a bound goes where every caller passes, the siblings are searched before the fix is done, and the largest case the bound allows is tested | guarded |
| L-003 | 2026-12-24 | The first fixes of the findings of phase P7 left gaps in the same classes: a bound counted the bytes read and not the memory they cost, the lists of folders were read outside the budget, and the list of pictures to choose from was missed | Whoever writes a fix checks the case that was reported; the gaps showed only to a reader who tried to get around each fix | docs/engineering.md: a bound counts what is kept or written, and someone who did not write a security fix tries to get around it before its pull request | guarded |

| Column | Meaning |
| --- | --- |
| `Id` | `L-` and a number of at least three digits, never reused |
| `What went wrong` | The event, in one sentence, without blame |
| `Cause` | Why it could happen: no rule, an unclear rule, a rule nobody applied, something not specified |
| `Guard` | What now prevents it, and where: the check, the skill, the rule or the page |
| `Status` | `open` (no guard yet), `guarded` (the guard is in this project), `proposed` (worth taking to the template), or `in template` with the pull request that took it there |

## Choosing the guard

Take the first of these that would have caught the problem:

1. **A check** in `scripts/` that `scripts/check-all.sh` and the CI run.
   It costs nothing when it passes, and it cannot be forgotten.
2. **A line in the skill** that runs at that moment.
3. **A sharper wording** of a rule that already exists in AGENTS.md.
4. **A new rule** in AGENTS.md, only when none of the others can do it.

A default of design or of code goes in [engineering.md](engineering.md).
AGENTS.md is read at the start of every session, so it stays short: when
a rule needs detail, the detail goes to a page of `docs` or to a skill.

## Taking a lesson to the template

A lesson that would help any project, not only this one, gets the status
`proposed`, and the owner is told. The `update-from-template` skill says
how it travels to the template this project was made from
([kit.md](kit.md)).
