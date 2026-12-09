# Инструментарий проекта

Краткий перечень вспомогательных утилит для проверок, форматирования, безопасности, сборки и упаковки, а также способы их установки.

---

## Лицензирование, SBOM и аудит зависимостей

### [REUSE](https://reuse.software)

Проверка соответствия файлов спецификации REUSE (`reuse lint`), SPDX-заголовков, правил для нетекстовых ресурсов и каталога `LICENSES/`.

```sh
pipx install reuse[charset-normalizer]
```

### [cargo-about](https://github.com/EmbarkStudios/cargo-about)

Генерация сводного HTML-отчёта (`THIRD_PARTY_LICENSES.html`) по лицензиям и уведомлениям сторонних крейтов.

```sh
cargo install --locked --features cli cargo-about
```

### [cargo-cyclonedx](https://github.com/cyclonedx/cyclonedx-rust-cargo)

Формирование SBOM-файлов `<bin>.cdx.json` в формате CycloneDX для сборок проекта.

```sh
cargo install cargo-cyclonedx
```

### [cargo-deny](https://github.com/embarkstudios/cargo-deny)

Проверка графа зависимостей по `deny.toml` (политики лицензий, источники, запреты и уязвимости).

```sh
cargo install --locked cargo-deny
```

### [cargo-auditable](https://github.com/rust-secure-code/cargo-auditable)

Встраивание сжатого перечня скомпилированных крейтов в метаданные исполняемых файлов при сборке.

```sh
cargo install cargo-auditable
```

### [cargo-audit](https://github.com/rustsec/rustsec/tree/main/cargo-audit)

Проверка зависимостей и собранных бинарников (`cargo audit bin`) на известные уязвимости из базы RustSec.

```sh
cargo install cargo-audit
```

---

## Форматирование, линтинг и проверка текста

### [rustfmt](https://github.com/rust-lang/rustfmt)

Автоматическое форматирование исходного кода Rust (`cargo fmt`).

```sh
rustup component add rustfmt
```

### [clippy](https://github.com/rust-lang/rust-clippy)

Статический анализатор Rust (`cargo clippy`) для контроля качества кода и соблюдения ограничений проекта.

```sh
rustup component add clippy
```

### [taplo](https://github.com/tamasfe/taplo)

Форматирование и валидация TOML-файлов (`Cargo.toml`, конфигурации).

```sh
cargo install taplo-cli --locked
```

### [rumdl](https://github.com/rvben/rumdl)

Линтер и форматтер Markdown-документации.

```sh
cargo install rumdl
```

Расширение Visual Studio Code: [rumdl - Markdown Linter](https://marketplace.visualstudio.com/items?itemName=rvben.rumdl)

### [prettier](https://prettier.io)

Форматирование веб-, разметочных и текстовых файлов.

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

Расширение Visual Studio Code: [Prettier - Code formatter](https://marketplace.visualstudio.com/items?itemName=esbenp.prettier-vscode)

### [typos](https://github.com/crate-ci/typos)

Поиск опечаток в исходном коде, комментариях и документации.

```sh
cargo install typos-cli --locked
```

Расширение Visual Studio Code: [Typos spell checker](https://marketplace.visualstudio.com/items?itemName=tekumara.typos-vscode)

### [editorconfig](https://editorconfig.org)

Единые правила отступов, кодировок и окончаний строк через файл `.editorconfig`.

- Встроенная поддержка в редакторе/IDE либо плагин по спецификации EditorConfig.

Расширение Visual Studio Code: [EditorConfig](https://marketplace.visualstudio.com/items?itemName=editorconfig.editorconfig)

---

## Сборка, кросс-компиляция, фаззинг и окружение

### [cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild)

Кросс-компиляция Rust через Zig с поддержкой целевых версий glibc и ОС.

```sh
cargo install cargo-zigbuild
```

Необходим установленный [zig](https://ziglang.org).

### [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz)

Фаззинг-тестирование крейтов с использованием `libFuzzer` (обычно запускается на `nightly`).

```sh
cargo install cargo-fuzz
```

### [cargo-dist](https://github.com/axodotdev/cargo-dist)

Сборка релизных пакетов и установщиков, генерация релизных манифестов и CI-конфигураций.

```sh
cargo install cargo-dist --locked
```

### [docker](https://www.docker.com)

Изолированные среды сборки, тестирования и разработки (включая Dev Containers и WSL2).

- Docker Desktop (Windows/macOS) или Docker Engine (Linux) из официальных источников Docker.

Расширение Visual Studio Code: [Docker](https://marketplace.visualstudio.com/items?itemName=ms-azuretools.vscode-docker)

---

## Планируемые инструменты

### [Miri](https://github.com/rust-lang/miri)

Интерпретатор среднего представления Rust (MIR) для обнаружения неопределённого поведения (UB), утечек памяти и нарушений модели заимствований в тестах. В данный момент не используется в проекте из-за зависимости от `nightly`-тулчейна.

```sh
rustup +nightly component add miri
```
