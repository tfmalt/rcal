use chrono::{Datelike, Month, NaiveDate, Weekday};

use super::{Layout, View, heading};
use crate::calendar::{Day, HolidaySet, MonthGrid};
use crate::text::Line;
use crate::theme::Role;

const CELL_WIDTH: usize = 4;
const DIVIDER_COLUMN: usize = 3;
const ROW_HEADER_WIDTH: usize = DIVIDER_COLUMN + 3;
pub const TODAY_MARK: &str = "◂";
pub const HOLIDAY_MARK: &str = "◦";
pub const TODAY_HOLIDAY_MARK: &str = "⟐";

impl View {
    pub(super) fn month(
        &self,
        first: NaiveDate,
        show_year: bool,
        holidays: &HolidaySet,
    ) -> Vec<Line> {
        let name = Month::try_from(first.month() as u8).unwrap().name();
        let title = if show_year {
            format!("{name} {}", first.year())
        } else {
            name.to_owned()
        };
        let date_start = self.date_column_start();
        let mut lines = vec![heading(&title, self.panel_width())];
        let grid = MonthGrid::new(first, self.today, &self.week, holidays);
        let week_number = |row: usize| format!("{:02}", grid.iso_week(row, &self.week));

        match self.layout {
            Layout::Classic => {
                let mut headings = Line::default();
                if self.show_weeks {
                    headings.push("Wk", Role::WeekNumber);
                    vertical_divider(&mut headings);
                }
                for (index, day) in self.week.days.into_iter().enumerate() {
                    headings.pad_to(date_start + index * CELL_WIDTH);
                    self.weekday(&mut headings, day);
                }
                lines.push(headings);
                lines.push(horizontal_divider(self.panel_width(), self.show_weeks));
                for (row, week) in grid.weeks.iter().enumerate() {
                    let mut line = Line::default();
                    if self.show_weeks {
                        line.push(&week_number(row), Role::WeekNumber);
                        vertical_divider(&mut line);
                    }
                    for (column, day) in week.iter().enumerate() {
                        date_cell(&mut line, day, date_start + column * CELL_WIDTH);
                    }
                    lines.push(line);
                }
            }
            Layout::Ncal => {
                if self.show_weeks {
                    let mut headings = Line::default();
                    headings.push("Wk", Role::WeekNumber);
                    vertical_divider(&mut headings);
                    for column in 0..grid.weeks.len() {
                        headings.pad_to(date_start + column * CELL_WIDTH);
                        headings.push(&week_number(column), Role::WeekNumber);
                    }
                    lines.push(headings);
                    let grid_width = date_start + grid.weeks.len() * CELL_WIDTH - 1;
                    lines.push(horizontal_divider(grid_width, true));
                }
                for (index, day) in self.week.days.into_iter().enumerate() {
                    let mut line = Line::default();
                    self.weekday(&mut line, day);
                    vertical_divider(&mut line);
                    for (column, week) in grid.weeks.iter().enumerate() {
                        date_cell(&mut line, &week[index], date_start + column * CELL_WIDTH);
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

    pub(super) fn panel_width(&self) -> usize {
        let max_date_columns = match self.layout {
            Layout::Classic => 7,
            Layout::Ncal => 6,
        };
        self.date_column_start() + max_date_columns * CELL_WIDTH - 1
    }

    fn weekday(&self, line: &mut Line, day: Weekday) {
        let role = if self.week.is_weekend(day) {
            Role::WeekendLabel
        } else {
            Role::WeekdayLabel
        };
        line.push(weekday_label(day), role);
    }
}

pub fn weekday_label(day: Weekday) -> &'static str {
    ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"][day.num_days_from_monday() as usize]
}

fn vertical_divider(line: &mut Line) {
    line.pad_to(DIVIDER_COLUMN);
    line.push("│", Role::Divider);
}

fn horizontal_divider(width: usize, crosses_vertical: bool) -> Line {
    let rule = if crosses_vertical {
        let left = "─".repeat(DIVIDER_COLUMN);
        let right = "─".repeat(width - DIVIDER_COLUMN - 1);
        format!("{left}┼{right}")
    } else {
        "─".repeat(width)
    };
    let mut line = Line::default();
    line.push(&rule, Role::Divider);
    line
}

fn date_cell(line: &mut Line, day: &Day, column: usize) {
    if !day.in_month {
        return;
    }
    let number = day.date.day().to_string();
    let (mark, role) = date_mark(day);
    line.pad_to(column + 2 - number.len());
    line.push(&format!("{number}{mark}"), role);
}

pub fn date_mark(day: &Day) -> (&'static str, Role) {
    match (day.today, day.holiday) {
        (true, true) => (TODAY_HOLIDAY_MARK, Role::TodayHoliday),
        (true, false) => (TODAY_MARK, Role::Today),
        (false, true) => (HOLIDAY_MARK, Role::Holiday),
        (false, false) if day.weekend => ("", Role::Weekend),
        (false, false) => ("", Role::Plain),
    }
}
