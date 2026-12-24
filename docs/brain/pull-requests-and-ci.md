<!--
SPDX-FileCopyrightText: 2026 Wagner Brahm
SPDX-License-Identifier: MIT
-->

# Pull requests and the CI

> A pull request targets `main`, even when it builds on another one that is still open. The automatic review fails on any other base, and runs again only on a push.

Tags: ci, maintenance
Updated: 2026-12-24

## What we know

- `.github/workflows/review.yml` stops when the base is not the default
  branch. Changing the base does not start it again: it takes a push.
  Pull request #150 failed so on 2026-12-24.
- For a change on top of an open pull request, target `main` and say in
  the description which one to merge first. The record of a local
  review stays valid: it hashes the files of the change, not the pages
  under `docs`.
- The macOS job may be cancelled with "not acquired by Runner": GitHub
  had no Mac free. Run it again; the code is not the cause.
