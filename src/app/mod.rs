mod input;

use std::path::PathBuf;
use std::time::Duration;

use anyhow::Result;
use crossterm::event;
use crossterm::event::{DisableMouseCapture, EnableMouseCapture};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::layout::Rect;
use ratatui::text::Line;

use crate::git::{DiffKind, GitRepo};
use crate::highlight::Highlighter;

#[derive(Clone, Copy)]
pub enum Action {
    Refresh,
    Stage,
    Unstage,
    Quit,
}

pub struct App {
    pub files: Vec<crate::git::ChangedFile>,
    pub selected: usize,
    pub branch: String,
    pub left_diff: Vec<Line<'static>>,
    pub right_diff: Vec<Line<'static>>,
    pub diff_scroll: usize,
    pub status_rect: Rect,
    pub toolbar_hits: Vec<(Action, Rect)>,
    repo: GitRepo,
    highlighter: Highlighter,
}

impl App {
    pub fn new(path: PathBuf) -> Result<Self> {
        let repo = GitRepo::open(path)?;
        let mut app = Self {
            files: Vec::new(),
            selected: 0,
            branch: repo.branch_name(),
            left_diff: Vec::new(),
            right_diff: Vec::new(),
            diff_scroll: 0,
            status_rect: Rect::default(),
            toolbar_hits: Vec::new(),
            repo,
            highlighter: Highlighter::new(),
        };
        app.refresh()?;
        Ok(app)
    }

    pub fn run(&mut self) -> Result<()> {
        enable_raw_mode()?;
        crossterm::execute!(std::io::stdout(), EnterAlternateScreen, EnableMouseCapture)?;
        let mut terminal = ratatui::init();

        let mut should_exit = false;
        while !should_exit {
            terminal.draw(|f| crate::ui::draw(f, self))?;
            if event::poll(Duration::from_millis(100))? {
                should_exit = self.handle_event(event::read()?)?;
            }
        }

        ratatui::restore();
        crossterm::execute!(std::io::stdout(), LeaveAlternateScreen, DisableMouseCapture)?;
        disable_raw_mode()?;
        Ok(())
    }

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

    fn load_diff(&mut self) -> Result<()> {
        self.left_diff.clear();
        self.right_diff.clear();
        self.diff_scroll = 0;

        let Some(file) = self.files.get(self.selected) else {
            return Ok(());
        };

        for line in self.repo.file_diff(&file.path)? {
            match line.kind {
                DiffKind::Remove => {
                    self.left_diff
                        .push(self.highlighter.line_for(&file.path, &line.text));
                    self.right_diff.push(Line::raw(String::new()));
                }
                DiffKind::Add => {
                    self.left_diff.push(Line::raw(String::new()));
                    self.right_diff
                        .push(self.highlighter.line_for(&file.path, &line.text));
                }
                _ => {
                    let styled = self.highlighter.line_for(&file.path, &line.text);
                    self.left_diff.push(styled.clone());
                    self.right_diff.push(styled);
                }
            }
        }

        Ok(())
    }
}
