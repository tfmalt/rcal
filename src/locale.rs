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

/// How a locale's printed calendars traditionally color a weekday.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DayTone {
    Plain,
    Red,
}

#[derive(Clone)]
pub struct Week {
    pub days: [Weekday; 7],
    weekend: [bool; 7],
    tones: [DayTone; 7],
}

impl Week {
    pub fn is_weekend(&self, day: Weekday) -> bool {
        self.weekend[day.num_days_from_monday() as usize]
    }

    pub fn tone(&self, day: Weekday) -> DayTone {
        self.tones[day.num_days_from_monday() as usize]
    }
}

/// Weekday colors by region, from local calendar conventions rather than the
/// weekend. Add a region only after checking published calendars there.
fn tones_for_region(region: Option<&str>) -> [DayTone; 7] {
    let mut tones = [DayTone::Plain; 7];
    // Nordic calendars print Sundays (and public holidays) in red.
    if let Some("NO" | "SE" | "DK" | "FI" | "IS" | "FO" | "AX" | "GL") = region {
        tones[Weekday::Sun.num_days_from_monday() as usize] = DayTone::Red;
    }
    tones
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

pub(crate) fn week_for_locale(locale: Option<&str>, start: Option<WeekStart>) -> Week {
    let locale = locale.and_then(parse_locale);
    let info = locale
        .clone()
        .and_then(|locale| WeekInformation::try_new(locale.into()).ok());
    let region = locale.as_ref().and_then(|locale| locale.id.region);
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
    let tones = tones_for_region(region.as_ref().map(|region| region.as_str()));
    Week {
        days,
        weekend,
        tones,
    }
}

fn parse_locale(locale: &str) -> Option<Locale> {
    let tag = locale.split(['.', '@']).next()?.replace('_', "-");
    let mut locale = if matches!(tag.as_str(), "C" | "POSIX") {
        "en-US".parse::<Locale>().ok()?
    } else {
        tag.parse::<Locale>().ok()?
    };
    LocaleExpander::new_extended().maximize(&mut locale.id);
    Some(locale)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn sunday_tone(locale: Option<&str>, start: Option<WeekStart>) -> DayTone {
        week_for_locale(locale, start).tone(Weekday::Sun)
    }

    #[test]
    fn nordic_locales_print_sundays_red() {
        for locale in [
            "nb_NO.UTF-8",
            "nn_NO",
            "sv_SE",
            "da_DK",
            "fi_FI",
            "is_IS",
            "sv-AX",
            "nb",
        ] {
            assert_eq!(sunday_tone(Some(locale), None), DayTone::Red, "{locale}");
        }
    }

    #[test]
    fn other_locales_have_no_red_days() {
        for locale in [
            Some("en_US.UTF-8"),
            Some("en_GB"),
            Some("de_DE"),
            Some("C"),
            None,
        ] {
            assert_eq!(sunday_tone(locale, None), DayTone::Plain, "{locale:?}");
        }
        let week = week_for_locale(Some("nb_NO"), None);
        assert_eq!(week.tone(Weekday::Sat), DayTone::Plain);
    }

    #[test]
    fn week_start_reorders_days_without_changing_tones() {
        let week = week_for_locale(Some("nb_NO"), Some(WeekStart::Sunday));
        assert_eq!(week.days[0], Weekday::Sun);
        assert_eq!(week.tone(Weekday::Sun), DayTone::Red);
    }
}
