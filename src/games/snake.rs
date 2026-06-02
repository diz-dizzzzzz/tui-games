//! Snake: grid movement, growth on food, wall + self collision, speed ramp.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use anyhow::Result;
use ratatui::{
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

use crate::rng::Rng;
use crate::term::Tui;
use crate::theme::panel;

const W: i32 = 28;
const H: i32 = 18;

struct Snake {
    body: VecDeque<(i32, i32)>, // front = head
    dir: (i32, i32),
    pending: (i32, i32),
    food: (i32, i32),
    rng: Rng,
    score: u32,
    game_over: bool,
    paused: bool,
}

impl Snake {
    fn new() -> Self {
        let mut body = VecDeque::new();
        let cy = H / 2;
        body.push_back((W / 2, cy));
        body.push_back((W / 2 - 1, cy));
        body.push_back((W / 2 - 2, cy));
        let mut s = Self {
            body,
            dir: (1, 0),
            pending: (1, 0),
            food: (0, 0),
            rng: Rng::seeded(),
            score: 0,
            game_over: false,
            paused: false,
        };
        s.place_food();
        s
    }

    fn place_food(&mut self) {
        loop {
            let p = (
                self.rng.below(W as usize) as i32,
                self.rng.below(H as usize) as i32,
            );
            if !self.body.contains(&p) {
                self.food = p;
                return;
            }
        }
    }

    fn set_dir(&mut self, d: (i32, i32)) {
        // Disallow reversing directly into the neck.
        if self.body.len() > 1 && (d.0 == -self.dir.0 && d.1 == -self.dir.1) {
            return;
        }
        self.pending = d;
    }

    fn step(&mut self) {
        if self.game_over || self.paused {
            return;
        }
        self.dir = self.pending;
        let (hx, hy) = *self.body.front().unwrap();
        let head = (hx + self.dir.0, hy + self.dir.1);

        // Wall collision.
        if head.0 < 0 || head.0 >= W || head.1 < 0 || head.1 >= H {
            self.game_over = true;
            return;
        }

        let will_grow = head == self.food;

        // Self collision. The tail cell is free unless we grow this step.
        let skip_tail = !will_grow;
        let n = self.body.len();
        for (i, seg) in self.body.iter().enumerate() {
            if skip_tail && i == n - 1 {
                continue;
            }
            if *seg == head {
                self.game_over = true;
                return;
            }
        }

        self.body.push_front(head);
        if will_grow {
            self.score += 1;
            self.place_food();
        } else {
            self.body.pop_back();
        }
    }

    fn interval(&self) -> Duration {
        // Starts at 130ms, speeds up with score, floor at 55ms.
        let ms = 130u64.saturating_sub(self.score as u64 * 4).max(55);
        Duration::from_millis(ms)
    }

    fn restart(&mut self) {
        *self = Snake::new();
    }
}

pub fn run(terminal: &mut Tui) -> Result<()> {
    let mut game = Snake::new();
    let mut last = Instant::now();

    loop {
        terminal.draw(|f| draw(f, &game))?;

        let interval = game.interval();
        let timeout = interval
            .checked_sub(last.elapsed())
            .unwrap_or(Duration::ZERO);

        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Esc => return Ok(()),
                        KeyCode::Char('p') => game.paused = !game.paused,
                        KeyCode::Char('r') => game.restart(),
                        KeyCode::Up | KeyCode::Char('k') => game.set_dir((0, -1)),
                        KeyCode::Down | KeyCode::Char('j') => game.set_dir((0, 1)),
                        KeyCode::Left | KeyCode::Char('h') => game.set_dir((-1, 0)),
                        KeyCode::Right | KeyCode::Char('l') => game.set_dir((1, 0)),
                        _ => {}
                    }
                }
            }
        }

        if last.elapsed() >= interval {
            game.step();
            last = Instant::now();
        }
    }
}

fn draw(f: &mut Frame, game: &Snake) {
    let vrows = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length((H + 2) as u16),
        Constraint::Min(0),
    ])
    .split(f.area());
    let cols = Layout::horizontal([
        Constraint::Length((W * 2 + 2) as u16),
        Constraint::Min(18),
    ])
    .split(vrows[1]);

    draw_board(f, game, cols[0]);
    draw_side(f, game, cols[1]);
}

fn draw_board(f: &mut Frame, game: &Snake, area: Rect) {
    let head = *game.body.front().unwrap();
    let mut lines: Vec<Line> = Vec::with_capacity(H as usize);
    for y in 0..H {
        let mut spans: Vec<Span> = Vec::with_capacity(W as usize);
        for x in 0..W {
            let p = (x, y);
            if p == head {
                spans.push(Span::styled(
                    "██",
                    Style::default()
                        .fg(Color::LightGreen)
                        .add_modifier(Modifier::BOLD),
                ));
            } else if game.body.contains(&p) {
                spans.push(Span::styled("██", Style::default().fg(Color::Green)));
            } else if p == game.food {
                spans.push(Span::styled("◆◆", Style::default().fg(Color::Red)));
            } else {
                spans.push(Span::styled(" .", Style::default().fg(Color::Rgb(40, 40, 40))));
            }
        }
        lines.push(Line::from(spans));
    }

    let title = if game.game_over {
        " GAME OVER "
    } else if game.paused {
        " PAUSED "
    } else {
        " Snake "
    };
    let para = Paragraph::new(lines).block(panel(title));
    f.render_widget(para, area);
}

fn draw_side(f: &mut Frame, game: &Snake, area: Rect) {
    let rows =
        Layout::vertical([Constraint::Length(6), Constraint::Min(8)]).split(area);

    let stats = Paragraph::new(vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("Score  ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                game.score.to_string(),
                Style::default()
                    .fg(Color::LightGreen)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("Length ", Style::default().fg(Color::DarkGray)),
            Span::styled(game.body.len().to_string(), Style::default().fg(Color::Green)),
        ]),
    ])
    .block(panel(" Stats "));
    f.render_widget(stats, rows[0]);

    let controls = Paragraph::new(vec![
        Line::from("← ↑ ↓ → move"),
        Line::from("(or h j k l)"),
        Line::from(""),
        Line::from("p   pause"),
        Line::from("r   restart"),
        Line::from("Esc menu"),
    ])
    .style(Style::default().fg(Color::DarkGray))
    .alignment(Alignment::Left)
    .block(panel(" Controls "));
    f.render_widget(controls, rows[1]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuzz_no_panic() {
        let mut g = Snake::new();
        let mut a = 0x9999u64;
        for _ in 0..5000 {
            a = a.wrapping_mul(6364136223846793005).wrapping_add(1);
            match (a >> 33) % 5 {
                0 => g.set_dir((0, -1)),
                1 => g.set_dir((0, 1)),
                2 => g.set_dir((-1, 0)),
                3 => g.set_dir((1, 0)),
                _ => {}
            }
            g.step();
            if g.game_over {
                g.restart();
            }
        }
    }

    #[test]
    fn eating_grows_and_scores() {
        let mut g = Snake::new();
        let head = *g.body.front().unwrap();
        g.food = (head.0 + 1, head.1); // directly ahead (moving right)
        let len = g.body.len();
        g.step();
        assert_eq!(g.body.len(), len + 1);
        assert_eq!(g.score, 1);
    }

    #[test]
    fn hitting_the_wall_ends_the_game() {
        let mut g = Snake::new(); // starts moving right
        for _ in 0..(W + 4) {
            g.step();
        }
        assert!(g.game_over);
    }
}
