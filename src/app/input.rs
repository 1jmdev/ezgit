use anyhow::Result;
use crossterm::event::{Event, KeyCode, MouseEventKind};

use super::{App, Mode};

impl App {
    pub(super) fn handle_event(&mut self, ev: Event) -> Result<bool> {
        if self.mode == Mode::CommitInput {
            return self.handle_commit_input(ev);
        }

        match ev {
            Event::Key(k) if matches!(k.code, KeyCode::Char('q')) => Ok(true),
            Event::Key(k) if matches!(k.code, KeyCode::Char('r')) => self.refresh().map(|_| false),
            Event::Key(k) if matches!(k.code, KeyCode::Char('s')) => {
                self.stage_selected().map(|_| false)
            }
            Event::Key(k) if matches!(k.code, KeyCode::Char('u')) => {
                self.unstage_selected().map(|_| false)
            }
            Event::Key(k) if matches!(k.code, KeyCode::Char('d')) => {
                self.discard_selected().map(|_| false)
            }
            Event::Key(k) if matches!(k.code, KeyCode::Char('c')) => {
                self.open_commit_input();
                Ok(false)
            }
            Event::Key(k) if matches!(k.code, KeyCode::Down) => self.select_next(),
            Event::Key(k) if matches!(k.code, KeyCode::Up) => self.select_prev(),
            Event::Mouse(m) => self.handle_mouse(m.kind, m.column, m.row),
            _ => Ok(false),
        }
    }

    fn handle_mouse(&mut self, kind: MouseEventKind, x: u16, y: u16) -> Result<bool> {
        if matches!(kind, MouseEventKind::Down(_)) {
            if x > self.files_rect.x && x < self.files_rect.x + self.files_rect.width {
                if y > self.files_rect.y && y < self.files_rect.y + self.files_rect.height {
                    let idx = y.saturating_sub(self.files_rect.y + 1) as usize;
                    if idx < self.files.len() {
                        self.selected = idx;
                        self.jump_to_first_change = true;
                        self.load_diff()?;
                    }
                }
            }
        }

        if matches!(kind, MouseEventKind::ScrollDown) && self.in_diff_rect(x, y) {
            self.diff_scroll = (self.diff_scroll.saturating_add(2)).min(self.max_diff_scroll());
        }
        if matches!(kind, MouseEventKind::ScrollUp) && self.in_diff_rect(x, y) {
            self.diff_scroll = self.diff_scroll.saturating_sub(2);
        }
        Ok(false)
    }

    fn select_next(&mut self) -> Result<bool> {
        if self.selected + 1 < self.files.len() {
            self.selected += 1;
            self.jump_to_first_change = true;
            self.load_diff()?;
        }
        Ok(false)
    }

    fn select_prev(&mut self) -> Result<bool> {
        if self.selected > 0 {
            self.selected -= 1;
            self.jump_to_first_change = true;
            self.load_diff()?;
        }
        Ok(false)
    }

    fn in_diff_rect(&self, x: u16, y: u16) -> bool {
        x > self.diff_rect.x
            && x < self.diff_rect.x + self.diff_rect.width
            && y > self.diff_rect.y
            && y < self.diff_rect.y + self.diff_rect.height
    }

    fn max_diff_scroll(&self) -> usize {
        let visible = self.diff_rect.height.saturating_sub(2) as usize;
        self.diff_lines.len().saturating_sub(visible)
    }

    fn handle_commit_input(&mut self, ev: Event) -> Result<bool> {
        match ev {
            Event::Key(k) if matches!(k.code, KeyCode::Esc) => {
                self.mode = Mode::Normal;
                Ok(false)
            }
            Event::Key(k) if matches!(k.code, KeyCode::Enter) => {
                self.commit_staged().map(|_| false)
            }
            Event::Key(k) if matches!(k.code, KeyCode::Backspace) => {
                self.commit_message.pop();
                Ok(false)
            }
            Event::Key(k) => {
                if let KeyCode::Char(ch) = k.code {
                    self.commit_message.push(ch);
                }
                Ok(false)
            }
            _ => Ok(false),
        }
    }
}
