//! Drawing the interactive view. Pure: everything comes from `App` and `Context`.

use chrono::{Datelike, NaiveDate};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout as Split, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Padding, Paragraph};

use super::app::{App, Screen};
use super::style;
use crate::calendar::HolidaySet;
use crate::holidays::Country;
use crate::locale::Week;
use crate::render::{Layout, View, weekday_label};
use crate::theme::{Palette, Role, TodayStyle};

pub struct Context {
    pub week: Week,
    pub holidays: Option<Country>,
    pub palette: Palette,
    pub today_style: TodayStyle,
}

/// Below this, the details move under the month as a single line.
const TWO_PANES: (u16, u16) = (76, 15);
const MINIMUM: (u16, u16) = (40, 12);

pub fn draw(frame: &mut Frame, app: &App, context: &Context) {
    let area = frame.area();
    if area.width < MINIMUM.0 || area.height < MINIMUM.1 {
        let message = Paragraph::new(vec![
            Line::from("Terminal too small"),
            Line::from(format!("needs {}×{} · q quits", MINIMUM.0, MINIMUM.1)),
        ])
        .centered();
        let middle = Rect::new(
            area.x,
            area.y + area.height / 2 - 1,
            area.width,
            2.min(area.height),
        );
        frame.render_widget(message, middle);
        return;
    }

    let [main, keys] = Split::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(area);
    let view = View {
        today: app.today,
        week: context.week.clone(),
        show_weeks: app.show_weeks,
        layout: app.layout,
        holidays: context.holidays,
        palette: context.palette,
        today_style: context.today_style,
        selected: Some(app.cursor),
    };
    let year = app.cursor.year();
    let holidays = HolidaySet::new(
        context.holidays,
        NaiveDate::from_ymd_opt((year - 1).max(1), 1, 1).unwrap()
            ..NaiveDate::from_ymd_opt(year + 2, 1, 1).unwrap(),
    );

    match (app.layout, app.screen) {
        (Layout::Linear, _) => linear(frame, main, app, &view, &holidays, context),
        (_, Screen::Year) => year_view(frame, main, app, &view, &holidays, context, None),
        _ => month(frame, main, app, &view, &holidays, context),
    }
    frame.render_widget(key_strip(keys.width, context.palette), keys);
    if app.help {
        help(frame, area, context.palette);
    }
}

fn frame_block(title: Line<'static>, palette: Palette) -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(style::role(Role::Adjacent, palette))
        .padding(Padding::horizontal(1))
        .title(title)
}

fn paged_title(label: String, palette: Palette) -> Line<'static> {
    Line::from(vec![
        Span::styled(" ‹ ", style::role(Role::Dim, palette)),
        Span::styled(label, style::role(Role::Title, palette)),
        Span::styled(" › ", style::role(Role::Dim, palette)),
    ])
}

fn month(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    view: &View,
    holidays: &HolidaySet,
    context: &Context,
) {
    let palette = context.palette;
    let first = app.cursor.with_day(1).unwrap();
    let lines: Vec<_> = view
        .month_lines(first, holidays)
        .iter()
        .map(|line| style::line(line, palette))
        .collect();
    // Panel, the pill's right cap, padding and borders.
    let width = (view.month_width() + 1 + 4) as u16;
    let height = lines.len() as u16 + 2;
    let block = frame_block(
        paged_title(first.format("%B %Y").to_string(), palette),
        palette,
    );

    let screen = frame.area();
    if screen.width >= TWO_PANES.0 && screen.height >= TWO_PANES.1 {
        let [left, _, right] = Split::horizontal([
            Constraint::Length(width),
            Constraint::Length(1),
            Constraint::Min(0),
        ])
        .areas(area);
        frame.render_widget(Paragraph::new(lines).block(block), left);
        let title = if app.cursor == app.today {
            " Today "
        } else {
            " Selected "
        };
        let details = Paragraph::new(details(app, holidays, palette, context.holidays.is_some()))
            .block(frame_block(
                Line::styled(title, style::role(Role::Title, palette)),
                palette,
            ));
        frame.render_widget(details, right);
    } else {
        let pane = Rect::new(
            area.x,
            area.y,
            width.min(area.width),
            height.min(area.height),
        );
        frame.render_widget(Paragraph::new(lines).block(block), pane);
        if area.height > height {
            let line = Rect::new(area.x + 1, area.y + height, area.width.saturating_sub(1), 1);
            frame.render_widget(Paragraph::new(summary(app, holidays, palette)), line);
        }
    }
}

fn year_view(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    view: &View,
    holidays: &HolidaySet,
    context: &Context,
    note: Option<&str>,
) {
    let palette = context.palette;
    let mut title = paged_title(app.cursor.year().to_string(), palette);
    if let Some(note) = note {
        title.push_span(Span::styled(
            format!("{note} "),
            style::role(Role::Dim, palette),
        ));
    }
    let block = frame_block(title, palette);
    let inner = block.inner(area);
    let grid = View {
        layout: match view.layout {
            Layout::Linear => Layout::Classic,
            layout => layout,
        },
        ..view.clone()
    };
    let lines = grid.year_lines(app.cursor.year(), inner.width as usize, holidays);
    // When the year is taller than the screen, scroll by whole bands of
    // months so the cursor's band starts at the top.
    let cursor_row = lines
        .iter()
        .position(|line| line.spans.iter().any(|span| span.role == Role::Cursor))
        .unwrap_or(0);
    let scroll = if cursor_row < inner.height as usize {
        0
    } else {
        lines[..cursor_row]
            .iter()
            .rposition(|line| line.spans.is_empty())
            .map_or(0, |blank| blank + 1)
    } as u16;
    let lines: Vec<_> = lines
        .iter()
        .map(|line| style::line(line, palette))
        .collect();
    frame.render_widget(Paragraph::new(lines).block(block).scroll((scroll, 0)), area);
}

fn linear(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    view: &View,
    holidays: &HolidaySet,
    context: &Context,
) {
    let palette = context.palette;
    let block = frame_block(paged_title(app.cursor.year().to_string(), palette), palette);
    let inner = block.inner(area);
    match view.linear_lines(app.cursor.year(), inner.width as usize) {
        Some(lines) => {
            let lines: Vec<_> = lines
                .iter()
                .map(|line| style::line(line, palette))
                .collect();
            frame.render_widget(Paragraph::new(lines).block(block), area);
        }
        None => year_view(
            frame,
            area,
            app,
            view,
            holidays,
            context,
            Some("· linear needs a wider terminal"),
        ),
    }
}

/// The right pane: the selected day in full, then the next holidays.
fn details(
    app: &App,
    holidays: &HolidaySet,
    palette: Palette,
    with_holidays: bool,
) -> Vec<Line<'static>> {
    let dim = style::role(Role::Dim, palette);
    let date = app.cursor;
    let year_days = NaiveDate::from_ymd_opt(date.year(), 12, 31)
        .unwrap()
        .ordinal();
    let mut lines = vec![
        Line::styled(date.format("%A").to_string(), dim),
        Line::styled(
            date.format("%-d %B %Y").to_string(),
            style::role(Role::Title, palette),
        ),
        Line::styled(
            format!(
                "Week {} · day {} of {year_days}",
                date.iso_week().week(),
                date.ordinal()
            ),
            dim,
        ),
    ];
    if date != app.today {
        lines.push(Line::styled(relative(date, app.today), dim));
    }
    for name in holidays.names(date) {
        lines.push(Line::styled(
            name.to_string(),
            style::role(Role::Holiday, palette),
        ));
    }
    if with_holidays {
        lines.push(Line::default());
        lines.push(Line::styled("Coming up", dim));
        for (day, name) in holidays.iter().filter(|(day, _)| *day > date).take(3) {
            lines.push(Line::from(vec![
                Span::styled("● ", style::role(Role::RedLabel, palette)),
                Span::raw(format!("{} {}  ", day.day(), day.format("%b"))),
                Span::styled(name, style::role(Role::Title, palette)),
            ]));
            lines.push(Line::styled(
                format!(
                    "  {} · {}",
                    weekday_label(day.weekday()),
                    relative(day, app.today)
                ),
                dim,
            ));
        }
    }
    lines
}

/// One-line details for narrow terminals.
fn summary(app: &App, holidays: &HolidaySet, palette: Palette) -> Line<'static> {
    let date = app.cursor;
    let mut spans = vec![Span::styled(
        format!(
            "{} · W{}",
            date.format("%a %-d %b %Y"),
            date.iso_week().week()
        ),
        style::role(Role::Dim, palette),
    )];
    for name in holidays.names(date) {
        spans.push(Span::styled(" · ", style::role(Role::Dim, palette)));
        spans.push(Span::styled(*name, style::role(Role::Holiday, palette)));
    }
    Line::from(spans)
}

fn relative(date: NaiveDate, today: NaiveDate) -> String {
    match (date - today).num_days() {
        0 => "today".into(),
        1 => "tomorrow".into(),
        -1 => "yesterday".into(),
        days if days > 0 => format!("in {days} days"),
        days => format!("{} days ago", -days),
    }
}

const KEYS: [(&str, &str); 11] = [
    ("←→", "day"),
    ("↑↓", "week"),
    ("[ ]", "month"),
    ("t", "today"),
    ("↵", "pick"),
    ("q", "quit"),
    ("?", "help"),
    ("y", "year"),
    ("n", "layout"),
    ("w", "weeks"),
    ("{ }", "year"),
];

/// As many key hints as fit, most important first.
fn key_strip(width: u16, palette: Palette) -> Line<'static> {
    let mut spans = vec![Span::raw(" ")];
    let mut used = 1;
    for (key, label) in KEYS {
        let item = key.chars().count() + label.len() + 4;
        if used + item > width as usize {
            break;
        }
        used += item;
        spans.push(Span::styled(
            key,
            style::role(Role::TodayCap, palette).add_modifier(ratatui::style::Modifier::BOLD),
        ));
        spans.push(Span::styled(
            format!(" {label}   "),
            style::role(Role::Dim, palette),
        ));
    }
    Line::from(spans)
}

fn help(frame: &mut Frame, area: Rect, palette: Palette) {
    let rows = [
        ("← → h l", "previous or next day"),
        ("↑ ↓ k j", "previous or next week"),
        ("[ ] PgUp PgDn", "previous or next month"),
        ("{ }", "previous or next year"),
        ("t Home", "jump to today"),
        ("y", "month or year view"),
        ("n", "classic, ncal or linear layout"),
        ("w", "week numbers"),
        ("Enter", "print the date and exit"),
        ("q Esc", "exit without a date"),
    ];
    let lines: Vec<_> = rows
        .iter()
        .map(|(keys, action)| {
            Line::from(vec![
                Span::styled(format!("{keys:<15}"), style::role(Role::TodayCap, palette)),
                Span::raw(*action),
            ])
        })
        .collect();
    let width = 50.min(area.width);
    let height = (rows.len() as u16 + 2).min(area.height);
    let popup = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );
    frame.render_widget(Clear, popup);
    frame.render_widget(
        Paragraph::new(lines).block(frame_block(
            Line::styled(" Keys ", style::role(Role::Title, palette)),
            palette,
        )),
        popup,
    );
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::*;
    use crate::locale::week_for_locale;

    fn date(text: &str) -> NaiveDate {
        NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
    }

    fn screen(app: &App, width: u16, height: u16) -> String {
        let context = Context {
            week: week_for_locale(Some("nb_NO"), None),
            holidays: Some(Country::Norway),
            palette: Palette::TrueColor(crate::theme::Background::Dark),
            today_style: TodayStyle::Pill,
        };
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| draw(frame, app, &context)).unwrap();
        terminal.backend().to_string()
    }

    fn app(cursor: &str, screen: Screen, layout: Layout) -> App {
        App::new(date(cursor), date("2026-12-11"), screen, layout, false)
    }

    #[test]
    fn two_panes() {
        insta::assert_snapshot!(screen(
            &app("2026-12-11", Screen::Month, Layout::Classic),
            76,
            15
        ));
        insta::assert_snapshot!(
            "two_panes_cursor_on_holiday",
            screen(&app("2026-12-24", Screen::Month, Layout::Classic), 76, 15)
        );
    }

    #[test]
    fn narrow_terminal_puts_details_on_one_line() {
        let mut ncal = app("2026-12-25", Screen::Month, Layout::Ncal);
        ncal.show_weeks = true;
        insta::assert_snapshot!(screen(&ncal, 50, 14));
    }

    #[test]
    fn too_small() {
        insta::assert_snapshot!(screen(
            &app("2026-12-11", Screen::Month, Layout::Classic),
            30,
            8
        ));
    }

    #[test]
    fn year_view_scrolls_to_the_cursor() {
        insta::assert_snapshot!(screen(
            &app("2026-11-20", Screen::Year, Layout::Classic),
            80,
            24
        ));
    }

    #[test]
    fn linear_and_its_fallback() {
        insta::assert_snapshot!(screen(
            &app("2026-12-11", Screen::Month, Layout::Linear),
            124,
            20
        ));
        insta::assert_snapshot!(
            "linear_too_narrow",
            screen(&app("2026-01-05", Screen::Month, Layout::Linear), 80, 24)
        );
    }

    #[test]
    fn help_overlay() {
        let mut app = app("2026-12-11", Screen::Month, Layout::Classic);
        app.help = true;
        insta::assert_snapshot!(screen(&app, 76, 15));
    }
}
