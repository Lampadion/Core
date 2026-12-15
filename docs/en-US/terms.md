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
  - [7. Character database and sets](#7-character-database-and-sets)
    - [Sets and entries](#sets-and-entries)
    - [Identifiers and schemas](#identifiers-and-schemas)
    - [Entry properties](#entry-properties)
    - [Relations](#relations)
    - [Group, matrix, and referenced generation](#group-matrix-and-referenced-generation)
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
    FORGE["Forge (Compose)<br/>sequence → character"]:::core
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

| Interface name | Code name |
| --- | --- |
| Recipe | `InputSequence` |
| Forge | `Compose` |

---

## 3. The application and its parts

**Core** (`lampadion-core`, `lampadion-model`, `lampadion-unicode`, etc.)
: Logic that does not depend on the operating system: the character model, sequence and mode processing, the database.

**Host** (`lampadion-host`)
: The process that holds all application logic. It receives input, applies bindings, sequences and modes, and passes data to the GUI for display.

**GUI** (`lampadion-gui`, `lampadion-ui`, `lampadion-styles`)
: The Dioxus Desktop interface and shared UI components styled with SCSS (`crates/lampadion-styles/styles/`). Draws the main window and the auxiliary ones: the mode selector, the input hint (IME/Compose), and so on. Contains no input logic.

**Launcher** (`lampadion-launcher`)
: The entry point. Starts the host and the GUI.

**Website** (`lampadion-propylaion`)
: A presentation website. Not part of the application.

**Platform backend**
: Code that isolates everything that works differently on Windows and Linux: global keyboard hooks, text injection, layout detection, keycode mapping, IME. The core accesses it only through abstractions. See [Platform](#9-platform).

**Data** (`lampadion-data`, `crates/lampadion-data/data/`)
: Character sets, entries, simulated layouts and bindings stored in RON (Rusty Object Notation) files (`application/` and `website/` subfolders) and compiled or loaded for the runtime.

**Localization** (`lampadion-l10n`, `.ftl`)
: Interface texts, patterns, declension terms and localized names in Fluent format.

**Scripting** (`lampadion-scripting`, `lampadion-extensions`)
: Mods and extensions are written in Rune. See [Extensibility and user data](#8-extensibility-and-user-data).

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
: The source of Unicode facts. Official names, categories, scripts, blocks, case mappings and the version in which a character appeared are **not duplicated** in the database: the GUI and search ask ICU for them.

**Value** (`value`)
: The actual content produced by an entry. It is not a `char`, but a typed expression supporting several forms:

- `Cp(0x0032)` — a single Unicode code point;
- `Chr('2')` — a single character, cast to `Cp(...)`;
- `Seq([...])` — a sequence of code points;
- `RawTxt("...")` — literal text without reference resolution;
- `RefTxt("...")` — text supporting `${namespace:identifier}` references to other entries alongside ordinary literal text.

**Representation** (`repr`)
: Another way of writing the same character that is not in ICU:

- `HtmlCharacterReference` (`Dec("&#8212;")`, `Hex("&#x2014;")`, `Named("&mdash;")`);
- `LaTeX` (`Math("...")`, `Text("...")`, with optional `packages`);
- `Typst` (`Typst("...")`, with optional `packages`);
- `MsWindowsAltCode` (`AltCode("0151")`, with `code_pages`).

Entries may also suppress inherited or generated representations via `options.suppress_repr`.

**Variation** (glyph variation)
: A variant of a base character in another Unicode presentation form (mathematical alphabets, circled, fullwidth, modifier letter, subscript, small capital, and so on). Modeled through a `VariationOf` relation rather than a separate metadata field. Substituting a variation at input time is performed by the input pipeline, which reads these relations. See [Relations](#relations).

---

## 5. Keyboard

Lampadion distinguishes several levels that are easy to confuse. The path from the hand to the character looks like this:

```text
physical key → keycode / USB HID usage → (system layout) → logical key identifier → character
```

**Physical key**
: A specific button on the keyboard, regardless of what is printed on it.

**Keycode and USB HID Usage ID** (`Hid(...)`)
: The number the OS uses to identify a physical key (WinAPI ScanCode, macOS CGKeyCode, Linux evdev), mapped internally to layout- and OS-independent USB HID Usage IDs (for example, `Key(Hid(0x04))` for the physical `A` key).

**Modifier** (`modifiers`)
: A key that changes the meaning of other keys. **Left and right variants are considered different:** `RightAlt + A` and `LeftAlt + A` are different events, as are `LeftControl + LeftAlt + A`. Side-agnostic modifiers (`Alt`, `Control`, `Shift`, `Super`) match either side, with lower priority than side-specific ones. `RightAlt` matches both `RAlt` and `AltGr` by default.

| Modifier | Left | Right | Either side |
| --- | --- | --- | --- |
| Shift | `LeftShift` | `RightShift` | `Shift` |
| Control | `LeftControl` | `RightControl` | `Control` |
| Alt | `LeftAlt` | `RightAlt` | `Alt` |
| Super (Win / Cmd / Meta) | `LeftSuper` | `RightSuper` | `Super` |

**Lock state** (`state`)
: Toggle keys can be required to be on or off in a binding:

| Toggle key | States |
| --- | --- |
| CapsLock | `CapsLock(true/false)` |
| NumLock | `NumLock(true/false)` |
| ScrollLock | `ScrollLock(true/false)` |

**System layout**
: The layout selected in the OS. It determines which character the application receives on an ordinary keypress.

**Active layout**
: The layout in effect at the moment. It can change while the program is running, and Lampadion tracks this.

**Layout set**
: A family of layouts by script: `Latin`, `Cyrillic`, `Hellenic`, and others. Bindings belong to a set (or `Common` for layout-independent keys like `Key(Common("F2"))`): the same physical gesture gives a different result in different sets (`RAlt + A` → `Ă` in Latin and `RAlt + Ф` → `Ѳ` in Cyrillic). This is the basis of **multilayer bindings**.

**Layout**
: A specific arrangement of characters on the keys (QWERTY, ЙЦУКЕН). Not to be confused with a layout set: a set groups layouts of the same script, while a layout is a single scheme.

**Logical key identifier** (`Key(...)`)
: An identifier of a key *within a layout set* (e.g. `Key(Latin("A"))`, `Key(Cyrillic("Ф"))`, `Key(Hellenic("Ω"))`), a layout-independent key (`Key(Common("F2"))`), or a physical USB HID key (`Key(Hid(0x04))`).

**Simulated layout**
: Lampadion’s own virtual layout, separate from the system one: QWERTY, AZERTY, Dvorak, Colemak, ЙЦУКЕН, Diktor and others. Built-in ones may be adapted and need not copy the originals exactly. User-defined layouts are supported.

**Gesture**
: A single keypress or a combination of keypresses (trigger key + modifiers + lock state). A binding maps a result to a gesture.

---

## 6. Input methods

Lampadion has three mechanisms for producing a character. They differ in **what** is matched and **when** the decision is made.

### Binding

**Binding** (`Bind`)
: Maps a trigger (`Key(...)` or, inside `IME` modes, an `InputSequence(...)`) together with optional `modifiers` and `state` requirements to a character entry. Each binding has its own `id` so it can be overridden in user files or extensions.

**Input mode** (`input` / `Mode(...)`)
: In `CharacterEntry`, all bindings and input sequences live inside `input` grouped by `Mode`:

| Mode | Contents and when it is active |
| --- | --- |
| `Mode(Default, …)` | `Bind` list; always active without switching modes (formerly “Fast Keys”). |
| `Mode(Domain("…"), …)` | `Bind` list; active while the named input domain is enabled. |
| `Mode(IME("…"), …)` | `Bind` list (with `Key` or `InputSequence` triggers); active while the IME mode is enabled. |
| `Mode(Compose, …)` | `InputSequence` list (with optional `force_suggest_at_end`); active in Compose/Forge mode. |

### Forge

**Forge** (`Compose`)
: An input mode in which a typed sequence of characters is turned into another character or sequence. It exists because the keyboard does not have enough keys to reach most characters. Forge is only one of the mechanisms, not the whole system.

**Recipe** (`InputSequence`)
: A sequence declaration inside `Mode(Compose, ...)` (or as a trigger in `Mode(IME("..."), ...)`). It defines:

- `id` — unique sequence identifier;
- `case` — how sequence casing follows the source entry (`Follow`, `PartialFollow(u8)`, `SelectiveFollow([u8])`, or `None`);
- `sequence` — the actual text typed (`RawTxt("...")` or `RefTxt("...")`);
- `display_sequence` — optional alternative representation shown in the GUI (for example, inserting a dotted circle `◌` so a combining mark renders separately).

**Sequence buffer**
: The accumulated characters that have not yet turned into a result.

**Sequence lookup**
: After each character there are three possible outcomes:

| Outcome | What happens |
| --- | --- |
| Full match | The result is output (`A`, `E` → `Æ`). |
| Prefix of a longer recipe | The system waits for the next character. |
| No match | The sequence is cancelled. |

### IME-like modes

**IME-like mode** (`IME`)
: An input mode in which the same keys mean different things depending on what has already been typed. The mode tracks the current syllable or word and **rewrites it** as new keystrokes arrive, replacing the previously output text. The decision is made after *every* keystroke, not after a full match as in Forge. Example in the Telex scheme: `a` `a` → `â`, `a` `s` → `á`.

Models: Vietnamese Telex/VNI. Modes are planned for Vietnamese, Hanyu Pinyin, Jarai and the romanizations of other Chinese varieties (Pe̍h-ōe-jī, Pha̍k-fa-sṳ, etc.).

**System IME** (text services)
: OS mechanisms for text input (Text Services Framework, IBus, Fcitx, and so on). This is a separate area that Lampadion may use at the platform backend level.

### Domain

**Domain** (`DomainEntry`, `Mode(Domain("..."), ...)`)
: A named, switchable input context defining bindings and/or an IME component for a writing system or a set of characters (e.g., IPA, Germanic runes, Glagolitic, Gothic, Cypriot syllabary, I Ching). A domain is declared as a separate entity (`DomainEntry`), not inside a `CharacterSet`. It can specify an icon (`logo`), preview text and a `target_layout_category` (`latin`, `cyrillic`, `hellenic`) so multiple domains on different layout categories can stay active simultaneously without conflicts.

**Alternative input**
: A general name for the capabilities provided by enabling a domain: separate modes for writing systems and special character sets.

---

## 7. Character database and sets

Character definitions are grouped into `CharacterSet` units written in RON files.

### Sets and entries

**Character set** (`CharacterSet`)
: A loadable unit grouping entries together with:

- `metadata` (`id`, optional `namespace`, `ui_order`);
- `fields` — custom field types forwarded into `defaults` via `Field(...)` / `OptionalField(...)`;
- `definitions` — named typed values reused through `Use(...)` in groups and matrices;
- `ui` — `targets` and logical `groups` declarations;
- `requires` — dependencies on other sets’ `entries` and `ui_groups`;
- `id_schema` — one or more `CharacterIdSchema` definitions for parsing raw identifiers;
- `merge_policy` — explicit rules (`Union`, `DeepMerge`, `UnionByKey`, `Replace`, `Append`, `MergeByModeKind`) for combining `defaults` and `PhantomEntry` overrides;
- `defaults` — inherited fields for entries in the set;
- `value_ranges` — code point ranges that assign `value` automatically to entries that omit it;
- `validation` — load-time checks (`resolve_relations`, `resolve_refs`, `check_relation_collisions`, `check_input_conflicts`, `check_display_groups`, `check_graphemes`, `check_unassigned_codepoints`, `check_normalization_changes`, `check_duplicate_values`) alongside invariants that cannot be relaxed;
- `display_order` (`Manual`, `Alphabetical`, `ByIdSchema`, `ByCodepoint`) and `entries`.

**Entry**
: An item inside `CharacterSet.entries`. The core entry kinds are:

| Kind | What it is |
| --- | --- |
| `CharacterEntry` | An individual character or sequence with `id`, optional `id_schema`, `value`, `repr`, `collections`, `ui`, `input`, `relations` and `options`. |
| `PhantomEntry` | A derived entry (`id`, optional `id_schema`, `of`, `merge`, `overrides`) that reuses an existing `CharacterEntry` in a different input/UI context (for example, exposing a Latin or punctuation character inside the IPA domain). It inherits the source value and representations, but not its relations, and is excluded from character totals by default. |
| `GroupEntry` | A one-dimensional entry generator using an `id` template and ordered `members` with typed `vars`, explicit values or `value_sequence`, shared properties, and parallel `items`/`expand`. It is neither a collection nor a UI group. |
| `MatrixEntry` | A Cartesian entry generator using an `id` template, ordered `axes`, and a typed value rule (`AddCodePoint`, `Add`, `Mul`), with `Range`, `AxisItem`, `CellOverride`, and `exclude`. |
| `ReferencedEntry` | An entry generator using `Source` queries over the already loaded registry, with `expose`, `Compose`, systematic `ComposedFrom`, and an `on_existing` policy. |

**Shared definition** (`definitions` / `Use`)
: A named typed value in a set, inserted through `Use("name")` into a suitable group or matrix position. It reuses member, axis, and item lists without textual substitution. Shape, unknown names, and cycles are validated.

**Symbol** (resolved entry)
: A resolved, normalized entry in memory after schemas, defaults, groups, matrices, phantoms, referenced generation and references have been processed.

### Identifiers and schemas

**Registry string identifier** (`RegistryStrID`)
: A string used to refer to an entry wherever an identifier is needed. In a file it may be raw (`namespace:case-type-common_name+mark+mark`) and is normalized afterwards. The normalized form (`germanic:rune_elder_futhark_mannaz`) is the entry's full identifier and the key of the store; it is never parsed back. An unqualified reference is resolved first in the referencing set's namespace, then among entries without one.

**Declarative identifier** (`DeclarativeID`)
: An ordered list of named parts: roles of schema segments, unknown fields, and `mark`. It is stored in the entry and serves as the source of roles for initialization and localization. A string identifier is brought to this form at load time.

**Identifier schema** (`CharacterIdSchema`)
: Declares the expected `Required(...)` and `Optional(...)` segments for identifiers in a `CharacterSet`. Segments do not limit the content of an identifier: parts beyond the schema are allowed. A set may declare a single schema or several named schemas selected per entry via `id_schema`. Segment names become variables (`$case`, `$type`, `$alphabet`, `$name`, etc.) in Fluent localization patterns.

**Namespace** (`metadata.namespace`)
: Groups entries (`germanic`, `latin`, `diacritic`, `ipa`) and prevents collisions across sets and mods. Sets of unrelated characters (such as basic punctuation) may omit the namespace.

**Reference** (`${namespace:identifier}`)
: Substitution of another entry’s value inside `RefTxt("...")` (for example in `value`, `sequence`, or `display_sequence`).

### Entry properties

**Collection** (`collections`)
: A logical category of characters (e.g. `["runes", "historical_scripts"]`). Not to be confused with a GUI tab or target.

**UI presentation and display group** (`ui`)
: Controls how an entry appears in the interface:

- `display_value` — overrides the displayed glyph without changing the underlying `value`;
- `style` — presentation overrides (`font_family`, `font_size`, `weight`, `italic`, `color`, `text_decoration`, `line_height`);
- `display_groups` — `DisplayGroup(tab, target, group)` tuples placing the entry into a UI tab, target list and optional subsection.

**Annotations** (`Annotations`)
: Explicitly authored localized names and search tags of entries. They are stored outside the entries, in separate files, one per locale: `Title` items (`Default`, `Alternative`) and `Tag` items (`hidden` flag affects GUI visibility only, keeping tags searchable).

**Entry options** (`options`)
: Per-entry flags and policies: `count_in_total`, `hidden`, `suppress_repr`, `normalization` and `allow_multi_grapheme`.

### Relations

**Relation** (`relations`)
: The single source of structural facts connecting an entry to other entries (or to virtual target identifiers when `exists: false`). Localization and the GUI read `relations` together with the identifier segments.

| Relation type | Meaning |
| --- | --- |
| `VariationOf` | The same abstract character in another Unicode presentation form (`kind`: `math_bold`, `circled`, `fullwidth`, `modifier`, `subscript`, `small_capital`, etc.). |
| `DerivedFrom` | A distinct character whose shape modifies the target’s shape (`kind`: ordered list of qualifiers such as `["half", "reversed"]`, `sideways`, `rounded`, `tall`). |
| `ComposedFrom` | A composite character built from other entries (`kind`: `"base"` + `"mark"` entries in order, or `"part"` entries for compound symbols like Yijing digrams/trigrams). |
| `EquivalentTo` | The same character known under another identifier in another domain or writing system (e.g. IPA and Latin, or Yijing and Taixuanjing). |
| `RelatedTo` | A loose semantic or historical association without identity or derivation (with optional qualifiers like `["obsolete"]`). |
| `NamesakeOf` | Distinct characters that share one name and differ only by a number (`target`: the shared name, usually virtual; `kind`: the number, for example `"2"`). |

A `kind` is a free string: there is no list of allowed values. Each relation may also specify `naming` (`Auto`, `Source`, `Alias`, `Ignore`) to control how the target participates in localized name and alias generation. The directed graph of `VariationOf`, `DerivedFrom` and `ComposedFrom`, including automatic relations, must be acyclic across the entire registry; `EquivalentTo`, `RelatedTo` and `NamesakeOf` do not participate in this check.

### Group, matrix, and referenced generation

**Group entry** (`GroupEntry`)
: Expands a one-dimensional `members` list into ordinary `CharacterEntry` items. The shared `id` template uses `{name}` for strings and `Field("name")` for typed values from `Member.vars`. Values are explicit or assigned by `value_sequence(start, step)` using the zero-based member index. `items`/`expand` let one member produce several coordinated variants, such as a case pair, without forming a Cartesian product. See `concepts/group-entry.md`.

**Group member** (`Member`) and **member variant** (`Item` / `Expansion`)
: A `Member` supplies variables, a value, and local properties; an `Item` is a compact variant with variables and a value, while an `Expansion` additionally accepts entry properties for one parallel entry from the same member. Neither is a standalone registry entry before expansion.

**Matrix entry** (`MatrixEntry`)
: Generates Cartesian grids of characters (such as `A–Z` / `a–z` or mathematical alphabets) from:

- `id` — identifier template using variables from the current coordinate;
- `axes` — ordered `Axis` items with `Range(start, end, step)` or explicit `AxisItem(key, vars, base, offset)`;
- `value` — typed expression (`AddCodePoint`, `Add`, `Mul`, `AxisIndex`, `AxisOffset`, `AxisValue`) without string formulas;
- `overrides` — `CellOverride(where: (...), ...)` for point exceptions and `exclude` for missing coordinates.

See `concepts/matrix-entry.md`.

**Referenced entry** (`ReferencedEntry`)
: Expands `Source` queries over the already loaded registry into ordinary `CharacterEntry` items. `expose` projects declarative identifier parts and built-in source properties; `Compose` builds a value from `Ref("source")` using `Preserve`, `Nfc`, or `Nfd`; `ComposedFrom` is generated systematically. `on_existing` controls existing ids: `KeepExisting`, `Error`, or `Merge` without changing the existing value. See `concepts/referenced-entry.md`.

---

## 8. Extensibility and user data

Everything that can be extended should be extensible by the user.

**Mod / Extension**
: An extension package living in its own namespace so it does not collide with base sets. Extensions can ship `assets/`, `data/` (RON and/or precompiled `.rkyv`), `locale/` (`.ftl`), `styles/` (`.scss`), and `runes/` (`.rn` scripts with `main.rn`), or be packaged into a `.lec` (*Lampadion Extension Container*).

**Rune**
: The scripting language for mods and custom logic.

**Profile** (`user/profile-<name>/`)
: A folder of user data. It contains:

| File or folder | Contents |
| --- | --- |
| `bindings/` | User-defined bindings; `default.ron` is always enabled. |
| `compose/` | User-defined sequences (`.ron`, `.XCompose`); `default.ron` is always enabled. |
| `simulated_layout/` | User-defined simulated layouts. |
| `config.ron` | Profile settings. |
| `favorite.ron` | Favorite characters. |
| `extensions.ron` | Enabled extensions. |

**User data**
: Custom bindings, sequences, layouts, modes and mods. They change the base data only through explicit overrides, not by editing built-in entries.

---

## 9. Platform

**Global keyboard hook**
: Receiving keystrokes regardless of the active window. Not equal to an IME.

**Input injection**
: Sending the result to the active application.

**Layout detection**
: Finding out the active system layout and tracking its changes.

**Keycode mapping**
: Translating native OS codes (WinAPI ScanCode, macOS CGKeyCode, Linux evdev) to USB HID Usage IDs and logical key identifiers.

All four items (and system IME integration) are implemented separately for Windows and Linux. What works through the Windows keyboard APIs cannot be assumed to work the same way on Linux. macOS is considered later.

---

## 10. Not to be confused

| Concept | What it is | How it differs |
| --- | --- | --- |
| **Binding** | Gesture (`Key` + modifiers + lock state) → character, decided immediately | Recipe (`InputSequence`): a sequence of text characters, decided by a match |
| **Recipe (`InputSequence`)** | A sequence of characters for Forge or an IME trigger | Binding (`Key`): a physical/logical key event; a sequence is matched against **text** |
| **Forge (`Compose`)** | Full match of a sequence against an `InputSequence` | IME mode: decision after every keystroke, with syllable/word rewriting |
| **IME-like mode (`IME`)** | A mode of interpreting typing inside Lampadion | System IME: an OS text-service mechanism |
| **IME** (in general) | Processing of composed input | Hotkey hook: intercepting events. Interception, input generation, composition and OS text services are separate tasks |
| **Domain** | A switchable input context (bindings / IME) for a writing system or character set | Layout set: a family of keyboard layouts by script (`Latin`, `Cyrillic`, `Hellenic`) |
| **Layout set** | A family of layouts; determines the meaning of a logical key | Layout: a specific key arrangement (QWERTY, ЙЦУКЕН) |
| **System layout** | The layout in the OS | Simulated layout: Lampadion’s own virtual scheme |
| **Collection** | A logical category of characters (`collections`) | UI target and display group: where the entry appears in the GUI (`DisplayGroup`) |
| **Variation** | A separate entry linked via `Relation(type: VariationOf, ...)` | Phantom (`PhantomEntry`): an alias/wrapper entry (`of`) exposing an existing entry in another input/UI context |
| **Entry** | A declaration in a `CharacterSet` file (`CharacterEntry`, `PhantomEntry`, `MatrixEntry`) | Symbol: a resolved, normalized entry in memory |
| **Code point** | A Unicode scalar/number (`Cp`) | Grapheme cluster: what the user perceives as one character |
