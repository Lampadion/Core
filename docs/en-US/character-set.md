<!--
  SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
  SPDX-License-Identifier: MPL-2.0
-->

# Character Set Concept (Revision 3)

This document describes the structure and properties of `CharacterSet` in Lampadion (Revision 3, `2026/12/03`). A `CharacterSet` groups character entry definitions into a single loadable unit with inherited defaults, identifier schemas, merge policies, dependency declarations, validation rules, and logical/UI grouping. Sets may or may not have a namespace; sets grouping unrelated characters (such as punctuation or common diacritics) may omit the namespace completely. Entry types accepted inside `entries` are governed by the entry schema and may expand in future revisions.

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
	domain?: (
		id?: "...",
		register?: true,
		logo?: Builtin("..."),
		descendant_of?: "...",
		preview?: "...",
		target_layout_category?: "...",
		label_key?: "...",
	),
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
		repr?: Replace,
		relations?: Replace,
	),
	defaults: (...),
	validation: (
		resolve_relations?: Strict,
		resolve_refs?: Strict,
		value_range?: (0x0000, 0x0000),
		implicit_value_from_range?: false,
		check_qualifier_collisions?: true,
		check_input_conflicts?: Warn,
	),
	display_order?: Manual,
	entries: [...],
)

```

## Metadata (`metadata`)

`metadata` identifies and orders the set:

* `id` — unique set identifier validated at load time, following the `character_set:<name>` form;
* `namespace` — optional shared namespace (`id` and optional `label_key` override) for entries in the set. If omitted, entries must not use a namespace prefix and locale keys are derived without one. Whether the namespace appears in generated titles is controlled by the Fluent pattern (for example, referencing `{ CAPITALIZE(NAMESPACE) }`), so a namespace localization key is only required when used;
* `ui_order` — display priority in the UI (lower values first within the same dependency level, with ties broken lexicographically by `metadata.id`).

## Custom Fields (`fields`)

`fields` declares custom field types once per set so entries can supply concrete values at their root and forward them into `defaults` via `Field(...)` or `OptionalField(...)` (for example, `group: String` forwarded into `DisplayGroup` via `Field("group")`, or `bind` fields forwarded via `Field("bind.id")`, `Field("bind.trigger")`, `OptionalField("bind.modifiers")`, `OptionalField("bind.state")`).

## Domain (`domain`)

`domain` configures an optional input domain associated with the set:

* `id` — unique domain identifier (inferred from the set's namespace if omitted);
* `register` — whether to register the domain in the global domain registry;
* `logo` — UI/icon registry entry (`Builtin("<name>")`, `File("<path>")` — for extensions, a valid SVG relative to `<extension-name>/assets/graphics/icons/...`, or `None`);
* `descendant_of` — references another set's domain to include the current set as a continuation of that domain;
* `preview` — preview text shown in the domain selector;
* `target_layout_category` — target layout category (such as `latin`, `cyrillic`, `hellenic`), allowing non-conflicting domains on different layout categories to stay active simultaneously;
* `label_key` — localization key for the domain (defaults to `<namespace>-label` via the namespace).

## UI Targets (`ui`)

`ui.targets` declares one or more `Target` lists inside a tab:

* `id` — target identifier;
* `of` — parent tab identifier;
* `requires` — target identifiers this target depends on;
* `insert` — placement within the tab's list (`After(...)` or `Before(...)`);
* `label_key` — localization key override (defaults to `<target-key>-label`);
* `groups` — logical `Group` subsections separated in the UI, each with `id`, `order`, and optional `label_key` (defaulting to `<target-key>-<group-key>-label`).

## Dependencies (`requires`)

`requires` declares load-time dependencies resolved before the set is loaded; cycles are a validation error:

* `entries` — sets whose entry definitions must be available to resolve `RefTxt` references and `Relation` targets;
* `ui_groups` — UI tabs and display groups that must be registered before `ui.display_groups` references them.

## Identifier Schema (`id_schema`)

`id_schema` defines how entry identifiers in the set are interpreted and validated. An identifier is written either as a `RegistryStrID` string (`namespace:case-type-common_name+mark+mark`) or as a `DeclarativeID` block (see the character entry concept).

* **Single-schema vs. multi-schema:** A set may define a single `CharacterIdSchema(segments: [...])` or a `(default: "...", schemas: (...))` map where entries choose a schema via `id_schema` (defaulting to the set's default or a sole `default` schema).
* **Segments:** Segments can be `Required("...")`, `Optional("...")`. For a string, the schema defines how hyphen-separated parts are matched to roles (strictly by position); for a block, it defines which part names are schema segments and in what order they must appear. A required segment must be present. An optional segment may be absent: in a string via the `!` marker (or by omission at the end when no unknown parts follow it), in a block by not writing the field.
* **Segments do not limit the content of an identifier:** parts beyond the schema are allowed and are treated as unknown fields. The names `mark` and `unknown<N>` are reserved and cannot be segment names.
* **Variables:** Segment names expose variables (`$type`, `$alphabet`, `$name`, etc.) to Fluent locale patterns.

## Merge Policy (`merge_policy`)

`merge_policy` explicitly specifies how `defaults` combine with entry fields and how `PhantomEntry.overrides` combine with the source entry:

* `collections` — `Union` (preserving first-seen order);
* `ui` — `style` via `DeepMerge` and `display_groups` via `UnionByKey(tab, target, group)`;
* `input` — `Replace` (default), `Append`, or `MergeByModeKind`;
* `repr` — `Replace` (representations are tied to a concrete character value and not inherited);
* `relations` — `Replace` (relations are not inherited across all entries in a set).

## Defaults (`defaults`)

`defaults` provides inherited values for entries in the set (such as `collections`, `ui.style`, `ui.display_groups`, and `input` modes), merged according to `merge_policy`. Fields wrapped in `Field(...)` or `OptionalField(...)` pull values from the entry's declared custom `fields`; unwrapped fields act as fixed defaults that entries cannot override.

## Validation (`validation`)

`validation` configures load-time checks (which may be relaxed in draft sets):

* `resolve_relations` — handling of unresolved `Relation` targets (`Strict`, `Warn`, or `Ignore`);
* `resolve_refs` — handling of unresolved `RefTxt` references (`Strict`, `Warn`, or `Ignore`);
* `value_range` — `(start, end)` code point bounds enforced on every entry's `value`;
* `implicit_value_from_range` — when `true` (and `value_range` is set), assigns `value_range.start + n` to the `n`-th entry without an explicit `value` in declaration order without advancing the counter on explicit values;
* `check_qualifier_collisions` — rejects colliding qualifiers or aliases within the set;
* `check_input_conflicts` — handling of intra-set input binding conflicts (`Warn`, etc.), while cross-set conflicts are handled by the global input resolver.

## Display Order and Entries (`display_order` and `entries`)

`display_order` sets the default GUI ordering mode (`Manual`, `Alphabetical`, `ByIdSchema`, or `ByCodepoint`) applied to `entries`. Inside `entries`, items such as `CharacterEntry` (including bare `Bind` items wrapped into `Mode(default_input_mode, ...)` and `Field`-backed custom fields) and `PhantomEntry` (with `id`, `of`, `merge` — `Replace` or `DeepMerge`, and `overrides` such as `ui` and `input`) define the characters in the set.
