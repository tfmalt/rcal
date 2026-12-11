use chrono::{Datelike, Month, NaiveDate, Weekday};

use super::{Layout, View};
use crate::calendar::{Day, HolidaySet, MonthGrid};
use crate::text::Line;
use crate::theme::{Role, TodayStyle};

/// Column spacing for a day: one month uses roomy cells, the year view compact ones.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Density {
    Comfortable,
    Compact,
}

impl Density {
    pub fn cell_width(self) -> usize {
        match self {
            Self::Comfortable => 4,
            Self::Compact => 3,
        }
    }
}

/// Where the first day number starts when a row has a label before it
/// (`49` or `Mo`, a space, then the left gap of the first cell).
const LABELLED_START: usize = 4;

impl View {
    /// One month panel. `in_year` drops the year from the title and the
    /// today summary, which the year heading already covers.
    pub(super) fn month(
        &self,
        first: NaiveDate,
        in_year: bool,
        density: Density,
        holidays: &HolidaySet,
    ) -> Vec<Line> {
        let cw = density.cell_width();
        let start = self.date_start();
        let width = self.panel_width(density);
        let grid = MonthGrid::new(first, self.today, &self.week, holidays).select(self.selected);
        let week_number = |row: usize| grid.iso_week(row, &self.week);
        let current_week = |row: usize| grid.weeks[row].iter().any(|day| day.today && day.in_month);
        let mut lines = vec![self.title(first, in_year, width, &grid)];

        match self.layout {
            Layout::Classic | Layout::Linear => {
                let mut headings = Line::default();
                for (index, day) in self.week.days.into_iter().enumerate() {
                    headings.pad_to(start + index * cw);
                    self.weekday(&mut headings, day);
                }
                lines.push(headings);
                for (row, week) in grid.weeks.iter().enumerate() {
                    let mut line = Line::default();
                    if self.show_weeks {
                        week_label(&mut line, week_number(row), current_week(row));
                    }
                    for (column, day) in week.iter().enumerate() {
                        self.cell(&mut line, day, start + column * cw);
                    }
                    lines.push(line);
                }
            }
            Layout::Ncal => {
                if self.show_weeks {
                    let mut numbers = Line::default();
                    for row in 0..grid.weeks.len() {
                        numbers.pad_to(start + row * cw);
                        let role = if current_week(row) {
                            Role::CurrentWeek
                        } else {
                            Role::WeekNumber
                        };
                        numbers.push(&format!("{:>2}", week_number(row)), role);
                    }
                    lines.push(numbers);
                }
                for (index, day) in self.week.days.into_iter().enumerate() {
                    let mut line = Line::default();
                    self.weekday(&mut line, day);
                    for (column, week) in grid.weeks.iter().enumerate() {
                        self.cell(&mut line, &week[index], start + column * cw);
                    }
                    lines.push(line);
                }
            }
        }
        lines
    }

    fn title(&self, first: NaiveDate, in_year: bool, width: usize, grid: &MonthGrid) -> Line {
        let name = Month::try_from(first.month() as u8).unwrap().name();
        let mut line = Line::default();
        line.pad_to(self.title_start());
        if in_year {
            line.push(name, Role::MonthName);
            return line;
        }
        line.push(&format!("{name} {}", first.year()), Role::Title);

        let today = grid.weeks.iter().enumerate().find_map(|(row, week)| {
            week.iter()
                .find(|day| day.today && day.in_month)
                .map(|_| row)
        });
        if let Some(row) = today {
            let day = self.today.format("%a %-d").to_string();
            let week = format!("W{} · {day}", grid.iso_week(row, &self.week));
            let candidates = if self.show_weeks {
                vec![week, day]
            } else {
                vec![day]
            };
            // Keep at least two spaces after the title; drop the week if it won't fit.
            if let Some(summary) = candidates
                .into_iter()
                .find(|summary| line.width + 2 + summary.chars().count() <= width)
            {
                line.pad_to(width - summary.chars().count());
                line.push(&summary, Role::Dim);
            }
        }
        line
    }

    /// Column of the first day number in every row.
    fn date_start(&self) -> usize {
        if self.show_weeks || matches!(self.layout, Layout::Ncal) {
            LABELLED_START
        } else {
            1
        }
    }

    fn title_start(&self) -> usize {
        if self.date_start() == LABELLED_START {
            0
        } else {
            1
        }
    }

    pub(super) fn panel_width(&self, density: Density) -> usize {
        let columns = match self.layout {
            Layout::Classic | Layout::Linear => 7,
            Layout::Ncal => 6,
        };
        self.date_start() + (columns - 1) * density.cell_width() + 2
    }

    fn weekday(&self, line: &mut Line, day: Weekday) {
        line.push(weekday_label(day), self.weekday_role(day));
    }

    pub(super) fn weekday_role(&self, day: Weekday) -> Role {
        if self.week.tone(day) == crate::locale::DayTone::Red {
            Role::RedLabel
        } else if self.week.is_weekend(day) {
            Role::WeekendLabel
        } else {
            Role::WeekdayLabel
        }
    }

    fn cell(&self, line: &mut Line, day: &Day, at: usize) {
        let adjacent = !matches!(self.today_style, TodayStyle::Bracket);
        cell(line, day, at, self.today_style, adjacent);
    }
}

fn week_label(line: &mut Line, number: u32, current: bool) {
    let role = if current {
        Role::CurrentWeek
    } else {
        Role::WeekNumber
    };
    line.push(&format!("{number:>2}"), role);
}

pub fn weekday_label(day: Weekday) -> &'static str {
    ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"][day.num_days_from_monday() as usize]
}

/// The role a day's number gets outside of today's marker.
pub fn day_role(day: &Day) -> Role {
    if !day.in_month {
        Role::Adjacent
    } else if day.holiday {
        Role::Holiday
    } else if day.red {
        Role::RedDay
    } else if day.weekend {
        Role::Weekend
    } else {
        Role::Plain
    }
}

/// Draw a day whose two-column number starts at `at`. Markers only use the
/// gap columns at `at - 1` and `at + 2`, so numbers never move.
pub fn cell(line: &mut Line, day: &Day, at: usize, style: TodayStyle, show_adjacent: bool) {
    if !day.in_month && !show_adjacent {
        return;
    }
    let number = day.date.day().to_string();
    if day.selected {
        // The cursor frames the number; today keeps its own colors inside.
        let role = match (day.today, day.holiday) {
            (true, true) => Role::TodayHoliday,
            (true, false) => Role::Today,
            (false, _) => Role::Cursor,
        };
        gap(line, at - 1, " ", Role::Cursor);
        line.pad_to(at);
        line.push(&format!("{number:>2}"), role);
        gap(line, at + 2, " ", Role::Cursor);
        return;
    }
    if day.today && day.in_month {
        let number_role = if day.holiday {
            Role::TodayHoliday
        } else {
            Role::Today
        };
        let (open, close, cap_role) = match style {
            TodayStyle::Pill | TodayStyle::Round => {
                let (open, close) = style.caps().unwrap();
                (open, close, Role::TodayCap)
            }
            TodayStyle::Block => (" ", " ", number_role),
            TodayStyle::Bracket if day.holiday => ("{", "}", Role::Plain),
            TodayStyle::Bracket => ("[", "]", Role::Plain),
        };
        // Today outranks the previous holiday's `*` in a shared compact gap.
        if line.width == at && style == TodayStyle::Bracket {
            line.retract("*");
        }
        gap(line, at - 1, open, cap_role);
        line.pad_to(at);
        line.push(&format!("{number:>2}"), number_role);
        gap(line, at + 2, close, cap_role);
        return;
    }
    line.pad_to(at + 2 - number.len());
    line.push(&number, day_role(day));
    if day.holiday && day.in_month && style == TodayStyle::Bracket {
        gap(line, at + 2, "*", Role::Plain);
    }
}

/// Write into a gap column unless a neighbouring marker already took it.
fn gap(line: &mut Line, column: usize, text: &str, role: Role) {
    if line.width <= column {
        line.pad_to(column);
        line.push(text, role);
    }
}
