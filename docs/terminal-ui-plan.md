# Terminal UI implementation plan

This plan implements the three designs from the
[design canvas](https://claude.ai/artifact/3u48aTnGqYn9nsrtGMFhM3):

- **A · Refined classic**: the new default look for the classic and ncal layouts.
- **B · Interactive pane**: an opt-in full-screen view, `rcal -i`.
- **C · Linear year**: a new layout, `--layout linear` or `-L`.

All three render calendar cells the same way, so the work starts with a shared
foundation (phase 0–1). Then A, C and B follow in that order. Each step below
leaves `main` releasable and gets its own version bump, following `AGENTS.md`.

---

## Phase 0: Housekeeping

1. Commit the current work in progress (the ncal layout, truecolor and holiday
   changes in `main.rs`, `render.rs`, `tests/cli.rs`, `README.md`) so that the
   refactor starts from a clean tree.
2. Add `insta` as a dev-dependency for snapshot tests of full output. The
   current tests assert single lines. A redesign changes most lines, and
   reviewing snapshot diffs is faster than editing string assertions.
3. Let tests and pipes set the output width. `terminal_size_of(stdout)` returns
   `None` when piped, which falls back to three columns. Use `COLUMNS` when
   stdout isn't a terminal, so tests can run `COLUMNS=80 rcal -y`. No new flag
   is needed.
4. Let tests fix today's date with a hidden `RCAL_TODAY=YYYY-MM-DD` variable
   read next to `Local::now()` in `main.rs`. Today pills, past days, the
   default `-L` range and "in N days" all depend on the date, and snapshots
   must not change from day to day.

## Phase 1: Shared foundation (refactor, no visible change)

The goal is for every renderer, including the TUI, to work from the same day
model and styled spans. Today, `Line` stores text that already contains ANSI
codes, which ratatui can't reuse.

### Module layout

```
src/
  main.rs            args, range resolution, dispatch
  text.rs            Span { text, role }, Line { spans, width }, ANSI encoding
  theme.rs           Role, Palette (Plain/Theme/TrueColor), Glyphs (unicode/ascii)
  calendar.rs        Day classification, MonthGrid, HolidaySet
  render/mod.rs      View, page layout (panels → columns), footer placement
  render/grid.rs     classic and ncal month panels
  render/footer.rs   holiday list and summary line
  render/linear.rs   (phase 3)
  tui/               (phase 4, behind the `tui` feature)
  holidays.rs, locale.rs   unchanged
```

### Key types

```rust
// calendar.rs
pub struct Day {
    pub date: NaiveDate,
    pub in_month: bool,   // false for adjacent-month fill
    pub today: bool,
    pub past: bool,
    pub holiday: bool,
    pub weekend: bool,    // from locale::Week
    pub tone: DayTone,    // Red | Plain, from the locale; see "Red days" below
}

pub struct MonthGrid { pub first: NaiveDate, pub weeks: Vec<[Day; 7]> }

pub struct HolidaySet(BTreeMap<NaiveDate, Vec<&'static str>>);
// replaces the linear `holidays.iter().any(..)` scan in date_mark()

// text.rs
pub struct Span { pub text: Cow<'static, str>, pub role: Role }
pub struct Line { spans: Vec<Span>, width: usize }
impl Line {
    fn push(&mut self, text, role);
    fn pad_to(&mut self, col);
    fn to_ansi(&self, palette: Palette) -> String;   // used by the CLI output
}
// tui/convert.rs: impl From<&Line> for ratatui::text::Line
```

`Role` names what an element means (Title, MonthName, WeekdayLabel, Weekend,
RedDay, Holiday, Today, TodayCap, TodayHoliday, Adjacent, Past, WeekNumber,
CurrentWeek, Band, Dim, Cursor). `Palette` maps each role to an SGR code for the
theme or truecolor palette. Renderers never pick colours themselves.

### Done when

The output is byte-for-byte identical to today's, and all existing tests pass
unchanged. Commit this as its own release.

---

## Phase 2: Option A · Refined classic

Each numbered item below can be a separate commit.

### 2.1 Cell geometry and the today pill

**The rule every layout follows:** a day's number always ends at column
`start + cw - 1`. Markers may use only the gap columns, which are the column
before the number and the column after it (the next cell's leading gap).
Nothing shifts. A test asserts this (see Testing).

| Mode | Today | Holiday | Today + holiday |
|---|---|---|---|
| Truecolor / theme, UTF-8 | `▐11▌`: caps in `TodayCap` fg, number on `Today` bg | number in `Holiday` (red, bold, underline) | pill with the number bold and underlined |
| Colour, non-UTF-8 or `TERM=linux` | ` 11 ` with the gaps painted in the `Today` bg (block) | same as above | same as above |
| Plain (`NO_COLOR`, piped, `--color never`) | `[11]` | `25*` (`*` in the trailing gap) | `{25}` |

- The pill and block forms use the same two gap columns as `[ ]`, so one
  `cell()` function handles all of them with a different `Glyphs` set.
- If today is in the last column, its right cap spills one column into
  `PANEL_GAP`. That's allowed (gap ≥ 3), and `trim_end` keeps unmarked lines
  clean.
- Single-digit days are padded inside the pill: `▐ 4▌`.
- Delete `TODAY_MARK`, `HOLIDAY_MARK`, `TODAY_HOLIDAY_MARK` and the
  `◂ Today` legend.

> Correction to the mockup: the plain-text board marked Sundays with `*` as
> well. Only holidays get a mark. Sundays aren't special without colour.

### 2.2 Colour roles

| Role | Truecolor | Theme (ANSI) |
|---|---|---|
| Title | bold, default fg | `1` |
| ~~MonthName (year view)~~ | removed in 26.12.1113; uses Title | — |
| WeekdayLabel | `#5d636f` | `2` |
| Weekend (non-rest) | `#8d95a3` | `90` |
| RedDay | `#ff7a6e` | `31` |
| Holiday | `#ff7a6e` bold underline | `1;4;31` |
| Today / TodayCap | ink on `#f2b84b` / `#f2b84b` fg | `30;43` / `33` |
| Adjacent | `#343944` | `2;90` |
| WeekNumber / CurrentWeek | `#343944` / `#f2b84b` | `2` / `33` |

Check contrast for the truecolor values on both a dark and a light
background. The faint grey `#343944` is too dark on black for anything but
adjacent days, so keep it to that role.

**Red days follow local convention (decided).** Red Sundays are a regional
custom, not a property of the weekend. Nordic calendars print Sundays red;
US calendars usually don't. So the rule comes from a per-region table instead
of being derived from the weekend:

```rust
// locale.rs
pub enum DayTone { Plain, Red }
pub struct Week {
    pub days: [Weekday; 7],
    weekend: [bool; 7],
    tones: [DayTone; 7],          // new
}
impl Week { pub fn tone(&self, day: Weekday) -> DayTone }

// Region (from the maximized locale, e.g. nb → nb-Latn-NO → NO) → tones.
fn tones_for_region(region: &str) -> [DayTone; 7] {
    match region {
        "NO" | "SE" | "DK" | "FI" | "IS" | "FO" | "AX" | "GL" => sunday_red(),
        _ => [DayTone::Plain; 7],
    }
}
```

- `week_for_locale` already maximizes the locale. Keep its region subtag and
  pass it to `tones_for_region`. With no locale, or `C`/`POSIX`, nothing is red.
- `--week-start` changes only the order of days, never the tones.
- Locales without red days still mute their weekend days (the `Weekend` role),
  so weekends stay visible everywhere.
- Public holidays keep the `Holiday` role (red, bold, underlined) in every
  locale. They are what `--holidays` asks to see. In the Nordics this also
  matches the local "red day" (*rød dag*, *röd dag*).
- Extend the table the way `AGENTS.md` describes for holiday calendars: one
  region at a time, each checked against published or printed calendars.
  `DayTone` can later gain other values for other conventions (Japanese and
  Korean calendars, for example, often print Saturdays blue).
  Add a short "Adding red-day conventions" section to `AGENTS.md` in the same
  commit.
- Tests: `nb_NO`, `sv_SE`, `da_DK`, `fi_FI` → red Sunday; `en_US`, `en_GB`,
  `C` → no red Sunday; `nb_NO --week-start sunday` → Sunday is still red.

### 2.3 Header and grid chrome

- The title is left-aligned: ` December 2026`. When the panel contains today,
  right-align `Fri 11` (or `W50 · Fri 11` with `-w`) in `Dim`.
- Remove the horizontal rule and the `│` divider from both layouts. Week
  numbers become a faint gutter (`  49 `), and today's week uses
  `CurrentWeek`.
- ncal keeps the weekday column on the left, with a two-space gutter instead of
  ` │`. With `-w`, week numbers form a faint row above the dates.

### 2.4 Adjacent-month days

- Fill the leading and trailing cells of each week row with neighbouring
  months' dates in `Adjacent`. Don't add extra rows to reach six weeks.
- Only fill them when a palette is active. In plain output they'd look the
  same as real dates, so plain keeps blanks.
- Adjacent days never get today or holiday styling. Those belong to their own
  month's panel.

### 2.5 Density and the year view

- `Density::Comfortable` (cell width 4) for one month and `-B`/`-A` ranges;
  `Density::Compact` (cell width 3) for `--year`.
- Compact classic month = 20 columns (23 with `-w`, with a 3-column gutter).
  Three across = 66 columns (75 with `-w`), which fits 80.
- Year view: the year is centred over the columns. Months show only their name
  (no year) in `MonthName`.
- Possible follow-up: switch a long `-B`/`-A` range to compact when only one
  comfortable column fits.

### 2.6 Holiday list

```
 Holidays · Norway
 Fr 25 Dec  Christmas Day     in 14 days
 Sa 26 Dec  Boxing Day        in 15 days
```

- Format: two-letter weekday (the same labels as the grid), unpadded day, short
  month name. Add the year when the range spans more than one year.
- Pad names to the longest name in view.
- Relative times (60-day window, decided): `today`, `tomorrow`, `in N days`
  for holidays 0–60 days ahead; nothing for past holidays or later ones. This keeps year views free of
  "in 340 days".
- Overlapping holidays still get one line each, with the date repeated
  (unchanged behaviour).

### 2.7 Tests and docs

- Replace the exact-string tests that check dividers, `◦` and `⟐` with insta
  snapshots for: classic, classic `-w`, ncal, ncal `-w`, `--year` at
  `COLUMNS=80`, holidays (May 2027 for overlapping holidays, April 2024 for
  Easter), each in plain, theme and truecolor.
- Keep the behavioural tests (locale order, ISO week across New Year,
  range validation) as assertions.
- Update the README's colour and marker section.

**Release A here.** This is the largest visible change and should ship on its own.

---

## Phase 3: Option C · Linear year

### 3.1 CLI

- Add `Layout::Linear`, `--layout linear`, short `-L` (mutually exclusive with
  `-N`/`-C`, like the existing shortcuts).
- Range (decided): `rcal -L` alone shows **the next 12 months**: the current
  month plus 11. That means December 2026 to November 2027 today. In `main.rs`
  this equals an implicit `-A 11` when no month, year, `-B` or `-A` is given.
- `-L -y [YEAR]` shows a calendar year. `MONTH YEAR` and `-B`/`-A` work as
  they do for other layouts, one row per month.

### 3.2 Rendering (`render/linear.rs`)

- Columns: `N = max over months of (offset + days_in_month)`, at most 37. Use
  the locale's week start for the axis.
- Row: a 6-column month label (`Jan`, with the current month in
  `CurrentWeek`/amber) and `N` cells of width 3.
- When the range spans more than one year (the default does, unless it starts
  in January), add a dim year line (`2027`) above each January row, and put the
  starting year on the first line. Month labels stay 6 columns wide.
- Header: two-letter weekday labels repeated across the columns, with weekend
  and red-day roles.
- Weekend columns get a `Band` background in truecolor only. Theme mode has no
  subtle background, so it shows no bands and relies on the coloured header.
- Past days use the `Past` role. Today, holiday and today-holiday cells use the
  same `cell()` function from phase 2.1, so the pill and plain markers work
  unchanged. Today + holiday in plain is `{25}`, because `[25]*` would collide
  with the next number at width 3.
- Footer: a legend built with the real styles (only in colour modes), then a
  summary: `12 holidays · 20 days left in 2026` (days left only when today is in
  the range). The holiday list follows, as in other layouts.

### 3.3 Width

The full year needs 117 columns. The mockup's "next six months on narrow
terminals" doesn't work, because narrowing affects width, not rows. Instead:

- When stdout is a terminal narrower than the required width, print the compact
  classic year view and a one-line note on stderr:
  `rcal: linear layout needs 117 columns; showing the year grid`.
- When piped, always print the linear layout (the user asked for it).

### 3.4 Tests

- Snapshots for 2026 (`-L -y 2026`) with Norwegian holidays, Sunday and Monday
  week starts, a single-month range, and the default next-12-months view.
  Fix the date with `RCAL_TODAY` (phase 0).
- An assertion that a month's first day is at column `6 + 3·offset`.
- The narrow-terminal fallback can't be tested through a pipe. Make the
  decision a pure function `fn fits(width, required) -> bool` and unit test it.

**Release C.**

---

## Phase 4: Option B · Interactive pane

### 4.1 Dependencies and flag

- Add `ratatui` (with its crossterm backend) behind a cargo feature `tui`,
  enabled by default (decided). `cargo install --no-default-features` builds the plain
  CLI without it.
- Add `-i`/`--interactive`. It conflicts with `--color never`. All other
  options (holidays, week start, `-w`, layout) set the initial state.
- Draw the TUI on `/dev/tty` rather than stdout, so the picker mode (4.5)
  can be captured by command substitution.

### 4.2 State and update (`tui/app.rs`)

```rust
struct App {
    cursor: NaiveDate,
    today: NaiveDate,
    view: View,            // Month | Year
    show_weeks: bool,
    layout: Layout,        // Classic | Ncal (Linear when the width allows)
    holidays: Option<HolidaySet>,  // computed per year as the cursor moves
    quit: Option<Exit>,    // Cancel | Pick(NaiveDate)
}
fn update(app: &mut App, key: KeyEvent)   // pure, unit-tested
```

| Keys | Action |
|---|---|
| `←` `→` / `h` `l` | ± 1 day |
| `↑` `↓` / `k` `j` | ± 1 week |
| `[` `]` / PgUp PgDn | ± 1 month (clamped to the last day of the month) |
| `{` `}` | ± 1 year |
| `t` | jump to today |
| `y` | toggle the month and year views |
| `w` | toggle week numbers |
| `n` | cycle the layouts |
| `Enter` | pick (see 4.5) |
| `q` / `Esc` | quit |
| `?` | show the help overlay |

Clamp the cursor to years 1–9999, the same range the CLI validates.

### 4.3 Drawing (`tui/ui.rs`)

- Left pane: a rounded `Block` titled `‹ December 2026 ›`, containing the
  phase 2 month grid converted from `text::Line` into ratatui lines. The cursor
  is a `Cursor` role (reversed, or underlined in the theme palette) on the
  selected cell. The today pill stays visible when the cursor is elsewhere.
- Right pane: a `Block` titled `Today` when the cursor is on today and
  `Selected` otherwise. It shows the weekday, full date, `Week 50 · day 345 of
  365`, any holidays on the selected date, then **Coming up**: the next three
  holidays after the cursor, each with its weekday and a relative time from
  today.
- Key strip on the bottom line, using `TodayCap` for the keys and `Dim` for the
  labels.
- Responsive sizes:
  - At least 76 × 15: both panes.
  - At least 40 × 12: the month pane only, with the details on one line under it.
  - Smaller: the message "Terminal too small".
  - Year view: the compact grid, three or four across, depending on the width.
- Read colours from the same `Palette`: `Color::Rgb` for truecolor,
  `Color::Yellow` and similar for the theme palette. Respect `NO_COLOR` by
  using reverse video only.

### 4.4 Robustness

- `ratatui::init()`/`restore()`, plus a panic hook that restores the terminal.
- Redraw on resize events, and check the date every minute so a session left
  open past midnight moves today forward.
- Exit with an error if `/dev/tty` can't be opened (for example in CI or under
  cron): `rcal: --interactive needs a terminal`.

### 4.5 Picker mode (small, high value)

`Enter` quits and prints the selected date in ISO format to stdout:
`due=$(rcal -i)`. Add `--format <strftime>` for other formats. This makes
rcal useful in scripts and git hooks.

Exit status (decided):

| Action | stdout | Status |
|---|---|---|
| `Enter` | the date | 0 |
| `Esc` / `q` | nothing | 0 (a planned exit, not an error) |
| `Ctrl-C` | nothing | 130 (interrupted, the shell convention) |
| no terminal or other failure | nothing (error on stderr) | 1 |

Scripts detect a cancel by checking for empty output:
`[ -n "$due" ] || exit`. Document this in `--help` and the README.

### 4.6 Tests

- Unit-test `update()` for every key, including month clamping (Jan 31 + `]`
  → Feb 28/29) and the year boundaries.
- Render `ui::draw` into ratatui's `TestBackend` at 76×15, 50×14 and 30×8, and
  snapshot the buffers with insta.
- Check that `cargo build --no-default-features` passes and that
  `rcal -i` then gives a clear error saying the feature is missing.

**Release B.**

---

## Phase 5: Polish (optional, after the three releases)

> **Status:** all four items were done in 26.12.1108–26.12.1112; see
> `docs/implementation-log.md`. The light palette is chosen with
> `--background`. `--theme` now chooses between rcal's palette and the
> terminal's colours.

- `--today-style pill|block|bracket` for terminals whose fonts draw
  half-blocks badly, if users report it. Wait for reports before adding a flag.
- A config file (`~/.config/rcal/config.toml`) for the default layout,
  holidays, week start and palette, once there are enough options to justify
  one.
- Light-background truecolor palette, detected with OSC 11 or set with
  `--theme light`.
- Shell completions and a man page using `clap_complete` and `clap_mangen`.

---

## Release order

| Step | Content | Visible change |
|---|---|---|
| 1 | Phase 0 + phase 1 refactor | none |
| 2 | A: geometry, pill, roles, header, adjacent days | new look |
| 3 | A: compact year, holiday list | year fits 80 columns |
| 4 | C: linear layout | new `-L` |
| 5 | B: TUI core (4.1–4.4) | new `-i` |
| 6 | B: picker mode | `Enter` prints the date |

## Decisions

Confirmed on 2026-12-11:

1. **Red Sundays follow local convention** through a per-region table, starting
   with the Nordic countries (§2.2). Other locales mute the weekend but have no
   red days.
2. **Relative-time window:** 60 days ahead in the holiday list (§2.6).
3. **`-L` with no arguments** shows the next 12 months, starting with the current
   month (§3.1).
4. **The `tui` feature is on by default** (§4.1).
5. **Picker mode:** Esc exits with status 0 and no output; Ctrl-C exits with 130
   (§4.5).
