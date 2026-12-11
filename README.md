# rcal

A modern terminal calendar written in Rust.

## Installation

With Rust and Cargo installed, run this from a checkout of the repository:

```sh
cargo install --path . --locked
```

## Getting started

```sh
rcal                               # Current month
rcal 12 2026                       # December 2026
rcal -B 1 -A 1 12 2026             # November 2026 through January 2027
rcal --year                        # Current year
rcal --year 2026                   # All of 2026
rcal -N                            # ncal layout: weekdays down the left
rcal -C                            # Classic layout: weekdays across the top
rcal -w                            # Show ISO week numbers
rcal --week-start sunday           # Override the locale's first weekday
rcal 5 2027 --holidays norway      # Mark and list Norwegian holidays in May
```

Run `rcal --help` for all options.

Use `-B` (`--before`) and `-A` (`--after`) to add months on either side of the
selected month, or the current month if none is specified. They work together
but cannot be combined with `--year`. The range must stay within years 1–9999.

The default layout is classic. Use `--layout ncal` or `--layout classic` for
the long forms of `-N` and `-C`. Multi-month views fit one to three months
across, depending on terminal width; `--year` uses narrower cells so three
months fit across 80 columns. When output is piped, `COLUMNS` sets the width.
The locale determines the first weekday, which days count as the weekend and
whether Sundays are red, as on printed Nordic calendars. Month and weekday
labels are in English. On a POSIX shell, `LC_ALL`, `LC_TIME`, and `LANG` are
checked in that order.

Use `-w` (`--week`) to show ISO week numbers to the left of the classic grid
or above the week columns in ncal. Each number follows the ISO week containing
the displayed week’s Thursday, even when the grid starts on a different day.
The current week is highlighted, and the month title shows today’s weekday and
date (with its week number when `-w` is on).

By default, `rcal` uses your terminal’s ANSI theme colors. Today is a yellow
pill (`▐11▌`); without a UTF-8 locale, or on the Linux console, the
background fills the spaces around the number instead. Public holidays are red,
bold and underlined, and weekends are muted. In color, days from the adjacent
months fill out each week in a faint tone. Redirected output and `NO_COLOR`
disable automatic color. Use `--color never` for plain text or `--color always`
to force `rcal`’s built-in 24-bit palette. Without color, today is `[11]`, a
holiday is `25*`, and today on a holiday is `{25}`. Markers only use the
spaces between numbers, so columns never shift.

## Public holidays

`--holidays norway` (or `--holidays no`) marks named Norwegian public holidays
and lists them below the calendar. It applies [today’s national rules][norway]
to the requested Gregorian year, including May 1 and May 17. Each holiday is
listed with its weekday, and those within the next 60 days show how far away
they are (`in 14 days`). Two holidays on the same date share one marker and
each get a listing.

[norway]: https://www.norden.org/en/info-norden/public-holidays-norway
