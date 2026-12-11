use std::process::{Command, Output};

fn rcal(locale: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rcal"))
        .env("LC_ALL", locale)
        .args(args)
        .output()
        .unwrap()
}

fn calendar(locale: &str, args: &[&str]) -> String {
    let output = rcal(locale, args);
    assert!(output.status.success(), "{:?}", output);
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn weekday_order_follows_locale_and_accepts_an_override() {
    let month = calendar("nb_NO.UTF-8", &["2", "2024"]);
    assert_eq!(month.lines().nth(1), Some("Mo  Tu  We  Th  Fr  Sa  Su"));
    assert_eq!(month.lines().nth(2).unwrap(), "─".repeat(27));
    assert!(month.ends_with("26  27  28  29\n"));
    assert!(!month.contains('\x1b'));

    let month = calendar("en_US.UTF-8", &["2", "2024"]);
    assert_eq!(month.lines().nth(1), Some("Su  Mo  Tu  We  Th  Fr  Sa"));

    let month = calendar("en_US.UTF-8", &["2", "2024", "--week-start", "monday"]);
    assert_eq!(month.lines().nth(1), Some("Mo  Tu  We  Th  Fr  Sa  Su"));
}

#[test]
fn ncal_keeps_the_empty_week_columns_before_the_first_of_a_month() {
    let month = calendar("nb_NO.UTF-8", &["8", "2026", "--layout", "ncal"]);
    assert_eq!(month.lines().nth(1), Some("Mo │       3  10  17  24  31"));
    assert_eq!(month.lines().nth(6), Some("Sa │   1   8  15  22  29"));
}

#[test]
fn ncal_weekday_headers_keep_their_styles_in_the_left_column() {
    let month = calendar("nb_NO.UTF-8", &["-N", "2", "2024", "--color", "always"]);
    let monday = month.lines().nth(1).unwrap();
    let saturday = month.lines().nth(6).unwrap();
    assert!(monday.starts_with("\x1b[1;38;2;67;123;203mMo\x1b[0m"));
    assert!(monday.contains("\x1b[2m│\x1b[0m"));
    assert!(saturday.starts_with("\x1b[1;38;2;34;139;139mSa\x1b[0m"));
    assert!(saturday.contains("\x1b[38;2;34;139;139m3\x1b[0m"));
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
        Some("Wk │  Mo  Tu  We  Th  Fr  Sa  Su")
    );
    assert_eq!(
        classic.lines().nth(2).unwrap(),
        format!("───┼{}", "─".repeat(29))
    );
    assert!(classic.lines().nth(3).unwrap().starts_with("53 │"));
    assert!(classic.lines().nth(4).unwrap().starts_with("01 │"));

    let ncal = calendar("nb_NO.UTF-8", &["1", "2021", "-N", "--week"]);
    assert_eq!(ncal.lines().nth(1), Some("Wk │  53  01  02  03  04"));
    assert_eq!(
        ncal.lines().nth(2).unwrap(),
        format!("───┼{}", "─".repeat(21))
    );
    assert!(ncal.lines().nth(3).unwrap().starts_with("Mo │       4"));
}

#[test]
fn sunday_start_uses_the_week_of_thursday_with_contrast_color() {
    let month = calendar("en_US.UTF-8", &["1", "2023", "--week", "--color", "always"]);
    assert!(
        month
            .lines()
            .nth(3)
            .unwrap()
            .starts_with("\x1b[1;38;2;173;110;25m01\x1b[0m")
    );
}

#[test]
fn overlapping_norwegian_holidays_are_both_listed() {
    let month = calendar("nb_NO.UTF-8", &["5", "2027", "--holidays", "no"]);
    assert!(
        month
            .lines()
            .any(|line| line.starts_with("17◦ ") || line.starts_with("17⟐ "))
    );
    assert!(month.contains("May 17  Constitution Day\n"));
    assert!(month.contains("May 17  Whit Monday\n"));
    assert!(!month.contains("Easter Monday"));
}

#[test]
fn holidays_use_a_cyan_background_in_truecolor() {
    let month = calendar(
        "nb_NO.UTF-8",
        &["4", "2024", "--holidays", "norway", "--color", "always"],
    );
    let easter_monday = month.lines().nth(3).unwrap();
    assert!(easter_monday.starts_with(" \x1b[38;2;19;39;45;48;2;64;204;219m1◦\x1b[0m"));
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
    assert!(output.contains("Dec 25 2026  Christmas Day"));
    assert!(output.contains("Jan 01 2027  New Year’s Day"));
    assert!(!output.contains("Labour Day"));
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
