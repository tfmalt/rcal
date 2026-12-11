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

## 2026-12-11 · Phase 4: Option B, interactive pane and picker (26.12.1106)

**Done**

- **Feature and flags:** `ratatui` 0.30 (crossterm backend) behind the `tui`
  cargo feature, on by default. New flags: `-i`/`--interactive` and
  `--format <strftime>` (requires `-i`, default `%Y-%m-%d`). A build without the
  feature compiles cleanly, and its `rcal -i` explains how to get interactive
  mode.
- **`tui/app.rs`:** the state (`cursor`, `today`, `Screen`, layout, week numbers,
  help, exit) and a pure `update(key)`. It handles every key in the plan,
  clamps month moves to the last day of the month and keeps the cursor within
  years 1–9999.
- **`tui/ui.rs`:** drawing with ratatui.
  - Month pane in a rounded frame titled `‹ December 2026 ›`, and a details pane
    with the full date, ISO week, day of the year, distance from today,
    holidays on the date and the next three holidays.
  - At least 76×15: both panes. At least 40×12: the month plus a one-line
    summary. Smaller: a "Terminal too small" message.
  - Year view (`y`) scrolls by whole bands so the cursor's band starts at the
    top. The linear layout (`n`) falls back to the year view, with a note in the
    title, when the terminal is too narrow.
  - The key strip shows as many hints as fit, most important first. `?` opens
    a help overlay.
- **`tui/style.rs`** converts rcal's styled lines into ratatui spans by parsing
  the palette's own SGR codes, so colours match printed output exactly. With
  no colour it uses attributes only (reverse, bold, underline).
- **Shared rendering:** a new `Cursor` role and `Day::selected`. The grid and
  linear renderers frame the selected day in the cursor colour, and today
  keeps its amber inside the frame. The render API gained `month_lines`,
  `month_width`, `year_lines` and `linear_lines`.
- **Terminal handling:** the UI draws on `/dev/tty`, so stdout can be captured.
  It uses the alternate screen, hides the cursor and restores the terminal on
  exit and on panic (with a panic hook). The clock is checked every 30 seconds,
  so today moves forward at midnight.
- **Picker and exit status:** Enter prints the date in `--format` and exits 0.
  `q` and Esc print nothing and exit 0. Ctrl-C exits 130. No terminal → stderr
  message, exit 1. An invalid `--format` is rejected before the terminal is
  touched.
- README: interactive mode section, key table, picker usage and the feature
  flag.

**Checked**

- 6 unit tests for `update()` (movement, month and year clamping, year
  1/9999 limits, toggles, help swallowing a key, all three exits). One unit
  test for the SGR parser.
- 8 `TestBackend` snapshots: two panes (cursor on today and on another day),
  50×14 ncal with weeks, 30×8 too small, year view scrolled to November, linear
  at 124 columns, linear falling back at 80, and the help overlay.
- Ran end to end in a pseudo-terminal with stdout piped:
  - arrows + Enter → `2026-12-19`, exit 0;
  - `]` + Enter with `--format %d.%m.%Y` → `11.01.2027`;
  - `q` and Esc → no output, exit 0;
  - Ctrl-C → exit 130;
  - toggles under `-L 2 2027` → `2027-02-01`.
  Every run entered and left the alternate screen.
- No terminal: `rcal: --interactive needs a terminal`, exit 1.
- 17 unit and 25 integration tests pass with default features; 4 unit and
  25 integration tests pass with `--no-default-features`. clippy is clean for
  both, and rustfmt is clean.
- Release binary: 1.36 MB → 1.82 MB with `tui` (+0.46 MB, less than the
  roughly 1 MB the plan estimated).

**Differences from the plan**

- The plan had `-i` conflict with `--color never`. Instead, `--color never`
  (and `NO_COLOR`) give a monochrome UI that uses reverse video. That is more
  useful and still respects the request for no colour.
- Interactive colour is detected for the terminal, not for stdout:
  `COLORTERM=truecolor`/`24bit` gives the truecolor palette, and otherwise
  theme colours are used.
- Steps 5 and 6 of the release order (TUI core and picker) shipped together;
  the picker was a few lines on top of the exit handling.
- The year view doesn't clamp its scroll to the last line. It prefers starting
  at a band boundary and leaves blank space below, rather than cutting a band
  in half at the top.
- Holidays that the TUI loads for neighbouring years are left out of the
  linear legend's count. `linear_lines` builds its own set for the year shown.

## 2026-12-11 · Status

Phases 0–4 are done on the `terminal-ui` branch, in four releases
(26.12.1103 to 26.12.1106). The branch hasn't been pushed or merged.

**Not done**

- Phase 5 (polish) is optional in the plan and waits for user feedback:
  `--today-style`, a config file, a light-background palette, shell completions
  and a man page.

**Still needs a human eye**

- Colours were checked as escape sequences and ratatui buffers, not by
  looking at a real terminal. Before merging, try a dark and a light theme and
  check:
  - the pill's half-block caps line up in your font;
  - the truecolor weekend band (`#24272e`) and faint greys read well;
  - theme mode's `90` (bright black) weekends are visible in your palette.

## 2026-12-11 · Round pill for Nerd Fonts (26.12.1107)

Requested after the main phases: when the terminal uses a Nerd Font, round
today's pill with the semicircle glyphs instead of half blocks.

**Done**

- New `TodayStyle::Round`, with caps U+E0B6 and U+E0B4 (Powerline extra
  symbols, left and right half circle). `TodayStyle::caps()` now supplies the
  caps for both pill styles, so the grid, linear layout, legend and TUI share
  one source.
- Turned on by `RCAL_NERD_FONT=1` (also `true`, `yes`, `on`). A terminal can't
  report its font, so this can't be detected automatically, and an environment
  variable suits a setting that belongs to the terminal rather than to each
  command. It only applies where the half-block pill would: in colour and
  with a UTF-8 locale. Plain output keeps `[11]` and consoles keep the block.
- README: how to turn it on.

**Checked**

- An integration test checks the exact escape sequence, that the visible
  layout matches the half-block pill once the caps are removed, and that plain
  and non-UTF-8 output ignore the setting.
- A unit test confirms the private-use caps measure one column, as the grid
  geometry needs.
- Test runs clear `RCAL_NERD_FONT`, so a developer's own shell setting can't
  change results.
- 18 unit and 26 integration tests pass. clippy and rustfmt are clean.

**Still needs a human eye**

- How the semicircles look against the amber background depends on the font.
  Nerd Font "Mono" variants fit them to one cell; with other variants they may
  overhang slightly.

## 2026-12-11 · Teal muted tones, tuned for dark and light backgrounds (26.12.1108)

Requested after review: the greys and faint greys were too dark. Use a dark
teal instead, slightly lighter on dark backgrounds and slightly darker on
light ones.

**Done**

- **Truecolor palette.** `Palette::TrueColor` now carries a `Background`
  (`Dark` or `Light`). Every role has a dark and a light value.

  | Role | Dark background | Light background |
  |---|---|---|
  | Weekday labels, secondary text | `#5ea8a6` | `#266866` |
  | Weekends | `#80c0bd` | `#185856` |
  | Week numbers | `#4e9290` | `#347674` |
  | Adjacent and past days | `#3e7a78` | `#3c7674` |
  | Linear weekend band | `#183030` | `#deeeed` |
  | Interactive cursor | ink on `#80c0bd` | white on `#266866` |

  On light backgrounds the red (`#c43229`), blue (`#2563ce`) and the amber
  current-week text (`#a66a12`) also darken to keep their contrast. Today's
  amber pill is the same in both.
- **Theme (ANSI) palette.** The `2`, `90` and `2;90` greys are replaced by the
  terminal's cyan (`36`), with `2;36` for adjacent and past days. A theme
  picks its own cyan for its background, so this mode follows dark and light
  themes by itself.
- **Detection (`Background::detect`):**
  1. `RCAL_THEME=dark|light`;
  2. when a terminal is attached, its answer to an OSC 10/11 colour query
     (new dependency `terminal-colorsaurus` 1.0);
  3. `COLORFGBG` (background slots 7 and 9–15 are light);
  4. dark.
  Piped output never queries. Interactive mode queries before entering raw
  mode.

**Checked**

- Unit tests:
  - `RCAL_THEME` and `COLORFGBG` parsing;
  - every muted role is teal, lighter on dark than on light;
  - the faintest tone recedes most in both variants.
- Integration test:
  - the dark and light values appear in output;
  - `COLORFGBG=0;15` picks the light palette when piped;
  - ANSI output no longer uses grey codes.
- Test runs pin `RCAL_THEME=dark` and clear `COLORFGBG`, so a developer's own
  terminal can't change results. The truecolor snapshots were regenerated.
- Pseudo-terminal timing:
  - a terminal that answers as light → light palette in 0.02 s;
  - `RCAL_THEME=dark` → no query;
  - a terminal that never answers → 1.0 s wait (the library's default
    timeout), then dark.
- 20 unit and 27 integration tests pass. clippy and rustfmt are clean with
  default features and with `--no-default-features`.

**Notes**

- The detection timeout stays at the library's 1 s default, because SSH
  sessions can be slow to answer. Terminals that answer DA1 but not the colour
  query are detected as unsupported straight away. Only terminals that answer
  neither pay the wait, and `RCAL_THEME` avoids it.
- Default output (`--color auto` in a terminal) uses the theme palette, so it
  gets cyan rather than the exact teal shades. The exact shades need
  `--color always`, or interactive mode in a truecolor terminal.

## 2026-12-11 · rcal's own theme by default, terminal colours on request (26.12.1109)

Requested after review: Ghostty themes remap the ANSI colour names, so what
rcal asks for as cyan shows up as orange. rcal should ship its own theme and
offer the terminal's colours as an explicit choice.

**Done**

- New `--theme rcal|terminal` (with `system` as an alias for `terminal`),
  also set by `RCAL_THEME` through clap's `env` feature. The default is `rcal`.
- **Choosing the colour depth.** `--color` now only decides whether to use
  colour. The palette depends on the theme and what the terminal supports:
  - `rcal` + 24-bit → `Palette::TrueColor(background)`;
  - `rcal` + 256 colours → new `Palette::Ansi256(background)`, which maps
    every 24-bit code to the nearest xterm-256 entry (colour cube or grey
    ramp);
  - `rcal` + 16 colours → the terminal's colours, because rcal's tones can't
    be shown;
  - `terminal` → `Palette::Terminal` (renamed from `Theme`).
  The depth comes from `supports-color` on stdout for printed output, and on
  stderr (or `COLORTERM`/`TERM`) for interactive mode. `--color always` without
  a terminal assumes 24-bit.
- **Renamed variable.** The background override moved from `RCAL_THEME` to
  `RCAL_BACKGROUND`, freeing `RCAL_THEME` for the theme choice. The old name
  existed only on this branch and was never released.
- **Background only when needed.** The background is now looked up only when
  rcal's palette is used, so `--theme terminal` never queries the terminal.
- **Shared code.** `Palette::code`/`band` return `Cow<str>`, since 256-colour
  codes are computed. The TUI's SGR parser understands `38;5;n`/`48;5;n`.
- README: colour section rewritten, with a new "Themes" subsection.

**Checked**

- Unit tests:
  - the 256-colour mapping (black, white, a pure teal, mid grey, combined
    attribute codes, and rcal's weekend teal → entry 109, `#87afaf`);
  - the TUI parser reads 256-colour codes.
- Integration test:
  - `--theme terminal`, `--theme system` and `RCAL_THEME=terminal` give
    identical ANSI output, with Saturday in `36` and no 24-bit or 256 codes;
  - the default emits 24-bit codes;
  - unknown theme names are rejected.
- In a pseudo-terminal:
  - Ghostty-like (`COLORTERM=truecolor`) → 24-bit;
  - `TERM=xterm-256color` → 256;
  - `TERM=xterm` → ANSI;
  - `--theme terminal` and `RCAL_THEME=system` → ANSI;
  - `NO_COLOR` → plain.
- 21 unit and 28 integration tests pass with default features; 8 unit and 28
  integration tests pass without them. clippy and rustfmt are clean.

**Behaviour change**

- Default output in a terminal now uses rcal's palette instead of the ANSI
  theme colours. This reverses the original README's "terminal theme colours
  by default", as requested. `RCAL_THEME=terminal` restores it.

## 2026-12-11 · Phase 5: `--today-style` and `--background` (26.12.1110)

Continuing with phase 5. The light-background palette from that phase was
already done in 26.12.1108.

**Done**

- `--today-style auto|round|pill|block|bracket` (env `RCAL_TODAY_STYLE`).
  `auto` keeps the previous detection: a pill in colour, round with
  `RCAL_NERD_FONT=1`, a block without UTF-8, brackets without colour.
  Explicit pill styles need colour, so plain output always uses brackets.
  `bracket` also works in colour, with the brackets around a coloured number.
  The interactive view honours the choice too; with no colour it still
  defaults to reverse-video blocks.
- `--background auto|dark|light` (env `RCAL_BACKGROUND`). The variable now
  goes through clap like every other setting instead of being read by hand in
  `theme.rs`. `Background::detect` takes the choice as an argument, which
  makes it testable.

**Checked**

- A unit test covers the today-style rules (explicit choices in colour;
  brackets whenever there is no colour).
- Integration tests:
  - each style's escape sequence;
  - `--today-style pill` overrides `RCAL_NERD_FONT`;
  - `RCAL_TODAY_STYLE` matches the flag, and `round` without colour still
    brackets;
  - an unknown style is rejected;
  - `--background light` matches `RCAL_BACKGROUND=light`.
- 22 unit and 30 integration tests pass. clippy and rustfmt are clean in both
  feature builds.

**Difference from the plan**

- The plan said to wait for user reports before adding `--today-style`. It's
  added now as part of finishing the plan, and also so the config file (next)
  has a key for it.

## 2026-12-11 · Phase 5: config file (26.12.1111)

**Done**

- **`src/config.rs`.** The file is `~/.config/rcal/config.toml`, or
  `$XDG_CONFIG_HOME/rcal/config.toml`. `RCAL_CONFIG` points to another file,
  and an empty value turns the file off. Each key is a long option's name:
  `layout`, `week-start`, `week`, `holidays`, `color`, `theme`, `background`,
  `today-style`, `format`. Choices are validated with each option's own clap
  `ValueEnum`, so aliases work (`holidays = "no"`, `theme = "system"`) and
  error messages list the possible values.
- **Precedence:** command line > environment variable > config file >
  built-in default. `main` now parses `ArgMatches` and fills in only the
  settings whose `value_source` is the default. A layout from the file gives
  way to `-N`, `-C` and `-L`.
- **`--no-week`**, so the command line can turn off week numbers that the file
  switches on. `-w` and `--no-week` override each other, and the last one wins.
- **Errors:** an unknown key, an invalid value, a wrong type or a TOML syntax
  error → `rcal: <path>: <message>` on stderr, exit 2. Every value is checked,
  even ones the command line overrides. A missing file is not an error.
- New dependency: `toml` 1.2, parser only (no writer).
- README: a configuration section with a full example.

**Checked**

- Unit tests for reading choices, flags and strings, and for each kind of
  mistake.
- Integration tests:
  - a config file gives the same output as the equivalent flags, both through
    `RCAL_CONFIG` and through `XDG_CONFIG_HOME`;
  - precedence (`-C`, `--layout`, `--no-week`, `RCAL_THEME` over the file,
    the last of `-w`/`--no-week` wins);
  - each error type exits 2 with the path, and a missing file is fine.
- Test runs set `RCAL_CONFIG=""`, so a developer's own config can't change
  results.
- 24 unit and 33 integration tests pass with default features; 11 unit and 33
  integration tests pass without them. clippy and rustfmt are clean.

## 2026-12-11 · Phase 5: shell completions and man page (26.12.1112)

**Done**

- `--completions <SHELL>` prints a completion script for bash, zsh, fish,
  elvish or powershell, using `clap_complete`. Option values (layouts, themes,
  countries…) complete too.
- `--man` prints a roff manual page. clap_mangen generates the name, synopsis,
  options and version. rcal adds ENVIRONMENT, FILES, EXIT STATUS and SEE ALSO
  sections, which `--help` has no room for.
- Both are generated at runtime instead of in `build.rs`, so they always
  match the binary and packagers need no extra build step. Both run before
  the config file is read, so a broken config can't stop them. A closed pipe
  (`rcal --man | head`) exits quietly.
- README: an install snippet for each shell and for the man page.

**Checked**

- An integration test covers:
  - all five shells mention `today-style`;
  - zsh completes values;
  - the man page has all its sections;
  - `RCAL_THEME` in the environment doesn't change the output;
  - an unknown shell is rejected.
- The man page renders cleanly with `mandoc -T utf8`. Its only warnings are
  about clap_mangen's own `.br`/`.sp` spacing.
- 24 unit and 34 integration tests pass with default features; 11 unit and 34
  integration tests pass without them. clippy and rustfmt are clean in both
  builds.

**Problems found**

- First version: both flags were `exclusive = true`, so other arguments would
  be rejected. The test caught that clap counts environment-sourced values as
  arguments: anyone with `RCAL_THEME` or `RCAL_BACKGROUND` in their profile
  would have got a usage error. The flags are now ordinary options; when they
  are present the other arguments are ignored.

## 2026-12-11 · Status: plan complete

Every phase in `docs/terminal-ui-plan.md` is done on `terminal-ui`
(26.12.1103 to 26.12.1112). The branch hasn't been pushed or merged.

**Still needs a human eye before merging**

- The Nerd Font round pill and half-block caps in your font.
- rcal's teal palette on a light background (dark was checked in Ghostty).
- The 256-colour fallback in a terminal without truecolor (e.g. Terminal.app).
- The interactive view (`rcal -i`) at a few window sizes.

## 2026-12-11 · Year-view month names in plain bold (26.12.1113)

Reported after review: `rcal -y 2026` printed the month names in blue. That
followed the plan (§2.2, the `MonthName` role, bold `#4f8ef7`). But after the
switch to teal, it was the only blue in rcal's palette, and with
`--theme terminal` it used ANSI blue, which themes can remap.

**Done**

- Removed the `MonthName` role. Year-view month names now use `Title` (bold in
  the default foreground colour), like the single-month title, the year
  heading and the holiday heading. The year grid's layout is enough to set the
  months apart.

**Checked**

- Only the four month-name rows of the `year_truecolor` snapshot changed.
- 24 unit and 34 integration tests pass with default features; 11 unit and 34
  integration tests pass without them. clippy and rustfmt are clean.
