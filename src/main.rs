mod calendar;
mod config;
mod holidays;
mod locale;
mod render;
mod text;
mod theme;
#[cfg(feature = "tui")]
mod tui;

use std::env;
use std::io::{self, IsTerminal, Write};
use std::num::NonZeroUsize;
use std::process::ExitCode;

use chrono::{Datelike, Local, Months, NaiveDate};
use clap::parser::ValueSource;
use clap::{ArgMatches, CommandFactory, FromArgMatches, Parser, error::ErrorKind};
use terminal_size::{Width, terminal_size_of};

use crate::holidays::Country;
use crate::locale::WeekStart;
use crate::render::{Layout, Target, View};
use crate::theme::{BackgroundChoice, Color, Palette, Theme, TodayChoice, TodayStyle};

#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Month to display (1–12; defaults to the current month)
    #[arg(value_parser = clap::value_parser!(u32).range(1..=12))]
    month: Option<u32>,

    /// Year for the selected month (defaults to the current year)
    #[arg(value_name = "YEAR", requires = "month", value_parser = clap::value_parser!(i32).range(1..=9999))]
    month_year: Option<i32>,

    /// Show all months of a year (defaults to the current year)
    #[arg(short, long, num_args = 0..=1, conflicts_with_all = ["month", "month_year"], value_parser = clap::value_parser!(i32).range(1..=9999))]
    year: Option<Option<i32>>,

    /// Include this many months before the selected month
    #[arg(
        short = 'B',
        long,
        value_name = "MONTHS",
        default_value_t = 0,
        conflicts_with = "year"
    )]
    before: u32,

    /// Include this many months after the selected month
    #[arg(
        short = 'A',
        long,
        value_name = "MONTHS",
        default_value_t = 0,
        conflicts_with = "year"
    )]
    after: u32,

    /// Set the number of months per row in a printed grid (default: fit the terminal)
    #[arg(long, value_name = "COUNT", conflicts_with = "interactive")]
    columns: Option<NonZeroUsize>,

    /// Override the first weekday from the system locale
    #[arg(long, value_enum)]
    week_start: Option<WeekStart>,

    /// Show ISO week numbers
    #[arg(short, long, overrides_with = "no_week")]
    week: bool,

    /// Hide ISO week numbers, overriding the config file
    #[arg(long, overrides_with = "week")]
    no_week: bool,

    /// Print a completion script for a shell and exit
    #[arg(long, value_name = "SHELL")]
    completions: Option<clap_complete::Shell>,

    /// Print the manual page (roff) and exit
    #[arg(long)]
    man: bool,

    /// Choose a classic grid, an ncal-style grid or a linear year planner
    #[arg(long, value_enum, default_value_t = Layout::Classic)]
    layout: Layout,

    /// Use the ncal layout (same as --layout ncal)
    #[arg(short = 'N', conflicts_with_all = ["classic", "linear", "layout"])]
    ncal: bool,

    /// Use the classic layout (same as --layout classic)
    #[arg(short = 'C', conflicts_with_all = ["linear", "layout"])]
    classic: bool,

    /// Use the linear layout (same as --layout linear); alone, it shows the next 12 months
    #[arg(short = 'L', conflicts_with = "layout")]
    linear: bool,

    /// Mark and list named public holidays for a country
    #[arg(long, value_enum)]
    holidays: Option<Country>,

    /// Use color in a terminal (auto), always, or never
    #[arg(long, value_enum, default_value_t = Color::Auto)]
    color: Color,

    /// Colors to use: rcal's own palette, or the terminal's ANSI colors (alias: system)
    #[arg(long, value_enum, env = "RCAL_THEME", default_value_t = Theme::Rcal)]
    theme: Theme,

    /// Background that rcal's theme is tuned for; auto asks the terminal
    #[arg(long, value_enum, env = "RCAL_BACKGROUND", default_value_t = BackgroundChoice::Auto)]
    background: BackgroundChoice,

    /// How to mark today; auto uses a pill in color (round with RCAL_NERD_FONT=1) and brackets without
    #[arg(long, value_enum, env = "RCAL_TODAY_STYLE", default_value_t = TodayChoice::Auto)]
    today_style: TodayChoice,

    /// Browse the calendar full-screen; Enter prints the selected date, q or Esc exits without one
    #[arg(short, long)]
    interactive: bool,

    /// strftime format for the date that Enter prints in interactive mode
    #[arg(
        long,
        value_name = "FORMAT",
        default_value = "%Y-%m-%d",
        requires = "interactive"
    )]
    format: String,
}

fn main() -> ExitCode {
    let matches = Args::command().get_matches();
    let mut args = Args::from_arg_matches(&matches).unwrap_or_else(|error| error.exit());
    if let Some(shell) = args.completions {
        clap_complete::generate(shell, &mut Args::command(), "rcal", &mut io::stdout());
        return ExitCode::SUCCESS;
    }
    if args.man {
        return match man_page(&mut io::stdout()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("rcal: {error}");
                ExitCode::FAILURE
            }
        };
    }
    if let Err(error) = apply_config(&mut args, &matches) {
        eprintln!("rcal: {error}");
        return ExitCode::from(2);
    }
    let today = today();
    let full_year = args.year.is_some();
    let layout = if args.ncal {
        Layout::Ncal
    } else if args.classic {
        Layout::Classic
    } else if args.linear {
        Layout::Linear
    } else {
        args.layout
    };
    // The linear planner looks ahead: alone, it shows this month and the next 11.
    let after = match layout {
        Layout::Linear if args.month.is_none() && args.before == 0 && args.after == 0 => 11,
        _ => args.after,
    };
    let (first, last) = if let Some(year) = args.year {
        let year = year.unwrap_or(today.year());
        (
            NaiveDate::from_ymd_opt(year, 1, 1).unwrap(),
            NaiveDate::from_ymd_opt(year, 12, 1).unwrap(),
        )
    } else {
        let selected = NaiveDate::from_ymd_opt(
            args.month_year.unwrap_or(today.year()),
            args.month.unwrap_or(today.month()),
            1,
        )
        .unwrap();
        let first = selected.checked_sub_months(Months::new(args.before));
        let last = selected.checked_add_months(Months::new(after));
        match (first, last) {
            (Some(first), Some(last)) if first.year() >= 1 && last.year() <= 9999 => (first, last),
            _ => Args::command()
                .error(
                    ErrorKind::InvalidValue,
                    "the requested month range must stay within years 1–9999",
                )
                .exit(),
        }
    };

    let week = locale::week(args.week_start);
    if args.interactive {
        return interactive(&args, week, layout, today, first..last + Months::new(1));
    }
    let stdout = io::stdout();
    let palette = Palette::detect(args.color, args.theme, args.background);
    let width = terminal_size_of(&stdout)
        .map(|(Width(width), _)| usize::from(width))
        .or_else(|| env::var("COLUMNS").ok()?.parse().ok());
    let output = View {
        today,
        week,
        show_weeks: args.week,
        layout,
        holidays: args.holidays,
        palette,
        today_style: TodayStyle::detect(palette, args.today_style),
        selected: None,
    }
    .render(
        first..=last,
        full_year,
        &Target {
            width,
            terminal: stdout.is_terminal(),
            columns: args.columns,
        },
    );

    match stdout.lock().write_all(output.as_bytes()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("rcal: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Today's date, or `RCAL_TODAY` (YYYY-MM-DD) so tests can pin the date.
fn today() -> NaiveDate {
    env::var("RCAL_TODAY")
        .ok()
        .and_then(|value| NaiveDate::parse_from_str(&value, "%Y-%m-%d").ok())
        .unwrap_or_else(|| Local::now().date_naive())
}

/// Format `date`, or explain why the pattern can't be used.
#[cfg(feature = "tui")]
fn format_date(date: NaiveDate, format: &str) -> Result<String, String> {
    use std::fmt::Write as _;
    let mut text = String::new();
    write!(text, "{}", date.format(format))
        .map(|()| text)
        .map_err(|_| format!("invalid --format pattern: {format}"))
}

#[cfg(feature = "tui")]
fn interactive(
    args: &Args,
    week: locale::Week,
    layout: Layout,
    today: NaiveDate,
    range: std::ops::Range<NaiveDate>,
) -> ExitCode {
    use crate::tui::{App, Context, Exit, Screen};

    if let Err(message) = format_date(today, &args.format) {
        Args::command()
            .error(ErrorKind::InvalidValue, message)
            .exit();
    }
    let palette = Palette::detect_interactive(args.color, args.theme, args.background);
    // Start on today when it is in the requested range, else on its first day.
    let cursor = if range.contains(&today) {
        today
    } else {
        range.start
    };
    let screen = if args.year.is_some() {
        Screen::Year
    } else {
        Screen::Month
    };
    let app = App::new(cursor, today, screen, layout, args.week);
    let context = Context {
        week,
        holidays: args.holidays,
        palette,
        today_style: TodayStyle::detect_interactive(palette, args.today_style),
    };
    match tui::run(app, context, self::today) {
        Ok(Exit::Pick(date)) => {
            println!("{}", format_date(date, &args.format).unwrap());
            ExitCode::SUCCESS
        }
        Ok(Exit::Cancel) => ExitCode::SUCCESS,
        Ok(Exit::Interrupt) => ExitCode::from(130),
        Err(error) => {
            eprintln!("rcal: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(feature = "tui"))]
fn interactive(
    _args: &Args,
    _week: locale::Week,
    _layout: Layout,
    _today: NaiveDate,
    _range: std::ops::Range<NaiveDate>,
) -> ExitCode {
    eprintln!("rcal: this build has no interactive mode; rebuild with the `tui` feature");
    ExitCode::FAILURE
}

/// Fill in settings the command line and environment left at their defaults
/// from the config file. Every value in the file is checked, even when the
/// command line overrides it, so mistakes surface early.
fn apply_config(args: &mut Args, matches: &ArgMatches) -> Result<(), config::Error> {
    let Some(config) = config::Config::load()? else {
        return Ok(());
    };
    let unset = |id: &str| {
        matches!(
            matches.value_source(id),
            None | Some(ValueSource::DefaultValue)
        )
    };

    let layout = config.value::<Layout>("layout")?;
    let week_start = config.value("week-start")?;
    let week = config.bool("week")?;
    let holidays = config.value("holidays")?;
    let color = config.value("color")?;
    let theme = config.value("theme")?;
    let background = config.value("background")?;
    let today_style = config.value("today-style")?;
    let format = config.string("format")?;

    if let Some(layout) = layout
        && unset("layout")
        && !(args.ncal || args.classic || args.linear)
    {
        args.layout = layout;
    }
    if let Some(week_start) = week_start
        && unset("week_start")
    {
        args.week_start = Some(week_start);
    }
    if let Some(week) = week
        && unset("week")
        && unset("no_week")
    {
        args.week = week;
    }
    if let Some(holidays) = holidays
        && unset("holidays")
    {
        args.holidays = Some(holidays);
    }
    if let Some(color) = color
        && unset("color")
    {
        args.color = color;
    }
    if let Some(theme) = theme
        && unset("theme")
    {
        args.theme = theme;
    }
    if let Some(background) = background
        && unset("background")
    {
        args.background = background;
    }
    if let Some(today_style) = today_style
        && unset("today_style")
    {
        args.today_style = today_style;
    }
    if let Some(format) = format
        && unset("format")
    {
        args.format = format;
    }
    Ok(())
}

/// The manual page: clap's sections plus the environment and files that
/// `--help` has no room for.
fn man_page(out: &mut dyn io::Write) -> io::Result<()> {
    let man = clap_mangen::Man::new(Args::command());
    man.render_title(out)?;
    man.render_name_section(out)?;
    man.render_synopsis_section(out)?;
    man.render_description_section(out)?;
    man.render_options_section(out)?;
    out.write_all(MAN_EXTRA.as_bytes())?;
    man.render_version_section(out)
}

const MAN_EXTRA: &str = r#".SH ENVIRONMENT
.TP
\fBRCAL_THEME\fR, \fBRCAL_BACKGROUND\fR, \fBRCAL_TODAY_STYLE\fR
Defaults for \fB\-\-theme\fR, \fB\-\-background\fR and \fB\-\-today\-style\fR.
.TP
\fBRCAL_NERD_FONT\fR
Set to 1 when the terminal font is a Nerd Font, to round today's pill.
.TP
\fBRCAL_CONFIG\fR
Read this config file instead; empty to read none.
.TP
\fBNO_COLOR\fR
Disable automatic color.
.TP
\fBLC_ALL\fR, \fBLC_TIME\fR, \fBLANG\fR
Locale for month and weekday names, the first day of the week, the weekend,
red days and default holidays.
.SH FILES
.TP
\fI$XDG_CONFIG_HOME/rcal/config.toml\fR, \fI~/.config/rcal/config.toml\fR
Defaults. Each key is a long option's name, for example
\fBlayout = "ncal"\fR or \fBweek = true\fR. The command line wins over the
environment, which wins over the file.
.SH EXIT STATUS
0 on success, including when \fB\-i\fR is closed with q or Esc; 1 on an
error; 2 on invalid arguments or configuration; 130 when \fB\-i\fR is
interrupted with Ctrl\-C.
.SH SEE ALSO
\fBcal\fR(1), \fBncal\fR(1)
"#;
