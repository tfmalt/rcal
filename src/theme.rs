use std::io::{self, IsTerminal};

use clap::ValueEnum;

#[derive(Clone, Copy, ValueEnum)]
pub enum Color {
    Auto,
    Always,
    Never,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Palette {
    Plain,
    /// The terminal's own 16 ANSI colors, which follow its theme.
    Theme,
    /// rcal's 24-bit colors, tuned for the terminal's background.
    TrueColor(Background),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Background {
    Dark,
    Light,
}

impl Background {
    /// `RCAL_THEME=dark|light` wins; then the terminal's answer when one is
    /// attached; then `COLORFGBG`; dark if nothing says otherwise.
    pub fn detect(terminal: bool) -> Self {
        if let Some(background) = std::env::var("RCAL_THEME")
            .ok()
            .as_deref()
            .and_then(Self::parse)
        {
            return background;
        }
        if terminal {
            use terminal_colorsaurus::{QueryOptions, ThemeMode, theme_mode};
            match theme_mode(QueryOptions::default()) {
                Ok(ThemeMode::Dark) => return Self::Dark,
                Ok(ThemeMode::Light) => return Self::Light,
                Err(_) => {}
            }
        }
        std::env::var("COLORFGBG")
            .ok()
            .as_deref()
            .and_then(Self::from_colorfgbg)
            .unwrap_or(Self::Dark)
    }

    fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            _ => None,
        }
    }

    /// `COLORFGBG` is `fg;bg` (sometimes `fg;default;bg`) in ANSI slots, set by
    /// rxvt, Konsole and others. Slots 7 and 9–15 are light backgrounds.
    fn from_colorfgbg(value: &str) -> Option<Self> {
        let background: u8 = value.rsplit(';').next()?.parse().ok()?;
        Some(if background == 7 || background >= 9 {
            Self::Light
        } else {
            Self::Dark
        })
    }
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
            Color::Always => Self::TrueColor(Background::detect(true)),
            Color::Auto if std::env::var_os("NO_COLOR").is_some() => Self::Plain,
            Color::Auto
                if std::env::var("COLORTERM")
                    .is_ok_and(|value| matches!(value.as_str(), "truecolor" | "24bit")) =>
            {
                Self::TrueColor(Background::detect(true))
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
            Color::Always => Self::TrueColor(Background::detect(io::stdout().is_terminal())),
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
            Self::TrueColor(Background::Dark) => Some("48;2;24;48;48"),
            Self::TrueColor(Background::Light) => Some("48;2;222;238;237"),
            Self::Plain | Self::Theme => None,
        }
    }

    pub fn code(self, role: Role) -> Option<&'static str> {
        // Theme codes use the terminal's own palette slots, so its cyan stands
        // in for teal and already suits its background. The truecolor muted
        // tones are teal: a little lighter on dark backgrounds and a little
        // darker on light ones; the accents darken on light backgrounds to
        // keep their contrast.
        let (theme, dark, light) = match role {
            Role::Plain => return None,
            Role::Title => ("1", "1", "1"),
            Role::MonthName => ("1;34", "1;38;2;79;142;247", "1;38;2;37;99;206"),
            Role::Dim | Role::WeekdayLabel => ("36", "38;2;94;168;166", "38;2;38;104;102"),
            Role::WeekendLabel | Role::Weekend => ("36", "38;2;128;192;189", "38;2;24;88;86"),
            Role::RedLabel | Role::RedDay => ("31", "38;2;229;83;75", "38;2;196;50;41"),
            Role::WeekNumber => ("36", "38;2;78;146;144", "38;2;52;118;116"),
            Role::CurrentWeek => ("33", "38;2;242;184;75", "38;2;166;106;18"),
            Role::Holiday => ("1;4;31", "1;4;38;2;229;83;75", "1;4;38;2;196;50;41"),
            Role::Today => (
                "1;30;43",
                "1;38;2;27;29;34;48;2;242;184;75",
                "1;38;2;27;29;34;48;2;242;184;75",
            ),
            Role::TodayCap => ("33", "38;2;242;184;75", "38;2;242;184;75"),
            Role::TodayHoliday => (
                "1;4;30;43",
                "1;4;38;2;27;29;34;48;2;242;184;75",
                "1;4;38;2;27;29;34;48;2;242;184;75",
            ),
            Role::Adjacent | Role::Past => ("2;36", "38;2;62;122;120", "38;2;60;118;116"),
            Role::Cursor => (
                "7",
                "1;38;2;16;32;32;48;2;128;192;189",
                "1;38;2;255;255;255;48;2;38;104;102",
            ),
        };
        match self {
            Self::Plain => None,
            Self::Theme => Some(theme),
            Self::TrueColor(Background::Dark) => Some(dark),
            Self::TrueColor(Background::Light) => Some(light),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn background_from_rcal_theme_and_colorfgbg() {
        assert_eq!(Background::parse("Light"), Some(Background::Light));
        assert_eq!(Background::parse("dark"), Some(Background::Dark));
        assert_eq!(Background::parse("auto"), None);
        assert_eq!(Background::from_colorfgbg("15;0"), Some(Background::Dark));
        assert_eq!(Background::from_colorfgbg("0;15"), Some(Background::Light));
        assert_eq!(
            Background::from_colorfgbg("0;default;7"),
            Some(Background::Light)
        );
        assert_eq!(Background::from_colorfgbg("7;8"), Some(Background::Dark));
        assert_eq!(Background::from_colorfgbg("nonsense"), None);
    }

    #[test]
    fn muted_tones_are_teal_and_follow_the_background() {
        let teal = |code: &str| {
            let rgb: Vec<u8> = code
                .split(';')
                .skip(2)
                .map(|part| part.parse().unwrap())
                .collect();
            assert!(rgb[1] > rgb[0] && rgb[2] > rgb[0], "{code} is not teal");
            rgb.iter().map(|channel| u32::from(*channel)).sum::<u32>()
        };
        let roles = [Role::Adjacent, Role::WeekNumber, Role::Dim, Role::Weekend];
        let tones =
            |background| roles.map(|role| teal(Palette::TrueColor(background).code(role).unwrap()));
        let (dark, light) = (tones(Background::Dark), tones(Background::Light));
        for ((role, dark), light) in roles.iter().zip(dark).zip(light) {
            // Lighter on dark backgrounds, darker on light ones.
            assert!(dark > light, "{role:?}");
        }
        // The faintest tone recedes most: darkest on dark, lightest on light.
        assert_eq!(dark.iter().min(), Some(&dark[0]));
        assert_eq!(light.iter().max(), Some(&light[0]));
    }
}
