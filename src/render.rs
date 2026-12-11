use std::fmt::Write as _;
use std::io::{self, IsTerminal};

use chrono::{Datelike, Month, NaiveDate, Weekday};
use clap::ValueEnum;
use unicode_width::UnicodeWidthStr;

use crate::locale::Week;

const PANEL_WIDTH: usize = 27;
const PANEL_GAP: usize = 3;
const TODAY_MARK: &str = "◂";

#[derive(Clone, Copy, ValueEnum)]
pub enum Layout {
    Classic,
    Ncal,
}

#[derive(Clone, Copy, ValueEnum)]
pub enum Color {
    Auto,
    Always,
    Never,
}

#[derive(Clone, Copy)]
pub enum Palette {
    Plain,
    Basic,
    Indexed,
    TrueColor,
}

#[derive(Clone, Copy)]
enum Style {
    Plain,
    Heading,
    Weekday,
    Weekend,
    Today,
}

impl Palette {
    pub fn detect(color: Color) -> Self {
        match color {
            Color::Never => Self::Plain,
            Color::Always => Self::TrueColor,
            Color::Auto if io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none() => {
                match supports_color::on(supports_color::Stream::Stdout) {
                    Some(level) if level.has_16m => Self::TrueColor,
                    Some(level) if level.has_256 => Self::Indexed,
                    Some(_) => Self::Basic,
                    None => Self::Plain,
                }
            }
            Color::Auto => Self::Plain,
        }
    }

    fn code(self, style: Style) -> Option<&'static str> {
        let (basic, indexed, rgb) = match style {
            Style::Plain => return None,
            Style::Heading => ("1;34", "1;38;5;33", "1;38;2;67;123;203"),
            Style::Weekday => ("1", "1", "1"),
            Style::Weekend => ("36", "38;5;30", "38;2;34;139;139"),
            Style::Today => (
                "1;7",
                "1;38;5;16;48;5;81",
                "1;38;2;19;27;39;48;2;112;215;239",
            ),
        };
        match self {
            Self::Plain => None,
            Self::Basic => Some(basic),
            Self::Indexed => Some(indexed),
            Self::TrueColor => Some(rgb),
        }
    }
}

// Measure only the visible text so ANSI escapes don't affect centering or columns.
#[derive(Default)]
struct Line {
    text: String,
    width: usize,
}

impl Line {
    fn push(&mut self, text: &str, palette: Palette, style: Style) {
        if let Some(code) = palette.code(style) {
            write!(self.text, "\x1b[{code}m{text}\x1b[0m").unwrap();
        } else {
            self.text.push_str(text);
        }
        self.width += text.width();
    }

    fn pad_to(&mut self, width: usize) {
        let padding = width.saturating_sub(self.width);
        self.text.extend(std::iter::repeat_n(' ', padding));
        self.width += padding;
    }
}

pub struct View {
    pub today: NaiveDate,
    pub week: Week,
    pub layout: Layout,
    pub palette: Palette,
}

impl View {
    pub fn render(&self, year: i32, month: Option<u32>, width: Option<usize>) -> String {
        let columns = if month.is_some() {
            1
        } else {
            ((width.unwrap_or(96) + PANEL_GAP) / (PANEL_WIDTH + PANEL_GAP)).clamp(1, 3)
        };
        let months = month.map_or(1..=12, |month| month..=month);
        let panels: Vec<_> = months
            .map(|number| self.month(year, number, month.is_some()))
            .collect();

        let mut output = String::new();
        if month.is_none() {
            let width = columns * (PANEL_WIDTH + PANEL_GAP) - PANEL_GAP;
            let heading = self.heading(&year.to_string(), width);
            writeln!(output, "{}\n", heading.text).unwrap();
        }

        for (index, row) in panels.chunks(columns).enumerate() {
            if index > 0 {
                output.push('\n');
            }
            let height = row.iter().map(Vec::len).max().unwrap();
            for line_index in 0..height {
                let mut line = Line::default();
                for (column, panel) in row.iter().enumerate() {
                    if let Some(part) = panel.get(line_index) {
                        line.pad_to(column * (PANEL_WIDTH + PANEL_GAP));
                        line.text.push_str(&part.text);
                        line.width += part.width;
                    }
                }
                writeln!(output, "{}", line.text.trim_end()).unwrap();
            }
        }

        let shows_today =
            year == self.today.year() && month.is_none_or(|month| month == self.today.month());
        if shows_today {
            let mut legend = Line::default();
            legend.push(TODAY_MARK, self.palette, Style::Today);
            writeln!(output, "\n{} Today", legend.text).unwrap();
        }
        output
    }

    fn month(&self, year: i32, month: u32, show_year: bool) -> Vec<Line> {
        let name = Month::try_from(month as u8).unwrap().name();
        let title = if show_year {
            format!("{name} {year}")
        } else {
            name.to_owned()
        };
        let mut lines = vec![self.heading(&title, PANEL_WIDTH)];

        let first = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
        let offset = first.weekday().days_since(self.week.days[0]) as usize;
        let mut cells = [None; 42];
        let mut used = offset;
        for date in first.iter_days().take_while(|date| date.month() == month) {
            cells[used] = Some(date);
            used += 1;
        }
        let weeks = cells[..used.div_ceil(7) * 7].chunks_exact(7);

        match self.layout {
            Layout::Classic => {
                let mut headings = Line::default();
                for (index, day) in self.week.days.into_iter().enumerate() {
                    headings.pad_to(index * 4);
                    self.weekday(&mut headings, day);
                }
                lines.push(headings);
                for week in weeks {
                    let mut line = Line::default();
                    for (column, date) in week.iter().enumerate() {
                        self.date_cell(&mut line, *date, column * 4);
                    }
                    lines.push(line);
                }
            }
            Layout::Ncal => {
                for (index, day) in self.week.days.into_iter().enumerate() {
                    let mut line = Line::default();
                    self.weekday(&mut line, day);
                    for (column, week) in weeks.clone().enumerate() {
                        self.date_cell(&mut line, week[index], 4 + column * 4);
                    }
                    lines.push(line);
                }
            }
        }
        lines
    }

    fn heading(&self, title: &str, width: usize) -> Line {
        let mut line = Line::default();
        line.pad_to((width - title.width()) / 2);
        line.push(title, self.palette, Style::Heading);
        line
    }

    fn weekday(&self, line: &mut Line, day: Weekday) {
        let style = if self.week.is_weekend(day) {
            Style::Weekend
        } else {
            Style::Weekday
        };
        let label = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"][day.num_days_from_monday() as usize];
        line.push(label, self.palette, style);
    }

    fn date_cell(&self, line: &mut Line, date: Option<NaiveDate>, column: usize) {
        if let Some(date) = date {
            let number = date.day().to_string();
            let (mark, style) = self.date_mark(date);
            line.pad_to(column + 2 - number.len());
            line.push(&format!("{number}{mark}"), self.palette, style);
        }
    }

    fn date_mark(&self, date: NaiveDate) -> (&'static str, Style) {
        if date == self.today {
            (TODAY_MARK, Style::Today)
        } else if self.week.is_weekend(date.weekday()) {
            ("", Style::Weekend)
        } else {
            ("", Style::Plain)
        }
    }
}
