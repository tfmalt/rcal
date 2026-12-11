//! `rcal -i`: a full-screen calendar drawn on the controlling terminal, so
//! `date=$(rcal -i)` can capture the picked date while the UI stays visible.

mod app;
mod style;
mod ui;

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::time::Duration;

use chrono::NaiveDate;
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::event::{self, Event, KeyEventKind};
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::crossterm::{cursor, execute};

pub use app::{App, Exit, Screen};
pub use ui::Context;

/// How often to look at the clock, so a session left open past midnight
/// moves today forward.
const TICK: Duration = Duration::from_secs(30);

pub fn run(mut app: App, context: Context, today: fn() -> NaiveDate) -> io::Result<Exit> {
    let tty = OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/tty")
        .map_err(|_| io::Error::other("--interactive needs a terminal"))?;
    enable_raw_mode()?;
    let mut terminal = Terminal::new(CrosstermBackend::new(tty))?;
    execute!(terminal.backend_mut(), EnterAlternateScreen, cursor::Hide)?;

    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_tty();
        previous(info);
    }));

    let result = (|| loop {
        terminal.draw(|frame| ui::draw(frame, &app, &context))?;
        if event::poll(TICK)? {
            match event::read()? {
                Event::Key(key) if key.kind != KeyEventKind::Release => app.update(key),
                _ => {}
            }
        }
        app.today = today();
        if let Some(exit) = app.exit {
            return Ok(exit);
        }
    })();

    execute!(terminal.backend_mut(), LeaveAlternateScreen, cursor::Show)?;
    disable_raw_mode()?;
    let _ = std::panic::take_hook();
    result
}

/// Best-effort terminal restore for panics, where the backend is out of reach.
fn restore_tty() {
    let _ = disable_raw_mode();
    if let Ok(mut tty) = File::options().write(true).open("/dev/tty") {
        let _ = execute!(tty, LeaveAlternateScreen, cursor::Show);
        let _ = tty.flush();
    }
}
