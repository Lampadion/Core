<!--
  SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
  SPDX-License-Identifier: MPL-2.0
-->

# Entry Identifier and Localization

This document describes the role the entry identifier (`CharacterEntry.id`) plays in localization: from its form in a character set file to Fluent keys. It exists so that set authors, mod authors, and translators share the same understanding of what carries meaning in an identifier, what does not, and at which stage.

The document describes **only the role of the identifier**. There is no localization generator concept or code yet, so this document does not define how segment values turn into words in the target language. See [Out of scope](#out-of-scope).

Related documents: `character-entry.md` (the `id`, `id_schema`, and `relations` fields), `character-set.md` (the `id_schema` block and `metadata.namespace`), `locale.md` (Fluent keys and patterns), `terms.md` (terminology).

## Contents

- [Entry Identifier and Localization](#entry-identifier-and-localization)
  - [Contents](#contents)
  - [1. Core principles](#1-core-principles)
  - [2. Overview](#2-overview)
  - [3. Stage 1. Writing the identifier: two forms](#3-stage-1-writing-the-identifier-two-forms)
    - [`RegistryStrID`: a string](#registrystrid-a-string)
    - [`DeclarativeID`: a block with explicit roles](#declarativeid-a-block-with-explicit-roles)
    - [Which form to use](#which-form-to-use)
  - [4. Stage 2. Namespace](#4-stage-2-namespace)
  - [5. Stage 3. Schema selection](#5-stage-3-schema-selection)
  - [6. Stage 4. Bringing the identifier to declarative form](#6-stage-4-bringing-the-identifier-to-declarative-form)
    - [From a string](#from-a-string)
    - [From a block](#from-a-block)
    - [Naming qualifiers and variations are not marks](#naming-qualifiers-and-variations-are-not-marks)
  - [7. Stage 5. Relations produced by the identifier](#7-stage-5-relations-produced-by-the-identifier)
  - [8. Stage 6. Normalization and the registry key](#8-stage-6-normalization-and-the-registry-key)
  - [9. Stage 7. Variables for patterns](#9-stage-7-variables-for-patterns)
  - [10. Stage 8. Fluent keys](#10-stage-8-fluent-keys)
    - [Conversion rule](#conversion-rule)
    - [Collision checking](#collision-checking)
    - [Kinds of keys](#kinds-of-keys)
  - [11. What the identifier does not do](#11-what-the-identifier-does-not-do)
  - [12. Summary of stages](#12-summary-of-stages)
  - [Out of scope](#out-of-scope)

---

## 1. Core principles

- **An identifier has two roles.** The *registry string identifier* is a single key used to refer to an entry wherever an identifier is needed: bindings, `${...}` references, relations, Fluent keys, GUI display. The *declarative identifier* is an ordered set of parts with explicitly named roles; initialization and the localization generator use it.
- **A registry string identifier does not have to be normalized.** In a file it may be written in raw form (`c-lig-ae+acute`) and is normalized afterwards. The final key in the store is always the normalized one.
- **A normalized identifier is never parsed back.** Roles come from the declarative identifier and are not recovered from the key string.
- **Inside an entry, `id` is stored in declarative form.** Any entry written as a string is brought to declarative form according to its schema at load time.
- **Segment roles answer the question “what kind of character is this”.** For example, the case (`c`, `s`), the type (`let`, `lig`, `dig`), and the name. Structural connections between characters are defined by `relations`. Localization uses both together.
- **A namespace is optional.** An entry without a namespace is valid; its identifier has no prefix.

## 2. Overview

```mermaid
flowchart LR
    SRC["id in the file<br/>RegistryStrID or DeclarativeID"]:::io
    NS["Namespace<br/>from metadata"]:::core
    SCH["Schema selection<br/>id_schema"]:::core
    DEC["Declarative form<br/>roles + marks + unknown"]:::data
    REL["Auto relations<br/>ComposedFrom"]:::core
    NORM["Normalization<br/>latin:c_lig_ae_acute"]:::data
    VARS["Pattern variables<br/>$case, $type, $name"]:::core
    KEY["Fluent key<br/>latin-c-lig-ae-acute"]:::io

    SRC --> NS --> SCH --> DEC
    DEC --> REL
    DEC --> VARS
    DEC --> NORM --> KEY

    classDef core fill:#fef3c7,stroke:#e2b041,color:#78350f
    classDef data fill:#dcfce7,stroke:#16a34a,color:#14532d
    classDef io fill:#f3f4f6,stroke:#6b7280,color:#111827
```

Both the normalized key and the pattern variables come from the declarative form. The Fluent key is built from the normalized key.

## 3. Stage 1. Writing the identifier: two forms

The `id` field accepts one of two variants:

```ron
id: RegistryStrID("c-let-a+breve+acute"),

id: DeclarativeID((
    case: "c",
    type: "let",
    common_name: "a",
    mark: ["breve", "acute"],
)),
```

### `RegistryStrID`: a string

General form:

```text
namespace:case-type-common_name+mark+mark
```

- segments are separated by a **hyphen**;
- **`+`** introduces marks; currently these are only diacritics (in the old DSL-KeyPad the separator was `__`);
- **`_`** inside a part is an ordinary character of the name (`elder_futhark`, `solidus_long`) and does not separate parts;
- **`!`** in the position of an `Optional` segment means “this segment is absent” (the skip marker): `rune-!-ansuz`;
- the `namespace:` prefix is normally not written; the namespace is added from the set metadata (see stage 2). An explicit prefix is allowed only when it matches the set namespace; a different prefix is a load error. A set without a namespace rejects every prefixed entry id.

The same string is used in references: `relations.target` and `${...}` accept both the raw and the normalized form. An unqualified reference is resolved first in the referencing set's namespace, then among entries without a namespace; if both exist, the namespaced entry wins. A set without a namespace resolves an unqualified reference only among entries without one. An explicit namespace selects exactly that namespace.

A string can be resolved unambiguously only by position, so it has limitations a block does not have (see stage 4).

### `DeclarativeID`: a block with explicit roles

A block is an **ordered list of pairs** “part name → value”. The order in the block is the order of the identifier parts.

- A part whose name matches a schema segment gets that segment's role.
- A part that is not in the schema is an *unknown field*. Unknown fields are allowed in any number and in any position, including between schema segments. What to do with them is up to the loader and the localization generator, based on keys and patterns.
- `mark` is the list of marks in order of application; it comes last. The name is reserved for this list and cannot be used as an ordinary unknown field.
- An optional segment is simply not written; no marker is needed.

If `ron` cannot read such a structure while preserving order, the fallback is a list of pairs: `DeclarativeID([(case: "c"), (type: "let"), ...])`. The meaning is the same.

### Which form to use

| | `RegistryStrID` | `DeclarativeID` |
| --- | --- | --- |
| Brevity | yes; suits large sets and mod authors | longer |
| Part roles | derived from the schema by position | stated explicitly |
| Optional segment in the middle | only via `!` | simply not written |
| Unknown parts | only after the schema segments | anywhere, with any names |
| References to an entry | yes | no; references always use a string |

## 4. Stage 2. Namespace

The namespace is set by `CharacterSet.metadata.namespace`. It is **not a segment** of the identifier and is not written in the block: the loader prepends it to the identifier with `:`.

```text
set: namespace = latin, entry: c-lig-ae+acute
→ latin:c-lig-ae+acute
```

- A namespace is optional. A set of unrelated characters (punctuation, common diacritics) may omit it; its entries then have no prefix and are available at the global level (for example, `dotted_circle` is used without a namespace).
- Several sets may share the same namespace.
- In localization the namespace takes part **only if a pattern references it explicitly** (for example, `{ CAPITALIZE(NAMESPACE) }`). For the entry itself it acts as the key prefix.

## 5. Stage 3. Schema selection

To understand the roles of the parts, the loader must know which segments to expect. That is defined by the **identifier schema** (`CharacterIdSchema`) from `CharacterSet.id_schema`:

- a set may have one schema or several named schemas;
- an entry selects a schema with the `id_schema` field; if omitted, the set's default schema is used (or the single schema named `default`);
- an entry **cannot declare its own schema** inline: all schemas must be known to the loader in advance to validate identifiers, collisions, localization keys, and mod compatibility.

Segments in a schema are declared as `Required("...")` or `Optional("...")`. They **do not limit** the content of an identifier: unknown parts are allowed beyond them.

Example for Latin:

```ron
id_schema: CharacterIdSchema(
    segments: [
        Required("case"),
        Required("type"),
        Required("common_name"),
    ],
)
```

Example for Germanic runes (they have no case, so `case` is not needed):

```ron
id_schema: CharacterIdSchema(
    segments: [
        Required("type"),
        Optional("alphabet"),
        Required("name"),
    ],
)
```

The names `mark` and `unknown<N>` (`unknown1`, `unknown2`, …) are reserved: no schema segment may have such a name.

## 6. Stage 4. Bringing the identifier to declarative form

At this stage every entry, regardless of how it was written, gets an internal declarative `id`.

### From a string

Parsing is strictly positional:

1. The marks after `+` are split off; they become the `mark` field.
2. The remainder is split by hyphens.
3. Parts are matched to schema segments in order. The `!` marker skips an `Optional` segment.
4. Parts remaining after the last schema segment get the names `unknown1`, `unknown2`, and so on, in order.

Consequences of positional parsing:

- `!` is allowed only in the position of an `Optional` segment; on a `Required` segment it is a load error.
- An `Optional` segment at the end may simply be omitted if no unknown parts follow it. In all other cases the skip must be explicit: `rune-ansuz` would be parsed as `type=rune`, `alphabet=ansuz`, with the required `name` missing, which is an error; the correct form is `rune-!-ansuz`.
- If there are fewer parts than required segments, it is a load error.
- Unknown parts are possible only after the schema segments. An unknown field in the middle can only be set with a block.

Example (`c-let-t-thorn`, schema `case`, `type`, `common_name`):

```text
case → c,  type → let,  common_name → t,  unknown1 → thorn
```

### From a block

- Fields with schema names must follow the schema order relative to each other. Violating the order is a load error.
- Required segments must be present; optional ones may be absent.
- Unknown fields keep their own names if the author gave them (for example, `variation: "math_bold"`), and their position stays as in the block.
- Repeating the same field name is an error.

Part values must not contain `-`, `+`, or `:` and must not equal `!`. This keeps the string and block forms mutually convertible.

Example of a block with an unknown field in the middle:

```ron
id: DeclarativeID((
    case: "c",
    type: "let",
    thorn: "thorn",     // not in the schema, stays in its place
    common_name: "t",
)),
```

### Naming qualifiers and variations are not marks

A named unknown field may carry a qualifier used by a locale pattern, for example `before_type: "white"` or `after_letter: "dotless"`. This is naming information, not a structural relation. If the qualifier describes how the character was formed from another character, use `relations`: for example, `c-let-o-turned` may have `DerivedFrom` on `c-let-o` with `kind: "turned"`. The two mechanisms may coexist; `Relation` can be extended separately if a case needs semantics that neither one currently expresses.

A name such as `math_bold` is **not a mark** and not `mark`. It is part of the name of a separate character that is a variation of another. In a block it is an ordinary unknown field (for example, `variation: "math_bold"`); in a string it is a part after the schema segments:

```text
latin:c-let-a-math_bold
```

It is an independent entry. The identifier does not express that it is a variation of the letter `a`; that is defined in `relations` by a `VariationOf` relation (`kind: "math_bold"`).

## 7. Stage 5. Relations produced by the identifier

A declarative identifier can **produce a relation itself**, so the same fact does not have to be written twice:

| Part of the identifier | Produced relation |
| --- | --- |
| `mark` (`+mark` in a string) | `ComposedFrom`: the base first, then the marks in order of application |

Rules:

- unknown parts (for example `reversed` in `latin:c-let-z-dzelo-reversed`, or the number in `silver-2`) never create relations: there is no list of qualifiers to tell them apart from other parts, so `DerivedFrom` and `NamesakeOf` are always written explicitly;
- `VariationOf`, `DerivedFrom`, `EquivalentTo`, `RelatedTo`, and `NamesakeOf` are not produced from the identifier; only `relations` defines them;
- the base is the longest existing entry obtained by removing a non-empty suffix of marks from the declarative identifier. If no such entry exists, the base is the identifier with all marks removed. Automatic mark relations contain only the marks absent from that base, in their original order. Thus `a+breve+acute` uses `a+breve` and adds only `acute` when the intermediate exists; otherwise it uses `a` and adds `breve` and `acute`. The base must exist: a missing base is an unresolved relation, not a virtual entry;
- **open:** how a bare mark name maps to a qualified mark entry (for example, `acute` → `diacritic:acute`). Do not silently assume either the entry's own namespace or a fixed `diacritic` namespace until that rule is decided;
- an explicitly declared relation with the same type, target and kind **replaces** the automatic one. If an entry explicitly declares a `ComposedFrom` base or parts, they replace the whole automatic `ComposedFrom` group; automatic and explicit bases are not mixed, while explicit `VariationOf`, `DerivedFrom` and other relation types are preserved;
- `ComposedFrom` does not depend on `mark`: a composite character may contain no marks (for example, a ligature). Such a relation is declared explicitly in `relations`; only what follows from `mark` is produced from the identifier.

Relations are produced from the declarative form, so a string and a block give the same result.

## 8. Stage 6. Normalization and the registry key

The normalized registry identifier is assembled from the declarative form:

1. The namespace, if any, goes first, separated by `:`.
2. Part values follow **in block order**, joined with `_`. Absent optional segments and the `!` marker do not appear in the key.
3. Marks from `mark` come after, in order, also joined with `_`.

```text
latin:c-lig-ae+acute                →  latin:c_lig_ae_acute
germanic:rune-elder_futhark-ansuz   →  germanic:rune_elder_futhark_ansuz
germanic:rune-!-ansuz               →  germanic:rune_ansuz
c-let-a (no namespace)              →  c_let_a
```

A block and a string describing the same thing give the same key. Names of unknown fields do not affect the key, so `unknown1: "thorn"` and `thorn: "thorn"` give identical keys.

The normalized identifier:

- is the entry's **full identifier** and the key of the “full id → Symbol” store;
- is used **directly**, as a single string;
- is **never parsed back**;
- distinguishes entries by the whole string: `c_let_a` (no namespace) and `latin:c_let_a` are two different identifiers;
- is checked for duplicates: two entries written differently that produce the same key are a load error.

## 9. Stage 7. Variables for patterns

The roles of the declarative identifier become **variables** in Fluent patterns: `$case`, `$type`, `$alphabet`, `$name`, and so on.

- The set of variables depends on the entry's schema and on any unknown fields it has.
- A skipped optional segment creates no variable. How a pattern should behave when a variable is absent (a Fluent selector, an empty string) will be decided by the localization generator.
- Unknown fields are available under their own names (`$variation`, `$thorn`) or, if they have none, under `$unknown1`, `$unknown2`.
- `mark` is passed as a list of marks; how patterns use it will be decided by the generator.
- The namespace is **not a variable**: a pattern refers to it as `NAMESPACE` (the adjectival form).
- A segment that appears in no pattern is still parsed and validated, but is not requested during localization.

The final localization is formed from two sources together:

| Source | What it provides |
| --- | --- |
| Declarative identifier | The kind of character: case, type, alphabet, name, marks |
| `relations` | Connections to other characters and the target's role in names (`naming`: `Auto`, `Source`, `Alias`, `Ignore`) |

For example, with `naming: Source` the name is built from the relation target's identifier, and with `Alias` the target's names are added as additional titles and tags.

Note that an entry written as a block can give unknown fields meaningful names, while in a string they only get `unknown<N>`, so the block form gives the localization generator more information.

## 10. Stage 8. Fluent keys

### Conversion rule

A Fluent key is built from the normalized identifier by replacing `_` and `:` with `-`:

| Normalized identifier | Fluent key |
| --- | --- |
| `c_let_a` | `c-let-a` |
| `latin:c_let_a` | `latin-c-let-a` |
| `germanic:rune_elder_futhark_ansuz` | `germanic-rune-elder-futhark-ansuz` |

The key is **final**: it is used as is and is not parsed back.

### Collision checking

The conversion itself does not guarantee uniqueness: for example, `latin:c_let_a` and `latin_c:let_a` both produce `latin-c-let-a`. The localization generator must therefore check derived keys across the entire loaded registry and reject a collision with diagnostics naming both entries. The claim that distinct normalized identifiers always produce distinct Fluent keys is false.

The key never needs to be parsed back, so after this check the fact that `-` stands for both a former `_` and a former `:` does not affect its use.

### Kinds of keys

| Key | What it is |
| --- | --- |
| `ENTRY-IDENTIFIER` (for example, `germanic-rune-elder-futhark-ansuz`) | The entry's primary localized name. Overrides the name derived from the identifier |
| `default-pattern-title`, `default-pattern-preview`, `default-pattern-tag` | Default patterns for the title, the preview panel title, and the tag, used when the entry's namespace has none of its own |
| `NAMESPACE-pattern-title`, `NAMESPACE-pattern-preview`, `NAMESPACE-pattern-tag` | The same patterns for a specific namespace. Each of the three can be overridden independently |
| `NAMESPACE` | The adjectival form of the namespace for agreement with a noun (for example, via `-adj-sk`) |
| `ENTRY-IDENTIFIER` with `.preview` and `.meaning` attributes | Attributes of the entry's own message, whose key already includes the namespace; no second `NAMESPACE-` prefix is added. `.preview` replaces the text from `NAMESPACE-pattern-preview`; `.meaning` explains the meaning (it is not a name) |

Patterns receive the variables from stage 7. A title-derived tag (`*-pattern-tag`) is produced by the localization generator; how it is combined with the explicit titles and tags from annotations is defined together with the generator concept.

Label and description keys of domains and groups (`germanic-label`, `germanic-description`, `germanic-elder-futhark-label`, and so on) are not derived from entry identifiers; they are separate set-level keys.

## 11. What the identifier does not do

- It does not store structural relations: whether a character is a variation, derived, or composite is defined by `relations` (except for the relation produced from `mark`, see stage 5).
- It does not define case pairs: upper and lower case are linked through ICU case mapping.
- It does not contain information available from ICU (official name, category, script, block).
- It is not recovered from the normalized key: roles come only from the declarative identifier.
- It does not define display order or group in the GUI; `ui.display_groups` does that.

## 12. Summary of stages

| # | Stage | Input | Output |
| --- | --- | --- | --- |
| 1 | Writing | `RegistryStrID` or `DeclarativeID` in the file | a string or an ordered list of pairs |
| 2 | Namespace | `metadata.namespace` | the `namespace:` prefix (if any) |
| 3 | Schema selection | the entry's or the set's `id_schema` | a schema with a list of segments |
| 4 | Bringing to declarative form | a string or a block, the schema | internal `id`: roles, unknown fields, `mark` |
| 5 | Auto relations | `mark` | `ComposedFrom` |
| 6 | Normalization | declarative `id` | the normalized registry key |
| 7 | Pattern variables | roles, `relations` | `$case`, `$type`, `$name`… |
| 8 | Fluent keys | the normalized key | `c-let-a`, `latin-c-let-a`… |

## Out of scope

The following is intentionally not defined here, as it belongs to the future localization generator concept:

- how segment values (`c`, `let`, `elder_futhark`) turn into localized words and how grammatical agreement is handled;
- how a pattern behaves when a variable is absent (a skipped optional segment);
- how the names and tags produced by the generator are combined with the explicit titles and tags from annotations, the `ENTRY-IDENTIFIER` message, and the patterns;
- when titles and tags are computed: at initialization or later (now possible because the declarative `id` stays in the entry).
