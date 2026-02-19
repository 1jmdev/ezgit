use anyhow::Result;
use ratatui::style::{Color, Style};
use ratatui::text::Line;

use crate::git::DiffKind;

use super::App;

impl App {
    pub(super) fn load_diff(&mut self) -> Result<()> {
        self.diff_lines.clear();
        self.hunks.clear();
        self.diff_scroll = 0;

        let Some(file) = self.files.get(self.selected) else {
            return Ok(());
        };

        for line in self.repo.file_diff(&file.path)? {
            if matches!(line.kind, DiffKind::Header) && line.text.starts_with("@@") {
                self.hunks.push(line.text.clone());
            }
            self.diff_lines
                .push(self.render_diff_line(&file.path, line.kind, &line.text));
        }

        Ok(())
    }

    fn render_diff_line(&self, path: &str, kind: DiffKind, text: &str) -> Line<'static> {
        match kind {
            DiffKind::Add => Line::styled(text.to_string(), Style::default().fg(Color::Green)),
            DiffKind::Remove => Line::styled(text.to_string(), Style::default().fg(Color::Red)),
            DiffKind::Header => Line::styled(text.to_string(), Style::default().fg(Color::Cyan)),
            DiffKind::Context => self.highlighter.line_for(path, text),
        }
    }
}
