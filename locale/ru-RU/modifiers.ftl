# SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
# SPDX-License-Identifier: MPL-2.0

### --- Трансформация и ориентация ---
mod-turned = { -adj-hard-stem(stem: "перевёрнут") }
mod-reversed = { -adj-hard-stem(stem: "обратн") }
mod-reverse = { -adj-hard-stem(stem: "обратн") }
mod-inverted = { -adj-hard-stem(stem: "инвертированн") }
mod-sideways = { -adj-sibilant(stem: "лежащ") } на боку
mod-downwards = { -adj-hard-stem(stem: "направленн") } вниз
mod-upwards = { -adj-hard-stem(stem: "направленн") } вверх
mod-horizontal = { -adj-hard-stem(stem: "горизонтальн") }
mod-vertical = { -adj-hard-stem(stem: "вертикальн") }

### --- Геометрия и структура ---
mod-barred = { -adj-hard-stem(stem: "перечёркнут") }
mod-broken = { -adj-hard-stem(stem: "ломан") }
mod-half = { -adj-hard-stem(stem: "половинчат") }
mod-open = { -adj-hard-stem(stem: "открыт") }
mod-closed = { -adj-hard-stem(stem: "закрыт") }
mod-lunate = { -adj-hard-stem(stem: "серповидн") }
mod-short = { -adj-velar(stem: "кратк") }
mod-long = { -adj-hard-stem(stem: "длинн") }
mod-short_twig = { -adj-velar(stem: "коротк") }
mod-straight = { -adj-hard-stem(stem: "прям") }
mod-round = { -adj-hard-stem(stem: "округл") }
mod-rounded = { -adj-hard-stem(stem: "закруглённ") }
mod-narrow = { -adj-velar(stem: "узк") }
mod-wide = { -adj-velar(stem: "широк") }
mod-double = { -adj-hard-end(stem: "двойн") }
mod-monocular = { -adj-hard-stem(stem: "моноокулярн") }
mod-binocular = { -adj-hard-stem(stem: "бинокулярн") }
mod-multiocular = { -adj-hard-stem(stem: "мультиокулярн") }
mod-crossed = { -adj-hard-stem(stem: "перекрещённ") }
mod-forked = { -adj-hard-stem(stem: "разветвлённ") }
mod-dashed = { -adj-hard-stem(stem: "пунктирн") }

### --- Заливка, цвет и начертание ---
mod-filled = { -adj-hard-stem(stem: "закрашенн") }
mod-unfilled = { -adj-hard-stem(stem: "незакрашенн") }
mod-outlined = { -adj-hard-stem(stem: "контурн") }
mod-black = { -adj-hard-stem(stem: "чёрн") }
mod-white = { -adj-hard-stem(stem: "бел") }
mod-red = { -adj-hard-stem(stem: "красн") }
mod-bold = { -adj-hard-stem(stem: "жирн") }
mod-italic = { -adj-hard-stem(stem: "курсивн") }
mod-oblique = { -adj-hard-stem(stem: "наклонн") }
mod-script = { -adj-hard-stem(stem: "рукописн") }
mod-stylized = { -adj-hard-stem(stem: "стилизованн") }
mod-decorative = { -adj-hard-stem(stem: "декоративн") }
mod-text = { -adj-hard-stem(stem: "текстов") }

### --- Позиция и фонетика ---
mod-final = { -adj-sibilant(stem: "завершающ") }
mod-final_2 = { -adj-hard-stem(stem: "конечн") }
mod-end = { -adj-hard-stem(stem: "конечн") }
mod-soft = { -adj-velar(stem: "мягк") }
mod-glottal = { -adj-hard-stem(stem: "гортанн") }
mod-neutral = { -adj-hard-stem(stem: "нейтральн") }

### --- Исторические, региональные и предметные ---
mod-middle_welsh = { -adj-sk(stem: "средневалийск") }
mod-visigothic = { -adj-sk(stem: "вестготск") }
mod-old_polish = { -adj-sk(stem: "древнепольск") }
mod-russian = { -adj-sk(stem: "русск") }
mod-middle_scots = { -adj-sk(stem: "среднешотландск") }
mod-volapuk = { -adj-sk(stem: "волапюкск") }
mod-insular = { -adj-hard-end(stem: "островн") }
mod-archaic = { -adj-hard-stem(stem: "архаичн") }
mod-obsolete = { -adj-sibilant(stem: "устаревш") }
mod-legacy = { -adj-sibilant(stem: "устаревш") }
mod-classical = { -adj-sk(stem: "классическ") }
mod-epigraphic = { -adj-sk(stem: "эпиграфическ") }
mod-egyptological = { -adj-sk(stem: "египтологическ") }
mod-zodiacal = { -adj-hard-stem(stem: "зодиакальн") }
mod-distilled = { -adj-hard-stem(stem: "дистиллированн") }
mod-philosophers = { -adj-sk(stem: "философск") }
mod-apothecary = { -adj-sk(stem: "аптекарск") }
mod-transneptunian = { -adj-hard-stem(stem: "транснептунов") }
