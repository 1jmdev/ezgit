use std::path::PathBuf;
use std::time::Duration;

use anyhow::Result;
use crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, MouseEventKind,
};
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

    fn handle_event(&mut self, ev: Event) -> Result<bool> {
        match ev {
            Event::Key(k) if matches!(k.code, KeyCode::Char('q')) => Ok(true),
            Event::Key(k) if matches!(k.code, KeyCode::Char('r')) => self.refresh().map(|_| false),
            Event::Key(k) if matches!(k.code, KeyCode::Char('s')) => {
                self.stage_selected().map(|_| false)
            }
            Event::Key(k) if matches!(k.code, KeyCode::Char('u')) => {
                self.unstage_selected().map(|_| false)
            }
            Event::Mouse(m) => self.handle_mouse(m.kind, m.column, m.row),
            _ => Ok(false),
        }
    }

    fn handle_mouse(&mut self, kind: MouseEventKind, x: u16, y: u16) -> Result<bool> {
        if matches!(kind, MouseEventKind::Down(_)) {
            for (action, hit) in self.toolbar_hits.clone() {
                if x >= hit.x && x < hit.x + hit.width && y == hit.y {
                    return self.apply_action(action);
                }
            }
            if x > self.status_rect.x && x < self.status_rect.x + self.status_rect.width {
                if y > self.status_rect.y && y < self.status_rect.y + self.status_rect.height {
                    let idx = y.saturating_sub(self.status_rect.y + 1) as usize;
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

    fn apply_action(&mut self, action: Action) -> Result<bool> {
        match action {
            Action::Quit => Ok(true),
            Action::Refresh => self.refresh().map(|_| false),
            Action::Stage => self.stage_selected().map(|_| false),
            Action::Unstage => self.unstage_selected().map(|_| false),
        }
    }

    fn refresh(&mut self) -> Result<()> {
        self.files = self.repo.changed_files()?;
        self.branch = self.repo.branch_name();
        if self.selected >= self.files.len() {
            self.selected = self.files.len().saturating_sub(1);
        }
        self.load_diff()
    }

    fn stage_selected(&mut self) -> Result<()> {
        if let Some(file) = self.files.get(self.selected) {
            self.repo.stage(&file.path)?;
            self.refresh()?;
        }
        Ok(())
    }

    fn unstage_selected(&mut self) -> Result<()> {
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
