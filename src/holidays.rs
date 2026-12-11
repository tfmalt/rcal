use chrono::{Days, NaiveDate};
use clap::ValueEnum;

#[derive(Clone, Copy, ValueEnum)]
pub enum Country {
    #[value(alias = "no")]
    Norway,
}

impl Country {
    pub fn name(self) -> &'static str {
        match self {
            Self::Norway => "Norway",
        }
    }

    pub fn holidays(self, year: i32) -> Vec<Holiday> {
        let mut holidays = match self {
            Self::Norway => norway(year),
        };
        holidays.sort_by_key(|holiday| holiday.date);
        holidays
    }
}

pub struct Holiday {
    pub date: NaiveDate,
    pub name: &'static str,
}

fn norway(year: i32) -> Vec<Holiday> {
    let easter = gregorian_easter(year);
    let fixed = [
        (1, 1, "New Year’s Day"),
        (5, 1, "Labour Day"),
        (5, 17, "Constitution Day"),
        (12, 25, "Christmas Day"),
        (12, 26, "Boxing Day"),
    ];
    let movable = [
        (easter - Days::new(3), "Maundy Thursday"),
        (easter - Days::new(2), "Good Friday"),
        (easter, "Easter Sunday"),
        (easter + Days::new(1), "Easter Monday"),
        (easter + Days::new(39), "Ascension Day"),
        (easter + Days::new(49), "Whit Sunday"),
        (easter + Days::new(50), "Whit Monday"),
    ];

    fixed
        .into_iter()
        .map(|(month, day, name)| (NaiveDate::from_ymd_opt(year, month, day).unwrap(), name))
        .chain(movable)
        .map(|(date, name)| Holiday { date, name })
        .collect()
}

// Meeus/Jones/Butcher algorithm for Gregorian Easter.
fn gregorian_easter(year: i32) -> NaiveDate {
    let golden_year = year % 19;
    let century = year / 100;
    let year_in_century = year % 100;
    let leap_centuries = century / 4;
    let remaining_centuries = century % 4;
    let lunar_correction = (century - (century + 8) / 25 + 1) / 3;
    let paschal_moon = (19 * golden_year + century - leap_centuries - lunar_correction + 15) % 30;
    let weekday_offset = (32 + 2 * remaining_centuries + 2 * (year_in_century / 4)
        - paschal_moon
        - year_in_century % 4)
        % 7;
    let exception = (golden_year + 11 * paschal_moon + 22 * weekday_offset) / 451;
    let date = paschal_moon + weekday_offset - 7 * exception + 114;

    NaiveDate::from_ymd_opt(year, (date / 31) as u32, (date % 31 + 1) as u32).unwrap()
}
