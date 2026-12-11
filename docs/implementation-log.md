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
