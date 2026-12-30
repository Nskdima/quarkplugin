wit_bindgen::generate!({
    path: "../../wit",
    world: "quark-plugin",
});

struct RustLspPlugin;

impl Guest for RustLspPlugin {
    fn activate() -> Result<(), String> {
        Ok(())
    }

    fn deactivate() {}

    fn provide_lsp_servers() -> Vec<LspServerSpec> {
        vec![LspServerSpec {
            id: "rust-analyzer".to_string(),
            language_ids: vec!["rust".to_string()],
            command: "rust-analyzer".to_string(),
            args: Vec::new(),
            env: Vec::new(),
            download_url: Some("https://github.com/rust-lang/rust-analyzer/releases".to_string()),
        }]
    }

    fn on_document_open(_buf: &BufferHandle) {}

    fn on_document_change(_buf: &BufferHandle, _changes: Vec<TextChange>) {}

    fn on_command(command_id: String, _active_buf: Option<&BufferHandle>) -> Result<(), String> {
        Err(format!("Unknown command: {command_id}"))
    }
}

export!(RustLspPlugin);
