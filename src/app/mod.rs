mod actions;
mod input;
mod view;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::Result;
use crossterm::event;
use crossterm::event::{DisableMouseCapture, EnableMouseCapture};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::layout::Rect;
use ratatui::text::Line;

use crate::git::GitRepo;
use crate::highlight::Highlighter;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Normal,
    CommitInput,
}

pub struct App {
    pub files: Vec<crate::git::ChangedFile>,
    pub selected: usize,
    pub branch: String,
    pub diff_lines: Vec<Line<'static>>,
    pub diff_scroll: usize,
    pub mode: Mode,
    pub commit_message: String,
    pub diff_rect: Rect,
    pub sidebar_rect: Rect,
    pub files_rect: Rect,
    pub jump_to_first_change: bool,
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
            diff_lines: Vec::new(),
            diff_scroll: 0,
            mode: Mode::Normal,
            commit_message: String::new(),
            diff_rect: Rect::default(),
            sidebar_rect: Rect::default(),
            files_rect: Rect::default(),
            jump_to_first_change: true,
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
        let mut last_refresh = Instant::now();
        while !should_exit {
            terminal.draw(|f| crate::ui::draw(f, self))?;
            if event::poll(Duration::from_millis(100))? {
                should_exit = self.handle_event(event::read()?)?;
            }
            if self.mode == Mode::Normal && last_refresh.elapsed() >= Duration::from_millis(800) {
                self.refresh()?;
                last_refresh = Instant::now();
            }
        }

        ratatui::restore();
        crossterm::execute!(std::io::stdout(), LeaveAlternateScreen, DisableMouseCapture)?;
        disable_raw_mode()?;
        Ok(())
    }
}
