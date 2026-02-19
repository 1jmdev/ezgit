use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph};
use ratatui::Frame;

use crate::app::{App, Mode};
use crate::git::status_badge;

pub fn draw(f: &mut Frame, app: &mut App) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(80), Constraint::Percentage(20)])
        .split(f.area());

    draw_diff(f, cols[0], app);
    app.sidebar_rect = cols[1];
    draw_sidebar(f, cols[1], app);

    if app.mode == Mode::CommitInput {
        draw_commit_overlay(f, app);
    }
}

fn draw_diff(f: &mut Frame, area: Rect, app: &App) {
    let title = format!("Diff - {}", app.branch);
    let p = Paragraph::new(app.diff_lines.clone())
        .block(Block::default().borders(Borders::ALL).title(title))
        .scroll((app.diff_scroll as u16, 0));
    f.render_widget(p, area);
}

fn draw_sidebar(f: &mut Frame, area: Rect, app: &mut App) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(65), Constraint::Percentage(35)])
        .split(area);
    app.files_rect = rows[0];

    let files: Vec<ListItem> = app
        .files
        .iter()
        .map(|file| ListItem::new(format!("{} {}", status_badge(file.status), file.path)))
        .collect();

    let list = List::new(files)
        .block(Block::default().borders(Borders::ALL).title("Files"))
        .highlight_style(
            Style::default()
                .fg(Color::White)
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        );

    let mut state = ListState::default();
    if !app.files.is_empty() {
        state.select(Some(app.selected));
    }
    f.render_stateful_widget(list, rows[0], &mut state);

    let hunks: Vec<ListItem> = app.hunks.iter().map(|h| ListItem::new(h.clone())).collect();
    let hunk_list = List::new(hunks)
        .block(Block::default().borders(Borders::ALL).title("Hunks @@"))
        .style(Style::default().fg(Color::Cyan));
    f.render_widget(hunk_list, rows[1]);
}

fn draw_commit_overlay(f: &mut Frame, app: &App) {
    let popup = centered_rect(70, 5, f.area());
    let block = Block::default()
        .borders(Borders::ALL)
        .title("Commit (Enter save, Esc cancel)")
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
