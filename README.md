# rcal

A modern terminal calendar written in Rust.

```sh
cargo install --path . --locked
rcal                               # Current month
rcal 12 2026                       # December 2026
rcal --year                        # Current year
rcal --year 2026                   # All of 2026
rcal --layout ncal                 # Weekdays down the left
rcal --week-start sunday           # Override the locale's first weekday
rcal 5 2027 --holidays norway      # Mark and list Norwegian holidays in May
```

The default layout is a classic grid with weekdays across the top. Year views
fit one to three months across, depending on terminal width. The locale
determines the first weekday and which days count as the weekend; month and
weekday labels are in English. On a POSIX shell, `LC_ALL`, `LC_TIME`, and `LANG`
are checked in that order.

Color is automatic: truecolor when detected, with 256-color and basic ANSI
fallbacks. Redirected output and `NO_COLOR` disable automatic color.
Use `--color never` for plain text or `--color always` to force truecolor.
The date markers also work without color: `◂` today, `◦` holiday, `⟐` both.

## Public holidays

`--holidays norway` (or `--holidays no`) marks named Norwegian public holidays
and lists them below the calendar. It applies [today’s national rules][norway]
to the requested Gregorian year, including May 1 and May 17. Two holidays on
the same date share one marker and each get a listing.

To add another country, define its ISO country code alias and implement its
rules in `src/holidays.rs`. The renderer already accepts dated holiday names,
so new country rules do not require layout changes. Start with national
holidays from an official source and verify fixed dates, movable dates,
substitute days, and overlapping holidays against published calendars. Account
for changes in the law and regional holidays when a country needs them.

[norway]: https://www.norden.org/en/info-norden/public-holidays-norway
