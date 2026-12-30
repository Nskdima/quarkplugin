wit_bindgen::generate!({
    path: "../../wit",
    world: "quark-plugin",
});

use quarkcode::plugin::host_types::{PaletteCommand, Severity, StatusBarItem};
use quarkcode::plugin::host_ui;

const ITEM_ID: &str = "org.quarkcode.line-stats.status";
const CMD_SHOW: &str = "org.quarkcode.line-stats.show";

struct LineStatsPlugin;

fn count_lines_and_words(buf: &BufferHandle) -> (u32, usize) {
    let lines = buf.line_count();
    let sample_limit = lines.min(2000);
    let mut words = 0usize;
    for i in 0..sample_limit {
        if let Some(line) = buf.get_line(i) {
            words += line.split_whitespace().count();
        }
    }
    (lines, words)
}

fn update_status(buf: &BufferHandle) {
    let (lines, words) = count_lines_and_words(buf);
    host_ui::set_status_bar_item(&StatusBarItem {
        id: ITEM_ID.to_string(),
        text: format!("Ln: {lines} | W: {words}"),
        tooltip: Some(buf.uri()),
        command_id: Some(CMD_SHOW.to_string()),
        alignment_right: true,
    });
}

impl Guest for LineStatsPlugin {
    fn activate() -> Result<(), String> {
        host_ui::register_command(&PaletteCommand {
            id: CMD_SHOW.to_string(),
            title: "Show Line & Word Count".to_string(),
            category: Some("Stats".to_string()),
        });
        host_ui::set_status_bar_item(&StatusBarItem {
            id: ITEM_ID.to_string(),
            text: "Stats: ready".to_string(),
            tooltip: Some("QuarkCode Line & Word Stats".to_string()),
            command_id: Some(CMD_SHOW.to_string()),
            alignment_right: true,
        });
        Ok(())
    }

    fn deactivate() {
        host_ui::remove_status_bar_item(ITEM_ID);
    }

    fn provide_lsp_servers() -> Vec<LspServerSpec> {
        Vec::new()
    }

    fn on_document_open(buf: &BufferHandle) {
        update_status(buf);
    }

    fn on_document_change(buf: &BufferHandle, _changes: Vec<TextChange>) {
        update_status(buf);
    }

    fn on_command(command_id: String, active_buf: Option<&BufferHandle>) -> Result<(), String> {
        if command_id == CMD_SHOW {
            if let Some(buf) = active_buf {
                let (lines, words) = count_lines_and_words(buf);
                host_ui::notify(
                    Severity::Info,
                    &format!("{} — {} lines, {} words", buf.uri(), lines, words),
                );
            } else {
                host_ui::notify(Severity::Warning, "No active buffer");
            }
            return Ok(());
        }
        Err(format!("Unknown command: {command_id}"))
    }
}

export!(LineStatsPlugin);
