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
