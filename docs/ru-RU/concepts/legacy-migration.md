<!--
  SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
  SPDX-License-Identifier: MPL-2.0
-->

# Миграция записей DSL-KeyPad в модель Lampadion

Документ описывает практический перенос легаси-записей в текущие концепты: `CharacterEntry`, `GroupEntry`, `MatrixEntry`, `ReferencedEntry`, `PhantomEntry`, `CharacterSet.definitions`, `relations` и `Annotations`.

Цель — не воспроизвести структуру JSON DSL-KeyPad, а сохранить **семантику записей и максимально убрать повторение** средствами Lampadion. Легаси-группа через `[]` не обязана становиться одной новой группой: её можно разделить на несколько генераторов, если части имеют разные закономерности.

Связанные спецификации: `character-entry.md`, `character-set.md`, `group-entry.md`, `matrix-entry.md`, `referenced-entry.md`, `phantom-entry.md`, `character-entry-identifier-in-localization.md`, `locale.md`, `terms.md`.

## 1. Основной принцип

Сначала определяется **семантика**, затем **форма генерации**, затем **способ устранения повторов**.

Не начинайте с вопроса «как превратить эту JSON-запись в `GroupEntry`?». Начинайте с вопросов:

1. Что представляет собой каждая итоговая запись: значение, идентификатор, связи, ввод, отображение?
2. Что действительно общее у элементов: шаблон `id`, значения, рецепты, связи, шрифт, UI?
3. Что вычисляется по координате, а что должно быть записано явно?
4. Что уже существует в реестре и может быть использовано как источник?
5. Что относится не к записи, а к локализации, аннотациям, режиму ввода или платформенному поведению?

## 2. Алгоритм миграции

### Шаг 1. Развернуть легаси-группу мысленно

Для каждой позиции в `[]` выпишите:

- локальный `id`;
- `unicode` и `sequence`;
- рецепты и их префиксы;
- `alterations`;
- `symbol.*`;
- `options.*`;
- `groups`, `tags`, `titles`;
- ссылки `${...}` и `proxy`/`reference`.

Особо отметьте позиции, где свойство является списком с пустыми элементами: они часто означают «унаследовать общее» или «отсутствует», а не отдельное значение.

### Шаг 2. Разделить независимые закономерности

Одна легаси-группа может содержать несколько разных семейств:

- регулярный диапазон Unicode;
- нерегулярные значения;
- пары регистров;
- варианты одной формы;
- составные записи из других записей;
- отдельные исключения.

Разделяйте их. Не пытайтесь сохранить границу исходной JSON-записи любой ценой.

Пример: `astrological_n_sign_zodiacal_[...]` состоит из 12 последовательных знаков и Ophiuchus. Это одна `MatrixEntry` с `CellOverride` для Ophiuchus, а не специальный условный оператор.

### Шаг 3. Выбрать тип записи

| Условие | Концепт |
| --- | --- |
| Одна запись без полезного обобщения | `CharacterEntry` |
| Одномерный список с общим шаблоном и разными значениями/свойствами | `GroupEntry` |
| Декартово произведение независимых осей и вычисляемые значения | `MatrixEntry` |
| Семейство строится из уже существующих записей реестра | `ReferencedEntry` |
| Тот же символ нужен в другом контексте без дублирования | `PhantomEntry` |
| Повторяющийся список членов/осей нужен нескольким генераторам | `CharacterSet.definitions` + `Use` |

### Шаг 4. Вынести общее

На уровень `CharacterSet.defaults` выносятся свойства, общие для всего набора. На уровень группы/матрицы — только свойства семейства. На уровень члена/ячейки — исключения.

Повторяющиеся списки членов и осей выносятся в `definitions`, а не копируются между группами.

### Шаг 5. Перенести связи отдельно от значений

`value` отвечает за то, что вводится. `relations` — за структурные факты. Не смешивайте их:

- `alterations` → `VariationOf`;
- `beforeLetter`/изменение формы → `DerivedFrom`;
- составные символы → `ComposedFrom`;
- `proxy`/эквивалент в другом домене → `PhantomEntry` + `EquivalentTo`;
- `copyNumber` → `NamesakeOf`;
- смысловые связи → `RelatedTo`.

### Шаг 6. Перенести локализацию отдельно

Официальные имена Unicode, категории, скрипты, блоки и числовые значения берутся из ICU и не дублируются.

Явные авторские названия и теги переносятся в `Annotations`, а не в новые поля `CharacterEntry`. Шаблонные названия формируются через декларативный `id`, `relations` и Fluent.

### Шаг 7. Проверить результат

Проверьте:

- нормализованные `id` и их коллизии;
- значения и графемные кластеры;
- ссылки и циклы;
- полные композиции, а не отдельные `ComposedFrom` по одному;
- порядок развёртывания;
- отсутствие дублирования ICU-фактов;
- отсутствие легаси-флагов, которые уже выражены семантикой модели.

## 3. Выбор между группой и матрицей

### `GroupEntry`: одномерный список

Используйте, когда каждый член имеет собственные данные, даже если значения частично идут подряд.

Подходит для:

- римских чисел;
- алхимических символов;
- монограмм, диграмм, триграмм И цзин;
- block elements;
- нерегулярных вариаций;
- списков с разными рецептами и связями.

Пример:

```ron
GroupEntry(
	id: "sym-{name}",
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

Если значения нерегулярны, задавайте `value` явно. Если один член порождает несколько согласованных вариантов, используйте `items` или `expand`.

### `MatrixEntry`: независимые оси

Используйте, когда есть хотя бы две независимые оси и значение вычисляется по координатам.

Подходит для:

- `A–Z` / `a–z`;
- кириллицы с явными именами `zh`, `shch`, `yeru`;
- карт × мастей;
- домино × ориентации;
- математических алфавитов × букв;
- форм × регистров.

Пример:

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

Порядок осей определяет порядок записей: последняя меняется быстрее. Для `A a, B b, …, Z z` используйте `[letter, case]`.

### `ReferencedEntry`: источники из реестра

Используйте, когда семейство должно расти вместе с реестром:

- базовые буквы × диакритика;
- монограммы × монограммы;
- существующие части × новые составные записи.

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

Это не Compose-ввод: записи создаются при загрузке и затем существуют самостоятельно.

### `PhantomEntry`: другая экспозиция

Используйте для `proxy` и эквивалентов:

```ron
PhantomEntry(
	id: RegistryStrID("sym-dental_click"),
	of: "punctuation:sym-vertical_bar",
	overrides: (
		ui: (display_groups: [DisplayGroup(tab: "ipa", target: "clicks")]),
		relations: [
			Relation(
				type: EquivalentTo,
				target: "punctuation:sym-vertical_bar",
				naming: Source,
			),
		],
	),
)
```

Фантом наследует значение и представления, но не связи источника. Его собственные `relations` объявляются явно.

## 4. Перегруженные легаси-группы

### 4.1. Не сохранять исходную границу группы

Легаси-группа может содержать:

- обычные символы;
- вариации;
- составные формы;
- разные типы записей;
- разные правила локализации.

Разделите её по **закономерности**, а не по исходному имени.

Пример: `alchemical_n_sym_aqua_[fortis,regia_1,regia_2,vitae_1,vitae_2]`:

- значения идут подряд — общая `value_sequence`;
- `regia` и `vitae` имеют `NamesakeOf` с разными номерами;
- `fortis` не имеет номера;
- рецепты и связи различаются.

Решение: одна `GroupEntry` с общей последовательностью и индивидуальными `relations`/`input` на членах. Не нужна матрица только потому, что есть несколько свойств.

### 4.2. Пары регистров

Легаси `[c,s]` не обязано становиться двумя независимыми членами.

Если значения регулярны, используйте `MatrixEntry` с осью `case`. Если один член должен породить пару с разными свойствами, используйте `GroupEntry` + `expand`:

```ron
Member(
	vars: (name: "az"),
	expand: [
		Expansion(vars: (case: "c"), value: Cp(0x2C00)),
		Expansion(vars: (case: "s"), value: Cp(0x2C30)),
	],
)
```

### 4.3. Повторяющиеся списки

Если один и тот же список используется в нескольких семействах, вынесите его:

```ron
definitions: (
	card_ranks: [
		AxisItem(vars: (rank: "ace", abbr: "a")),
		AxisItem(vars: (rank: "two", abbr: "2")),
	],
)
```

Затем:

```ron
Axis(name: "rank", items: Use("card_ranks"))
```

Это предпочтительнее копирования списка в каждую масть или форму.

### 4.4. Исключения Unicode

Не вводите условный язык ради одного исключения:

```ron
CellOverride(
	where: (sign: "ophiuchus"),
	value: Cp(0x26CE),
)
```

`CellOverride` может менять `value`, `vars`, `base`, `offset` и свойства, сохраняя идентичность координаты.

### 4.5. Составные записи

Если состав фиксирован, используйте `GroupEntry` с `RefTxt` и `ComposedFrom`. Если состав должен вычисляться из реестра, используйте `ReferencedEntry`.

Повтор ссылки `×2`/`×3` записывайте явно, если семейство небольшое. Не создавайте отдельный оператор повторения ради одного случая.

## 5. Таблица легаси-свойств

| Легаси | Куда переносить | Комментарий |
| --- | --- | --- |
| `unicode` | `value: Cp(...)` | Одна кодовая точка |
| `sequence` | `value: Seq([...])` | Сохраняет ZWJ, variation selectors, tags |
| `recipe` | `input` → `Mode(Compose)` → `InputSequence` | Не путать с генерацией записей |
| `recipePrefixes` | Строка в `sequence` | Общий префикс в шаблоне |
| `recipePush`, `recipeAlt` | Дополнительные `InputSequence` или правила режима | Не выносить в отдельное поле записи без необходимости |
| `fastKey` | `Mode(Default)` → `Bind` | Требуется разбор легаси-нотации модификаторов |
| `altLayoutKey` | `Mode(Domain(...))` → `Bind` | Домен определяется семантикой, не именем опции |
| `alterations` | `VariationOf` | Отдельные записи вариаций |
| `beforeLetter` при изменении формы | `DerivedFrom` | Например, `reversed`, `half`, `turned` |
| `beforeType`, `afterLetter`, `afterType` | Именованные части `DeclarativeID` или `relations` | Зависит от того, квалификатор названия или структурный факт |
| `symbol.letter: ${...}` | `DerivedFrom` или `ComposedFrom` | По смыслу: форма или состав |
| `copyNumber` | `NamesakeOf` | Общая виртуальная цель + номер в `kind` |
| `tagAdditive` | `RelatedTo`, `EquivalentTo` или `Annotations` | По смыслу, не механически |
| `referenceLocale` | `naming: Source` у связи | Не отдельное поле записи |
| `proxy` | `PhantomEntry` + `EquivalentTo` | Новая экспозиция существующей записи |
| `groups` | `collections` и/или `ui.display_groups` | Не путать с `GroupEntry` |
| `tags`, `titles` | `Annotations` | Локализованные данные вне записи |
| `font` | `ui.style.font_family` | Не часть значения |
| `customs` | `ui.style.color` или связанная презентационная модель | Не смешивать с `value` |
| `scriptBounds` | Правила локализации/шаблонов | Не структурная связь |
| `secondName` | `Annotations` или `naming` | Альтернативное название |
| `useLetterLocale` | Правила Fluent идентификатора/связи | Не переносить как флаг |
| `layoutTitles`, `layoutTitlesAsMain` | Правила локализации и UI | Не свойство значения |
| `noCalc` | `options.count_in_total` или отсутствие флага | Определяется назначением подсчёта |
| `hidden` | `options.hidden` | Только отображение |
| `preventLaTeX` | `options.suppress_repr: [LaTeX]` | Подавление представления |
| `preventAltCode` | `options.suppress_repr: [MsWindowsAltCode]` | Подавление представления |
| `suggestionsAtEnd` | `Mode(Compose).force_suggest_at_end` | Поведение подсказок |
| `localeCombineAnd` | Правила локализации | Не переносить как отдельный флаг |
| `useSelfPostfixesOnReferenceLocale` | `ComposedFrom` + `naming` | Состав и источник имени |
| `numericValue` | ICU | Не дублировать |
| `unicodeBlock`, категории, официальные имена | ICU | Не дублировать |

## 6. Уникальные и трудные случаи

### `proxy`

Это не `RefTxt`: `proxy` создаёт отдельную запись-экспозицию. Используйте `PhantomEntry`, а при необходимости `EquivalentTo` для имени и поиска.

### `reference` с `as`, `include`, `then`/`else`

Разберите, что означает ссылка:

- выбор значения вариации — `VariationOf`;
- другая экспозиция — `PhantomEntry`;
- условный выбор источника — отдельные записи с явными связями, а не общий условный оператор в `id`.

### `symbol.letter` с несколькими ссылками

Если это последовательность частей, используйте `ComposedFrom(part)` в том же порядке. Если это изменение формы одной базы — `DerivedFrom`.

### `tagAdditive` с другим script

Обычно это `RelatedTo` или `EquivalentTo` с виртуальной целью. Если это просто дополнительное имя на том же языке — `Annotations`.

### `sequence` с пустыми элементами

Пустой элемент не означает автоматически `Seq([])`: проверьте, не является ли он отсутствием variation selector или наследованием базового `unicode`. Записывайте фактическое значение, а не механически пустую последовательность.

### `noCalc`

Не переносите как самостоятельный легаси-флаг. Определите, должен ли символ участвовать в общем подсчёте: `options.count_in_total`. Для фантома по умолчанию `false`.

### `layoutTitles` и `secondName`

Это не новые свойства символа. Переносите в правила Fluent, `Annotations` или `naming` связи.

## 7. Примеры выбора по файлам

| Файл | Рекомендуемый подход |
| --- | --- |
| `data_set_20015_ipa.json` | `GroupEntry` для tone bars: общий шаблон, `value_sequence`, переменные `level`, `abbr`, `trigger` |
| `data_set_20012_roman.json` | `GroupEntry` для чисел и единиц; `DerivedFrom` для reversed; `NamesakeOf` для late/early при необходимости |
| `data_set_20550_chess.json` | `definitions` для списка фигур + `GroupEntry`/`MatrixEntry` для цветов; общий шрифт и Compose-шаблон |
| `data_set_20560_card_suits.json` | `MatrixEntry` для мастей и форм; `Seq` для emoji; `PhantomEntry` или `VariationOf` для связей с базовыми мастями |
| `data_set_20570_playing_cards.json` | `MatrixEntry` для карт × мастей; `GroupEntry` для joker/trump |
| `data_set_20590_domino.json` | `MatrixEntry` для значений × ориентаций |
| `data_set_20700_graphical_symbols.json` | `GroupEntry` для block elements с явными именами и рецептами |
| `data_set_20520_alchemical_astrological_astronomical.json` | `GroupEntry` для списков; `NamesakeOf`, `RelatedTo`, `DerivedFrom`; `MatrixEntry` для zodiac с override |
| `data_set_20600_taoist_yijing_taixuanjing.json` | `GroupEntry` для фиксированных составов; `ReferencedEntry` для систематических комбинаций монограмм |
| `data_set_20020_ipa_references.json` | `PhantomEntry` для ссылок и `VariationOf` для small-capital форм |
| `data_set_10040_proxies.json` | `PhantomEntry` для proxy-записей |

## 8. Антипаттерны

- Превращать каждую легаси-группу в `GroupEntry` без анализа.
- Использовать `MatrixEntry` для нерегулярного списка только потому, что он большой.
- Дублировать одинаковые списки вместо `definitions`.
- Записывать `proxy` как `RefTxt`.
- Записывать `alterations` как текстовые теги вместо `VariationOf`.
- Записывать составные символы только как строку без `ComposedFrom`.
- Дублировать ICU-факты в записях.
- Переносить `noCalc`, `layoutTitles`, `secondName` как механические boolean-поля.
- Вводить условный язык ради одного `CellOverride`.
- Сохранять легаси-границу группы, если внутри неё разные генераторы.

## 9. Чек-лист завершения

- [ ] Каждая итоговая запись имеет правильный `value` и нормализованный `id`.
- [ ] Выбран самый простой подходящий генератор.
- [ ] Повторяющиеся списки вынесены в `definitions`.
- [ ] Общие свойства вынесены на правильный уровень.
- [ ] `VariationOf`, `DerivedFrom`, `ComposedFrom`, `EquivalentTo`, `RelatedTo`, `NamesakeOf` отражают семантику.
- [ ] `proxy` оформлен как `PhantomEntry`, а не как текстовая ссылка.
- [ ] Локализованные названия и теги вынесены в `Annotations`.
- [ ] ICU-факты не дублируются.
- [ ] Нет механически перенесённых легаси-флагов без семантики.
- [ ] Порядок развёртывания и коллизии проверены.

## 10. Пример эталонного перевода простого набора

```json

```

```ron


```
