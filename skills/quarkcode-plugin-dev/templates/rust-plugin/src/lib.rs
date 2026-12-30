//! Минимальный шаблон Wasm Component Model плагина для QuarkCode.
//!
//! Для сборки компонента используйте `cargo component build --release`
//! (установив `cargo-component` и таргет `wasm32-wasip2`).

wit_bindgen::generate!({
    path = "../../../wit",
    world = "quark-plugin",
});

use exports::quarkcode::plugin::Guest;
use quarkcode::plugin::buffer_api::BufferHandle;
use quarkcode::plugin::host_types::{LspServerSpec, PaletteCommand, Severity, StatusBarItem, TextChange};
use quarkcode::plugin::host_ui;

struct HelloPlugin;

impl Guest for HelloPlugin {
    fn activate() -> Result<(), String> {
        host_ui::register_command(&PaletteCommand {
            id: "org.example.hello-quark.countLines".to_string(),
            title: "Подсчитать строки в активном файле".to_string(),
            category: Some("Hello Quark".to_string()),
        });
        host_ui::set_status_bar_item(&StatusBarItem {
            id: "org.example.hello-quark.status".to_string(),
            text: "Hello: OK".to_string(),
            tooltip: Some("Демо-плагин QuarkCode активен".to_string()),
            command_id: Some("org.example.hello-quark.countLines".to_string()),
            alignment_right: true,
        });
        Ok(())
    }

    fn deactivate() {
        host_ui::remove_status_bar_item("org.example.hello-quark.status");
    }

    fn provide_lsp_servers() -> Vec<LspServerSpec> {
        Vec::new()
    }

    fn on_document_open(buf: &BufferHandle) {
        let lines = buf.line_count();
        host_ui::set_status_bar_item(&StatusBarItem {
            id: "org.example.hello-quark.status".to_string(),
            text: format!("Lines: {lines}"),
            tooltip: Some(buf.uri()),
            command_id: Some("org.example.hello-quark.countLines".to_string()),
            alignment_right: true,
        });
    }

    fn on_document_change(buf: &BufferHandle, _changes: Vec<TextChange>) {
        // Не читаем весь буфер — берём только дешёвый счётчик строк.
        let lines = buf.line_count();
        host_ui::set_status_bar_item(&StatusBarItem {
            id: "org.example.hello-quark.status".to_string(),
            text: format!("Lines: {lines}"),
            tooltip: Some(buf.uri()),
            command_id: Some("org.example.hello-quark.countLines".to_string()),
            alignment_right: true,
        });
    }

    fn on_command(command_id: String, active_buf: Option<&BufferHandle>) -> Result<(), String> {
        match command_id.as_str() {
            "org.example.hello-quark.countLines" => {
                if let Some(buf) = active_buf {
                    host_ui::notify(
                        Severity::Info,
                        &format!("{} — {} строк", buf.uri(), buf.line_count()),
                    );
                } else {
                    host_ui::notify(Severity::Warning, "Нет активного файла");
                }
                Ok(())
            }
            other => Err(format!("Unknown command: {other}")),
        }
    }
}

export!(HelloPlugin);
