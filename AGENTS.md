# AGENTS.md — Инструкции для ИИ-агентов (QuarkPlugin)

Этот репозиторий содержит каталог плагинов **QuarkCode** (GitHub Pages), скилл для ИИ-агентов (`skills/quarkcode-plugin-dev/`), шаблоны и первые реальные `.qkcode` плагины.

## Основные правила

1. **Единый контракт WIT:** `wit/quarkcode.wit` должен соответствовать `wit/quarkcode.wit` из основного репозитория `Nskdima/quarkcode`.
2. **Формат каталога `index.json`:**
   - Каждая запись содержит `id`, `name`, `version`, `author`, `description`, `download_url` (формат `https://github.com/<author>/<repo>/releases/latest/download/<file>.qkcode`), `sha256` (64 hex-символа в нижнем регистре), `languages`, `permissions`, `min_editor_version`.
   - Никогда не добавляйте в `index.json` плагины без проверенного SHA-256 и рабочей ссылки на GitHub Releases.
3. **Безопасность `.qkcode`:**
   - Плагины компилируются в Wasm Component Model (`wasm32-wasip2`).
   - В `manifest.toml` и ZIP-архиве запрещены небезопасные пути (`..`, абсолютные пути, префиксы дисков).
   - Права в `[permissions]` минимально необходимые.
4. **Не коммитьте артефакты сборки** (`**/target/`, `.stage/`).
5. **Документация:** перед каждым коммитом обязательно обновляйте `README.md` (список плагинов и описание), чтобы документация всегда соответствовала `index.json`.
6. **Коммиты:** при создании коммитов по команде пользователя добавляйте трейлер (через пустую строку):
   ```text
   Co-authored-by: gemini-code-assist[bot] <176961590+gemini-code-assist[bot]@users.noreply.github.com>
   ```
