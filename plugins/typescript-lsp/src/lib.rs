wit_bindgen::generate!({
    path: "../../wit",
    world: "quark-plugin",
});

struct TypeScriptLspPlugin;

impl Guest for TypeScriptLspPlugin {
    fn activate() -> Result<(), String> {
        Ok(())
    }

    fn deactivate() {}

    fn provide_lsp_servers() -> Vec<LspServerSpec> {
        vec![LspServerSpec {
            id: "typescript-language-server".to_string(),
            language_ids: vec![
                "typescript".to_string(),
                "typescriptreact".to_string(),
                "javascript".to_string(),
                "javascriptreact".to_string(),
            ],
            command: "typescript-language-server".to_string(),
            args: vec!["--stdio".to_string()],
            env: Vec::new(),
            download_url: Some(
                "https://github.com/typescript-language-server/typescript-language-server/releases"
                    .to_string(),
            ),
        }]
    }

    fn on_document_open(_buf: &BufferHandle) {}

    fn on_document_change(_buf: &BufferHandle, _changes: Vec<TextChange>) {}

    fn on_command(command_id: String, _active_buf: Option<&BufferHandle>) -> Result<(), String> {
        Err(format!("Unknown command: {command_id}"))
    }
}

export!(TypeScriptLspPlugin);
