## Добавление / обновление плагина в каталоге QuarkCode

### JSON-запись для `index.json`

Вставьте итоговую запись, которая добавляется/обновляется в `index.json`:

```json
{
  "id": "org.author.my-plugin",
  "name": "My Plugin",
  "version": "0.1.0",
  "author": "Your Name",
  "description": "Краткое описание плагина",
  "repository": "https://github.com/автор/репозиторий",
  "download_url": "https://github.com/автор/репозиторий/releases/latest/download/my-plugin-0.1.0.qkcode",
  "sha256": "<64-символьный hex SHA-256 в нижнем регистре>",
  "min_editor_version": "0.1.0",
  "languages": [],
  "permissions": {
    "buffer_read": false,
    "buffer_write": false,
    "register_commands": false,
    "ui_status_bar": false,
    "ui_tree_view": false,
    "provide_lsp": false
  }
}
```

### Чеклист проверки

- [ ] `download_url` ведёт на GitHub Releases в формате `https://github.com/автор/репозиторий/releases/latest/download/<файл>.qkcode` (или на `https://github.com/автор/репозиторий/releases/latest/`).
- [ ] `sha256` совпадает с реальным хешем опубликованного `.qkcode` архива (`Get-FileHash <файл>.qkcode -Algorithm SHA256`).
- [ ] В корне `.qkcode` лежат `manifest.toml` и `plugin.wasm` (без вложенной папки и путей с `..`).
- [ ] `id` содержит только ASCII буквы, цифры, `.`, `-`, `_` и совпадает с `manifest.toml`.
- [ ] В `permissions` включены только реально необходимые права.
- [ ] Плагин не запускает процессы напрямую (для LSP используется `provide-lsp-servers`).
- [ ] Запись в `index.json` валидна (корректный JSON).
