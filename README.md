# QuarkPlugin — Каталог и экосистема плагинов QuarkCode

Официальный каталог `.qkcode` плагинов ([nskdima.github.io/quarkplugin](https://nskdima.github.io/quarkplugin/)), agent-first скилл для ИИ-агентов и стартовые расширения для редактора **[QuarkCode](https://github.com/Nskdima/quarkcode)**.

## Что внутри

- **`index.json`** — машиночитаемый индекс каталога плагинов (подтягивается сайтом и встроенным каталогом в окне «Плагины» редактора QuarkCode с проверкой SHA-256).
- **`index.html` / `style.css` / `app.js`** — лёгкий статический сайт каталога для GitHub Pages (без сборщиков и фреймворков).
- **`wit/quarkcode.wit`** — копия канонического контракта WIT Component Model из `Nskdima/quarkcode`.
- **`skills/quarkcode-plugin-dev/`** — скилл (`SKILL.md`), спецификация `manifest.toml`, маппинг VS Code API → QuarkCode WIT API и шаблон плагина на Rust.
- **`plugins/`** — 6 официальных `.qkcode` плагинов (`wasm32-wasip2`):
  - `line-stats` — подсчёт строк и слов через `buffer-handle` (zero-copy) + статус-бар + команда палитры.
  - `rust-lsp` — клей для `rust-analyzer`.
  - `python-lsp` — клей для `pyright-langserver --stdio`.
  - `clangd-lsp` — клей для `clangd` (C / C++).
  - `go-lsp` — клей для `gopls` (Go).
  - `typescript-lsp` — клей для `typescript-language-server --stdio` (TypeScript / JavaScript).

## Как добавить свой плагин (PR)

1. Соберите `.qkcode` (ZIP-архив с `manifest.toml` и `plugin.wasm` в корне).
   Удобнее всего скормить ИИ-агенту файл [`skills/quarkcode-plugin-dev/SKILL.md`](skills/quarkcode-plugin-dev/SKILL.md).
2. Опубликуйте `.qkcode` в **GitHub Releases** вашего репозитория.
3. Посчитайте SHA-256 архива:
   ```powershell
   Get-FileHash my-plugin-0.1.0.qkcode -Algorithm SHA256
   ```
4. Откройте PR, добавив запись в `index.json` и заполнив [шаблон PR](.github/pull_request_template.md).

Формат ссылки на релиз:
```text
https://github.com/<автор>/<репозиторий>/releases/latest/download/<имя-файла>.qkcode
```

## Лицензия

[MPL-2.0](./LICENSE)
