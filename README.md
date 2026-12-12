# rcal

A modern terminal calendar written in Rust.

## Installation

Precompiled binaries are available for macOS and Linux on ARM64 and x86-64.
Linux binaries are statically linked with musl.

With Homebrew:

```sh
brew install tfmalt/tap/rcal
```

Homebrew also installs the manual page and Bash, Zsh and Fish completions.

Or install the latest binary into `~/.local/bin` without Homebrew, Rust or sudo:

```sh
curl -fsSL https://raw.githubusercontent.com/tfmalt/rcal/main/install.sh | bash
```

The installer verifies the archive against the release's `SHA256SUMS` before
replacing `rcal`. Run it again to upgrade. To choose another directory, set
`RCAL_INSTALL_DIR` on the Bash side of the pipe:

```sh
curl -fsSL https://raw.githubusercontent.com/tfmalt/rcal/main/install.sh | RCAL_INSTALL_DIR="$HOME/bin" bash
```

To build from a local checkout with Rust and Cargo:

```sh
cargo install --path . --locked
```

## Getting started

```sh
rcal                               # Current month
rcal 12 2026                       # December 2026
rcal -B 1 -A 1 12 2026             # November 2026 through January 2027
rcal -A 5 --columns 3              # Six months in rows of three
rcal --year                        # Current year
rcal --year 2026                   # All of 2026
rcal -N                            # ncal layout: weekdays down the left
rcal -C                            # Classic layout: weekdays across the top
rcal -L                            # Linear planner: the next 12 months
rcal -L -y 2027 --holidays no      # All of 2027 on one weekday axis
rcal -i --holidays no              # Browse full-screen; Enter prints the date
due=$(rcal -i) || exit             # Pick a date in a script
rcal -w                            # Show ISO week numbers
rcal --week-start sunday           # Override the locale's first weekday
rcal 5 2027 --holidays norway      # Mark and list Norwegian holidays in May
```

Run `rcal --help` for all options.

Use `-B` (`--before`) and `-A` (`--after`) to add months on either side of the
selected month, or the current month if none is specified. They work together
but cannot be combined with `--year`. The range must stay within years 1–9999.

The default layout is classic. Use `--layout ncal`, `--layout classic` or
`--layout linear` for the long forms of `-N`, `-C` and `-L`. Month ranges fit
as many months per row as the terminal allows. `--year` uses narrower cells
and defaults to at most three months per row. Use `--columns COUNT` to set
the number of months per row in a printed grid, regardless of terminal width.
When output is piped, `COLUMNS` sets the width; without it, the grid defaults
to three months per row.
The locale determines the first weekday, which days count as the weekend and
whether Sundays are red, as on printed Nordic calendars. Month and weekday
labels are in English. On a POSIX shell, `LC_ALL`, `LC_TIME`, and `LANG` are
checked in that order.

Use `-w` (`--week`) to show ISO week numbers to the left of the classic grid
or above the week columns in ncal. Each number follows the ISO week containing
the displayed week’s Thursday, even when the grid starts on a different day.
The current week is highlighted, and the month title shows today’s weekday and
date (with its week number when `-w` is on).

By default, `rcal` uses its own color theme. Today is an amber pill
(`▐11▌`); without a UTF-8 locale, or on the Linux console, the background
fills the spaces around the number instead. Terminals can’t report their font,
so if yours uses a [Nerd Font][nerd], set `RCAL_NERD_FONT=1` in your shell
profile to round the pill with its semicircle glyphs. To pick a style
yourself, use `--today-style round`, `pill`, `block` or `bracket` (or
`RCAL_TODAY_STYLE`). Without color, today is always bracketed. Public holidays are red,
bold and underlined; weekends, labels and other secondary text are teal. In
color, days from the adjacent months fill out each week in a faint tone.

Redirected output and `NO_COLOR` disable automatic color. Use `--color never`
for plain text or `--color always` to keep color when piping. Without color,
today is `[11]`, a holiday is `25*`, and today on a holiday is `{25}`. Markers
only use the spaces between numbers, so columns never shift.

[nerd]: https://www.nerdfonts.com

### Themes

`--theme rcal` (the default) uses rcal’s palette in 24-bit color, or the
nearest 256-color shades in terminals that only support those. Its teal tones
are a little lighter on dark backgrounds and a little darker on light ones:
`rcal` asks the terminal for its background color, falls back to `COLORFGBG`,
and assumes dark otherwise. Use `--background dark` or `light` (or
`RCAL_BACKGROUND`) to choose and skip the question; a terminal that never answers it costs up to a second.

`--theme terminal` (or `system`) uses the terminal’s 16 ANSI colors instead,
so the calendar follows its theme exactly. Themes are free to remap those
colors — some make cyan orange — which is why it isn’t the default. Terminals
limited to 16 colors use it automatically. Set `RCAL_THEME=terminal` in your
shell profile to make it your default.

## Linear planner

`-L` (`--layout linear`) draws one row per month on a shared weekday axis, so
dates on the same weekday line up across the year, like a wall planner. On its
own it shows the current month and the next 11; `--year`, a month and year, and
`-B`/`-A` select other ranges. Weekend columns get a faint band in 24-bit
color, past days fade, and a summary counts holidays and the days left in the
year. A full year needs 118 columns. In a narrower terminal `rcal` shows the
same months as a compact grid and explains why on stderr; piped output always
uses the linear layout.

## Interactive mode

`-i` (`--interactive`) opens a full-screen calendar with the month on the left
and details for the selected day on the right: its ISO week, day of the year,
holidays and the next holidays with the time until each. It starts from the
same options as printed output, so `rcal -i -y`, `rcal -i -L` and
`rcal -i -w --holidays no` open in those views.

| Keys | Action |
|---|---|
| `←` `→` or `h` `l` | Previous or next day |
| `↑` `↓` or `k` `j` | Previous or next week |
| `[` `]`, PgUp, PgDn | Previous or next month |
| `{` `}` | Previous or next year |
| `t`, Home | Jump to today |
| `y` | Switch between month and year views |
| `n` | Cycle through the classic, ncal and linear layouts |
| `w` | Show or hide week numbers |
| Enter | Print the selected date and exit |
| `q`, Esc | Exit without printing a date |
| `?` | Show the keys |

The calendar is drawn on the terminal itself rather than stdout, so it works as
a date picker: `due=$(rcal -i)`. Enter prints the date as `YYYY-MM-DD`, or in
the strftime format given with `--format '%d.%m.%Y'`. `q` and Esc exit with
status 0 and print nothing, so test for empty output to detect a cancel.
Ctrl-C exits with status 130.

Interactive mode is part of the default `tui` cargo feature. Build without it,
using `cargo install --path . --locked --no-default-features`, for a smaller
binary without the full-screen dependencies.

## Configuration

Defaults can live in `~/.config/rcal/config.toml` (or
`$XDG_CONFIG_HOME/rcal/config.toml`). Each key is the name of a long option:

```toml
layout = "ncal"          # classic, ncal or linear
week = true              # ISO week numbers; --no-week turns them off
week-start = "monday"
holidays = "norway"
color = "auto"           # auto, always or never
theme = "rcal"           # rcal or terminal
background = "auto"      # auto, dark or light
today-style = "auto"     # auto, round, pill, block or bracket
format = "%d.%m.%Y"      # the date interactive mode prints
```

Options on the command line win over environment variables (`RCAL_THEME`,
`RCAL_BACKGROUND`, `RCAL_TODAY_STYLE`), which win over the file. `-N`, `-C` and
`-L` override the file’s layout. Set `RCAL_CONFIG` to read another file, or to
an empty value to ignore the file. Unknown keys and invalid values are
reported with the file’s path and stop `rcal` with status 2.

## Shell completions and manual page

`rcal` prints its own completion scripts and manual page:

```sh
rcal --completions zsh > ~/.zfunc/_rcal       # or bash, fish, elvish, powershell
rcal --completions bash > ~/.local/share/bash-completion/completions/rcal
rcal --completions fish > ~/.config/fish/completions/rcal.fish
rcal --man > ~/.local/share/man/man1/rcal.1
```

Completions include each option’s values, such as layouts, themes and
holiday countries.

## Public holidays

`--holidays norway` (or `--holidays no`) marks named Norwegian public holidays
and lists them below the calendar. It applies [today’s national rules][norway]
to the requested Gregorian year, including May 1 and May 17. Each holiday is
listed with its weekday, and those within the next 60 days show how far away
they are (`in 14 days`). Two holidays on the same date share one marker and
each get a listing.

[norway]: https://www.norden.org/en/info-norden/public-holidays-norway
