use anyhow::Result;

use super::{App, Mode};

impl App {
    pub fn refresh(&mut self) -> Result<()> {
        self.files = self.repo.changed_files()?;
        self.branch = self.repo.branch_name();
        if self.selected >= self.files.len() {
            self.selected = self.files.len().saturating_sub(1);
        }
        self.load_diff()
    }

    pub fn commit_staged(&mut self) -> Result<()> {
        let msg = self.commit_message.trim();
        if msg.is_empty() {
            return Ok(());
        }
        self.repo.commit_all_staged(msg)?;
        self.mode = Mode::Normal;
        self.commit_message.clear();
        self.refresh()
    }
}
