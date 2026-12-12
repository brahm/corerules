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

1. Keep `cr-formats`, `cr-i18n`, `cr-store` and `cr-app` free of any
   interface toolkit: no GTK, no WinUI, no Swift (D-001, D-028).
2. Keep every game rule and every data access in the backend crates or
   `cr-app` (D-028, D-041). `cr-gtk`, `cr-win` and the Swift code only
   draw and call them.
3. Declare every action once in `cr_app::action` (D-036). The apps name
   it only from there, and `crates/cr-app/tests/parity.rs` fails when
   they differ.
4. Write a file of the original byte for byte as the original does
   (D-002). A difference needs a decision.
5. Commit no file of the original program or its discs (D-003). Tests
   that need them read `CORERULES_DIR`.
6. Write user data one changed file at a time, with a `.bak` copy. See B10
   in the [earlier log](decisions.md#behavior-that-differs-from-the-original).

A change that needs to break a boundary is a decision for the maker.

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

The app reads and writes the original's formats as they are. When it
keeps data the original cannot hold, the same change describes the file
and its fallback in [formats](formats/README.md).
