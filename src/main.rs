//! tui-games — a small collection of terminal games (Rust + Ratatui).
//!
//! Run it, pick a game from the launcher menu, play, and press Esc to return.

mod games;
mod menu;
mod rng;
mod term;
mod theme;

use anyhow::Result;

fn main() -> Result<()> {
    term::install_panic_hook();
    let mut terminal = term::init()?;
    let result = menu::run(&mut terminal);
    term::restore()?;
    result
}
