# Lampadion Apps and Crates Architecture

This document describes the structure and purpose of the applications (`apps/`)
and crates (`crates/`) in the Lampadion workspace. It establishes module
boundaries and dependency directions across layers so contributors and tooling
share a clear view of where each piece of logic belongs.

It focuses on **architectural separation and module responsibilities**. Detailed
specifications for data formats, localization rules, and specific algorithms
live in dedicated concept documents (`character-entry.md`, `character-set.md`,
`locale.md`, `terms.md`).

## General Principles

- **OS-agnostic core:** Core models, data parsing rules, input pipelines, and
  representation transforms are decoupled from specific Windows, Linux, macOS,
  or Android APIs.

- **Separation of description, compilation, storage, and execution:**
  Declarative models and schemas are separated from template expansion,
  compilation into binary forms, indexed storage, search/queries, and runtime
  execution.

- **Input as a pipeline of distinct mechanisms:** Event capture, layout
  detection, bindings, sequences (`Compose`), IME-like modes, and output
  injection are handled as distinct components within a unified pipeline.

- **Isolation of platform and cross-process boundaries:** OS integration,
  inter-process communication (`IPC`), and foreign interfaces (`FFI` / JNI) are
  isolated from core domain logic.

- **Extensibility on top of the core:** User profiles, Rune mods, and extension
  containers (`.lec`) plug in through a dedicated extension layer without
  modifying built-in datasets.

## Layer Dependency Direction

```mermaid
flowchart TB
    APPS["apps/ (launcher, host, gui, cli, website)"]:::io
    EXT["extensions/ (extensions, package, scripting, hot-reload)"]:::core
    PIPE["input/lampadion-pipeline"]:::core
    INP["input/ (keyboard, layout, binding, compose, ime, modes)"]:::core
    PLAT["input/lampadion-platform"]:::platform
    INT["integration/ (ipc, ffi)"]:::platform
    SRV["services/ (query, search, db, compiler, expand, schema, data, l10n)"]:::data
    CORE["core/ (core, model, config, unicode, encoding)"]:::core
    PRES["presentation/ (ui, styles, assets)"]:::io

    APPS --> EXT & PIPE & INT & SRV & CORE & PRES
    EXT --> SRV & CORE & INT
    PIPE --> INP & PLAT & SRV & CORE
    INP --> PLAT & SRV & CORE
    SRV --> CORE
    INT --> CORE
    PRES --> CORE

    classDef platform fill:#dbeafe,stroke:#3b82f6,color:#1e3a8a
    classDef core fill:#fef3c7,stroke:#e2b041,color:#78350f
    classDef data fill:#dcfce7,stroke:#16a34a,color:#14532d
    classDef io fill:#f3f4f6,stroke:#6b7280,color:#111827

```

The dependency graph should remain a directed acyclic graph (DAG) with no
circular references across layers or within groups.

---

## Applications (`apps/`)

Executable entry points, shells, and standalone target applications in the
project.

### `lampadion-launcher`

Application entry point. Starts the background host and graphical interface,
coordinating process lifecycles.

### `lampadion-host`

Main application process housing runtime logic: running the input pipeline,
querying the symbol database, localization, profiles, extensions, and exchanging
data with the GUI.

### `lampadion-gui`

Graphical user interface (Dioxus Desktop): main window, symbol browsing and
search, settings, and auxiliary windows (mode selector, input hints). It does
not replace input processing logic in the host.

### `lampadion-cli`

Command-line interface for build and maintenance tasks: packaging extensions
into containers (`.lec`), scaffolding extensions, validating data, and developer
utilities.

### `lampadion-propylaion`

Project presentation website with feature overview, documentation, and web data.
Not part of the desktop/runtime application itself.

---

## Core Crates (`crates/core/`)

OS-independent base types, data models, configuration, and
Unicode/representation handling.

### `lampadion-core`

Base domain types, errors, identifiers, and shared traits used across layers
without operating system dependencies.

The crate root is organized by area of use. `common` contains only types shared
by at least two areas; area-specific modules are introduced only when code for
them exists. `common::identifier` owns the shared identifier alphabet,
validation errors, simple names, and normalized registry keys. Author-facing
identifier forms and their schema semantics remain in `lampadion-model`.

### `lampadion-model`

Declarative model for character sets (`CharacterSet`), entries
(`CharacterEntry`, `PhantomEntry`, `GroupEntry`, `MatrixEntry`,
`ReferencedEntry`), relations (`relations`), modes (`Mode`), triggers (`Key`,
`InputSequence`), and representations.

### `lampadion-config`

Configuration structures for the application, profiles, favorites, and
merge/override rules without OS-specific dependencies.

### `lampadion-unicode`

Core operations on code points and sequences, character normalization, and
composition for the core and processing pipeline.

### `lampadion-encoding`

Character representations (`repr`: HTML entities `Dec`/`Hex`/`Named`, LaTeX,
Typst, Alt codes, and code pages), encoding compatibility checks, reverse
sequence decoding, and code-input parsing/formatting.

---

## Input and Platform Crates (`crates/input/`)

Event capture, layouts, input mechanisms, pipeline orchestration, and platform
backends.

### `lampadion-platform`

Platform abstractions and OS backends (`windows`, `linux`, `macos`, `android`)
for global keyboard hooks, active system layout detection, system input
services, and character/text injection.

### `lampadion-keyboard`

Keyboard event normalization, physical and logical keys/codes (including USB HID
Usage IDs), modifiers (`Left*`/`Right*` and side-agnostic), and lock states
(`CapsLock`, `NumLock`, `ScrollLock`).

### `lampadion-layout`

Current active layout detection and virtual/simulated layouts across writing
systems.

### `lampadion-binding`

Multilayer key bindings (`Bind`) scoped by layout set, modifiers, lock states,
and active mode.

### `lampadion-compose`

Sequence engine (`Compose` / `InputSequence`): sequence buffer management,
prefix/match lookup, casing rules, and reference expansion.

### `lampadion-domains`

Domain input modes for specific scripts and specialized character sets: managing
active domain state, context, and bindings scoped to a domain.

### `lampadion-ime`

IME-like input engine: per-keystroke interpretation, syllable/word buffer
tracking, rewrite rules, and replacing previously emitted text (schemes modeled
after Telex, VNI, Pinyin, and other romanizations).

### `lampadion-modes`

Input modes (`Default`, `Domain`, and state machines for
syllables/romanizations) and their context management.

### `lampadion-pipeline`

Input processing pipeline: execution order of modes, `Compose`, and bindings,
conflict resolution, and producing output actions.

---

## Service and Data Crates (`crates/services/`)

Initial RON data handling, schemas, template expansion, compilation, storage,
queries, search, and localization.

### `lampadion-data`

Primary layer for working with RON data (including `data/application` and
`data/website` directories inside the crate): loading, parsing, and accessing
datasets while keeping heavy application data separate from website data.

### `lampadion-schema`

Definition and validation of set and entry schemas, schema versions, identifier
rules (`CharacterIdSchema`), merge policies (`merge_policy`), and defaults
(`defaults`).

### `lampadion-expand`

Expansion of shared definitions (`definitions` / `Use`), group entries
(`GroupEntry` with `members` — a compact representation of multiple related
entries via a single entry), matrix entries (`MatrixEntry`) across axes and
computation rules, referenced entries (`ReferencedEntry`) selected by registry
queries, and derived entries (`PhantomEntry`) with overrides applied.

### `lampadion-compiler`

Compilation and normalization of datasets, patches, and relations into forms
ready for runtime execution and packaging.

### `lampadion-db`

Local symbol store, index construction, relation/reference resolution, and
integrity validation on load.

### `lampadion-icu`

ICU service layer: querying Unicode character properties, categories, scripts,
blocks, casing rules, and reference data powering the full Unicode map
(`charmap`-style view alongside the curated library, and aiding development).

### `lampadion-unihan`

Unihan data service: parsing external `.txt` files from `Unihan.zip` (without a
third-party Unihan crate) and exposing CJK character properties for the full
Unicode map and search.

### `lampadion-query`

Composable queries, filtering, relation graph traversal, and data projections
over the symbol store, search, locales, and input context.

### `lampadion-search`

Searching symbols and entries by names, abbreviations, code points, tags, and
metadata.

### `lampadion-l10n`

Fluent (`.ftl`) localization: keys, title/tag/preview generation templates,
grammatical forms, and segment variables.

---

## Extension Crates (`crates/extensions/`)

Mods, extension containers, scripting, and hot reload.

### `lampadion-extensions`

Extensions and mods management: manifests, namespaces, user overrides, and
extension lifecycle.

### `lampadion-package`

Packaging, unpacking, integrity verification, and reading extension containers
(`.lec`: compiled Rune scripts, styles, data).

### `lampadion-scripting`

Compilation and execution of Rune scripts/mods (`.rn` / `.unit`) and exposing
host APIs to extensions.

### `lampadion-hotswap`

File change watching and hot reloading for configurations, datasets,
localizations, and extension scripts.

---

## Integration Crates (`crates/integration/`)

External and inter-process data and call boundaries.

### `lampadion-env`

OS environment layer: system language and locale detection, environment
parameters, and OS queries outside the keyboard input pipeline.

### `lampadion-ipc`

Inter-process communication (`IPC`) protocol and transport across application
components (host, GUI, launcher, CLI).

### `lampadion-ffi`

Foreign function interface (`FFI` / JNI) bridging Rust code with external
clients, primarily the Kotlin Android keyboard app.

---

## Presentation Crates (`crates/presentation/`)

Visual assets, styles, and shared UI components.

### `lampadion-assets`

Graphics assets, icons, fonts, and static resources for the GUI, website, and
presentation materials.

### `lampadion-styles`

Stylesheets (SCSS / CSS), themes, design tokens, and styling rules for the GUI
and website.

### `lampadion-ui`

Shared UI components and widgets reused across `lampadion-gui` and
`lampadion-propylaion`.

## Repository crates layout

```text
apps/
    lampadion-cli          # extension packaging (.lec), scaffolding, validation and dev utilities
    lampadion-gui          # Dioxus GUI and auxiliary windows
    lampadion-host         # application runtime logic
    lampadion-launcher     # entry point
    lampadion-propylaion      # presentation site, not part of the app
crates/
    core/
        lampadion-config
        lampadion-core
        lampadion-encoding
        lampadion-model
        lampadion-unicode
    extensions/
        lampadion-extensions
        lampadion-hotswap
        lampadion-package
        lampadion-scripting
    input/
        lampadion-binding
        lampadion-compose
        lampadion-domains
        lampadion-ime
        lampadion-keyboard
        lampadion-layout
        lampadion-modes
        lampadion-pipeline
        lampadion-platform
    integration/
        lampadion-env
        lampadion-ffi      # status undecided, Rust + Kotlin Android keyboard app
        lampadion-ipc
    presentation/
        lampadion-assets   # graphics and assets
        lampadion-styles   # SCSS / styles
        lampadion-ui       # components shared by GUI and website
    services/
        lampadion-compiler
        lampadion-data     # RON data sources and primary data layer (data/application, data/website)
        lampadion-db
        lampadion-expand
        lampadion-icu
        lampadion-l10n
        lampadion-query
        lampadion-schema
        lampadion-search
        lampadion-unihan
```
