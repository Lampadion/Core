<!--
  SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
  SPDX-License-Identifier: MPL-2.0
-->

# Localization Concept in Fluent (Revision 2)

This document describes how Fluent (`.ftl`) messages, attributes, terms, and variables work for characters, domains, and UI elements in Lampadion (Revision 2, `2026/12/03`).

## Core Conventions and Helpers

- **`ENTRY-IDENTIFIER`:** The normalized, underscore-separated registry identifier of a `CharacterEntry` (for example, `rune_elder_futhark_mannaz`). In a Fluent key, `_` and `:` become `-` (`germanic:rune_elder_futhark_mannaz` → `germanic-rune-elder-futhark-mannaz`); the key is used as is and is never parsed back.
- **`NAMESPACE`:** The namespace declared in `CharacterSet.metadata.namespace`. The loader prepends it to the entry identifier; it is not an identifier segment, and it participates in locale keys only when explicitly referenced by a pattern.
- **Segment variables (`$...`):** The roles of the declarative identifier: named segments declared in `CharacterSet.id_schema.segments` (such as `$case`, `$type`, `$common_name`, `$alphabet`, and `$name`), selected per entry via `CharacterEntry.id_schema` when a set declares multiple schemas, plus the entry's unknown fields (under their own names or as `$unknown1`, `$unknown2`).
- **`GROUP`:** A logical group identifier declared under `CharacterSet.ui.targets[].groups`.
- **`CAPITALIZE()`:** Built-in Fluent function that uppercases the first character of a string.
- **`-adj-sk()`:** Declension term (`sk` for *sklonenie*, grammatical declension) that produces an inflected adjective form from a stem for grammatical agreement with surrounding nouns in the target language.

## Structure of Fluent Locale Keys

```ftl
default-pattern-title = ...
default-pattern-preview = ...
default-pattern-tag = ...

ENTRY-IDENTIFIER = character name

DOMAIN-label = Domain label
DOMAIN-description = Domain description
NAMESPACE = { -adj-sk(stem: "...") }

NAMESPACE-pattern-title = { CAPITALIZE(NAMESPACE) } { $case } { $type } {$name }
NAMESPACE-pattern-preview = { CAPITALIZE($case) } { $type } {$name }
NAMESPACE-pattern-tag = { NAMESPACE } { $case } { $type } {$name }

NAMESPACE-ENTRY-IDENTIFIER = Name
    .preview = Text on Preview panel
    .meaning = What means the title
```

## Default Title Patterns

`default-title-pattern` applies when no domain-specific title pattern exists for an entry's domain. It has access to the segment variables defined by the entry's active identifier schema (`$case`, `$type`, `$name`, and any additional schema segments).

* `.preview` — shorter title for the character preview panel where space is constrained, typically omitting the domain prefix.
* `.tag` — title-derived tag generated when no explicit tags are set in `CharacterEntry.tags`, acting as a fallback rather than replacing explicit tags.

## Entry-Level Names (`ENTRY-IDENTIFIER`)

A message keyed by `ENTRY-IDENTIFIER` provides the primary localized name of a specific entry and overrides the name derived from its identifier.

## Domain Labels, Descriptions, and Patterns

* **`DOMAIN-label` and `DOMAIN-description`:** Display label and description shown in UI surfaces such as search results and domain filter lists.
* **Adjectival namespace forms (`NAMESPACE = ...`):** Defines an inflected or adjectival form of the namespace (for example, via `-adj-sk`) when grammatical agreement with a noun is needed.
* **`NAMESPACE-title-pattern`:** Overrides `default-title-pattern` for entries in that namespace/domain, using available schema segment variables alongside the namespace/domain form:
* `.preview` — preview panel title for the domain (often capitalizing a leading segment while omitting the domain prefix already shown in context);
* `.tag` — title-derived tag formatted with the inflected domain/namespace form so it reads naturally in the target language.



## Per-Domain Entry Overrides (`NAMESPACE-ENTRY-IDENTIFIER`)

`NAMESPACE-ENTRY-IDENTIFIER` defines entry-specific overrides within a particular namespace when a shared entry needs a distinct localized name in that context.

* `.preview` — overrides the `.preview` text derived from `NAMESPACE-title-pattern` in the preview panel.
* `.meaning` — explanatory text describing the entry's meaning in the meaning or tooltip area rather than serving as its name.

## Example (`gothic`)

```ftl
gothic = { -adj-sk(stem: "готск") }

gothic-label = Готское письмо
gothic-description = Готское письмо — это древнегерманская письменность, использовавшаяся для записи готского языка. Она была создана в IV веке епископом Ульфилой и использовалась до конца Средневековья. Готское письмо имеет уникальные символы и отличается от других германских письменностей.

gothic-pattern-title = { CAPITALIZE(gothic) } { $type } { $name }
gothic-pattern-preview = { CAPITALIZE($type) } { $name }
gothic-pattern-tag = { gothic } { $type } { $name }

gothic-let-ahza = Аза
gothic-let-bairkan = Баиркан
gothic-let-dagz = Дагз
gothic-let-aihvus = Эйз
gothic-let-faihu = Файху
gothic-let-giba = Гиба
gothic-let-hagl = Хагл
gothic-let-hwair = Хвайр
gothic-let-eis = Ииз
gothic-let-kusma = Кусма
gothic-let-iggws = Энгуз
gothic-let-lagus = Лагус
gothic-let-manna = Манна
gothic-let-nauths = Наутс
gothic-let-othal = Отал
gothic-let-pairthra = Пертра
gothic-let-qairthra = Квертра
gothic-let-raida = Райда
gothic-let-sugil = Сугил
gothic-let-thiuth = Тют
gothic-let-teiws = Тюз
gothic-let-urus = Урус
gothic-let-winja = Винья
gothic-let-jer = Гаар
gothic-let-ezek = Эзек
gothic-num-ninety = 90
gothic-num-nine-hundred = 900

# gothic-let-ahza:
# title     → Готская буква Аза
# preview   → Буква Аза
# tag       → готская буква аза
#
```

Examples of how keys and segment variables combine with `gothic-title-pattern` and `.tag-pattern` to produce full titles and tags (assuming `$type` and `$name` are localized in the locale context):

* `gothic-let-ahza = Аза` (`$type` → `буква`, `$name` → `Аза`) → full title via `gothic-title-pattern`: `Готская буква Аза`; `.tag-pattern` → `готская буква Аза`
* `gothic-let-bairkan = Баиркан` (`$type` → `буква`, `$name` → `Баиркан`) → full title via `gothic-title-pattern`: `Готская буква Баиркан`; `.tag-pattern` → `готская буква Баиркан`
* `gothic-num-ninety = 90` (`$type` → `число`, `$name` → `90`) → full title via `gothic-title-pattern`: `Готское число 90`; `.tag-pattern` → `готское число 90`
* `gothic-num-nine-hundred = 900` (`$type` → `число`, `$name` → `900`) → full title via `gothic-title-pattern`: `Готское число 900`; `.tag-pattern` → `готское число 900`

