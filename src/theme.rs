use std::io::{self, IsTerminal};

use clap::ValueEnum;

#[derive(Clone, Copy, ValueEnum)]
pub enum Color {
    Auto,
    Always,
    Never,
}

#[derive(Clone, Copy, Debug)]
pub enum Palette {
    Plain,
    Theme,
    TrueColor,
}

/// What a piece of text means. Only the palette maps meanings to colors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Plain,
    Title,
    WeekdayLabel,
    WeekendLabel,
    Divider,
    WeekNumber,
    Weekend,
    Today,
    Holiday,
    TodayHoliday,
}

impl Palette {
    pub fn detect(color: Color) -> Self {
        match color {
            Color::Never => Self::Plain,
            Color::Always => Self::TrueColor,
            Color::Auto
                if io::stdout().is_terminal()
                    && std::env::var_os("NO_COLOR").is_none()
                    && supports_color::on(supports_color::Stream::Stdout).is_some() =>
            {
                Self::Theme
            }
            Color::Auto => Self::Plain,
        }
    }

    pub fn code(self, role: Role) -> Option<&'static str> {
        // Standard ANSI color slots use the terminal's configured palette.
        let (theme, rgb) = match role {
            Role::Plain => return None,
            Role::Title => ("1;32", "1;38;2;55;153;91"),
            Role::WeekdayLabel => ("1;34", "1;38;2;67;123;203"),
            Role::Divider => ("2", "2"),
            Role::WeekNumber => ("1;33", "1;38;2;173;110;25"),
            Role::WeekendLabel => ("1;36", "1;38;2;34;139;139"),
            Role::Weekend => ("36", "38;2;34;139;139"),
            Role::Today => ("1;100", "1;38;2;245;245;245;48;2;72;72;72"),
            Role::Holiday => ("30;106", "38;2;19;39;45;48;2;64;204;219"),
            Role::TodayHoliday => ("1;96;100", "1;38;2;64;204;219;48;2;72;72;72"),
        };
        match self {
            Self::Plain => None,
            Self::Theme => Some(theme),
            Self::TrueColor => Some(rgb),
        }
    }
}
