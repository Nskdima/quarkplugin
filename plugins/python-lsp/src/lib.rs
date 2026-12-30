wit_bindgen::generate!({
    path: "../../wit",
    world: "quark-plugin",
});

struct PythonLspPlugin;

impl Guest for PythonLspPlugin {
    fn activate() -> Result<(), String> {
        Ok(())
    }

    fn deactivate() {}

    fn provide_lsp_servers() -> Vec<LspServerSpec> {
        vec![LspServerSpec {
            id: "pyright".to_string(),
            language_ids: vec!["python".to_string()],
            command: "pyright-langserver".to_string(),
            args: vec!["--stdio".to_string()],
            env: Vec::new(),
            download_url: Some("https://github.com/microsoft/pyright/releases".to_string()),
        }]
    }

    fn on_document_open(_buf: &BufferHandle) {}

    fn on_document_change(_buf: &BufferHandle, _changes: Vec<TextChange>) {}

    fn on_command(command_id: String, _active_buf: Option<&BufferHandle>) -> Result<(), String> {
        Err(format!("Unknown command: {command_id}"))
    }
}

export!(PythonLspPlugin);
