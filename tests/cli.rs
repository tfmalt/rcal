use std::process::{Command, Output};

/// A date with no holidays nearby, so ordinary tests don't depend on the clock.
const QUIET_TODAY: &str = "2026-06-10";
const RED: &str = "38;2;229;83;75";

fn run(env: &[(&str, &str)], args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_rcal"));
    command
        .env_remove("COLUMNS")
        .env_remove("NO_COLOR")
        .env_remove("RCAL_NERD_FONT")
        .env_remove("COLORFGBG")
        .env_remove("RCAL_THEME")
        .env_remove("RCAL_TODAY_STYLE")
        .env("RCAL_CONFIG", "")
        .env("RCAL_BACKGROUND", "dark")
        .env("RCAL_TODAY", QUIET_TODAY);
    for (key, value) in env {
        command.env(key, value);
    }
    command.args(args).output().unwrap()
}

fn rcal(locale: &str, args: &[&str]) -> Output {
    run(&[("LC_ALL", locale)], args)
}

fn output_of(output: Output) -> String {
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

fn calendar(locale: &str, args: &[&str]) -> String {
    output_of(rcal(locale, args))
}

fn calendar_on(today: &str, locale: &str, args: &[&str]) -> String {
    output_of(run(&[("LC_ALL", locale), ("RCAL_TODAY", today)], args))
}

#[test]
fn weekday_order_follows_locale_and_accepts_an_override() {
    let month = calendar("nb_NO.UTF-8", &["2", "2024"]);
    assert_eq!(month.lines().nth(1), Some(" Mo  Tu  We  Th  Fr  Sa  Su"));
    assert!(month.ends_with(" 26  27  28  29\n"));
    assert!(!month.contains('\x1b'));

    let month = calendar("en_US.UTF-8", &["2", "2024"]);
    assert_eq!(month.lines().nth(1), Some(" Su  Mo  Tu  We  Th  Fr  Sa"));

    let month = calendar("en_US.UTF-8", &["2", "2024", "--week-start", "monday"]);
    assert_eq!(month.lines().nth(1), Some(" Mo  Tu  We  Th  Fr  Sa  Su"));
}

#[test]
fn month_title_is_left_aligned_and_summarises_today() {
    let month = calendar_on("2026-12-11", "nb_NO.UTF-8", &[]);
    assert_eq!(month.lines().next(), Some(" December 2026       Fri 11"));

    let month = calendar_on("2026-12-11", "nb_NO.UTF-8", &["-w"]);
    assert_eq!(month.lines().next(), Some("December 2026     W50 · Fri 11"));

    // ncal is too narrow for both, so the week number is dropped.
    let month = calendar_on("2026-12-11", "nb_NO.UTF-8", &["-N", "-w"]);
    assert_eq!(month.lines().next(), Some("December 2026       Fri 11"));

    let month = calendar_on("2026-12-11", "nb_NO.UTF-8", &["1", "2027"]);
    assert_eq!(month.lines().next(), Some(" January 2027"));
}

#[test]
fn ncal_keeps_the_empty_week_columns_before_the_first_of_a_month() {
    let month = calendar("nb_NO.UTF-8", &["8", "2026", "--layout", "ncal"]);
    assert_eq!(month.lines().nth(1), Some("Mo       3  10  17  24  31"));
    assert_eq!(month.lines().nth(6), Some("Sa   1   8  15  22  29"));
}

#[test]
fn today_is_marked_without_moving_numbers() {
    let plain = calendar_on("2026-12-11", "nb_NO.UTF-8", &[]);
    assert_eq!(plain.lines().nth(3), Some("  7   8   9  10 [11] 12  13"));

    let sunday = calendar_on("2026-12-27", "nb_NO.UTF-8", &[]);
    assert_eq!(sunday.lines().nth(5), Some(" 21  22  23  24  25  26 [27]"));

    let single = calendar_on("2026-12-06", "nb_NO.UTF-8", &[]);
    assert_eq!(single.lines().nth(2), Some("      1   2   3   4   5 [ 6]"));

    let pill = calendar_on("2026-12-11", "nb_NO.UTF-8", &["--color", "always"]);
    assert!(pill.contains(
        "\x1b[38;2;242;184;75m▐\x1b[0m\x1b[1;38;2;27;29;34;48;2;242;184;75m11\x1b[0m\x1b[38;2;242;184;75m▌\x1b[0m"
    ));

    // Without a UTF-8 locale the gaps share the background instead.
    let block = output_of(run(
        &[("LC_ALL", "C"), ("RCAL_TODAY", "2026-12-11")],
        &["--color", "always"],
    ));
    let today = "\x1b[1;38;2;27;29;34;48;2;242;184;75m";
    assert!(block.contains(&format!("{today} \x1b[0m{today}11\x1b[0m{today} \x1b[0m")));
}

#[test]
fn nerd_fonts_get_a_round_pill_in_the_same_columns() {
    let env = |nerd: &'static str| {
        [
            ("LC_ALL", "nb_NO.UTF-8"),
            ("RCAL_TODAY", "2026-12-27"),
            ("RCAL_NERD_FONT", nerd),
        ]
    };
    let args = ["--color", "always", "--holidays", "no"];
    let round = output_of(run(&env("1"), &args));
    assert!(round.contains(
        "\x1b[38;2;242;184;75m\u{e0b6}\x1b[0m\x1b[1;38;2;27;29;34;48;2;242;184;75m27\x1b[0m\x1b[38;2;242;184;75m\u{e0b4}\x1b[0m"
    ));

    // Same layout as the half-block pill once the escapes and caps are removed.
    let visible = |text: &str| -> String {
        let mut out = String::new();
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            if c == '\x1b' {
                chars.by_ref().find(|c| *c == 'm');
            } else {
                out.push(match c {
                    '▐' | '▌' | '\u{e0b6}' | '\u{e0b4}' => ' ',
                    c => c,
                });
            }
        }
        out
    };
    let half = output_of(run(&env("0"), &args));
    assert!(half.contains('▐'));
    assert_eq!(visible(&round), visible(&half));

    // Without color or UTF-8 there is no pill to round.
    assert!(output_of(run(&env("1"), &args[2..])).contains("[27]"));
    let console = output_of(run(
        &[
            ("LC_ALL", "C"),
            ("RCAL_TODAY", "2026-12-27"),
            ("RCAL_NERD_FONT", "1"),
        ],
        &args,
    ));
    assert!(!console.contains('\u{e0b6}'));
}

#[test]
fn today_style_can_be_chosen() {
    let today = |extra: &[&str], env: &[(&str, &str)]| {
        let mut args = vec!["--color", "always"];
        args.extend(extra);
        let mut all = vec![("LC_ALL", "nb_NO.UTF-8"), ("RCAL_TODAY", "2026-12-11")];
        all.extend(env);
        output_of(run(&all, &args))
    };
    let amber = "\x1b[38;2;242;184;75m";
    let pill = "1;38;2;27;29;34;48;2;242;184;75m";
    assert!(today(&["--today-style", "round"], &[]).contains(&format!("{amber}\u{e0b6}")));
    assert!(
        today(&["--today-style", "pill"], &[("RCAL_NERD_FONT", "1")])
            .contains(&format!("{amber}▐"))
    );
    assert!(
        today(&["--today-style", "block"], &[])
            .contains(&format!("\x1b[{pill} \x1b[0m\x1b[{pill}11"))
    );
    let bracket = today(&["--today-style", "bracket"], &[]);
    assert!(bracket.contains(&format!("[\x1b[{pill}11\x1b[0m]")));
    assert_eq!(today(&[], &[("RCAL_TODAY_STYLE", "bracket")]), bracket);

    // The pill styles need color; plain output keeps brackets.
    let plain = calendar_on("2026-12-11", "nb_NO.UTF-8", &["--today-style", "round"]);
    assert!(plain.contains("[11]"));
    assert!(
        !rcal("nb_NO.UTF-8", &["--today-style", "oval"])
            .status
            .success()
    );
}

#[test]
fn background_can_be_chosen_with_a_flag() {
    let args = ["6", "2026", "--color", "always"];
    let mut light = args.to_vec();
    light.extend(["--background", "light"]);
    assert_eq!(
        calendar("en_US.UTF-8", &light),
        output_of(run(
            &[("LC_ALL", "en_US.UTF-8"), ("RCAL_BACKGROUND", "light")],
            &args
        ))
    );
    assert!(calendar("en_US.UTF-8", &light).contains("38;2;24;88;86m6"));
}

#[test]
fn markers_only_use_the_gaps_between_numbers() {
    // Strip every marker from plain output and compare with the same view
    // on a day far away and without holidays: the numbers must not move.
    fn grid(text: &str) -> Vec<String> {
        text.lines()
            .skip(1) // the title, whose today summary differs
            .take_while(|line| !line.starts_with(" Holidays"))
            .map(|line| {
                line.replace(['[', ']', '{', '}', '*'], " ")
                    .trim_end()
                    .to_owned()
            })
            .filter(|line| !line.is_empty())
            .collect()
    }
    let cases: &[&[&str]] = &[
        &["12", "2026"],
        &["12", "2026", "-w"],
        &["12", "2026", "-N"],
        &["--year", "2026"],
        &["5", "2027", "-N", "-w"],
    ];
    for args in cases {
        let unmarked = calendar_on("1999-01-01", "nb_NO.UTF-8", args);
        let mut with_holidays = args.to_vec();
        with_holidays.extend(["--holidays", "no"]);
        for today in [
            "2026-12-06",
            "2026-12-25",
            "2026-12-26",
            "2026-12-27",
            "2027-05-17",
        ] {
            let marked = calendar_on(today, "nb_NO.UTF-8", &with_holidays);
            assert_eq!(grid(&marked), grid(&unmarked), "{today} {args:?}");
        }
    }
}

#[test]
fn holidays_are_red_bold_and_underlined_and_starred_without_color() {
    let month = calendar(
        "nb_NO.UTF-8",
        &["4", "2024", "--holidays", "norway", "--color", "always"],
    );
    // Easter Monday, 1 April 2024.
    assert!(
        month
            .lines()
            .nth(2)
            .unwrap()
            .contains(&format!("\x1b[1;4;{RED}m1\x1b[0m"))
    );

    let plain = calendar("nb_NO.UTF-8", &["5", "2027", "--holidays", "no"]);
    assert_eq!(plain.lines().nth(5), Some(" 17* 18  19  20  21  22  23"));
    assert!(plain.contains(" Holidays · Norway (marked *)\n"));
}

#[test]
fn red_sundays_follow_the_locale() {
    let norway = calendar("nb_NO.UTF-8", &["6", "2026", "--color", "always"]);
    assert!(
        norway
            .lines()
            .nth(1)
            .unwrap()
            .ends_with(&format!("\x1b[{RED}mSu\x1b[0m"))
    );
    assert!(norway.contains(&format!("\x1b[{RED}m7\x1b[0m")));

    let us = calendar("en_US.UTF-8", &["6", "2026", "--color", "always"]);
    assert!(!us.contains(RED));
    assert!(us.contains("\x1b[38;2;128;192;189m7\x1b[0m"));
}

#[test]
fn muted_tones_are_teal_and_follow_the_background() {
    let args = ["6", "2026", "--color", "always"];
    let theme = |env: &[(&str, &str)]| {
        let mut all = vec![("LC_ALL", "en_US.UTF-8")];
        all.extend(env);
        output_of(run(&all, &args))
    };
    // Saturday 6 June: weekend teal, lighter on dark and darker on light.
    let dark = theme(&[]);
    assert!(dark.contains("\x1b[38;2;128;192;189m6\x1b[0m"));
    let light = theme(&[("RCAL_BACKGROUND", "light")]);
    assert!(light.contains("\x1b[38;2;24;88;86m6\x1b[0m"));
    assert!(light.contains("\x1b[38;2;38;104;102mMo\x1b[0m"));

    // Without RCAL_BACKGROUND, piped output falls back to COLORFGBG.
    let fallback = output_of(
        Command::new(env!("CARGO_BIN_EXE_rcal"))
            .env_clear()
            .env("LC_ALL", "en_US.UTF-8")
            .env("RCAL_TODAY", QUIET_TODAY)
            .env("COLORFGBG", "0;15")
            .args(args)
            .output()
            .unwrap(),
    );
    assert_eq!(fallback, light);
}

#[test]
fn terminal_theme_uses_the_terminals_own_ansi_colors() {
    // Themes can remap ANSI slots (cyan may be orange), so this is opt-in.
    let args = ["6", "2026", "--color", "always"];
    let rcal_theme = calendar("en_US.UTF-8", &args);
    assert!(rcal_theme.contains("38;2;"));

    let mut terminal = args.to_vec();
    terminal.extend(["--theme", "terminal"]);
    let ansi = calendar("en_US.UTF-8", &terminal);
    assert!(!ansi.contains("38;2;") && !ansi.contains("38;5;"));
    assert!(
        ansi.contains("\x1b[36m6\x1b[0m"),
        "Saturday in the terminal's cyan"
    );

    terminal.pop();
    terminal.push("system");
    assert_eq!(calendar("en_US.UTF-8", &terminal), ansi);

    let from_env = output_of(run(
        &[("LC_ALL", "en_US.UTF-8"), ("RCAL_THEME", "terminal")],
        &args,
    ));
    assert_eq!(from_env, ansi);
    assert!(!rcal("en_US.UTF-8", &["--theme", "sepia"]).status.success());
}

#[test]
fn adjacent_month_days_fill_the_grid_only_with_color() {
    let colored = calendar("nb_NO.UTF-8", &["12", "2026", "--color", "always"]);
    assert!(
        colored
            .lines()
            .nth(2)
            .unwrap()
            .starts_with(" \x1b[38;2;62;122;120m30\x1b[0m")
    );
    let plain = calendar("nb_NO.UTF-8", &["12", "2026"]);
    assert!(plain.lines().nth(2).unwrap().starts_with("      1"));
}

#[test]
fn layout_shortcuts_match_long_options_and_cannot_be_combined() {
    let locale = "nb_NO.UTF-8";
    for (short, layout) in [("-N", "ncal"), ("-C", "classic")] {
        assert_eq!(
            calendar(locale, &["8", "2026", short]),
            calendar(locale, &["8", "2026", "--layout", layout]),
        );
        assert!(!rcal(locale, &[short, "--layout", layout]).status.success());
    }
    assert!(!rcal(locale, &["-NC"]).status.success());
}

#[test]
fn iso_week_numbers_follow_the_week_axis_across_new_year() {
    let classic = calendar("nb_NO.UTF-8", &["1", "2021", "-w"]);
    assert_eq!(
        classic.lines().nth(1),
        Some("    Mo  Tu  We  Th  Fr  Sa  Su")
    );
    assert!(classic.lines().nth(2).unwrap().starts_with("53 "));
    assert!(classic.lines().nth(3).unwrap().starts_with(" 1 "));

    let ncal = calendar("nb_NO.UTF-8", &["1", "2021", "-N", "--week"]);
    assert_eq!(ncal.lines().nth(1), Some("    53   1   2   3   4"));
    assert!(ncal.lines().nth(2).unwrap().starts_with("Mo       4"));
}

#[test]
fn sunday_start_uses_the_week_of_thursday() {
    let month = calendar("en_US.UTF-8", &["1", "2023", "--week", "--color", "always"]);
    assert!(
        month
            .lines()
            .nth(2)
            .unwrap()
            .starts_with("\x1b[38;2;78;146;144m 1\x1b[0m")
    );
}

#[test]
fn current_week_number_is_highlighted() {
    let month = calendar_on("2026-12-11", "nb_NO.UTF-8", &["-w", "--color", "always"]);
    assert!(
        month
            .lines()
            .nth(3)
            .unwrap()
            .starts_with("\x1b[38;2;242;184;75m50\x1b[0m")
    );
}

#[test]
fn overlapping_norwegian_holidays_are_both_listed() {
    let month = calendar("nb_NO.UTF-8", &["5", "2027", "--holidays", "no"]);
    assert!(month.contains("\n Mo 17 May  Constitution Day\n"));
    assert!(month.contains("\n Mo 17 May  Whit Monday\n"));
    assert!(!month.contains("Easter Monday"));
}

#[test]
fn holiday_list_shows_time_until_holidays_in_the_next_sixty_days() {
    let month = calendar_on("2026-12-11", "nb_NO.UTF-8", &["--holidays", "no"]);
    assert!(month.contains("\n Fr 25 Dec  Christmas Day  in 14 days\n"));
    assert!(month.contains("\n Sa 26 Dec  Boxing Day     in 15 days\n"));

    let today = calendar_on("2026-12-25", "nb_NO.UTF-8", &["--holidays", "no"]);
    assert!(today.contains("Christmas Day  today\n"));
    assert!(today.contains("Boxing Day     tomorrow\n"));

    let early = calendar_on(
        "2026-10-01",
        "nb_NO.UTF-8",
        &["12", "2026", "--holidays", "no"],
    );
    assert!(early.contains("\n Fr 25 Dec  Christmas Day\n"));
}

#[test]
fn bare_year_flag_displays_all_months_and_explicit_year_is_validated() {
    let current = calendar("nb_NO.UTF-8", &["--year"]);
    assert!(current.contains("January"));
    assert!(current.contains("December"));

    let year = calendar("nb_NO.UTF-8", &["--year", "2026"]);
    assert_eq!(year.lines().next().unwrap().trim(), "2026");
    assert!(!rcal("nb_NO.UTF-8", &["--year", "0"]).status.success());
}

#[test]
fn year_view_fits_three_months_across_eighty_columns() {
    for args in [&["--year", "2026"][..], &["--year", "2026", "-w"]] {
        let year = output_of(run(&[("LC_ALL", "nb_NO.UTF-8"), ("COLUMNS", "80")], args));
        assert!(
            year.lines().all(|line| line.chars().count() <= 80),
            "{args:?}"
        );
        let months: Vec<_> = year.lines().nth(2).unwrap().split_whitespace().collect();
        assert_eq!(months, ["January", "February", "March"], "{args:?}");
    }
}

#[test]
fn before_and_after_include_the_selected_month_and_cross_years() {
    let output = calendar(
        "nb_NO.UTF-8",
        &[
            "-N",
            "-B",
            "1",
            "--after",
            "1",
            "12",
            "2026",
            "--holidays",
            "no",
        ],
    );
    let headings: Vec<_> = output.lines().next().unwrap().split_whitespace().collect();
    assert_eq!(
        headings,
        ["November", "2026", "December", "2026", "January", "2027"]
    );
    assert!(output.contains(" Fr 25 Dec 2026  Christmas Day"));
    assert!(output.contains(" Fr  1 Jan 2027  New Year’s Day"));
    assert!(!output.contains("Labour Day"));
}

#[test]
fn month_range_uses_as_many_columns_as_fit() {
    let args = ["1", "2026", "-A", "4"];
    for (width, today, first_row, next_month) in [
        (
            "117",
            QUIET_TODAY,
            "January 2026 February 2026 March 2026 April 2026",
            "May",
        ),
        (
            "116",
            QUIET_TODAY,
            "January 2026 February 2026 March 2026",
            "April",
        ),
        // The closing bracket on Saturday extends April's right edge by one.
        (
            "117",
            "2026-04-11",
            "January 2026 February 2026 March 2026",
            "April",
        ),
        ("56", QUIET_TODAY, "January 2026", "February"),
    ] {
        let output = output_of(run(
            &[
                ("LC_ALL", "en_US.UTF-8"),
                ("COLUMNS", width),
                ("RCAL_TODAY", today),
            ],
            &args,
        ));
        let mut rows = output.split("\n\n");
        let first = rows.next().unwrap();
        assert_eq!(
            first
                .lines()
                .next()
                .unwrap()
                .split_whitespace()
                .collect::<Vec<_>>(),
            first_row.split_whitespace().collect::<Vec<_>>(),
        );
        assert!(rows.next().unwrap().trim_start().starts_with(next_month));
        let width: usize = width.parse().unwrap();
        assert!(output.lines().all(|line| line.len() <= width));
    }
}

#[test]
fn explicit_columns_override_terminal_width() {
    let args = ["1", "2026", "-A", "4", "--columns", "3"];
    for width in ["40", "200"] {
        let output = output_of(run(&[("LC_ALL", "en_US.UTF-8"), ("COLUMNS", width)], &args));
        let headings: Vec<_> = output
            .split("\n\n")
            .map(|row| {
                row.lines()
                    .next()
                    .unwrap()
                    .split_whitespace()
                    .collect::<Vec<_>>()
            })
            .collect();
        assert_eq!(
            headings,
            [
                vec!["January", "2026", "February", "2026", "March", "2026"],
                vec!["April", "2026", "May", "2026"],
            ],
        );
    }
    assert_eq!(
        rcal("en_US.UTF-8", &["--columns", "0"]).status.code(),
        Some(2)
    );
}

#[test]
fn month_range_options_reject_invalid_counts_and_year_view() {
    let locale = "nb_NO.UTF-8";
    assert!(
        !rcal(locale, &["--year", "2026", "-A", "1"])
            .status
            .success()
    );
    assert!(!rcal(locale, &["-B", "1", "1", "1"]).status.success());
    assert!(!rcal(locale, &["-A", "1", "12", "9999"]).status.success());
    assert!(!rcal(locale, &["--before=-1"]).status.success());
}

#[test]
fn linear_layout_alone_shows_the_next_twelve_months() {
    let planner = calendar_on("2026-12-11", "nb_NO.UTF-8", &["-L"]);
    let labels: Vec<_> = planner
        .lines()
        .take_while(|line| !line.is_empty())
        .map(|line| line.get(..6).unwrap_or(line).trim())
        .collect();
    assert_eq!(
        labels,
        [
            "2026", "Dec", "2027", "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep",
            "Oct", "Nov"
        ]
    );
    assert!(planner.contains(" 10[11]12 "));
    assert!(planner.contains("\n 20 days left in 2026\n"));
    assert_eq!(
        planner,
        calendar_on("2026-12-11", "nb_NO.UTF-8", &["--layout", "linear"])
    );
}

#[test]
fn linear_layout_aligns_every_month_on_one_weekday_axis() {
    let year = calendar("nb_NO.UTF-8", &["-L", "-y", "2026", "--holidays", "no"]);
    let header = year.lines().next().unwrap();
    assert!(header.starts_with(" 2026  Mo Tu We Th Fr Sa Su Mo"));
    assert_eq!(header.chars().count(), 6 + 37 * 3);
    // 1 January 2026 is a Thursday: the fourth column, ending at 6 + 4·3.
    let january = year.lines().nth(1).unwrap();
    assert_eq!(&january[..18], " Jan             1");
    // Easter 2026: Maundy Thursday to Easter Monday, starred in plain text.
    assert!(year.lines().nth(4).unwrap().contains(" 2* 3* 4  5* 6* "));
    assert!(year.contains("\n 12 holidays · 204 days left in 2026\n"));

    let us = calendar("en_US.UTF-8", &["-L", "-y", "2026"]);
    assert!(us.starts_with(" 2026  Su Mo Tu"));
}

#[test]
fn linear_layout_marks_today_holidays_past_days_and_weekend_bands() {
    let plain = calendar_on(
        "2026-05-17",
        "nb_NO.UTF-8",
        &["-L", "-y", "2026", "--holidays", "no"],
    );
    assert!(plain.lines().nth(5).unwrap().contains(" 16{17}18 "));

    let colored = calendar_on(
        "2026-12-11",
        "nb_NO.UTF-8",
        &["-L", "-y", "2026", "--color", "always"],
    );
    let december = colored.lines().nth(12).unwrap();
    assert!(
        december.contains("\x1b[38;2;62;122;120m10\x1b[0m"),
        "past days are faint"
    );
    assert!(
        december.contains(&format!("\x1b[{RED};48;2;24;48;48m13\x1b[0m")),
        "banded red Sunday"
    );
    assert!(december.contains("\x1b[1;38;2;27;29;34;48;2;242;184;75m11\x1b[0m"));
}

#[test]
fn linear_layout_conflicts_with_other_layouts() {
    for other in [&["-N"][..], &["-C"], &["--layout", "classic"]] {
        let mut args = vec!["-L"];
        args.extend(other);
        assert!(!rcal("nb_NO.UTF-8", &args).status.success(), "{args:?}");
    }
}

#[test]
fn format_needs_interactive_mode() {
    assert!(
        !rcal("nb_NO.UTF-8", &["--format", "%d.%m.%Y"])
            .status
            .success()
    );
}

#[cfg(feature = "tui")]
#[test]
fn format_pattern_is_checked_before_the_terminal_is_touched() {
    let invalid = rcal("nb_NO.UTF-8", &["-i", "--format", "%Q"]);
    assert!(!invalid.status.success());
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("invalid --format pattern"));
}

#[cfg(not(feature = "tui"))]
#[test]
fn interactive_mode_explains_a_build_without_it() {
    let output = rcal("nb_NO.UTF-8", &["-i"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("`tui` feature"));
}

/// Write a config file for one test and return its path.
fn config_file(name: &str, text: &str) -> std::path::PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(dir.join("rcal")).unwrap();
    let path = dir.join("rcal").join("config.toml");
    std::fs::write(&path, text).unwrap();
    path
}

#[test]
fn config_file_sets_defaults() {
    let path = config_file(
        "config-defaults",
        "layout = \"ncal\"\nweek = true\nholidays = \"no\"\nweek-start = \"sunday\"\n",
    );
    let configured = output_of(run(
        &[
            ("LC_ALL", "nb_NO.UTF-8"),
            ("RCAL_CONFIG", path.to_str().unwrap()),
        ],
        &["12", "2026"],
    ));
    let flags = calendar(
        "nb_NO.UTF-8",
        &[
            "12",
            "2026",
            "-N",
            "-w",
            "--holidays",
            "no",
            "--week-start",
            "sunday",
        ],
    );
    assert_eq!(configured, flags);

    // Found through XDG_CONFIG_HOME when RCAL_CONFIG isn't set.
    let mut command = Command::new(env!("CARGO_BIN_EXE_rcal"));
    command
        .env_clear()
        .env("LC_ALL", "nb_NO.UTF-8")
        .env("RCAL_TODAY", QUIET_TODAY)
        .env("XDG_CONFIG_HOME", path.parent().unwrap().parent().unwrap())
        .args(["12", "2026"]);
    assert_eq!(output_of(command.output().unwrap()), flags);
}

#[test]
fn command_line_and_environment_beat_the_config_file() {
    let path = config_file(
        "config-precedence",
        "layout = \"ncal\"\nweek = true\ntheme = \"terminal\"\ncolor = \"always\"\n",
    );
    let path = path.to_str().unwrap();
    let with = |extra: &[(&str, &str)], args: &[&str]| {
        let mut env = vec![("LC_ALL", "nb_NO.UTF-8"), ("RCAL_CONFIG", path)];
        env.extend(extra);
        output_of(run(&env, args))
    };
    let classic = calendar(
        "nb_NO.UTF-8",
        &["6", "2026", "--color", "always", "--theme", "terminal"],
    );
    assert_eq!(with(&[], &["6", "2026", "-C", "--no-week"]), classic);
    assert_eq!(
        with(&[], &["6", "2026", "--layout", "classic", "--no-week"]),
        classic
    );
    // RCAL_THEME beats the file's theme.
    assert!(with(&[("RCAL_THEME", "rcal")], &["6", "2026"]).contains("38;2;"));
    // The last of -w and --no-week wins.
    assert!(with(&[], &["6", "2026", "--no-week", "-w"]).contains("\x1b[36m23\x1b[0m"));
}

#[test]
fn config_mistakes_are_reported_with_the_file() {
    for (name, text, message) in [
        (
            "config-unknown",
            "layot = \"ncal\"\n",
            "unknown setting `layot`",
        ),
        (
            "config-value",
            "layout = \"grid\"\n",
            "invalid value `grid` for `layout`",
        ),
        (
            "config-type",
            "week = \"yes\"\n",
            "`week` must be true or false",
        ),
        ("config-syntax", "layout = \n", "config.toml"),
    ] {
        let path = config_file(name, text);
        let output = run(&[("RCAL_CONFIG", path.to_str().unwrap())], &[]);
        assert_eq!(output.status.code(), Some(2), "{name}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.starts_with(&format!("rcal: {}", path.display())),
            "{stderr}"
        );
        assert!(stderr.contains(message), "{name}: {stderr}");
    }
    // A missing file is fine.
    assert!(
        run(&[("RCAL_CONFIG", "/nonexistent/rcal.toml")], &[])
            .status
            .success()
    );
}

#[test]
fn prints_completions_and_a_manual_page() {
    for shell in ["bash", "zsh", "fish", "elvish", "powershell"] {
        let script = calendar("en_US.UTF-8", &["--completions", shell]);
        assert!(script.contains("today-style"), "{shell}");
    }
    let zsh = calendar("en_US.UTF-8", &["--completions", "zsh"]);
    assert!(
        zsh.contains("classic") && zsh.contains("terminal"),
        "values complete too"
    );

    let man = calendar("en_US.UTF-8", &["--man"]);
    assert!(man.starts_with(".ie"));
    for section in [
        "NAME",
        "SYNOPSIS",
        "OPTIONS",
        "ENVIRONMENT",
        "FILES",
        "EXIT STATUS",
    ] {
        assert!(man.contains(&format!(".SH {section}")), "{section}");
    }

    // Settings from the environment, such as RCAL_THEME, don't get in the way.
    let themed = output_of(run(&[("RCAL_THEME", "terminal")], &["--man"]));
    assert_eq!(themed, man);
    assert!(
        !rcal("en_US.UTF-8", &["--completions", "tcsh"])
            .status
            .success()
    );
}

#[test]
fn snapshots() {
    let cases: &[(&str, &[&str])] = &[
        ("classic", &["12", "2026", "--holidays", "no"]),
        ("classic_weeks", &["12", "2026", "-w", "--holidays", "no"]),
        ("ncal", &["5", "2027", "-N", "--holidays", "no"]),
        ("ncal_weeks", &["1", "2021", "-N", "-w"]),
        ("year", &["--year", "2026", "--holidays", "no"]),
        ("linear", &["-L", "--holidays", "no"]),
    ];
    for (name, args) in cases {
        let env = [
            ("LC_ALL", "nb_NO.UTF-8"),
            ("RCAL_TODAY", "2026-12-11"),
            ("COLUMNS", "80"),
        ];
        insta::assert_snapshot!(format!("{name}_plain"), output_of(run(&env, args)));
        let mut colored = args.to_vec();
        colored.extend(["--color", "always"]);
        insta::assert_snapshot!(format!("{name}_truecolor"), output_of(run(&env, &colored)));
    }
}
