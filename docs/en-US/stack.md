# Lampadion Technology Stack

This document describes the technology stack of the **Lampadion** project as a
whole—from core languages and runtime tools to data formats, localization, input
handling, build setup, and testing.

## Core Stack Overview

- **Core:** Rust (`edition = "2024"`, `rust-version = "1.94"`, `resolver = "3"`)

- **UI:** Dioxus (`0.7.10`, planning a move to `0.8+` with Blitz) + SCSS
  (`grass`)

- **Scripting & Mods:** Rune (`0.14.2`, `.rn` scripts and `.unit` bytecode
  inside `.lec` packages)

- **Data & Serialization:** RON (`ron`), `rkyv`, `serde`

- **Localization:** Project Fluent (`fluent-bundle`, `fluent-langneg`,
  `fluent-syntax`, `unic-langid`, `dioxus-i18n`, `.ftl` files)

- **Unicode & Text Properties:** ICU (`icu` with `compiled_data`, `serde`,
  `sync`)

- **Async & File Watching:** `tokio`, `notify`

- **Input & IME:** `keytap`, `imekit`, and custom input pipeline modules

## Detailed Component Breakdown

### Language, Compilation, and Code Quality Rules

- **Rust (`edition = "2024"`, `rust-version = "1.94"`, `resolver = "3"`):** the
  primary language across the entire workspace (applications in `apps/`, crates
  in `crates/`, and build/dev tasks in `xtask`).

- **Forbidden unsafe code:** `unsafe_code = "forbid"` is enforced at the
  workspace level.

- **Static analysis (Clippy):** enabled lint groups include `all`, `pedantic`,
  and `nursery`, alongside warnings for `unwrap_used`, `expect_used`, `panic`,
  and `collapsible_if`.

- **Build profiles:**

  - `release` — speed-focused optimization (`opt-level = 3`), `lto = "thin"`,
    `codegen-units = 1`, debug info disabled, incremental builds disabled;

  - `web-release` — size-focused optimization (`opt-level = "z"`), full
    `lto = true`, `panic = "abort"`, and `strip = "debuginfo"`.

### User Interface and Styling

- **Dioxus (`0.7.10`, `dioxus-html-macro`, `dioxus-i18n`):** powers the desktop
  graphical interface (`lampadion-gui`), auxiliary windows (mode switcher, input
  hints/popups), and shared UI components (`lampadion-ui`) reused across the GUI
  and the website (`lampadion-propylaion`). Documentation notes an upcoming
  transition to Dioxus `0.8+` with Blitz.

- **SCSS and `grass` (`0.13`):** stylesheets are authored in SCSS and compiled
  to CSS; design tokens, themes, and styles live in `lampadion-styles` and are
  shared between the GUI and the website.

- **Graphics Assets and Icons:** vector/raster graphics, fonts, and assets are
  organized in `lampadion-assets`, while `svg-to-icons` (`0.3.0`) supports
  generating/processing icons from SVG.

### Scripting, Extensions, and Packaging

- **Rune (`0.14.2`):** embedded scripting language for mods and extensions.
  Scripts (`.rn`) can run directly or be compiled into bytecode (`.unit`).

- **Extension Containers (`.lec` — *Lampadion Extension Container*):** packaging
  format for extensions bundling compiled Rune scripts, stylesheets (`.scss` /
  compiled `.css`), data, and assets, alongside source-based extension
  directories.

- **Inter-Process and External Integration:** internal communication across
  processes (host, GUI, launcher, CLI) uses a dedicated IPC layer
  (`lampadion-ipc`), while external integrations (such as a Kotlin keyboard
  client on Android) use FFI / JNI (`lampadion-ffi`).

### Data Formats and Storage

- **RON (`ron = "0.12.3"`):** primary human-readable declarative format for
  character sets (`CharacterSet`), entries (`CharacterEntry`, `PhantomEntry`,
  `MatrixEntry`, `GroupEntry`), configurations, user profiles, bindings, and
  schemas.

- **`rkyv` (`0.8.18`):** used for binary data representations/artifacts (such as
  precompiled extension data and `.lec` containers).

- **`serde` (`1.0.229`, `derive`):** standard serialization and deserialization
  layer across Rust data structures.

### Unicode, Normalization, and Localization

- **ICU (`icu = "2.4.0"`):** source of Unicode facts—official character names,
  categories, scripts, blocks, casing rules, and normalization (NFC /
  NFD)—avoiding manual duplication in the character database.

- **Project Fluent (`fluent-bundle`, `fluent-langneg`, `fluent-syntax`,
  `unic-langid`, `dioxus-i18n`):** localization of UI elements, domains, and
  groups, as well as generating localized titles, tags, and preview labels via
  `.ftl` patterns, including identifier segment variables, functions
  (`CAPITALIZE()`), and inflection terms (`-adj-sk()`).

### Input, Layouts, and System Integration

- **`keytap` (`0.4.0`) and `imekit` (`0.2.3`):** libraries for keyboard input
  handling and IME-style mechanics (syllable/phonetic input and romanizations
  such as Telex, VNI, and Pinyin), complemented by custom input pipeline modules
  (code normalization including USB HID Usage IDs, modifiers with left/right
  distinctions and lock states, virtual layouts, multilayer bindings, `Compose`
  / `InputSequence`, IME modes, and domains).

- **Platform Backends:** isolated implementations per target OS (primarily
  **Windows** and **Linux**, with **macOS** and **Android** planned later) for
  global keyboard hooks, active layout detection, text/character injection, and
  system text services.

### Async, Hot Reload, and Web Utilities

- **`tokio` (`1.54.1`):** asynchronous runtime for background and process/IO
  tasks.

- **`notify` (`9.0.0`):** filesystem watcher used to track changes in configs,
  data, localizations, and extensions for hot reloading (`lampadion-hotswap`).

- **`gloo-timers` (`0.4.1`) and `gloo-net` (`0.8.0`):** utilities for web/WASM
  environments, timers, and networking.

### Testing

- **`proptest` (`1`):** property-based testing for verifying invariants in
  databases, parsers, and data transformations.
