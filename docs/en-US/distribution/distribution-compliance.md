<!--
  SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
  SPDX-License-Identifier: MPL-2.0
-->

# Distribution Licensing Compliance

This document explains how licensing requirements for Lampadion's own code, project assets, and third-party dependencies are met when building and distributing release artifacts.

## Overview

Lampadion's source code is licensed under the [Mozilla Public License 2.0](https://www.mozilla.org/en-US/MPL/2.0/) (`MPL-2.0`), and graphics and design assets are licensed under `CC-BY-NC-SA-4.0` (see `REUSE.toml` and the `LICENSES/` directory). In addition to project-owned files, Lampadion uses third-party crates and external materials under their own licenses.

When distributing compiled binaries and release packages, license compliance combines pre-build repository checks with artifacts generated automatically during the `xtask` build:

| Mechanism / tool | Role in build and distribution | Output / artifact |
| :--- | :--- | :--- |
| **REUSE** (`reuse lint`) | Copyright and license declaration for every repository file | SPDX headers, `REUSE.toml`, license texts in `LICENSES/` |
| **cargo-deny** (`cargo deny check`) | Dependency license and source policy enforcement before building | Dependency graph validation against `deny.toml` |
| **cargo-about** | Summary of third-party crate licenses and notice texts | `THIRD_PARTY_LICENSES.html` in the distribution |
| **cargo-cyclonedx** | Machine-readable software bill of materials (SBOM) for binaries | `<bin>.cdx.json` files in CycloneDX JSON format |
| **cargo-auditable** | Dependency list embedded directly inside compiled binaries | Compiled crate names and versions inside binary sections |

## Repository files and assets (REUSE)

License tracking for source files, data files (`.ron`), localization files (`.ftl`), and assets follows the [REUSE](https://reuse.software/) specification:

- files that support comments carry `SPDX-FileCopyrightText` and `SPDX-License-Identifier` headers;
- binary and non-text files (such as graphics and fonts) are covered by rules in `REUSE.toml`;
- full license texts for licenses used in the repository are stored under `LICENSES/`.

Running `reuse lint` checks that files entering distribution do not lack license or copyright metadata.

## Dependency policy (cargo-deny)

Before builds are assembled, the Cargo dependency graph is checked with [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) against `deny.toml`, catching incompatible or disallowed licenses before linking and packaging.

## Build-time notice artifacts (`xtask`)

Building a release via `xtask` produces two accompanying artifacts shipped alongside the binaries:

### Third-party license summary (`cargo-about` → `THIRD_PARTY_LICENSES.html`)

[`cargo-about`](https://github.com/EmbarkStudios/cargo-about) inspects the resolved dependency tree of the built crates and renders `THIRD_PARTY_LICENSES.html` using the project's configuration and templates.

This file satisfies notice and license-text distribution requirements of common open-source licenses (such as `MIT`, `Apache-2.0`, and `BSD`) for binary distributions.

### Software bill of materials (`cargo-cyclonedx` → `*.cdx.json`)

[`cargo-cyclonedx`](https://github.com/CycloneDX/cyclonedx-rust-cargo) runs during the build with:

```sh
cargo cyclonedx --format json --describe binaries
```

For each built binary, this produces a `<bin>.cdx.json` SBOM in [CycloneDX](https://cyclonedx.org/) JSON format listing the components included in that binary, their versions, and their SPDX license identifiers.

## Embedded dependency manifest (`cargo-auditable`)

Lampadion binaries are built with [`cargo-auditable`](https://github.com/rust-secure-code/cargo-auditable), which embeds a compressed JSON manifest of compiled crates and their exact versions inside a dedicated section of the executable.

`cargo-auditable` **does not embed license identifiers or license texts into the binary**—those are provided via `THIRD_PARTY_LICENSES.html` and `<bin>.cdx.json`. Instead, the embedded dependency list lets anyone inspecting the binary (even without source access or sidecar files) determine which crate versions were compiled into it and check them against license documentation or advisories (for example, via `cargo audit bin <path-to-binary>`).

## Redistribution requirements

When redistributing official Lampadion builds or distributing builds compiled from source, keep the following with the distribution:

1. The `MPL-2.0` license text (and applicable texts from `LICENSES/`).
2. The generated `THIRD_PARTY_LICENSES.html` notice file.
3. The corresponding `<bin>.cdx.json` SBOM files (when distributing compiled binaries).
4. Information on source code availability as required by Section 3.2 of `MPL-2.0`.
