<!--
  SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
  SPDX-License-Identifier: MPL-2.0
-->

# Character Entry Concept (Revision 4)

This document describes the structure and properties of `CharacterEntry` and `PhantomEntry` within a `CharacterSet` in Lampadion (Revision 4, `2026/12/07`).

## General Conventions

- **Optional fields:** Marking fields with `?` in prose or examples (such as `id_schema?`) is used solely for documentation purposes to indicate that a field is optional, and is not part of RON syntax. A field is optional when it has a default value (such as an empty string, `None`, `false`, `true`, or another predefined default).
- **ICU as a source of Unicode facts:** Information already available from ICU does not need to be duplicated inside `CharacterEntry`.
- **Identifier and `relations`:** At load time the identifier is brought to declarative form: named parts (for example `case` and `type`) tell what kind of character the entry is. Structural facts — what it is a variation of, what it is derived from, what it is composed of, what it is equivalent or related to, and which other characters share its name — are expressed through `relations` rather than per-entry metadata fields. Localization patterns and the GUI use both.

## Structure of `CharacterEntry` and `PhantomEntry`

```ron
CharacterEntry(
	id: RegistryStrID("..."),
	id_schema?: None,
	value: ...,
	repr?: [...],
	collections?: [...],
	ui?: (...),
	input?: [...],
	relations?: [...],
	options?: (...),
)

PhantomEntry(
	id: RegistryStrID("..."),
	id_schema?: None,
	of: "...",
	overrides: (...),
)
```

## Identifier and Schema Selection (`id` and `id_schema`)

The `id` field accepts one of two forms: `RegistryStrID("...")` (a string) or `DeclarativeID((...))` (an ordered block of explicitly named parts).

`RegistryStrID` is the registry string identifier used to refer to an entry wherever an identifier is needed: bindings, relations, `${...}` references, Fluent keys, GUI display. It does not have to be normalized: in a file it can be written in raw form `namespace:case-type-common_name+mark+mark` (hyphens between segments, `+` for marks, `!` in the position of an optional segment meaning that the segment is absent), and the loader normalizes it. The namespace is normally not written in the string; it comes from the set metadata. An explicit prefix must match the set namespace; a set without a namespace rejects it. An unqualified reference is resolved first in the referencing set's namespace, then among entries without one; an explicit prefix disables this fallback.

`DeclarativeID` is an ordered list of “name → value” pairs. A part named like a schema segment gets that segment's role; parts that are not in the schema are unknown fields (allowed in any number and in any position); `mark` is the reserved list of marks in order of application; an optional segment is simply not written. A named unknown field may carry a naming qualifier (`before_type`, `after_letter`, and so on); a qualifier describing the character's origin is expressed through `relations`, and the two mechanisms may coexist.

At load time every entry is brought to declarative form according to its schema (string parts remaining after the last schema segment get the names `unknown1`, `unknown2`, and so on), and that form is what the entry stores. The normalized identifier is assembled from it: the namespace, the part values in block order joined with `_`, then the marks (for example, `germanic:rune-elder_futhark-mannaz` → `germanic:rune_elder_futhark_mannaz` and `latin:c-lig-ae+acute` → `latin:c_lig_ae_acute`). It is the entry's full identifier and the key of the store, and it is never parsed back. See `character-entry-identifier-in-localization.md` for details.

`id_schema` selects a named schema declared in the enclosing `CharacterSet`'s `id_schema.schemas` block. That schema defines which segments are required or optional and which variables are exposed to locale patterns. If omitted, the set's default schema is used (or the single schema named `default` when there is only one). Entries cannot define ad-hoc schemas inline because schemas must be known upfront to the loader for identifier validation, collision checks, locale key derivation, and mod compatibility validation.

## Character Value (`value`)

`value` defines the actual content produced by the entry. The field is required. The only exception is a set that declares `value_ranges` (see the character set concept): there an entry may omit `value`, and it is assigned from the ranges. Supported forms include:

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

## Collections (`collections`)

A list of collection identifiers that group entries logically.

## User Interface (`ui`)

The `ui` block controls how an entry is rendered and grouped in the interface. It supports `display_value` (overriding the value shown in the GUI without altering the underlying character `value`), `style` (`font_family`, `font_size`, `weight`, `italic`, `color`, `text_decoration`, `line_height`), and `display_groups` (`DisplayGroup(tab, target, group)` placing the entry into a GUI tab, a primary target section within that tab, and an optional subsection).

## Input Bindings and Sequences (`input`)

`input` groups bindings and sequences by `Mode(...)` according to input context:

- `Mode(Default, ...)` — always-active bindings (formerly "Fast Keys" in DSL KeyPad)
- `Mode(Domain("domain_identifier"), ...)` — bindings active for a specific input domain, for example `Domain("germanic_runes")` (formerly "Alternative Modes" of "Scripter")
- `Mode(IME("ime_identifier"), ...)` — bindings and text sequences for an IME-like mode, for example `IME("vietnamese")` or `IME("hanyu_pinyin")` (formerly "TELEX/VNI-like input mode")
- `Mode(Compose, ...)` — composition sequences (formerly "Forge"), using `InputSequence` items rather than `Bind` items and supporting `force_suggest_at_end`

### Key Triggers, Modifiers, and States

Inside `Bind`, `trigger` can be a `Key(...)` identifier — including layout-specific logical keys (such as `Latin("A")`, `Cyrillic("Ф")`, `Hellenic("Ω")`), layout-specific function keys (`Latin("F1")`), layout-independent common keys (`Common("F2")`), or OS- and layout-independent USB HID Usage IDs (`Hid(0x04)`, mapped from WinAPI ScanCode, macOS CGKeyCode, and Linux evdev).

`modifiers` accepts directional modifiers (`LeftAlt`, `RightAlt`, `LeftControl`, `RightControl`, `LeftShift`, `RightShift`, `LeftSuper`, `RightSuper`) as well as side-agnostic modifiers (`Alt`, `Control`, `Shift`, `Super`), which have lower priority than side-specific ones. By default, `RightAlt` covers both `RAlt` and `AltGr`. `state` specifies optional toggle-key conditions (`CapsLock`, `NumLock`, `ScrollLock` with `true` or `false`).

### Input Sequences in IME and Compose

In `Mode(IME(...), ...)`, a `Bind` may use either a `Key(...)` trigger or an `InputSequence(...)` trigger (mutually exclusive), with optional `display_sequence` for GUI rendering.

In `Mode(Compose, ...)`, each `InputSequence` defines `id`, `case` (`Follow`, `PartialFollow(u8)`, `SelectiveFollow([u8])`, or `None`), `sequence`, and optional `display_sequence` (for instance, `RefTxt("${latin:c_let_a}${dotted_circle}${diacritic:acute}")` so a combining acute renders as a separate character in the GUI “A◌́” while `sequence` uses `RefTxt("${latin:c_let_a}${diacritic:acute}")`).

## Structural Relations (`relations`)

`relations` connects an entry to other character entries or to target identifiers that do not exist as entries, serving as the single source of structural facts about connections between characters; localization and GUI views use it together with the identifier segments. Relations of the same type preserve their list order. The directed graph of `VariationOf`, `DerivedFrom` and `ComposedFrom`, including automatic relations, must be acyclic across the entire loaded registry. `EquivalentTo`, `RelatedTo` and `NamesakeOf` do not participate in this check; cycles in `naming: Source`/`Alias` expansion are rejected separately by the localization generator.

### Relation Fields

- `type` — one of `VariationOf`, `DerivedFrom`, `ComposedFrom`, `EquivalentTo`, `RelatedTo`, or `NamesakeOf`
- `target` — target character identifier in raw or normalized form (normalized by the loader; non-existent targets can still be parsed by the identifier grammar for localization). An unqualified target uses the same lookup as `RefTxt`: the referencing set's namespace first, then entries without one
- `kind` — optional string or list of strings clarifying the relation. A kind is a free string: there is no list of allowed values and the loader does not check it against anything. How a kind turns into words in a title is up to localization
- `exists` (default `true`) — whether the target must exist as an entry; `false` marks a virtual target and is allowed for `DerivedFrom`, `EquivalentTo`, `RelatedTo`, and `NamesakeOf`, whereas `VariationOf` and `ComposedFrom` always require an existing target. A missing target with `exists: true` is handled by `resolve_relations` (`Strict` by default); if a target marked `exists: false` appears, the loader warns that the flag can be removed
- `naming` (default `Auto`) — controls target participation in name generation (`Auto`, `Source`, `Alias`, or `Ignore`)

### Relation Types and Legacy Mappings

- `VariationOf` — presentation variants (such as `math_bold`, `circled`, `fullwidth`, `modifier`, `subscript`, `small_capital`), replacing legacy "alterations" with `naming: Auto = Source`. `kind` is a single string naming the form. Substituting a variation at input time (the active variation form replaces a character with its variation) is not part of the entry: it is performed by a mechanism of the input pipeline that reads these relations
- `DerivedFrom` — shape-derived characters with an ordered list of `kind` qualifiers from innermost to outermost (rendered outermost-to-innermost in titles, such as `"reversed half H"`), using the nearest existing intermediate entry when one is present, with `naming: Auto = Source`
- `ComposedFrom` — composite symbols using `kind: "base"` (single first element) followed by `"mark"` elements in application order, or `"part"` elements in order (allowing repeated parts) for compound symbols such as Yijing digrams, with `naming: Auto = Source`
- `EquivalentTo` — equivalent entries across domains or scripts (including virtual targets), defaulting to `naming: Auto = Alias` (or `Source` to replace legacy `reference_locale`)
- `RelatedTo` — loose semantic or historical associations (including virtual targets and optional qualifiers like `"obsolete"`), defaulting to `naming: Auto = Alias`
- `NamesakeOf` — distinct characters that share one name and differ only by a number (for example, several alchemical symbols for silver); replaces legacy `copyNumber`. `target` is the shared name written without the number, normally virtual (`exists: false`), and all namesakes point to the same target; `kind` is exactly one string, the number of the entry among its namesakes (a string, so `"2"` and `"2a"` are both allowed), and is not a qualifier or the name of a form. `naming: Auto = Source` (name of the target plus the number). An entry has at most one `NamesakeOf` relation, two entries with the same `target` and `kind` are a load error, and the GUI and search group all entries with the same target

### Relations Produced from the Identifier

The loader synthesizes `ComposedFrom` from `mark` of the declarative identifier. The base is the longest existing entry obtained by removing a non-empty suffix of marks; if none exists, it is the identifier with all marks removed. Automatic mark relations contain only the marks absent from that base, in their original order. An explicit relation with the same type, target and kind replaces the automatic one; an explicitly declared base or parts replace the whole automatic `ComposedFrom` group without affecting explicit `VariationOf`, `DerivedFrom` or other relation types. Unknown identifier parts (for example `reversed` in `latin:c-let-z-dzelo-reversed`, or the number in `silver-2`) never create relations by themselves: there is no list of qualifiers to tell them apart from other parts, so `DerivedFrom` and `NamesakeOf` are always written explicitly. `ComposedFrom` does not depend on `mark`: a composite character without marks (for example, a ligature) is declared with an explicit relation. Mapping a bare mark name to a qualified mark entry remains an open question.

## Entry Options (`options`)

`options` controls application-level handling for an entry:

- `count_in_total` (default `true`) — whether the entry is included in character totals
- `hidden` (default `false`) — hides the entry in the GUI; affects presentation only
- `suppress_repr` — suppresses specified representation types such as `[LaTeX]`
- `normalization` (default `Auto`) — Unicode normalization policy applied to the value. The author's original value is always kept; the normalized form is used for comparison, search, reverse lookup, and duplicate-value checks. `Auto` applies NFC only where the result is a single code point and otherwise keeps the value as written. `Preserve` keeps the value exactly as written and is required for characters that normalization would replace with another character (for example, U+212B ANGSTROM SIGN). `Nfc` always applies NFC, even if the result is several code points. `Nfd` decomposes
- `allow_multi_grapheme` (default `false`) — by default a value (`Cp`, `Seq`, and the resolved `RefTxt`) must form exactly one grapheme cluster, and an unintended extra cluster is caught at load time; `true` allows entries that intentionally hold several clusters (`RawTxt` is not checked)

## Phantom Entries (`PhantomEntry`)

`PhantomEntry` defines a derived entry reusing an existing `CharacterEntry` (`of`) under a new `id`, applying selective property overrides (`overrides`, such as `ui`, and `input`) so the same character can be exposed in a specific input context like an IPA domain without duplicating a full character definition.

The source must be a `CharacterEntry`, not another phantom. The phantom's own `id` is parsed with `id_schema` or the set default and belongs to the enclosing set's namespace; source identifier roles and automatic relations are not inherited. `value` and `repr` are inherited, `collections`, `ui`, `input` and `options` are combined with `overrides` according to `merge_policy`, and `relations` are not inherited and must be declared explicitly when needed. The enclosing set's `defaults` are not applied a second time to inherited source data: they apply only to fields explicitly supplied by `overrides`. A phantom is excluded from `check_duplicate_values`, and its `options.count_in_total` defaults to `false`; an explicit `true` counts this separate exposure as well.
