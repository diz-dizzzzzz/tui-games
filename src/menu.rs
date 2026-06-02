//! The launcher menu: pick a game, play it, return here on Esc.

use std::time::Duration;

use anyhow::Result;
use ratatui::{
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::{Alignment, Constraint, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

use crate::games;
use crate::term::Tui;
use crate::theme::panel;

struct Item {
    name: &'static str,
    desc: &'static str,
}

const ITEMS: [Item; 5] = [
    Item { name: "⌨  Typing", desc: "英文打字 + 翻译练习" },
    Item { name: "🧱 Tetris", desc: "经典俄罗斯方块" },
    Item { name: "🐍 Snake", desc: "贪吃蛇" },
    Item { name: "🚀 Shooter", desc: "太空射击" },
    Item { name: "🚪 Quit", desc: "退出" },
];

pub fn run(terminal: &mut Tui) -> Result<()> {
    let mut sel = 0usize;
    loop {
        terminal.draw(|f| draw(f, sel))?;

        if event::poll(Duration::from_millis(150))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                match key.code {
                    KeyCode::Up | KeyCode::Char('k') => sel = sel.saturating_sub(1),
                    KeyCode::Down | KeyCode::Char('j') => {
                        if sel + 1 < ITEMS.len() {
                            sel += 1;
                        }
                    }
                    KeyCode::Esc | KeyCode::Char('q') => return Ok(()),
                    KeyCode::Enter => match sel {
                        0 => games::typing::run(terminal)?,
                        1 => games::tetris::run(terminal)?,
                        2 => games::snake::run(terminal)?,
                        3 => games::shooter::run(terminal)?,
                        _ => return Ok(()),
                    },
                    _ => {}
                }
            }
        }
    }
}

fn draw(f: &mut Frame, sel: usize) {
    // Center a fixed-size panel.
    let area = f.area();
    let vchunks = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length((ITEMS.len() + 6) as u16),
        Constraint::Min(0),
    ])
    .split(area);
    let hchunks = Layout::horizontal([
        Constraint::Min(0),
        Constraint::Length(46),
        Constraint::Min(0),
    ])
    .split(vchunks[1]);
    let panel_area = hchunks[1];

    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(""));
    for (i, it) in ITEMS.iter().enumerate() {
        let selected = i == sel;
        let marker = if selected { "▶ " } else { "  " };
        let name_style = if selected {
            Style::default()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().add_modifier(Modifier::BOLD)
        };
        lines.push(Line::from(vec![
            Span::styled(format!(" {}{:<12}", marker, it.name), name_style),
            Span::styled(format!("  {}", it.desc), Style::default().fg(Color::DarkGray)),
        ]));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        " ↑↓ select · Enter play · q quit ",
        Style::default().fg(Color::DarkGray),
    )));

    let panel_widget = Paragraph::new(lines)
        .alignment(Alignment::Left)
        .block(panel(" 🎮 tui-games "));
    f.render_widget(panel_widget, panel_area);
}
