<!--
  SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
  SPDX-License-Identifier: CC-BY-SA-4.0

  #  Инструкция для агента:
      Перед редактированием данного файла
      необходимо составить пользователю явный запрос
      на разрешение редактирование файла.
-->

# Инструментарий проекта

Инструментарий проекта объединяет вспомогательные утилиты, обеспечивающие
проверки, форматирование, безопасность, сборку и упаковку. Основной способ
установки — [mise](https://mise.jdx.dev); для каждого инструмента приведены
автономные альтернативы установки без него.

## Установка через mise

[mise](https://mise.jdx.dev) — основной способ установки инструментов проекта.
Файл `.mise.toml` в репозитории объявляет тулчейн Rust, Cargo-утилиты,
инструменты Dioxus и WebAssembly, Node.js, Python-утилиты и утилиты командной
строки.

Установка самого mise в Windows через PowerShell:

```powershell
irm https://mise.run/powershell | iex
```

В Linux или macOS:

```sh
curl -fsSL https://mise.run | sh
```

Другие способы описаны в
[Installing mise](https://mise.jdx.dev/installing-mise.html).

Из корня репозитория проверьте содержимое `.mise.toml`, затем установите точные
версии инструментов, зафиксированные в lock-файле проекта:

```sh
mise trust
mise install --locked
```

После `mise install --locked` выполнять приведённые ниже команды автономной
установки не нужно. Команды для проверки и использования установленного
окружения:

```sh
mise ls --current
mise doctor
mise lock --check
mise exec -- cargo deny check
```

### Фиксация версий инструментов

Проект использует три взаимодополняющие части конфигурации:

- `.mise.toml` объявляет запросы инструментов. Запросом может быть точная
  версия, линейка версий вроде `0.7` или `3`, либо `latest`.
- `mise.lock` фиксирует точные разрешённые версии, URL загрузок и контрольные
  суммы, если бэкенд их предоставляет.
- `.mise/locks/` содержит sidecar-файлы нативных графов зависимостей npm- и
  Python-инструментов, например `aube-lock.yaml` и `uv.lock`. Они фиксируют
  собственные транзитивные зависимости инструментов.

### Обновление инструментов

Просмотр доступных обновлений без изменения файлов и установленных инструментов:

```sh
mise outdated
mise outdated --bump
```

Первая команда проверяет обновления, разрешённые текущими запросами. Вторая
также учитывает релизы за их пределами, включая новые мажорные версии.

Обновление зафиксированных версий в пределах настроенных запросов без их
установки:

```sh
mise lock --bump --dry-run
mise lock --bump
mise install --locked
```

Для обновления только выбранных инструментов укажите их явно:

```sh
mise lock --bump cargo:cargo-deny cargo:cargo-audit
mise install --locked
```

Команда `mise lock --bump` обновляет `mise.lock` и необходимые sidecar-файлы, но
не переписывает `.mise.toml`. Альтернативно, `mise upgrade` за один шаг
устанавливает обновления в пределах настроенных запросов и обновляет lock-файлы:

```sh
mise upgrade --dry-run
mise upgrade
mise upgrade --bump
```

### Активация в оболочке

Активация автоматически добавляет инструменты, выбранные для текущего проекта, в
`PATH`, поэтому команды можно запускать напрямую, без `mise exec -- <command>`.

Для PowerShell активируйте mise в текущей сессии:

```powershell
mise activate pwsh | Out-String | Invoke-Expression
```

Чтобы mise активировался автоматически в каждой новой сессии PowerShell, один
раз добавьте команду в `$PROFILE`:

```powershell
if (-not (Test-Path $PROFILE)) {
  New-Item -ItemType File -Path $PROFILE -Force | Out-Null
}
Add-Content $PROFILE 'mise activate pwsh | Out-String | Invoke-Expression'
```

Затем откройте новый терминал или перезагрузите текущий профиль:

```powershell
. $PROFILE
```

Для Bash, Zsh или Fish добавьте соответствующую строку активации в файл запуска
оболочки:

```sh
# Bash: ~/.bashrc
eval "$(mise activate bash)"

# Zsh: ~/.zshrc
eval "$(mise activate zsh)"

# Fish: ~/.config/fish/config.fish
mise activate fish | source
```

После изменения файла запуска перезапустите оболочку. Другие оболочки и варианты
настройки описаны в [Shell setup](https://mise.jdx.dev/shell-setup.html).
Docker, расширения редакторов и Miri устанавливаются отдельно.

Команды в разделах отдельных инструментов приведены как автономные альтернативы
установки без mise.

---

## Тулчейн Rust и Cargo-утилиты

### [Rust](https://www.rust-lang.org)

Тулчейн Rust для workspace. `.mise.toml` выбирает версию тулчейна, а
`rust-toolchain.toml` объявляет компоненты и цели компиляции.

Для автономной установки используется [rustup](https://rustup.rs):

```sh
rustup toolchain install 1.100.1 --profile default
```

### [cargo-msrv](https://github.com/foresterre/cargo-msrv)

Проверка и управление минимальной поддерживаемой версией Rust (MSRV),
объявленной проектом.

```sh
cargo install --locked cargo-msrv
```

### [cargo-binstall](https://github.com/cargo-bins/cargo-binstall)

Установка готовых бинарников Rust-утилит вместо их компиляции из исходного кода.
Cargo-бэкенд mise может использовать её автоматически.

```sh
cargo install --locked cargo-binstall
```

### [cargo-reclaim](https://crates.io/crates/cargo-reclaim)

Освобождение дискового пространства, занятого артефактами сборок Cargo.

```sh
cargo install --locked cargo-reclaim
```

---

## Dioxus и WebAssembly

### [Dioxus CLI](https://github.com/DioxusLabs/dioxus)

Предоставляет команду `dx` для запуска, сборки и упаковки десктопных и
веб-приложений Dioxus. `.mise.toml` выбирает линейку CLI Dioxus 0.7.

```sh
cargo install --locked dioxus-cli --version "0.8.0-alpha.4"
```

### [twiggy](https://github.com/rustwasm/twiggy)

Анализ размера кода WebAssembly-бинарников и поиск причин его увеличения.

```sh
cargo install --locked twiggy
```

### [wasm-tools](https://github.com/bytecodealliance/wasm-tools)

Утилиты командной строки для просмотра, валидации и преобразования
WebAssembly-бинарников.

```sh
cargo install --locked wasm-tools
```

### [Binaryen](https://github.com/WebAssembly/binaryen)

Инфраструктура компиляции и оптимизации WebAssembly, включая `wasm-opt`.
`.mise.toml` устанавливает Binaryen через Aqua-бэкенд mise
(`aqua:WebAssembly/binaryen`).

Для автономной установки скачайте архив для своей платформы из
[релизов Binaryen](https://github.com/WebAssembly/binaryen/releases) и добавьте
его каталог `bin` в `PATH`.

---

## Лицензирование, SBOM и аудит зависимостей

### [REUSE](https://reuse.software)

Проверка соответствия файлов спецификации REUSE (`reuse lint`), SPDX-заголовков,
правил для нетекстовых ресурсов и каталога `LICENSES/`.

```sh
pipx install reuse[charset-normalizer]
```

### [cargo-about](https://github.com/EmbarkStudios/cargo-about)

Генерация сводного HTML-отчёта (`THIRD_PARTY_LICENSES.html`) по лицензиям и
уведомлениям сторонних крейтов.

```sh
cargo install --locked --features cli cargo-about
```

### [cargo-cyclonedx](https://github.com/cyclonedx/cyclonedx-rust-cargo)

Формирование SBOM-файлов `<bin>.cdx.json` в формате CycloneDX для сборок
проекта.

```sh
cargo install cargo-cyclonedx
```

### [cargo-deny](https://github.com/embarkstudios/cargo-deny)

Проверка графа зависимостей по `deny.toml` (политики лицензий, источники,
запреты и уязвимости).

```sh
cargo install --locked cargo-deny
```

### [cargo-auditable](https://github.com/rust-secure-code/cargo-auditable)

Встраивание сжатого перечня скомпилированных крейтов в метаданные исполняемых
файлов при сборке.

```sh
cargo install cargo-auditable
```

### [cargo-audit](https://github.com/rustsec/rustsec/tree/main/cargo-audit)

Проверка зависимостей и собранных бинарников (`cargo audit bin`) на известные
уязвимости из базы RustSec.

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

Статический анализатор Rust (`cargo clippy`) для контроля качества кода и
соблюдения ограничений проекта.

```sh
rustup component add clippy
```

### [taplo](https://github.com/tamasfe/taplo)

Форматирование и валидация TOML-файлов (`Cargo.toml`, конфигурации).

```sh
cargo install taplo-cli --locked
```

### [rumdl](https://github.com/rvben/rumdl)

Инструмент проверки и форматирования Markdown-документации.

```sh
cargo install rumdl
```

Расширение Visual Studio Code:
[rumdl - Markdown Linter](https://marketplace.visualstudio.com/items?itemName=rvben.rumdl)

### [prettier](https://prettier.io)

Форматирование веб-, разметочных и текстовых файлов. `.mise.toml` устанавливает
Prettier 3 как инструмент командной строки вместе с Node.js 26. Node.js и
Prettier используются только для форматирования разметки и не входят в runtime
приложения.

Для автономной глобальной установки CLI:

```sh
npm install --global prettier@3
```

Для установки в качестве зависимости проекта:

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

Расширение Visual Studio Code:
[Prettier - Code formatter](https://marketplace.visualstudio.com/items?itemName=esbenp.prettier-vscode)

### [typos](https://github.com/crate-ci/typos)

Поиск опечаток в исходном коде, комментариях и документации.

```sh
cargo install typos-cli --locked
```

Расширение Visual Studio Code:
[Typos spell checker](https://marketplace.visualstudio.com/items?itemName=tekumara.typos-vscode)

### [editorconfig](https://editorconfig.org)

Единые правила отступов, кодировок и окончаний строк через файл `.editorconfig`.

- Встроенная поддержка в редакторе/IDE либо плагин по спецификации EditorConfig.

Расширение Visual Studio Code:
[EditorConfig](https://marketplace.visualstudio.com/items?itemName=editorconfig.editorconfig)

---

## Сборка, кросс-компиляция, фаззинг и окружение

### [Zig](https://ziglang.org)

Компилятор и компоновщик, используемый `cargo-zigbuild` для кросс-компиляции.

Для автономной установки скачайте пакет для своей платформы со
[страницы загрузок Zig](https://ziglang.org/download/) и добавьте его каталог в
`PATH`.

### [cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild)

Кросс-компиляция Rust через Zig с поддержкой целевых версий glibc и ОС.

```sh
cargo install cargo-zigbuild
```

Необходим установленный [zig](https://ziglang.org).

### [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz)

Фаззинг-тестирование крейтов с использованием `libFuzzer` (обычно запускается на
`nightly`).

```sh
cargo install cargo-fuzz
```

### [cargo-dist](https://github.com/axodotdev/cargo-dist)

Сборка релизных пакетов и установщиков, генерация релизных манифестов и
CI-конфигураций.

```sh
cargo install cargo-dist --locked
```

### [docker](https://www.docker.com)

Изолированные среды сборки, тестирования и разработки (включая Dev Containers и
WSL2).

- Docker Desktop (Windows/macOS) или Docker Engine (Linux) из официальных
  источников Docker.

Расширение Visual Studio Code:
[Docker](https://marketplace.visualstudio.com/items?itemName=ms-azuretools.vscode-docker)

#### Контейнер разработки Linux

При установленном расширении VS Code **Dev Containers** выберите
**Reopen in Container**. Первая сборка может занять несколько минут.

Запуск через Compose:

```sh
docker compose -f docker/compose.yaml --profile dev build linux-dev
docker compose -f docker/compose.yaml --profile dev run --rm linux-dev
```

Изменения исходников сохраняются на хосте, кэши Cargo и mise — в именованных
томах. После изменения конфигурации или lock-файлов mise выполните
`mise install --locked` в контейнере либо пересоберите образ.

#### Образы сборки и запуска desktop-приложения Linux

Сборка desktop-исполняемых файлов в `dist/linux/bin/`:

```sh
docker compose -f docker/compose.yaml --profile build run --rm linux-build
```

Сборка runtime-образа:

```sh
docker compose -f docker/compose.yaml --profile runtime build linux-runtime
```

Доступ к GUI и глобальному вводу требует настройки под конкретный хост и по
умолчанию не включён.

---

## Обработка шрифтов

### [fonttools](https://github.com/fonttools/fonttools)

Python-библиотека и утилиты командной строки для просмотра, преобразования и
обработки файлов шрифтов.

```sh
pipx install fonttools
```

### [font-splitter](https://github.com/VdustR/font-splitter)

Разбиение шрифтов на подмножества для веб-раздачи. `.mise.toml` устанавливает
версию 0.2.2 непосредственно из Git-репозитория проекта.

```sh
pipx install "git+https://github.com/VdustR/font-splitter.git@v0.2.2"
```

---

## Командная строка и окружение

### [uv](https://github.com/astral-sh/uv)

Менеджер Python-пакетов и инструментов, используемый mise для установки
Python-утилит командной строки. Запись `python = "3.13"` в `.mise.toml`
предоставляет управляемый интерпретатор, необходимый для воспроизведения
зафиксированных графов зависимостей PyPI; одной системной установки Python для
`mise install --locked` недостаточно.

Для автономной установки в Windows:

```powershell
powershell -ExecutionPolicy ByPass -c "irm https://astral.sh/uv/install.ps1 | iex"
```

В Linux или macOS:

```sh
curl -LsSf https://astral.sh/uv/install.sh | sh
```

### [ripgrep](https://github.com/BurntSushi/ripgrep)

Быстрый рекурсивный поиск текста через команду `rg`.

```sh
cargo install --locked ripgrep
```

### [fd](https://github.com/sharkdp/fd)

Быстрый и удобный поиск файлов и каталогов. Пакет Cargo называется `fd-find`.

```sh
cargo install --locked fd-find
```

### [eza](https://github.com/eza-community/eza)

Вывод содержимого каталогов с метаданными файлов, Git-статусом и древовидным
представлением.

```sh
cargo install --locked eza
```

---

## Планируемые инструменты

### [Miri](https://github.com/rust-lang/miri)

Интерпретатор среднего представления Rust (MIR) для обнаружения неопределённого
поведения (UB), утечек памяти и нарушений модели заимствований в тестах. В
данный момент не используется в проекте из-за зависимости от `nightly`-тулчейна.

```sh
rustup +nightly component add miri
```
