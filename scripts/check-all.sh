#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2026 Wagner Brahm
# SPDX-License-Identifier: MIT

# Runs every check of the CI on the working tree, in the same order, and
# stops at the first that fails. Run it once before opening or updating a
# pull request. Add the checks of your language (format, lint, tests,
# documentation with warnings as errors) where the comment says.

set -euo pipefail
cd "$(dirname "$0")/.."

step() {
    printf '\n==> %s\n' "$1"
}

# The Rust checks of ci.yml's Linux job. On a machine without GTK 4 and
# libadwaita, the GNOME app is left out and the rest still runs; the CI
# runs it all.
step 'Formatting'
cargo fmt --all --check
packages=(--workspace)
if ! pkg-config --exists gtk4 libadwaita-1 2>/dev/null; then
    printf '(GTK 4 or libadwaita is missing: cr-gtk is left out here; the CI checks it)\n'
    packages=(-p cr-formats -p cr-store -p cr-i18n -p cr-app -p cr-cli)
fi
step 'Lint'
cargo clippy "${packages[@]}" --all-targets -- -D warnings
step 'Tests'
cargo test "${packages[@]}"

step 'Backlog register'
python3 scripts/check-backlog.py

step 'Dashboard sources'
python3 scripts/dashboard.py --check

step 'Security register'
python3 scripts/security.py check

step 'Second Brain: notes and their index'
python3 scripts/brain.py check

step 'Pages: links, ids and the decision log'
python3 scripts/check-docs.py

# Fails while the dashboard was not recorded, or the change has no line in
# HISTORY.md and no entry in the project log. Run this script once the
# records are written.
step 'Records of the set of tasks'
python3 scripts/check-records.py

if command -v reuse >/dev/null; then
    step 'REUSE compliance'
    reuse lint
else
    printf '\n(reuse is not installed: skipping the licence check; the CI runs it)\n'
fi

printf '\nAll checks passed.\n'
