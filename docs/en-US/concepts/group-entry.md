<!--
  SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
  SPDX-License-Identifier: MPL-2.0
-->

# Group Entry Concept (`GroupEntry`, Revision 1)

This document describes `GroupEntry`, a compact declaration of an ordered family of character entries sharing a template while allowing member-specific differences (Revision 1, `2026/12/08`). The complete RON schema and examples are in `docs/group_entry_concept.ron`.

## 1. Purpose and Terminology

`GroupEntry` is an item in `CharacterSet.entries` that expands into ordinary `CharacterEntry` items at load time. A `Member` is an element of such a group, not a standalone entry kind in `entries`.

A group has no registry id, value, bindings, or GUI presence of its own. `GroupEntry.id` is a template for generated identifiers. After expansion, the group no longer exists as an independent entity, and all ordinary `CharacterEntry` rules apply to the results.

Do not confuse:

| Construct | Purpose |
| --- | --- |
| `GroupEntry` | Generates several entries from a one-dimensional member list |
| `collections` | Logically classifies existing entries |
| `ui.display_groups` | Places entries in the GUI |
| `MatrixEntry` | Generates a Cartesian product of independent axes and computes values from coordinates |
| `PhantomEntry` | Creates another exposure of an existing entry through inheritance |

## 2. Basic Form

```ron
GroupEntry(
	id_schema?: None,
	id: "n-let-tone_bar_{level}",
	value_sequence?: (start: Cp(0x02E5), step: 1),

	collections?: ["ipa", "tone"],
	ui?: (...),
	input?: [...],
	relations?: [...],
	options?: (...),

	members: [
		Member(
			vars: (
				level: "extra_high",
				abbr: "eh",
				trigger: Key(Latin("7")),
			),
		),
		Member(vars: (level: "high", abbr: "h", trigger: Key(Latin("8")))),
	],
)
```

Shared properties have the same shapes as their `CharacterEntry` counterparts. `value` and `id` are not shared properties: the id comes from the group template, and the value comes from the member, expansion, or `value_sequence`.

`id_schema` selects the schema for every generated entry; a member or expansion may override it. The substituted template is parsed by the selected `CharacterIdSchema` and normalized exactly like an ordinary `RegistryStrID`.

## 3. Reusing Members

`CharacterSet.definitions` stores named typed values. `Use("name")` inserts a definition where its shape is expected; it is not a string template or a new entry kind.

- `GroupEntry.members` accepts a `Member` list;
- `Member.items` and `Member.expand` accept `Item` and `Expansion` lists;
- a single member position accepts a single `Member`.

```ron
definitions: (
	chess_pieces: [
		Member(vars: (piece: "king", abbr: "k")),
		Member(vars: (piece: "queen", abbr: "q")),
		Member(vars: (piece: "rook", abbr: "r")),
	],
),

GroupEntry(
	id: "n-piece-{piece}-white",
	value_sequence: (start: Cp(0x2654), step: 1),
	members: Use("chess_pieces"),
)
```

The same list can be reused by another group with a different id, sequence, or shared properties. Definitions are local to the set and may refer to earlier ones. Unknown names, cycles, and shape mismatches are load errors.

## 4. Variables and Typed Substitutions

`Member.vars` is an ordered map of names to typed values. Supported values are `String`, `Bool`, `Integer`, `Cp`, and types accepted by `CharacterSet.fields`: `Key`, `ModifierIdentifier`, `StateIdentifier`, lists, and nested structures.

Two mechanisms have deliberately different meanings:

| Form | Purpose |
| --- | --- |
| `{name}` | Text interpolation in `id`, `RawTxt`, `RefTxt`, `display_sequence`, and other string-bearing fields |
| `Field("name")` | Typed insertion into `trigger`, `value`, `relations`, a list, or another typed location |

Only values with a canonical string form may appear in `{name}`: `String`, `Bool`, `Integer`, and `Cp`. A code point uses uppercase hexadecimal without `U+` or `0x`. `{{` and `}}` denote literal braces. An unknown variable or a non-stringifiable value is a load error.

`Field("name")` does not convert the value to a string. `OptionalField("name")` omits an absent value using the same rules as `CharacterSet.defaults`. In a group template, `Field` reads the current member's `vars`; in `CharacterSet.defaults`, it reads the set's custom fields. These scopes are never implicitly mixed.

Substitution happens before the resulting `CharacterEntry` is validated. The result is not processed as a template again: braces produced by a variable value do not trigger recursive substitution.

## 4. Member Values

### Explicit Value

`Member(value: ...)` supplies a concrete value and suppresses `value_sequence` for every expansion of that member unless an expansion supplies its own value. This suits irregular data such as Roman numerals.

### Code Point Sequence

`value_sequence(start: Cp(...), step: N)` assigns values to members without an explicit `value`:

$$V_o = \mathrm{start} + o \times \mathrm{step},$$

where $o$ is the **member** offset, defaulting to its zero-based index, not the number of entries already generated. `step` is a non-zero signed integer. Every result must be a Unicode scalar value.

`Member(offset: N)`, `Item(offset: N)`, or `Expansion(offset: N)` replaces the default index. This decouples declaration order from the numeric coordinate: members may be alphabetized while values follow Unicode order. An explicit exception does not shift later members. A member with several expansions also occupies exactly one sequence position.

`Expansion(value_offset: N)` adds an offset to the current member's sequence value. This is useful for a regular case pair: `0` for capital and `0x30` for small. `value_offset` is mutually exclusive with an explicit `value` and requires `value_sequence`.

`GroupEntry` does not consume positions from `CharacterSet.value_ranges`: it has its own value assignment rules.

## 5. Parallel Expansions of One Member

An ordinary `Member` produces one entry. `items` and `expand` supply ordered parallel variants, each producing exactly one entry from the same member. `Item` is shorthand for a variant with only `vars` and optionally `value`/`value_offset`; `Expansion` additionally accepts `id_schema` and `CharacterEntry` properties. `items` and `expand` are mutually exclusive on one member:

```ron
GroupEntry(
	id: "{case}-let-{name}",
	members: [
		Member(
			vars: (name: "az"),
			expand: [
				Expansion(vars: (case: "c"), value: Cp(0x2C00)),
				Expansion(vars: (case: "s"), value: Cp(0x2C30)),
			],
		),
	],
)
```

This is **not a Cartesian product**: expansions are parallel, coordinated descriptions of one member. Independent axes belong to `MatrixEntry`.

`Expansion` may override `vars`, `value`, `value_offset`, `id_schema`, and `CharacterEntry` properties. Its `vars` are merged over the member's `vars`; `None` removes a variable for that expansion. Nested `items`/`expand` lists are forbidden.

Output order is deterministic: member order first, then `items`/`expand` order within each member.

## 6. Merge and Pipeline

Property precedence from lowest to highest:

1. `CharacterSet.defaults`;
2. shared `GroupEntry` properties;
3. `Member` properties;
4. `Item`/`Expansion` properties.

Merging uses `CharacterSet.merge_policy`. Member and expansion `vars` are combined separately before template resolution.

Pipeline:

1. read the group, members, and expansions;
2. merge `vars` and resolve the id template;
3. choose an explicit value or compute one from the member index and `value_offset`;
4. merge defaults and group/member/expansion properties;
5. resolve `{name}` and `Field("name")`;
6. parse and normalize the identifier;
7. resolve references and relations;
8. run ordinary registry validation.

Shared `relations` are allowed and useful for a family of variations or derived forms. Their targets and `kind` may contain `Field(...)`; validation happens after expansion.

## 7. Coverage Examples

- **IPA tone bars:** shared `id`, `value_sequence`, recipe `tn {abbr}`, and a typed `trigger` per member.
- **Roman numerals:** explicit irregular values and `case`/`number` variables; compact `items` need no arithmetic pattern.
- **Chess pieces:** shared font and Compose template, sequence values, and explicit exceptions for pieces outside the main block.
- **Glagolitic and other case pairs:** one member with two `Expansion` items carrying different `case` and values; use `value_offset` for a regular offset.
- **Irregular variations:** shared `VariationOf` with `target: Field("base")` and `kind: Field("variation")`, with explicit values.

## 8. Load Errors

- empty `members` or an empty `items`/`expand` list;
- both `items` and `expand` on one member;
- duplicate variable names or a collision with a native `Member`/`Item`/`Expansion` field;
- unknown `{name}`/`Field("name")`, non-stringifiable interpolation, or a value of the wrong type;
- an identifier that violates the selected schema or a duplicate normalized id;
- zero `step`, a non-`Cp` start, or a result outside the Unicode scalar range;
- `offset` without `value_sequence`, `value_offset` without `value_sequence`, or either offset form together with an explicit `value`;
- both member and expansion values for the same generated entry;
- nested `items`/`expand` or a generated entry without a value;
- any ordinary `CharacterEntry` validation failure after expansion.

A group cannot be a `relations` or `${...}` target: references address only generated entries by their normalized identifiers.
