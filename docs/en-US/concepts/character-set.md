<!--
  SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
  SPDX-License-Identifier: MPL-2.0
-->

# Character Set Concept (Revision 3)

This document describes the structure and properties of `CharacterSet` in Lampadion (Revision 3, `2026/12/08`). A `CharacterSet` groups character entry definitions into a single loadable unit with inherited defaults, identifier schemas, merge policies, dependency declarations, automatic value assignment, validation rules, and logical/UI grouping. Sets may or may not have a namespace; sets grouping unrelated characters (such as punctuation or common diacritics) may omit the namespace completely. Entry types accepted inside `entries` are governed by the entry schema and may expand in future revisions.

## General Conventions

- **Optional fields:** Marking fields with `?` in prose or examples is used solely for documentation purposes to indicate that a field is optional, and is not part of RON syntax. A field is considered optional when it has a default value.

## Structure of `CharacterSet`

```ron
CharacterSet(
	metadata: (
		id: "...",
		namespace?: (
			id: "...",
			label_key?: "...",
		),
		ui_order: 10,
	),
	fields: (...),
	definitions?: (...),
	ui?: (
		targets?: [
			Target(
				id: "...",
				of: "...",
				requires?: [...],
				insert?: After("..."),
				label_key?: "...",
				groups?: [
					Group(
						id: "...",
						order: 10,
						label_key?: "...",
					),
				],
			),
		],
	),
	requires: (
		entries?: [...],
		ui_groups?: [...],
	),
	id_schema: CharacterIdSchema(
		segments: [...],
	),
	merge_policy: (
		collections?: Union,
		ui?: (
			style?: DeepMerge,
			display_groups?: UnionByKey(tab, target, group),
		),
		input?: Replace,
		options?: DeepMerge,
	),
	defaults: (...),
	value_ranges?: [(0x0000, 0x0000)],
	validation: (
		resolve_relations?: Strict,
		resolve_refs?: Strict,
		check_relation_collisions?: Strict,
		check_input_conflicts?: Warn,
		check_display_groups?: Strict,
		check_graphemes?: Strict,
		check_unassigned_codepoints?: Warn,
		check_normalization_changes?: Warn,
		check_duplicate_values?: Warn,
	),
	display_order?: Manual,
	entries: [...],
)
```

## Metadata (`metadata`)

`metadata` identifies and orders the set:

- `id` — unique set identifier validated at load time;
- `namespace` — optional shared namespace (`id` and optional `label_key` override) for entries in the set. If omitted, entries must not use a namespace prefix and locale keys are derived without one. Whether the namespace appears in generated titles is controlled by the Fluent pattern (for example, referencing `{ CAPITALIZE(NAMESPACE) }`), so a namespace localization key is only required when used;
- `ui_order` — display priority in the UI (lower values first within the same dependency level, with ties broken lexicographically by `metadata.id`).

## Custom Fields (`fields`)

`fields` declares custom field types once per set so entries can supply concrete values at their root and forward them into `defaults` via `Field(...)` or `OptionalField(...)` (for example, `group: String` forwarded into `DisplayGroup` via `Field("group")`, or `bind` fields forwarded via `Field("bind.id")`, `Field("bind.trigger")`, `OptionalField("bind.modifiers")`, `OptionalField("bind.state")`). A custom field only carries a value: there are no expressions or substitutions into strings.

- **Types:** a field type is `String`, `Bool`, `Integer`, a list `[T]`, a nested structure `( name: T, ... )`, or the name of any entry concept type that can be written as a value (for example `Key`, `ModifierIdentifier`, `StateIdentifier`). A type does not say whether the field is optional: that is decided by the place where it is used.
- **Paths:** `Field("bind.id")` follows declared structures through a dot. A path that does not exist in `fields` is a load error of the set. List elements cannot be addressed by index: a path to a list field forwards the whole list.
- **Required and optional values:** `Field(path)` requires a value; if the entry does not supply it, the entry fails to load and the error names the entry and the path. `OptionalField(path)` leaves the place it stands in out when the value is absent: a structure field stays unset, a list element is dropped.
- **Evaluation:** the `Field` and `OptionalField` items of a default are evaluated only if that default takes part in the merge. If the value of the entry replaces it (for example, the entry writes its own `input` under `input: Replace`), they are not evaluated, so an entry that needs no bindings writes `input: []`. Fields are evaluated first, then `merge_policy` is applied.
- **Names:** a custom field name must not coincide with a native root field of `CharacterEntry` or with another custom field. A root field of an entry that is neither native nor declared in `fields` is a load error, so that a typo is not silently ignored.
- A value is checked against the declared type at load time, and `Field(...)` and `OptionalField(...)` are valid only in `defaults`.

## Shared Definitions (`definitions`)

`definitions` declares named typed values reused by entries in the set through `Use("name")`. They are not registry entries or textual templates: the value is inserted with shape checking before `GroupEntry` or `MatrixEntry` expansion.

Accepted shapes and use sites:

- a `Member` list — in `GroupEntry.members`;
- an `Item` or `Expansion` list — in `Member.items` or `Member.expand`;
- an `Axis` list — in `MatrixEntry.axes`;
- an `AxisItem` list or `Range` — in `Axis.items`;
- a single `Member`, `Item`, `Expansion`, `Axis`, or `AxisItem` — in the corresponding single-value position.

A definition may refer to an earlier one through `Use("earlier")`. Duplicate or unknown names, cycles, and shape mismatches are load errors. Definitions are local to the set; there is no implicit cross-set reuse.

## UI Targets (`ui`)

`ui.targets` declares one or more `Target` lists inside a tab:

- `id` — target identifier;
- `of` — parent tab identifier;
- `requires` — target identifiers this target depends on;
- `insert` — placement within the tab's list (`After(...)` or `Before(...)`);
- `label_key` — localization key override (defaults to `<target-key>-label`);
- `groups` — logical `Group` subsections separated in the UI, each with `id`, `order`, and optional `label_key` (defaulting to `<target-key>-<group-key>-label`).

## Dependencies (`requires`)

`requires` declares load-time dependencies resolved before the set is loaded; cycles are a validation error:

- `entries` — sets whose entry definitions must be available to resolve `RefTxt` references and `Relation` targets;
- `ui_groups` — UI tabs and display groups that must be registered before `ui.display_groups` references them.

## Identifier Schema (`id_schema`)

`id_schema` defines how entry identifiers in the set are interpreted and validated. An identifier is written either as a `RegistryStrID` string (`namespace:case-type-common_name+mark+mark`) or as a `DeclarativeID` block (see the character entry concept).

- **Single-schema vs. multi-schema:** A set may define a single `CharacterIdSchema(segments: [...])` or a `(default: "...", schemas: (...))` map where entries choose a schema via `id_schema` (defaulting to the set's default or a sole `default` schema).
- **Segments:** Segments can be `Required("...")`, `Optional("...")`. For a string, the schema defines how hyphen-separated parts are matched to roles (strictly by position); for a block, it defines which part names are schema segments and in what order they must appear. A required segment must be present. An optional segment may be absent: in a string via the `!` marker (or by omission at the end when no unknown parts follow it), in a block by not writing the field.
- **Segments do not limit the content of an identifier:** parts beyond the schema are allowed and are treated as unknown fields. The names `mark` and `unknown<N>` are reserved and cannot be segment names.
- **Variables:** Segment names expose variables (`$type`, `$alphabet`, `$name`, etc.) to Fluent locale patterns.

## Merge Policy (`merge_policy`)

`merge_policy` explicitly specifies how `defaults` combine with entry fields and how `PhantomEntry.overrides` combine with the source entry. It is the only rule for combining a default with an entry value: `Field(...)` is just a source of a value and does not decide whether the entry may override anything. Where a strategy has to choose one of two values, the entry value wins; for a phantom, its override wins. The phantom's `merge` field selects the policy for its overrides; otherwise the set policy is used. `Replace` and `DeepMerge` are shorthand for replacing or recursively merging each supplied override field.

- `collections` — `Union` (preserving first-seen order);
- `ui` — `style` via `DeepMerge` and `display_groups` via `UnionByKey(tab, target, group)` (an absent `group` is a value of the key like any other);
- `input` — `Replace` (default, the entry's `input` fully replaces the default one), `Append` (the entry's modes follow the default ones; a repeated `id` within a mode is a load error), or `MergeByModeKind` (modes are identified by kind and identifier, such as `Domain("ipa")` or `IME("vietnamese")`, `Bind` and `InputSequence` items are merged by `id` with the entry winning, and modes present on one side only are kept);
- `options` — `DeepMerge` (field by field).

`repr` and `relations` are not configurable and are never inherited from `defaults` (a representation is tied to a concrete character value, and inherited relations would be the same for every entry of the set). A phantom inherits the source's `value` and `repr`, but not its `relations`; the phantom's own relations are declared in `overrides`. The enclosing set's `defaults` are not applied a second time to inherited source data and apply only to fields explicitly supplied by `overrides`.

## Defaults (`defaults`)

`defaults` provides inherited values for entries in the set (such as `collections`, `ui.style`, `ui.display_groups`, `input` modes, and `options`), merged according to `merge_policy`. Fields wrapped in `Field(...)` or `OptionalField(...)` pull values from the entry's declared custom `fields`, following the rules in “Custom Fields”.

## Value Ranges (`value_ranges`)

`value_ranges` is a list of `(start, end)` code point ranges (both ends inclusive) that assign `value` automatically to entries that do not declare one. Writing the field is what enables the feature; without it `value` is required in every entry.

The ranges are used in the listed order and the code points of each range in ascending order, so several ranges let one set cover blocks separated by gaps of any size. Entries are processed in declaration order with a single position in the ranges: an entry without `value` receives the code point at the current position and the position moves on, while an entry with an explicit `value` does not move the position, so the next entry without `value` receives the code point this entry would have received. For example, with ranges `[(0x16A0, 0x16FF)]` and entries A (no value), B (`Cp(0x16D7)`), and C (no value), the result is A → `0x16A0`, B → `0x16D7`, C → `0x16A1`.

The ranges only assign values: they do not restrict explicit values, and assigned code points are not checked here (see `check_unassigned_codepoints` and `check_duplicate_values`). Only `CharacterEntry` items consume range positions; phantoms inherit their source value, and generators define their own value rule. Range endpoints must be Unicode scalar values (not surrogates), with `start <= end`; running out of ranges is a load error.

## Validation (`validation`)

`validation` configures load-time checks.

The following are invariants: they are always load errors and cannot be relaxed. Identifier, relation-graph and `NamesakeOf` checks apply to the entire loaded registry, not only to this set:

- two entries with the same normalized identifier;
- cycles in the directed graph of `VariationOf`, `DerivedFrom` and `ComposedFrom`, including automatic relations;
- two entries with the same `NamesakeOf` `(target, kind)`;
- `!` on a `Required` identifier segment, or fewer identifier parts than `Required` segments;
- custom field violations: a `Field` or `OptionalField` path that does not exist in `fields`, a custom field name that coincides with a native root field or another custom field, a root field of an entry that is neither native nor declared in `fields`, a value that does not match its declared type, and a required `Field` without a value in the entry;
- definition violations: a duplicate or unknown name, a `Use` cycle, or a value whose shape does not match the use site;
- an entry without `value` in a set that declares no `value_ranges`, and `value_ranges` that run out before every `CharacterEntry` without `value` has received a code point; a reversed range or an endpoint that is not a Unicode scalar value;
- a phantom whose source is another phantom or cannot be resolved;
- an entry id whose explicit namespace differs from the set namespace, or any namespace prefix in a set that has none.

All other rules use one severity scale: `Strict` (reject the set), `Warn` (log a warning and continue), or `Ignore`. There is no draft flag: a set is relaxed by lowering the severity of individual rules.

- `resolve_relations` — handling of unresolved `Relation` targets; a target with `exists: false` is intentionally virtual and is not unresolved, while `exists: true` must resolve; `VariationOf` and `ComposedFrom` always require an existing target;
- `resolve_refs` — handling of unresolved `RefTxt` references;
- `check_relation_collisions` — two entries with the same `(type, target, kind)` in `VariationOf` or `DerivedFrom`; for `ComposedFrom`, the complete ordered composition of `(target, kind)` is compared rather than an individual relation, so sharing a base or part is not a collision. Automatic relations are included after expansion, and the check applies across the loaded registry;
- `check_input_conflicts` — intra-set input conflicts: the same mode (kind and identifier), trigger, modifiers, and state in two `Bind` items, or an identical `sequence` in two `InputSequence` items of the same mode (a sequence that is a prefix of another is not a conflict); cross-set conflicts are handled by the global input resolver;
- `check_display_groups` — every `DisplayGroup` must refer to a tab, a target, and (if given) a group that exist: declared in the set's `ui.targets` or provided by `requires.ui_groups`;
- `check_graphemes` — every value must form exactly one grapheme cluster unless the entry sets `options.allow_multi_grapheme`;
- `check_unassigned_codepoints` — code points of a value that are unassigned according to ICU, including code points assigned from `value_ranges`;
- `check_normalization_changes` — an entry whose normalization replaces its single code point with a different one (for example, U+212B → U+00C5) and that is not marked `Preserve`;
- `check_duplicate_values` — two `CharacterEntry` items of the set whose values are equal after normalization (an entry with `Preserve` is compared as written); phantoms are excluded because sharing the source value is their purpose; conflicts across sets are not checked here.

## Display Order and Entries (`display_order` and `entries`)

`display_order` sets the default GUI ordering mode applied to `entries`:

- `Manual` — the order of the `entries` array;
- `Alphabetical` — by the localized title of the entry in the active interface locale using ICU collation, evaluated when the list is displayed;
- `ByIdSchema` — by the values of the identifier segments, in the order of the segments of the entry's schema;
- `ByCodepoint` — by the code points of the entry's value.

Inside `entries`, items such as `CharacterEntry` (including custom fields forwarded via `Field`) and `PhantomEntry` (with `id`, optional `id_schema`, `of`, `merge` — `Replace` or `DeepMerge`, and `overrides` such as `ui`, `input`, `relations` and `options`) define the characters in the set. A phantom's `id` belongs to the enclosing set's namespace, while its source may belong to another namespace.

Shared `definitions` are expanded through `Use(...)` before generator processing.

`GroupEntry` is another accepted item: it expands an ordered `members` list into ordinary `CharacterEntry` items using an `id` template, typed `vars`, and value rules. Property precedence is `CharacterSet.defaults` → group → `Member` → `Item`/`Expansion`, using the set's `merge_policy`. A group does not consume `value_ranges` and does not exist as a standalone registry entry. See `group-entry.md`.

`MatrixEntry` expands the Cartesian product of ordered axes into ordinary `CharacterEntry` items. Property precedence is `CharacterSet.defaults` → matrix → matching `CellOverride` items in declaration order. Values are computed by a typed expression from coordinates; `exclude` removes missing combinations. A matrix does not consume `value_ranges` and does not exist as a standalone registry entry. See `matrix-entry.md`.

`ReferencedEntry` expands sources selected from the already loaded registry into ordinary `CharacterEntry` items. Property precedence is `CharacterSet.defaults` → `ReferencedEntry`; with `on_existing: Merge`, properties are merged into the existing entry, which wins scalar conflicts and keeps its `value` and `id`. Sources see only already expanded entries and dependencies from `requires.entries`. See `referenced-entry.md`.
