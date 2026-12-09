# Architecture

How Core Rules is built, for a person who will change it. The crates are
in `crates/`; the macOS interface is in `macos/`.

## The parts

| Part | What it does | May depend on | Licence |
| --- | --- | --- | --- |
| `cr-formats` | Byte-exact readers and writers of every file of the original (`docs/formats`) | no crate of the project | MIT |
| `cr-i18n` | The interface's translations (`po/*.po`, built into the program) | no crate of the project | MIT |
| `cr-store` | Finds and opens an installation, a CD or the data package (case-insensitive paths), builds the catalogue | `cr-formats`, `cr-i18n` | MIT |
| `cr-app` | What every interface shares above the backend: the actions, the library's search and filters, the pictures, the help, the book reader's Find, the sheet's exports, printed pages and PDF | `cr-formats`, `cr-store`, `cr-i18n` | MIT |
| `cr-cli` | The `cr` command | `cr-formats`, `cr-store` | MIT |
| `cr-gtk` | The GNOME app (GTK 4, libadwaita) | the four above | MIT |
| `cr-win` | The Windows 11 app (WinUI 3 through windows-reactor, WebView2 for help and books) | the four above | MIT |
| `cr-mac-ffi` | The UniFFI bridge the macOS app calls | the four above | MIT |
| `macos/` | The macOS app in SwiftUI (AppKit where SwiftUI falls short); it only draws | `cr-mac-ffi` | MIT |
| `addons/` | The Community Add-ons Collection and the scripts that bundle it | nothing | each add-on its author's (D-049) |
| `packaging/`, `site/` | Packages of every system; the website and the Flatpak repository | the built programs | MIT, with the box art apart (D-049) |

## The boundaries

1. `cr-formats`, `cr-i18n`, `cr-store` and `cr-app` depend on no
   interface toolkit: no GTK, no WinUI, no Swift (D-001, D-028).
2. Every rule of the game and every reading or writing of data is in the
   backend crates or `cr-app`; `cr-gtk`, `cr-win` and the Swift code only
   draw and call them (D-028, D-041).
3. Every action of an app is declared once in `cr_app::action`; the apps
   name it only from there, and `crates/cr-app/tests/parity.rs` fails when
   they differ (D-036).
4. A file the original reads is written byte for byte as the original
   writes it, or the difference is a decision (D-002).
5. No file of the original program or its discs is committed; tests that
   need them read `CORERULES_DIR` (D-003).
6. User data is written one changed file at a time, with a `.bak` copy of
   the file it replaces (B10 in the [earlier log](decisions.md#behavior-that-differs-from-the-original)).

A change that needs to break a boundary is a decision for the owner.

## How data flows

```mermaid
flowchart LR
    disc[Original installation, CD or data package] --> formats[cr-formats]
    formats --> store[cr-store]
    store --> app[cr-app]
    app --> gtk[cr-gtk]
    app --> win[cr-win]
    app --> ffi[cr-mac-ffi] --> swift[macOS app]
    store --> cli[cr-cli]
    gtk & win & swift & cli -->|same bytes as the original| files[User files: characters, user databases, packages]
```

## Extensions to standards

The app reads and writes the original's formats as they are; where it
keeps data the original cannot hold, the file and its fallback are
described in [formats](formats/README.md) in the same change.
