<!--
  SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
  SPDX-License-Identifier: MPL-2.0
-->

# Migrating DSL-KeyPad Entries to Lampadion

This document describes the practical migration of legacy entries into the current concepts: `CharacterEntry`, `GroupEntry`, `MatrixEntry`, `ReferencedEntry`, `PhantomEntry`, `CharacterSet.definitions`, `relations`, and `Annotations`.

The goal is not to reproduce the DSL-KeyPad JSON structure, but to preserve **entry semantics while removing as much repetition as possible** using Lampadion's capabilities. A legacy group written with `[]` does not have to become one new group: it may be split into several generators when its parts follow different rules.

Related specifications: `character-entry.md`, `character-set.md`, `group-entry.md`, `matrix-entry.md`, `referenced-entry.md`, `phantom-entry.md`, `character-entry-identifier-in-localization.md`, `locale.md`, `terms.md`.

## 1. Core Principle

Determine **semantics first**, then **generation form**, then **how to remove repetition**.

Do not start with “how do I turn this JSON entry into a `GroupEntry`?” Start with:

1. What is each resulting entry: value, identifier, relations, input, presentation?
2. What is genuinely shared: id template, values, recipes, relations, font, UI?
3. What is computed from coordinates, and what must be written explicitly?
4. What already exists in the registry and can be used as a source?
5. What belongs to localization, annotations, input modes, or platform behavior rather than to the entry itself?

## 2. Migration Algorithm

### Step 1. Mentally Expand the Legacy Group

For every position in `[]`, write down:

- local `id`;
- `unicode` and `sequence`;
- recipes and prefixes;
- `alterations`;
- `symbol.*`;
- `options.*`;
- `groups`, `tags`, `titles`;
- `${...}` references and `proxy`/`reference`.

Pay special attention to list properties with empty elements: they often mean “inherit the shared value” or “absent”, not a separate value.

### Step 2. Separate Independent Patterns

One legacy group may contain several different families:

- a regular Unicode range;
- irregular values;
- case pairs;
- variants of one form;
- composites built from other entries;
- individual exceptions.

Split them. Do not preserve the original JSON boundary at any cost.

Example: `astrological_n_sign_zodiacal_[...]` contains 12 sequential signs and Ophiuchus. This is one `MatrixEntry` with a `CellOverride` for Ophiuchus, not a special conditional operator.

### Step 3. Choose the Entry Kind

| Condition | Concept |
| --- | --- |
| One entry with no useful generalization | `CharacterEntry` |
| One-dimensional list with a shared template and different values/properties | `GroupEntry` |
| Cartesian product of independent axes with computed values | `MatrixEntry` |
| Family built from existing registry entries | `ReferencedEntry` |
| Same character needed in another context without duplication | `PhantomEntry` |
| Repeated member/axis list needed by several generators | `CharacterSet.definitions` + `Use` |

### Step 4. Hoist Shared Data

Use `CharacterSet.defaults` for properties shared by the whole set. Use the group/matrix level for family properties. Use member/cell level for exceptions.

Move repeated member and axis lists to `definitions` instead of copying them between groups.

### Step 5. Migrate Relations Separately from Values

`value` defines what is produced. `relations` defines structural facts. Do not mix them:

- `alterations` → `VariationOf`;
- `beforeLetter`/shape modification → `DerivedFrom`;
- compound symbols → `ComposedFrom`;
- `proxy`/equivalent in another domain → `PhantomEntry` + `EquivalentTo`;
- `copyNumber` → `NamesakeOf`;
- semantic associations → `RelatedTo`.

### Step 6. Migrate Localization Separately

Official Unicode names, categories, scripts, blocks, and numeric values come from ICU and are not duplicated.

Explicit authored titles and tags belong in `Annotations`, not in new `CharacterEntry` fields. Pattern-based names are formed from the declarative `id`, `relations`, and Fluent.

### Step 7. Validate the Result

Check:

- normalized ids and collisions;
- values and grapheme clusters;
- references and cycles;
- complete compositions, not individual `ComposedFrom` items in isolation;
- expansion order;
- no duplicated ICU facts;
- no legacy flags that are already expressed by the model's semantics.

## 3. Choosing Between Group and Matrix

### `GroupEntry`: One-Dimensional List

Use it when each member carries its own data, even if values are partly sequential.

Suitable for:

- Roman numerals;
- alchemical symbols;
- Yijing monograms, digrams, trigrams;
- block elements;
- irregular variations;
- lists with different recipes and relations.

Example:

```ron
GroupEntry(
	id: "n-sym-{name}",
	value_sequence: (start: Cp(0x1F700), step: 1),
	members: [
		Member(vars: (name: "quintessence")),
		Member(vars: (name: "air")),
		Member(vars: (name: "fire")),
		Member(vars: (name: "earth")),
		Member(vars: (name: "water")),
	],
)
```

Use explicit `value` for irregular values. Use `items` or `expand` when one member produces several coordinated variants.

### `MatrixEntry`: Independent Axes

Use it when there are at least two independent axes and the value is computed from coordinates.

Suitable for:

- `A–Z` / `a–z`;
- Cyrillic with explicit names such as `zh`, `shch`, `yeru`;
- cards × suits;
- domino × orientations;
- mathematical alphabets × letters;
- forms × cases.

Example:

```ron
MatrixEntry(
	id: "{case}-let-{letter}",
	axes: [
		Axis(name: "letter", items: Range(start: "a", end: "z", step: 1)),
		Axis(
			name: "case",
			items: [
				AxisItem(vars: (case: "c"), base: Cp(0x0041)),
				AxisItem(vars: (case: "s"), base: Cp(0x0061)),
			],
		),
	],
	value: AddCodePoint(
		base: AxisValue(axis: "case", field: "base"),
		offset: AxisIndex("letter"),
		step: 1,
	),
)
```

Axis order determines output order: the last axis changes fastest. Use `[letter, case]` for `A a, B b, …, Z z`.

### `ReferencedEntry`: Sources from the Registry

Use it when the family should grow with the registry:

- basic letters × diacritics;
- monograms × monograms;
- existing parts × new compound entries.

```ron
ReferencedEntry(
	id: "{case}-let-{letter}+{mark}",
	on_existing: KeepExisting,
	sources: [
		Source(
			name: "base",
			select: Entries(namespace: "latin", where: (collections: ["basic_latin"])),
			expose: ["case", "letter"],
		),
		Source(
			name: "mark",
			select: Entries(namespace: "diacritic", where: (hidden: false)),
			expose: (mark: "local_id"),
		),
	],
	value: Compose(
		parts: [Ref("base"), Ref("mark")],
		normalization: Nfc,
		on_missing_precomposed: Skip,
	),
	relations: [
		Relation(type: ComposedFrom, target: Ref("base"), kind: "base"),
		Relation(type: ComposedFrom, target: Ref("mark"), kind: "mark"),
	],
)
```

This is not Compose input: entries are created at load time and then exist independently.

### `PhantomEntry`: Another Exposure

Use it for `proxy` and equivalents:

```ron
PhantomEntry(
	id: RegistryStrID("n-sym-dental_click"),
	of: "punctuation:n-sym-vertical_bar",
	overrides: (
		ui: (display_groups: [DisplayGroup(tab: "ipa", target: "clicks")]),
		relations: [
			Relation(
				type: EquivalentTo,
				target: "punctuation:n-sym-vertical_bar",
				naming: Source,
			),
		],
	),
)
```

A phantom inherits value and representations, but not source relations. Its own `relations` are declared explicitly.

## 4. Overloaded Legacy Groups

### 4.1. Do Not Preserve the Original Group Boundary

A legacy group may contain:

- ordinary symbols;
- variations;
- compound forms;
- different entry types;
- different localization rules.

Split it by **pattern**, not by original name.

Example: `alchemical_n_sym_aqua_[fortis,regia_1,regia_2,vitae_1,vitae_2]`:

- values are sequential — shared `value_sequence`;
- `regia` and `vitae` have `NamesakeOf` with different numbers;
- `fortis` has no number;
- recipes and relations differ.

Solution: one `GroupEntry` with a shared sequence and individual `relations`/`input` on members. A matrix is not needed merely because several properties exist.

### 4.2. Case Pairs

Legacy `[c,s]` does not have to become two independent members.

For regular values, use `MatrixEntry` with a `case` axis. If one member must produce a pair with different properties, use `GroupEntry` + `expand`:

```ron
Member(
	vars: (name: "az"),
	expand: [
		Expansion(vars: (case: "c"), value: Cp(0x2C00)),
		Expansion(vars: (case: "s"), value: Cp(0x2C30)),
	],
)
```

### 4.3. Repeated Lists

If the same list is used by several families, hoist it:

```ron
definitions: (
	card_ranks: [
		AxisItem(vars: (rank: "ace", abbr: "a")),
		AxisItem(vars: (rank: "two", abbr: "2")),
	],
)
```

Then:

```ron
Axis(name: "rank", items: Use("card_ranks"))
```

This is preferable to copying the list into every suit or form.

### 4.4. Unicode Exceptions

Do not introduce a conditional language for one exception:

```ron
CellOverride(
	where: (sign: "ophiuchus"),
	value: Cp(0x26CE),
)
```

`CellOverride` can change `value`, `vars`, `base`, `offset`, and properties while preserving coordinate identity.

### 4.5. Compound Entries

If the composition is fixed, use `GroupEntry` with `RefTxt` and `ComposedFrom`. If it must be computed from the registry, use `ReferencedEntry`.

Write repeated references `×2`/`×3` explicitly for small families. Do not create a repetition operator for one case.

## 5. Legacy Property Mapping

| Legacy | Destination | Comment |
| --- | --- | --- |
| `unicode` | `value: Cp(...)` | One code point |
| `sequence` | `value: Seq([...])` | Preserves ZWJ, variation selectors, tags |
| `recipe` | `input` → `Mode(Compose)` → `InputSequence` | Not entry generation |
| `recipePrefixes` | String in `sequence` | Shared prefix in the template |
| `recipePush`, `recipeAlt` | Additional `InputSequence` or mode rules | Do not add a separate entry field without need |
| `fastKey` | `Mode(Default)` → `Bind` | Legacy modifier notation must be parsed |
| `altLayoutKey` | `Mode(Domain(...))` → `Bind` | Domain is determined by semantics, not option name |
| `alterations` | `VariationOf` | Separate variation entries |
| `beforeLetter` for shape changes | `DerivedFrom` | For example `reversed`, `half`, `turned` |
| `beforeType`, `afterLetter`, `afterType` | Named `DeclarativeID` parts or `relations` | Depends on whether it is a naming qualifier or structural fact |
| `symbol.letter: ${...}` | `DerivedFrom` or `ComposedFrom` | By meaning: shape or composition |
| `copyNumber` | `NamesakeOf` | Shared virtual target + number in `kind` |
| `tagAdditive` | `RelatedTo`, `EquivalentTo`, or `Annotations` | By meaning, not mechanically |
| `referenceLocale` | `naming: Source` on a relation | Not a separate entry field |
| `proxy` | `PhantomEntry` + `EquivalentTo` | New exposure of an existing entry |
| `groups` | `collections` and/or `ui.display_groups` | Not `GroupEntry` |
| `tags`, `titles` | `Annotations` | Localized data outside entries |
| `font` | `ui.style.font_family` | Not part of the value |
| `customs` | `ui.style.color` or related presentation model | Do not mix with `value` |
| `scriptBounds` | Localization/pattern rules | Not a structural relation |
| `secondName` | `Annotations` or `naming` | Alternative title |
| `useLetterLocale` | Fluent identifier/relation rules | Do not migrate as a flag |
| `layoutTitles`, `layoutTitlesAsMain` | Localization and UI rules | Not a value property |
| `noCalc` | `options.count_in_total` or no flag | Determined by counting semantics |
| `hidden` | `options.hidden` | Presentation only |
| `preventLaTeX` | `options.suppress_repr: [LaTeX]` | Representation suppression |
| `preventAltCode` | `options.suppress_repr: [MsWindowsAltCode]` | Representation suppression |
| `suggestionsAtEnd` | `Mode(Compose).force_suggest_at_end` | Suggestion behavior |
| `localeCombineAnd` | Localization rules | Not a separate flag |
| `useSelfPostfixesOnReferenceLocale` | `ComposedFrom` + `naming` | Composition and name source |
| `numericValue` | ICU | Do not duplicate |
| `unicodeBlock`, categories, official names | ICU | Do not duplicate |

## 6. Unique and Difficult Cases

### `proxy`

This is not `RefTxt`: `proxy` creates a separate exposure entry. Use `PhantomEntry`, with `EquivalentTo` when naming and search require it.

### `reference` with `as`, `include`, `then`/`else`

Determine what the reference means:

- selecting a variation value — `VariationOf`;
- another exposure — `PhantomEntry`;
- conditional source selection — separate entries with explicit relations, not a general conditional operator in `id`.

### `symbol.letter` with Multiple References

If it is a sequence of parts, use `ComposedFrom(part)` in the same order. If it modifies one base shape, use `DerivedFrom`.

### `tagAdditive` with Another Script

Usually this is `RelatedTo` or `EquivalentTo` with a virtual target. If it is merely another name in the same language, use `Annotations`.

### `sequence` with Empty Elements

An empty element does not automatically mean `Seq([])`: check whether it means no variation selector or inheritance of the base `unicode`. Record the actual value, not a mechanically empty sequence.

### `noCalc`

Do not migrate it as a standalone legacy flag. Decide whether the symbol should participate in totals: `options.count_in_total`. A phantom defaults to `false`.

### `layoutTitles` and `secondName`

These are not new symbol properties. Move them to Fluent rules, `Annotations`, or relation `naming`.

## 7. Examples by File

| File | Recommended approach |
| --- | --- |
| `data_set_20015_ipa.json` | `GroupEntry` for tone bars: shared template, `value_sequence`, `level`, `abbr`, `trigger` variables |
| `data_set_20012_roman.json` | `GroupEntry` for numerals and units; `DerivedFrom` for reversed; `NamesakeOf` for late/early when needed |
| `data_set_20550_chess.json` | `definitions` for the piece list + `GroupEntry`/`MatrixEntry` for colors; shared font and Compose template |
| `data_set_20560_card_suits.json` | `MatrixEntry` for suits and forms; `Seq` for emoji; `PhantomEntry` or `VariationOf` for links to base suits |
| `data_set_20570_playing_cards.json` | `MatrixEntry` for cards × suits; `GroupEntry` for joker/trump |
| `data_set_20590_domino.json` | `MatrixEntry` for values × orientations |
| `data_set_20700_graphical_symbols.json` | `GroupEntry` for block elements with explicit names and recipes |
| `data_set_20520_alchemical_astrological_astronomical.json` | `GroupEntry` for lists; `NamesakeOf`, `RelatedTo`, `DerivedFrom`; `MatrixEntry` for zodiac with overrides |
| `data_set_20600_taoist_yijing_taixuanjing.json` | `GroupEntry` for fixed compositions; `ReferencedEntry` for systematic monogram combinations |
| `data_set_20020_ipa_references.json` | `PhantomEntry` for references and `VariationOf` for small-capital forms |
| `data_set_10040_proxies.json` | `PhantomEntry` for proxy entries |

## 8. Anti-Patterns

- Turning every legacy group into `GroupEntry` without analysis.
- Using `MatrixEntry` for an irregular list merely because it is large.
- Duplicating identical lists instead of using `definitions`.
- Writing `proxy` as `RefTxt`.
- Writing `alterations` as text tags instead of `VariationOf`.
- Writing compound symbols only as strings without `ComposedFrom`.
- Duplicating ICU facts in entries.
- Migrating `noCalc`, `layoutTitles`, `secondName` as mechanical boolean fields.
- Introducing a conditional language for one `CellOverride`.
- Preserving a legacy group boundary when its parts need different generators.

## 9. Completion Checklist

- [ ] Every resulting entry has the correct `value` and normalized `id`.
- [ ] The simplest suitable generator is selected.
- [ ] Repeated lists are hoisted into `definitions`.
- [ ] Shared properties are at the correct level.
- [ ] `VariationOf`, `DerivedFrom`, `ComposedFrom`, `EquivalentTo`, `RelatedTo`, `NamesakeOf` reflect semantics.
- [ ] `proxy` is a `PhantomEntry`, not a textual reference.
- [ ] Localized titles and tags are in `Annotations`.
- [ ] ICU facts are not duplicated.
- [ ] No legacy flags are migrated without semantics.
- [ ] Expansion order and collisions are checked.
