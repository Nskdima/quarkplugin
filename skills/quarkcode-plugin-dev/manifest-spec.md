# Спецификация `manifest.toml`

Файл `manifest.toml` обязательно располагается в **корне** `.qkcode` архива (рядом с `plugin.wasm`).

## Поля верхнего уровня

| Поле | Тип | Обязательно | Описание |
| :--- | :--- | :--- | :--- |
| `id` | `string` | Да | Уникальный идентификатор в стиле reverse-DNS (например, `org.quarkcode.rust-lsp`). Разрешены только ASCII буквы/цифры, `.`, `-`, `_`. |
| `name` | `string` | Да | Человекочитаемое имя плагина. |
| `version` | `string` | Да | Семантическая версия (`0.1.0`). |
| `author` | `string` | Нет | Автор или команда. |
| `description` | `string` | Нет | Краткое описание. |
| `entry` | `string` | Нет | Относительный путь к Wasm-модулю (по умолчанию `"plugin.wasm"`). |
| `icon` | `string` | Нет | Относительный путь к иконке (`"icon.svg"`). |

> **Безопасность путей:** `entry`, `icon` и любые пути внутри `.qkcode` архива не могут содержать `..`, ведущий `/` или префиксы дисков (`C:`). Загрузчик QuarkCode отклонит архив с ошибкой `UnsafePath`.

## Секция `[languages.<language_id>]`

Описывает сопоставление расширений файлов с языком:

```toml
[languages.rust]
extensions = ["rs"]
comment_line = "//"
```

## Секция `[permissions]`

Все разрешения по умолчанию равны **`false`** (принцип минимальных привилегий).

| Флаг | По умолчанию | Что разрешает |
| :--- | :--- | :--- |
| `buffer_read` | `false` | Чтение срезов открытых буферов через `buffer-handle`. |
| `buffer_write` | `false` | Зарезервировано для будущих декларативных текстовых правок (`WorkspaceEdit`). |
| `register_commands` | `false` | Вызов `host-ui.register-command`. |
| `ui_status_bar` | `false` | Вызовы `host-ui.set-status-bar-item` и `remove-status-bar-item`. |
| `ui_tree_view` | `false` | Вызов `host-ui.set-tree-items`. |
| `provide_lsp` | `false` | Возврат `lsp-server-spec` из `provide-lsp-servers`. |

## Полный пример

```toml
id = "org.quarkcode.rust-lsp"
name = "Rust Language Support"
version = "0.1.0"
author = "QuarkCode Team"
description = "Подключает rust-analyzer и полезные команды для Rust"
entry = "plugin.wasm"
icon = "icon.svg"

[languages.rust]
extensions = ["rs"]
comment_line = "//"

[permissions]
buffer_read = true
buffer_write = false
register_commands = true
ui_status_bar = true
ui_tree_view = false
provide_lsp = true
```
