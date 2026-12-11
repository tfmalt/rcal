use std::borrow::Cow;
use std::io::{self, IsTerminal};

use clap::ValueEnum;

#[derive(Clone, Copy, ValueEnum)]
pub enum Color {
    Auto,
    Always,
    Never,
}

/// Whose colors to use when color is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Theme {
    /// rcal's own palette, tuned for dark or light backgrounds.
    Rcal,
    /// The terminal's 16 ANSI colors, whatever its theme assigns to them.
    #[value(alias = "system")]
    Terminal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Palette {
    Plain,
    /// The terminal's own 16 ANSI colors. Themes may remap them freely
    /// (cyan can be orange), so this is opt-in with `--theme terminal`.
    Terminal,
    /// rcal's palette in 24-bit color.
    TrueColor(Background),
    /// rcal's palette mapped to the nearest xterm 256-color entries.
    Ansi256(Background),
}

/// How many colors the terminal can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Depth {
    TrueColor,
    Ansi256,
    Ansi16,
}

impl Depth {
    fn from_level(level: supports_color::ColorLevel) -> Self {
        if level.has_16m {
            Self::TrueColor
        } else if level.has_256 {
            Self::Ansi256
        } else {
            Self::Ansi16
        }
    }

    /// For the interactive view, whose stdout may be captured: ask about
    /// stderr if it is a terminal, else go by `COLORTERM` and `TERM`.
    #[cfg(feature = "tui")]
    fn interactive() -> Self {
        if io::stderr().is_terminal()
            && let Some(level) = supports_color::on(supports_color::Stream::Stderr)
        {
            return Self::from_level(level);
        }
        if std::env::var("COLORTERM")
            .is_ok_and(|value| matches!(value.as_str(), "truecolor" | "24bit"))
        {
            Self::TrueColor
        } else if std::env::var("TERM").is_ok_and(|term| term.contains("256")) {
            Self::Ansi256
        } else {
            Self::Ansi16
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Background {
    Dark,
    Light,
}

/// `--background`: which variant of rcal's palette to use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum BackgroundChoice {
    /// Ask the terminal, then `COLORFGBG`; dark if neither says.
    Auto,
    Dark,
    Light,
}

impl Background {
    /// An explicit choice wins; then the terminal's answer when one is
    /// attached; then `COLORFGBG`; dark if nothing says otherwise.
    pub fn detect(choice: BackgroundChoice, terminal: bool) -> Self {
        match choice {
            BackgroundChoice::Dark => return Self::Dark,
            BackgroundChoice::Light => return Self::Light,
            BackgroundChoice::Auto => {}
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

/// `--today-style`: how to mark today.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum TodayChoice {
    /// A pill in color (round with `RCAL_NERD_FONT=1`), brackets without.
    Auto,
    /// Nerd Font semicircle caps.
    Round,
    /// Half-block caps.
    Pill,
    /// A plain block of background color.
    Block,
    /// `[11]`, even in color.
    Bracket,
}

impl TodayStyle {
    /// The pill and block styles need color, so plain output always uses
    /// brackets whatever was chosen.
    pub fn detect(palette: Palette, choice: TodayChoice) -> Self {
        match (palette, choice) {
            (Palette::Plain, _) | (_, TodayChoice::Bracket) => Self::Bracket,
            (_, choice) => Self::chosen(choice),
        }
    }

    fn chosen(choice: TodayChoice) -> Self {
        match choice {
            TodayChoice::Auto => Self::colored(),
            TodayChoice::Round => Self::Round,
            TodayChoice::Pill => Self::Pill,
            TodayChoice::Block => Self::Block,
            TodayChoice::Bracket => Self::Bracket,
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
    pub fn detect_interactive(palette: Palette, choice: TodayChoice) -> Self {
        match (palette, choice) {
            (_, TodayChoice::Bracket) => Self::Bracket,
            (Palette::Plain, _) => Self::Block,
            (_, choice) => Self::chosen(choice),
        }
    }
}

#[cfg(feature = "tui")]
impl Palette {
    /// Color for the interactive view, which draws on the terminal even when
    /// stdout is captured by a script.
    pub fn detect_interactive(color: Color, theme: Theme, background: BackgroundChoice) -> Self {
        match color {
            Color::Never => Self::Plain,
            Color::Auto if std::env::var_os("NO_COLOR").is_some() => Self::Plain,
            Color::Always => Self::for_theme(theme, Depth::TrueColor, background, true),
            Color::Auto => Self::for_theme(theme, Depth::interactive(), background, true),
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
    /// Color for printed output.
    pub fn detect(color: Color, theme: Theme, background: BackgroundChoice) -> Self {
        let terminal = io::stdout().is_terminal();
        let level = supports_color::on(supports_color::Stream::Stdout).filter(|_| terminal);
        match (color, level) {
            (Color::Never, _) => Self::Plain,
            (Color::Auto, _) if std::env::var_os("NO_COLOR").is_some() => Self::Plain,
            (Color::Auto, None) => Self::Plain,
            (Color::Auto, Some(level)) => {
                Self::for_theme(theme, Depth::from_level(level), background, true)
            }
            // Forced color: trust the terminal with 24-bit unless it said less.
            (Color::Always, level) => Self::for_theme(
                theme,
                level.map_or(Depth::TrueColor, Depth::from_level),
                background,
                terminal,
            ),
        }
    }

    /// rcal's palette at the best depth the terminal has. A 16-color
    /// terminal can't show rcal's tones, so it gets its own colors instead.
    /// The background is only looked up when rcal's palette is used.
    fn for_theme(theme: Theme, depth: Depth, background: BackgroundChoice, terminal: bool) -> Self {
        match (theme, depth) {
            (Theme::Terminal, _) | (Theme::Rcal, Depth::Ansi16) => Self::Terminal,
            (Theme::Rcal, Depth::TrueColor) => {
                Self::TrueColor(Background::detect(background, terminal))
            }
            (Theme::Rcal, Depth::Ansi256) => {
                Self::Ansi256(Background::detect(background, terminal))
            }
        }
    }

    /// Background for weekend columns in the linear layout. Theme palettes
    /// have no subtle background slot, so only truecolor draws bands.
    pub fn band(self) -> Option<Cow<'static, str>> {
        let rgb = match self {
            Self::TrueColor(background) | Self::Ansi256(background) => match background {
                Background::Dark => "48;2;24;48;48",
                Background::Light => "48;2;222;238;237",
            },
            Self::Plain | Self::Terminal => return None,
        };
        Some(self.depth_of(rgb))
    }

    /// Keep 24-bit codes as they are, or map them to 256 colors.
    fn depth_of(self, rgb: &'static str) -> Cow<'static, str> {
        match self {
            Self::Ansi256(_) => Cow::Owned(to_256(rgb)),
            _ => Cow::Borrowed(rgb),
        }
    }

    pub fn code(self, role: Role) -> Option<Cow<'static, str>> {
        // Terminal codes use the terminal's own palette slots: its cyan stands
        // in for teal, whatever the theme makes of it. The truecolor muted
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
            Self::Terminal => Some(Cow::Borrowed(theme)),
            Self::TrueColor(Background::Dark) | Self::Ansi256(Background::Dark) => {
                Some(self.depth_of(dark))
            }
            Self::TrueColor(Background::Light) | Self::Ansi256(Background::Light) => {
                Some(self.depth_of(light))
            }
        }
    }
}

/// Replace each `38;2;r;g;b` or `48;2;r;g;b` with the nearest xterm
/// 256-color index, keeping other attributes.
fn to_256(code: &str) -> String {
    let parts: Vec<&str> = code.split(';').collect();
    let mut out = Vec::new();
    let mut index = 0;
    while index < parts.len() {
        if matches!(parts[index], "38" | "48") && parts.get(index + 1) == Some(&"2") {
            let channel = |offset: usize| parts[index + offset].parse::<u8>().unwrap_or(0);
            let color = nearest_256(channel(2), channel(3), channel(4));
            out.push(format!("{};5;{color}", parts[index]));
            index += 5;
        } else {
            out.push(parts[index].to_owned());
            index += 1;
        }
    }
    out.join(";")
}

fn nearest_256(r: u8, g: u8, b: u8) -> u8 {
    const LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
    let distance = |(red, green, blue): (u8, u8, u8)| {
        let d = |x: u8, y: u8| (i32::from(x) - i32::from(y)).pow(2);
        d(red, r) + d(green, g) + d(blue, b)
    };
    let level = |value: u8| {
        (0..6)
            .min_by_key(|&i| (i32::from(LEVELS[i]) - i32::from(value)).abs())
            .unwrap()
    };
    let (ri, gi, bi) = (level(r), level(g), level(b));
    let cube = (16 + 36 * ri + 6 * gi + bi) as u8;
    let cube_rgb = (LEVELS[ri], LEVELS[gi], LEVELS[bi]);
    // The 24-step gray ramp 232–255 runs from 8 to 238.
    let average = (u32::from(r) + u32::from(g) + u32::from(b)) / 3;
    let step = ((average.saturating_sub(8) + 5) / 10).min(23) as u8;
    let gray = (8 + 10 * step, 8 + 10 * step, 8 + 10 * step);
    if distance(gray) < distance(cube_rgb) {
        232 + step
    } else {
        cube
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rcal_colors_map_to_the_nearest_256_color_entries() {
        assert_eq!(nearest_256(0, 0, 0), 16);
        assert_eq!(nearest_256(255, 255, 255), 231);
        assert_eq!(nearest_256(0, 135, 135), 30);
        assert_eq!(nearest_256(128, 128, 128), 244);
        assert_eq!(to_256("1;4;38;2;229;83;75"), "1;4;38;5;167");
        assert_eq!(
            to_256("1;38;2;27;29;34;48;2;242;184;75"),
            "1;38;5;234;48;5;215"
        );
        assert_eq!(to_256("1"), "1");
        // Teal stays teal in 256 colors.
        let weekend = Palette::Ansi256(Background::Dark)
            .code(Role::Weekend)
            .unwrap();
        assert_eq!(weekend, "38;5;109"); // #87afaf
    }

    #[test]
    fn background_from_colorfgbg() {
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
        let tones = |background| {
            roles.map(|role| teal(&Palette::TrueColor(background).code(role).unwrap()))
        };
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

#[cfg(test)]
mod today_tests {
    use super::*;

    #[test]
    fn explicit_styles_need_color_except_brackets() {
        let color = Palette::TrueColor(Background::Dark);
        assert_eq!(
            TodayStyle::detect(color, TodayChoice::Round),
            TodayStyle::Round
        );
        assert_eq!(
            TodayStyle::detect(color, TodayChoice::Block),
            TodayStyle::Block
        );
        assert_eq!(
            TodayStyle::detect(color, TodayChoice::Bracket),
            TodayStyle::Bracket
        );
        for choice in [
            TodayChoice::Auto,
            TodayChoice::Round,
            TodayChoice::Pill,
            TodayChoice::Block,
        ] {
            assert_eq!(
                TodayStyle::detect(Palette::Plain, choice),
                TodayStyle::Bracket
            );
        }
    }
}
