use std::fmt::Write as _;
use std::io::{self, IsTerminal};
use std::ops::RangeInclusive;

use chrono::{Datelike, Days, Month, Months, NaiveDate, Weekday};
use clap::ValueEnum;
use unicode_width::UnicodeWidthStr;

use crate::holidays::{Country, Holiday};
use crate::locale::Week;

const PANEL_GAP: usize = 3;
const CELL_WIDTH: usize = 4;
const DIVIDER_COLUMN: usize = 3;
const ROW_HEADER_WIDTH: usize = DIVIDER_COLUMN + 3;
const TODAY_MARK: &str = "◂";
const HOLIDAY_MARK: &str = "◦";
const TODAY_HOLIDAY_MARK: &str = "⟐";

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
    Theme,
    TrueColor,
}

#[derive(Clone, Copy)]
enum Style {
    Plain,
    Title,
    Heading,
    Divider,
    WeekNumber,
    WeekendHeading,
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

    fn code(self, style: Style) -> Option<&'static str> {
        // Standard ANSI color slots use the terminal's configured palette.
        let (theme, rgb) = match style {
            Style::Plain => return None,
            Style::Title => ("1;32", "1;38;2;55;153;91"),
            Style::Heading => ("1;34", "1;38;2;67;123;203"),
            Style::Divider => ("2", "2"),
            Style::WeekNumber => ("1;33", "1;38;2;173;110;25"),
            Style::WeekendHeading => ("1;36", "1;38;2;34;139;139"),
            Style::Weekend => ("36", "38;2;34;139;139"),
            Style::Today => ("1;100", "1;38;2;245;245;245;48;2;72;72;72"),
            Style::Holiday => ("30;106", "38;2;19;39;45;48;2;64;204;219"),
            Style::TodayHoliday => ("1;96;100", "1;38;2;64;204;219;48;2;72;72;72"),
        };
        match self {
            Self::Plain => None,
            Self::Theme => Some(theme),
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
    pub show_weeks: bool,
    pub layout: Layout,
    pub holidays: Option<Country>,
    pub palette: Palette,
}

impl View {
    pub fn render(
        &self,
        months: RangeInclusive<NaiveDate>,
        full_year: bool,
        width: Option<usize>,
    ) -> String {
        let first = *months.start();
        let last = *months.end();
        let end = last + Months::new(1);
        let holidays = self.holidays.map_or_else(Vec::new, |country| {
            (first.year()..=last.year())
                .flat_map(|year| country.holidays(year))
                .filter(|holiday| (first..end).contains(&holiday.date))
                .collect()
        });
        let panel_width = self.panel_width();
        let stride = panel_width + PANEL_GAP;
        let columns = if first == last {
            1
        } else {
            width.map_or(3, |width| ((width + PANEL_GAP) / stride).clamp(1, 3))
        };
        let panels: Vec<_> = std::iter::successors(Some(first), |month| {
            month.checked_add_months(Months::new(1))
        })
        .take_while(|month| *month < end)
        .map(|month| {
            let next = month + Months::new(1);
            let first_holiday = holidays.partition_point(|holiday| holiday.date < month);
            let next_holiday = holidays.partition_point(|holiday| holiday.date < next);
            self.month(month, !full_year, &holidays[first_holiday..next_holiday])
        })
        .collect();

        let mut output = String::new();
        if full_year {
            let width = columns * stride - PANEL_GAP;
            let heading = self.heading(&first.year().to_string(), width);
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
                        line.pad_to(column * stride);
                        line.text.push_str(&part.text);
                        line.width += part.width;
                    }
                }
                writeln!(output, "{}", line.text.trim_end()).unwrap();
            }
        }

        if (first..end).contains(&self.today) {
            let (mark, style) = self.date_mark(self.today, &holidays);
            let mut legend = Line::default();
            legend.push(mark, self.palette, style);
            let meaning = if mark == TODAY_HOLIDAY_MARK {
                "Today and holiday"
            } else {
                "Today"
            };
            writeln!(output, "\n{} {meaning}", legend.text).unwrap();
        }
        if let Some(country) = self.holidays.filter(|_| !holidays.is_empty()) {
            let mut legend = Line::default();
            legend.push(HOLIDAY_MARK, self.palette, Style::Holiday);
            writeln!(
                output,
                "\n{} Public holidays · {}",
                legend.text,
                country.name()
            )
            .unwrap();
            let date_format = if first.year() == last.year() {
                "%b %d"
            } else {
                "%b %d %Y"
            };
            for holiday in holidays {
                writeln!(
                    output,
                    "  {}  {}",
                    holiday.date.format(date_format),
                    holiday.name
                )
                .unwrap();
            }
        }
        output
    }

    fn month(&self, first: NaiveDate, show_year: bool, holidays: &[Holiday]) -> Vec<Line> {
        let month = first.month();
        let name = Month::try_from(month as u8).unwrap().name();
        let title = if show_year {
            format!("{name} {}", first.year())
        } else {
            name.to_owned()
        };
        let date_start = self.date_column_start();
        let mut lines = vec![self.heading(&title, self.panel_width())];

        let offset = first.weekday().days_since(self.week.days[0]) as usize;
        let mut cells = [None; 42];
        let mut used = offset;
        for date in first.iter_days().take_while(|date| date.month() == month) {
            cells[used] = Some(date);
            used += 1;
        }
        let weeks = cells[..used.div_ceil(7) * 7].chunks_exact(7);
        // For any start day, assign the ISO week containing the row's or column's Thursday.
        let first_thursday = first - Days::new(offset as u64)
            + Days::new(u64::from(Weekday::Thu.days_since(self.week.days[0])));
        let week_number = |index: usize| {
            let thursday = first_thursday + Days::new(index as u64 * 7);
            format!("{:02}", thursday.iso_week().week())
        };

        match self.layout {
            Layout::Classic => {
                let mut headings = Line::default();
                if self.show_weeks {
                    headings.push("Wk", self.palette, Style::WeekNumber);
                    self.vertical_divider(&mut headings);
                }
                for (index, day) in self.week.days.into_iter().enumerate() {
                    headings.pad_to(date_start + index * CELL_WIDTH);
                    self.weekday(&mut headings, day);
                }
                lines.push(headings);
                lines.push(self.horizontal_divider(self.panel_width(), self.show_weeks));
                for (index, week) in weeks.enumerate() {
                    let mut line = Line::default();
                    if self.show_weeks {
                        line.push(&week_number(index), self.palette, Style::WeekNumber);
                        self.vertical_divider(&mut line);
                    }
                    for (column, date) in week.iter().enumerate() {
                        let start = date_start + column * CELL_WIDTH;
                        self.date_cell(&mut line, *date, start, holidays);
                    }
                    lines.push(line);
                }
            }
            Layout::Ncal => {
                if self.show_weeks {
                    let mut headings = Line::default();
                    headings.push("Wk", self.palette, Style::WeekNumber);
                    self.vertical_divider(&mut headings);
                    for column in 0..weeks.len() {
                        headings.pad_to(date_start + column * CELL_WIDTH);
                        headings.push(&week_number(column), self.palette, Style::WeekNumber);
                    }
                    lines.push(headings);
                    let grid_width = date_start + weeks.len() * CELL_WIDTH - 1;
                    lines.push(self.horizontal_divider(grid_width, true));
                }
                for (index, day) in self.week.days.into_iter().enumerate() {
                    let mut line = Line::default();
                    self.weekday(&mut line, day);
                    self.vertical_divider(&mut line);
                    for (column, week) in weeks.clone().enumerate() {
                        let start = date_start + column * CELL_WIDTH;
                        self.date_cell(&mut line, week[index], start, holidays);
                    }
                    lines.push(line);
                }
            }
        }
        lines
    }

    fn date_column_start(&self) -> usize {
        if self.show_weeks || matches!(self.layout, Layout::Ncal) {
            ROW_HEADER_WIDTH
        } else {
            0
        }
    }

    fn panel_width(&self) -> usize {
        let max_date_columns = match self.layout {
            Layout::Classic => 7,
            Layout::Ncal => 6,
        };
        self.date_column_start() + max_date_columns * CELL_WIDTH - 1
    }

    fn vertical_divider(&self, line: &mut Line) {
        line.pad_to(DIVIDER_COLUMN);
        line.push("│", self.palette, Style::Divider);
    }

    fn horizontal_divider(&self, width: usize, crosses_vertical: bool) -> Line {
        let rule = if crosses_vertical {
            let left = "─".repeat(DIVIDER_COLUMN);
            let right = "─".repeat(width - DIVIDER_COLUMN - 1);
            format!("{left}┼{right}")
        } else {
            "─".repeat(width)
        };
        let mut line = Line::default();
        line.push(&rule, self.palette, Style::Divider);
        line
    }

    fn heading(&self, title: &str, width: usize) -> Line {
        let mut line = Line::default();
        line.pad_to((width - title.width()) / 2);
        line.push(title, self.palette, Style::Title);
        line
    }

    fn weekday(&self, line: &mut Line, day: Weekday) {
        let style = if self.week.is_weekend(day) {
            Style::WeekendHeading
        } else {
            Style::Heading
        };
        let label = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"][day.num_days_from_monday() as usize];
        line.push(label, self.palette, style);
    }

    fn date_cell(
        &self,
        line: &mut Line,
        date: Option<NaiveDate>,
        column: usize,
        holidays: &[Holiday],
    ) {
        if let Some(date) = date {
            let number = date.day().to_string();
            let (mark, style) = self.date_mark(date, holidays);
            line.pad_to(column + 2 - number.len());
            line.push(&format!("{number}{mark}"), self.palette, style);
        }
    }

    fn date_mark(&self, date: NaiveDate, holidays: &[Holiday]) -> (&'static str, Style) {
        let is_holiday = holidays.iter().any(|holiday| holiday.date == date);
        match (date == self.today, is_holiday) {
            (true, true) => (TODAY_HOLIDAY_MARK, Style::TodayHoliday),
            (true, false) => (TODAY_MARK, Style::Today),
            (false, true) => (HOLIDAY_MARK, Style::Holiday),
            (false, false) if self.week.is_weekend(date.weekday()) => ("", Style::Weekend),
            (false, false) => ("", Style::Plain),
        }
    }
}
