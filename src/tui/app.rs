//! Interactive state and key handling, kept free of terminal I/O for testing.

use chrono::{Datelike, Days, Months, NaiveDate};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::render::Layout;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Month,
    Year,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    /// Esc or q: a planned exit with nothing to print.
    Cancel,
    /// Ctrl-C.
    Interrupt,
    /// Enter: print the date.
    Pick(NaiveDate),
}

pub struct App {
    pub cursor: NaiveDate,
    pub today: NaiveDate,
    pub screen: Screen,
    pub layout: Layout,
    pub show_weeks: bool,
    pub help: bool,
    pub exit: Option<Exit>,
}

fn first_date() -> NaiveDate {
    NaiveDate::from_ymd_opt(1, 1, 1).unwrap()
}

fn last_date() -> NaiveDate {
    NaiveDate::from_ymd_opt(9999, 12, 31).unwrap()
}

impl App {
    pub fn new(
        cursor: NaiveDate,
        today: NaiveDate,
        screen: Screen,
        layout: Layout,
        show_weeks: bool,
    ) -> Self {
        Self {
            cursor,
            today,
            screen,
            layout,
            show_weeks,
            help: false,
            exit: None,
        }
    }

    pub fn update(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.exit = Some(Exit::Interrupt);
            return;
        }
        if self.help {
            // Any key closes help; it never acts on the calendar underneath.
            self.help = false;
            return;
        }
        match key.code {
            KeyCode::Left | KeyCode::Char('h') => self.move_days(-1),
            KeyCode::Right | KeyCode::Char('l') => self.move_days(1),
            KeyCode::Up | KeyCode::Char('k') => self.move_days(-7),
            KeyCode::Down | KeyCode::Char('j') => self.move_days(7),
            KeyCode::Char('[') | KeyCode::PageUp => self.move_months(-1),
            KeyCode::Char(']') | KeyCode::PageDown => self.move_months(1),
            KeyCode::Char('{') => self.move_months(-12),
            KeyCode::Char('}') => self.move_months(12),
            KeyCode::Char('t') | KeyCode::Home => self.cursor = self.today,
            KeyCode::Char('y') => {
                self.screen = match self.screen {
                    Screen::Month => Screen::Year,
                    Screen::Year => Screen::Month,
                }
            }
            KeyCode::Char('w') => self.show_weeks = !self.show_weeks,
            KeyCode::Char('n') => {
                self.layout = match self.layout {
                    Layout::Classic => Layout::Ncal,
                    Layout::Ncal => Layout::Linear,
                    Layout::Linear => Layout::Classic,
                }
            }
            KeyCode::Char('?') => self.help = true,
            KeyCode::Enter => self.exit = Some(Exit::Pick(self.cursor)),
            KeyCode::Esc | KeyCode::Char('q') => self.exit = Some(Exit::Cancel),
            _ => {}
        }
    }

    fn move_days(&mut self, days: i64) {
        let moved = if days < 0 {
            self.cursor.checked_sub_days(Days::new(days.unsigned_abs()))
        } else {
            self.cursor.checked_add_days(Days::new(days as u64))
        };
        self.cursor = moved
            .unwrap_or(self.cursor)
            .clamp(first_date(), last_date());
    }

    /// Move by months, keeping the day where it exists (Jan 31 → Feb 28/29).
    fn move_months(&mut self, months: i32) {
        let moved = if months < 0 {
            self.cursor
                .checked_sub_months(Months::new(months.unsigned_abs()))
        } else {
            self.cursor.checked_add_months(Months::new(months as u32))
        };
        if let Some(moved) = moved.filter(|date| (1..=9999).contains(&date.year())) {
            self.cursor = moved;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(text: &str) -> NaiveDate {
        NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
    }

    fn at(cursor: &str) -> App {
        App::new(
            date(cursor),
            date("2026-12-11"),
            Screen::Month,
            Layout::Classic,
            false,
        )
    }

    fn press(app: &mut App, code: KeyCode) {
        app.update(KeyEvent::new(code, KeyModifiers::NONE));
    }

    #[test]
    fn arrows_and_vim_keys_move_by_day_and_week() {
        let mut app = at("2026-12-11");
        for (code, expected) in [
            (KeyCode::Right, "2026-12-12"),
            (KeyCode::Char('l'), "2026-12-13"),
            (KeyCode::Left, "2026-12-12"),
            (KeyCode::Char('h'), "2026-12-11"),
            (KeyCode::Down, "2026-12-18"),
            (KeyCode::Char('j'), "2026-12-25"),
            (KeyCode::Char('j'), "2027-01-01"),
            (KeyCode::Up, "2026-12-25"),
            (KeyCode::Char('k'), "2026-12-18"),
        ] {
            press(&mut app, code);
            assert_eq!(app.cursor, date(expected), "{code:?}");
        }
    }

    #[test]
    fn months_and_years_clamp_to_the_last_day() {
        let mut app = at("2024-01-31");
        press(&mut app, KeyCode::Char(']'));
        assert_eq!(app.cursor, date("2024-02-29"));
        press(&mut app, KeyCode::PageDown);
        assert_eq!(app.cursor, date("2024-03-29"));
        press(&mut app, KeyCode::PageUp);
        press(&mut app, KeyCode::Char('['));
        assert_eq!(app.cursor, date("2024-01-29"));

        let mut app = at("2024-02-29");
        press(&mut app, KeyCode::Char('}'));
        assert_eq!(app.cursor, date("2025-02-28"));
        press(&mut app, KeyCode::Char('{'));
        assert_eq!(app.cursor, date("2024-02-28"));
    }

    #[test]
    fn cursor_stays_within_years_one_to_9999() {
        let mut app = at("0001-01-03");
        press(&mut app, KeyCode::Up);
        assert_eq!(app.cursor, date("0001-01-01"));
        press(&mut app, KeyCode::Char('['));
        press(&mut app, KeyCode::Char('{'));
        assert_eq!(app.cursor, date("0001-01-01"));

        let mut app = at("9999-12-30");
        press(&mut app, KeyCode::Down);
        assert_eq!(app.cursor, date("9999-12-31"));
        press(&mut app, KeyCode::Char(']'));
        press(&mut app, KeyCode::Char('}'));
        assert_eq!(app.cursor, date("9999-12-31"));
    }

    #[test]
    fn view_toggles_and_jump_to_today() {
        let mut app = at("2027-03-01");
        press(&mut app, KeyCode::Char('t'));
        assert_eq!(app.cursor, date("2026-12-11"));
        press(&mut app, KeyCode::Char('y'));
        assert_eq!(app.screen, Screen::Year);
        press(&mut app, KeyCode::Char('y'));
        assert_eq!(app.screen, Screen::Month);
        press(&mut app, KeyCode::Char('w'));
        assert!(app.show_weeks);
        for expected in [Layout::Ncal, Layout::Linear, Layout::Classic] {
            press(&mut app, KeyCode::Char('n'));
            assert_eq!(app.layout, expected);
        }
    }

    #[test]
    fn help_swallows_the_next_key() {
        let mut app = at("2026-12-11");
        press(&mut app, KeyCode::Char('?'));
        assert!(app.help);
        press(&mut app, KeyCode::Char('q'));
        assert!(!app.help);
        assert_eq!(app.exit, None);
    }

    #[test]
    fn exits_pick_cancel_and_interrupt() {
        let mut app = at("2026-12-11");
        press(&mut app, KeyCode::Right);
        press(&mut app, KeyCode::Enter);
        assert_eq!(app.exit, Some(Exit::Pick(date("2026-12-12"))));

        for code in [KeyCode::Esc, KeyCode::Char('q')] {
            let mut app = at("2026-12-11");
            press(&mut app, code);
            assert_eq!(app.exit, Some(Exit::Cancel));
        }

        let mut app = at("2026-12-11");
        app.update(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
        assert_eq!(app.exit, Some(Exit::Interrupt));
    }
}
