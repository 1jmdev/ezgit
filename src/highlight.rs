use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use syntect::easy::HighlightLines;
use syntect::highlighting::{Style as SynStyle, Theme};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

pub struct Highlighter {
    ps: SyntaxSet,
    theme: Theme,
}

impl Highlighter {
    pub fn new() -> Self {
        let ps = SyntaxSet::load_defaults_newlines();
        let ts = syntect::highlighting::ThemeSet::load_defaults();
        let theme = ts
            .themes
            .get("base16-ocean.dark")
            .cloned()
            .unwrap_or_default();
        Self { ps, theme }
    }

    pub fn line_for(&self, path: &str, content: &str) -> Line<'static> {
        self.line_for_bg(path, content, Color::Reset)
    }

    pub fn line_for_bg(&self, path: &str, content: &str, bg: Color) -> Line<'static> {
        if content.is_empty() {
            return Line::raw(String::new());
        }

        let syntax = self
            .ps
            .find_syntax_for_file(path)
            .ok()
            .flatten()
            .unwrap_or_else(|| self.ps.find_syntax_plain_text());

        let mut h = HighlightLines::new(syntax, &self.theme);
        let mut spans = Vec::new();
        for seg in LinesWithEndings::from(content) {
            if let Ok(ranges) = h.highlight_line(seg, &self.ps) {
                for (style, text) in ranges {
                    spans.push(Span::styled(text.to_string(), to_tui_bg(style, bg)));
                }
            } else {
                spans.push(Span::styled(seg.to_string(), Style::default().bg(bg)));
            }
        }
        Line::from(spans)
    }
}

fn to_tui_bg(style: SynStyle, bg: Color) -> Style {
    Style::default()
        .fg(Color::Rgb(
            style.foreground.r,
            style.foreground.g,
            style.foreground.b,
        ))
        .bg(bg)
}
