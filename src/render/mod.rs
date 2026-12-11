mod footer;
mod grid;
mod linear;

use std::fmt::Write as _;
use std::num::NonZeroUsize;
use std::ops::RangeInclusive;

use chrono::{Datelike, Months, NaiveDate};
use clap::ValueEnum;
use unicode_width::UnicodeWidthStr;

use crate::calendar::HolidaySet;
use crate::holidays::Country;
use crate::locale::Week;
use crate::text::Line;
use crate::theme::{Palette, Role, TodayStyle};
use grid::Density;
#[cfg(feature = "tui")]
pub use grid::weekday_label;

const PANEL_GAP: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Layout {
    Classic,
    Ncal,
    Linear,
}

#[derive(Clone)]
pub struct View {
    pub today: NaiveDate,
    pub week: Week,
    pub show_weeks: bool,
    pub layout: Layout,
    pub holidays: Option<Country>,
    pub palette: Palette,
    pub today_style: TodayStyle,
    /// The interactive cursor; `None` for printed calendars.
    pub selected: Option<NaiveDate>,
}

/// Where the output goes, which decides how much room a layout has.
pub struct Target {
    /// Terminal width, or `COLUMNS` when piped.
    pub width: Option<usize>,
    /// Whether stdout is a terminal; piped output never falls back.
    pub terminal: bool,
    /// An explicit number of month panels per row overrides the width.
    pub columns: Option<NonZeroUsize>,
}

impl View {
    pub fn render(
        &self,
        months: RangeInclusive<NaiveDate>,
        full_year: bool,
        target: &Target,
    ) -> String {
        let first = *months.start();
        let end = *months.end() + Months::new(1);
        let holidays = HolidaySet::new(self.holidays, first..end);
        let month_list = linear::months(first, end);

        let mut lines = if let Layout::Linear = self.layout {
            let required = linear::width(linear::columns(&month_list, self));
            match target.width {
                Some(width) if target.terminal && !linear::fits(width, required) => {
                    eprintln!(
                        "rcal: linear layout needs {required} columns; showing the month grid"
                    );
                    let grid = View {
                        layout: Layout::Classic,
                        ..self.clone()
                    };
                    let density = if month_list.len() > 1 {
                        Density::Compact
                    } else {
                        Density::Comfortable
                    };
                    grid.grid(&month_list, full_year, density, target, &holidays)
                }
                _ => linear::render(self, &month_list, first..end, &holidays),
            }
        } else {
            let density = if full_year {
                Density::Compact
            } else {
                Density::Comfortable
            };
            self.grid(&month_list, full_year, density, target, &holidays)
        };

        lines.extend(footer::render(self, first..end, &holidays));
        let mut output = String::new();
        for line in lines {
            writeln!(output, "{}", line.to_ansi(self.palette)).unwrap();
        }
        output
    }

    /// One roomy month panel without its title, for the interactive view.
    #[cfg(feature = "tui")]
    pub fn month_lines(&self, first: NaiveDate, holidays: &HolidaySet) -> Vec<Line> {
        let mut lines = self.month(first, false, Density::Comfortable, holidays);
        lines.remove(0);
        lines
    }

    /// Width of a roomy month panel.
    #[cfg(feature = "tui")]
    pub fn month_width(&self) -> usize {
        self.panel_width(Density::Comfortable)
    }

    /// A whole year as compact month panels, up to three across `width`.
    #[cfg(feature = "tui")]
    pub fn year_lines(&self, year: i32, width: usize, holidays: &HolidaySet) -> Vec<Line> {
        let first = NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
        let months = linear::months(first, first + Months::new(12));
        let target = Target {
            width: Some(width),
            terminal: true,
            columns: None,
        };
        let mut lines = self.grid(&months, true, Density::Compact, &target, holidays);
        lines.drain(..2); // The caller shows the year in its frame.
        lines
    }

    /// A year in the linear layout, or `None` if it needs more than `width`.
    #[cfg(feature = "tui")]
    pub fn linear_lines(&self, year: i32, width: usize) -> Option<Vec<Line>> {
        let first = NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
        let end = first + Months::new(12);
        let months = linear::months(first, end);
        // Only this year's holidays, so the summary counts what is shown.
        let holidays = HolidaySet::new(self.holidays, first..end);
        linear::fits(width, linear::width(linear::columns(&months, self)))
            .then(|| linear::render(self, &months, first..end, &holidays))
    }

    /// Month panels arranged in rows, using the target's width or column override.
    fn grid(
        &self,
        months: &[NaiveDate],
        full_year: bool,
        density: Density,
        target: &Target,
        holidays: &HolidaySet,
    ) -> Vec<Line> {
        let panel_width = self.panel_width(density);
        let stride = panel_width + PANEL_GAP;
        let panels: Vec<_> = months
            .iter()
            .map(|month| self.month(*month, full_year, density, holidays))
            .collect();
        let columns = match (target.columns, target.width) {
            (Some(columns), _) => columns.get().min(months.len()),
            (None, None) => 3.min(months.len()),
            (None, Some(width)) => {
                let fitting = 1 + width.saturating_sub(panel_width) / stride;
                let limit = if full_year { 3 } else { months.len() };
                // A marker can extend past the nominal width of the last panel.
                (2..=fitting.min(limit))
                    .rev()
                    .find(|&columns| {
                        panels.chunks(columns).all(|row| {
                            let offset = (row.len() - 1) * stride;
                            row.last()
                                .unwrap()
                                .iter()
                                .all(|line| offset + line.width <= width)
                        })
                    })
                    .unwrap_or(1)
            }
        };

        let mut lines = Vec::new();
        if full_year {
            let width = columns * stride - PANEL_GAP;
            let year = months[0].year().to_string();
            let mut heading = Line::default();
            heading.pad_to((width - year.width()) / 2);
            heading.push(&year, Role::Title);
            lines.push(heading);
            lines.push(Line::default());
        }

        for (index, row) in panels.chunks(columns).enumerate() {
            if index > 0 {
                lines.push(Line::default());
            }
            let height = row.iter().map(Vec::len).max().unwrap();
            for line_index in 0..height {
                let mut line = Line::default();
                for (column, panel) in row.iter().enumerate() {
                    if let Some(part) = panel.get(line_index) {
                        line.pad_to(column * stride);
                        line.append(part);
                    }
                }
                lines.push(line);
            }
        }
        lines
    }
}
