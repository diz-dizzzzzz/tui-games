//! The game collection. Each game exposes `run(&mut Tui) -> Result<()>`,
//! looping until the player presses Esc to return to the launcher.

pub mod shooter;
pub mod snake;
pub mod tetris;
pub mod typing;
