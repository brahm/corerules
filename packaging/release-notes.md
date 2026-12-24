Core Rules 1.2.1 is a maintenance release. It adds no feature and
changes nothing in the files the app writes. The whole code was reviewed
for bugs, slow paths and security on 2026-12-23 and 2026-12-24, and this
version has the fixes: about twenty bugs and thirty security findings,
each with a test. Every character, database, package and add-on made
with 1.2.0 or with the original program opens as before.

### Files from someone else can no longer crash or hang the app

A package, an add-on, a CD image, a help file, a book or a picture may
declare an impossible size, count or depth. The app now refuses it or
cuts it short with a message. Before, it could take all the memory,
overflow the stack or loop for ever. The add-ons import no longer
follows links to other folders, and it places pictures only where the
records look for them. A character sheet exported as HTML runs no script
and calls no server a file names. An encounter template or a package
that asks for too much work stops and says so.

### A failed save leaves the old file intact

Every file the app writes (characters, user databases, packages,
exports) goes through a new file first. It replaces the old one only
when complete. On Linux and macOS the saved file keeps the permissions
of the one it replaces.

### Bugs fixed

The money pouch no longer duplicates a gem or another item when the
coins change. A thief above level 100, or a spell level above 10, from a
template or a database no longer reads past the tables. Deleting a
character stays inside the Chars folder. On the Mac, reloading the
library no longer closes the help, tables, treasure and encounter
windows. On Windows, a clipboard failure is reported instead of crashing
the app. The combat kit rows show their text as written on the three
systems.

### For the people who maintain it

The repository now has a
[maintenance guide](https://github.com/brahm/corerules/blob/main/docs/maintenance.md),
a [map of every source file](https://github.com/brahm/corerules/blob/main/docs/code-map.md)
and a comment on every file and public item. The project follows Project
Kit: a [progress dashboard](https://brahm.github.io/corerules/dashboard/),
a backlog and an automatic review of each pull request. The
[audit report](https://github.com/brahm/corerules/blob/main/docs/audits/2026-12-23.md)
lists every finding.

### Downloads

| System | File | Install |
| --- | --- | --- |
| macOS 14 or newer, Apple Silicon (M1 or newer) | `CoreRules-1.2.1-arm64.dmg` | Open it and drag Core Rules to Applications, then see below |
| Windows 11 | [Microsoft Store](https://apps.microsoft.com/detail/9nr2cgp649jm) | Get it from the Store page |
| Fedora 44 or newer | `corerules-1.2.1-1.fc44.x86_64.rpm` | `sudo dnf install ./corerules-1.2.1-1.fc44.x86_64.rpm` |
| Ubuntu 26.04 or newer | `corerules_1.2.1_amd64.deb` | `sudo apt install ./corerules_1.2.1_amd64.deb` |
| Arch Linux, CachyOS, Omarchy | `corerules-1.2.1-1-x86_64.pkg.tar.zst` | `sudo pacman -U ./corerules-1.2.1-1-x86_64.pkg.tar.zst` |
| Any distribution with Flatpak, such as Bazzite | The [Flatpak repository](https://brahm.github.io/corerules/io.github.brahm.CoreRules.flatpakref) | `flatpak install --user https://brahm.github.io/corerules/io.github.brahm.CoreRules.flatpakref` |
| Any distribution (glibc 2.43+) | `CoreRules-1.2.1-x86_64.AppImage` | `chmod +x CoreRules-1.2.1-x86_64.AppImage`, then run it |

**Opening it on a Mac the first time.** The Mac app is signed without a
certificate from Apple and is not notarized, because the project has no
Apple developer account. So the first time you open it, macOS refuses
it and says it could not check it for malicious software. After copying
it to Applications, run this once in Terminal. From then on it opens
like any other app:

```sh
xattr -dr com.apple.quarantine "/Applications/Core Rules.app"
```

Without Terminal: open Core Rules once and press Done. Then go to System
Settings › Privacy & Security, and under Security press **Open Anyway**
next to "Core Rules" and confirm with your password. Some Macs do not
offer Open Anyway, and a Mac managed by a company or school may not
allow the app at all. You need to do this again after each update. The
`.dmg` has the same steps in English and Portuguese in
`Read Me First.txt`.

**The rules data on a Mac.** The app opens the data package in
`~/Library/Application Support/Core Rules/data`. Macs have no CD drive,
so File › Extract Data from CD… builds the data package from the ISO
image of a Core Rules 2.0 or Expansion CD, or from a folder the CD's
files were copied into. File › Open Folder… also opens an installation
of the original.

What the app does:

- Opens a Core Rules 2.0 Expansion installation or a data package.
- Creates and edits characters with the Core Rules or Player's Option,
  levels them up, manages parties and prints character sheets.
- Generates NPCs, treasure and encounters, and rolls on the books'
  tables.
- Edits every user database, and imports and exports DM Toolkit
  packages.

Everything it saves can still be opened by the original programs. The
[README](https://github.com/brahm/corerules#readme) lists every feature
and every difference from the original. It also says where to find the
disc images if yours are lost (you must own the original discs). The
app contains no rules content: you need your own copy of Core Rules.
`SHA256SUMS` lists the checksums of every file.
