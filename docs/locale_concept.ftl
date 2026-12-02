# SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
# SPDX-License-Identifier: MPL-2.0

# =============================================================================
# General conventions
# =============================================================================
#
# _ENTRY-IDENTIFIER_:
#     The normalized identifier of a CharacterEntry (the underscore-separated
#     form produced by the id normalizer, e.g. "n_rune_f_elder_futhark_mannaz").
#
# _DOMAIN_:
#     The value of a domain segment in the identifier. For nested domains
#     (Domain(2), Domain(3), ...), the full path is used as a single value
#     (e.g. "elder_futhark"), not per-level keys.
#
# _GROUP_:
#     The logical group id declared in CharacterSet.groups.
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
# domain. The variables available here are the same as in domain-specific
# patterns: $case, $type, $name, plus any others the locale loader passes
# in (see CharacterSet.id_schema.segments).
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
domain-_DOMAIN_-label = Domain label

# Display label of a subdomain within a domain.
#
# e.g. "domain-germanic-elder-futhark-label = Elder Futhark"
#
domain-_DOMAIN_-_DOMAIN-LEVEL_-label = Domain group label

# Description of a domain. Shown in domain info panels and search results.
#
domain-_DOMAIN_-description = Domain description

domain-_DOMAIN_-_DOMAIN-LEVEL_-description = Domain group description

# Adjective form of the domain name, used when the domain must agree
# grammatically with a following noun (e.g. in generated titles).
#
domain-_DOMAIN_ = { -adj-sk(stem: "готск") }

# domain-_DOMAIN_-_DOMAIN-LEVEL_ = старшего футарка

# Domain-specific title pattern. Overrides default-title-pattern for
# entries belonging to this domain.
#
# Available variables: $case, $type, $name, and any others the locale
# loader passes in. The domain label itself is referenced via
# domain-_DOMAIN_ (the adjective form), not passed as a variable.
#
# .preview:
#     Preview panel title for this domain. Capitalizes the case and omits
#     the domain prefix, since the preview panel already shows context.
#
# .tag:
#     Title-derived tag for this domain. Uses the adjective form of the
#     domain name so the tag reads naturally in the target language.
#
domain-_DOMAIN_-title-pattern = { CAPITALIZE(domain-_DOMAIN_) } { $case } { $type } { $name }
    .preview = { CAPITALIZE($case) } { $type } { $name }
    .tag = { domain-_DOMAIN_ } { $case } { $type } { $name }

# =============================================================================
# Domain entry override
# =============================================================================
#
# Per-entry, per-domain overrides. Used when the same _ENTRY-IDENTIFIER_ needs
# a different name inside a specific domain (e.g. a character shared across
# domains where each domain uses a different traditional name).
#
# .preview:
#     Preview panel text for this entry within this domain. Overrides the
#     .preview derived from domain-_DOMAIN_-title-pattern.
#
# .meaning:
#     Explanatory text describing what the entry means. Shown in the
#     meaning/tooltip area. This is not the name; it is the explanation.
#
domain-_ENTRY-IDENTIFIER_ = Name
    .preview = Text on Preview panel
    .meaning = What means the title

# =============================================================================
# Example
# =============================================================================

domain-germanic-label = Германские руны
domain-germanic-elder-futhark-label = Старший футарк
domain-germanic-futhorc-label = Футорк
domain-germanic-younger-futhark-label = Младший футарк
domain-germanic-younger-later-futhark-label = Поздний младший футарк
domain-germanic-almanac-label = Рунический альманах
domain-germanic-medieval-label = Средневековые руны
domain-germanic-punctuation-label = Руническая пунктуация

domain-germanic-description = Рунные символы, используемые германскими народами в раннем средневековье.
# etc.

domain-germanic = { -adj-sk(stem: "германск") }
domain-germanic-elder-futhark = { -adj-sk(stem: "старш") } { -adj-sk(stem: "футарк") }
domain-germanic-futhorc = { -adj-sk(stem: "футорк") }
domain-germanic-younger-futhark = { -adj-sk(stem: "младш") } { -adj-sk(stem: "футарк") }
domain-germanic-younger-later-futhark = { -adj-sk(stem: "поздн") } { -adj-sk(stem: "младш") } { -adj-sk(stem: "футарк") }
domain-germanic-almanac = { -adj-sk(stem: "руническ") } { -adj-sk(stem: "альманах") }
domain-germanic-medieval = { -adj-sk(stem: "средневеков") } { -adj-sk(stem: "руны") }
domain-germanic-punctuation = { -adj-sk(stem: "руническ") } { -adj-sk(stem: "пунктуация") }


domain-germanic-title-pattern = { CAPITALIZE(domain-germanic) } { $type } { DOMAIN(level: 2) } { $name }
    .preview = { CAPITALIZE($type) } { DOMAIN(level: 2) } { $name }
    .tag = { domain-germanic } { $type } { DOMAIN(level: 2) } { $name }


# domain → germanic
# type → rune
# level 2 domain → elder-futhark
# name → ansuz
germanic-rune-elder-futhark-ansuz = Ансуз
germanic-rune-elder-futhark-berkanan = Беркана
germanic-rune-elder-futhark-dagaz = Дагаз
germanic-rune-elder-futhark-ehwaz = Эваз
# etc.

germanic-rune-futhorc-beorc = Бьорк
germanic-rune-futhorc-daeg = Дэй
# etc.
