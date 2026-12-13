#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Wagner Brahm
# SPDX-License-Identifier: MIT

# The checks of this project's language: format, lint, tests, and the
# documentation with warnings as errors, one step each. scripts/check-all.sh
# runs them first, and .github/workflows/project.yml runs them in CI. This
# file is the project's: an update of the kit never replaces it.

set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
type step >/dev/null 2>&1 || step() { printf '\n==> %s\n' "$1"; }
type skip >/dev/null 2>&1 || skip() { printf '\n(skipped: %s)\n' "$1"; }

# The dashboard is published by pages.yml, inside the website (D-048).
# A second workflow deploying GitHub Pages would replace the site and the
# Flatpak repository, and each kit update brings the kit's one back.
step 'No second Pages workflow'
if [ -e .github/workflows/dashboard.yml ]; then
    echo '.github/workflows/dashboard.yml is back from the kit: delete it (D-048).' >&2
    exit 1
fi

# The kit's .gitattributes replaces this project's lines on each update.
step 'Line ends of .gitattributes'
for line in '* text=auto eol=lf' 'addons/*.csv -text'; do
    if ! grep -qxF -- "$line" .gitattributes; then
        echo ".gitattributes lost the line '$line' in a kit update: put it back at the top." >&2
        exit 1
    fi
done

step 'Formatting'
cargo fmt --all --check

# Without GTK 4 and libadwaita the GNOME app is left out here; CI has them.
# The skip makes the run partial, so a change to code cannot pass the
# review gate on it.
packages=(--workspace)
if ! pkg-config --exists gtk4 libadwaita-1 2>/dev/null; then
    skip 'cr-gtk (GTK 4 or libadwaita is missing; CI checks it)'
    packages=(-p cr-formats -p cr-store -p cr-i18n -p cr-app -p cr-cli)
fi

step 'Lint'
cargo clippy "${packages[@]}" --all-targets -- -D warnings

step 'Tests'
cargo test "${packages[@]}"
