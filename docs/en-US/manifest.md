<!-- # @agent-ignore: DO NOT EDIT OR MODIFY THIS FILE UNDER ANY CIRCUMSTANCES -->

# Lampadion Project Manifesto

Lampadion is a cross-platform application designed to extend user keyboard
input capabilities on a device.

## Project Concept

The core idea of Lampadion is to provide comprehensive access to a wide range
of characters for regular use, removing the limitations of standard keyboards
and the inconveniences associated with various input tasks: multilingual
writing, typography, linguistic research, and more.

Instead of being tied to standard keyboard layouts, Lampadion offers a
flexible input system featuring the parallel coexistence of multiple methods
for producing a target character. This hybrid scheme makes it possible to type
thousands of characters without spending time searching for, copying, and
pasting them or looking up alternative input methods, while users are free to
adapt typing methods to their individual needs.

## Application Forms

- **Desktop application** — the primary, full-featured implementation of the
  project, including all capabilities, data, and input mechanisms.
- **Web application** — a limited implementation providing access to browsing,
  searching, and exploring the data also available in the desktop application.
- **Mobile application** — an alternative implementation providing the
  project's functionality through its own system keyboard.

## Core Stack

- **Programming language:** Rust
- **GUI rendering:** Dioxus Native
- **Localization:** Project Fluent
- **Data representation:** Rusty Object Notation
- **Extension scripting language:** Rune
- **Build system:** Cargo + xtask tasks
- **Primary platforms:** Windows, Linux
- **Potential expansion platforms:** macOS, iOS, Android

## Mobile Stack

### Android

- **Platform layer language:** Kotlin
- **GUI rendering:** Jetpack Compose
- **Build system:** Gradle

### iOS

- **Platform layer language:** Swift
- **GUI rendering:** UIKit
- **Build system:** Xcode Build System

## Features

- **Character library** — a curated collection of entries with additional
  details and representations.
- **Character browser** — viewing and exploring Unicode characters and
  additional collections.
- **Search** — searching for characters by name, code point, category, script,
  and other properties.
- **User input** — using various mechanisms for direct character input.
- **Configuration** — configuring input mechanisms and their individual
  parameters.

## Input Mechanisms

Lampadion provides several independent input mechanisms designed for different
use cases.

- **Key bindings** — direct binding of characters and sequences to key
  combinations.
- **Composition** — sequential character input using special compose
  sequences.
- **IME** — specialized input systems implementing language- and script-specific
  typing methods. These may include phonetic input, romanization,
  transliteration, input via syllabic and other linguistic sequences, as well
  as dictionary-based conversion and candidate selection.
- **Text expansion** — automatic substitution of text and dynamically generated
  values from defined abbreviations.

## Extensibility

Lampadion's architecture allows extending functionality without modifying the
application's core source code.

- **Add-ons** — pluggable components that extend the application's
  functionality.
- **Custom input methods** — creating and integrating additional input
  processing mechanisms.
- **Collections** — adding custom character sets and reference data.
- **Scripting** — using Rune to implement additional logic.
- **Configurations** — configuring and sharing custom parameter sets.

## Platform Compatibility

Lampadion's functionality adapts to the capabilities and limitations of target
operating systems. Specific input mechanisms and system integrations may vary
depending on the platform.
