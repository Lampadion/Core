<!--
  SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
  SPDX-License-Identifier: MPL-2.0
-->

# Концепт локализации во Fluent (Редакция 2)

Документ описывает, как устроены сообщения, атрибуты, термины и переменные Fluent (`.ftl`) для символов, доменов и элементов интерфейса в Lampadion (редакция 2 от `2026/12/07`).

## Базовые соглашения и вспомогательные средства

* **`ENTRY-IDENTIFIER`** — нормализованный реестровый идентификатор `CharacterEntry` через подчёркивание (например, `rune_elder_futhark_mannaz`). В ключе Fluent `_` и `:` заменяются на `-` (`germanic:rune_elder_futhark_mannaz` → `germanic-rune-elder-futhark-mannaz`); ключ используется как есть и не разбирается обратно. Такое преобразование не гарантирует уникальность (`latin:c_let_a` и `latin_c:let_a` дают один ключ), поэтому генератор обязан проверять коллизии ключей по всему реестру и отклонять их с указанием обеих записей.
* **`NAMESPACE`** — пространство имён, объявленное в `CharacterSet.metadata.namespace`. Загрузчик добавляет его перед идентификатором записи, это не сегмент идентификатора, и в ключах локализации оно участвует только при явном обращении из шаблона.
* **Переменные сегментов (`$...`)** — роли декларативного идентификатора: сегменты, объявленные в `CharacterSet.id_schema.segments` (например, `$case`, `$type`, `$common_name`, `$alphabet` и `$name`), выбираемые для каждой записи через `CharacterEntry.id_schema`, если набор задаёт несколько схем, а также неизвестные поля записи (под своими именами или как `$unknown1`, `$unknown2`).
* **`GROUP`** — идентификатор логической группы, объявленной в `CharacterSet.ui.targets[].groups`.
* **`CAPITALIZE()`** — встроенная функция Fluent, переводящая первый символ строки в верхний регистр.
* **`-adj-sk()`** — термин склонения (`sk` от *sklonenie*, грамматическое склонение), образующий от основы согласуемую адъективную форму для связи с существительным в целевом языке.

## Структура ключей локализации Fluent

```ftl
default-pattern-title = ...
default-pattern-preview = ...
default-pattern-tag = ...

ENTRY-IDENTIFIER = character name

DOMAIN-label = Domain label
DOMAIN-description = Domain description
NAMESPACE = { -adj-sk(stem: "...") }

NAMESPACE-pattern-title = { CAPITALIZE(NAMESPACE) } { $case } { $type } { $name }
NAMESPACE-pattern-preview = { CAPITALIZE($case) } { $type } { $name }
NAMESPACE-pattern-tag = { NAMESPACE } { $case } { $type } { $name }

ENTRY-IDENTIFIER = Name
    .preview = Text on Preview panel
    .meaning = What means the title
```

## Шаблоны названий по умолчанию

`default-pattern-title` применяется, когда для пространства записи не задан отдельный шаблон названия. Ему доступны переменные сегментов из активной схемы идентификаторов записи (`$case`, `$type`, `$name` и другие сегменты схемы).

* `default-pattern-preview` — краткое название для панели предпросмотра символа с ограниченным местом, обычно без префикса пространства.
* `default-pattern-tag` — тег, выводимый из названия; способ его сочетания с явными названиями и тегами из `Annotations` определит концепт генератора локализации.

## Названия на уровне записи (`ENTRY-IDENTIFIER`)

Сообщение с ключом `ENTRY-IDENTIFIER` задаёт основное локализованное имя конкретной записи и переопределяет имя, выводимое из идентификатора.

## Метки, описания и шаблоны пространств имён

* **`DOMAIN-label` и `DOMAIN-description`** — отображаемая метка и описание в интерфейсе, например в результатах поиска и списке фильтров по доменам.
* **Адъективные формы пространств имён (`NAMESPACE = ...`)** — задают согласуемую или адъективную форму пространства имён (например, через `-adj-sk`), когда требуется грамматическое согласование с существительным.
* **`NAMESPACE-pattern-title`** — переопределяет `default-pattern-title` для записей в этом пространстве имён, используя переменные сегментов схемы вместе с формой пространства имён:
  * `NAMESPACE-pattern-preview` — заголовок для панели предпросмотра (часто с заглавным ведущим сегментом и без префикса пространства, который уже ясен из контекста);
  * `NAMESPACE-pattern-tag` — тег из названия с согласованной формой пространства имён для естественного звучания в целевом языке.

## Атрибуты записи (`.preview` и `.meaning`)

Атрибуты `.preview` и `.meaning` относятся к сообщению самой записи `ENTRY-IDENTIFIER`, уже включающему её пространство имён. Отдельный второй префикс `NAMESPACE-` не добавляется: например, `germanic-rune-elder-futhark-ansuz` с атрибутом `.preview`.

* `.preview` — переопределяет текст, выводимый из `NAMESPACE-pattern-preview` на панели предпросмотра.
* `.meaning` — пояснительный текст о значении записи для блока значения или подсказки, а не само название.

## Пример (`gothic`)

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

Примеры того, какие полные названия и теги получаются из ключей и переменных сегментов по `gothic-pattern-title` и `gothic-pattern-tag` (при подстановке локализованных значений `$type` и `$name`):

* `gothic-let-ahza = Аза` (`$type` → `буква`, `$name` → `Аза`) → полное название по `gothic-pattern-title`: `Готская буква Аза`; по `gothic-pattern-tag`: `готская буква Аза`
* `gothic-let-bairkan = Баиркан` (`$type` → `буква`, `$name` → `Баиркан`) → полное название по `gothic-pattern-title`: `Готская буква Баиркан`; по `gothic-pattern-tag`: `готская буква Баиркан`
* `gothic-num-ninety = 90` (`$type` → `число`, `$name` → `90`) → полное название по `gothic-pattern-title`: `Готское число 90`; по `gothic-pattern-tag`: `готское число 90`
* `gothic-num-nine-hundred = 900` (`$type` → `число`, `$name` → `900`) → полное название по `gothic-pattern-title`: `Готское число 900`; по `gothic-pattern-tag`: `готское число 900`
