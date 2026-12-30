# Маппинг VS Code API → QuarkCode WIT API

Используйте эту таблицу при портировании расширений VS Code в `.qkcode`.

| VS Code API / `package.json` | QuarkCode (`wit/quarkcode.wit` / `manifest.toml`) | Примечания |
| :--- | :--- | :--- |
| `package.json`: `name`, `publisher`, `version` | `manifest.toml`: `id`, `name`, `version`, `author` | `id` в формате `publisher.name` (только `a-zA-Z0-9._-`). |
| `contributes.languages` | `[languages.<id>]` в `manifest.toml` | Расширения без точки (`["rs"]`). |
| `contributes.commands` + `commands.registerCommand` | `host-ui.register-command` в `activate()` + обработка в `on-command` | Требуется `register_commands = true`. |
| `window.createStatusBarItem` | `host-ui.set-status-bar-item` / `remove-status-bar-item` | Требуется `ui_status_bar = true`. |
| `window.createTreeView` / `TreeDataProvider` | `host-ui.set-tree-items(view-id, parent-id, items)` | Требуется `ui_tree_view = true`. |
| `languages.createDiagnosticCollection` | `host-ui.set-diagnostics(uri, items)` | Координаты `point { line, column }` — с 0. |
| `window.showInformationMessage` / `Warning` / `Error` | `host-ui.notify(severity, message)` | `severity`: `info`, `warning`, `error`. |
| `workspace.onDidOpenTextDocument` | `export on-document-open(buf: borrow<buffer-handle>)` | Буфер не копируется — передаётся дескриптор. |
| `workspace.onDidChangeTextDocument` | `export on-document-change(buf: borrow<buffer-handle>, changes: list<text-change>)` | Получайте только затронутые строки через `get-line` / `get-range`. |
| `document.getText()` | `buffer-handle.get-byte-slice(start, end)` / `get-line(n)` | Старайтесь читать только нужный срез, не весь файл. |
| `document.lineAt(n).text` | `buffer-handle.get-line(n)` | Индексация строк с 0. |
| `document.uri.toString()` | `buffer-handle.uri()` | `file:///...` или `untitled:<id>`. |
| `document.languageId` | `buffer-handle.language-id()` | Например, `"rust"`, `"python"`. |
| `vscode-languageclient` (`LanguageClient`) | `export provide-lsp-servers() -> list<lsp-server-spec>` | Плагин возвращает команду/args/env/`download-url`, процесс запускает **хост**. |
| `WebviewPanel` (HTML/JS/CSS) | Нет прямого аналога | Перепроектировать в `set-tree-items`, `set-diagnostics`, команды или `status-bar-item`. |
| `child_process.spawn` / `fs` / `http` | Запрещено в песочнице Wasm | Для LSP возвращайте `lsp-server-spec`; файловый доступ идёт через `buffer-handle`. |
