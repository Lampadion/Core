# Project Tooling

A concise overview of auxiliary utilities used for validation, formatting, security, building, and packaging, along with installation instructions.

## Installation with mise

[mise](https://mise.jdx.dev) is the primary way to install the project tools. The repository's `.mise.toml` declares the Rust toolchain, Cargo utilities, Dioxus and WebAssembly tools, Node.js, Python-based utilities, and command-line tools.

Install mise itself on Windows using PowerShell:

```powershell
irm https://mise.run/powershell | iex
```

On Linux or macOS:

```sh
curl -fsSL https://mise.run | sh
```

Other installation methods are listed in [Installing mise](https://mise.jdx.dev/installing-mise.html).

From the repository root, review `.mise.toml`, then install the exact tool versions recorded in the project lockfile:

```sh
mise trust
mise install --locked
```

There is no need to run the standalone installation commands below after `mise install --locked`. Useful commands for checking and using the installation:

```sh
mise ls --current
mise doctor
mise lock --check
mise exec -- cargo deny check
```

### Locked tool versions

The project uses three complementary pieces of configuration:

- `.mise.toml` declares tool requests. A request may be an exact version, a version line such as `0.7` or `3`, or `latest`.
- `mise.lock` records the exact resolved versions, download URLs, and checksums where the backend provides them.
- `.mise/locks/` contains native dependency sidecars for npm and Python tools, such as `aube-lock.yaml` and `uv.lock`. These files lock the tools' own transitive dependencies.

### Updating tools

Inspect available updates without changing files or installations:

```sh
mise outdated
mise outdated --bump
```

The first command checks updates allowed by the current requests. The second also considers releases outside those requests, including new major versions.

To update locked versions within the configured requests without installing them:

```sh
mise lock --bump --dry-run
mise lock --bump
mise install --locked
```

To update only selected tools, name them explicitly:

```sh
mise lock --bump cargo:cargo-deny cargo:cargo-audit
mise install --locked
```

`mise lock --bump` updates `mise.lock` and the required sidecars but does not rewrite `.mise.toml`. Alternatively, `mise upgrade` installs updates within the configured requests and updates the lockfiles in one step:

```sh
mise upgrade --dry-run
mise upgrade
mise upgrade --bump
```

### Shell activation

Activation puts the tools selected for the current project on `PATH` automatically, so commands can be run directly without `mise exec -- <command>`.

For PowerShell, activate mise in the current session:

```powershell
mise activate pwsh | Out-String | Invoke-Expression
```

To activate it automatically in every new PowerShell session, add the command to `$PROFILE` once:

```powershell
if (-not (Test-Path $PROFILE)) {
  New-Item -ItemType File -Path $PROFILE -Force | Out-Null
}
Add-Content $PROFILE 'mise activate pwsh | Out-String | Invoke-Expression'
```

Then open a new terminal or reload the current profile:

```powershell
. $PROFILE
```

For Bash, Zsh, or Fish, add the corresponding activation line to the shell startup file:

```sh
# Bash: ~/.bashrc
eval "$(mise activate bash)"

# Zsh: ~/.zshrc
eval "$(mise activate zsh)"

# Fish: ~/.config/fish/config.fish
mise activate fish | source
```

Restart the shell after editing its startup file. See [Shell setup](https://mise.jdx.dev/shell-setup.html) for other shells and setup options. Docker, editor extensions, and the planned Miri setup are installed separately.

The commands in the individual tool sections are standalone alternatives for installations without mise.

---

## Rust Toolchain and Cargo Utilities

### [Rust](https://www.rust-lang.org)

The Rust toolchain for the workspace. `.mise.toml` selects the toolchain version, while `rust-toolchain.toml` declares components and compilation targets.

Standalone installation uses [rustup](https://rustup.rs):

```sh
rustup toolchain install 1.100.1 --profile default
```

### [cargo-msrv](https://github.com/foresterre/cargo-msrv)

Checks and manages the minimum supported Rust version (MSRV) declared by the project.

```sh
cargo install --locked cargo-msrv
```

### [cargo-binstall](https://github.com/cargo-bins/cargo-binstall)

Installs prebuilt binaries of Rust command-line tools instead of compiling them from source. The mise Cargo backend can use it automatically.

```sh
cargo install --locked cargo-binstall
```

### [cargo-reclaim](https://crates.io/crates/cargo-reclaim)

Reclaims disk space occupied by Cargo build artifacts.

```sh
cargo install --locked cargo-reclaim
```

---

## Dioxus and WebAssembly

### [Dioxus CLI](https://github.com/DioxusLabs/dioxus)

Provides the `dx` command for serving, building, and bundling Dioxus desktop and web applications. `.mise.toml` selects the Dioxus 0.7 CLI line.

```sh
cargo install --locked dioxus-cli --version "0.7"
```

### [twiggy](https://github.com/rustwasm/twiggy)

Analyzes the code size of WebAssembly binaries and helps locate size regressions.

```sh
cargo install --locked twiggy
```

### [wasm-tools](https://github.com/bytecodealliance/wasm-tools)

Command-line utilities for inspecting, validating, and transforming WebAssembly binaries.

```sh
cargo install --locked wasm-tools
```

### [Binaryen](https://github.com/WebAssembly/binaryen)

WebAssembly compiler infrastructure and optimization tools, including `wasm-opt`. `.mise.toml` installs Binaryen through the mise Aqua backend (`aqua:WebAssembly/binaryen`).

For standalone installation, download an archive for your platform from [Binaryen releases](https://github.com/WebAssembly/binaryen/releases) and add its `bin` directory to `PATH`.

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

Code formatter for web, markup, and text files. `.mise.toml` installs Prettier 3 as a command-line tool together with Node.js 26.

For a standalone global CLI installation:

```sh
npm install --global prettier@3
```

To install it as a project dependency instead:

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

### [Zig](https://ziglang.org)

Compiler and linker used by `cargo-zigbuild` for cross-compilation.

For standalone installation, download a package for your platform from [Zig downloads](https://ziglang.org/download/) and add its directory to `PATH`.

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

#### Linux development container

With the VS Code **Dev Containers** extension installed, select **Reopen in Container**. The first build may take several minutes.

To use Compose instead:

```sh
docker compose -f docker/compose.yaml --profile dev build linux-dev
docker compose -f docker/compose.yaml --profile dev run --rm linux-dev
```

Source changes remain on the host; Cargo and mise caches persist in named volumes. After changing the mise configuration or lockfiles, run `mise install --locked` in the container or rebuild the image.

#### Linux desktop build and runtime images

Build the desktop executables into `dist/linux/bin/`:

```sh
docker compose -f docker/compose.yaml --profile build run --rm linux-build
```

Build the runtime image:

```sh
docker compose -f docker/compose.yaml --profile runtime build linux-runtime
```

GUI display and global input access require host-specific configuration and are not enabled by default.

---

## Font Processing

### [fonttools](https://github.com/fonttools/fonttools)

Python library and command-line utilities for inspecting, converting, and manipulating font files.

```sh
pipx install fonttools
```

### [font-splitter](https://github.com/VdustR/font-splitter)

Splits fonts into subsets for web delivery. `.mise.toml` installs version 0.2.2 directly from the project's Git repository.

```sh
pipx install "git+https://github.com/VdustR/font-splitter.git@v0.2.2"
```

---

## Command-Line and Environment Utilities

### [uv](https://github.com/astral-sh/uv)

Python package and tool manager used by mise for Python-based command-line tools. The `python = "3.13"` entry in `.mise.toml` provides the managed interpreter required to replay locked PyPI dependency graphs; a system Python installation alone is not sufficient for `mise install --locked`.

For standalone installation on Windows:

```powershell
powershell -ExecutionPolicy ByPass -c "irm https://astral.sh/uv/install.ps1 | iex"
```

On Linux or macOS:

```sh
curl -LsSf https://astral.sh/uv/install.sh | sh
```

### [ripgrep](https://github.com/BurntSushi/ripgrep)

Fast recursive text search through the `rg` command.

```sh
cargo install --locked ripgrep
```

### [fd](https://github.com/sharkdp/fd)

Fast and convenient file and directory search. The Cargo package is named `fd-find`.

```sh
cargo install --locked fd-find
```

### [eza](https://github.com/eza-community/eza)

Command-line directory listing with file metadata, Git status, and tree output.

```sh
cargo install --locked eza
```

---

## Planned Tooling

### [Miri](https://github.com/rust-lang/miri)

An interpreter for Rust's mid-level intermediate representation (MIR) used to detect undefined behavior (UB), memory leaks, and borrowing violations in tests. Currently not used in the project due to its `nightly` toolchain requirement.

```sh
rustup +nightly component add miri
```
