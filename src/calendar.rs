use std::collections::BTreeMap;
use std::ops::Range;

use chrono::{Datelike, Days, NaiveDate};

use crate::holidays::Country;
use crate::locale::{DayTone, Week};

/// Holidays in view, keyed by date. A date can have several names.
#[derive(Default)]
pub struct HolidaySet(BTreeMap<NaiveDate, Vec<&'static str>>);

impl HolidaySet {
    pub fn new(country: Option<Country>, dates: Range<NaiveDate>) -> Self {
        let mut set = BTreeMap::<_, Vec<_>>::new();
        if let Some(country) = country {
            for year in dates.start.year()..=dates.end.pred_opt().unwrap_or(dates.end).year() {
                for holiday in country.holidays(year) {
                    if dates.contains(&holiday.date) {
                        set.entry(holiday.date).or_default().push(holiday.name);
                    }
                }
            }
        }
        Self(set)
    }

    pub fn contains(&self, date: NaiveDate) -> bool {
        self.0.contains_key(&date)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Number of holiday names in view; a shared date counts each name.
    pub fn len(&self) -> usize {
        self.0.values().map(Vec::len).sum()
    }

    #[cfg(feature = "tui")]
    pub fn names(&self, date: NaiveDate) -> &[&'static str] {
        self.0.get(&date).map_or(&[], Vec::as_slice)
    }

    /// Every holiday in date order, one entry per name.
    pub fn iter(&self) -> impl Iterator<Item = (NaiveDate, &'static str)> + '_ {
        self.0
            .iter()
            .flat_map(|(date, names)| names.iter().map(|name| (*date, *name)))
    }
}

/// Everything a renderer needs to know about one date.
#[derive(Clone, Copy, Debug)]
pub struct Day {
    pub date: NaiveDate,
    pub in_month: bool,
    pub today: bool,
    pub past: bool,
    pub holiday: bool,
    pub weekend: bool,
    pub red: bool,
    /// Under the interactive cursor.
    pub selected: bool,
}

impl Day {
    pub fn new(
        date: NaiveDate,
        month: u32,
        today: NaiveDate,
        week: &Week,
        holidays: &HolidaySet,
    ) -> Self {
        Self {
            date,
            in_month: date.month() == month,
            today: date == today,
            past: date < today,
            holiday: holidays.contains(date),
            weekend: week.is_weekend(date.weekday()),
            red: week.tone(date.weekday()) == DayTone::Red,
            selected: false,
        }
    }
}

/// A month as rows of seven days in the locale's weekday order. Rows start
/// on the week containing the 1st and end on the week containing the last day.
pub struct MonthGrid {
    pub weeks: Vec<[Day; 7]>,
}

impl MonthGrid {
    pub fn new(first: NaiveDate, today: NaiveDate, week: &Week, holidays: &HolidaySet) -> Self {
        let month = first.month();
        let offset = first.weekday().days_since(week.days[0]);
        let start = first - Days::new(u64::from(offset));
        let days_in_month = first
            .iter_days()
            .take_while(|date| date.month() == month)
            .count() as u32;
        let rows = (offset + days_in_month).div_ceil(7);
        let weeks = (0..rows)
            .map(|row| {
                std::array::from_fn(|column| {
                    let date = start + Days::new(u64::from(row * 7) + column as u64);
                    Day::new(date, month, today, week, holidays)
                })
            })
            .collect();
        Self { weeks }
    }

    /// Mark the interactive cursor's date, if it is in this month.
    pub fn select(mut self, selected: Option<NaiveDate>) -> Self {
        for day in self.weeks.iter_mut().flatten() {
            day.selected = day.in_month && Some(day.date) == selected;
        }
        self
    }

    /// ISO week of the row's Thursday, so any week start gets the week most of its days belong to.
    pub fn iso_week(&self, row: usize, week: &Week) -> u32 {
        let thursday = chrono::Weekday::Thu.days_since(week.days[0]) as usize;
        self.weeks[row][thursday].date.iso_week().week()
    }
}
