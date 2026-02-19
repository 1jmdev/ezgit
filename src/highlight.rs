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
                    spans.push(Span::styled(text.to_string(), to_tui(style)));
                }
            } else {
                spans.push(Span::raw(seg.to_string()));
            }
        }
        Line::from(spans)
    }
}

fn to_tui(style: SynStyle) -> Style {
    Style::default().fg(Color::Rgb(
        style.foreground.r,
        style.foreground.g,
        style.foreground.b,
    ))
}
