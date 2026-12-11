mod footer;
mod grid;

use std::fmt::Write as _;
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

const PANEL_GAP: usize = 3;

#[derive(Clone, Copy, ValueEnum)]
pub enum Layout {
    Classic,
    Ncal,
}

pub struct View {
    pub today: NaiveDate,
    pub week: Week,
    pub show_weeks: bool,
    pub layout: Layout,
    pub holidays: Option<Country>,
    pub palette: Palette,
    pub today_style: TodayStyle,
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
        let holidays = HolidaySet::new(self.holidays, first..end);
        let density = if full_year {
            Density::Compact
        } else {
            Density::Comfortable
        };
        let panel_width = self.panel_width(density);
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
        .map(|month| self.month(month, full_year, density, &holidays))
        .collect();

        let mut output = String::new();
        if full_year {
            let width = columns * stride - PANEL_GAP;
            let year = first.year().to_string();
            let mut heading = Line::default();
            heading.pad_to((width - year.width()) / 2);
            heading.push(&year, Role::Title);
            writeln!(output, "{}\n", heading.to_ansi(self.palette)).unwrap();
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
                        line.append(part);
                    }
                }
                writeln!(output, "{}", line.to_ansi(self.palette)).unwrap();
            }
        }

        for line in footer::render(self, first..end, &holidays) {
            writeln!(output, "{}", line.to_ansi(self.palette)).unwrap();
        }
        output
    }
}
