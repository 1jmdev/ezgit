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
            if x > self.sidebar_rect.x && x < self.sidebar_rect.x + self.sidebar_rect.width {
                if y > self.sidebar_rect.y && y < self.sidebar_rect.y + self.sidebar_rect.height {
                    let idx = y.saturating_sub(self.sidebar_rect.y + 2) as usize;
                    if idx < self.files.len() {
                        self.selected = idx;
                        self.load_diff()?;
                    }
                }
            }
        }

        if matches!(kind, MouseEventKind::ScrollDown) {
            self.diff_scroll = self.diff_scroll.saturating_add(2);
        }
        if matches!(kind, MouseEventKind::ScrollUp) {
            self.diff_scroll = self.diff_scroll.saturating_sub(2);
        }
        Ok(false)
    }

    fn select_next(&mut self) -> Result<bool> {
        if self.selected + 1 < self.files.len() {
            self.selected += 1;
            self.load_diff()?;
        }
        Ok(false)
    }

    fn select_prev(&mut self) -> Result<bool> {
        if self.selected > 0 {
            self.selected -= 1;
            self.load_diff()?;
        }
        Ok(false)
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
