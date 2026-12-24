# Decision log

Every decision that set the project's scope, changed how the app behaves
compared with the original AD&D Core Rules 2.0 Expansion, or left a feature
out on purpose. The [README](../README.md#differences-from-the-original)
gives the user's view of the same differences; the
[roadmap](roadmap.md) says what comes next; the reasons and consequences
are in the [project log](project-log.md#decisions-with-their-reasons-and-consequences).

One row per decision, newest first. A decision is never erased: when
another replaces it, its status becomes "Replaced by D-nnn" and it moves to
the second table. Wagner Brahm takes the decisions; the date is the day
they were taken. Agents and contributors do not take the owner's
decisions: the goal, the scope, and anything that conflicts with a row of
this page. When a task conflicts with a current decision, they stop and
ask the owner. What the owner left unspecified and the work needs, an
agent settles so that the work keeps moving, and records here with its
reason and the status "Current (assumed, not contested)" until the owner
confirms it or replaces it. Rule 3 of [AGENTS.md](../AGENTS.md) draws the line.

Before the project adopted its kit (D-046), decisions had ids by kind
(S scope, P platforms, F features, B behaviour, K kept, X left out). The S
and P decisions are copied into the tables below with their old id at the
end; the [earlier log](#earlier-log-ids-before-the-kit) keeps them all
with their reasons, and the F, B, K and X catalogues go on there.

## Current

| Id | Date | Decision | Status |
| --- | --- | --- | --- |
| D-058 | 2026-12-24 | Limits on what a file may ask for, chosen well above every file known, where the original has none: one treasure rolls at most 100,000 treasure types and makes 1,000,000 items, a scroll row writes 100 spells, one import of add-ons writes 10,000 pictures and 1 GiB, and an extraction copies 50,000 files and folders and 2 GiB. Past a limit the roll ends with a line that says so, the import with a warning and the extraction with an error; below it nothing changes (D-002). | Current (assumed, not contested) |
| D-056 | 2026-12-23 | At Wagner Brahm's request of 2026-12-23 to review all the code for bugs, slow paths and security problems, the two audits that D-053 moved to P6 (B-001, the ponytail-audit, and B-002, the security-audit) run now over the whole repository, and the confirmed findings whose fix is small and safe are fixed in the same set of tasks, with a test each; the rest of P6 stays paused. | Current (assumed, not contested) |
| D-057 | 2026-12-23 | Maintenance work goes on while development stays paused (D-053): the maintenance documentation and the code comments Wagner Brahm asked for on 2026-12-23 are phase P7, in progress, with the rows PL-015 and PL-016. P6 and its features stay paused. | Current (assumed, not contested) |
| D-055 | 2026-12-12 | The kit's workflows keep their names (checks.yml, review.yml, project.yml) beside ci.yml, pages.yml, release.yml and addons.yml. The Linux checks (format, lint and tests of the whole workspace) run from scripts/project-checks.sh, in the job test of project.yml; ci.yml keeps the Windows and macOS jobs. The required check test of main stays the same. Confirmed by Wagner Brahm. | Current |
| D-054 | 2026-12-12 | The project follows Project Kit 2.0 on the frontier profile, the profile docs/profiles.tsv gives Claude Opus: the rules of AGENTS.md alone, without the steps of docs/guided.md at every task. A weaker model, or a project that skips steps, goes back to guided in docs/kit.toml. | Current (assumed, not contested) |
| D-053 | 2026-12-09 | Development is paused. Phase P5 closes with what 1.2.0 shipped (Import Add-ons and the add-ons `.zip`); the rest of step 4 (PL-009 to PL-012) and the audits B-001 and B-002 move to P6, which has no plan and no estimate until Wagner Brahm resumes development and plans it again. | Current |
| D-051 | 2026-12-09 | main is protected once the owner runs the kit's GitHub step: it changes only through pull requests whose checks pass. The release (v* tags) and add-ons (addons tag) workflows push no commits to main, so they are not affected. | Current |
| D-049 | 2026-12-09 | REUSE.toml keeps MIT for the project's own files and marks the third-party material apart: the box art and the screenshots of the original program, owned by Wizards of the Coast and used as fair use, and the Community Add-ons Collection (each add-on belongs to its author). Everything else, the logo included, was made for the project or is in the public domain. Confirmed by Wagner Brahm. | Current |
| D-048 | 2026-12-09 | The progress dashboard is published by the Landing page workflow (pages.yml) at /dashboard/ of the website, beside the site and the Flatpak repository; the kit's separate dashboard workflow is not used, since two workflows deploying GitHub Pages would replace each other's site. | Current |
| D-047 | 2026-12-09 | Decisions from here on are D-nnn rows of this page. The ids used before the kit (S, P, F, B, K, X) stay valid where they are cited: the S and P decisions are copied here, each naming its old id, and the catalogues of features and behaviour keep their own tables below. | Current |
| D-046 | 2026-12-09 | The project adopts Project Kit 1.23.3 for Claude only: its rules (AGENTS.md), skills, checks, records and automatic review. The other agents' folders are not installed. | Current |
| D-045 | 2026-10-30 | The Linux add-ons installer (the `cr-addons` AppImage, also on GitHub Packages) is abandoned. The Community Add-ons Collection ships only as `CoreRules-Community-Addons.zip` on the addons release, and Import Add-ons… in the app, on Linux, Windows 11 and macOS, is the way to bring it and any other add-ons in. (was P31) | Current |
| D-044 | 2026-10-29 | The macOS version leaves its beta as a final release: Wagner Brahm found it working on an Apple Silicon Mac. Linux, Windows 11 and macOS are released together as 1.1.0, with the same tag, and the website links the `.dmg` with the Open Anyway steps. (was P30) | Current |
| D-043 | 2026-10-28 | The macOS version is distributed as a `.dmg` on the GitHub release, without an Apple developer account: it is signed without a certificate from Apple and not notarized. macOS blocks its first launch, and again after each update, until the user chooses Open Anyway in System Settings › Privacy & Security; a managed Mac may not allow it, and Homebrew's own casks are not an option. On macOS the data package lives in `~/Library/Application Support/Core Rules/data`, which asks no permission. (was P29) | Current |
| D-042 | 2026-10-28 | The macOS version runs on Apple Silicon only, not as a universal binary: macOS 26 is the last version for Intel Macs. (was P28) | Current |
| D-041 | 2026-10-28 | The macOS version has a native SwiftUI interface (AppKit where SwiftUI falls short) following Apple's Human Interface Guidelines, written in Swift over the Rust backend and `cr-app` through UniFFI, in a new crate `cr-mac-ffi` and the folder `macos/`. Swift only draws; every rule stays in Rust. Unlike Windows (P17), the interface is not in Rust: SwiftUI can only be used from Swift, and the Rust bindings to Apple's frameworks reach AppKit alone. It keeps the organization of the GNOME and Windows apps. (was P27) | Current |
| D-040 | 2026-10-28 | Decision S13 (D-028) extends to macOS: the macOS version lives in `brahm/corerules` with the Linux and Windows ones, and once it is released a feature ships only when it works on GNOME, Windows 11 and macOS. CI builds and tests the three systems on every pull request, and one `v*` tag publishes the three. (was S14) | Current |
| D-039 | 2026-10-27 | The Windows 11 version leaves the Store beta as a final release: Wagner Brahm found no problem in it. Linux and Windows 11 are released together as 1.0.1 (the Store needs a higher version than the 1.0.0 MSIX of the beta), with the same tag, and the Store listing becomes public. (was P26) | Current |
| D-038 | 2026-10-25 | **(code)** The Windows app shows a book as one web page in a WebView2, made by `cr-win` from the book's RTF with every character of its text in place, so that Find runs in `cr-app` over the book's folded text, as in the GNOME reader, and the page only highlights the matches it is given (the CSS Custom Highlight API). The page is a file in the temporary folder, since a book is larger than a page given as a string may be. The book is a page of the window, as the help is. Its keys are caught by the keyboard hook of P24, and the page posts the ones pressed in it, since the WebView2 runs in a process of its own. (was P25) | Current |
| D-037 | 2026-10-25 | **(code)** The Windows app shows the WinHelp topics as web pages in a WebView2 (through the `webview2-com` crate), made from the topics by `cr-win` with their fonts, colours, tables and pictures, since windows-reactor's rich text has no fonts, pictures or links that stay in the app. The help is a page of the window, with Back to where it was opened, rather than a window of its own, and F1 is caught by a keyboard hook, since windows-reactor's accelerators have no function keys. (was P24) | Current |
| D-036 | 2026-10-25 | **(code)** Every action of the app is declared once in `cr-app` (`cr_app::action`), and both apps refer to it only from there. `NOT_YET_ON_WINDOWS` lists the actions the Windows app does not have yet, a test fails when the apps differ in any other way, and the release with Windows waits until the list is empty, following decision S13 (D-028). (was P23) | Current |
| D-035 | 2026-10-25 | **(code)** Save as PDF writes the PDF in `cr-app`, in pure Rust, instead of through each system's printing, so Linux and Windows write the same file for the same sheet. It uses the PDF's built-in Helvetica, which every PDF reader has and which is not embedded, so the GNOME app's PDFs no longer use the system's sans-serif font. The paper is A4, or Letter where the user's region uses Letter (as GTK or Windows reports it). (was P22) | Current |
| D-034 | 2026-10-25 | The prototype of the Windows app is approved: windows-reactor carries the Windows interface, with `cr-win` calling Windows itself where it has no API (the window, the Open dialog, printing), and the port goes on with the parity groundwork (phase 3). (was P21) | Current |
| D-033 | 2026-10-25 | The Community Add-ons Collection comes to Windows after the first Windows release, as a package the Windows app imports instead of an installer of its own. (was P20) | Current |
| D-032 | 2026-10-25 | On Windows the data package lives in `Core Rules\data` in the user's Documents folder (as Windows reports it, OneDrive included), not in AppData, which a packaged app loses when it is uninstalled. (was P19) | Current |
| D-031 | 2026-10-25 | Windows builds are distributed as an MSIX package through the Microsoft Store, with a free individual developer account: the Store signs the package, so Windows does not warn. A self-signed or unsigned package is not used. The product Core Rules was reserved on 2026-10-25. (was P18) | Current |
| D-030 | 2026-10-25 | The Windows 11 version has a native WinUI 3 interface following Microsoft's design guidelines, written in Rust with windows-reactor (the WinUI 3 library of the windows-rs project) over the same backend, in a new crate `cr-win`; there is no fallback to another language. This answers the GTK-or-native question of the first plan. (was P17) | Current |
| D-029 | 2026-10-25 | The Flatpak is also distributed from the project's own signed Flatpak repository, published with the landing page on GitHub Pages (`https://brahm.github.io/corerules/flatpak/`), instead of Flathub. It holds the latest final release and is rebuilt from that release's `.flatpak` after every final release; the `.flatpak` files name the repository, so they update from it too. The signing key is the `FLATPAK_GPG_PRIVATE_KEY` secret. (was P16) | Current |
| D-028 | 2026-10-25 | One repository for every version: the Windows version lives in `brahm/corerules` next to the Linux one, and from then on a feature ships only when it works in every maintained version, Windows 11 included. Rules and data stay in the backend; logic shared by the interfaces moves into a crate of its own, and CI checks that both interfaces have the same actions. (was S13) | Current |
| D-027 | 2026-10-24 | Publishing on Flathub is dropped from the plan, after a review of Flathub's current requirements. The Flatpak is still built, tested and attached to every release. Windows and macOS come right after 1.0, and the backend stays free of GTK until then. (was P15) | Current |
| D-025 | 2026-10-24 | 1.0.0 is released as the final version, the repository's latest release: the code of 1.0.0-rc2 with the new About window. The release candidate was confirmed stable by its users on Fedora 45 beta, Ubuntu 26.10, Bazzite, Arch Linux and CachyOS; the release workflow adds Ubuntu 26.10 and Fedora 45 to its test systems. (was P13) | Current |
| D-024 | 2026-10-24 | Fixes found by real users ship as further release candidates (1.0.0-rc2 onward) rather than by republishing 1.0.0-rc1. (was P12) | Current |
| D-021 | 2026-10-24 | The release before 1.0 is 1.0.0-rc1, a pre-release. Version suffixes are written `1.0.0~rc1` in the `.deb` and `.rpm` and `1.0.0rc1` in the pacman package, so 1.0.0 sorts after them. (was P9) | Current |
| D-020 | 2026-10-24 | A pacman package (and its `PKGBUILD`) for Arch Linux, CachyOS and Omarchy, tested on clean Arch and CachyOS containers, added to 1.0.0-rc1. (was P8) | Current |
| D-019 | 2026-10-24 | Ubuntu 24.04 is no longer supported: the `.deb` requires Ubuntu 26.04's `libc6` and refuses to install on 24.04; the Flatpak runs there. Test round item B35. (was P7) | Current |
| D-018 | 2026-10-24 | After 1.0 the app improves on the original and moves away from it step by step, until it no longer needs the original's files to work. (was S12) | Current |
| D-017 | 2026-10-23 | Targets stay Ubuntu 26.04, Fedora 44 and GNOME 51 for the AppImage and Flatpak. (was P6) | Current |
| D-016 | 2026-10-20 | Parity rule: only what was explicitly taken out of scope stays out; everything else the original does must be replicated, or given an equivalent. (was S11) | Current |
| D-015 | 2026-10-19 | Every package is started once in each of the six languages, checking that every text on screen is in that language. (was P5) | Current |
| D-014 | 2026-10-19 | Where the original finds a help topic by a fixed name (psionic disciplines, fighting styles, weapon groups, three monsters), the app does the same, with those names in its code. (was S10) | Current |
| D-013 | 2026-10-17 | The Flatpak and the AppImage are built on GNOME 51 and its libraries. (was P4) | Current |
| D-012 | 2026-10-17 | The `.deb` targets Ubuntu 26.04 instead of 24.04. (was P3) | Current |
| D-011 | 2026-10-17 | Rules texts the original keeps in its executable (intelligent weapon abilities, the turn undead table, the About box, control help) are read from the user's executable at run time instead of being written into the code. (was S9) | Current |
| D-010 | 2026-10-17 | No `.mon` file: monsters travel inside `.xpx`/`.xpt` packages, as in both originals. (was S8) | Current |
| D-009 | 2026-10-17 | No integration with Core Rules 1.0 or with the original's patch files; the test corpus uses the 2.0 and Expansion discs only. (was S7) | Current |
| D-008 | 2026-10-17 | Map Maker II, the Campaign Mapper and the dice roller are out of scope. Campaign Mapper drawings were removed from the app and `cr`: an imported package's drawings are ignored, and an edited package keeps them untouched. (was S6) | Current |
| D-007 | 2026-10-17 | Everything new follows the Expansion. A Core Rules 2.0 installation opens read-only, and Import Core Rules 2.0… converts its characters and records into an Expansion installation at once, the way the Expansion converts a 2.0 package. The 2.0 NPC, treasure and encounter generators were removed. (was S5) | Current |
| D-006 | 2026-10-10 | The repository's About text and topics are set by hand by Wagner Brahm: the cloud environment cannot change repository settings. (was P2) | Current |
| D-005 | 2026-10-10 | Packages: `.deb` for Ubuntu, `.rpm` for Fedora 44 or newer, a Flatpak and an AppImage, each installed and started on clean containers by the release workflow; releases come from `v*` tags. (was P1) | Current |
| D-004 | 2026-10-10 | An edit never changes a character's race or creation classes. Taking levels in another class (dual-classing) is allowed only for the races the rulebook allows, which in the standard data is the human. (was S4) | Current |
| D-003 | 2026-10-09 | Public repository `brahm/corerules` under the MIT license, with no TSR or Wizards of the Coast content in it. The app reads the rules data from a copy the user owns. (was S3) | Current |
| D-002 | 2026-10-09 | The app reads and writes the original program's own files, byte for byte where possible, and stays backward compatible with data made by the original. The original's files are the only store; no separate database was added. (was S2) | Current |
| D-001 | 2026-10-09 | Build a Linux version first, in Rust with GTK 4 and libadwaita, following the current GNOME guidelines. macOS and Windows come only after the backend and the databases are complete. (was S1) | Current |

## Replaced

| Id | Date | Decision | Status |
| --- | --- | --- | --- |
| D-052 | 2026-12-09 | The roadmap writes the work done before the kit as phases P1 to P4 (Linux 1.0, confirming 1.0, Windows 11, macOS), each done, and step 4 as P5, in progress. What is left of P5 is estimated at 10 to 40 working days, 20 likely, as a placeholder until the owner lists the next features. | Replaced by D-053 |
| D-050 | 2026-12-09 | The kit's workflows keep their names (checks.yml, review.yml) beside ci.yml, pages.yml, release.yml and addons.yml; the Rust build, lint and tests stay in ci.yml and are run locally by scripts/check-all.sh. Confirmed by Wagner Brahm. | Replaced by D-055 |
| D-026 | 2026-10-24 | The add-ons AppImage is also published as the file itself on GitHub Packages, in its Maven registry (`io.github.brahm:corerules-community-addons`), since GitHub Packages has no registry for plain files; the OCI artifact on ghcr.io and the addons release stay, the release being the direct download link. (was P14) | Replaced by D-045 |
| D-023 | 2026-10-24 | Windows and macOS builds come after the Flathub publication; until then the backend stays free of GTK. Replaced by P15. (was P11) | Replaced by D-027 |
| D-022 | 2026-10-24 | Flathub publication waits until 1.0 is confirmed stable. Replaced by P15. (was P10) | Replaced by D-027 |

## Earlier log (ids before the kit)

### Scope and direction

| # | Date | Decision | Why | Where |
| --- | --- | --- | --- | --- |
| S1 | 2026-10-09 | Build a Linux version first, in Rust with GTK 4 and libadwaita, following the current GNOME guidelines. macOS and Windows come only after the backend and the databases are complete. | One platform done well first; the backend crates have no GTK dependency so other front ends can reuse them. | Original plan; `cr-formats`, `cr-store` |
| S2 | 2026-10-09 | The app reads and writes the original program's own files, byte for byte where possible, and stays backward compatible with data made by the original. The original's files are the only store; no separate database was added. | Characters, monsters and packages must open in either program. | `docs/formats` |
| S3 | 2026-10-09 | Public repository `brahm/corerules` under the MIT license, with no TSR or Wizards of the Coast content in it. The app reads the rules data from a copy the user owns. | Copyright of the rules content. | First commit |
| S4 | 2026-10-10 | An edit never changes a character's race or creation classes. Taking levels in another class (dual-classing) is allowed only for the races the rulebook allows, which in the standard data is the human. | Player's Handbook rules, as the original's Dual Class… button applies them. | 0.2.0 |
| S5 | 2026-10-17 | Everything new follows the Expansion. A Core Rules 2.0 installation opens read-only, and Import Core Rules 2.0… converts its characters and records into an Expansion installation at once, the way the Expansion converts a 2.0 package. The 2.0 NPC, treasure and encounter generators were removed. | Scope is creating, editing and exporting in the Expansion's format; 2.0 is only a source to import. | 0.6.0 |
| S6 | 2026-10-17 | Map Maker II, the Campaign Mapper and the dice roller are out of scope. Campaign Mapper drawings were removed from the app and `cr`: an imported package's drawings are ignored, and an edited package keeps them untouched. | Decided by Wagner Brahm; the maps were the least known format and the dice roller adds nothing to the toolkit. | 0.5.0, 0.6.0 |
| S7 | 2026-10-17 | No integration with Core Rules 1.0 or with the original's patch files; the test corpus uses the 2.0 and Expansion discs only. | Decided by Wagner Brahm. | Plan revision 0.6.0 |
| S8 | 2026-10-17 | No `.mon` file: monsters travel inside `.xpx`/`.xpt` packages, as in both originals. | The format never existed; the original's monster Export/Import buttons point to the DM Toolkit. | 0.5.0 |
| S9 | 2026-10-17 | Rules texts the original keeps in its executable (intelligent weapon abilities, the turn undead table, the About box, control help) are read from the user's executable at run time instead of being written into the code. | Keeps TSR text out of the repository. | `cr-store`, PR #29 |
| S10 | 2026-10-19 | Where the original finds a help topic by a fixed name (psionic disciplines, fighting styles, weapon groups, three monsters), the app does the same, with those names in its code. | Names used as fair use, decided by Wagner Brahm. | PR #30 |
| S11 | 2026-10-20 | Parity rule: only what was explicitly taken out of scope stays out; everything else the original does must be replicated, or given an equivalent. | Decided by Wagner Brahm while the kit rules were being done. | Phase 1 (PRs #32 to #74) |
| S12 | 2026-10-24 | After 1.0 the app improves on the original and moves away from it step by step, until it no longer needs the original's files to work. | Decided by Wagner Brahm with the release candidate. | [Roadmap](roadmap.md) |
| S13 | 2026-10-25 | One repository for every version: the Windows version lives in `brahm/corerules` next to the Linux one, and from then on a feature ships only when it works in every maintained version, Windows 11 included. Rules and data stay in the backend; logic shared by the interfaces moves into a crate of its own, and CI checks that both interfaces have the same actions. | Decided by Wagner Brahm when the Windows port was planned. | [Roadmap](roadmap-history.md#step-2-windows-11-done) |
| S14 | 2026-10-28 | Decision S13 extends to macOS: the macOS version lives in `brahm/corerules` with the Linux and Windows ones, and once it is released a feature ships only when it works on GNOME, Windows 11 and macOS. CI builds and tests the three systems on every pull request, and one `v*` tag publishes the three. | Decided by Wagner Brahm when the macOS port was planned, [Roadmap](roadmap-history.md#step-3-macos-done) |

### Left out on purpose

| # | Date | Feature | Why |
| --- | --- | --- | --- |
| X1 | 2026-10-17 | Map Maker II and the Campaign Mapper (drawing, viewing, import of `.fcw` drawings) | Out of scope (S6). |
| X2 | 2026-10-17 | The dice roller | Out of scope (S6). |
| X3 | 2026-10-17 | Core Rules 1.0 files and conversion | Out of scope (S7). |
| X4 | 2026-10-17 | Creating NPCs, treasure or encounters in a 2.0 installation | Everything new follows the Expansion (S5). |
| X5 | 2026-10-19 | The original's animations and sounds, the animated assistant of the Help menu, and the links to TSR's update and web pages | Left out of the parity audit; the pages no longer exist. |
| X6 | 2026-10-23 | The User Options settings other than turning the "Core Rules Vs Player's Option" message back on (which went to Preferences) and the Options › Interface and Updates pages | They configure Windows-only behavior. |
| X7 | 2026-10-19 | The `.tar.gz` output of the old `extract-data.sh` script | Extraction moved into the app (F6). |
| X8 | 2026-10-22 | Sell Character Points and Buy Character Points on the Equipment page | The original always hides both buttons (0x5d856a). |
| X9 | 2026-10-23 | Analyze and Repair Database and Delete User Data | The original deletes its own Database menu when it starts (`DeleteMenu` at 0x4b6f6a), so no user reaches them. Checked under Wine. |
| X10 | 2026-10-19 | Evermore's monthly goodies (and their copies in the AD&D Core Rules User Database) in the Community Add-ons Collection | They were published by the original's maker, not by the community. |
| X11 | 2026-10-17 | Map add-ons in the Community Add-ons Collection | Maps are out of scope (S6). |

### Features the original does not have

| # | Date | Feature | Where |
| --- | --- | --- | --- |
| F1 | 2026-10-10 | Campaign setting as the first step of New Character. The original has no settings; each setting only narrows the races and classes the installed databases offer, following its campaign book (`settings.rs`); Generic offers everything. | PR #4 |
| F2 | 2026-10-10 | The `cr` command-line tool, which does most of what the app does from a terminal. | 0.1.0 onward |
| F3 | 2026-10-11 | Character sheet saved as PDF, besides printing and the original's TXT and HTML exports. | 0.3.0 |
| F4 | 2026-10-17 | Interface in English (US), Português (Brasil), Español, Italiano, Français and Deutsch. The app follows the system language and Preferences can choose another; rules texts from the original files, `cr`, exports and sheets stay in English. The pt-BR terms ("perícias comuns", "Combatente", "companhia", PdM, PP, CdT) were approved by Wagner Brahm. | PR #7, 0.7.0 |
| F5 | 2026-10-17 | Packages written by the later patched Expansion import (the CD's `TSRP3.EXE` rejects them). | 0.7.2 |
| F6 | 2026-10-19 | Extract Data from CD… inside the app (and `cr extract-data`): reads the CD's ISO image directly, the mounted CD, an installation or a Wine prefix. Extracting the Expansion over 2.0 data moves the 2.0 data aside to `corerules-data-core20`; files copied from a read-only CD come out writable. The separate `extract-data.sh` script was removed. | PR #10, 0.8.0 |
| F7 | 2026-10-19 | Character sheet exported as Markdown in place of the Expansion's RTF. | PR #23, decided by Wagner Brahm |
| F8 | 2026-10-19 | Portraits from the user's own BMP, JPEG, GIF or PNG pictures, converted to an 8-bit bitmap in the original's palette so the original shows them too. Picture pickers for monster types, races and item icons. | PRs #18 to #21 |
| F9 | 2026-10-19 | The app's own help window, which reads the original's WinHelp files, since Linux has no WinHelp; it can print. | PRs #29 to #31 |
| F10 | 2026-10-21 | The Monster Attack editor. The original has it but hides its New and Edit buttons, so attacks only arrive by import. First dismissed, then included at Wagner Brahm's request. | PR #48 |
| F11 | 2026-10-24 | Large packages import in the background, and the Import dialog folds a category of more than 200 items into one row. | PR #76 (B01) |
| F12 | 2026-10-17 | The Core Rules Community Add-ons Collection: 672 community add-ons converted to the Expansion's format and consolidated into 36,525 items, with their 668 pictures and their authors' texts, shipped as its own self-installing AppImage on GitHub Packages (not in the releases and not inside the repository). | `crates/cr-addons`, PRs #8 to #13 |

### Behavior that differs from the original

| # | Date | Decision | Why | Where |
| --- | --- | --- | --- | --- |
| B1 | 2026-10-17 | Table Rolls lines its columns up; the text is the same. | Copying the misalignment would only make it harder to read. Confirmed by Wagner Brahm on 2026-10-23. | 0.6.0 |
| B2 | 2026-10-17 | The first Table Roll after the app starts begins from 44, the value the original finds under Wine. | The original reads an uninitialized value that comes from Windows memory, so there is no single value to copy. Confirmed 2026-10-23. | 0.6.0 |
| B3 | 2026-10-17 | The NPC generator finishes an NPC whose kit names an item missing from the database, or who runs out of priest spells, and says what was left out. | The original stops with an error; there is no result to copy. Confirmed 2026-10-23. | 0.6.0 |
| B4 | 2026-10-23 | Rebuilding the character list leaves out a character file that cannot be read and says which one. | The original lists it as an empty character, which is useless and easy to delete by mistake. Confirmed by Wagner Brahm. | PR #73 |
| B5 | 2026-10-23 | Schools… on a standard spell writes `Spells.dat` when the spell is saved, keeping the previous file as `Spells.dat.bak`. | The original writes it only from its internal Save Options screen, which users never see, so the change would be lost. Confirmed by Wagner Brahm. | PR #71 |
| B6 | 2026-10-24 | In an encounter, Re-roll rolls only the monsters whose hit points were not set by hand. The encounter file has no place for the mark, so it holds while the encounter is open. | The unpatched original rolls them all, which was a bug its later patch fixed (Wagner Brahm). Test round item B12. | PR #80 |
| B7 | 2026-10-19 | **(code)** Lowering hit points with the arrows skips a roll where the original would loop for ever (a multi-class level 1 roll that cannot give less than one point per class). | Avoids a hang. | PR #24, `advance.rs` |
| B8 | 2026-10-17 | **(code)** A table roll that must be rolled again while it is within 1 of the previous result gives up after 1,000 tries. | The original hangs on a 1d2 table after a 1 or 2. | `tables.rs` |
| B9 | 2026-10-24 | **(code)** Update Character refuses a purchase that would take character points or slots below 0, where the original lets them go negative after asking. | Test round item B07: negative counters confused testers and broke later pages. | PR #77 |
| B10 | 2026-10-17 | **(code)** The user database editors write the one changed file on each save, where the originals write every user file when their menu closes. The bytes are the same the original would write. | Smaller writes, each with a `.bak` copy. | `userdb.rs` |
| B11 | 2026-10-22 | **(code)** A user record that arrived by import with a standard record's name can still be edited as long as it keeps that name; the original refuses it. | Otherwise such records could never be fixed. | `userdb.rs` |
| B12 | 2026-10-24 | Opening an Expansion folder the app cannot write to (the mounted CD or ISO image, or a folder shared read-only with the Flatpak) copies it into the app's data folder, as Extract Data from CD… does, and opens the copy, where everything made is saved; opening the CD again opens the same copy. `cr` does the same for commands that save. A Core Rules 2.0 CD still opens read-only from the disc. | The original is installed from the CD onto the hard disk and saves there; saving onto the CD always failed with a permission error. Reported by Wagner Brahm on Ubuntu with v1.0.0-rc1. | PR #85, 1.0.0-rc2 |

### Kept the same as the original

Reported during testing and kept, because the original does the same:

| # | Date | Behavior | Test item |
| --- | --- | --- | --- |
| K1 | 2026-10-24 | Roll Again in Table Rolls replaces the previous result instead of adding to it; only the follow-up rolls of one roll are listed together. Decided by Wagner Brahm. | B36 |
| K2 | 2026-10-24 | A new Proficiency starts with MAC Bonus turned on. | B37 |
| K3 | 2026-10-24 | Move Into in a treasure bundle offers any item. | B27 |
| K4 | 2026-10-23 | View NPC and Print NPC in an encounter always print the standard sections, ignoring the character's own sheet options. | Item 24 |

### Platforms, packages and releases

| # | Date | Decision | Where |
| --- | --- | --- | --- |
| P1 | 2026-10-10 | Packages: `.deb` for Ubuntu, `.rpm` for Fedora 44 or newer, a Flatpak and an AppImage, each installed and started on clean containers by the release workflow; releases come from `v*` tags. | PR #1, 0.1.0 |
| P2 | 2026-10-10 | The repository's About text and topics are set by hand by Wagner Brahm: the cloud environment cannot change repository settings. | — |
| P3 | 2026-10-17 | The `.deb` targets Ubuntu 26.04 instead of 24.04. | 0.4.0 |
| P4 | 2026-10-17 | The Flatpak and the AppImage are built on GNOME 51 and its libraries. | 0.6.0 |
| P5 | 2026-10-19 | Every package is started once in each of the six languages, checking that every text on screen is in that language. | PR #14 |
| P6 | 2026-10-23 | Targets stay Ubuntu 26.04, Fedora 44 and GNOME 51 for the AppImage and Flatpak. | 0.9.0 |
| P7 | 2026-10-24 | Ubuntu 24.04 is no longer supported: the `.deb` requires Ubuntu 26.04's `libc6` and refuses to install on 24.04; the Flatpak runs there. Test round item B35. | PR #81 |
| P8 | 2026-10-24 | A pacman package (and its `PKGBUILD`) for Arch Linux, CachyOS and Omarchy, tested on clean Arch and CachyOS containers, added to 1.0.0-rc1. | PR #83 |
| P9 | 2026-10-24 | The release before 1.0 is 1.0.0-rc1, a pre-release. Version suffixes are written `1.0.0~rc1` in the `.deb` and `.rpm` and `1.0.0rc1` in the pacman package, so 1.0.0 sorts after them. | PR #82 |
| P10 | 2026-10-24 | Flathub publication waits until 1.0 is confirmed stable. Replaced by P15. | [Roadmap](roadmap.md) |
| P11 | 2026-10-24 | Windows and macOS builds come after the Flathub publication; until then the backend stays free of GTK. Replaced by P15. | [Roadmap](roadmap.md) |
| P12 | 2026-10-24 | Fixes found by real users ship as further release candidates (1.0.0-rc2 onward) rather than by republishing 1.0.0-rc1. | Decided by Wagner Brahm, 1.0.0-rc2 |
| P13 | 2026-10-24 | 1.0.0 is released as the final version, the repository's latest release: the code of 1.0.0-rc2 with the new About window. The release candidate was confirmed stable by its users on Fedora 45 beta, Ubuntu 26.10, Bazzite, Arch Linux and CachyOS; the release workflow adds Ubuntu 26.10 and Fedora 45 to its test systems. | Decided by Wagner Brahm, 1.0.0 |
| P14 | 2026-10-24 | The add-ons AppImage is also published as the file itself on GitHub Packages, in its Maven registry (`io.github.brahm:corerules-community-addons`), since GitHub Packages has no registry for plain files; the OCI artifact on ghcr.io and the addons release stay, the release being the direct download link. | Decided by Wagner Brahm, 1.0.0 |
| P15 | 2026-10-24 | Publishing on Flathub is dropped from the plan, after a review of Flathub's current requirements. The Flatpak is still built, tested and attached to every release. Windows and macOS come right after 1.0, and the backend stays free of GTK until then. | Decided by Wagner Brahm, [Roadmap](roadmap.md) |
| P16 | 2026-10-25 | The Flatpak is also distributed from the project's own signed Flatpak repository, published with the landing page on GitHub Pages (`https://brahm.github.io/corerules/flatpak/`), instead of Flathub. It holds the latest final release and is rebuilt from that release's `.flatpak` after every final release; the `.flatpak` files name the repository, so they update from it too. The signing key is the `FLATPAK_GPG_PRIVATE_KEY` secret. | Decided by Wagner Brahm, [README](../README.md#the-flatpak-repository) |
| P17 | 2026-10-25 | The Windows 11 version has a native WinUI 3 interface following Microsoft's design guidelines, written in Rust with windows-reactor (the WinUI 3 library of the windows-rs project) over the same backend, in a new crate `cr-win`; there is no fallback to another language. This answers the GTK-or-native question of the first plan. | Decided by Wagner Brahm, [Roadmap](roadmap-history.md#step-2-windows-11-done) |
| P18 | 2026-10-25 | Windows builds are distributed as an MSIX package through the Microsoft Store, with a free individual developer account: the Store signs the package, so Windows does not warn. A self-signed or unsigned package is not used. The product Core Rules was reserved on 2026-10-25. | Decided by Wagner Brahm, [Roadmap](roadmap-history.md#step-2-windows-11-done) |
| P19 | 2026-10-25 | On Windows the data package lives in `Core Rules\data` in the user's Documents folder (as Windows reports it, OneDrive included), not in AppData, which a packaged app loses when it is uninstalled. | Decided by Wagner Brahm |
| P20 | 2026-10-25 | The Community Add-ons Collection comes to Windows after the first Windows release, as a package the Windows app imports instead of an installer of its own. | Decided by Wagner Brahm |
| P21 | 2026-10-25 | The prototype of the Windows app is approved: windows-reactor carries the Windows interface, with `cr-win` calling Windows itself where it has no API (the window, the Open dialog, printing), and the port goes on with the parity groundwork (phase 3). | Approved by Wagner Brahm after a run on Windows 11, PR #97, [Roadmap](roadmap-history.md#step-2-windows-11-done) |
| P22 | 2026-10-25 | **(code)** Save as PDF writes the PDF in `cr-app`, in pure Rust, instead of through each system's printing, so Linux and Windows write the same file for the same sheet. It uses the PDF's built-in Helvetica, which every PDF reader has and which is not embedded, so the GNOME app's PDFs no longer use the system's sans-serif font. The paper is A4, or Letter where the user's region uses Letter (as GTK or Windows reports it). | Phase 3 of the Windows port, PR #99, [Roadmap](roadmap-history.md#step-2-windows-11-done) |
| P23 | 2026-10-25 | **(code)** Every action of the app is declared once in `cr-app` (`cr_app::action`), and both apps refer to it only from there. `NOT_YET_ON_WINDOWS` lists the actions the Windows app does not have yet, a test fails when the apps differ in any other way, and the release with Windows waits until the list is empty, following decision S13. | Phase 3 of the Windows port, PR #99, `crates/cr-app/tests/parity.rs` |
| P24 | 2026-10-25 | **(code)** The Windows app shows the WinHelp topics as web pages in a WebView2 (through the `webview2-com` crate), made from the topics by `cr-win` with their fonts, colours, tables and pictures, since windows-reactor's rich text has no fonts, pictures or links that stay in the app. The help is a page of the window, with Back to where it was opened, rather than a window of its own, and F1 is caught by a keyboard hook, since windows-reactor's accelerators have no function keys. | Phase 4 of the Windows port, [Roadmap](roadmap-history.md#step-2-windows-11-done) |
| P25 | 2026-10-25 | **(code)** The Windows app shows a book as one web page in a WebView2, made by `cr-win` from the book's RTF with every character of its text in place, so that Find runs in `cr-app` over the book's folded text, as in the GNOME reader, and the page only highlights the matches it is given (the CSS Custom Highlight API). The page is a file in the temporary folder, since a book is larger than a page given as a string may be. The book is a page of the window, as the help is. Its keys are caught by the keyboard hook of P24, and the page posts the ones pressed in it, since the WebView2 runs in a process of its own. | Phase 4 of the Windows port, [Roadmap](roadmap-history.md#step-2-windows-11-done) |
| P26 | 2026-10-27 | The Windows 11 version leaves the Store beta as a final release: Wagner Brahm found no problem in it. Linux and Windows 11 are released together as 1.0.1 (the Store needs a higher version than the 1.0.0 MSIX of the beta), with the same tag, and the Store listing becomes public. | Decided by Wagner Brahm, 1.0.1 |
| P27 | 2026-10-28 | The macOS version has a native SwiftUI interface (AppKit where SwiftUI falls short) following Apple's Human Interface Guidelines, written in Swift over the Rust backend and `cr-app` through UniFFI, in a new crate `cr-mac-ffi` and the folder `macos/`. Swift only draws; every rule stays in Rust. Unlike Windows (P17), the interface is not in Rust: SwiftUI can only be used from Swift, and the Rust bindings to Apple's frameworks reach AppKit alone. It keeps the organization of the GNOME and Windows apps. | Decided by Wagner Brahm, [Roadmap](roadmap-history.md#step-3-macos-done) |
| P28 | 2026-10-28 | The macOS version runs on Apple Silicon only, not as a universal binary: macOS 26 is the last version for Intel Macs. | Decided by Wagner Brahm |
| P29 | 2026-10-28 | The macOS version is distributed as a `.dmg` on the GitHub release, without an Apple developer account: it is signed without a certificate from Apple and not notarized. macOS blocks its first launch, and again after each update, until the user chooses Open Anyway in System Settings › Privacy & Security; a managed Mac may not allow it, and Homebrew's own casks are not an option. On macOS the data package lives in `~/Library/Application Support/Core Rules/data`, which asks no permission. | Decided by Wagner Brahm, [Roadmap](roadmap-history.md#step-3-macos-done) |
| P30 | 2026-10-29 | The macOS version leaves its beta as a final release: Wagner Brahm found it working on an Apple Silicon Mac. Linux, Windows 11 and macOS are released together as 1.1.0, with the same tag, and the website links the `.dmg` with the Open Anyway steps. | Decided by Wagner Brahm, 1.1.0 |
| P31 | 2026-10-30 | The Linux add-ons installer (the `cr-addons` AppImage, also on GitHub Packages) is abandoned. The Community Add-ons Collection ships only as `CoreRules-Community-Addons.zip` on the addons release, and Import Add-ons… in the app, on Linux, Windows 11 and macOS, is the way to bring it and any other add-ons in. | Decided by Wagner Brahm, 1.2.0 |
