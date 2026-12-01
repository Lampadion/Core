# SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
# SPDX-License-Identifier: MPL-2.0

### --- Неизменяемые дополнения и предложные группы ---
qual-dotless = без точки
qual-anglicana = англиканы
qual-weight = веса
qual-currency = валюты

### --- Исторические варианты начертания (палеография) ---
qual-late = ({ -adj-hard-stem(stem: "поздн", gender: "fem") } { -noun-fem-a(stem: "форм") })
qual-early = ({ -adj-hard-stem(stem: "ранн", gender: "fem") } { -noun-fem-a(stem: "форм") })

# Типы шрифтов/почерков (приложения: "буква r ротунда" / "буква s лонга")
qual-longa = { -noun-fem-a(stem: "лонг") }
qual-rotunda = { -noun-fem-a(stem: "ротунд") }

### --- Согласуемый модификатор (зависит от рода главного слова) ---
qual-unblended = { -adj-hard-stem(stem: "несмешанн") }
