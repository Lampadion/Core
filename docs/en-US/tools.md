# Project Tooling

A concise overview of auxiliary utilities used for validation, formatting, security, building, and packaging, along with installation instructions.

---

## Licensing, SBOM, and Dependency Auditing

### [REUSE](https://reuse.software)

Verifies file compliance with the REUSE specification (`reuse lint`), SPDX headers, rules for non-textual assets, and the `LICENSES/` directory.

```sh
pipx install reuse[charset-normalizer]
```

### [cargo-about](https://github.com/EmbarkStudios/cargo-about)

Generates a consolidated HTML report (`THIRD_PARTY_LICENSES.html`) containing licenses and notices for third-party crates.

```sh
cargo install --locked --features cli cargo-about
```

### [cargo-cyclonedx](https://github.com/cyclonedx/cyclonedx-rust-cargo)

Generates CycloneDX SBOM files (`<bin>.cdx.json`) for project builds.

```sh
cargo install cargo-cyclonedx
```

### [cargo-deny](https://github.com/embarkstudios/cargo-deny)

Checks the dependency graph against `deny.toml` (license policies, sources, bans, and advisories).

```sh
cargo install --locked cargo-deny
```

### [cargo-auditable](https://github.com/rust-secure-code/cargo-auditable)

Embeds a compressed list of compiled crates into executable metadata during the build.

```sh
cargo install cargo-auditable
```

### [cargo-audit](https://github.com/rustsec/rustsec/tree/main/cargo-audit)

Audits project dependencies and compiled binaries (`cargo audit bin`) for known vulnerabilities from the RustSec advisory database.

```sh
cargo install cargo-audit
```

---

## Formatting, Linting, and Text Validation

### [rustfmt](https://github.com/rust-lang/rustfmt)

Automatic formatting for Rust source code (`cargo fmt`).

```sh
rustup component add rustfmt
```

### [clippy](https://github.com/rust-lang/rust-clippy)

Static analyzer for Rust (`cargo clippy`) to enforce code quality and project constraints.

```sh
rustup component add clippy
```

### [taplo](https://github.com/tamasfe/taplo)

Formatting and validation for TOML files (`Cargo.toml`, configuration files).

```sh
cargo install taplo-cli --locked
```

### [rumdl](https://github.com/rvben/rumdl)

Linter and formatter for Markdown documentation.

```sh
cargo install rumdl
```

Visual Studio Code extension: [rumdl - Markdown Linter](https://marketplace.visualstudio.com/items?itemName=rvben.rumdl)

### [prettier](https://prettier.io)

Code formatter for web, markup, and text files.

```sh
npm install --save-dev --save-exact prettier
```

```sh
yarn add --dev --exact prettier
```

```sh
pnpm add --save-dev --save-exact prettier
```

```sh
bun add --dev --exact prettier
```

Visual Studio Code extension: [Prettier - Code formatter](https://marketplace.visualstudio.com/items?itemName=esbenp.prettier-vscode)

### [typos](https://github.com/crate-ci/typos)

Finds spelling mistakes in source code, comments, and documentation.

```sh
cargo install typos-cli --locked
```

Visual Studio Code extension: [Typos spell checker](https://marketplace.visualstudio.com/items?itemName=tekumara.typos-vscode)

### [editorconfig](https://editorconfig.org)

Consistent indentation, encoding, and line-ending rules defined via `.editorconfig`.

- Built-in support in the editor/IDE or a plugin implementing the EditorConfig specification.

Visual Studio Code extension: [EditorConfig](https://marketplace.visualstudio.com/items?itemName=editorconfig.editorconfig)

---

## Building, Cross-Compilation, Fuzzing, and Environment

### [cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild)

Cross-compiles Rust using Zig with support for targeting specific glibc and OS versions.

```sh
cargo install cargo-zigbuild
```

Requires [zig](https://ziglang.org) to be installed.

### [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz)

Fuzz testing for crates using `libFuzzer` (typically run on `nightly`).

```sh
cargo install cargo-fuzz
```

### [cargo-dist](https://github.com/axodotdev/cargo-dist)

Builds release packages and installers, and generates release manifests and CI workflows.

```sh
cargo install cargo-dist --locked
```

### [docker](https://www.docker.com)

Isolated build, testing, and development environments (including Dev Containers and WSL2).

- Docker Desktop (Windows/macOS) or Docker Engine (Linux) from official Docker distribution sources.

Visual Studio Code extension: [Docker](https://marketplace.visualstudio.com/items?itemName=ms-azuretools.vscode-docker)

---

## Planned Tooling

### [Miri](https://github.com/rust-lang/miri)

An interpreter for Rust's mid-level intermediate representation (MIR) used to detect undefined behavior (UB), memory leaks, and borrowing violations in tests. Currently not used in the project due to its `nightly` toolchain requirement.

```sh
rustup +nightly component add miri
```
