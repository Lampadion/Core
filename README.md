<!-- 
  SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
  SPDX-License-Identifier: MPL-2.0 
-->

<p align="center">
  <img src="https://github.com/Lampadion/Graphics/raw/refs/heads/main/icons/app/lampadion.svg" width="96"/>
</p>

$$
\begin{array}{c}
\Large \color{#e2b041}\mathbf{Lampadion} \\
\text{ } \\
\normalsize \mathbf{Extended \ Unicode \ input \ for \ many \ languages \ and \ purposes} \\
\small \text{A cross-platform input layer between your keyboard and a vast library of characters} \\
\text{ } \\
\small \text{Ænglisċ sprǣċ | Français | Română | Tiếng Việt | Hànyǔ Pīnyīn … } \\
\small \text{Ελληνική γλώσσα | 𐐔𐐯𐑅𐐨𐑉𐐯𐐻 𐐈𐑊𐑁𐐰𐐺𐐯𐐻 | ᚹᛟᛞᛁᚾᛊ᛫ᚱᚢᚾᛟ … } \\
\small \text{Словѣньскъ ѩꙁыкъ | Қазақ тілі | Рꙋмѫнѣскъ | Аԥсуа бызшәа … } \\
\end{array}
$$

<p align="center">
  <img src="https://img.shields.io/badge/status-early_development-orange" alt="Status: early development"/>
  <img src="https://img.shields.io/badge/platform-Windows-blue" alt="Platform: Windows"/>
  <img src="https://img.shields.io/badge/platform-Linux-blue" alt="Platform: Linux"/>
  <img src="https://img.shields.io/badge/platform-macOS_(later)-lightgrey" alt="Platform: macOS, later"/>
<br>
  <img src="https://img.shields.io/badge/core-Rust-b7410e?logo=rust" alt="Core: Rust"/>
  <img src="https://img.shields.io/badge/gui-Dioxus_0.7_(will_move_to_0.8+Blitz)-b7410e?logo=rust" alt="Core: Rust"/>
  <img src="https://img.shields.io/badge/license-MPL--2.0-blue" alt="License: MPL-2.0"/>
</p>

<p align="center">
🜁🜃🜂🜄🝞🝟🜲🜅🜆🜊🜍🝁🝆🝗🝘🜬🝩⚶⚴☊♉︎☄︎⚲⛤☤⚚☥♕♔♥♣⅍℆⌬⮃⬱⇶‽⁗⅝≋∰∜ …<br>☰☱☲☳☯︎☴☵☶☷
</p>

---

> **⚠️ Work in progress.** Lampadion is being built from scratch and is not yet ready for daily use. This README describes the project's goals and intended architecture; details will change as the design settles.

## What is Lampadion?

Lampadion is a tool for typing Unicode characters that are hard to enter from an ordinary keyboard: diacritics, letters of historical scripts, phonetic symbols, mathematical alphabets and many others.

It works on top of normal keyboard input. Key bindings, compose (sequences such as `AE` → `Æ`) and input modes turn what you type into the characters you need, and you can add your own bindings, compose, layouts and modes. The GUI is used to browse, search and configure all of this.

Lampadion continues the idea of an earlier AutoHotkey project. It is written from scratch in Rust and targets Windows and Linux.

## Features

### Multilayer bindings

Key bindings depend on the active layout set, so the same physical gesture can produce different results in different languages.

| Set      | Binding                       | Result          |
| -------- | ----------------------------- | --------------- |
| Latin    | `RAlt + A` / `RAlt + Z`   | `Ă` / `Ż` |
| Cyrillic | `RAlt + Ф` / `RAlt + Я` | `Ѳ` / `Ѧ` |

```mermaid
flowchart LR
    KEY(["One physical key<br/>+ RAlt"]):::io
    LAY["Active layout<br/>detection"]:::platform
    LAT["Latin set<br/>logical key A<br/>RAlt + A → Ă"]:::core
    CYR["Cyrillic set<br/>logical key Ф<br/>RAlt + Ф → Ѳ"]:::core

    KEY --> LAY
    LAY -->|"English layout"| LAT
    LAY -->|"Russian layout"| CYR

    classDef platform fill:#dbeafe,stroke:#3b82f6,color:#1e3a8a
    classDef core fill:#fef3c7,stroke:#e2b041,color:#78350f
    classDef io fill:#f3f4f6,stroke:#6b7280,color:#111827
```

Lampadion distinguishes the physical key, the scancode/keycode, the modifiers (left and right variants are separate: `RAlt + A` is not `LAlt + A`), the active layout, a logical key identifier and the resulting character. User-defined bindings are supported.

### Compose / Forge

Type a sequence, get a different character or sequence. Recipes are processed by a sequence engine, not looked up in a flat hotkey table, which leaves room for more complex sequences and different processing modes.

`AE` → `Æ` · `OE` → `Œ` · `TH` → `Þ` · `ІѦ` → `Ѩ` · `ЯЕ` → `Ԙ` · `ⰦⰤ` → `Ⱙ` · `Ups` → `Ʊ`

```mermaid
flowchart LR
    ON(["Compose<br/>mode on"]):::io
    BUF["Sequence buffer<br/>A → E"]:::core
    LOOK{{"Recipe lookup"}}:::core
    WAIT["Prefix of a longer recipe<br/>wait for the next key"]:::core
    DONE(["Full match<br/>Æ"]):::io
    NONE["No match<br/>sequence cancelled"]:::core

    ON --> BUF --> LOOK
    LOOK --> WAIT & DONE & NONE
    WAIT -.->|"next key"| BUF

    classDef core fill:#fef3c7,stroke:#e2b041,color:#78350f
    classDef io fill:#f3f4f6,stroke:#6b7280,color:#111827
```

Sequences and compositions can reference other entries using `${namespace:identifier}` placeholders (for example `${latin:c_let_a}${diacritic:acute}`), including separating the actual input sequence from `display_sequence` shown in the GUI. User-defined sequences are supported.

### Unicode composition

Lampadion works with sequences of code points, not only with ready-made precomposed characters.

* base character + combining mark → precomposed character where one exists (`A` + acute → `Á`);
* the combining sequence is preserved where no precomposed form exists;
* normalization is part of data processing, not a visual effect.

### Alternative input

Dedicated input modes for scripts and special character sets. The architecture is meant to allow adding new input domains without changing the core. Planned and possible domains include:

International Phonetic Alphabet, Runic, Glagolitic, Old Turkic, Old Permic, Old Hungarian, Gothic, Caucasian Albanian, Old Italic scripts, Phoenician, Samaritan, Ancient South and North Arabian, Carian, Lycian, Lydian, Sidetic, Cypriot Syllabary, Tifinagh, Ugaritic, Old Persian, Imperial Aramaic, Palmyrene, Inscriptional Parthian, Manichaean, Deseret, Shavian.

Not all of them will be available at once.

### Glyph variations

A character can have many related variants defined by Unicode. For `A`:

`ᴬ` `𝐴` `𝐀` `𝑨` `𝙰` `Ａ` `ᴀ` `𝔄` `𝕬` `𝒜` `𝓐` `𝔸` `Ⓐ` `🅐` `🄰` `🅰` `🄐`

Special modes cover Regional Indicator Symbols and Unicode Tags.

### IME-like input modes

Some writing systems cannot be typed with single key combinations or fixed sequences. Their input has to be interpreted as it goes: the same keys mean different things depending on what has already been typed. IME-like modes cover this. They work the way an input method editor does, keeping track of the current syllable or word and rewriting it as more keys arrive.

The modes are modelled on Vietnamese Telex and VNI. In a Telex-style scheme, a letter followed by a marker key turns into an accented letter, and the earlier output is replaced by the new result:

| Typed | Result |
| --- | --- |
| `a` `a` | `â` |
| `d` `d` | `đ` |
| `a` `s` | `á` |

```mermaid
flowchart LR
    INP(["Keystroke"]):::io
    MODE{{"IME-like mode<br/>applies its rules"}}:::core
    BUF["Current syllable<br/>a"]:::core
    OUT(["Text updated<br/>a → á"]):::io

    INP --> MODE --> OUT
    MODE <--> BUF

    classDef core fill:#fef3c7,stroke:#e2b041,color:#78350f
    classDef io fill:#f3f4f6,stroke:#6b7280,color:#111827

```

Modes are planned for Vietnamese, Hànyǔ Pīnyīn, Jarai and romanization systems of other Chinese varieties: Southern Min (Pe̍h-ōe-jī), Eastern Min (Bàng-uâ-cê), Northern Min (Kienning Colloquial Romanized), Hakka (Pha̍k-fa-sṳ), Hainanese (Bǽh-oe-tu) and so on, each with its own rules. Compared to Compose, which matches a complete sequence against a sequence rule, an IME-like mode makes a decision after every keystroke. In the character entry model these rules live inside `input` under `Mode(IME("..."), ...)`. The architecture leaves room for further phonetic and orthographic input schemes.

### Multiple representations

A character is data with several representations, not only a `char`:

```
A →  &Abreve;  →  (&#258; OR &#x102;)  →  \u{0102}  →  \breve{A}
```

Through `repr`, Lampadion can store and output HTML character references (`Dec`, `Hex`, `Named`), LaTeX (`Math`, `Text`), Typst and MS Windows Alt codes (including code pages).

### Symbol search

A structured local library with identifiers, code points, tags, localized titles and metadata. Search accepts full names or abbreviations:

`latin small ligature turned oe with short stroke` or just `oe tur str` → `ꭂ`

Facts that Unicode already defines (official names, categories, scripts, blocks, case mappings) are taken from ICU rather than duplicated in the database.

### Keyboard layouts

Lampadion keeps its own virtual layouts, separate from the system layout: QWERTY, AZERTY, Dvorak, Colemak, Workman, Norman, Graphite, Gallium, Canary and others for Latin; ЙЦУКЕН, Диктор, ЯШЕРТЫ and others for Cyrillic. Built-in layouts may be adapted rather than exact copies of the originals. User-defined layouts are supported.

### Extensions

Everything extensible is meant to be user-extensible: bindings, sequences, layouts, input modes and mods. Mods are written in [Rune](https://rune-rs.github.io/) and live in their own namespaces, so they do not conflict with the base data.

## Architecture

| Layer | Technology |
| --- | --- |
| Core | Rust |
| GUI | Dioxus Desktop + SCSS |
| Mod scripting | Rune |
| Non-compiled data | RON (Rusty Object Notation) |
| Localization | Fluent (`.ftl`) |

Principles:

* **The core does not depend on the operating system.** Platform-specific code (global keyboard hooks, input injection, layout detection, IME, keycode mapping) is isolated behind abstractions, because Windows and Linux need fundamentally different backends.
* **Data-driven.** Characters, bindings, sequences, layouts and input modes live in external files and are loaded at runtime or compiled into the binaries/artifacts.
* **Unicode first.** The model distinguishes code points, sequences, raw text and reference text; numeric code points and values stay directly accessible.
* **IME is not a synonym for a global hotkey hook.** Intercepting key events, generating Unicode input, composition and system text-service APIs are treated as separate concerns.

### Repository layout

```
apps/
    lampadion-cli          # status undecided, maybe use for extensions compilation into .lec, commands for create extension, etc.
    lampadion-host         # application logic
    lampadion-gui          # Dioxus GUI and auxiliary windows
    lampadion-launcher     # entry point
    lampadion-website      # presentation site, not part of the app
crates/
    lampadion-assets       # graphics and assets
    lampadion-binding
    lampadion-compose
    lampadion-config
    lampadion-core
    lampadion-data         # character sets, entries and data definitions (data/application, data/website)
    lampadion-db
    lampadion-encoding
    lampadion-extensions
    lampadion-ffi          # status undecided, Rust + Kotlin android keyboard app
    lampadion-hot-reload
    lampadion-ipc
    lampadion-keyboard
    lampadion-l10n
    lampadion-layout
    lampadion-model
    lampadion-modes
    lampadion-scripting
    lampadion-search
    lampadion-styles       # SCSS / styles (styles/)
    lampadion-ui           # components shared by GUI and website
    lampadion-unicode
design/
    app-icons.af
    ui-icons.af
docs/
    concept/
    en-US/
    ru-RU/
fuzz/
    fuzz_targets/
    Cargo.toml
LICENSES/
xtask/

```

The launcher is the entry point: it starts the host and the Dioxus GUI. The host owns all application logic and feeds data to the GUI. The GUI draws the main window and the auxiliary ones (mode selector, input hint, and so on).

### Release layout (Windows)

```
Lampadion/
    assets/                # X gone, now compiles into the gui bin
    bin/                   # host.exe, cli.exe, gui.exe
    data/                  # .ron X gone, now compiles into the host bin
    locale/                # .ftl X gone, now compiles into the host bin
    extensions/
      <extension-name>/
        assets/ images, fonts, etc.
        data/ .ron or/and precompiled .rkyv files
          characters/
          simulated_layout/
          etc.
        locale/ .ftl files
          <lang>-<Reg>/
          <lang>-<Reg>.ftl
        runes/ .rn script files
          mod.rn
          <module>/
            mod.rn
          <script>.rn
          <script>.rn
        main.rn
        manifest.(ron or kdl?)
      <extension-name>.lec («Lampadion Extension Container») maybe as idea of precompiled mods
        rune logic → script.unit bytecode
        styles/ .scss files
        styles/ scss → css
        styles/ .scss files
        data/ ron → rkyv
    user/
        profile-<name>/
            bindings/      # default.ron is always enabled
            compose/       # default.ron, .XCompose
            simulated_layout/
            config.ron
            favorite.ron
            extensions.ron
        profile.ron
    lampadion.exe          # launcher

```

## Character database and sets

Character data is organized into loadable `CharacterSet` units (with `metadata`, optional `fields`, `domain`, `ui` targets, `requires`, `id_schema`, `merge_policy`, `defaults`, `validation`, `display_order` and `entries`) and entry definitions in RON format (character entry revision 4, character set revision 3).

| Entry / concept | What it represents |
| --- | --- |
| `CharacterEntry` | A standalone character or sequence entry with `id`, optional `id_schema`, `value`, `repr`, `collections`, `tags`, `titles`, `locale`, `ui`, `input`, `relations` and `options` |
| `PhantomEntry` | A derived entry referencing another entry via `of` with `merge` and `overrides` for a specific input/UI context |
| `MatrixEntry` | A grid of entries expanded from `id_template`, `axes`, `value` calculation rules, shared `metadata` and `overrides` |

```ron
CharacterEntry(
  id: "rune-elder_futhark-mannaz",
  value: Cp(0x16D7),
  collections: ["runes", "historical_scripts"],
  ui: (
    display_groups: [
      DisplayGroup(tab: "domains", target: "germanic_runes", group: "elder_futhark"),
    ],
  ),
  input: [
    Mode(
      Domain("germanic_runes"), (
        list: [
          Bind(
            id: "ef_mannaz",
            trigger: Key(Latin("M")),
          ),
        ]
      )
    ),
  ]
)
```

Highlights of the model:

* **Identifiers and schemas.** Raw identifiers follow `namespace:case-type-common_name+modifier+modifier`, normalize into underscore form, and are parsed according to a `CharacterIdSchema` declared on the set (and selected per entry via `id_schema` when multiple schemas exist).
* **Values and expressions.** `value` supports `Cp(...)`, `Chr(...)`, `Seq([...])`, `RawTxt("...")` and `RefTxt("...")` with `${namespace:identifier}` entry references.
* **Unified `input` modes.** Bindings and sequences are grouped inside `input` by `Mode(...)`: `Default`, `Domain("...")`, `IME("...")` and `Compose`. Triggers include `Key(...)` (logical keys such as `Latin("A")`, `Cyrillic("Ф")`, `Hellenic("Ω")`, `Common("F2")` or physical `Hid(0x04)`) with `modifiers` and `state` (`CapsLock`, `NumLock`, `ScrollLock`), as well as `InputSequence(...)` with `case` (`Follow`, `PartialFollow`, `SelectiveFollow`, `None`), `sequence` and optional `display_sequence`.
* **Structural `relations`.** Relationships are modeled explicitly via `Relation(type, target, kind, exists, naming)` using `VariationOf`, `DerivedFrom`, `ComposedFrom`, `EquivalentTo` and `RelatedTo` (including virtual targets when `exists: false` and naming modes `Auto`, `Source`, `Alias`, `Ignore`) instead of parsing identifiers or keeping legacy alteration/qualifier fields.
* **Sets, defaults and validation.** `CharacterSet` defines `merge_policy` (`Replace`, `Append`, `MergeByModeKind`, `Union`, `DeepMerge`, `UnionByKey`), `defaults` (with `Field(...)` / `OptionalField(...)` wired from `fields`) and load-time `validation` (`resolve_relations`, `resolve_refs`, `value_range`, `implicit_value_from_range`, `check_qualifier_collisions`, `check_input_conflicts`).
* **ICU and Fluent localization.** Unicode properties come from ICU, while localized names, `.preview` titles, `.tag` patterns and `.meaning` texts are driven by Fluent (`.ftl`) patterns, segment variables and per-entry/namespace overrides.

## Platforms

* **Windows** and **Linux** are the primary targets.
* macOS may be considered later.

Global keyboard hooks, input injection, active-layout detection, IME and keycode mapping differ substantially between platforms, so each gets its own backend.

## Status and roadmap

The project is at the design and active architecture stage: character entry (rev. 4), character set (rev. 3) and localization concepts are being refined alongside the workspace crates. Open design and implementation questions include:

* finalizing the identifier set for keys, modifiers and states in `input` bindings, and how binds are parameterized across template/matrix entries;
* recipe/sequence matching rules (system layout text vs. logical/HID keys, case handling, and `IME` modes for Vietnamese, Pinyin and other romanizations);
* `patch` / override semantics for modifying base sets from user profiles and mods (including `.lec` packaging details);
* matrix axis conventions (`Range`, `AxisItem`, `Computed` rules, named/shared axes and `CellOverride` ergonomics);
* `schema_version`, `requires` and `has_legend` / `suppress_repr` details in set and entry schemas.

## Notes

* **Use the extended character set for text only.** Using these characters in passwords, file names and similar places is risky.
* **Games with anti-cheat.** Tools that hook keyboard input at the system level can be flagged by some anti-cheat systems. Close Lampadion before playing such games.

## License

Lampadion is free and open-source software distributed under the
Mozilla Public License 2.0 (MPL-2.0).

Graphics assets (`crates/lampadion-assets/...` and `design/`) are licensed separately under CC-BY-NC-SA-4.0, see `REUSE.toml`.

The project is developed independently. Voluntary donations may be
introduced in the future as an optional way to support its development.
They will never affect access to the software or its features.

## Community

* [Code of Conduct](https://www.google.com/search?q=https://github.com/Lampadion/.github/blob/main/CODE_OF_CONDUCT.md)
* [Terms of Use](https://www.google.com/search?q=https://github.com/Lampadion/.github/blob/main/TERMS_OF_USE.md)
* [Contributing](https://www.google.com/search?q=https://github.com/Lampadion/Core/blob/main/CONTRIBUTING.md)
* [Security](https://www.google.com/search?q=https://github.com/Lampadion/Core/blob/main/SECURITY.md)
* [Support](https://www.google.com/search?q=https://github.com/Lampadion/Core/blob/main/SUPPORT.md)

## Contributors

<table>
  <thead>
    <tr>
      <th colspan="2">Contributor</th>
      <th>Role</th>
      <th>Info</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td>
        <a href="https://github.com/DemerNkardaz">
          <img src="https://avatars.githubusercontent.com/u/92405785" width="48" alt="DemerNkardaz"/>
        </a>
      </td>
      <td><a href="https://github.com/DemerNkardaz">@DemerNkardaz</a></td>
      <td>Initiator, Lead</td>
      <td><img src="https://wakatime.com/badge/user/e572f348-6192-4188-a508-7efe46e45cd5/project/1677f8bd-3eff-4888-bcf5-db7c8cdfa684.svg" alt="WakaTime"/></td>
    </tr>
  </tbody>
</table>
