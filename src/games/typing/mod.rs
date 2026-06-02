//! English typing trainer with translation reveal + vocabulary review.

mod app;
mod content;
mod review;
mod ui;

use std::time::Duration;

use anyhow::Result;
use ratatui::crossterm::event::{self, Event, KeyEventKind};

use crate::term::Tui;
use app::App;

pub fn run(terminal: &mut Tui) -> Result<()> {
    let mut app = App::new();
    let tick = Duration::from_millis(100);
    loop {
        terminal.draw(|f| ui::draw(f, &app))?;

        if event::poll(tick)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    app.on_key(key);
                }
            }
        }

        if app.should_quit {
            break;
        }
    }
    Ok(())
}
