//! Turn rcal's styled lines into ratatui text using the same palette codes.

use ratatui::style::{Color, Modifier, Style};

use crate::text;
use crate::theme::{Palette, Role};

pub fn line(line: &text::Line, palette: Palette) -> ratatui::text::Line<'static> {
    ratatui::text::Line::from(
        line.spans
            .iter()
            .map(|span| ratatui::text::Span::styled(span.text.clone(), style(span, palette)))
            .collect::<Vec<_>>(),
    )
}

pub fn role(role: Role, palette: Palette) -> Style {
    style(
        &text::Span {
            text: String::new(),
            role,
            band: false,
        },
        palette,
    )
}

fn style(span: &text::Span, palette: Palette) -> Style {
    if let Palette::Plain = palette {
        // Without color, keep what matters legible with attributes alone.
        return match span.role {
            Role::Today | Role::Cursor => Style::new().add_modifier(Modifier::REVERSED),
            Role::TodayHoliday => {
                Style::new().add_modifier(Modifier::REVERSED | Modifier::UNDERLINED)
            }
            Role::Holiday => Style::new().add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
            Role::Title => Style::new().add_modifier(Modifier::BOLD),
            _ => Style::new(),
        };
    }
    let mut style = palette
        .code(span.role)
        .map_or_else(Style::new, |code| sgr(&code));
    if span.band
        && let Some(band) = palette.band()
    {
        style = style.patch(sgr(&band));
    }
    style
}

/// Parse the subset of SGR parameters the palette uses.
fn sgr(code: &str) -> Style {
    let parts: Vec<u8> = code
        .split(';')
        .filter_map(|part| part.parse().ok())
        .collect();
    let mut style = Style::new();
    let mut index = 0;
    while index < parts.len() {
        match parts[index] {
            1 => style = style.add_modifier(Modifier::BOLD),
            2 => style = style.add_modifier(Modifier::DIM),
            4 => style = style.add_modifier(Modifier::UNDERLINED),
            7 => style = style.add_modifier(Modifier::REVERSED),
            code @ (30..=37 | 90..=97) => style = style.fg(ansi(code % 10, code >= 90)),
            code @ (40..=47 | 100..=107) => style = style.bg(ansi(code % 10, code >= 100)),
            kind @ (38 | 48) if parts.get(index + 1) == Some(&5) && index + 2 < parts.len() => {
                let color = Color::Indexed(parts[index + 2]);
                style = if kind == 38 {
                    style.fg(color)
                } else {
                    style.bg(color)
                };
                index += 2;
            }
            kind @ (38 | 48) if parts.get(index + 1) == Some(&2) && index + 4 < parts.len() => {
                let color = Color::Rgb(parts[index + 2], parts[index + 3], parts[index + 4]);
                style = if kind == 38 {
                    style.fg(color)
                } else {
                    style.bg(color)
                };
                index += 4;
            }
            _ => {}
        }
        index += 1;
    }
    style
}

fn ansi(slot: u8, bright: bool) -> Color {
    match (slot, bright) {
        (0, false) => Color::Black,
        (1, false) => Color::Red,
        (2, false) => Color::Green,
        (3, false) => Color::Yellow,
        (4, false) => Color::Blue,
        (5, false) => Color::Magenta,
        (6, false) => Color::Cyan,
        (7, false) => Color::Gray,
        (0, true) => Color::DarkGray,
        (1, true) => Color::LightRed,
        (2, true) => Color::LightGreen,
        (3, true) => Color::LightYellow,
        (4, true) => Color::LightBlue,
        (5, true) => Color::LightMagenta,
        (6, true) => Color::LightCyan,
        _ => Color::White,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_palette_codes() {
        assert_eq!(
            sgr("1;38;2;27;29;34;48;2;242;184;75"),
            Style::new()
                .add_modifier(Modifier::BOLD)
                .fg(Color::Rgb(27, 29, 34))
                .bg(Color::Rgb(242, 184, 75))
        );
        assert_eq!(
            sgr("1;4;30;43"),
            Style::new()
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
                .fg(Color::Black)
                .bg(Color::Yellow)
        );
        assert_eq!(
            sgr("2;90"),
            Style::new().add_modifier(Modifier::DIM).fg(Color::DarkGray)
        );
        assert_eq!(
            sgr("1;38;5;234;48;5;215"),
            Style::new()
                .add_modifier(Modifier::BOLD)
                .fg(Color::Indexed(234))
                .bg(Color::Indexed(215))
        );
    }
}
