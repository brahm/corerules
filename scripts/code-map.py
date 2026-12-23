#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Wagner Brahm
# SPDX-License-Identifier: MIT
"""Writes docs/code-map.md, the map of every source file, from the files' own headers.

Usage: scripts/code-map.py            write the map
       scripts/code-map.py --check    fail when the map does not match the sources

Every source file opens with a header that says what it is for
(CONTRIBUTING.md, Comments). The map lists each file with the first
sentence of that header, grouped by crate or folder, so that a person
finds the file that does a thing from one page. It is written from the
headers, never by hand: when a file is added, removed or given another
header, run the script again. The test crates/cr-app/tests/docs.rs runs
--check (PL-015 AC-4), so a pull request cannot leave the map behind.
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MAP = ROOT / 'docs' / 'code-map.md'
# The folders that hold code, in the order of the page.
FOLDERS = ['crates', 'macos', 'scripts', 'packaging', 'addons/tools', 'site']
SKIP = {'target', 'graphify-out', '__pycache__', 'node_modules', 'Package'}
EXTENSIONS = {'.rs', '.swift', '.py', '.sh', '.ps1', '.js'}
# Files without an extension, or with one that is not code, that are code.
NAMED = {'PKGBUILD', 'corerules.spec'}
# The lines that open a file before its header: the shebang, the licence
# and the PKGBUILD's maintainer line.
PREAMBLE = re.compile(r'^(#!|# SPDX-|// SPDX-|# Maintainer:)')


def sources():
    """Every source file under FOLDERS, sorted by path as the page writes it."""
    out = []
    for folder in FOLDERS:
        # Sorted as strings with '/', case-sensitive: a Windows path sorts
        # without regard to case and would put build.sh before PKGBUILD.
        for path in sorted((ROOT / folder).rglob('*'), key=lambda p: p.relative_to(ROOT).as_posix()):
            if any(part in SKIP for part in path.relative_to(ROOT).parts):
                continue
            if path.is_file() and (path.suffix in EXTENSIONS or path.name in NAMED):
                out.append(path)
    return out


def header(path):
    """The first paragraph of the file's header comment, as one line; '' without one."""
    text = path.read_text(encoding='utf-8', errors='replace')
    if path.suffix == '.py':
        m = re.search(r'^(?:r?"""|r?\'\'\')(.*?)(?:\n\s*\n|"""|\'\'\')', text, re.S | re.M)
        paragraph = m.group(1).strip() if m else ''
        return ' '.join(paragraph.split())
    lines = [l for l in text.split('\n') if not PREAMBLE.match(l)]
    marker = '//!' if path.suffix == '.rs' else '//' if path.suffix in ('.swift', '.js') else '#'
    paragraph = []
    for line in lines:
        stripped = line.strip()
        if not stripped and not paragraph:
            continue
        if not stripped.startswith(marker) or stripped == marker:
            break
        paragraph.append(stripped[len(marker):].strip())
    return ' '.join(paragraph)


def first_sentence(paragraph):
    """The first sentence of a header: up to the first period before a space and a capital or a code span."""
    parts = re.split(r'(?<=\.)\s+(?=[A-Z`\[(])', paragraph, maxsplit=1)
    return parts[0]


def group(path):
    """The heading a file is listed under: its crate, or its folder."""
    parts = path.relative_to(ROOT).parts
    if parts[0] == 'crates':
        return f'`crates/{parts[1]}`'
    if parts[0] == 'addons':
        return '`addons/tools`'
    return f'`{parts[0]}`'


def render(files):
    """The whole page."""
    out = [
        '<!--', 'SPDX-FileCopyrightText: 2026 Wagner Brahm', 'SPDX-License-Identifier: MIT', '-->', '',
        '# Map of the code', '',
        'Every source file of the repository and what it is for, taken from the',
        'first sentence of its header. Written by `scripts/code-map.py`; do not',
        'edit it by hand, run the script. The [architecture](architecture.md)',
        'says how the crates fit together, and the [maintenance guide](maintenance.md)',
        'where to start for each kind of change.', '',
    ]
    current = None
    for path in files:
        g = group(path)
        if g != current:
            out += ['', f'## {g}', '', '| File | What it is for |', '| --- | --- |']
            current = g
        what = first_sentence(header(path)) or '(no header)'
        # A Rust doc link, [`name`], is plain code on this page.
        what = re.sub(r'\[(`[^`]*`)\]', r'\1', what).replace('|', '\\|')
        out.append(f'| `{path.relative_to(ROOT).as_posix()}` | {what} |')
    return '\n'.join(out) + '\n'


def main(argv):
    page = render(sources())
    if '--check' in argv:
        current = MAP.read_text(encoding='utf-8') if MAP.exists() else ''
        if current != page:
            print(f'{MAP.relative_to(ROOT)} does not match the sources: run scripts/code-map.py', file=sys.stderr)
            return 1
        print(f'{MAP.relative_to(ROOT)} matches the sources')
        return 0
    MAP.write_text(page, encoding='utf-8')
    print(f'wrote {MAP.relative_to(ROOT)}')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
