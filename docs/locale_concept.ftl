# SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
# SPDX-License-Identifier: MPL-2.0
#
# Revision 2 2026/12/02
#
# =============================================================================
# General conventions
# =============================================================================
#
# ENTRY-IDENTIFIER:
#     The normalized identifier of a CharacterEntry (the underscore-separated
#     form produced by the id normalizer, e.g. "n_rune_f_elder_futhark_mannaz").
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
# =============================================================================
# Default title patterns
# =============================================================================
#
# Used when no domain-specific title pattern is defined for the entry's
# domain. The variables available here are the segments of the entry’s
# identifier schema: $case, $type, $name, and any others the schema declares.
# The exact set of variables depends on the schema selected by the entry
# (see CharacterSet.id_schema and CharacterEntry.id_schema).
#
# .preview:
#     Title used in the character preview panel. Should be shorter than the
#     full title, since the preview panel has limited space. Typically omits
#     the domain prefix.
#
# .tag:
#     Tag text generated for the entry when no explicit tags are declared
#     in CharacterEntry.tags. This is the title-derived tag, not a
#     replacement for explicit tags.
#
default-title-pattern = ...
    .preview = ...
    .tag = ...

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

# DOMAIN-DOMAIN-LEVEL = старшего футарка

# Domain-specific title pattern. Overrides default-title-pattern for
# entries belonging to this domain.
#
# Available variables: the segments of the entry’s identifier schema
# (e.g. $case, $type, $name, and any others the schema declares). The domain
# label itself is referenced via DOMAIN (the adjective form), not passed as
# a variable.
#
# .preview:
#     Preview panel title for this domain. Capitalizes the case and omits
#     the domain prefix, since the preview panel already shows context.
#
# .tag:
#     Title-derived tag for this domain. Uses the adjective form of the
#     domain name so the tag reads naturally in the target language.
#
NAMESPACE-title-pattern = { CAPITALIZE(DOMAIN) } { $case } { $type } { $name }
    .preview = { CAPITALIZE($case) } { $type } { $name }
    .tag = { DOMAIN } { $case } { $type } { $name }

# =============================================================================
# Domain entry override
# =============================================================================
#
# Per-entry, per-namespace overrides. Used when the same ENTRY-IDENTIFIER needs
# a different name inside a specific namespace (e.g. a character shared across
# domains where each domain uses a different traditional name).
#
# .preview:
#     Preview panel text for this entry within this domain. Overrides the
#     .preview derived from NAMESPACE-title-pattern.
#
# .meaning:
#     Explanatory text describing what the entry means. Shown in the
#     meaning/tooltip area. This is not the name; it is the explanation.
#
NAMESPACE-ENTRY-IDENTIFIER = Name
    .preview = Text on Preview panel
    .meaning = What means the title

# =============================================================================
# Example
# =============================================================================

germanic-label = Германские руны
germanic-elder-futhark-label = Старший футарк
germanic-futhorc-label = Футорк
germanic-younger-futhark-label = Младший футарк
germanic-younger-later-futhark-label = Поздний младший футарк
germanic-almanac-label = Рунический альманах
germanic-medieval-label = Средневековые руны
germanic-punctuation-label = Руническая пунктуация

germanic-description = Рунные символы, используемые германскими народами в раннем средневековье.
# etc.

germanic = { -adj-sk(stem: "германск") }
germanic-elder-futhark = { -adj-sk(stem: "старш") } { -adj-sk(stem: "футарк") }
germanic-futhorc = { -adj-sk(stem: "футорк") }
germanic-younger-futhark = { -adj-sk(stem: "младш") } { -adj-sk(stem: "футарк") }
germanic-younger-later-futhark = { -adj-sk(stem: "поздн") } { -adj-sk(stem: "младш") } { -adj-sk(stem: "футарк") }
germanic-almanac = { -adj-sk(stem: "руническ") } { -adj-sk(stem: "альманах") }
germanic-medieval = { -adj-sk(stem: "средневеков") } { -adj-sk(stem: "руны") }
germanic-punctuation = { -adj-sk(stem: "руническ") } { -adj-sk(stem: "пунктуация") }


germanic-title-pattern = { CAPITALIZE(germanic) } { $type } { $alphabet } { $name }
    .preview = { CAPITALIZE($type) } { $alphabet } { $name }
    .tag = { germanic } { $type } { $alphabet } { $name }


# namespace → germanic
# schema segments → type, common_name, alphabet, name
# namespace → germanic
# type → rune
# alphabet → elder_futhark
# name → ansuz
germanic-rune-elder-futhark-ansuz = Ансуз
germanic-rune-elder-futhark-berkanan = Беркана
germanic-rune-elder-futhark-dagaz = Дагаз
germanic-rune-elder-futhark-ehwaz = Эваз
# etc.

germanic-rune-futhorc-beorc = Бьорк
germanic-rune-futhorc-daeg = Дэй
# etc.
