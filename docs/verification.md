# Verification

This page names what we check the work of Core Rules against, where the
checks run, and how we record the result. "It looks right" is not a check.

## The references

| Reference | Used for | Where it runs |
| --- | --- | --- |
| AD&D Core Rules 2.0 Expansion (`TSRP3.EXE`), from the user's own disc | Behaviour, screens, every file written | Under Wine on Linux, with the owner's copy; never in the repository |
| AD&D Core Rules 2.0 (1998), from the user's own disc | What a 2.0 installation holds and how the Expansion imports it | Under Wine, as above |
| The files those programs wrote: characters, packages, user databases, exports | Byte-for-byte comparison of what the app writes | `tests/fixtures` (made by the project) and, with `CORERULES_DIR`, the owner's installation |
| The specification of every file | Readers and writers | [formats](formats/README.md) |
| The three systems | Each feature works on GNOME, Windows 11 and macOS | CI (`ci.yml`) on Ubuntu, Windows 2025 and macOS 15; the release workflow on clean containers |

When two references disagree, the Expansion wins (D-007).

## Reference cases

A reference case is an input made with, or taken from, the original, plus
the output the original gives. The project made the fixtures of
`tests/fixtures`. Tests that need the original's databases run when
`CORERULES_DIR` points at an installation:

```sh
CORERULES_DIR="$HOME/.wine/drive_c/Program Files/AD&D Core Rules 2.0" cargo test
```

A generator must give, for the same seed, the same NPCs, treasure and
encounters as the original, byte for byte.

## Parity documents

When we check an item by eye against the original (screens side by
side), the comparison is a document of its own. It says what was compared, on
which version and machine, on which day, what matched, what did not, and
the inventory row. The parity audits of 0.9.0 and the test round of
1.0.0-rc1 (57 items) are the first of them, told in the
[history of the plan](roadmap-history.md#the-revised-plan-2026-10-17-to-2026-10-25).

## Recording the result

The inventory row says how the item was checked (`note`) and its status.
An item is done only when it was checked against its reference and nothing
asks for a second look (`review` is `-`).
