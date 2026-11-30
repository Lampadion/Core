# SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
# SPDX-License-Identifier: MPL-2.0

### === ПРИЛАГАТЕЛЬНЫЕ ===

# Твердая основа, ударение на окончании (прописн-ой, -ая, -ое)
-adj-hard-end = { $gender ->
    [fem] { $case ->
        [nominative] { $stem }ая
        [genitive] { $stem }ой
        [dative] { $stem }ой
        [accusative] { $stem }ую
        [instrumental] { $stem }ой
        [prepositional] { $stem }ой
       *[default] { $stem }ая
    }
    [masc] { $case ->
        [nominative] { $stem }ой
        [genitive] { $stem }ого
        [dative] { $stem }ому
        [accusative] { $stem }ой
        [instrumental] { $stem }ым
        [prepositional] { $stem }ом
       *[default] { $stem }ой
    }
   *[neut] { $case ->
        [nominative] { $stem }ое
        [genitive] { $stem }ого
        [dative] { $stem }ому
        [accusative] { $stem }ое
        [instrumental] { $stem }ым
        [prepositional] { $stem }ом
       *[default] { $stem }ое
    }
}

# Твердая основа, ударение на основе (строчн-ый, капительн-ый)
-adj-hard-stem = { $gender ->
    [fem] { $case ->
        [nominative] { $stem }ая
        [genitive] { $stem }ой
        [dative] { $stem }ой
        [accusative] { $stem }ую
        [instrumental] { $stem }ой
        [prepositional] { $stem }ой
       *[default] { $stem }ая
    }
    [masc] { $case ->
        [nominative] { $stem }ый
        [genitive] { $stem }ого
        [dative] { $stem }ому
        [accusative] { $stem }ый
        [instrumental] { $stem }ым
        [prepositional] { $stem }ом
       *[default] { $stem }ый
    }
   *[neut] { $case ->
        [nominative] { $stem }ое
        [genitive] { $stem }ого
        [dative] { $stem }ому
        [accusative] { $stem }ое
        [instrumental] { $stem }ым
        [prepositional] { $stem }ом
       *[default] { $stem }ое
    }
}

# Мягкая основа на -ский / -ская / -ское (готск-ий, латинск-ий)
-adj-sk = { $gender ->
    [fem] { $case ->
        [nominative] { $stem }ая
        [genitive] { $stem }ой
        [dative] { $stem }ой
        [accusative] { $stem }ую
        [instrumental] { $stem }ой
        [prepositional] { $stem }ой
       *[default] { $stem }ая
    }
    [masc] { $case ->
        [nominative] { $stem }ий
        [genitive] { $stem }ого
        [dative] { $stem }ому
        [accusative] { $stem }ий
        [instrumental] { $stem }им
        [prepositional] { $stem }ом
       *[default] { $stem }ий
    }
   *[neut] { $case ->
        [nominative] { $stem }ое
        [genitive] { $stem }ого
        [dative] { $stem }ому
        [accusative] { $stem }ое
        [instrumental] { $stem }им
        [prepositional] { $stem }ом
       *[default] { $stem }ое
    }
}

### === СУЩЕСТВИТЕЛЬНЫЕ ===

# Женский род на -а (букв-а, рун-а, карт-а)
-noun-fem-a = { $case ->
    [nominative] { $stem }а
    [genitive] { $stem }ы
    [dative] { $stem }е
    [accusative] { $stem }у
    [instrumental] { $stem }ой
    [prepositional] { $stem }е
   *[default] { $stem }а
}

# Женский род на -ь (маст-ь, кост-ь)
-noun-fem-soft = { $case ->
    [nominative] { $stem }ь
    [genitive] { $stem }и
    [dative] { $stem }и
    [accusative] { $stem }ь
    [instrumental] { $stem }ью
    [prepositional] { $stem }и
   *[default] { $stem }ь
}

# Мужской род на твердую согласную (блок, символ, знак)
-noun-masc-hard = { $case ->
    [nominative] { $stem }
    [genitive] { $stem }а
    [dative] { $stem }у
    [accusative] { $stem }
    [instrumental] { $stem }ом
    [prepositional] { $stem }е
   *[default] { $stem }
}

# Средний род на -о (числ-о)
-noun-neut-o = { $case ->
    [nominative] { $stem }о
    [genitive] { $stem }а
    [dative] { $stem }у
    [accusative] { $stem }о
    [instrumental] { $stem }ом
    [prepositional] { $stem }е
   *[default] { $stem }о
}

# Основа на к, г, х (кратк-ий, мягк-ий, узк-ий, широк-ий)
-adj-velar = { $gender ->
    [fem] { $case ->
        [nominative] { $stem }ая
        [genitive] { $stem }ой
        [dative] { $stem }ой
        [accusative] { $stem }ую
        [instrumental] { $stem }ой
        [prepositional] { $stem }ой
       *[default] { $stem }ая
    }
    [masc] { $case ->
        [nominative] { $stem }ий
        [genitive] { $stem }ого
        [dative] { $stem }ому
        [accusative] { $stem }ий
        [instrumental] { $stem }им
        [prepositional] { $stem }ом
       *[default] { $stem }ий
    }
   *[neut] { $case ->
        [nominative] { $stem }ое
        [genitive] { $stem }ого
        [dative] { $stem }ому
        [accusative] { $stem }ое
        [instrumental] { $stem }им
        [prepositional] { $stem }ом
       *[default] { $stem }ое
    }
}

# Основа на шипящие ш, щ, ж, ч (устаревш-ий, завершающ-ий, лежащ-ий)
-adj-sibilant = { $gender ->
    [fem] { $case ->
        [nominative] { $stem }ая
        [genitive] { $stem }ей
        [dative] { $stem }ей
        [accusative] { $stem }ую
        [instrumental] { $stem }ей
        [prepositional] { $stem }ей
       *[default] { $stem }ая
    }
    [masc] { $case ->
        [nominative] { $stem }ий
        [genitive] { $stem }его
        [dative] { $stem }ему
        [accusative] { $stem }ий
        [instrumental] { $stem }им
        [prepositional] { $stem }ем
       *[default] { $stem }ий
    }
   *[neut] { $case ->
        [nominative] { $stem }ее
        [genitive] { $stem }его
        [dative] { $stem }ему
        [accusative] { $stem }ее
        [instrumental] { $stem }им
        [prepositional] { $stem }ем
       *[default] { $stem }ее
    }
}

# Мужской род на заднеязычную к, г, х (знак, блок, металл -> в род. и предл. одинаково, но во мн.ч. пригодится)
# Средний род на -ие (созвезди-е)
-noun-neut-ie = { $case ->
    [nominative] { $stem }ие
    [genitive] { $stem }ия
    [dative] { $stem }ию
    [accusative] { $stem }ие
    [instrumental] { $stem }ием
    [prepositional] { $stem }ии
   *[default] { $stem }ие
}
