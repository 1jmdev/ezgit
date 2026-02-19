use anyhow::Result;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};

use crate::git::DiffKind;

use super::App;

impl App {
    pub(super) fn load_diff(&mut self) -> Result<()> {
        self.diff_lines.clear();
        let mut first_change = None;

        let Some(file) = self.files.get(self.selected) else {
            return Ok(());
        };

        for line in self.repo.file_diff(&file.path)? {
            // Skip all header lines (diff --git, index, ---, +++, @@)
            if matches!(line.kind, DiffKind::Header) {
                continue;
            }

            if first_change.is_none() && matches!(line.kind, DiffKind::Add | DiffKind::Remove) {
                first_change = Some(self.diff_lines.len());
            }

            self.diff_lines.push(self.render_diff_line(
                &file.path,
                line.kind,
                &line.text,
                line.old_lineno,
                line.new_lineno,
            ));
        }

        let visible = self.diff_rect.height.saturating_sub(2) as usize;
        let max_scroll = self.diff_lines.len().saturating_sub(visible);
        if self.jump_to_first_change {
            self.diff_scroll = first_change.unwrap_or(0).saturating_sub(2).min(max_scroll);
            self.jump_to_first_change = false;
        } else {
            self.diff_scroll = self.diff_scroll.min(max_scroll);
        }

        Ok(())
    }

    fn render_diff_line(
        &self,
        path: &str,
        kind: DiffKind,
        text: &str,
        old_lineno: Option<u32>,
        new_lineno: Option<u32>,
    ) -> Line<'static> {
        let (line_no, marker) = match kind {
            DiffKind::Add => (new_lineno, '+'),
            DiffKind::Remove => (old_lineno, '-'),
            DiffKind::Context => (new_lineno.or(old_lineno), ' '),
            DiffKind::Header => (None, ' '),
        };

        let mut rendered = match kind {
            DiffKind::Add => {
                let bg = Color::Rgb(35, 92, 45);
                self.highlighter.line_for_bg(path, text, bg)
            }
            DiffKind::Remove => {
                let bg = Color::Rgb(100, 48, 48);
                self.highlighter.line_for_bg(path, text, bg)
            }
            DiffKind::Header => Line::default(),
            DiffKind::Context => self.highlighter.line_for(path, text),
        };

        let prefix = match line_no {
            Some(n) => format!("{:>6} {} ", n, marker),
            None => "       ".to_string(),
        };
        rendered.spans.insert(
            0,
            Span::styled(prefix, Style::default().fg(Color::DarkGray)),
        );
        rendered
    }
}
