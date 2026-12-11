use std::fmt::Write as _;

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

#[derive(Default)]
struct Line {
    text: String,
    width: usize,
}

impl Line {
    fn push(&mut self, text: &str) {
        self.text.push_str(text);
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
            writeln!(output, "\n{TODAY_MARK} Today").unwrap();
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
        line.push(title);
        line
    }

    fn weekday(&self, line: &mut Line, day: Weekday) {
        let label = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"][day.num_days_from_monday() as usize];
        line.push(label);
    }

    fn date_cell(&self, line: &mut Line, date: Option<NaiveDate>, column: usize) {
        if let Some(date) = date {
            let number = date.day().to_string();
            let mark = if date == self.today { TODAY_MARK } else { "" };
            line.pad_to(column + 2 - number.len());
            line.push(&format!("{number}{mark}"));
        }
    }
}
