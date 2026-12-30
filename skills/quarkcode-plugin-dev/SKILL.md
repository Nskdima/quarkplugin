---
name: quarkcode-plugin-dev
description: Создание новых плагинов QuarkCode (.qkcode) и портирование open-source расширений VS Code на WebAssembly Component Model (WIT). Используй этот скилл всегда, когда нужно написать, собрать, проверить или портировать плагин под QuarkCode.
---

# Разработка и портирование плагинов QuarkCode (`.qkcode`)

Этот скилл описывает, как писать изолированные Wasm-плагины для **QuarkCode** и портировать в них существующие open-source расширения от VS Code.

## Архитектура плагина

- Плагин компилируется в изолированный **WebAssembly Component Model** модуль (`plugin.wasm`).
- Пакет распространения — обычный ZIP-архив с расширением **`.qkcode`**:
  ```text
  my-plugin-0.1.0.qkcode
  ├── manifest.toml    # Обязательный манифест (см. manifest-spec.md)
  ├── plugin.wasm      # Скомпилированный Wasm Component
  ├── icon.svg         # Опционально
  └── assets/          # Опционально (темы, *.scm queries)
  ```
- **Zero-copy работа с текстом:** хост **не** копирует весь буфер через границу Wasm на каждое нажатие клавиши. Плагин получает заимствованный дескриптор `borrow<buffer-handle>` и компактный список `text-change`, а текст читает срезами (`get-line`, `get-range`, `get-byte-slice`).
- **Декларативный UI:** плагин не имеет доступа к виджетам `iced`. Все обновления интерфейса идут через `host-ui` (команды палитры, статус-бар, диагностика, деревья элементов, уведомления).
- **LSP как «клей»:** плагин **не** запускает дочерние процессы и не ходит в сеть сам. Он возвращает `lsp-server-spec` через `provide-lsp-servers`, а хост запускает нативный бинарник (`rust-analyzer`, `pyright`, `clangd` и т.д.) по stdio/JSON-RPC.

## Сопутствующие файлы скилла

- [manifest-spec.md](manifest-spec.md) — полная спецификация `manifest.toml` и разрешений.
- [vscode-mapping.md](vscode-mapping.md) — таблица маппинга популярных вызовов VS Code API → QuarkCode WIT API.
- [templates/rust-plugin/](templates/rust-plugin/) — стартовый шаблон плагина на Rust.
- Канонический контракт WIT в основном репозитории: `wit/quarkcode.wit`.

## Пошаговый алгоритм создания плагина с нуля

1. **Определи минимальные права** в `manifest.toml` (`[permissions]`):
   - включай только то, что реально нужно (`buffer_read`, `register_commands`, `ui_status_bar`, `ui_tree_view`, `provide_lsp`).
2. **Опиши языки** (если плагин языковой) в секции `[languages.<id>]`.
3. **Реализуй экспорты world `quark-plugin`** из `wit/quarkcode.wit`:
   - `activate() -> result<_, string>` — зарегистрируй команды (`register-command`) и стартовые элементы статус-бара.
   - `deactivate()` — освободи локальное состояние.
   - `provide-lsp-servers() -> list<lsp-server-spec>` — верни описание внешнего LSP (или пустой список).
   - `on-document-open(buf: borrow<buffer-handle>)` — обработай открытие документа, читая только нужные строки/срезы.
   - `on-document-change(buf: borrow<buffer-handle>, changes: list<text-change>)` — реагируй на диффы без полного чтения файла.
   - `on-command(command-id: string, active-buf: option<borrow<buffer-handle>>) -> result<_, string>` — обработай вызов из палитры команд.
4. **Собери компонент `.wasm`** (для Rust: `cargo component build --release` или `rustc`/`cargo` с target `wasm32-wasip2`).
5. **Упакуй в `.qkcode`** (обычный ZIP, `manifest.toml` и `plugin.wasm` лежат **в корне архива**, без лишней вложенной папки!):
   ```powershell
   Compress-Archive -Path manifest.toml, plugin.wasm -DestinationPath my-plugin-0.1.0.zip -Force
   Move-Item my-plugin-0.1.0.zip my-plugin-0.1.0.qkcode -Force
   ```
   *(Убедись, что в архиве нет путей с `..`, абсолютных путей или обратных слэшей за пределами корня — загрузчик отклонит их защитой от zip-slip.)*
6. **Посчитай SHA-256** (для публикации в будущем каталоге `index.json` на GitHub Pages):
   ```powershell
   Get-FileHash my-plugin-0.1.0.qkcode -Algorithm SHA256
   ```

## Алгоритм портирования расширения VS Code → `.qkcode`

1. Прочитай `package.json` исходного расширения:
   - `name`, `publisher`, `version`, `description` → `manifest.toml`.
   - `contributes.languages` → `[languages.<id>]`.
   - `contributes.commands` → вызовы `host-ui.register-command` в `activate()`.
   - Запуск LSP (например, `vscode-languageclient`) → удали весь код клиента и верни `lsp-server-spec` из `provide-lsp-servers()`.
2. Найди все вызовы `vscode.*` API и замени их по таблице из [vscode-mapping.md](vscode-mapping.md).
3. Убери зависимости от Node.js (`fs`, `child_process`, `http`, `path`) и DOM/WebView. Если плагин требовал WebView-панель, перепроектируй её в декларативное дерево (`set-tree-items`), диагностику (`set-diagnostics`) или элементы статус-бара (`set-status-bar-item`).
4. Проверь, что плагин не читает весь буфер целиком на каждое `on-document-change`, если достаточно затронутых строк.

## Чеклист перед сдачей плагина

- [ ] `manifest.toml` валиден, `id` содержит только `a-zA-Z0-9._-`.
- [ ] `entry` (по умолчанию `plugin.wasm`) лежит в корне `.qkcode` архива.
- [ ] В `[permissions]` нет лишних прав.
- [ ] Нет попыток запускать процессы или обращаться к UI-виджетам напрямую.
- [ ] Работа с текстом идёт через `buffer-handle` (`get-line` / `get-range` / `get-byte-slice`).
- [ ] Подсчитан SHA-256 итогового `.qkcode` файла.
