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

/// How today is drawn. All three use only the gap columns beside the
/// number, so a marked date never shifts the grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TodayStyle {
    /// `▐11▌`: half-block caps round off a colored background.
    Pill,
    /// Nerd Font semicircles (U+E0B6, U+E0B4) for a fully round pill.
    Round,
    /// ` 11 `: the gaps share the background, for consoles without half blocks.
    Block,
    /// `[11]`, with `*` after holidays and `{11}` for both, when there is no color.
    Bracket,
}

impl TodayStyle {
    pub fn detect(palette: Palette) -> Self {
        match palette {
            Palette::Plain => Self::Bracket,
            _ => Self::colored(),
        }
    }

    fn colored() -> Self {
        match (unicode_terminal(), nerd_font()) {
            (true, true) => Self::Round,
            (true, false) => Self::Pill,
            (false, _) => Self::Block,
        }
    }

    /// The caps either side of today's number, for the pill styles.
    pub fn caps(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::Pill => Some(("▐", "▌")),
            // Powerline extra symbols: left and right half circle, thick.
            Self::Round => Some(("\u{e0b6}", "\u{e0b4}")),
            Self::Block | Self::Bracket => None,
        }
    }
}

/// Terminals can't report their font, so Nerd Font users opt in once in
/// their shell profile with `RCAL_NERD_FONT=1`.
fn nerd_font() -> bool {
    std::env::var("RCAL_NERD_FONT").is_ok_and(|value| {
        matches!(
            value.to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    })
}

#[cfg(feature = "tui")]
impl TodayStyle {
    /// The interactive view always has a screen to paint on, so without
    /// color it still uses reverse video rather than brackets.
    pub fn detect_interactive(palette: Palette) -> Self {
        match palette {
            Palette::Plain => Self::Block,
            _ => Self::colored(),
        }
    }
}

#[cfg(feature = "tui")]
impl Palette {
    /// Color for the interactive view, which draws on the terminal even when
    /// stdout is captured by a script.
    pub fn detect_interactive(color: Color) -> Self {
        match color {
            Color::Never => Self::Plain,
            Color::Always => Self::TrueColor,
            Color::Auto if std::env::var_os("NO_COLOR").is_some() => Self::Plain,
            Color::Auto
                if std::env::var("COLORTERM")
                    .is_ok_and(|value| matches!(value.as_str(), "truecolor" | "24bit")) =>
            {
                Self::TrueColor
            }
            Color::Auto => Self::Theme,
        }
    }
}

fn unicode_terminal() -> bool {
    if std::env::var("TERM").is_ok_and(|term| term == "linux") {
        return false;
    }
    let locale = ["LC_ALL", "LC_CTYPE", "LANG"]
        .into_iter()
        .filter_map(|key| std::env::var(key).ok())
        .find(|value| !value.is_empty());
    locale.is_none_or(|locale| {
        let locale = locale.to_ascii_lowercase();
        locale.contains("utf-8") || locale.contains("utf8")
    })
}

/// What a piece of text means. Only the palette maps meanings to colors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Plain,
    Title,
    MonthName,
    Dim,
    WeekdayLabel,
    WeekendLabel,
    RedLabel,
    WeekNumber,
    CurrentWeek,
    Weekend,
    RedDay,
    Holiday,
    Today,
    TodayCap,
    TodayHoliday,
    Adjacent,
    Past,
    Cursor,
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

    /// Background for weekend columns in the linear layout. Theme palettes
    /// have no subtle background slot, so only truecolor draws bands.
    pub fn band(self) -> Option<&'static str> {
        match self {
            Self::TrueColor => Some("48;2;36;39;46"),
            Self::Plain | Self::Theme => None,
        }
    }

    pub fn code(self, role: Role) -> Option<&'static str> {
        // Theme codes use the terminal's own palette slots. The truecolor
        // values are mid-tones chosen to read on dark and light backgrounds.
        let (theme, rgb) = match role {
            Role::Plain => return None,
            Role::Title => ("1", "1"),
            Role::MonthName => ("1;34", "1;38;2;79;142;247"),
            Role::Dim => ("2", "38;2;120;127;140"),
            Role::WeekdayLabel => ("2", "38;2;120;127;140"),
            Role::WeekendLabel | Role::Weekend => ("90", "38;2;141;149;163"),
            Role::RedLabel | Role::RedDay => ("31", "38;2;229;83;75"),
            Role::WeekNumber => ("2", "38;2;98;104;116"),
            Role::CurrentWeek => ("33", "38;2;242;184;75"),
            Role::Holiday => ("1;4;31", "1;4;38;2;229;83;75"),
            Role::Today => ("1;30;43", "1;38;2;27;29;34;48;2;242;184;75"),
            Role::TodayCap => ("33", "38;2;242;184;75"),
            Role::TodayHoliday => ("1;4;30;43", "1;4;38;2;27;29;34;48;2;242;184;75"),
            Role::Adjacent | Role::Past => ("2;90", "38;2;84;90;102"),
            Role::Cursor => ("7", "1;38;2;27;29;34;48;2;200;205;214"),
        };
        match self {
            Self::Plain => None,
            Self::Theme => Some(theme),
            Self::TrueColor => Some(rgb),
        }
    }
}
