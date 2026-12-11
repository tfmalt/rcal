use std::fmt::Write as _;
use std::ops::Range;

use chrono::{Datelike, NaiveDate};

use super::View;
use super::grid::{HOLIDAY_MARK, TODAY_HOLIDAY_MARK, date_mark};
use crate::calendar::{Day, HolidaySet};
use crate::text::Line;
use crate::theme::Role;

pub(super) fn render(view: &View, dates: Range<NaiveDate>, holidays: &HolidaySet) -> String {
    let mut output = String::new();
    if dates.contains(&view.today) {
        let day = Day::new(
            view.today,
            view.today.month(),
            view.today,
            &view.week,
            holidays,
        );
        let (mark, role) = date_mark(&day);
        let mut legend = Line::default();
        legend.push(mark, role);
        let meaning = if mark == TODAY_HOLIDAY_MARK {
            "Today and holiday"
        } else {
            "Today"
        };
        writeln!(output, "\n{} {meaning}", legend.to_ansi(view.palette)).unwrap();
    }
    if let Some(country) = view.holidays.filter(|_| !holidays.is_empty()) {
        let mut legend = Line::default();
        legend.push(HOLIDAY_MARK, Role::Holiday);
        writeln!(
            output,
            "\n{} Public holidays · {}",
            legend.to_ansi(view.palette),
            country.name()
        )
        .unwrap();
        let date_format = if dates.start.year() == dates.end.pred_opt().unwrap().year() {
            "%b %d"
        } else {
            "%b %d %Y"
        };
        for (date, name) in holidays.iter() {
            writeln!(output, "  {}  {name}", date.format(date_format)).unwrap();
        }
    }
    output
}
