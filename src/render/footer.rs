use std::ops::Range;

use chrono::{Datelike, NaiveDate};

use super::View;
use super::grid::weekday_label;
use crate::calendar::HolidaySet;
use crate::text::Line;
use crate::theme::{Role, TodayStyle};

/// Upcoming holidays within this many days get a relative time.
const RELATIVE_DAYS: i64 = 60;

pub(super) fn render(view: &View, dates: Range<NaiveDate>, holidays: &HolidaySet) -> Vec<Line> {
    let mut lines = Vec::new();
    let Some(country) = view.holidays.filter(|_| !holidays.is_empty()) else {
        return lines;
    };
    lines.push(Line::default());
    let mut heading = Line::default();
    heading.pad_to(1);
    heading.push("Holidays", Role::Title);
    heading.push(&format!(" · {}", country.name()), Role::Dim);
    if view.today_style == TodayStyle::Bracket {
        heading.push(" (marked *)", Role::Plain);
    }
    lines.push(heading);

    let spans_years = dates.start.year() != dates.end.pred_opt().unwrap().year();
    let name_width = holidays
        .iter()
        .map(|(_, name)| name.chars().count())
        .max()
        .unwrap();
    for (date, name) in holidays.iter() {
        let mut line = Line::default();
        let mut label = format!(
            "{} {:>2} {}",
            weekday_label(date.weekday()),
            date.day(),
            date.format("%b")
        );
        if spans_years {
            label += &format!(" {}", date.year());
        }
        line.pad_to(1);
        line.push(&label, Role::RedLabel);
        line.push("  ", Role::Plain);
        line.push(name, Role::Plain);
        if let Some(relative) = relative(date, view.today) {
            line.push(
                &" ".repeat(name_width - name.chars().count() + 2),
                Role::Plain,
            );
            line.push(&relative, Role::Dim);
        }
        lines.push(line);
    }
    lines
}

fn relative(date: NaiveDate, today: NaiveDate) -> Option<String> {
    match (date - today).num_days() {
        0 => Some("today".into()),
        1 => Some("tomorrow".into()),
        days @ 2..=RELATIVE_DAYS => Some(format!("in {days} days")),
        _ => None,
    }
}
