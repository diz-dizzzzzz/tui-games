//! Shared visual theme: rounded, muted panels so every screen looks cohesive.

use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;
use ratatui::widgets::{Block, BorderType, Borders};

pub const BORDER: Color = Color::Rgb(78, 82, 108);
pub const TITLE: Color = Color::Rgb(150, 155, 185);

/// A bordered panel with rounded corners, a muted border, and a bold title.
pub fn panel(title: &str) -> Block<'_> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(BORDER))
        .title(Span::styled(
            title,
            Style::default().fg(TITLE).add_modifier(Modifier::BOLD),
        ))
}
