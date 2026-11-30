<!--
  SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
  SPDX-License-Identifier: MPL-2.0
-->

# Lampadion terms and concepts

This document describes what the main words mean in the project: in the documentation, in the interface and in the code. It exists so that everyone (contributors, mod authors, translators) calls the same things by the same names.

## How to read this document

- The English term comes first; the name used in data and code, where it differs or exists, is given in parentheses.
- Words written in `this style` are identifiers from data or code.
- “Not to be confused” marks pairs of concepts that are often mixed up.

## Contents

- [Lampadion terms and concepts](#lampadion-terms-and-concepts)
  - [How to read this document](#how-to-read-this-document)
  - [Contents](#contents)
  - [1. Overview](#1-overview)
  - [2. Interface and code names](#2-interface-and-code-names)
  - [3. The application and its parts](#3-the-application-and-its-parts)
  - [4. Unicode](#4-unicode)
  - [5. Keyboard](#5-keyboard)
  - [6. Input methods](#6-input-methods)
    - [Binding](#binding)
    - [Forge](#forge)
    - [IME-like modes](#ime-like-modes)
    - [Domain](#domain)
  - [7. Character database](#7-character-database)
    - [Entries](#entries)
    - [Identifiers](#identifiers)
    - [Entry properties](#entry-properties)
    - [Entry generators](#entry-generators)
  - [8. Extensibility and user data](#8-extensibility-and-user-data)
  - [9. Platform](#9-platform)
  - [10. Not to be confused](#10-not-to-be-confused)

---

## 1. Overview

**Lampadion** is a cross-platform (Windows, Linux) layer for extended Unicode input. It sits between the keyboard and the application the user is typing into, and turns ordinary keystrokes into the characters they need: diacritics, phonetic symbols, historical scripts, mathematical alphabets and much more.

Lampadion is **not** just a character catalog, just a set of hotkeys, or a clone of the Compose key. It is a system of several input methods working on top of a shared character database:

```mermaid
flowchart LR
    KEY(["Physical key<br/>+ modifiers"]):::io
    LAY["Active layout<br/>and set (Latin, Cyrillic…)"]:::platform
    BIND["Binding<br/>one keypress → character"]:::core
    FORGE["Forge (Compose)<br/>recipe → character"]:::core
    IME["IME-like mode<br/>decision after every keystroke"]:::core
    DB[("Character database")]:::data
    OUT(["Character or sequence<br/>in the application"]):::io

    KEY --> LAY
    LAY --> BIND & FORGE & IME
    BIND & FORGE & IME <--> DB
    BIND & FORGE & IME --> OUT

    classDef platform fill:#dbeafe,stroke:#3b82f6,color:#1e3a8a
    classDef core fill:#fef3c7,stroke:#e2b041,color:#78350f
    classDef data fill:#dcfce7,stroke:#16a34a,color:#14532d
    classDef io fill:#f3f4f6,stroke:#6b7280,color:#111827
```

The graphical interface sits *on top of* this system. It is used for browsing, searching and configuring, but it is not the core of the project.

---

## 2. Interface and code names

Some concepts have two names. The **interface name** is what users see: it is shorter and easier to grasp than a neutral technical term. The **code name** is used in code and data.

| Interface name | Code name  |
| -------------- | ---------- |
| Recipe         | `Sequence` |
| Forge          | `Compose`  |

---

## 3. The application and its parts

**Core**
: Logic that does not depend on the operating system: the character model, recipe and mode processing, the database.

**Host** (`lampadion-host`)
: The process that holds all application logic. It receives input, applies bindings, recipes and modes, and passes data to the GUI for display.

**GUI** (`lampadion-gui`)
: The Dioxus Desktop interface. Draws the main window and the auxiliary ones: the mode selector, the input hint (IME/Compose), and so on. Contains no input logic.

**Launcher** (`lampadion-launcher`)
: The entry point. Starts the host and the GUI.

**Website** (`lampadion-website`)
: A presentation website. Not part of the application.

**Platform backend**
: Code that isolates everything that works differently on Windows and Linux: global keyboard hooks, text injection, layout detection, keycode mapping, IME. The core accesses it only through abstractions. See [Platform](#9-platform).

**Data** (`data/*.ron`)
: Everything extensible is stored in external files and read at runtime: characters, bindings, layouts, modes. The format is RON (Rusty Object Notation).

**Localization** (l10n, `locale/*.ftl`)
: Interface texts and localized names in Fluent format. Stored per language (`ISO 639` / `ISO 3166`).

**Scripting**
: Mods are written in Rune. See [Extensibility](#8-extensibility-and-user-data).

---

## 4. Unicode

**Code point**
: A number in the Unicode range (`U+0000`…`U+10FFFF`). In the database the numeric code stays directly accessible, rather than only a ready-made UTF-8 character.

**Scalar value**
: A code point that is not a surrogate. It is the one that can be represented as a Rust `char`.

**Code point sequence**
: Several code points that produce one visible character: a base character + a combining mark, ZWJ sequences, variation selectors, pairs of regional indicators, Unicode tags.

**Grapheme cluster**
: What the user perceives as one character. It may consist of several code points. This is the unit user input works with; `char` is not.

**Combining mark**
: A mark that attaches to the preceding character, for example the acute accent `U+0301`. Basic diacritics are stored in the database as separate entries.

**Precomposed character**
: A ready-made single character into which, by Unicode rules, a base character with a combining mark collapses: `A` + acute → `Á`. If there is no precomposed form, the combining sequence is kept as is.

**Normalization** (NFC / NFD)
: Bringing a sequence to a standard form. NFC collapses into a precomposed character, NFD decomposes into a base and marks. This is part of data processing, not a visual effect. The result depends on the version of the Unicode tables.

**ICU**
: The source of Unicode facts. Official names, categories, scripts, blocks and the version in which a character appeared are **not duplicated** in the database: the GUI and search ask ICU for them.

**Value**
: The result of an entry. It is not a `char` but a type with several forms: a single character (`Cp`), a sequence (`Seq`) or an arbitrary string (`RawTxt`).

**Representation** (`repr`)
: Another way of writing the same character that is not in ICU: an HTML entity (`&Abreve;`), a numeric reference (`&#258;`), a LaTeX command (`\breve{A}`). In Lampadion a character is data with several representations, not just a `char`.

**Variation** (glyph variation)
: A variant of a base character related to it and defined by Unicode: for `A` these are `ᴬ`, `𝐀`, `𝔄`, `Ａ`, `Ⓐ`, `🅰` and so on. Separate kinds: Regional Indicator Symbols and Unicode Tags. More in the [character database](#7-character-database).

---

## 5. Keyboard

Lampadion distinguishes several levels that are easy to confuse. The path from the hand to the character looks like this:

```
physical key → keycode → (system layout) → logical key identifier → character
```

**Physical key**
: A specific button on the keyboard, regardless of what is printed on it.

**Keycode** (scancode / keycode)
: The number the OS uses to identify a physical key. Code tables differ between Windows and Linux, so the mapping is isolated in the platform backend.

**Modifier**
: A key that changes the meaning of other keys. **Left and right variants are considered different:** `RAlt + A` and `LAlt + A` are different events, as are `LCtrl + LAlt + A`. Combinations of several modifiers are allowed.

| Modifier                 | Left          | Right          |
| ------------------------ | ------------- | -------------- |
| Shift                    | `LeftShift`   | `RightShift`   |
| Control                  | `LeftControl` | `RightControl` |
| Alt                      | `LeftAlt`     | `RightAlt`     |
| Super (Win / Cmd / Meta) | `LeftSuper`   | `RightSuper`   |

**Lock state**
: Toggle keys are distinguished by their on / off state:

| Toggle key | States   |
| ---------- | -------- |
| CapsLock   | On / Off |
| NumLock    | On / Off |
| ScrollLock | On / Off |

**System layout**
: The layout selected in the OS. It determines which character the application receives on an ordinary keypress.

**Active layout**
: The layout in effect at the moment. It can change while the program is running, and Lampadion must notice this.

**Layout set**
: A family of layouts by script: `Latin`, `Cyrillic`, `Hellenic`, and others. Bindings belong to a set: the same gesture gives a different result in different sets (`RAlt + A` → `Ă` in Latin and `RAlt + Ф` → `Ѳ` in Cyrillic). This is the basis of **multilayer bindings**.

**Layout**
: A specific arrangement of characters on the keys (QWERTY, ЙЦУКЕН). Not to be confused with a set: a set groups layouts of the same script, while a layout is a single scheme.

**Logical key identifier**
: An identifier of a key *within a set*: “the `A` key of the Latin set”, “the `Ф` key of the Cyrillic set”. It links the physical key, the layout and the result.

**Simulated layout** (`data/simulated_layout/`)
: Lampadion’s own layout, separate from the system one: QWERTY, AZERTY, Dvorak, Colemak, ЙЦУКЕН, Diktor and others. Built-in ones may be adapted and need not copy the originals exactly. User-defined layouts are supported.

**Gesture**
: A single keypress or a combination of keypresses (key + modifiers). A binding maps a result to a gesture.

---

## 6. Input methods

Lampadion has three mechanisms for producing a character. They differ in **what** is matched and **when** the decision is made.

### Binding

**Binding** (`Bind`)
: Maps a single keypress or combination (key + any modifiers, with left and right distinguished) to a specific character. The decision is made immediately, from one gesture. Each binding has its own `id`, so it can be overridden by a separate bindings file. In such a file `target_entry` must be specified; inside an entry the target is inferred.

**Binding mode** (`Mode(...)`)
: A group of bindings in an entry that determines when they are in effect:

| Mode                 | When it is active                                                            |
| -------------------- | ---------------------------------------------------------------------------- |
| `Mode(Default, …)`   | Always; no switching required.                                               |
| `Mode(Domain(…), …)` | While the corresponding domain is enabled (for example, Germanic runes).     |
| `Mode(IME(…), …)`    | While the corresponding IME mode is enabled (for example, Vietnamese or Pinyin). |

### Forge

**Forge** (`Compose`)
: An additional input mode in which one sequence of characters is turned into another character or sequence. It exists because the keyboard does not have enough keys to reach most characters. Forge is only one of the mechanisms, not the whole system.

**Recipe** (`Sequence`)
: A sequence of characters that Forge processes to obtain another character or another sequence. Examples: `AE` → `Æ`, `OE` → `Œ`, `TH` → `Þ`, `ІѦ` → `Ѩ`. A recipe can refer to other entries, so “`A` + a combining acute” is written as a reference rather than a literal. A recipe is matched against the whole sequence rather than taken from a flat hotkey table. User-defined recipes are supported. The entry specifies what to type and what to show in the GUI (`shown_sequence`).

**Sequence buffer**
: The accumulated characters that have not yet turned into a result.

**Recipe lookup**
: After each character there are three possible outcomes:

| Outcome                          | What happens                                  |
| -------------------------------- | --------------------------------------------- |
| Full match                       | The result is output (`A`, `E` → `Æ`).        |
| Prefix of a longer recipe        | The system waits for the next character.      |
| No match                         | The sequence is cancelled.                    |

**Recipe processing mode**
: Matching rules: letter case, character order and special cases (for example, for Vietnamese or Pinyin). Not yet fully described.

### IME-like modes

**IME-like mode** (`IME`)
: An input mode in which the same keys mean different things depending on what has already been typed. The mode tracks the current syllable or word and **rewrites it** as new keystrokes arrive, replacing the previously output text. The decision is made after *every* keystroke, not after a full match as in Forge. Example in the Telex scheme: `a` `a` → `â`, `a` `s` → `á`.

Models: Vietnamese Telex/VNI. Modes are planned for Vietnamese, Hanyu Pinyin, Jarai and the romanizations of other Chinese varieties (Pe̍h-ōe-jī, Pha̍k-fa-sṳ, etc.).

**System IME** (text services)
: OS mechanisms for text input (Text Services Framework, IBus, Fcitx, and so on). This is a separate area that Lampadion may use at the platform backend level.

### Domain

**Domain** (input domain)
: A named, switchable set of bindings and/or an IME component that defines an input layout for a writing system or a set of characters. Examples: the [International Phonetic Alphabet](https://en.wikipedia.org/wiki/International_Phonetic_Alphabet), [I Ching](https://en.wikipedia.org/wiki/I_Ching) and [Taixuanjing](https://en.wikipedia.org/wiki/Taixuanjing) *lines*, mathematics (character sets), [Germanic runes](https://en.wikipedia.org/wiki/Runes), [Glagolitic](https://en.wikipedia.org/wiki/Glagolitic_script), [Gothic](https://en.wikipedia.org/wiki/Gothic_alphabet), the [Cypriot syllabary](https://en.wikipedia.org/wiki/Cypriot_syllabary) (writing systems). A domain’s bindings live in entries under `Mode(Domain(…), …)`, and the IME component under `Mode(IME(…), …)`. The architecture must allow new domains to be added **without changing the core**.

**Alternative input**
: A general name for the capabilities provided by enabling a domain: separate modes for writing systems and special character sets.

---

## 7. Character database

The database is described by RON files. One entry is one character together with everything that relates to it.

### Entries

**Entry**
: A declaration in a database file. There are three kinds:

| Kind              | What it is                                                                                                                      |
| ----------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `CharacterEntry`  | A single character.                                                                                                             |
| `CharactersEntry` | The same fields, but several code points (`codepoints`) and characters (`characters`) in one entry.                             |
| `TemplateEntry`   | Generates a family of entries from `id_template` and a list of `members`. Fields set at the root act as the base for every member. |

**Symbol** (resolved entry)
: A flat entry obtained after templates and references have been expanded. A declaration (`Entry`) and a resolved entry (`Symbol`) are different levels: the former lives in a file, the latter in memory.

**Member**
: An element of the `members` list in a template entry. States only how it differs from the others.

**Identifier template** (`id_template`)
: A template such as `ipa_n_let_tone_bar_{level}` from which each member’s `id` is built. `{name}` substitutes the member variable of the same name.

### Identifiers

**Identifier** (id)
: A unique name of an entry. The full form is `namespace:local_id` (for example, `diacritic:acute`). The full id is the storage key.

**Local id**
: The part of the id after `:`; this is what is written in the file.

**Namespace**
: The part of the id before the first `:`. Groups entries (`diacritic`, `latin`, `ipa`) and prevents conflicts. Mods live in their own namespaces and do not collide with the base data. The characters `:` and `+` are forbidden in hand-written ids.

**Reference** (`${id}`)
: Substitution of another entry’s value into a recipe or another field. Within its own namespace the namespace may be omitted; entries of another namespace are referenced by full id.

### Entry properties

**Collection**
: A logical group of characters (for example, `Diacritic`). Not to be confused with an interface tab.

**Display group** and **tab**
: Determine where an entry is shown in the GUI: a pair “tab, group in the list”. The tab itself knows which property to read.

**Variation** (`variation_of`) and **hidden entry** (`hidden`)
: `variation_of` marks an entry as a variant of another one. `hidden` removes an entry from the main GUI lists (this is how variations are usually hidden).

**Phantom** (`phantoms`)
: A duplicate of an entry under a different `id` and with different parameters. Example: a dedicated entry for an IPA character inside the IPA domain.

**Tag**
: An additional search token. For most characters tags are not written by hand but created by general rules at initialization.

**Search**
: Search by name, abbreviation, tag and code. Accepts full names and abbreviations: `latin small ligature turned oe with short stroke` or `oe tur str` → `ꭂ`.

**Composition**
: A description of a composite character: a base character and a set of combining marks. Makes it possible to search “all with a breve” from data rather than by parsing the id string.

### Entry generators

**Matrix**
: Generation of a grid of characters along axes (for example, letter × case) with a starting code point and a calculation rule.

**Referenced matrix**
: Automatic assembly of composite characters (base + diacritic) from references to already existing entries, with normalization and skipping of combinations for which there is no precomposed form.

**Value sequence** (`value_sequence`)
: A shorthand for members whose code points run consecutively: `start` and `step` are specified.

**Overrides**
: Exceptions for individual matrix cells where Unicode breaks regularity (for example, the italic `h` is `ℎ`).

---

## 8. Extensibility and user data

Everything that can be extended should be extensible by the user.

**Mod** (extension)
: An extension written in Rune. Lives in its own namespace and does not conflict with the base data. Through it, new collections, display groups and input sets are registered.

**Rune**
: The scripting language for mods.

**Profile** (`user/profile-<name>/`)
: A folder of user data. It contains:

| File or folder      | Contents                                                              |
| ------------------- | --------------------------------------------------------------------- |
| `bindings/`         | User-defined bindings; `default.ron` is always enabled.               |
| `compose/`          | User-defined recipes (`.ron`, `.XCompose`); `default.ron` is always enabled. |
| `simulated_layout/` | User-defined simulated layouts.                                       |
| `config.ron`        | Profile settings.                                                     |
| `favorite.ron`      | Favorite characters.                                                  |
| `extensions.ron`    | Enabled extensions.                                                   |

**User data**
: Custom bindings, recipes, layouts, modes and mods. They change the base data only through explicit overrides, not by editing other people’s entries.

---

## 9. Platform

**Global keyboard hook**
: Receiving keystrokes regardless of the active window. Not equal to an IME.

**Input injection**
: Sending the result to the active application.

**Layout detection**
: Finding out the active system layout and tracking its changes.

**Keycode mapping**
: Reducing system codes to a single internal form.

All four items (and IME) are implemented separately for Windows and Linux. What works through the Windows keyboard APIs cannot be assumed to work the same way on Linux. macOS is considered later.

---

## 10. Not to be confused

| Concept                | What it is                                                                         | How it differs                                                                                                        |
| ---------------------- | ---------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| **Binding**            | Gesture → character, decided immediately                                           | Recipe: a sequence of characters, decided by a match                                                                  |
| **Recipe**             | A sequence of characters for Forge                                                 | Binding: a keypress; a recipe is matched against **text** after the system layout                                     |
| **Forge**              | Full match of a sequence against a recipe                                          | IME mode: decision after every keystroke, with rewriting                                                              |
| **IME-like mode**      | A mode of interpreting typing inside Lampadion                                     | System IME: an OS mechanism                                                                                           |
| **IME** (in general)   | Processing of composed input                                                       | Hotkey hook: intercepting events. Interception, input generation, composition and OS text services are separate tasks |
| **Domain**             | A switchable set of bindings / IME component for a writing system or character set | Set: a family of layouts by script (Latin, Cyrillic)                                                                  |
| **Set**                | A family of layouts; determines the meaning of a logical key                       | Layout: a specific scheme (QWERTY, ЙЦУКЕН)                                                                            |
| **System layout**      | The layout in the OS                                                               | Simulated layout: Lampadion’s own scheme                                                                              |
| **Collection**         | A logical group of characters                                                      | Tab and group: a place in the GUI                                                                                     |
| **Variation**          | A related variant of a character                                                   | Phantom: a duplicate of an entry under a different id                                                                 |
| **Entry**              | A declaration in a file                                                            | Symbol: a resolved entry in memory                                                                                    |
| **Code point**         | A Unicode number                                                                   | Grapheme cluster: what the user sees                                                                                  |
