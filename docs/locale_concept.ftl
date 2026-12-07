# SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
# SPDX-License-Identifier: MPL-2.0
#
# Revision 2 2026/12/07
#
# =============================================================================
# General conventions
# =============================================================================
#
# ENTRY-IDENTIFIER:
#     The normalized identifier of a CharacterEntry (the underscore-separated
#     form produced by the id normalizer, e.g. "rune_elder_futhark_mannaz").
#     In a Fluent key, underscores become hyphens and the namespace separator
#     ":" becomes a hyphen as well: "c_let_a" → "c-let-a",
#     "germanic:rune_elder_futhark_mannaz" → "germanic-rune-elder-futhark-mannaz".
#     The key is used as is and is never parsed back. The conversion is not
#     injective: "latin:c_let_a" and "latin_c:let_a" produce the same key.
#     The localization generator must reject such collisions across the loaded
#     registry and name both entries in the diagnostic.
#
# NAMESPACE:
#     The namespace declared in CharacterSet.metadata.namespace. It is not a
#     segment of the identifier: the parser adds it in front of the raw
#     identifier. It participates in locale keys only when a pattern
#     references it explicitly.
#
# SEGMENT:
#     A named segment declared in CharacterSet.id_schema.segments (e.g. case,
#     type, common_name, alphabet, name). Segment names are free-form and are
#     selected per entry via CharacterEntry.id_schema when the set declares
#     more than one schema.
#
# GROUP:
#     The logical group id declared in CharacterSet.ui.targets[].groups.
#
# CAPITALIZE():
#     Fluent built-in that uppercases the first character of the string.
#
# -adj-sk():
#     Declension term producing an adjective form of the given stem.
#     Sk = sklonenie (declension). Used to agree grammatically with the
#     surrounding noun in the target language.
#
# PATTERN KEYS:
#     Title patterns are separate messages named by the scope they apply to
#     and by what they produce:
#         <scope>-pattern-title    full title
#         <scope>-pattern-preview  short title for the character preview panel
#         <scope>-pattern-tag      title-derived search tag
#     <scope> is either "default" or a namespace (e.g. "germanic").
#
# =============================================================================
# Default patterns
# =============================================================================
#
# Used when no namespace-specific pattern is defined for the entry's
# namespace. The variables available here are the segments of the entry’s
# identifier schema: $case, $type, $name, and any others the schema declares.
# The exact set of variables depends on the schema selected by the entry
# (see CharacterSet.id_schema and CharacterEntry.id_schema).
#
# default-pattern-title:
#     Full title of the entry.
#
# default-pattern-preview:
#     Title used in the character preview panel. Should be shorter than the
#     full title, since the preview panel has limited space. Typically omits
#     the namespace prefix.
#
# default-pattern-tag:
#     Title-derived tag text generated for the entry. How it is combined with
#     explicit titles and tags from Annotations is defined by the localization
#     generator concept.
#
default-pattern-title = ...
default-pattern-preview = ...
default-pattern-tag = ...

# =============================================================================
# Entry
# =============================================================================
#
# Display name of a specific entry. Overrides the name derived from the
# identifier. This is the primary localized name of the character.
#
ENTRY-IDENTIFIER = character name

# =============================================================================
# Domain
# =============================================================================
#
# Display label of a domain. Used wherever the domain is shown to the user
# (e.g. in search results, in the domain filter list).
#
DOMAIN-label = Domain label

DOMAIN-description = Domain description

# Adjective form of the domain name, used when the domain must agree
# grammatically with a following noun (e.g. in generated titles).
#
NAMESPACE = { -adj-sk(stem: "готск") }

# Namespace-specific patterns. Override default-pattern-title,
# default-pattern-preview and default-pattern-tag for entries belonging to
# this namespace. Each of the three can be overridden independently.
#
# Available variables: the segments of the entry’s identifier schema
# (e.g. $case, $type, $name, and any others the schema declares). The namespace
# itself is referenced via NAMESPACE (the adjective form), not passed as
# a variable.
#
# NAMESPACE-pattern-title:
#     Full title for this namespace.
#
# NAMESPACE-pattern-preview:
#     Preview panel title for this namespace. Capitalizes the first segment
#     and omits the namespace prefix, since the preview panel already shows
#     context.
#
# NAMESPACE-pattern-tag:
#     Title-derived tag for this namespace. Uses the adjective form of the
#     namespace so the tag reads naturally in the target language.
#
NAMESPACE-pattern-title = { CAPITALIZE(NAMESPACE) } { $case } { $type } { $name }
NAMESPACE-pattern-preview = { CAPITALIZE($case) } { $type } { $name }
NAMESPACE-pattern-tag = { NAMESPACE } { $case } { $type } { $name }

# =============================================================================
# Entry attributes
# =============================================================================
#
# Entry attributes. They belong to the entry's own ENTRY-IDENTIFIER message,
# which already includes its namespace; no second NAMESPACE- prefix is added.
#
# .preview:
#     Preview panel text for this entry. Overrides the text derived from
#     NAMESPACE-pattern-preview.
#
# .meaning:
#     Explanatory text describing what the entry means. Shown in the
#     meaning/tooltip area. This is not the name; it is the explanation.
#
ENTRY-IDENTIFIER = Name
    .preview = Text on Preview panel
    .meaning = What means the title

# =============================================================================
# Example
# =============================================================================

germanic-label                       = Германские руны
germanic-elder-futhark-label         = Старший футарк
germanic-futhorc-label               = Футорк
germanic-younger-futhark-label       = Младший футарк
germanic-younger-later-futhark-label = Поздний младший футарк
germanic-almanac-label               = Рунический альманах
germanic-medieval-label              = Средневековые руны
germanic-punctuation-label           = Руническая пунктуация

germanic-description                 = Рунные символы, используемые германскими народами в раннем средневековье.
# etc.

germanic                       = { -adj-sk(stem: "германск") }
germanic-elder-futhark         = { -adj-sk(stem: "старш") } { -adj-sk(stem: "футарк") }
germanic-futhorc               = { -adj-sk(stem: "футорк") }
germanic-younger-futhark       = { -adj-sk(stem: "младш") } { -adj-sk(stem: "футарк") }
germanic-younger-later-futhark = { -adj-sk(stem: "поздн") } { -adj-sk(stem: "младш") } { -adj-sk(stem: "футарк") }
germanic-almanac               = { -adj-sk(stem: "руническ") } { -adj-sk(stem: "альманах") }
germanic-medieval              = { -adj-sk(stem: "средневеков") } { -adj-sk(stem: "руны") }
germanic-punctuation           = { -adj-sk(stem: "руническ") } { -adj-sk(stem: "пунктуация") }


germanic-pattern-title   = { CAPITALIZE(germanic) } { $type } { $alphabet } { $name }
germanic-pattern-preview = { CAPITALIZE($type) } { $alphabet } { $name }
germanic-pattern-tag     = { germanic } { $type } { $alphabet } { $name }


# schema segments → type, common_name, alphabet, name
# namespace → germanic
# type → rune
# alphabet → elder_futhark
# name → ansuz
germanic-rune-elder-futhark-ansuz    = Ансуз
germanic-rune-elder-futhark-berkanan = Беркана
germanic-rune-elder-futhark-dagaz    = Дагаз
germanic-rune-elder-futhark-ehwaz    = Эваз
# etc.

germanic-rune-futhorc-beorc          = Бьорк
germanic-rune-futhorc-daeg           = Дэй
# etc.
