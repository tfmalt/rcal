use std::{env, iter};

use chrono::Weekday;
use clap::ValueEnum;
use icu_calendar::{types::Weekday as IcuWeekday, week::WeekInformation};
use icu_locale::{Locale, LocaleExpander};

#[derive(Clone, Copy, ValueEnum)]
pub enum WeekStart {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl From<WeekStart> for Weekday {
    fn from(day: WeekStart) -> Self {
        match day {
            WeekStart::Monday => Self::Mon,
            WeekStart::Tuesday => Self::Tue,
            WeekStart::Wednesday => Self::Wed,
            WeekStart::Thursday => Self::Thu,
            WeekStart::Friday => Self::Fri,
            WeekStart::Saturday => Self::Sat,
            WeekStart::Sunday => Self::Sun,
        }
    }
}

pub struct Week {
    pub days: [Weekday; 7],
    weekend: [bool; 7],
}

impl Week {
    pub fn is_weekend(&self, day: Weekday) -> bool {
        self.weekend[day.num_days_from_monday() as usize]
    }
}

pub fn week(start: Option<WeekStart>) -> Week {
    let locale = ["LC_ALL", "LC_TIME", "LANG"]
        .into_iter()
        .filter_map(|key| env::var(key).ok())
        .find(|value| !value.is_empty())
        .or_else(system_locale);

    week_for_locale(locale.as_deref(), start)
}

#[cfg(target_os = "macos")]
fn system_locale() -> Option<String> {
    let locale = objc2_core_foundation::CFLocale::current()?;
    Some(locale.identifier()?.to_string())
}

#[cfg(not(target_os = "macos"))]
fn system_locale() -> Option<String> {
    sys_locale::get_locale()
}

fn week_for_locale(locale: Option<&str>, start: Option<WeekStart>) -> Week {
    let info = locale.and_then(week_information);
    let first = start
        .map(Weekday::from)
        .unwrap_or_else(|| info.map_or(Weekday::Mon, |info| chrono_day(info.first_weekday)));
    let mut days = [Weekday::Mon; 7];
    for (slot, day) in days
        .iter_mut()
        .zip(iter::successors(Some(first), |day| Some(day.succ())))
    {
        *slot = day;
    }

    let mut weekend = [false; 7];
    if let Some(info) = info {
        for day in info.weekend().map(chrono_day) {
            weekend[day.num_days_from_monday() as usize] = true;
        }
    } else {
        weekend[5..].fill(true);
    }
    Week { days, weekend }
}

fn week_information(locale: &str) -> Option<WeekInformation> {
    let tag = locale.split(['.', '@']).next()?.replace('_', "-");
    let mut locale = if matches!(tag.as_str(), "C" | "POSIX") {
        "en-US".parse::<Locale>().ok()?
    } else {
        tag.parse::<Locale>().ok()?
    };
    LocaleExpander::new_common().maximize(&mut locale.id);
    WeekInformation::try_new(locale.into()).ok()
}

fn chrono_day(day: IcuWeekday) -> Weekday {
    match day {
        IcuWeekday::Monday => Weekday::Mon,
        IcuWeekday::Tuesday => Weekday::Tue,
        IcuWeekday::Wednesday => Weekday::Wed,
        IcuWeekday::Thursday => Weekday::Thu,
        IcuWeekday::Friday => Weekday::Fri,
        IcuWeekday::Saturday => Weekday::Sat,
        IcuWeekday::Sunday => Weekday::Sun,
    }
}
