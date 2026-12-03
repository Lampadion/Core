<!--
  SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
  SPDX-License-Identifier: MPL-2.0
-->

# Character Entry Concept (Revision 4)

This document describes the structure and properties of `CharacterEntry` and `PhantomEntry` within a `CharacterSet` in Lampadion (Revision 4, `2026/12/03`).

## General Conventions

- **Optional fields:** Marking fields with `?` in prose or examples (such as `id_schema?`) is used solely for documentation purposes to indicate that a field is optional, and is not part of RON syntax. A field is optional when it has a default value (such as an empty string, `None`, `false`, `true`, or another predefined default).
- **ICU as a source of Unicode facts:** Information already available from ICU does not need to be duplicated inside `CharacterEntry`.
- **Identifier and `relations`:** At load time the identifier is brought to declarative form: named parts (for example `case` and `type`) tell what kind of character the entry is. Structural facts — what it is a variation of, what it is derived from, what it is composed of, and what it is equivalent or related to — are expressed through `relations` rather than per-entry metadata fields. Localization patterns and the GUI use both.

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

The `id` field accepts one of two forms: `RegistryStrID("...")` (a string) or `DeclarativeID((...))` (an ordered block of explicitly named parts).

`RegistryStrID` is the registry string identifier used to refer to an entry wherever an identifier is needed: bindings, relations, `${...}` references, Fluent keys, GUI display. It does not have to be normalized: in a file it can be written in raw form `namespace:case-type-common_name+mark+mark` (hyphens between segments, `+` for marks, `!` in the position of an optional segment meaning that the segment is absent), and the loader normalizes it. The namespace is normally not written in the string; it comes from the set metadata.

`DeclarativeID` is an ordered list of “name → value” pairs. A part named like a schema segment gets that segment's role; parts that are not in the schema are unknown fields (allowed in any number and in any position); `mark` is the list of marks in order of application; an optional segment is simply not written.

At load time every entry is brought to declarative form according to its schema (string parts remaining after the last schema segment get the names `unknown1`, `unknown2`, and so on), and that form is what the entry stores. The normalized identifier is assembled from it: the namespace, the part values in block order joined with `_`, then the marks (for example, `germanic:rune-elder_futhark-mannaz` → `germanic:rune_elder_futhark_mannaz` and `latin:c-lig-ae+acute` → `latin:c_lig_ae_acute`). It is the entry's full identifier and the key of the store, and it is never parsed back. See `character-entry-identifier-in-localization.md` for details.

`id_schema` selects a named schema declared in the enclosing `CharacterSet`'s `id_schema.schemas` block. That schema defines which segments are required or optional and which variables are exposed to locale patterns. If omitted, the set's default schema is used (or the single schema named `default` when there is only one). Entries cannot define ad-hoc schemas inline because schemas must be known upfront to the loader for identifier validation, collision checks, locale key derivation, and mod compatibility validation.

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

## Collections, Tags, Titles

- **Collections (`collections`):** Lists of collection identifiers grouping entries logically
- **Tags (`tags`):** Localized search/label entries per `locale` with `content` and optional `hidden` flag (`hidden` affects GUI presentation only; hidden tags remain part of the entry for other components)
- **Titles (`titles`):** Localized names per `locale` with `content`, optional `kind` (`Default`, `Alternative`), and optional `hidden` flag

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

`relations` connects an entry to other character entries or to target identifiers that do not exist as entries, serving as the single source of structural facts about connections between characters; localization and GUI views use it together with the identifier segments. Relations of the same type preserve their list order and must not form cycles.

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

The loader can also synthesize `ComposedFrom` (from `mark`) and `DerivedFrom` (from unknown parts registered as qualifiers) from the declarative identifier, with explicit relations of the same type and target taking precedence. `ComposedFrom` does not depend on `mark`: a composite character without marks (for example, a ligature) is declared with an explicit relation. Upper/lower case pairs (handled via ICU case mapping), `copyNumber`, `secondName`, `legend`, and user-setting-dependent references (`Referencing_Rule_Latin`) are outside `relations`.

## Entry Options (`options`)

`options` controls application-level handling for an entry via `count_in_total` (default `true`), `hidden` (default `false`), `has_legend` (default `false`; representation and handling are not yet defined), and `suppress_repr` (suppressing specified representation types such as `[LaTeX]`).

## Phantom Entries (`PhantomEntry`)

`PhantomEntry` defines a derived entry reusing an existing `CharacterEntry` (`of`) under a new `id`, applying selective property overrides (`overrides`, such as `ui`, and `input`) so the same character can be exposed in a specific input context like an IPA domain without duplicating a full character definition.
