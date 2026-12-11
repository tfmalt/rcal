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
```

The default layout is a classic grid with weekdays across the top. Year views
fit one to three months across, depending on terminal width. The locale
determines the first weekday and which days count as the weekend; month and
weekday labels are in English. On a POSIX shell, `LC_ALL`, `LC_TIME`, and `LANG`
are checked in that order.

Color is automatic: truecolor when detected, with 256-color and basic ANSI
fallbacks. Redirected output and `NO_COLOR` disable automatic color.
Use `--color never` for plain text or `--color always` to force truecolor.
The `◂` marker identifies today even without color.
