<!--
SPDX-FileCopyrightText: 2026 Wagner Brahm
SPDX-License-Identifier: MIT
-->

# Map of the code

Every source file of the repository and what it is for, taken from the
first sentence of its header. Written by `scripts/code-map.py`; do not
edit it by hand, run the script. The [architecture](architecture.md)
says how the crates fit together, and the [maintenance guide](maintenance.md)
where to start for each kind of change.


## `crates/cr-app`

| File | What it is for |
| --- | --- |
| `crates/cr-app/src/about.rs` | What both apps' About show: the app's description, its newest release notes, its credits and legal notice, and the original program's About box and Credits window when the installation has them. |
| `crates/cr-app/src/action.rs` | The app's actions, each with one name in every interface: the GNOME app registers each under that name (`win.new-character`), and the Windows and Mac apps give the command that does the same the same constant. |
| `crates/cr-app/src/addons.rs` | Import Add-ons…: every add-on in a folder brought in at once, with no toolkit in it. |
| `crates/cr-app/src/books.rs` | The book reader's logic, with no toolkit in it: the zoom steps, the reading position and zoom kept between sessions, find over the book's text folded for searching, and the contents heading a paragraph is under. |
| `crates/cr-app/src/bundle.rs` | Editing a treasure bundle as the original's Treasure Bundle Editor does (IDD 290), with no toolkit in it: adding parts, removing some or all of an item, moving items into others, copying and removing scroll spells, and Edit Scrolls. |
| `crates/cr-app/src/create/details.rs` | The details page: name, player, gender, portrait, alignment, kit, social class, background, age, height, weight, hit points, exceptional Strength and, with Skills & Powers, the subabilities. |
| `crates/cr-app/src/create/equipment.rs` | The Equipment page, the last: the starting money, the standard pack and what the money buys, then Create. |
| `crates/cr-app/src/create/mod.rs` | New Character and Enter Character with no toolkit in it: the original's creation wizard as pages that each keep what is chosen on them until Next, and the questions, warnings and messages the original puts between them. |
| `crates/cr-app/src/create/proficiencies.rs` | The Proficiencies page, and with Skills & Powers the Combat page after it: nonweapon proficiencies, languages, weapons and their groups, specialization and unarmed combat, with the original's questions and the kit's warnings on the way. |
| `crates/cr-app/src/create/rogue.rs` | The Rogue Skills page: the discretionary points added to the thieving skills, with the scores they give, and the kit's bonus and chosen skills. |
| `crates/cr-app/src/create/spells.rs` | The Spells page: the wizard spells known at 1st level, each learned as the original's Learn checks it, and the schools a kit has the wizard eliminate. |
| `crates/cr-app/src/create/start.rs` | The wizard's first pages: the rules and the campaign setting, the ability scores, the race, the class and, with Skills & Powers, the racial and class abilities; and what the details page starts with. |
| `crates/cr-app/src/create/wild.rs` | The steps before the equipment: the Wild Talents dialog (IDD 358) for an Expansion character who is no psionicist, and the Psionics dialog (IDD 357), Update Character's Skills page, for a psionicist. |
| `crates/cr-app/src/editor/abilities.rs` | The editor's Abilities page: the Expansion's Race Abilities and Class Abilities pages of Update Character, with its Schools and Spheres dialogs as groups of each class. |
| `crates/cr-app/src/editor/combat.rs` | The editor's Combat page: the Expansion's Weapon Proficiencies page of Update Character, with its Specialization, Shield and Armor and Fighting Styles dialogs as groups, and the traits and disadvantages of its Nonweapon Proficiencies page. |
| `crates/cr-app/src/editor/details.rs` | The editor's Details page: Update Character's Name page (name, player, portrait, gender, alignment, kit, background and history), the character's classes with Add Class for dual-classing, the experience with the Levels dialog and Add Experience, the hit points and PSPs, the appearance and the ability scores. |
| `crates/cr-app/src/editor/equipment.rs` | The editor's Equipment page: the Expansion's Equipment page of Update Character. |
| `crates/cr-app/src/editor/mod.rs` | Edit Character with no toolkit in it: the Expansion's Update Character as the pages of one form, saved at once, with the questions and messages the original asks as the character changes. |
| `crates/cr-app/src/editor/proficiencies.rs` | The editor's Proficiencies page: the Expansion's Nonweapon Proficiencies page of Update Character, where taking a proficiency again adds a rank and removing takes one off, both asking and warning as the original does, and the native languages. |
| `crates/cr-app/src/editor/skills.rs` | The editor's Skills page: the Expansion's Skills page of Update Character, with its Rogue Skills, Psionics, Wild Talents and Psionic Attacks and Defenses dialogs as groups, as `SkillsForm` has them. |
| `crates/cr-app/src/editor/spells.rs` | The editor's Spells page: the Expansion's Spells and Memorize pages of Update Character. |
| `crates/cr-app/src/encounter.rs` | Encounters with no toolkit in them: New Encounter's templates, generating from a template or a 2-20 table, the Encounter page (monsters, NPCs, treasure, items, traps and totals) and the 2-20 table editor. |
| `crates/cr-app/src/extract.rs` | Extract Data from CD… of the main menu, with no toolkit in it: what the app says around the copy `cr-store` makes of a Core Rules 2.0 or Expansion CD (its ISO image or the mounted CD) or of an installation, and when a folder opened is copied first because nothing can be saved into it. |
| `crates/cr-app/src/help.rs` | The help as both apps show it: the installation's WinHelp files (`Help/*.hlp`), the topic a target names, the list beside the topic (the contents file's entries, the file's titled topics, or the topics a search finds), where a link leads, and what a right-click on a control of one of the original's screens shows. |
| `crates/cr-app/src/levels.rs` | A character's class levels with no toolkit in them: each class's level and experience as a line, the Levels dialog (IDD 368) that Enter Character's and Update Character's Name pages open alike, and its Add Experience. |
| `crates/cr-app/src/lib.rs` | What the GNOME, the Windows and the Mac app share above the backend, with no GTK, Windows or Apple code in it: the names of their actions, the library and what each entry offers, the records of the user databases, the original's pictures cut out, the help and About, the book reader's zoom, find and reading positions, the help topics and the books as web pages, the character sheet laid out on printed pages, and the sheet as a PDF. |
| `crates/cr-app/src/library.rs` | The library: the catalog's sections, the entries of the chosen one as the user filters them, and the commands each entry has. |
| `crates/cr-app/src/npc.rs` | NPC Generation with no toolkit in it: the New NPC dialog (Create NPC, with Ability Scores…) and the New NPC Group dialog (Create Multiple NPCs) as forms. |
| `crates/cr-app/src/packages.rs` | Import…, Export…, New Package… and Edit Package… of the main menu, and Import Core Rules 2.0…, with no toolkit in them: the DM Toolkit's packages (`.xpx` from the Expansion, `.xpt` from Core Rules 2.0), what to take into one or out of one, the names asked before an import (0x49d704), and what an import did, in words. |
| `crates/cr-app/src/pages.rs` | The character sheet laid out on printed pages: boxes one under the other, tables with their columns sized to fit the page, a title kept with what follows it and a footer on every page. |
| `crates/cr-app/src/parties.rs` | Manage Parties (the Character dialog's Party Management…) with no toolkit in it: the parties, the members of the one chosen and the characters in no party, as the installation has them. |
| `crates/cr-app/src/pdf/helvetica.rs` | The widths of the PDF's built-in Helvetica and Helvetica Bold, in thousandths of the font size, for the characters 32 to 255 of WinAnsiEncoding (0 where the encoding has none). |
| `crates/cr-app/src/pdf.rs` | The character sheet as a PDF, written here so that the GNOME and the Windows app save the same file: the pages of `crate::pages`, drawn as both apps print them, in the PDF's built-in Helvetica. |
| `crates/cr-app/src/pictures.rs` | The original's pictures cut out as the apps show them: an item's icon from its strip of icons, and a monster type's frames from its picture page. |
| `crates/cr-app/src/prompt.rs` | The questions, warnings and messages a form waits on, as the original's message boxes and small dialogs: New Character's wizard and the character editor alike. |
| `crates/cr-app/src/records/actions.rs` | What New, Copy, Edit, Delete, New Subrace and Schools… do to a record of the user databases, with no toolkit in them: the editor they open, the question Delete asks, or why nothing opens. |
| `crates/cr-app/src/records/allowed.rs` | Allowed Classes… on a race, with no toolkit in it (the Expansion's IDD 263): the classes and multi-classes the race may take, the shipped ones kept as they are and the user's with a level limit, added from the classes and the combinations of their groups. |
| `crates/cr-app/src/records/dialogs.rs` | The small dialogs some fields of the record editor open, with no toolkit in them: a choose-N-of group (the ListOfListsOfOptions dialog, 4b2d50), a class level's free spells (IDD 144), NWPs (IDD 172) and class ability, and the Monster Attack dialog (IDD 269). |
| `crates/cr-app/src/records/form.rs` | The record editor with no toolkit in it: the original's dialog for a record of a user database, as pages of the fields its kind describes (`FieldDesc`), with the questions it asks while a value changes and before saving, and the small dialogs some fields open (see `super::dialogs`). |
| `crates/cr-app/src/records/mod.rs` | The records of the user databases behind the catalog's sections: spells, parts, races, monsters, treasure tables and the rest, each kept in a user file of the original next to its standard records; what New, Copy, Edit and Delete do to them, and their editors. |
| `crates/cr-app/src/records/tables.rs` | The treasure table editor with no toolkit in it (IDD 258, with the entry details of IDD 262 and their Scroll Details, IDD 365): a table's name and entries, each an item or another table with its weight, the roll range the weights give, and what an item's entry rolls with it. |
| `crates/cr-app/src/records/templates.rs` | The encounter template editor with no toolkit in it (IDD 289): the template's name, monster type and notes, its monster, NPC and item lines with their Properties (IDD 304, 384 and 309, with IDD 311's lists), its traps, its lair treasure and its 2-20 table information (IDD 325), and the pickers its Add buttons open (IDD 302, 306, 313 and 314). |
| `crates/cr-app/src/sheets.rs` | The character sheet as both apps offer it: a character's sheet with the options that can be changed, the files it is exported to, and the lists of Character Sheet Options (dialog 414). |
| `crates/cr-app/src/skills.rs` | The Expansion's Skills page with no toolkit in it: the points put into the rogue skills at the current level, the kit's bonuses and chosen skills, a psionicist's disciplines and powers or anyone else's wild talents, and the psionic attack and defense modes. |
| `crates/cr-app/src/tables.rs` | Roll on a Table (the DM Tool Kit's Table Rolls) with no toolkit in it: a book and one of its tables, the table's options, and the roll. |
| `crates/cr-app/src/treasure.rs` | The treasure roller (the DM Toolkit's Roll Treasure) with no toolkit in it: how many of each treasure type to roll, the bundle the rolls make with its Calculate summary, and the bundle's edits. |
| `crates/cr-app/src/web/book.rs` | A rule book as one web page, which the Windows Book page shows in a WebView2 and the Mac app in a WKWebView: the book's fonts, sizes, colours, indents, tab stops and pictures, laid out as the GNOME reader lays them out, and the script the app drives the page with. |
| `crates/cr-app/src/web/help.rs` | Help topics as web pages, which the Windows app shows in a WebView2 and the Mac app in a WKWebView: WinHelp's fonts, sizes, colours, indents, tab stops, tables and pictures, its non-scrolling region kept at the top, its hotspots as links the page posts back to the app, and its popups shown over the topic, as WinHelp draws them. |
| `crates/cr-app/src/web.rs` | The help topics and the rule books as web pages, which the Windows app shows in a WebView2 and the Mac app in a WKWebView, both from the same HTML. |
| `crates/cr-app/tests/docs.rs` | The code explains itself to whoever reads it (PL-016): every source file of the repository opens with a header that says what it is for, every public item of the Rust crates has a doc comment, and the map of the code (`docs/code-map.md`) matches the sources (PL-015). |
| `crates/cr-app/tests/parity.rs` | Every action is in every interface: the GNOME app refers to each action of `cr_app::action`, the Windows app to each one that `NOT_YET_ON_WINDOWS` does not list, and the Mac app to each one that `NOT_YET_ON_MACOS` does not list. |

## `crates/cr-cli`

| File | What it is for |
| --- | --- |
| `crates/cr-cli/src/main.rs` | `cr`: inspect an AD&D Core Rules 2.0 installation from the command line. |
| `crates/cr-cli/src/party.rs` | `cr party` and `cr delete`: the Character dialog's Party Management… and Delete. |
| `crates/cr-cli/src/transfer.rs` | `cr export` and `cr import`: the DM Toolkit's packages (`.xpx`, `.xpt`). |
| `crates/cr-cli/src/userdb.rs` | `cr userdb`: list, copy and delete the records of the user databases. |
| `crates/cr-cli/tests/cli.rs` | The `cr` binary as a shell pipeline runs it. |

## `crates/cr-formats`

| File | What it is for |
| --- | --- |
| `crates/cr-formats/src/allowed.rs` | Classes allowed per race: `UserDbas/AllowedU.dat` (`CClassesAllowedDoc`, `Serialize` at 0x680e21 in TSRP3.EXE), one `CObArray` of `CClassesAllowedOb`, read with `ObjectList`(crate::database::ObjectList). |
| `crates/cr-formats/src/archive.rs` | Reader and writer for MFC `CArchive` serialization, the on-disk format of every Core Rules data file. |
| `crates/cr-formats/src/bmp.rs` | Windows bitmaps (`.bmp`), the pictures of monster types, races and characters: decoded here so showing them does not depend on which image loaders the system has. |
| `crates/cr-formats/src/character.rs` | Character files: `Chars/index.chr` and one `<id>.dat` per character. |
| `crates/cr-formats/src/classes.rs` | Classes: `Database/Class.dat` and `UserDbas/ClassU.dat`, a `CObList` of `CClassOb` (schema 88, `CClassOb::Serialize` at 0x6644af in TSRP3.EXE). |
| `crates/cr-formats/src/convert.rs` | `Database/Convert.dat` (`CConversionMapDoc`, Serialize 0x4561bd): eight `CMapStringToOb` written back to back with one archive, mapping names from older data to the current names. |
| `crates/cr-formats/src/database.rs` | Rule database files (`Database/*.dat`, `UserDbas/*U.dat`). |
| `crates/cr-formats/src/encounter.rs` | Encounters: templates (`Database/EncPlat.dat`, `CEncTemplateOb`), saved encounters (`Database/Encount.dat`, `UserDbas/EncountU.dat`, `CEncounterOb`), each a `CObList` read with `ObjectList`(crate::database::ObjectList), and the frequency tables of `UserDbas/EncTabU.dat` (`FrequencyTables`). |
| `crates/cr-formats/src/export.rs` | Export files: `.xpt` (Core Rules 2.0) and `.xpx` (the Expansion), what the DM Toolkit's Export writes and its Import reads (`CImportExportDoc`, `Serialize` at 0x49fc52 in TSRP3.EXE and 0x4e0130 in EVERMORE.EXE). |
| `crates/cr-formats/src/field.rs` | The `Field` trait: one value as `Serialize` reads and writes it, and the `record!`(crate::record) macro that builds a class from its fields in archive order. |
| `crates/cr-formats/src/inventory.rs` | Equipment: `CInventoryBundle` (versionable schema 1) holds a list of `CInventoryItem`s, each of which may hold a bundle of its own (a backpack and what is in it). |
| `crates/cr-formats/src/lib.rs` | Readers and writers for the data files of AD&D Core Rules 2.0. |
| `crates/cr-formats/src/monster.rs` | Monsters: `Database/Monster.dat` (`CMonsterOb`), `Database/Attack.dat` (`CMonsterAttackOb`) and `Database/MonType.dat` (`CMonsterTypeOb`), each a `CObList` read with `ObjectList`(crate::database::ObjectList), plus the matching empty `UserDbas/*U.dat` files. |
| `crates/cr-formats/src/object.rs` | Polymorphic objects: what `CArchive::WriteObject` stores in a `CObList` or `CObArray`, a class tag followed by the object's fields. |
| `crates/cr-formats/src/parts.rs` | Parts: `Database/Parts.dat` and `UserDbas/PartsU.dat` (`CPartDoc`, `Serialize` at 0x67b10d in TSRP3.EXE), the weapons, armor, proficiencies, kits and other "parts" a character is built from. |
| `crates/cr-formats/src/phrase.rs` | `Database/Phrase.DAT` (`CPhraseSpacingDoc`): a `CObList` of `CPhraseSpacingOb` read with `ObjectList`(crate::database::ObjectList). |
| `crates/cr-formats/src/psionic.rs` | Psionic powers: `Database/Psionic.dat` and `UserDbas/PsionicU.dat` (`CPsionicPowerDoc`), a `CObList` of `CPsionicPowerOb` read with `ObjectList`(crate::database::ObjectList). |
| `crates/cr-formats/src/race.rs` | Races: `Database/Race.dat` and `UserDbas/RaceU.dat`, a `CObList` of `CRaceOb` (schema 88, `CRaceOb::Serialize` at 0x686857 in TSRP3.EXE). |
| `crates/cr-formats/src/rtf.rs` | The subset of Rich Text Format the rule books (`Books/*.rtf`) use. |
| `crates/cr-formats/src/spells.rs` | Spells: `Database/Spells.dat` and `UserDbas/SpellsU.dat` (`CSpellsDoc`, `Serialize` at 0x4f9d89 in TSRP3.EXE): the wizard spells, then the priest spells, as two `CObArray`s of `CSpellsOb` with no outer count. |
| `crates/cr-formats/src/tbl.rs` | The Table Rolls tables (`Tables/*.TBL`) of the DM Tool Kit. |
| `crates/cr-formats/src/traps.rs` | Traps: `Database/Traps.dat` and `UserDbas/TrapsU.dat` (`CTrapDoc`), a `CObList` of `CTrapOb` read with `ObjectList`(crate::database::ObjectList). |
| `crates/cr-formats/src/treasure.rs` | Treasure tables and saved treasures. |
| `crates/cr-formats/src/winhelp.rs` | WinHelp files (`Help/*.hlp`): the Online Manual, the program's help and the books' help versions, as the Help… buttons and the Help menu open them. |
| `crates/cr-formats/src/winhelp_bitmap.rs` | The pictures of a WinHelp file's `\|bmN` internal files: the help compiler's SHG/MRB container of device-independent (6) and device-dependent (5) bitmaps and metafiles (8), each packed as is (0), run-length (1), LZ77 (2) or LZ77 then run-length (3). |
| `crates/cr-formats/tests/export.rs` | Export files the originals wrote. |
| `crates/cr-formats/tests/installation.rs` | Round trips against a real installation, which cannot ship with the repository. |

## `crates/cr-gtk`

| File | What it is for |
| --- | --- |
| `crates/cr-gtk/src/abilities.rs` | The character editor's Abilities page: the Expansion's Race Abilities and Class Abilities pages of Update Character, with its Schools and Spheres dialogs as groups of each class. |
| `crates/cr-gtk/src/books.rs` | The book reader: a window per book with the contents on the side, the text in a `TextView` with the book's formatting, find, zoom, and the reading position remembered between sessions (`cr_app::books`). |
| `crates/cr-gtk/src/bundle.rs` | Editing a treasure bundle as the original's Treasure Bundle Editor does (IDD 290): adding parts, removing some or all of an item, moving items into others, copying and removing scroll spells and Edit Scrolls. |
| `crates/cr-gtk/src/combat.rs` | The character editor's Combat page: the Expansion's Weapon Proficiencies page of Update Character, with its Specialization, Shield and Armor and Fighting Styles dialogs as groups, and the traits and disadvantages of its Nonweapon Proficiencies page. |
| `crates/cr-gtk/src/create.rs` | The New Character dialog: the original's creation wizard as a series of pages, starting from the campaign setting, which narrows the races and classes every later page offers. |
| `crates/cr-gtk/src/encounter.rs` | Encounters: generating one from a template or a 2-20 table, the Encounter dialog (monsters, NPCs, treasure, items, traps and totals), and the 2-20 table editor. |
| `crates/cr-gtk/src/enter.rs` | Enter Character's own dialogs (the wizard's mode 0x379): "All Classes..." on the race/class page (IDD 193), and on the Name page the classes' levels with the Levels dialog (IDD 368) and the hit point and PSP arrows that stand in for the rolls. |
| `crates/cr-gtk/src/extract.rs` | Extract Data from CD… of the main menu: copies what the app uses out of a Core Rules 2.0 or Expansion CD (its ISO image or the mounted CD) or an installation into the app's data folder, which the app opens on start. |
| `crates/cr-gtk/src/help.rs` | The help window: the installation's WinHelp files (`Help/*.hlp`) as WinHelp shows them, with the contents file's topics in the sidebar, a search over the topics' text, links between topics and files, popups and the topics' pictures. |
| `crates/cr-gtk/src/kit_magic.rs` | The character editor's kit magic on the Spells page: the schools the kit bars or has the character eliminate, the spheres it lets the character keep and the free one, as the original's Spells and Memorize pages ask about them (see `cr_store::kit_magic`); and its warning before spells are memorized. |
| `crates/cr-gtk/src/lists.rs` | Editing a list of names chosen from a rules database: a group of rows with remove buttons, and an Add button that opens a searchable picker. |
| `crates/cr-gtk/src/main.rs` | The GNOME app: browses the data of a Core Rules installation in three panes (sections, entries, details) that collapse on narrow windows. |
| `crates/cr-gtk/src/nonweapon.rs` | The character editor's nonweapon proficiencies: the Expansion's Nonweapon Proficiencies page of Update Character. |
| `crates/cr-gtk/src/npc.rs` | NPC Generation: the New NPC dialog (Create NPC, with Ability Scores…) and the New NPC Group dialog (Create Multiple NPCs), drawn over the forms of `cr_app::npc`. |
| `crates/cr-gtk/src/party.rs` | Deleting characters and the Manage Parties dialog (the Character dialog's Delete and Party Management…). |
| `crates/cr-gtk/src/picture.rs` | Pictures records keep: a row that shows one, and a dialog that picks one of the installation's or makes one from a picture of the user's (BMP, JPEG, GIF or PNG). |
| `crates/cr-gtk/src/prefs.rs` | The app's own settings, kept in a key file in the user's configuration folder, and the Preferences dialog: the interface language, and whether New Character shows the original's "Core Rules Vs Player's Option" message. |
| `crates/cr-gtk/src/print.rs` | Printing a text buffer as the help window shows it (a WinHelp topic, or the text of the Custom Help box): its paragraphs one under the other, with their margins, tabs, fonts, colours and pictures. |
| `crates/cr-gtk/src/sheet.rs` | The character sheet: shown in a dialog, printed or saved as PDF through GTK's print support, exported as the original programs' TXT and HTML files, or exported as Markdown. |
| `crates/cr-gtk/src/sheet_options.rs` | The Expansion's Character Sheet Options (dialog 414): which sections the sheet prints, in what order, and the border style of its boxes. |
| `crates/cr-gtk/src/skills.rs` | The character editor's Skills page: the Expansion's Skills page of Update Character, with its Rogue Skills, Psionics, Wild Talents and Psionic Attacks and Defenses dialogs as groups. |
| `crates/cr-gtk/src/tables.rs` | Roll on a Table: the DM Tool Kit's Table Rolls. |
| `crates/cr-gtk/src/transfer.rs` | Import…, Export…, New Package… and Edit Package… of the main menu: the DM Toolkit's packages (`.xpx` from the Expansion, `.xpt` from Core Rules 2.0), and Import Core Rules 2.0…, which brings a 2.0 installation's content into the Expansion as a 2.0 package would; and Import Add-ons…, every package in a folder brought in at once. |
| `crates/cr-gtk/src/treasure.rs` | The treasure roller (the DM Toolkit's Roll Treasure): how many of each treasure type to roll, the bundle the rolls make with its Calculate summary, and saving, printing and deleting bundles. |
| `crates/cr-gtk/src/userdb/attacks.rs` | A monster's Attacks page (IDD 271): its own attacks, added from the attack types or made with New, changed with the Monster Attack dialog (IDD 269) and removed without asking, as the original does. |
| `crates/cr-gtk/src/userdb/levels.rs` | The class editor's Level Details lists: free spells (IDD 144), NWPs (IDD 172) and class abilities by level, one row per level, and the Auto Fill button (IDD 224). |
| `crates/cr-gtk/src/userdb/templates.rs` | The Encounter Template editor (IDD 289) of the Encounter Templates section: one page per button of the original's dialog (Monsters, NPC's, Items, Traps, Treasure Types, the 2-20 table information), with the Properties dialogs of each line. |
| `crates/cr-gtk/src/userdb/widgets.rs` | Editor controls beyond plain rows: the originals' Available ⇄ Selected lists (with an optional number per selected name), checks gating a number or a list, choose-N-of groups and per-level tables. |
| `crates/cr-gtk/src/userdb.rs` | The user database editors: New, Copy, Edit and Delete for the records of the catalog sections backed by a user file (spells, parts, races, monsters...), the generic record editor, the treasure-table editor and the Expansion's Allowed Classes dialog. |

## `crates/cr-i18n`

| File | What it is for |
| --- | --- |
| `crates/cr-i18n/examples/update-po.rs` | Brings the catalogs in line with the sources: writes `po/corerules.pot` and, in every `po/*.po`, adds the new texts untranslated and drops the ones no longer used. |
| `crates/cr-i18n/src/extract.rs` | Finds the texts wrapped for translation in the workspace's sources, the job xgettext does for languages it knows. |
| `crates/cr-i18n/src/lib.rs` | Translations of the interface. |
| `crates/cr-i18n/src/po.rs` | Reads and writes the subset of the gettext PO format the catalogs use: `msgctxt`, `msgid`, `msgid_plural`, `msgstr` and `msgstr[n]`, with comments and the `fuzzy` flag. |
| `crates/cr-i18n/tests/catalogs.rs` | Every text wrapped for translation has a translation in every language, with the same placeholders and mnemonic. |

## `crates/cr-mac-ffi`

| File | What it is for |
| --- | --- |
| `crates/cr-mac-ffi/src/addons.rs` | Import Add-ons…, as the Mac app draws it: what a folder of add-ons holds, said in one text from `cr_app::addons`, and the import of all of it at once. |
| `crates/cr-mac-ffi/src/allowed.rs` | Allowed Classes… on a race as the Mac app edits it, in the record's sheet: the classes and multi-classes of `cr_app::records::allowed` described as a form, as the Windows app's allowed.rs draws them, the shipped ones as they are and the user's with a level limit and Remove, and the menus that add a class or a multi-class. |
| `crates/cr-mac-ffi/src/bin/uniffi-bindgen.rs` | UniFFI's bindings generator, which writes the Swift side of the bridge from the built library (`macos/scripts/make-bindings.sh`). |
| `crates/cr-mac-ffi/src/book.rs` | A rule book of the Books section, as the Mac app reads it in a window of its own: the book as one web page (`cr_app::web::book`) for a WKWebView, its contents, Find, zoom, and the reading position kept between sessions (`cr_app::books`), as the Windows app's Book page keeps them. |
| `crates/cr-mac-ffi/src/bundle.rs` | A treasure bundle as the Mac app's forms draw it, from the bundle editor of `cr_app::bundle`, as the Windows app's bundle.rs does: each item with Remove, Move Into and Edit Spells, the spells of a scroll with Remove and Copy To, the items an item holds under it, and the dialog the edit waits on. |
| `crates/cr-mac-ffi/src/edit.rs` | Edit Character, as the Mac app draws it: the editor of `cr_app::editor`, each of its pages described as a form (`crate::form`) as the Windows app's Edit Character page draws it, its questions as prompts, and Save writing the character. |
| `crates/cr-mac-ffi/src/encounter.rs` | Encounters as the Mac app draws them in a window of their own: New Encounter's templates, then the Encounter page of `cr_app::encounter` described as a form (`crate::form`), as the Windows app's pages have them: the monsters and NPCs with their numbers and hit points, the treasure, the items, the traps, the totals and the description. |
| `crates/cr-mac-ffi/src/form.rs` | A page of a form as the Mac app draws it: groups of rows (choices, numbers, text, check boxes, lists with Add and Remove), each control with the number of what it does. |
| `crates/cr-mac-ffi/src/help.rs` | Help, as the Mac app shows it in a window of its own: the installation's WinHelp files, the list beside the topic (the contents, the titled topics, or what a search finds), the topic as a web page for a WKWebView with its links and popups, and Back. |
| `crates/cr-mac-ffi/src/import.rs` | Import… and Import Core Rules 2.0…, as the Mac app draws them: what a package, or a Core Rules 2.0 installation, brings in, each item taken or left, from `cr_app::packages`. |
| `crates/cr-mac-ffi/src/lib.rs` | The bridge between the Mac app and the Rust backend, exported to Swift with UniFFI. |
| `crates/cr-mac-ffi/src/npc.rs` | New NPC and New NPC Group, as the Mac app draws them: the forms of `cr_app::npc` described as forms (`crate::form`), as the Windows app's pages draw them, and Create making and saving the NPCs. |
| `crates/cr-mac-ffi/src/packages.rs` | Export…, New Package… and Edit Package…, as the Mac app draws them: the user's records and characters to take into a package, checked one by one, and the package editor, its items by category, each with Remove, Add Items to put more in, and Save, from `cr_app::packages`. |
| `crates/cr-mac-ffi/src/parties.rs` | Manage Parties as the Mac app draws it in a sheet: the lists of `cr_app::parties` described as a form (`crate::form`), as the Windows app's page has them. |
| `crates/cr-mac-ffi/src/prompt.rs` | The questions, warnings and messages a form waits on, as the Mac app shows them in an alert. |
| `crates/cr-mac-ffi/src/record.rs` | A record of the user databases as the Mac app edits it in a sheet: the editor of `cr_app::records::form`, each page described as a form (`crate::form`) with every field drawn as its kind asks, as the Windows app's record.rs does, with the dialogs some fields open (a group to choose from, a class level's free spells, NWPs or ability, a monster attack, the items), its questions as prompts, Choose Picture, and Save, which writes the record. |
| `crates/cr-mac-ffi/src/sheet.rs` | A character's sheet, or the page of an encounter, encounter table, template, treasure table or saved treasure, as the Mac app shows it: the PDF `cr-app` draws for printing, in a window of its own. |
| `crates/cr-mac-ffi/src/tables.rs` | Roll on a Table, as the Mac app draws it in a window of its own: the roller of `cr_app::tables`, a book and one of its tables, the table's options, and the results of the roll, as the Windows app's page has them. |
| `crates/cr-mac-ffi/src/templates.rs` | An encounter template of the user databases as the Mac app edits it, in the record's sheet: the editor of `cr_app::records::templates` described as a form, as the Windows app's templates.rs draws it, its pages chosen as a record's are, and in a dialog over them a line's Properties, the pickers its Add buttons open, the numbers of a monster that comes with an item, and NPC Creation's "Add to Template". |
| `crates/cr-mac-ffi/src/treasure.rs` | Roll Treasure, as the Mac app draws it in a window of its own: the roller of `cr_app::treasure` described as a form (`crate::form`), as the Windows app's page has it. |
| `crates/cr-mac-ffi/src/treasure_tables.rs` | A treasure table of the user databases as the Mac app edits it, in the record's sheet: the editor of `cr_app::records::tables` described as a form, as the Windows app's treasure_tables.rs draws it, its name and entries, each with its roll range and weight, Add Entry under them, and an entry's details in a dialog over them, with "How many to remove?" in its place while it asks. |
| `crates/cr-mac-ffi/src/wizard.rs` | New Character and Enter Character, as the Mac app draws them: each page of `cr_app::create` described as a form (`crate::form`), as the Windows app's New Character page draws it, its questions as prompts, and Create writing the character. |

## `crates/cr-store`

| File | What it is for |
| --- | --- |
| `crates/cr-store/examples/catalog.rs` | Prints a summary of an installation's catalog: `cargo run -p cr-store --example catalog -- DIR`. |
| `crates/cr-store/examples/lists.rs` | Prints a character's lists: `cargo run -p cr-store --example lists -- FILE.dat`. |
| `crates/cr-store/src/abilities.rs` | The Race Abilities and Class Abilities pages of the Expansion's Update Character: an existing character's subrace, racial abilities, class abilities, schools of magic and spheres, and the Skills & Powers character points they cost. |
| `crates/cr-store/src/advance.rs` | Experience, levels, hit points and spell slots, as the original's Level... dialog (Expansion 0x618999, 2.0 0x43d920) and character sheet compute them. |
| `crates/cr-store/src/books.rs` | The rule books (`Books/*.rtf`): which ones an installation has, their titles and categories, and a contents outline for each. |
| `crates/cr-store/src/catalog.rs` | A display-ready view of an installation: sections of named entries, each with a few groups of label/value rows. |
| `crates/cr-store/src/choices.rs` | The names a character's lists can hold, from the rules databases and the user's own additions (`UserDbas/PartsU.dat`, `UserDbas/SpellsU.dat`). |
| `crates/cr-store/src/collate.rs` | The order of the originals' sorted list boxes and combo boxes: Windows `CompareStringW` with `NORM_IGNORECASE` in the user's locale (en-US), over the Windows-1252 text the programs keep. |
| `crates/cr-store/src/combat.rs` | The Weapon Proficiencies page of the Expansion's Update Character, with its Specialization, Shield and Armor and Fighting Styles dialogs, and the traits and disadvantages of its Nonweapon Proficiencies page: an existing character's weapon proficiencies, weapon of choice, expertise, specializations, mastery, unarmed combat, shields, armor, fighting styles, traits and disadvantages, and the Skills & Powers character points they cost. |
| `crates/cr-store/src/create/enter.rs` | Enter Character (0x44aeab): the creation wizard in its second mode (+0x60 = 0x379), for a character that already exists on paper. |
| `crates/cr-store/src/create/group.rs` | The Player's Option weapon groups on the Weapon Proficiencies page (IDD 308): who may buy them, what they cost and ask first (5cde66, 5cdf08), the kit's warnings (5d3d63, 5d4121), when they may go, and the weapons they make the character proficient in (5d1ac7, 0x431db1). |
| `crates/cr-store/src/create/kit.rs` | What a kit does on the Name page of the original's wizard (IDD 213), in Create Character and Update Character alike: which kits Create offers (0x5bd5ed), the warnings a gender or alignment the kit does not allow brings, the kit's information text, and what leaving the page applies to the character (0x442cac): the kit's fixed rogue skill adjustments, the class abilities it bars, its schools of magic, the spells it knows and the languages it adds by level, and the hit points it adds to each roll (0x42d8f7). |
| `crates/cr-store/src/create/nonweapon.rs` | What the classes and the kit do on the Nonweapon Proficiencies page of the original's Create Character (IDD 307): the bonus proficiencies to pick (5c7997), the one to get +2, the required ones it adds (0x4414e1), the free and +1 picks (5c6ca8, 5c6ad8), the kit's starting slots (5c458c), the proficiencies the kit bars (5c857b) and which ones cost nothing (0x43776b). |
| `crates/cr-store/src/create/update.rs` | New Character's weapon rules as Update Character applies them: an existing character seen as a `Draft` at its highest class level, the file's flags for the kit's warnings ignored, and the weapons the kit has the character pick as it rises in level. |
| `crates/cr-store/src/create/weapon.rs` | What the kit does on the Weapon Proficiencies page of the original's Create Character (IDD 308): the slots or points (59e778), the weapons it offers, what they cost and the questions before buying one (0x444079), the warnings when adding one (5d4aa7), the nonweapon slots a kit lets weapons use, the requirements it lists (5d44df), the weapon to focus in, weapon specialization and unarmed combat (IDD 356, 61e897). |
| `crates/cr-store/src/create.rs` | Making a new character, step by step as the Expansion's creation wizard does: ability scores, race, class, the details page (name, alignment, kit, age, height, weight, hit points), proficiencies and languages, spells, equipment. |
| `crates/cr-store/src/dual.rs` | Adding a class to a character, as the Expansion's "Dual Class..." button does (`CharDualClass.cpp`, OnOK 0x619f14). |
| `crates/cr-store/src/edit.rs` | Changing characters in place, in files both original programs can open. |
| `crates/cr-store/src/encounter/generate.rs` | `CEncTemplateDoc::CreateEncounter` (0x6421ee, 2.0 0x4c60b0): an encounter from a template. |
| `crates/cr-store/src/encounter/group.rs` | Group Encounter (the NPC screen's button, handler 0x44e30b): an encounter made of the NPCs of a party, and its printout (CEncounterGroupPrinter 0x6384f1, body 0x638c1c) in the full or the condensed format. |
| `crates/cr-store/src/encounter/tables.rs` | The 2-20 encounter tables (`UserDbas/EncTabU.dat`): nineteen template names for the rolls 2 to 20, the filter that picks the candidates (0x64ff72), Fill (0x655487), Roll (0x6561c4) and Roll and Generate (0x640103). |
| `crates/cr-store/src/encounter/text.rs` | What the encounter screens show and print: the monster stat line (0x640d23, 2.0 0x4bfc00), the dice and hit point texts, the encounter printout (CEncounterPrinter 0x64adf4) and the template printout (CEncTemplatePrinter 0x64d1f6). |
| `crates/cr-store/src/encounter.rs` | The encounter generator of the DM Toolkit (Monsters and Encounters): encounter templates (`Database/EncPlat.dat`, `UserDbas/EncPlatU.dat`), the encounters made from them (`UserDbas/EncountU.dat`), the editing the Encounter dialog does, the 2-20 frequency tables (`UserDbas/EncTabU.dat`) and the texts the originals show and print. |
| `crates/cr-store/src/exe.rs` | The program image (`Program/Tsrp3.exe` or `Program/Evermore.exe`) the NPC generator and the treasure roller read their texts from at run time: name tables built on the stack, strings the code pushes, the weapon group tables of the part document's constructor and plain strings. |
| `crates/cr-store/src/export.rs` | The DM Toolkit's Export and Import: packages of custom records and characters (`.xpx` from the Expansion, `.xpt` from Core Rules 2.0; the layout is in `cr_formats::export`). |
| `crates/cr-store/src/extract.rs` | Extract Data from CD…: copies what the app uses out of a Core Rules 2.0 or Expansion CD (its ISO image or the mounted CD) or out of an installation into a data package, so the app runs without the CD or Wine. |
| `crates/cr-store/src/groups.rs` | The Player's Option weapon groups: the broad and tight groups the program holds (its part document's constructor 0x677978, CPartDoc +0x234 and +0x248), which a Skills & Powers warrior or priest may buy as weapon proficiencies covering every weapon in them (0x4798c2, 0x479b07). |
| `crates/cr-store/src/help.rs` | The installation's help: the WinHelp files in `Help/` and their contents files (`.cnt`), as the Help… buttons, the Help menu and the books' Help versions open them. |
| `crates/cr-store/src/iso9660.rs` | Reads the files of an ISO 9660 CD image, such as the Core Rules CDs, without mounting it. |
| `crates/cr-store/src/kit_magic.rs` | What a kit does to a character's magic in the Expansion's Update Character (and New Character's Spells page): the schools of magic it bars or makes the character eliminate, the spheres it limits or gives for free, and its never using spells. |
| `crates/cr-store/src/learn.rs` | Learning a spell, as the original's spell picker of New Character and Update Character checks it (`CCharSpellsDlg`, 0x62dc71): a spell already known is refused; otherwise each limit the spell passes over asks whether to learn it anyway, in turn, and last the character rolls d100 against the chance to learn it (Knowledge, Table 4) with the class's adjustments. |
| `crates/cr-store/src/lib.rs` | Opens an AD&D Core Rules 2.0 installation folder. |
| `crates/cr-store/src/lists.rs` | A character's lists: proficiencies, languages, spells (known, in spellbooks, memorized), equipment and money, with what the original keeps alongside them. |
| `crates/cr-store/src/npc/build.rs` | The generated NPC as a character record, the way the generator copies its members into the character document. |
| `crates/cr-store/src/npc/data.rs` | The databases as the NPC generator reads them: races, classes, parts (with the kits), spells, psionic powers and the race/class combinations of `UserDbas/AllowedU.dat`. |
| `crates/cr-store/src/npc/equip.rs` | Equipment (0x4c7fa1, Core Rules): weapons, armor, the backpack, kit items, basics, proficiency and class gear, clothes, racial and magic items, coins and the mount. |
| `crates/cr-store/src/npc/magic.rs` | Spells (0x4cc683, which calls `CNPCGenerationSpells` 0x4dd930) and psionics (0x4cce66, which calls `CNPCGenerationPsionics` 0x4dc5d0), Core Rules paths. |
| `crates/cr-store/src/npc/names.rs` | Names, 0x4b9da3: the generator picked by the subrace name, each concatenating syllables from the program's tables, read from the installation's program (`super::program`). |
| `crates/cr-store/src/npc/prof.rs` | Proficiencies and languages: nonweapon proficiencies (0x4d4a42), the Player's Option traits (0x4c5dc9), weapon proficiencies (0x4c48a8) and the languages (0x4c3f4d). |
| `crates/cr-store/src/npc/program.rs` | What the NPC generator takes from the program (`Program/Tsrp3.exe` or `Program/Evermore.exe`) at run time: the name syllable tables, the name generators' race keywords, the backgrounds, the weapon-name tests, the club kit's lists and the texts it compares with or copies (`super::texts`). |
| `crates/cr-store/src/npc/rogue.rs` | Rogue skills (0x4c751c): the skill list of the first class that has them, the kit's fixed adjustments, the kit's random per-level bonus and the distribution of the class's (or kit's) discretionary points. |
| `crates/cr-store/src/npc/state.rs` | The generator's state and its identity stages (0x4bf418): document constructor, race, name, abilities, alignment, kit, social class, background, height/weight/age, starting money and hit points. |
| `crates/cr-store/src/npc/texts.rs` | Addresses of the program texts the NPC generator compares with or copies: (Tsrp3.exe, Evermore.exe), 0 where Evermore has none. |
| `crates/cr-store/src/npc.rs` | The NPC generator of the Expansion (`CNPCGeneration`, Tsrp3 0x4bf418): Create NPC, Ability Scores…, Create Multiple NPCs and the NPC packages of generated encounters. |
| `crates/cr-store/src/party.rs` | Parties and deleting characters: the Character dialog's Party Management… and Delete. |
| `crates/cr-store/src/pictures.rs` | The pictures records name: a monster type's bitmap, a race's or a character's portrait. |
| `crates/cr-store/src/proficiencies.rs` | The Nonweapon Proficiencies page of the Expansion's Update Character (IDD 307): an existing character's nonweapon proficiencies, what each one took, and the kit's warnings and questions about them. |
| `crates/cr-store/src/purse.rs` | Paying for items from the spending money and taking their price back, as the original's Equipment page does when it buys and sells. |
| `crates/cr-store/src/settings.rs` | Campaign settings a new character can be made for. |
| `crates/cr-store/src/sheet/build/combat.rs` | Saving throws, the Combat and Armor boxes, the weapon tables, turning undead and movement. |
| `crates/cr-store/src/sheet/build/group.rs` | What the group encounter printout (CEncounterGroupPrinter, body 0x638c1c) prints of each NPC: a few lines of its sheet, or the NPC stat line (0x43b59b) the condensed format and the encounter screens use. |
| `crates/cr-store/src/sheet/build/nwp.rs` | The Expansion's Non-Weapon Proficiencies box: the list (0x5fae3a), its order, and each proficiency's score (0x438ca1) with the slot cost it is measured against (0x43776b). |
| `crates/cr-store/src/sheet/build/rogue.rs` | Rogue skills, class and racial ability values, and nonweapon proficiency scores. |
| `crates/cr-store/src/sheet/build/spells.rs` | Spells, spheres and psionics. |
| `crates/cr-store/src/sheet/build.rs` | Building the sheet: one function per section, after the originals' section emitters (addresses in each function's comment). |
| `crates/cr-store/src/sheet/markdown.rs` | The Markdown export, which the app offers in place of the Expansion's RTF. |
| `crates/cr-store/src/sheet/tables.rs` | The ability tables the sheet prints, as the originals have them built in (Player's Handbook, Tables 1 to 6). |
| `crates/cr-store/src/sheet/write.rs` | The TXT and HTML exports, written exactly as the originals' writers write them (Expansion: TXT 0x6727d0, HTML 0x676360; Core Rules 2.0: HTML only). |
| `crates/cr-store/src/sheet.rs` | The character sheet: every value the originals' character sheet shows, in the sections and order their export writes them (emitter 0x5a2257 in the Expansion, 0x432e30 in Core Rules 2.0), the TXT and HTML exports made from it, and a Markdown export the app adds in place of the Expansion's RTF. |
| `crates/cr-store/src/skills/wild.rs` | The Wild Talents dialog's Test for Wild Talents, Roll for Wild Talents and Add (IDD 358), as Update Character, New Character and Enter Character offer them (Skills & Powers, chapter 9). |
| `crates/cr-store/src/skills.rs` | The Skills page of the Expansion's Update Character: the Rogue Skills, Psionics, Wild Talents and Psionic Attacks and Defenses dialogs. |
| `crates/cr-store/src/summary.rs` | What a right-click on a record shows in place of help, for the kinds the original summarizes (the list-box handler 0x4B3B22): a box of text for a character, an NPC or a trap, and a printable page for an encounter, an encounter template, a saved treasure bundle or a monster of the user database; and the pages View and Print show. |
| `crates/cr-store/src/tables/code.rs` | The tables the originals work out in their own code rather than from a table file (the helpers of 0x50c88e and 0x51d5fd), and the dice text of the Roll Results dialog (0x519d97 and 0x52bf8d). |
| `crates/cr-store/src/tables/data.rs` | The Table Rolls list and what each table does, from the originals' code (Expansion addresses): the list per book (0x52e86d and the launchers 0x52f620), the per-table code of the Roll Results dialog (0x50c88e, 0x51d5fd) and the id to file map (0x534d15). |
| `crates/cr-store/src/tables/program.rs` | The text the originals print from their own code (column headings, the rows and footnotes of the tables they work out themselves, the options of the parameter dialogs). |
| `crates/cr-store/src/tables/strings.rs` | Where the text the Table Rolls print from the originals' own code sits in each program: (Tsrp3.exe, Evermore.exe) virtual addresses of NUL-terminated strings, 0 when a program does not have one. |
| `crates/cr-store/src/tables/tests.rs` | Tests of the table rolls, on made-up table files and a test program whose texts are their addresses in angle brackets. |
| `crates/cr-store/src/tables.rs` | Table Rolls (DM Tool Kit): rolls on the tables of `Tables/*.TBL` as the originals' Roll Results dialog does. |
| `crates/cr-store/src/treasure/edit.rs` | Editing a bundle as the Treasure Bundle Editor does (IDD 290, `TreasureRollerEditorDlg`, 0x543790): the Encounter dialog's Items… button opens it on the encounter's items, the roller on its treasure. |
| `crates/cr-store/src/treasure/intelligent.rs` | Intelligent weapons (Expansion 0x546b4b, 2.0 0x5ce120): the lines the roller adds to a weapon's contents. |
| `crates/cr-store/src/treasure/letters.rs` | Treasure letters: the 26 counts the roller takes, and a monster's treasure as the Monster screen shows it ("S, T (H)"). |
| `crates/cr-store/src/treasure.rs` | The treasure generator of the DM Toolkit (Treasure menu): treasure types A to Z, rolls on the treasure tables of `UserDbas/Treasure.dat`, intelligent weapons and spell scrolls, the Calculate summary, and the saved bundles of `UserDbas/TreaBunU.dat`. |
| `crates/cr-store/src/userdb/allowed.rs` | Allowed Classes (IDD 189, Expansion only): the classes and multi-class combinations each race may take, with a level limit, in `UserDbas/AllowedU.dat`. |
| `crates/cr-store/src/userdb/classes/levels.rs` | What Level Details (IDD 335) edits for one level at a time beyond its numbers: the free spells (IDD 144) with the Free Spell Summary, the NWPs granted and modified at a level (IDD 172), the class ability a level grants (the Add/Remove dialog, 0x6f26d1), and Auto Fill (IDD 224), which copies Level Details or More from another class. |
| `crates/cr-store/src/userdb/classes/pages.rs` | The class editor IDD 192 and the dialogs its buttons open, described by the offsets of `CClassOb` their accessors read and write: the group pages (133 to 137), Ability Scores (158), Alignment (255), Weapons (159), Armor (168), Major and Minor Spheres and the More page's Abilities and Schools (338), Magical Items, Required and Bonus NWPs (178), Crossover Penalty (152), Class Abilities (207), More (336) with Reminders (175), Limit Spells and Kits, Non-standard Bonuses (244), Levels (335) with its Ability Score bonus (221), and Description. |
| `crates/cr-store/src/userdb/classes.rs` | Custom Classes (`UserDbas/ClassU.dat`, Expansion only): IDD 191 "Classes" and the IDD 192 class editor with its group, ability score, alignment and description pages; and the class names, identifiers and groups the other editors need. |
| `crates/cr-store/src/userdb/monsters.rs` | Monsters and monster types (`UserDbas/MonsterU.dat`, `UserDbas/MonTypeU.dat`): the Monsters book (IDD 261), the type editor (IDD 294) and the monster editor (IDD 263) with its sub-dialogs. |
| `crates/cr-store/src/userdb/parts/kit.rs` | The Expansion's kit editor: IDD 194 "Character Kits" and the dialogs its buttons open (195, 181, 198, 201, 212, 218, 219, 230 to 234, 238 to 243), described by the offsets of `CPartKitOb` they read and write. |
| `crates/cr-store/src/userdb/parts/pages.rs` | The part editor's pages (IDD 155 and its property pages), described by the offsets the original dialogs read and write (`+0x27c`). |
| `crates/cr-store/src/userdb/parts.rs` | Custom Data (`UserDbas/PartsU.dat`): IDD 139 "Parts", the generic part editor IDD 155 and its property pages. |
| `crates/cr-store/src/userdb/powers.rs` | Custom Powers (`UserDbas/PsionicU.dat`): IDD 344 "Psionic Powers List" and IDD 346 "Psionic Power Information". |
| `crates/cr-store/src/userdb/program.rs` | Lists the originals build into their document object (the Tsrp3 constructor at 0x677978, Evermore's around 0x55b000): historical settings, equipment categories, school schemes, spheres, NWP groups, sub-abilities, social classes, armor types, damage types and the broad and tight weapon groups. |
| `crates/cr-store/src/userdb/races.rs` | Custom Races (`UserDbas/RaceU.dat`): IDD 141 "Races", the IDD 142 race editor and its sub-dialogs, used for subraces too. |
| `crates/cr-store/src/userdb/slots.rs` | Members of the parts, kits and classes by their offset in the originals' objects, the numbers the dialogs' accessors use (`+0x5d4`). |
| `crates/cr-store/src/userdb/spells.rs` | Custom Spells (`UserDbas/SpellsU.dat`): IDD 208 "Spells" and the IDD 169 editor. |
| `crates/cr-store/src/userdb/tables.rs` | Treasure tables (`UserDbas/Treasure.dat`): IDD 257 "Treasure Tables", the IDD 258 editor and the IDD 262 entry details. |
| `crates/cr-store/src/userdb/templates.rs` | Encounter templates (`Database/EncPlat.dat`, `UserDbas/EncPlatU.dat`): the Encounter Template dialog (IDD 289) and the dialogs its buttons open, which edit the template's monster, NPC and item lines, its traps, its lair treasure and its 2-20 table information. |
| `crates/cr-store/src/userdb/traps.rs` | Traps (`UserDbas/TrapsU.dat`): IDD 295 "Traps" and IDD 296 "Trap Detail", seven strings of at most 50 characters. |
| `crates/cr-store/src/userdb.rs` | The user databases ("Custom" data): records the user adds next to the standard ones, in `UserDbas/*U.dat`. |
| `crates/cr-store/tests/abilities.rs` | Update Character's Race Abilities and Class Abilities pages against the original, with `CORERULES_DIR` (an Expansion installation) for the races, classes and parts. |
| `crates/cr-store/tests/advance.rs` | Advancement checked against characters the original programs levelled up. |
| `crates/cr-store/tests/books.rs` | The books and the Table Rolls of a real installation (`CORERULES_DIR`); without it the tests pass without checking. |
| `crates/cr-store/tests/catalog.rs` | Builds the catalog of a real installation (`CORERULES_DIR`, see `cr-formats/tests/installation.rs`); without it the test passes without checking. |
| `crates/cr-store/tests/combat.rs` | Update Character's Weapon Proficiencies page, its dialogs, and the traits and disadvantages of the Nonweapon Proficiencies page against the original, with `CORERULES_DIR` (an Expansion installation) for the classes and parts. |
| `crates/cr-store/tests/common/mod.rs` | What the integration tests share. |
| `crates/cr-store/tests/convert.rs` | Convert to NPC and Convert to Character against the original. |
| `crates/cr-store/tests/create_points.rs` | What the race decides in New Character (Skills & Powers racial points, a point to any ability, the random name), with `CORERULES_DIR` (an Expansion installation). |
| `crates/cr-store/tests/encounter.rs` | The encounter generator. |
| `crates/cr-store/tests/export.rs` | Export, Import and package editing against the originals' own results. |
| `crates/cr-store/tests/help.rs` | The installation's WinHelp files, with `CORERULES_DIR` (an Expansion installation): every one reads, and every topic its contents file lists is found. |
| `crates/cr-store/tests/kits.rs` | What a kit does on the Name page of New Character, with `CORERULES_DIR` (an Expansion installation). |
| `crates/cr-store/tests/learn.rs` | Learning spells against the installation `CORERULES_DIR` points at; without it the test passes without checking. |
| `crates/cr-store/tests/new_character.rs` | New Character with the user's own races, and a new psionicist's powers, with `CORERULES_DIR` (an Expansion installation) on a scratch copy of its `UserDbas` and `Chars`. |
| `crates/cr-store/tests/npc.rs` | The NPC generator against the original's saved NPCs. |
| `crates/cr-store/tests/party.rs` | Parties and deleting characters against the originals' own results. |
| `crates/cr-store/tests/proficiencies.rs` | Update Character's Nonweapon Proficiencies page, with `CORERULES_DIR` (an Expansion installation). |
| `crates/cr-store/tests/sheet.rs` | Character sheet exports against the originals' (golden vectors outside the repository). |
| `crates/cr-store/tests/sheet_options.rs` | Saving the Character Sheet Options on a copy of an installation. |
| `crates/cr-store/tests/skills.rs` | Update Character's Skills page (Rogue Skills, Psionics, Wild Talents and Psionic Attacks and Defenses) against the original, with `CORERULES_DIR` (an Expansion installation) for the classes and powers. |
| `crates/cr-store/tests/treasure.rs` | The treasure generator. |
| `crates/cr-store/tests/update.rs` | Update Character's Name page against the original. |
| `crates/cr-store/tests/userdb.rs` | The user-database editors against the originals' own files. |
| `crates/cr-store/tests/wild.rs` | Testing for and rolling wild talents against the installation `CORERULES_DIR` points at; without it the test passes without checking. |

## `crates/cr-win`

| File | What it is for |
| --- | --- |
| `crates/cr-win/build.rs` | Puts Microsoft.Web.WebView2.Core.dll next to the Windows app. |
| `crates/cr-win/package/make-msix.ps1` | Lays out the MSIX package of the Windows app from a release build (cargo build --release -p cr-win) and packs it with makeappx from the Windows SDK. |
| `crates/cr-win/src/app/allowed.rs` | Allowed Classes… on a race, on a page of the window: the classes and multi-classes of `cr_app::records::allowed`, the shipped ones as they are and the user's with a level limit and Remove, and the boxes that add a class or a multi-class. |
| `crates/cr-win/src/app/book.rs` | A book of the Books section on a page of the window, as the GNOME app's reader window shows it: the contents beside the text, find, zoom, and the reading position kept between sessions (`cr_app::books`). |
| `crates/cr-win/src/app/bundle.rs` | A treasure bundle as the roller and the Encounter page edit it: each item with Remove, Move Into and Edit Spells, the spells of a scroll with Remove and Copy To, the items an item holds under it, and the dialog the edit waits on, from the bundle editor of `cr_app::bundle`. |
| `crates/cr-win/src/app/create.rs` | New Character on a page of the window: the wizard of `cr_app::create`, one of its pages at a time, with Back and Next at the foot and its questions as dialogs. |
| `crates/cr-win/src/app/edit.rs` | Edit Character: the editor of `cr_app::editor` on a page of the window, its pages chosen above them, with Save and Cancel under them. |
| `crates/cr-win/src/app/encounter.rs` | Encounters on pages of the window: New Encounter's templates, the Encounter page of `cr_app::encounter` (monsters and NPCs with their numbers and hit points, treasure, items, traps, totals and the description), the 2-20 table editor, and Group Encounter's dialog. |
| `crates/cr-win/src/app/forms.rs` | The parts New Character's pages and the editor's draw alike: headings, number boxes, lists with Add and Remove, choices of one and check boxes. |
| `crates/cr-win/src/app/help.rs` | Help: the installation's WinHelp files on a page of the window. |
| `crates/cr-win/src/app/import.rs` | Import… and Import Core Rules 2.0…: the package chosen in the Open dialog (or opened from File Explorer), or what a Core Rules 2.0 installation hands over, each item taken or left as the GTK app's Import dialog has it; Name Conflict for the parts a standard part's name hides; and the report of the import. |
| `crates/cr-win/src/app/levels.rs` | A character's class levels on Windows: Enter Character's levels on its details page, with the hit point and PSP boxes that stand in for the rolls, and the Levels dialog with its Add Experience. |
| `crates/cr-win/src/app/library.rs` | The library: a section's entries with the search and filters on the left, the selected entry's details on the right and the commands above them, as Windows lays out a list with details. |
| `crates/cr-win/src/app/npc.rs` | New NPC and New NPC Group: the forms of `cr_app::npc` on a page of the window, with Create and Cancel under them. |
| `crates/cr-win/src/app/packages.rs` | Export…, New Package… and Edit Package…: the user's records and characters to take into a package, checked one by one, and the package editor, its items by category, each with the button that takes it out, and Add Items to put more in. |
| `crates/cr-win/src/app/parties.rs` | Manage Parties: the lists of `cr_app::parties` on a page of the window. |
| `crates/cr-win/src/app/portrait.rs` | Choose Portrait and Choose Picture: a character's portrait among the installation's, the race's own first; a monster type's or a race's picture; an item's icon, with a search over the items that have it; or none, or one made from a picture of the user's (BMP, JPEG, GIF or PNG), as the GNOME app's dialogs offer them. |
| `crates/cr-win/src/app/record.rs` | A record of the user databases on a page of the window: the editor of `cr_app::records::form`, its pages chosen above them, each field drawn as its kind asks, with Save and Cancel under them, and the dialogs some fields open: a group to choose from, a class level's free spells, NWPs or ability, and a monster attack. |
| `crates/cr-win/src/app/section_icons.rs` | The icons of the library's sections in the navigation, which Segoe Fluent Icons has nothing fitting for: drawings of Material Design Icons (Pictogrammers, Apache License 2.0, see `package/MaterialDesignIcons-LICENSE.txt`), scaled from their 24-pixel grid to the navigation's 16 pixels, as path data. |
| `crates/cr-win/src/app/settings.rs` | Settings, at the foot of the navigation: the interface language and the Core Rules Vs Player's Option message, as in the GTK app's Preferences, and About inside, as Windows 11 apps keep it, with what the GTK app's About window shows. |
| `crates/cr-win/src/app/sheet.rs` | A character's sheet, or the page of an encounter, encounter table, template, treasure table or saved treasure, shown as the GNOME app shows it: boxes stacked in columns. |
| `crates/cr-win/src/app/tables.rs` | Roll on a Table: the roller of `cr_app::tables` on a page of the window. |
| `crates/cr-win/src/app/templates.rs` | An encounter template of the user databases on a page of the window: the editor of `cr_app::records::templates`, its pages chosen as the record editor's are, a line's Properties in place of the page while they are open, and over them the pickers its Add buttons open and the numbers of a monster that comes with an item. |
| `crates/cr-win/src/app/treasure.rs` | Roll Treasure: the roller of `cr_app::treasure` on a page of the window. |
| `crates/cr-win/src/app/treasure_tables.rs` | A treasure table of the user databases on a page of the window: the editor of `cr_app::records::tables`, its name and entries, each with its roll range and weight, Add Entry under them, and an entry's details in place of the table while they are open, with "How many to remove?" over them. |
| `crates/cr-win/src/app/web.rs` | The WebView2 of a page, the help's or a book's: Reactor's reference to the control, and its CoreWebView2 once made. |
| `crates/cr-win/src/app.rs` | The window: a title bar over a NavigationView with the library's sections and Settings, as Windows 11 apps are laid out. |
| `crates/cr-win/src/html.rs` | Help topics as web pages, made by `cr_app::web::help`, and the `file:` URIs the WebView2 opens pages from. |
| `crates/cr-win/src/lib.rs` | What the Windows app does that is not Windows code, so that it builds and is tested on every system. |
| `crates/cr-win/src/main.rs` | Core Rules for Windows 11: a WinUI 3 interface, written with windows-reactor, over the same backend as the GNOME app (`cr-store`, `cr-formats` and `cr-i18n`). |
| `crates/cr-win/src/native/dialogs.rs` | The shell's Open dialog, for a package and for an installation's folder, and its Save dialog. |
| `crates/cr-win/src/native/keys.rs` | The keys the app acts on wherever the focus is in the window: F1, which opens the help of the page shown, as the original's screens do, and the book reader's, as the GNOME reader has them. windows-reactor's keyboard accelerators have no function keys and few letters, so a keyboard hook on the UI thread sees the key before the window does. |
| `crates/cr-win/src/native/mod.rs` | What the app asks of Windows directly, where windows-reactor has no control for it: the file dialogs, printing and the paper size, F1 and the reader's keys, the WebView2 of the help and the books, scrolling the book's contents, web pages and the clipboard. |
| `crates/cr-win/src/native/print.rs` | Printing the character sheet: the Windows print dialog, then the pages drawn with Direct2D and DirectWrite into a print job, laid out by `cr_app::pages` as the GNOME app lays them out. |
| `crates/cr-win/src/native/uia.rs` | Scrolls a list of the window to its selected item, through UI Automation, which windows-reactor's ListView has nothing for: the book's contents follow the text, and the library's list shows the entry selected. |
| `crates/cr-win/src/native/webview.rs` | The WebView2 the help shows its topics in and the Book page its book: the CoreWebView2 behind windows-reactor's control, which Reactor hands over as a COM object of its own windows-core, and the few calls the pages make on it. |
| `crates/cr-win/src/prefs.rs` | The app's own settings, in the same key file as the GTK app keeps (`[interface]`, `language`), here in `Core Rules\settings.ini` of the user's local application data, which an MSIX package keeps apart for the app. |
| `crates/cr-win/src/text.rs` | Texts as the Windows interface shows them. |
| `crates/cr-win/src/ui.rs` | The Windows 11 type ramp and cards the pages are made of. |

## `macos`

| File | What it is for |
| --- | --- |
| `macos/CoreRules/About.swift` | About Core Rules (Core Rules › About Core Rules): the app, its version and what it is, then What's New, Credits, Legal and Troubleshooting, as the GNOME app's About window and the Windows app's About have them. |
| `macos/CoreRules/Action.swift` | The app's actions, as `cr_app::action` names them for every interface. |
| `macos/CoreRules/Addons.swift` | Import Add-ons…: what a folder of add-ons holds, in a sheet over the main window, and Import to bring it all in at once. |
| `macos/CoreRules/Book.swift` | A rule book of the Books section in a window of its own, as the GNOME app's reader shows it: the contents in the sidebar beside the text, Find with its matches, zoom, and the place the reader left kept between sessions. |
| `macos/CoreRules/ContentView.swift` | The main window: the library's sections, the entries of the section chosen with the search and filters, and the details of the entry chosen, in the three columns the GNOME and Windows apps have. |
| `macos/CoreRules/CoreRulesApp.swift` | Core Rules for macOS: the app, its main window, its menus and its Settings window. |
| `macos/CoreRules/Edit.swift` | Edit Character, in a sheet over the main window. |
| `macos/CoreRules/Encounter.swift` | Encounters, in a window of their own: New Encounter's templates, then the Encounter page of `cr_app::encounter` described as a form through the bridge, with the dialogs its edits wait on. |
| `macos/CoreRules/FormView.swift` | A page of a form as the bridge describes it (`cr-mac-ffi`'s form.rs): groups of rows in a grouped Form, each control saying what it was changed to by its number. |
| `macos/CoreRules/Help.swift` | Help, in a window of its own: the book chosen, its contents or what a search finds in the sidebar, and the topic in a web view with its links and popups, with Back and Print, as the other apps' help pages have them. |
| `macos/CoreRules/Import.swift` | Import…: a package's records and characters, to take or leave, in a sheet over the main window. |
| `macos/CoreRules/Model.swift` | The main window's state: the installation opened, the section and entry in view with the search and filters, and the sheets and alerts over it. |
| `macos/CoreRules/Npc.swift` | New NPC and New NPC Group, in a sheet over the main window. |
| `macos/CoreRules/Packages.swift` | Export…, New Package… and Edit Package…, in sheets over the main window: the user's records and characters to take into a package, and the package editor with its items by category, Add Items and Save. |
| `macos/CoreRules/Parties.swift` | Manage Parties, in a sheet over the main window: the lists of `cr_app::parties` described as a form through the bridge, with Group Encounter's dialog and Delete Members. |
| `macos/CoreRules/Prefs.swift` | What the app keeps between runs, in its user defaults (`io.github.brahm.CoreRules`), as the GNOME app keeps it in GSettings and the Windows app in its settings file. |
| `macos/CoreRules/Print.swift` | Prints a character's sheet: the PDF cr-app draws, which Save as PDF… writes too, through the system's print panel. |
| `macos/CoreRules/Record.swift` | A record of the user databases, edited in a sheet over the main window: the editor of `cr_app::records::form` through the bridge, its pages chosen above them, each described as a form, with the dialogs its fields open, its questions, Choose Picture, and Save. |
| `macos/CoreRules/SectionIcon.swift` | The icons of the library's sections in the sidebar, by the sections' ids in `cr_store::catalog`: SF Symbols, and the sword the GNOME and Windows apps draw for the weapons, which SF Symbols lacks. |
| `macos/CoreRules/SettingsView.swift` | Settings (Core Rules › Settings…): the interface language, New Character's message and where the data is, as the other apps' settings have them. |
| `macos/CoreRules/Sheet.swift` | A character's sheet, or the page of an encounter, table, template or treasure, in a window of its own: the PDF `cr-app` draws for printing, shown as Preview shows a document, with Print, Save as PDF, the exports and Character Sheet Options. |
| `macos/CoreRules/Tables.swift` | Roll on a Table, in a window of its own: a book and one of its tables, the table's options, and the results of the roll, from `cr_app::tables` through the bridge. |
| `macos/CoreRules/Text.swift` | The interface's texts, translated by the Rust catalogs as the other apps' are. |
| `macos/CoreRules/Treasure.swift` | Roll Treasure, in a window of its own: the roller of `cr_app::treasure` described as a form through the bridge, with the dialogs its edits and Save wait on. |
| `macos/CoreRules/Wizard.swift` | New Character and Enter Character, in a sheet over the main window. |
| `macos/Smoke/main.swift` | Calls the Rust backend from Swift through the bridge, as the Mac app will: CI builds it with the generated bindings and runs it, so a bridge that does not build, link or answer fails before any screen uses it. |
| `macos/scripts/make-app.sh` | Builds the Mac app, Core Rules.app, from the bridge (make-bindings.sh first, with the same PROFILE) and the SwiftUI sources in CoreRules/, and packs it in target/macos/CoreRules-<version>-arm64.dmg. |
| `macos/scripts/make-bindings.sh` | Builds the Mac app's bridge (crates/cr-mac-ffi) and writes its Swift side with UniFFI into target/swift: cr_mac_ffi.swift, the C header and the module map. |
| `macos/scripts/smoke-test.sh` | Builds macos/Smoke against the bridge's Swift bindings and static library (make-bindings.sh first) and runs it. macOS only. |

## `scripts`

| File | What it is for |
| --- | --- |
| `scripts/brain.py` | Finds, indexes and checks what the project knows: the Second Brain of docs/brain. |
| `scripts/check-all.sh` | Runs every check of the CI on the working tree, in the same order, and stops at the first that fails. |
| `scripts/check-backlog.py` | Checks docs/backlog/deferred.tsv, the register of what was left undone. |
| `scripts/check-docs.py` | Checks that the pages of the project still agree with each other. |
| `scripts/check-evidence.py` | Checks that every item done in the inventory points to its evidence. |
| `scripts/check-prose.py` | Checks that the prose of the project does not read as machine-written. |
| `scripts/code-graph.sh` | The code graph of the project, optional: a map of the code (functions, classes, who calls what) built by Graphify (https://github.com/Graphify-Labs/graphify, Apache-2.0), so that an agent asks the graph instead of reading files one by one. |
| `scripts/code-map.py` | Writes docs/code-map.md, the map of every source file, from the files' own headers. |
| `scripts/dashboard.py` | Builds the dashboard of the project from files of the repository. |
| `scripts/kit.py` | The one entry to the scripts of the kit, and the commands that write the registers. |
| `scripts/ponytail.py` | The ponytail way of working, made automatic: its rules for subagents and the ledger of deliberate shortcuts. |
| `scripts/project-checks.sh` | The checks of this project's language: format, lint, tests, and the documentation with warnings as errors, one step each. scripts/check-all.sh runs them first, and .github/workflows/project.yml runs them in CI. |
| `scripts/records.py` | Builds HISTORY.md and the timeline of the project log from the commits of main. |
| `scripts/review-report.py` | Turns the result of the automatic review of a pull request into its comment. |
| `scripts/review.py` | The deterministic half of the code review: what to review, by which rules, and its record. |
| `scripts/security.py` | The register of security audits and findings, docs/security. |
| `scripts/sessions.py` | Records how the coding agent worked in each session, for the dashboard. |
| `scripts/setup-github.sh` | Turns on, for this project's GitHub repository, what the automatic review needs (docs/kit.md, "The automatic review"), so that nobody has to click through the settings: |
| `scripts/status.py` | Says where the project stands, in a few lines, for an agent starting a session. |
| `scripts/update-kit.py` | Brings a newer version of the kit into this project, merging what the project fitted. |

## `packaging`

| File | What it is for |
| --- | --- |
| `packaging/appimage/build-in-sdk.sh` | Builds the AppImage against the GNOME 51 platform: the app is compiled in the org.gnome.Sdk//51 sandbox and build.sh bundles that SDK's GTK 4, libadwaita and the rest of the GNOME stack, so the AppImage carries the same libraries as the Flatpak. |
| `packaging/appimage/build.sh` | Builds dist/CoreRules-VERSION-ARCH.AppImage from target/release with linuxdeploy and its GTK plugin, which bundle GTK 4, libadwaita and their data from the system it runs on. |
| `packaging/arch/PKGBUILD` | Builds Core Rules for Arch Linux and the distributions built on it (CachyOS, Omarchy, Manjaro, EndeavourOS). packaging/arch/build.sh sets pkgver and _tag from the release and builds from the checkout; on its own, makepkg fetches the release's source from GitHub. |
| `packaging/arch/build.sh` | Builds dist/corerules-VERSION-1-ARCH.pkg.tar.zst and dist/PKGBUILD from the checkout. |
| `packaging/deb/build.sh` | Builds dist/corerules_VERSION_ARCH.deb from target/release. |
| `packaging/flatpak/repo.sh` | Turns a release's .flatpak into the website's Flatpak repository, so the app can be installed and updated with flatpak. |
| `packaging/install.sh` | Installs the built binaries and desktop data into a staging tree. |
| `packaging/rpm/build.sh` | Builds dist/corerules-VERSION-1.fcNN.ARCH.rpm. |
| `packaging/rpm/corerules.spec` | Built on Fedora 44 so the package installs there and on newer releases. |
| `packaging/smoke-test.sh` | Starts the app on a virtual display once for each interface language and checks that it keeps running, loads its icons and shows its texts in that language. |

## `addons/tools`

| File | What it is for |
| --- | --- |
| `addons/tools/addons_zip.py` | Builds the add-ons' zip, CoreRules-Community-Addons-VERSION.zip: the validated add-ons as files that Core Rules' Import Add-ons reads from a folder. |
| `addons/tools/extras_bundle.py` | Builds addons/Comunidade-extras.xz: the add-ons' pictures and texts, and what each add-on folder brought. |
| `addons/tools/pictures_manifest.py` | Chooses where each add-on picture goes. |

## `site`

| File | What it is for |
| --- | --- |
| `site/build.py` | Builds the Core Rules landing page into an output folder. |
| `site/main.js` | Opens a screenshot in a viewer instead of leaving the page. |
