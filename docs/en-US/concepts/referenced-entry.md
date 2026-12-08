<!--
  SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
  SPDX-License-Identifier: MPL-2.0
-->

# Referenced Entry Concept (`ReferencedEntry`, Revision 1)

This document describes `ReferencedEntry`, a generator of ordinary `CharacterEntry` items based on entries selected from the already loaded registry (Revision 1, `2026/12/08`). The complete RON schema and examples are in `docs/referenced_entry_concept.ron`.

## 1. Purpose and Boundary

`ReferencedEntry` is used when generated entries must be based on existing registry entries rather than literal members or axes. Sources are queries over the registry; their results form ordered axes. Each coordinate produces an entry with its own id, value, relations, and properties.

- `GroupEntry` — a literal one-dimensional list.
- `MatrixEntry` — literal Cartesian axes.
- `PhantomEntry` — one existing source entry.
- `ReferencedEntry` — entries found by a registry query.

This is not the Compose input mode: generation runs at load time and creates persistent registry entries before input processing begins.

## 2. Basic Letters × Diacritics

```ron
ReferencedEntry(
	id: "{case}-let-{letter}+{mark}",
	on_existing: KeepExisting,
	sources: [
		Source(
			name: "base",
			select: Entries(
				namespace: "latin",
				where: (collections: ["basic_latin"]),
			),
			expose: ["case", "letter"],
		),
		Source(
			name: "mark",
			select: Entries(
				namespace: "diacritic",
				where: (hidden: false),
			),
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

For `latin:c-let-a` and `diacritic:acute`, this produces `latin:c-let-a+acute` with value `Á` and two `ComposedFrom` relations. If no precomposed form exists, the coordinate is skipped.

## 3. Sources and Selectors

`Source(name, select, expose)` defines an axis over registry entries. The source name is unique within the `ReferencedEntry` and is used by `Ref("name")` and `${name}`.

`Entries` supports:

- `namespace` — optional namespace filter;
- `where.collections` — the entry contains every listed collection;
- `where.hidden` — exact flag match;
- `where.id` — wildcard match against the normalized full id, where `*` matches any sequence of characters and is not a regular expression;
- `order_by: RegistryId` — lexicographic normalized full id order, used by default.

All `where` predicates are ANDed. A source must select at least one entry; an empty source is a load error.

A source sees only already expanded entries from the current set and dependencies declared in `requires.entries`. It cannot select itself or entries generated later in the same set. Referenced-generation cycles are errors.

## 4. Variables and References

`expose` controls which source data is available to templates:

- `expose: ["case", "letter"]` — parts of the declarative identifier;
- `expose: (mark: "local_id")` — a built-in property under a variable name.

Built-ins:

- `id` — normalized full id;
- `local_id` — normalized id without namespace;
- `namespace` — namespace, if present;
- `value` — source value;
- `declarative_id` — complete declarative identifier.

Identifier parts and built-ins may be mixed in one map. Values are available as `{name}` for strings and `Field("name")` for typed insertion. The normalized key is never parsed back: the declarative identifier is read from the source entry.

`Ref("base")` is a typed reference to the selected entry: in `value.parts` it means its value; in `Relation.target`, its normalized id.

`${base}` in `RefTxt` references the source value using ordinary `RefTxt` rules. This is a separate form from `Ref("base")`, although both identify the same entry.

## 5. Value Composition

```ron
value: Compose(
	parts: [Ref("base"), Ref("mark")],
	normalization: Nfc,
	on_missing_precomposed: Skip,
)
```

`parts` is a non-empty ordered list of `Ref("source")`. Source values are concatenated without separators.

`normalization`:

- `Preserve` — keep the sequence as written;
- `Nfc` — apply NFC;
- `Nfd` — apply NFD.

`on_missing_precomposed` applies only with `Nfc` when the result is not a single code point:

- `Skip` — skip the coordinate;
- `KeepSequence` — generate the entry with the sequence;
- `Error` — reject the `ReferencedEntry`.

If NFC produces a different single code point, precomposition is successful. Ordinary grapheme rules apply to the result unless `allow_multi_grapheme` is enabled.

## 6. Yijing Monograms × Monograms

```ron
ReferencedEntry(
	id: "n-sym-digram-{left.name}-{right.name}",
	sources: [
		Source(
			name: "left",
			select: Entries(namespace: "yijing", where: (collections: ["monogram"])),
			expose: ["name"],
		),
		Source(
			name: "right",
			select: Entries(namespace: "yijing", where: (collections: ["monogram"])),
			expose: ["name"],
		),
	],
	value: Compose(parts: [Ref("left"), Ref("right")], normalization: Preserve),
	relations: [
		Relation(type: ComposedFrom, target: Ref("left"), kind: "part"),
		Relation(type: ComposedFrom, target: Ref("right"), kind: "part"),
	],
)
```

For `yin` and `yang`, this produces four entries: `yin-yin`, `yin-yang`, `yang-yin`, and `yang-yang`, each with two ordered `ComposedFrom(part)` relations.

## 7. Collisions and Shared Properties

`on_existing` controls behavior when a generated normalized id already exists:

- `KeepExisting` (default) — keep the existing entry and skip the generated one;
- `Error` — reject the `ReferencedEntry`;
- `Merge` — merge properties using `CharacterSet.merge_policy`, with the existing entry winning scalar conflicts. Existing `value` and `id` never change.

Existing entries are never removed or reordered. Duplicate ids within one `ReferencedEntry` are errors even with `KeepExisting`.

Shared properties match the other generators: `collections`, `ui`, `input`, `relations`, `options`, and `repr`. Precedence is `CharacterSet.defaults` → `ReferencedEntry`. Source properties are not implicitly inherited: only selected values, exposed variables, and explicitly declared relations are used.

## 8. Pipeline and Validation

1. Expand dependencies and earlier entries in the current set.
2. Evaluate source selectors and sort their results.
3. Enumerate coordinates, with the last source changing fastest.
4. Expose variables and resolve the id template.
5. Compose the value and apply `on_missing_precomposed`.
6. Apply `on_existing`.
7. Merge defaults and `ReferencedEntry` properties.
8. Resolve `{name}`, `Field("name")`, `Ref("name")`, and `RefTxt`.
9. Normalize the id and run ordinary registry validation.

`ReferencedEntry` does not consume `value_ranges` and cannot be a `relations` or `${...}` target. Generated entries are ordinary registry entries and may be selected by later sources.

Load errors include duplicate source names, empty sources, unknown `Ref`, unknown exposed parts or built-ins, wrong value types, cycles, invalid id templates, duplicate ids, empty `parts`, invalid composition, `on_existing: Error` finding an existing id, and any ordinary `CharacterEntry` validation failure.
