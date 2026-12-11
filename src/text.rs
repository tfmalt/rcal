use std::fmt::Write as _;

use unicode_width::UnicodeWidthStr;

use crate::theme::{Palette, Role};

/// A run of text with one meaning. Renderers describe what text is; the
/// palette decides how it looks, so the same lines can become ANSI output or
/// TUI widgets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub role: Role,
    /// Drawn on the weekend band background, where the palette has one.
    pub band: bool,
}

/// A line of spans that tracks its visible width, ignoring escapes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    pub spans: Vec<Span>,
    pub width: usize,
}

impl Line {
    pub fn push(&mut self, text: &str, role: Role) {
        self.push_span(text, role, false);
    }

    pub fn push_span(&mut self, text: &str, role: Role, band: bool) {
        if text.is_empty() {
            return;
        }
        self.width += text.width();
        match self.spans.last_mut() {
            // Merge unstyled runs so padding doesn't fragment lines.
            Some(last) if role == Role::Plain && last.role == Role::Plain && band == last.band => {
                last.text.push_str(text)
            }
            _ => self.spans.push(Span {
                text: text.to_owned(),
                role,
                band,
            }),
        }
    }

    pub fn pad_to(&mut self, width: usize) {
        let padding = width.saturating_sub(self.width);
        if padding > 0 {
            self.push(&" ".repeat(padding), Role::Plain);
        }
    }

    /// Remove `text` from the end of the line if it is there.
    pub fn retract(&mut self, text: &str) -> bool {
        let Some(last) = self.spans.last_mut() else {
            return false;
        };
        if !last.text.ends_with(text) {
            return false;
        }
        last.text.truncate(last.text.len() - text.len());
        self.width -= text.width();
        if last.text.is_empty() {
            self.spans.pop();
        }
        true
    }

    pub fn append(&mut self, other: &Line) {
        for span in &other.spans {
            self.push_span(&span.text, span.role, span.band);
        }
    }

    pub fn to_ansi(&self, palette: Palette) -> String {
        let mut text = String::new();
        for span in &self.spans {
            let band = palette.band().filter(|_| span.band);
            match (palette.code(span.role), band) {
                (Some(code), Some(band)) => {
                    write!(text, "\x1b[{code};{band}m{}\x1b[0m", span.text).unwrap()
                }
                (Some(code), None) | (None, Some(code)) => {
                    write!(text, "\x1b[{code}m{}\x1b[0m", span.text).unwrap()
                }
                (None, None) => text.push_str(&span.text),
            }
        }
        let trimmed = text.trim_end_matches(' ').len();
        text.truncate(trimmed);
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pill_caps_are_one_column_wide() {
        // Nerd Font semicircles are private-use characters; the grid relies
        // on them measuring like the half blocks they replace.
        for cap in ["▐", "▌", "\u{e0b6}", "\u{e0b4}"] {
            let mut line = Line::default();
            line.push(cap, Role::TodayCap);
            assert_eq!(line.width, 1, "{cap:?}");
        }
    }
}
