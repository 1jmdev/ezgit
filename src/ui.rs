use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph};
use ratatui::Frame;

use crate::app::{Action, App, Mode};
use crate::git::status_badge;

pub fn draw(f: &mut Frame, app: &mut App) {
    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(1)])
        .split(f.area());

    app.toolbar_hits = toolbar_hits(root[0]);
    draw_toolbar(f, root[0], app);

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(34), Constraint::Percentage(66)])
        .split(root[1]);

    app.status_rect = cols[0];
    draw_status(f, cols[0], app);
    draw_diff(f, cols[1], app);

    if app.mode == Mode::CommitInput {
        draw_commit_overlay(f, app);
    }
}

fn draw_toolbar(f: &mut Frame, area: Rect, app: &App) {
    let title = format!(" ezgit - {} ", app.branch);
    let text = "[Refresh] [Stage] [Unstage] [Discard] [Commit] [Quit]";
    let p = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title(title))
        .style(Style::default().fg(Color::Cyan));
    f.render_widget(p, area);
}

fn draw_status(f: &mut Frame, area: Rect, app: &App) {
    let items: Vec<ListItem> = app
        .files
        .iter()
        .map(|file| ListItem::new(format!("{} {}", status_badge(file.status), file.path)))
        .collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title("Changes"))
        .highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        );

    let mut state = ListState::default();
    if !app.files.is_empty() {
        state.select(Some(app.selected));
    }
    f.render_stateful_widget(list, area, &mut state);
}

fn draw_diff(f: &mut Frame, area: Rect, app: &App) {
    let split = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let left = Paragraph::new(app.left_diff.clone())
        .block(Block::default().borders(Borders::ALL).title("Original"))
        .scroll((app.diff_scroll as u16, 0));
    f.render_widget(left, split[0]);

    let right = Paragraph::new(app.right_diff.clone())
        .block(Block::default().borders(Borders::ALL).title("Modified"))
        .scroll((app.diff_scroll as u16, 0));
    f.render_widget(right, split[1]);
}

fn toolbar_hits(area: Rect) -> Vec<(Action, Rect)> {
    let y = area.y + 1;
    vec![
        (Action::Refresh, Rect::new(area.x + 1, y, 9, 1)),
        (Action::Stage, Rect::new(area.x + 11, y, 7, 1)),
        (Action::Unstage, Rect::new(area.x + 19, y, 9, 1)),
        (Action::Discard, Rect::new(area.x + 29, y, 9, 1)),
        (Action::Commit, Rect::new(area.x + 39, y, 8, 1)),
        (Action::Quit, Rect::new(area.x + 48, y, 6, 1)),
    ]
}

fn draw_commit_overlay(f: &mut Frame, app: &App) {
    let popup = centered_rect(70, 5, f.area());
    let block = Block::default()
        .borders(Borders::ALL)
        .title("Commit Message (Enter=commit, Esc=cancel)")
        .style(Style::default().bg(Color::Black).fg(Color::White));
    let p = Paragraph::new(app.commit_message.clone()).block(block);
    f.render_widget(p, popup);
}

fn centered_rect(width_pct: u16, height: u16, area: Rect) -> Rect {
    let width = area.width * width_pct / 100;
    let x = area.x + (area.width.saturating_sub(width)) / 2;
    let y = area.y + (area.height.saturating_sub(height)) / 2;
    Rect::new(x, y, width, height)
}
