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
	<img src="https://img.shields.io/badge/input_domains-25%2B_planned-yellow" alt="Input domains: 25+ planned"/>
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

Recipes can reference other entries, so `A` + the combining acute accent is written as a reference (`A${diacritic:acute}`) rather than as a literal. User-defined recipes are supported.

### Unicode composition

Lampadion works with sequences of code points, not only with ready-made precomposed characters.

- base character + combining mark → precomposed character where one exists (`A` + acute → `Á`);
- the combining sequence is preserved where no precomposed form exists;
- normalization (NFC/NFD) is part of data processing, not a visual effect.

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

| Typed       | Result |
| ----------- | ------ |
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

Modes are planned for Vietnamese, Hànyǔ Pīnyīn, Jarai and romanization systems of other Chinese varieties: Southern Min (Pe̍h-ōe-jī), Eastern Min (Bàng-uâ-cê), Northern Min (Kienning Colloquial Romanized), Hakka (Pha̍k-fa-sṳ), Hainanese (Bǽh-oe-tu) and so on, each with its own rules. Compared to Compose, which matches a complete sequence against a recipe, an IME-like mode makes a decision after every keystroke. In the character database these modes are declared as `IME` modes of a binding (see below). The architecture leaves room for further phonetic and orthographic input schemes.

### Multiple representations

A character is data with several representations, not only a `char`:

```
A →  &Abreve;  →  (&#258; OR &#x102;)  →  \u{0102}  →  \breve{A}
```

Where available, Lampadion can output the character itself, an HTML entity, a numeric reference or a LaTeX command.

### Symbol search

A structured local library with identifiers, code points, tags and metadata. Search accepts full names or abbreviations:

`latin small ligature turned oe with short stroke` or just `oe tur str` → `ꭂ`

Facts that Unicode already defines (official names, categories, scripts, blocks) are taken from ICU rather than duplicated in the database.

### Keyboard layouts

Lampadion keeps its own virtual layouts, separate from the system layout: QWERTY, AZERTY, Dvorak, Colemak, Workman, Norman, Graphite, Gallium, Canary and others for Latin; ЙЦУКЕН, Диктор, ЯШЕРТЫ and others for Cyrillic. Built-in layouts may be adapted rather than exact copies of the originals. User-defined layouts are supported.

### Extensions

Everything extensible is meant to be user-extensible: bindings, recipes, layouts, input modes and mods. Mods are written in [Rune](https://rune-rs.github.io/) and live in their own namespaces, so they do not conflict with the base data.

## Architecture

| Layer             | Technology                  |
| ----------------- | --------------------------- |
| Core              | Rust                        |
| GUI               | Dioxus Desktop + SCSS       |
| Mod scripting     | Rune                        |
| Non-compiled data | RON (Rusty Object Notation) |
| Localization      | Fluent (`.ftl`)             |

Principles:

- **The core does not depend on the operating system.** Platform-specific code (global keyboard hooks, input injection, layout detection, IME, keycode mapping) is isolated behind abstractions, because Windows and Linux need fundamentally different backends.
- **Data-driven.** Characters, bindings, recipes, layouts and input modes live in external files and are loaded at runtime.
- **Unicode first.** The model distinguishes scalar values, code points, sequences and grapheme clusters; the numeric code point stays directly accessible.
- **IME is not a synonym for a global hotkey hook.** Intercepting key events, generating Unicode input, composition and system text-service APIs are treated as separate concerns.

### Repository layout

```
apps/
    lampadion-cli          # status undecided, maybe use for extensions compilation into .lec, commands for create extension, etc.
    lampadion-host         # application logic
    lampadion-gui          # Dioxus GUI and auxiliary windows
    lampadion-launcher     # entry point
    lampadion-website      # presentation site, not part of the app
crates/
    lampadion-assets       # graphics, styles, sounds
    lampadion-binding
    lampadion-compose
    lampadion-core
    lampadion-config
    lampadion-data
    lampadion-db
    lampadion-encoding
    lampadion-extensions
    lampadion-ffi          # status undecided, Rust + Kotlin android keyboard app
    lampadion-ipc
    lampadion-keyboard
    lampadion-l10n
    lampadion-layout
    lampadion-model
    lampadion-modes
    lampadion-scripting
    lampadion-search
    lampadion-ui           # components shared by GUI and website
    lampadion-unicode
data/                      # .ron
    characters/
    simulated_layout/      # latin/, cyrillic/, hellenic/
    binding/
locale/                    # .ftl, per ISO 639 / ISO 3166
```

The launcher is the entry point: it starts the host and the Dioxus GUI. The host owns all application logic and feeds data to the GUI. The GUI draws the main window and the auxiliary ones (mode selector, input hint, and so on).

### Release layout (Windows)

```
Lampadion/
    assets/ X gone, now compiles into the gui bin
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

## Character database

Characters are described in RON files (format revision 2). A file has a `metadata` block (`id`, `namespace`, `name`, `order`, `description`, `schema_version`, `requires`) and a flat list of `entries`. Every entry is a **source**, which defines the values it produces, plus a common set of **properties** (collections, recipes, GUI groups, options, variation links and so on) that look the same for every source type and can be overridden locally.

| Source                                           | What it describes                                                                                                        |
| ------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------ |
| Single entry (`value`)                         | One independent character or sequence                                                                                    |
| Variation entry (`members` + `variation_of`) | Alternative forms of a parent character                                                                                  |
| List entry (`members`)                         | An explicit list of independent characters                                                                               |
| Matrix (`matrix` + `calculation_rule`)       | Regular grids such as alphabets, with `overrides` and `exclude` for Unicode gaps                                     |
| Mixed matrix (`Fixed` / `Computed` cells)    | A matrix with hand-set or computed cells                                                                                 |
| Referenced matrix (`referenced_matrix`)        | Composite characters assembled from existing entries, for example a base letter + every diacritic, collapsed through NFC |
| Packed range (`PackedRange`)                   | A group of characters split by Unicode into separate physical ranges                                                     |

```ron
// A single entry: diacritic:acute
Entry(
	id: "acute",
	value: Cp(0x0301),
	collections: [Diacritic],
	recipes: ["acute"],
	ui: (
		display_groups: [
			(Forge, [Diacritic]),
			(FastKeys, [DiacriticPrimary]),
		],
	),
	binds: [
		Mode(Default, [
			Bind(
				id: "acute_default",
				key: A,
				modifiers: [LeftCtrl, LeftAlt],
			),
		]),
	],
)
```

```ron
// A family of entries from one template: code points run in sequence,
// {name} placeholders are filled from each member's variables
Entry(
	id_template: "ipa_n_let_tone_bar_{level}",
	value_sequence: (start: Cp(0x02E5)),
	recipes: ["tn {abbr}"],
	members: [
		Member(level: "extra_high", abbr: "eh"),   // U+02E5, recipe "tn eh"
		Member(level: "high",       abbr: "h"),    // U+02E6, recipe "tn h"
		// ...
	],
)
```

Highlights of the format:

- **Namespaces.** The full id is `namespace:local_id`, for example `diacritic:acute`. Inside a namespace the prefix can be omitted; from outside, references use the full id. User files and mods live in their own namespaces. The characters `:` and `+` are reserved in hand-written ids.
- **Value is not a `char`.** `Cp(0x0301)` is one code point, `Seq([...])` a sequence of code points, `RawTxt("...")` an arbitrary string. Normalization (`Preserve`, `Nfc`, `Nfd`, `Auto`) is a property of the entry, and the numeric code point stays directly accessible.
- **Recipes live in the entry.** A recipe is the string a user types to get the entry's value. It may reference other entries with `${id}`, which is replaced by that entry's value (`$$` is a literal `$`). Duplicate recipes across entries are a validation error.
- **Bindings live in the entry, grouped by mode.** All key bindings, input domains and IME modes use one `binds` system. `Mode(Default, …)` is always active (formerly "Fast Keys" in DSL-KeyPad), `Mode(Domain(…), …)` belongs to an activable input domain (for example `Domain::GermanicRunes`), and `Mode(IME(…), …)` to an IME-like mode (for example `IME::Vietnamese` or `IME::HanyuPinyin`). A `Bind` is a logical `key` plus a list of `modifiers`, where left and right variants are distinct (`RightAlt`, `LeftAlt`, `RightControl`, `LeftControl`, `RightShift`, `LeftShift`, `RightSuper`, `LeftSuper`).
- **Binds can also be stored separately.** A bind has its own `id`, so a dedicated bind file can override it. There it must name its `target_entry` explicitly; inside an entry the target is inferred.
- **Variations.** `variation_of` links an entry to its parent and `hidden` keeps it out of the main lists. Regular variation sets (mathematical alphabets, fullwidth, circled, and so on) are one matrix that gives only the start code point of each form; irregular ones (modifier letters, small capitals, subscripts) are `members` lists.
- **Templates remove repetition.** `{name}` placeholders, `value_sequence` (with a positive, negative or larger step) and `${id}` references mean that members only state what differs between them. A member's own property replaces the entry's.
- **Unicode facts come from ICU.** Official names, categories, scripts and Unicode versions are not duplicated in the database. It stores only what ICU does not have: recipes, bindings, grouping, variations, HTML/LaTeX representations and search tokens.
- **Loading pipeline.** Declarations are parsed, expanded into flat entries (referenced matrices last, in dependency order), resolved into `Symbol` records stored as `full id → Symbol`, validated (duplicate ids and values, unassigned code points, unresolved references, cycles) and indexed by value, search tokens and recipes.

## Platforms

- **Windows** and **Linux** are the primary targets.
- macOS may be considered later.

Global keyboard hooks, input injection, active-layout detection, IME and keycode mapping differ substantially between platforms, so each gets its own backend.

## Status and roadmap

The project is at the design stage: the character database format (revision 2) is drafted and under discussion. Open questions:

- the identifier set for keys and modifiers in `binds`, and how binds are parametrised by template members (the old `{key}` shorthand of `alt_layout_key` is gone);
- whether recipes are matched against text produced by the system layout, while bindings work at the key level;
- recipe processing modes (case, order, special modes for Vietnamese and Pinyin);
- a `patch` mode for modifying base entries from user files and mods;
- a matrix instead of four separate entries for the IPA tone bars;
- shared, named axis sets for matrices (for example the `a`-`z` axis);
- whether `schema_version` and `requires` are needed in file metadata.

## Notes

- **Use the extended character set for text only.** Using these characters in passwords, file names and similar places is risky.
- **Games with anti-cheat.** Tools that hook keyboard input at the system level can be flagged by some anti-cheat systems. Close Lampadion before playing such games.

## License

Lampadion is free and open-source software distributed under the
Mozilla Public License 2.0 (MPL-2.0).

Graphics assets (`crates/lampadion-assets/assets/graphics/design/` and `.../icons/`) are licensed separately under CC-BY-NC-SA-4.0, see `REUSE.toml`.

The project is developed independently. Voluntary donations may be
introduced in the future as an optional way to support its development.
They will never affect access to the software or its features.

## Community

- [Code of Conduct](https://github.com/Lampadion/.github/blob/main/CODE_OF_CONDUCT.md)
- [Terms of Use](https://github.com/Lampadion/.github/blob/main/TERMS_OF_USE.md)
- [Contributing](https://github.com/Lampadion/Core/blob/main/CONTRIBUTING.md)
- [Security](https://github.com/Lampadion/Core/blob/main/SECURITY.md)
- [Support](https://github.com/Lampadion/Core/blob/main/SUPPORT.md)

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
