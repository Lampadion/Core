<!--
  SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
  SPDX-License-Identifier: MPL-2.0
-->

# Character Entry Concept (Revision 4)

This document describes the structure and properties of `CharacterEntry` and `PhantomEntry` within a `CharacterSet` in Lampadion (Revision 4, `2026/12/02`).

## General Conventions

- **Optional fields:** Marking fields with `?` in prose or examples (such as `id_schema?`) is used solely for documentation purposes to indicate that a field is optional, and is not part of RON syntax. A field is optional when it has a default value (such as an empty string, `None`, `false`, `true`, or another predefined default).- **ICU as a source of Unicode facts:** Information already available from ICU does not need to be duplicated inside `CharacterEntry`.
- **Structural facts in `relations`:** All structured facts about a character — what it is a variation of, what it is derived from, what it is composed of, and what it is equivalent or related to — are expressed through `relations` rather than per-entry metadata fields. Localization patterns and the GUI read `relations` instead of parsing identifier strings.

## Structure of `CharacterEntry` and `PhantomEntry`

```ron
CharacterEntry(
	id: "...",
	id_schema?: None,
	value: ...,
	repr?: [...],
	collections?: [...],
	tags?: [...],
	titles?: [...],
	locale?: (...),
	ui?: (...),
	input?: [...],
	relations?: [...],
	options?: (...),
)

PhantomEntry(
	id: "...",
	of: "...",
	overrides: (...),
)
```

## Identifier and Schema Selection (`id` and `id_schema`)

Raw character identifiers follow the general form `namespace:case-type-common_name+modifier+modifier`, using hyphens between segments and `+` for modifiers. During loading, the identifier is normalized into an underscore-separated form such as `namespace:case_type_letter_modifier_modifier` (for example, `germanic:rune-elder_futhark-mannaz` → `germanic:rune_elder_futhark_mannaz` and `latin:c-lig-ae+acute` → `latin:c_lig_ae_acute`). Keeping the hyphen-based syntax in raw identifiers lets the loader parse named segments consistently so search and localization patterns can derive descriptions without manual repetition.

`id_schema` selects a named schema declared in the enclosing `CharacterSet`'s `id_schema.schemas` block. That schema defines which hyphen-separated segments are required or optional and which variables are exposed to locale patterns. If omitted, the set's default schema is used (or the single schema named `default` when there is only one). Entries cannot define ad-hoc schemas inline because schemas must be known upfront to the loader for parsing, collision checks, locale key derivation, and mod compatibility validation.

## Character Value (`value`)

`value` defines the actual content produced by the entry. Supported forms include:

- `Cp(0x0032)` — a single Unicode code point
- `Chr(char)` — a single character, cast to `Cp(...)`
- `Seq([...])` — a sequence of code points
- `RawTxt("...")` — literal text without reference resolution
- `RefTxt("...")` — text supporting `${namespace:identifier}` entry references alongside literal text, resolved into an ordered sequence of text and reference segments (for example, `RefTxt("a${diacritic:acute}b${diacritic:macron}")`)

## Representations (`repr`)

`repr` stores alternative textual or code representations for an entry, such as:

- `HtmlCharacterReference` (`Dec`, `Hex`, `Named`)
- `LaTeX` (`Math`, `Text`, with optional `packages`)
- `Typst` (`Typst`, with optional `packages`)
- `MsWindowsAltCode` (`AltCode`, with `code_pages`)

## Collections, Tags, Titles, and Locale Generation

- **Collections (`collections`):** Lists of collection identifiers grouping entries logically
- **Tags (`tags`):** Localized search/label entries per `locale` with `content` and optional `hidden` flag (`hidden` affects GUI presentation only; hidden tags remain part of the entry for other components)
- **Titles (`titles`):** Localized names per `locale` with `content`, optional `kind` (`Default`, `Preview`, `Alternative`), and optional `hidden` flag; in the GUI character preview panel, a `Preview` title for the active locale takes precedence, falling back to the first available `Default` title for that locale
- **Locale generation (`locale`):** Currently provides `reference_locale`, an instruction to the locale generator specifying an alternative identifier without creating a direct entry dependency

## User Interface (`ui`)

The `ui` block controls how an entry is rendered and grouped in the interface. It supports `display_value` (overriding the value shown in the GUI without altering the underlying character `value`), `style` (`font_family`, `font_size`, `weight`, `italic`, `color`, `text_decoration`, `line_height`), and `display_groups` (`DisplayGroup(tab, target, group)` placing the entry into a GUI tab, a primary target section within that tab, and an optional subsection).

## Input Bindings and Sequences (`input`)

`input` groups bindings and sequences by `Mode(...)` according to input context:

- `Mode(Default, ...)` — always-active bindings (formerly "Fast Keys" in DSL KeyPad)
- `Mode(Domain("domain_identifier"), ...)` — bindings active for a specific input domain such as `Domain::GermanicRunes` (formerly "Alternative Modes" of "Scripter")
- `Mode(IME("ime_identifier"), ...)` — bindings and text sequences for an IME-like mode such as `IME::Vietnamese` or `IME::HanyuPinyin` (formerly "TELEX/VNI-like input mode")
- `Mode(Compose, ...)` — composition sequences (formerly "Forge"), using `InputSequence` items rather than `Bind` items and supporting `force_suggest_at_end`

### Key Triggers, Modifiers, and States

Inside `Bind`, `trigger` can be a `Key(...)` identifier — including layout-specific logical keys (such as `Latin("A")`, `Cyrillic("Ф")`, `Hellenic("Ω")`), layout-specific function keys (`Latin("F1")`), layout-independent common keys (`Common("F2")`), or OS- and layout-independent USB HID Usage IDs (`Hid(0x04)`, mapped from WinAPI ScanCode, macOS CGKeyCode, and Linux evdev).

`modifiers` accepts directional modifiers (`LeftAlt`, `RightAlt`, `LeftControl`, `RightControl`, `LeftShift`, `RightShift`, `LeftSuper`, `RightSuper`) as well as side-agnostic modifiers (`Alt`, `Control`, `Shift`, `Super`), which have lower priority than side-specific ones. By default, `RightAlt` covers both `RAlt` and `AltGr`. `state` specifies optional toggle-key conditions (`CapsLock`, `NumLock`, `ScrollLock` with `true` or `false`).

### Input Sequences in IME and Compose

In `Mode(IME(...), ...)`, a `Bind` may use either a `Key(...)` trigger or an `InputSequence(...)` trigger (mutually exclusive), with optional `display_sequence` for GUI rendering.

In `Mode(Compose, ...)`, each `InputSequence` defines `id`, `case` (`Follow`, `PartialFollow(u8)`, `SelectiveFollow([u8])`, or `None`), `sequence`, and optional `display_sequence` (for instance, `RefTxt("${latin:c_let_a}${dotted_circle}${diacritic:acute}")` so a combining acute renders as a separate character in the GUI “A◌́” while `sequence` uses `RefTxt("${latin:c_let_a}${diacritic:acute}")`).

## Structural Relations (`relations`)

`relations` connects an entry to other character entries or to target identifiers that do not exist as entries, serving as the single source of structural facts for localization and GUI views. Relations of the same type preserve their list order and must not form cycles.

### Relation Fields

- `type` — one of `VariationOf`, `DerivedFrom`, `ComposedFrom`, `EquivalentTo`, or `RelatedTo`
- `target` — target character identifier in raw or normalized form (normalized by the loader; non-existent targets can still be parsed by the identifier grammar for localization)
- `kind` — optional string or list of strings clarifying the relation from registries extensible by mods
- `exists` (default `true`) — whether the target must exist as an entry; `false` marks a virtual target and is allowed for `DerivedFrom`, `EquivalentTo`, and `RelatedTo`, whereas `VariationOf` and `ComposedFrom` always require an existing target
- `naming` (default `Auto`) — controls target participation in name generation (`Auto`, `Source`, `Alias`, or `Ignore`)

### Relation Types and Legacy Mappings

- `VariationOf` — presentation variants (such as `math_bold`, `circled`, `fullwidth`, `modifier`, `subscript`, `small_capital`), replacing legacy "alterations" with `naming: Auto = Source`
- `DerivedFrom` — shape-derived characters with an ordered list of `kind` qualifiers from innermost to outermost (rendered outermost-to-innermost in titles, such as `"reversed half H"`), using the nearest existing intermediate entry when one is present, with `naming: Auto = Source`
- `ComposedFrom` — composite symbols using `kind: "base"` (single first element) followed by `"mark"` elements in application order, or `"part"` elements in order (allowing repeated parts) for compound symbols such as Yijing digrams, with `naming: Auto = Source`
- `EquivalentTo` — equivalent entries across domains or scripts (including virtual targets), defaulting to `naming: Auto = Alias` (or `Source` to replace legacy `reference_locale`)
- `RelatedTo` — loose semantic or historical associations (including virtual targets and optional qualifiers like `"obsolete"`), defaulting to `naming: Auto = Alias`

The identifier parser can also synthesize `ComposedFrom` (from `+mark` parts) and `DerivedFrom` (from registered trailing qualifiers), with explicit relations of the same type and target taking precedence. Upper/lower case pairs (handled via ICU case mapping), `copyNumber`, `secondName`, `legend`, and user-setting-dependent references (`Referencing_Rule_Latin`) are outside `relations`.

## Entry Options (`options`)

`options` controls application-level handling for an entry via `count_in_total` (default `true`), `hidden` (default `false`), `has_legend` (default `false`; representation and handling are not yet defined), and `suppress_repr` (suppressing specified representation types such as `[LaTeX]`).

## Phantom Entries (`PhantomEntry`)

`PhantomEntry` defines a derived entry reusing an existing `CharacterEntry` (`of`) under a new `id`, applying selective property overrides (`overrides`, such as `locale`, `ui`, and `input`) so the same character can be exposed in a specific input context like an IPA domain without duplicating a full character definition.
