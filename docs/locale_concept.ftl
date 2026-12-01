# SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
# SPDX-License-Identifier: MPL-2.0

default-title-pattern = ...
    .preview = ...
    .tag = ...

entry_identifier = character name

domain-title-pattern-domain-name = { CAPITALIZE(domain-name) } { $case } { $type } { $name }
    .preview = { CAPITALIZE($case) } { $type } { $name }
    .tag = { domain-name } { $case } { $type } { $name }

domain-entry_identifier = Name
    .preview = Text on Preview panel
    .meaning = What means the title
