//! A wall-planner view: one row per month on a shared weekday axis.

use std::ops::Range;

use chrono::{Datelike, Month, Months, NaiveDate};

use super::View;
use super::grid::{day_role, weekday_label};
use crate::calendar::{Day, HolidaySet};
use crate::text::Line;
use crate::theme::{Palette, Role, TodayStyle};

/// Columns before the first day cell: ` Jan  `.
const LABEL_WIDTH: usize = 6;
const CELL_WIDTH: usize = 3;

/// Day columns needed so every month in the range fits on the weekday axis.
pub fn columns(months: &[NaiveDate], view: &View) -> usize {
    months
        .iter()
        .map(|first| offset(*first, view) + days_in_month(*first))
        .max()
        .unwrap_or(0)
}

/// Total width of the layout, including the right cap of today's pill.
pub fn width(columns: usize) -> usize {
    LABEL_WIDTH + columns * CELL_WIDTH + 1
}

/// Whether the linear layout fits a terminal of `available` columns.
pub fn fits(available: usize, required: usize) -> bool {
    available >= required
}

fn offset(first: NaiveDate, view: &View) -> usize {
    first.weekday().days_since(view.week.days[0]) as usize
}

fn days_in_month(first: NaiveDate) -> usize {
    first
        .iter_days()
        .take_while(|date| date.month() == first.month())
        .count()
}

pub fn render(
    view: &View,
    months: &[NaiveDate],
    dates: Range<NaiveDate>,
    holidays: &HolidaySet,
) -> Vec<Line> {
    let columns = columns(months, view);
    let spans_years = dates.start.year() != dates.end.pred_opt().unwrap().year();
    let mut lines = vec![header(view, columns, months[0].year())];

    for (index, first) in months.iter().enumerate() {
        if spans_years && index > 0 && first.month() == 1 {
            let mut year = Line::default();
            year.pad_to(1);
            year.push(&first.year().to_string(), Role::Title);
            lines.push(year);
        }
        lines.push(month_row(view, *first, columns, holidays));
    }

    let mut legend = legend(view, dates.clone(), holidays);
    if !legend.is_empty() {
        lines.push(Line::default());
        lines.append(&mut legend);
    }
    lines
}

fn band(view: &View, column: usize) -> bool {
    view.week.is_weekend(view.week.days[column % 7])
}

fn header(view: &View, columns: usize, year: i32) -> Line {
    let mut line = Line::default();
    line.pad_to(1);
    line.push(&year.to_string(), Role::Title);
    line.pad_to(LABEL_WIDTH);
    for column in 0..columns {
        let day = view.week.days[column % 7];
        let banded = band(view, column);
        line.push_span(" ", Role::Plain, banded);
        line.push_span(weekday_label(day), view.weekday_role(day), banded);
    }
    line
}

fn month_row(view: &View, first: NaiveDate, columns: usize, holidays: &HolidaySet) -> Line {
    let current = view.today.year() == first.year() && view.today.month() == first.month();
    let name = &Month::try_from(first.month() as u8).unwrap().name()[..3];
    let mut line = Line::default();
    line.pad_to(1);
    line.push(
        name,
        if current {
            Role::CurrentWeek
        } else {
            Role::Dim
        },
    );
    line.pad_to(LABEL_WIDTH);

    let offset = offset(first, view);
    let days = days_in_month(first);
    let day_at = |column: usize| {
        (offset..offset + days).contains(&column).then(|| {
            let date = first + chrono::Days::new((column - offset) as u64);
            let mut day = Day::new(date, first.month(), view.today, &view.week, holidays);
            day.selected = view.selected == Some(date);
            day
        })
    };
    let plain = view.today_style == TodayStyle::Bracket;

    let mut previous: Option<Day> = None;
    for column in 0..=columns {
        let day = (column < columns).then(|| day_at(column)).flatten();
        let banded = column < columns && band(view, column);
        // The gap column before each number doubles as the previous cell's
        // right gap. Today's opening marker outranks a closing one or a `*`.
        match (&day, &previous) {
            (Some(day), _) if day.today || day.selected => {
                let (left, _) = markers(view.today_style, day);
                line.push_span(left, cap_role(view, day), banded);
            }
            (_, Some(prev)) if prev.today || prev.selected => {
                let (_, right) = markers(view.today_style, prev);
                line.push_span(right, cap_role(view, prev), banded);
            }
            (_, Some(prev)) if plain && prev.holiday => line.push_span("*", Role::Plain, banded),
            _ if column < columns => line.push_span(" ", Role::Plain, banded),
            _ => {}
        }
        if column == columns {
            break;
        }
        match &day {
            Some(day) if day.selected && !day.today => {
                line.push_span(&format!("{:>2}", day.date.day()), Role::Cursor, banded);
            }
            Some(day) if day.today => {
                let role = if day.holiday {
                    Role::TodayHoliday
                } else {
                    Role::Today
                };
                line.push_span(&format!("{:>2}", day.date.day()), role, banded);
            }
            Some(day) => {
                let role = if day.past && !day.holiday {
                    Role::Past
                } else {
                    day_role(day)
                };
                line.push_span(&format!("{:>2}", day.date.day()), role, banded);
            }
            None => line.push_span("  ", Role::Plain, banded),
        }
        previous = day;
    }
    line
}

fn markers(style: TodayStyle, day: &Day) -> (&'static str, &'static str) {
    if day.selected {
        return (" ", " ");
    }
    match style {
        TodayStyle::Pill => ("▐", "▌"),
        TodayStyle::Block => (" ", " "),
        TodayStyle::Bracket if day.holiday => ("{", "}"),
        TodayStyle::Bracket => ("[", "]"),
    }
}

fn cap_role(view: &View, day: &Day) -> Role {
    if day.selected {
        return Role::Cursor;
    }
    match view.today_style {
        TodayStyle::Pill => Role::TodayCap,
        TodayStyle::Block if day.holiday => Role::TodayHoliday,
        TodayStyle::Block => Role::Today,
        TodayStyle::Bracket => Role::Plain,
    }
}

/// A key drawn with the real styles (color only), then counts that matter.
fn legend(view: &View, dates: Range<NaiveDate>, holidays: &HolidaySet) -> Vec<Line> {
    let today_in_view = dates.contains(&view.today);
    let mut line = Line::default();
    if !matches!(view.palette, Palette::Plain) {
        line.pad_to(1);
        if today_in_view {
            let day = Day::new(
                view.today,
                view.today.month(),
                view.today,
                &view.week,
                holidays,
            );
            let (left, right) = match view.today_style {
                TodayStyle::Pill => ("▐", "▌"),
                _ => (" ", " "),
            };
            line.push(left, cap_role(view, &day));
            line.push(&format!("{:>2}", view.today.day()), Role::Today);
            line.push(right, cap_role(view, &day));
            line.push(" today   ", Role::Dim);
        }
        if let Some((date, _)) = holidays.iter().next() {
            line.push(&date.day().to_string(), Role::Holiday);
            line.push(" holiday   ", Role::Dim);
        }
        if dates.start < view.today {
            line.push(&(dates.start.day()).to_string(), Role::Past);
            line.push(" past   ", Role::Dim);
        }
        if view.palette.band().is_some() {
            line.push_span("  ", Role::Plain, true);
            line.push(" weekend   ", Role::Dim);
        }
    }

    let mut summary = Vec::new();
    if view.holidays.is_some() {
        let count = holidays.len();
        summary.push(format!(
            "{count} holiday{}",
            if count == 1 { "" } else { "s" }
        ));
    }
    if today_in_view {
        let year_end = NaiveDate::from_ymd_opt(view.today.year(), 12, 31).unwrap();
        let left = (year_end - view.today).num_days();
        summary.push(format!(
            "{left} day{} left in {}",
            if left == 1 { "" } else { "s" },
            view.today.year()
        ));
    }
    if !summary.is_empty() {
        line.pad_to(1);
        line.push(&summary.join(" · "), Role::Dim);
    }
    if line.spans.is_empty() {
        Vec::new()
    } else {
        vec![line]
    }
}

/// Months in the range, first days only.
pub fn months(first: NaiveDate, end: NaiveDate) -> Vec<NaiveDate> {
    std::iter::successors(Some(first), |month| {
        month.checked_add_months(Months::new(1))
    })
    .take_while(|month| *month < end)
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_year_needs_room_for_todays_right_cap() {
        assert_eq!(width(37), 118);
        assert!(fits(118, width(37)));
        assert!(!fits(117, width(37)));
        assert!(!fits(80, width(37)));
    }
}
