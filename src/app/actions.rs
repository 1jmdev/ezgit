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

    pub fn stage_selected(&mut self) -> Result<()> {
        if let Some(file) = self.files.get(self.selected) {
            self.repo.stage(&file.path)?;
            self.refresh()?;
        }
        Ok(())
    }

    pub fn unstage_selected(&mut self) -> Result<()> {
        if let Some(file) = self.files.get(self.selected) {
            self.repo.unstage(&file.path)?;
            self.refresh()?;
        }
        Ok(())
    }

    pub fn discard_selected(&mut self) -> Result<()> {
        if let Some(file) = self.files.get(self.selected) {
            self.repo.discard(&file.path)?;
            self.refresh()?;
        }
        Ok(())
    }

    pub fn open_commit_input(&mut self) {
        self.mode = Mode::CommitInput;
        if self.commit_message.is_empty() {
            self.commit_message = "feat: ".to_string();
        }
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
