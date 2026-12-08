<!--
  SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
  SPDX-License-Identifier: MPL-2.0
-->

# Phantom Entry Concept (`PhantomEntry`, Revision 1)

This document describes `PhantomEntry`, a distinct registry exposure of an existing `CharacterEntry` under a new identifier with selective overrides (Revision 1, `2026/12/08`). The complete RON schema is in `docs/phantom_entry_concept.ron`.

## 1. Purpose

`PhantomEntry` is used when the same character value must appear in another input or UI context without duplicating its definition. A typical example is an IPA entry for a Latin, Greek, or punctuation character.

A phantom is not a variation, derived shape, or composition: those facts belong to `relations`. It is also not a `GroupEntry` member or a `MatrixEntry` cell: it reuses one existing entry rather than generating a family from a template.

## 2. Basic Form

```ron
PhantomEntry(
	id: RegistryStrID("n-sym-dental_click"),
	id_schema?: None,
	of: "punctuation:n-sym-vertical_bar",
	merge?: Replace,
	overrides: (
		ui: (
			display_groups: [
				DisplayGroup(tab: "ipa", target: "clicks"),
			],
		),
		input: [...],
		relations: [
			Relation(
				type: EquivalentTo,
				target: "punctuation:n-sym-vertical_bar",
				naming: Source,
			),
		],
		options: (count_in_total: false),
	),
)
```

`of` accepts a raw or normalized identifier. An unqualified source is resolved first in the enclosing set's namespace, then among entries without one.

The source must be a `CharacterEntry`, not another phantom. This prevents phantom chains and makes the origin of inherited data explicit.

## 3. Identity

A phantom has its own declarative `id`, parsed with `id_schema` or the set default. It belongs to the enclosing set's namespace. To expose a character in another namespace, declare the phantom in a set of that namespace and point `of` at the source.

Source identifier roles and automatic `ComposedFrom` relations are not inherited. A phantom is a distinct registry entry addressable by its normalized id from bindings, `RefTxt`, relations, annotations, and localization keys.

## 4. Inheritance and Merge

Inherited by default:

- `value`;
- `repr`;
- `collections`;
- `ui`;
- `input`;
- `options`.

Not inherited:

- `id` and identifier roles;
- `relations`, including automatic `ComposedFrom`;
- the source set's `defaults` as a second layer.

`collections`, `ui`, `input`, and `options` are combined with `overrides` using `CharacterSet.merge_policy` or the phantom's `merge` shorthand (`Replace`/`DeepMerge`). The enclosing set's `defaults` apply only to fields explicitly supplied by `overrides`, not a second time to inherited data.

`relations` are never inherited from the source or defaults. Declare them explicitly:

- `EquivalentTo` — when the phantom is the same character in another domain;
- `ComposedFrom` — when the phantom itself is composed of other entries, not merely because its source has a composition.

## 5. Counting and Validation

A phantom is excluded from `check_duplicate_values` because sharing the source value is its purpose. `options.count_in_total` defaults to `false`; an explicit `true` counts this exposure as well.

Load errors:

- the source is another phantom or cannot be resolved;
- the id's explicit namespace differs from the set namespace or appears in a set without one;
- the normalized id collides with another registry entry;
- any ordinary `CharacterEntry` validation failure after merging.

## 6. Composition

A phantom may inherit a composed value while declaring its own composition:

```ron
PhantomEntry(
	id: RegistryStrID("n-sym-double_qian"),
	of: "yijing:n-sym-trigram-1-qian",
	overrides: (
		relations: [
			Relation(
				type: ComposedFrom,
				target: "yijing:n-sym-trigram-1-qian",
				kind: "part",
			),
			Relation(
				type: ComposedFrom,
				target: "yijing:n-sym-trigram-1-qian",
				kind: "part",
			),
		],
	),
)
```

This declares that the phantom is composed of two Qian trigrams, not that the source trigram itself is composed of those parts. Repeated parts retain their order and are validated as a complete composition.
