# Implementation progress log

Progress on [the terminal UI plan](terminal-ui-plan.md), newest last. Each
entry says what was done, how it was checked and anything that differs from
the plan.

## 2026-12-11 · Phase 0 and phase 1: housekeeping and shared foundation (26.12.1103)

**Done**

- The work in progress was already committed on `main`. Work continues on the
  `terminal-ui` branch.
- Added `insta` as a dev-dependency for snapshot tests.
- `COLUMNS` sets the output width when stdout isn't a terminal, so tests and
  pipes can ask for an 80-column year view.
- The hidden `RCAL_TODAY=YYYY-MM-DD` variable pins today's date for tests.
- Split the renderer into modules:
  - `text.rs`: `Span { text, role }` and `Line`, which tracks visible width
    and encodes ANSI only at output (`to_ansi`).
  - `theme.rs`: `Color`, `Palette` and the semantic `Role` enum. Renderers no
    longer pick colours.
  - `calendar.rs`: `HolidaySet` (a `BTreeMap` replacing the linear scan per
    cell), `Day` and `MonthGrid`, including the ISO week of each row's Thursday.
  - `render/{mod,grid,footer}.rs`: page layout, month panels and the footer.

**Checked**

- Output is byte-for-byte identical to the previous build for 80 combinations:
  10 argument sets × `nb_NO`/`en_US` × plain/truecolor.
- The existing 11 integration tests pass unchanged. clippy and rustfmt are clean.

## 2026-12-11 · Phase 2: Option A, refined classic (26.12.1104)

**Done**

- **Grid geometry and today marker.** A day's number always starts at a fixed
  column. Markers use only the gap columns beside it: `▐11▌` pill (colour and
  UTF-8), ` 11 ` block (colour without UTF-8, or `TERM=linux`), `[11]`, `25*`
  and `{25}` in plain text. The `◂ ◦ ⟐` glyphs and the `◂ Today` legend are
  gone.
- **Colour roles** follow the plan's table, in theme (ANSI slots) and truecolor
  palettes. The truecolor red and blue are mid-tones so they also read on light
  backgrounds.
- **Red days by locale:** `DayTone` and `tones_for_region` in `locale.rs`,
  starting with NO, SE, DK, FI, IS, FO, AX and GL. Other locales mute weekends
  only. `AGENTS.md` now explains how to add regions.
- **Header:** the title is left-aligned, with `Fri 11` or `W50 · Fri 11` on the
  right when the month contains today. In ncal the week is dropped when it
  won't fit. The horizontal and vertical dividers are gone. Week numbers form
  a faint gutter, and the current week is amber.
- **Adjacent-month days** fill each week in colour only. Plain output keeps
  blanks.
- **Compact year view:** 3-column cells; three months fit across 80 columns
  (76 with `-w`). Month titles use the `MonthName` role.
- **Holiday list:** `Fr 25 Dec  Christmas Day  in 14 days`, with weekdays, an
  unpadded day, the year when the range crosses years, and relative times for
  0–60 days ahead.
- Updated the README's colour and marker section.

**Checked**

- 19 integration tests, rewritten for the new look, plus 10 insta snapshots
  (5 views × plain/truecolor, pinned to 2026-12-11 at 80 columns). They include:
  - markers never move a number: plain output with every marker stripped must
    equal an unmarked view, over 5 views × 5 dates, including today on a
    holiday and today in the last column;
  - red Sundays follow the locale, and adjacent days appear only in colour;
  - the year view fits 80 columns, with and without `-w`;
  - the 60-day window for relative times.
- 3 unit tests for locale tones (Nordic locales, others, and `--week-start`
  not changing tones). clippy and rustfmt are clean.

**Differences from the plan**

- Steps 2 and 3 of the release order (look, then compact year and holiday list)
  shipped as one release, because the new geometry and the compact year share
  the same cell code.
- `LocaleExpander::new_common` doesn't expand a bare `nb` to `nb-Latn-NO`, so
  `nb` got neither a region nor the right week data. Switched to
  `new_extended`. The release binary is about 1.4 MB.
- ISO week numbers are no longer zero-padded (` 1`, not `01`), matching the
  mockups.
- In the compact plain year view, a holiday's `*` and today's `[` can need the
  same gap. Today wins, so the `*` is dropped (`25{26}27`). In colour there's
  no conflict.
- In plain output, the holiday heading says `(marked *)` to explain the marker.

## 2026-12-11 · Phase 3: Option C, linear year (26.12.1105)

**Done**

- `Layout::Linear`, with `--layout linear` and `-L`. It conflicts with
  `-N`/`-C`/`--layout`, like the other shortcuts.
- `rcal -L` alone shows the current month and the next 11 (an implicit `-A 11`
  when no month, `-B` or `-A` is given). `-L -y YEAR`, `MONTH YEAR` and
  `-B`/`-A` select other ranges.
- `render/linear.rs` puts one row per month on a shared weekday axis, with the
  number of columns taken from the range (37 for a whole year).
  - The starting year sits in the header's label area, and a dim year line
    appears before each January when the range crosses years.
  - Each cell's leading gap is also the previous cell's trailing gap. Today's
    opening marker outranks a closing marker or a `*`.
  - Past days use a new `Past` role. Holidays stay red even when past.
  - Weekend columns are banded in truecolor using a new `band` flag on `Span`;
    theme mode has no bands.
  - The legend uses the real styles (colour only), followed by a summary:
    `12 holidays · 20 days left in 2026`.
- Narrow terminals: when stdout is a terminal narrower than required, rcal
  prints the same months as a compact classic grid, with a note on stderr.
  Piped output always gets the linear layout.
- Refactor: `View::render` builds `Vec<Line>` for every layout, and the grid
  code moved into `View::grid`. A `Target { width, terminal }` replaces the
  bare width.

**Checked**

- 4 new integration tests (default range and year lines, the column alignment of
  1 January 2026, today/holiday/past/band styling, flag conflicts) and 2 new
  snapshots (`-L --holidays no`, plain and truecolor). A unit test covers
  `fits`/`width`.
- The fallback was checked by hand in a pseudo-terminal: at 80 columns the note
  and compact grid appear, and when piped the linear layout is printed.
- 23 integration and 4 unit tests pass. clippy and rustfmt are clean.

**Differences from the plan**

- The plan said 117 columns. The real requirement is 118, because today's
  right cap can sit one column past the last cell. The fit check uses 118 so a
  Sunday "today" never wraps.
- The fallback grid uses the compact density, so 12 months fit three across in
  80 columns. When the today summary doesn't fit the narrow title, it's left
  out.
