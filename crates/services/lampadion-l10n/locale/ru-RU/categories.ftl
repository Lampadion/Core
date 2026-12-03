# SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
# SPDX-License-Identifier: MPL-2.0

cat-mineral = { -noun-masc-hard(stem: "минерал") }
    .gender = masc

cat-metal = { -noun-masc-hard(stem: "металл") }
    .gender = masc

cat-planet = { -noun-fem-a(stem: "планет") }
    .gender = fem

cat-dwarf_planet = { -adj-velar(stem: "карликов", gender: "fem") } { -noun-fem-a(stem: "планет") }
    .gender = fem

cat-asteroid = { -noun-masc-hard(stem: "астероид") }
    .gender = masc

cat-comet = { -noun-fem-a(stem: "комет") }
    .gender = fem

cat-meteor = { -noun-masc-hard(stem: "метеор") }
    .gender = masc

cat-star = { -noun-fem-a(stem: "звезд") }
    .gender = fem

cat-satellite = { -noun-masc-hard(stem: "спутник") }
    .gender = masc

cat-object = { -noun-masc-hard(stem: "объект") }
    .gender = masc

cat-constellation = { -noun-neut-ie(stem: "созвезд") }
    .gender = neut

cat-element = { $variant ->
    [spirit] { -noun-neut-ie(stem: "стих") }
   *[chemical] { -noun-masc-hard(stem: "элемент") }
}
    .gender = { $variant ->
        [spirit] fem
       *[chemical] masc
    }

cat-process = { -noun-masc-hard(stem: "процесс") }
    .gender = masc

cat-emoji = эмодзи
    .gender = masc

cat-motif = { -noun-masc-hard(stem: "мотив") }
    .gender = masc

cat-auspicious_motif = { -adj-hard-stem(stem: "благоприятн", gender: "masc") } { -noun-masc-hard(stem: "мотив") }
    .gender = masc

cat-weight = { -noun-masc-hard(stem: "вес") }
    .gender = masc

cat-currency = { -noun-fem-a(stem: "валют") }
    .gender = fem
