wit_bindgen::generate!({
    path: "../../wit",
    world: "quark-plugin",
});

struct ClangdLspPlugin;

impl Guest for ClangdLspPlugin {
    fn activate() -> Result<(), String> {
        Ok(())
    }

    fn deactivate() {}

    fn provide_lsp_servers() -> Vec<LspServerSpec> {
        vec![LspServerSpec {
            id: "clangd".to_string(),
            language_ids: vec!["c".to_string(), "cpp".to_string()],
            command: "clangd".to_string(),
            args: Vec::new(),
            env: Vec::new(),
            download_url: Some("https://github.com/clangd/clangd/releases".to_string()),
        }]
    }

    fn on_document_open(_buf: &BufferHandle) {}

    fn on_document_change(_buf: &BufferHandle, _changes: Vec<TextChange>) {}

    fn on_command(command_id: String, _active_buf: Option<&BufferHandle>) -> Result<(), String> {
        Err(format!("Unknown command: {command_id}"))
    }
}

export!(ClangdLspPlugin);
