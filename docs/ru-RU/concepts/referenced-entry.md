<!--
  SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
  SPDX-License-Identifier: MPL-2.0
-->

# Концепт ссылочной записи (`ReferencedEntry`, редакция 1)

Документ описывает `ReferencedEntry` — генератор обычных `CharacterEntry` на основе записей, выбранных из уже загруженного реестра (редакция 1 от `2026/12/08`). Полная RON-схема и примеры находятся в `docs/referenced_entry_concept.ron`.

## 1. Назначение и граница

`ReferencedEntry` нужен, когда порождаемые записи должны основываться на существующих записях реестра, а не на литеральных членах или осях. Источники — запросы к реестру; их результаты образуют упорядоченные оси. Каждая координата порождает запись с собственным `id`, значением, связями и свойствами.

- `GroupEntry` — литеральный одномерный список.
- `MatrixEntry` — литеральные декартовы оси.
- `PhantomEntry` — одна существующая запись-источник.
- `ReferencedEntry` — записи, найденные запросом к реестру.

Это не режим Compose: генерация происходит при загрузке и создаёт постоянные записи до начала обработки ввода.

## 2. Базовые буквы × диакритика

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

Для `latin:c-let-a` и `diacritic:acute` получается `latin:c-let-a+acute` со значением `Á` и двумя `ComposedFrom`. Если предкомпозита нет, координата пропускается.

## 3. Источники и селекторы

`Source(name, select, expose)` задаёт ось над записями реестра. Имя источника уникально внутри `ReferencedEntry` и используется в `Ref("name")` и `${name}`.

`Entries` поддерживает:

- `namespace` — необязательный фильтр пространства имён;
- `where.collections` — запись содержит все перечисленные коллекции;
- `where.hidden` — точное совпадение флага;
- `where.id` — wildcard-шаблон нормализованного полного `id`, где `*` означает любую последовательность символов, но не регулярное выражение;
- `order_by: RegistryId` — лексикографический порядок нормализованного полного `id`, используемый по умолчанию.

Все условия `where` объединяются по И. Источник должен выбрать хотя бы одну запись; пустой источник — ошибка загрузки.

Источник видит только уже развёрнутые записи текущего набора и зависимости из `requires.entries`. Он не может выбирать сам себя или записи, порождённые позже в том же наборе. Циклы ссылочной генерации — ошибка.

## 4. Переменные и ссылки

`expose` определяет, какие данные источника доступны шаблонам:

- `expose: ["case", "letter"]` — части декларативного идентификатора;
- `expose: (mark: "local_id")` — встроенное свойство под именем переменной.

Встроенные свойства:

- `id` — нормализованный полный `id`;
- `local_id` — нормализованный `id` без namespace;
- `namespace` — пространство имён, если есть;
- `value` — значение источника;
- `declarative_id` — полный декларативный идентификатор.

Части идентификатора и встроенные свойства можно сочетать в одной map. Значения доступны как `{name}` для строк и `Field("name")` для типизированной подстановки. Нормализованный ключ обратно не разбирается: декларативный идентификатор читается из исходной записи.

`Ref("base")` — типизированная ссылка на выбранную запись: в `value.parts` означает её значение, в `Relation.target` — её нормализованный `id`.

`${base}` в `RefTxt` — ссылка на значение источника по обычным правилам `RefTxt`. Это отдельная форма от `Ref("base")`, хотя обе указывают на одну запись.

## 5. Сборка значения

```ron
value: Compose(
	parts: [Ref("base"), Ref("mark")],
	normalization: Nfc,
	on_missing_precomposed: Skip,
)
```

`parts` — непустой упорядоченный список `Ref("source")`. Значения источников конкатенируются без разделителей.

`normalization`:

- `Preserve` — сохранить последовательность как есть;
- `Nfc` — применить NFC;
- `Nfd` — применить NFD.

`on_missing_precomposed` действует только при `Nfc`, если результат не является одной кодовой точкой:

- `Skip` — пропустить координату;
- `KeepSequence` — создать запись с последовательностью;
- `Error` — отклонить `ReferencedEntry`.

Если NFC даёт другую одиночную кодовую точку, предкомпозиция считается успешной. Обычные правила графем применяются к результату, если `allow_multi_grapheme` не включён.

## 6. Монограммы И цзин × монограммы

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

Для `yin` и `yang` получаются четыре записи: `yin-yin`, `yin-yang`, `yang-yin`, `yang-yang`, каждая с двумя упорядоченными `ComposedFrom(part)`.

## 7. Коллизии и общие свойства

`on_existing` определяет поведение при уже существующем нормализованном `id`:

- `KeepExisting` (по умолчанию) — сохранить существующую запись и пропустить порождённую;
- `Error` — отклонить `ReferencedEntry`;
- `Merge` — слить свойства по `CharacterSet.merge_policy`, при скалярных конфликтах побеждает существующая запись. Существующие `value` и `id` не меняются.

Существующие записи не удаляются и не переупорядочиваются. Дубликаты `id` внутри одной `ReferencedEntry` — ошибка даже при `KeepExisting`.

Общие свойства совпадают с другими генераторами: `collections`, `ui`, `input`, `relations`, `options`, `repr`. Приоритет: `CharacterSet.defaults` → `ReferencedEntry`. Свойства источников не наследуются неявно: используются только выбранные значения, exposed-переменные и явно объявленные связи.

## 8. Конвейер и валидация

1. Развернуть зависимости и более ранние записи набора.
2. Выполнить селекторы источников и отсортировать результаты.
3. Перечислить координаты, последний источник меняется быстрее.
4. Expose-переменные и шаблон `id`.
5. Собрать значение и применить `on_missing_precomposed`.
6. Применить `on_existing`.
7. Слить defaults и свойства `ReferencedEntry`.
8. Разрешить `{name}`, `Field("name")`, `Ref("name")` и `RefTxt`.
9. Нормализовать `id` и выполнить обычную валидацию реестра.

`ReferencedEntry` не потребляет `value_ranges` и не может быть целью `relations` или `${...}`. Порождённые записи — обычные записи реестра и доступны более поздним источникам.

Ошибки загрузки: повторные имена источников, пустой источник, неизвестный `Ref`, неизвестная exposed-часть или встроенное свойство, неверный тип, цикл, неверный шаблон `id`, дубликат `id`, пустой `parts`, ошибка композиции, `on_existing: Error` при существующем `id` и любая обычная ошибка `CharacterEntry`.
