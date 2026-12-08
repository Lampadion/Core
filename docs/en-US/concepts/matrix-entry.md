<!--
  SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
  SPDX-License-Identifier: MPL-2.0
-->

# Matrix Entry Concept (`MatrixEntry`, Revision 1)

This document describes `MatrixEntry`, a generator of a Cartesian family of ordinary `CharacterEntry` items from ordered axes and a typed value rule (Revision 1, `2026/12/08`). The complete RON schema and examples are in `docs/matrix_entry_concept.ron`.

## 1. Purpose and Boundary

`MatrixEntry` is used when entries form a Cartesian product of independent axes and their values can be computed from coordinates. One entry can replace 52 basic Latin letters (`26 × 2`) or a grid of mathematical alphabets.

- `GroupEntry` — a one-dimensional list with independent values and parallel variants.
- `MatrixEntry` — a coordinate grid with computed values.
- `PhantomEntry` — another exposure of an existing entry.
- Referenced generation across the existing registry and `PackedRange` are separate concepts outside this model.

A matrix has no registry id, value, or GUI presence of its own. Expansion produces ordinary `CharacterEntry` items subject to all existing rules.

## 2. Basic Latin

```ron
MatrixEntry(
	id: "{case}-let-{letter}",
	axes: [
		Axis(
			name: "letter",
			items: Range(start: "a", end: "z", step: 1),
		),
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

This produces `A…Z` and `a…z`: each case supplies its `base`, and the letter index from 0 to 25 is added.

Axes are ordered; the last axis changes fastest (row-major). With axes `[letter, case]`, the output order is **`A a, B b, C c, …, Z z`**, not `A…Z` followed by `a…z`. Reversing the axes would produce the latter. Output order is deterministic.

## 3. Reusing Axes

`CharacterSet.definitions` stores named typed values. `MatrixEntry.axes` accepts an `Axis` list; `Axis.items` accepts an `AxisItem` list or `Range`; a single axis position accepts a single `Axis`. `Use("name")` inserts the value with shape checking before coordinates are expanded.

```ron
definitions: (
	card_ranks: [
		AxisItem(vars: (rank: "ace", abbr: "a")),
		AxisItem(vars: (rank: "two", abbr: "2")),
		AxisItem(vars: (rank: "three", abbr: "3")),
	],
	card_suits: [
		AxisItem(vars: (suit: "spades", abbr: "s"), base: Cp(0x1F0A1)),
		AxisItem(vars: (suit: "hearts", abbr: "h"), base: Cp(0x1F0B1)),
	],
),

MatrixEntry(
	id: "n-card-{rank}-{suit}",
	axes: [
		Axis(name: "rank", items: Use("card_ranks")),
		Axis(name: "suit", items: Use("card_suits")),
	],
	value: AddCodePoint(
		base: AxisValue(axis: "suit", field: "base"),
		offset: AxisIndex("rank"),
		step: 1,
	),
)
```

The same rank list can be reused by other matrices and, when the shape is appropriate, by `GroupEntry`. Definitions may refer to earlier ones; unknown names, cycles, and shape mismatches are load errors.

## 4. Axes and Coordinates

### `Range(start, end, step)`

An inclusive arithmetic range of Unicode scalar values or signed integers. A compact one-scalar string (`"a"`) is equivalent to `Chr('a')`. `step` is a non-zero signed integer, and the range direction must agree with its sign.

Each range item receives:

- `vars.<axis name>` — the current value;
- `index` — the zero-based position;
- `offset = index × step` — the distance from the start.

Thus `Range("a", "z", 1)` needs no 26 handwritten items.

### `AxisItem`

```ron
AxisItem(
	key?: "capital",
	vars: (case: "c", recipe: "RN"),
	base?: Cp(0x0041),
	offset?: 0,
)
```

`vars` contains typed coordinate variables, like `Member.vars` in `GroupEntry`. `base` is the dedicated value read by `AxisValue`; other numeric fields may be declared in `vars`.

`key` is a stable selector for `CellOverride.where` and `exclude`. If omitted, the string form of `vars.<axis name>` is used, falling back to the item index. Keys are unique within an axis. Forms differing by case use compound keys such as `math_script_c` and `math_script_s`.

`AxisIndex(axis)` always returns the zero-based item index. `AxisOffset(axis)` returns the explicit or range-computed offset.

### Explicit Names with Computed Offsets: Cyrillic

An item name need not be a single scalar or follow an arithmetic pattern. `vars.letter` supplies the identifier fragment, while `AxisIndex("letter")` independently returns the item position:

```ron
MatrixEntry(
	id: "{case}-let-{letter}",
	axes: [
		Axis(
			name: "letter",
			items: [
				AxisItem(vars: (letter: "a")),
				AxisItem(vars: (letter: "b")),
				AxisItem(vars: (letter: "v")),
				AxisItem(vars: (letter: "g")),
				AxisItem(vars: (letter: "d")),
				AxisItem(vars: (letter: "ye")),
				AxisItem(vars: (letter: "zh")),
				// ... z, i, j, k, l, m, n, o, p, r, s, t, u, f, h, ts, ch, sh ...
				AxisItem(vars: (letter: "shch")),
				AxisItem(vars: (letter: "yer")),
				AxisItem(vars: (letter: "yeri")),
				AxisItem(vars: (letter: "e")),
				AxisItem(vars: (letter: "yu")),
				AxisItem(vars: (letter: "ya")),
			],
		),
		Axis(
			name: "case",
			items: [
				AxisItem(vars: (case: "c"), base: Cp(0x0410)),
				AxisItem(vars: (case: "s"), base: Cp(0x0430)),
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

`zh` has index 5 and produces `U+0416`/`U+0436`; `shch` has index 26 and produces `U+0429`/`U+0449`; `ya` has index 32 and produces `U+042F`/`U+044F`. A name never becomes an offset by itself.

If a Unicode gap requires a different offset, declare it explicitly: `AxisItem(vars: (letter: "yo"), offset: 6)`. `AxisOffset` then returns 6, while `AxisIndex` still returns the actual item position. Use `AxisOffset` in `AddCodePoint` for such a grid.

The complete 33-item list is in `docs/matrix_entry_concept.ron`.

## 4. Typed Computation

There are no string formulas. The small expression model contains:

| Expression | Meaning |
| --- | --- |
| `Int(n)` | Signed integer literal for arithmetic |
| `Cp(n)` | Code point as an entry value |
| `AxisIndex("letter")` | Zero-based index of the current axis item |
| `AxisOffset("letter")` | Explicit or computed offset |
| `AxisValue(axis: "case", field: "base")` | Typed value from the current `AxisItem` |
| `Add(a, b, ...)` | Sum of one or more numeric expressions |
| `Mul(a, b, ...)` | Product of two or more numeric expressions |
| `AddCodePoint(base, offset, step)` | Shorthand for `Add(base, Mul(offset, Int(step)))` |

`AddCodePoint` is the preferred compact form for ordinary Unicode runs. General `Add`/`Mul` express other regularities without introducing a scripting language.

Intermediate arithmetic is checked signed 64-bit. Overflow, non-numeric operands, and results outside the Unicode scalar range are load errors. There are no floating-point values, conditionals, loops, string expressions, or user-defined functions.

## 5. Mathematical Alphabets and Exceptions

The `form` axis contains items with `case`, `variation`, and a starting `base`; the `letter` axis is the `a…z` range. The formula is the same as for basic Latin:

```ron
value: AddCodePoint(
	base: AxisValue(axis: "form", field: "base"),
	offset: AxisIndex("letter"),
	step: 1,
)
```

The relation to the base letter is declared once:

```ron
relations: [
	Relation(
		type: VariationOf,
		target: "latin:{case}-let-{letter}",
		kind: Field("variation"),
	),
]
```

Unicode exceptions are point overrides:

```ron
overrides: [
	CellOverride(
		where: (form: "math_script_c", letter: "b"),
		value: Cp(0x212C),
	),
	CellOverride(
		where: (form: "math_script_c", letter: "h"),
		value: Cp(0x210B),
	),
]
```

They do not change coordinates or shift other cell values.

## 6. Selectors, `overrides`, and `exclude`

`where` and `exclude` entries are partial `axis → AxisItem.key` maps. Unspecified axes are wildcards. An unknown axis or key is an error.

`CellOverride` can:

- replace `value` and `id_schema`;
- merge `collections`, `ui`, `input`, `relations`, `options`, and `repr` using `CharacterSet.merge_policy`;
- add or replace typed `vars` used by templates and `AxisValue`;
- replace the computational `base` and `offset`.

Coordinate identity is not overridden: axis keys, `index`, and the selector remain stable. Changing `vars`/`base`/`offset` affects the generated entry, not which cell the override matches. This permits a whole form to use a different starting point without splitting the matrix.

Several overrides may target one cell and apply in declaration order. An override or exclusion matching no cell is an error. An excluded cell cannot be reintroduced by an override.

`exclude` applies before value evaluation and overrides.

## 7. Shared Properties and Substitutions

Precedence:

1. `CharacterSet.defaults`;
2. `MatrixEntry` properties;
3. matching `CellOverride` items in declaration order.

`{name}` interpolates strings from the current coordinate's `vars`. `Field("name")` inserts a typed value. The rules match `GroupEntry`, with the current cell as scope. `AxisIndex`, `AxisOffset`, and `AxisValue` are available only in the value expression and are not implicit string variables.

## 8. Pipeline and Validation

1. Expand axes into items with `vars`, `index`, and `offset`.
2. Enumerate coordinates in axis order, with the last axis changing fastest.
3. Remove excluded coordinates.
4. Evaluate values.
5. Merge defaults, matrix properties, and overrides.
6. Resolve substitutions.
7. Parse and normalize identifiers.
8. Resolve references and relations, then run ordinary registry validation.

A matrix does not consume `CharacterSet.value_ranges` and cannot be a `relations` or `${...}` target.

Load errors include duplicate axis names and keys, empty axes, invalid ranges, unknown axes/fields, non-numeric operands, overflow, results outside Unicode, unknown variables, wrong substitution types, selectors without matches, duplicate identifiers, and any ordinary `CharacterEntry` validation failure.
