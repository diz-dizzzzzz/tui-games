//! Shooter: a Space-Invaders-lite. Move the ship, fire upward, destroy
//! descending enemies. Enemies reaching the bottom cost a life.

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

const W: i32 = 40;
const H: i32 = 22;
const FRAME: Duration = Duration::from_millis(70);

struct Shooter {
    px: i32,
    bullets: Vec<(i32, i32)>,
    enemies: Vec<(i32, i32)>,
    rng: Rng,
    score: u32,
    lives: u32,
    frame: u64,
    spawn_every: u64,
    enemy_move_every: u64,
    game_over: bool,
    paused: bool,
}

impl Shooter {
    fn new() -> Self {
        Self {
            px: W / 2,
            bullets: Vec::new(),
            enemies: Vec::new(),
            rng: Rng::seeded(),
            score: 0,
            lives: 3,
            frame: 0,
            spawn_every: 22,
            enemy_move_every: 8,
            game_over: false,
            paused: false,
        }
    }

    fn player_row(&self) -> i32 {
        H - 1
    }

    fn fire(&mut self) {
        if self.game_over || self.paused {
            return;
        }
        // Cap simultaneous bullets so it stays a game, not a laser.
        if self.bullets.len() < 4 {
            self.bullets.push((self.px, self.player_row() - 1));
        }
    }

    fn move_by(&mut self, dx: i32) {
        if self.game_over || self.paused {
            return;
        }
        self.px = (self.px + dx).clamp(0, W - 1);
    }

    fn update(&mut self) {
        if self.game_over || self.paused {
            return;
        }
        self.frame += 1;

        // Difficulty ramps with score.
        self.spawn_every = 22u64.saturating_sub(self.score as u64 / 40).max(7);
        self.enemy_move_every = 8u64.saturating_sub(self.score as u64 / 120).max(3);

        // Move bullets up (remember old y for crossing detection).
        let old: Vec<(i32, i32)> = self.bullets.clone();
        for b in &mut self.bullets {
            b.1 -= 1;
        }

        if self.frame % self.enemy_move_every == 0 {
            for e in &mut self.enemies {
                e.1 += 1;
            }
        }
        if self.frame % self.spawn_every == 0 {
            let x = self.rng.below(W as usize) as i32;
            self.enemies.push((x, 0));
        }

        // Collisions: a bullet hits an enemy if, at the same column, the enemy
        // lies on the cell range the bullet swept this frame.
        let mut hit_b = vec![false; self.bullets.len()];
        let mut hit_e = vec![false; self.enemies.len()];
        for (bi, b) in self.bullets.iter().enumerate() {
            let (oy, ny) = (old[bi].1, b.1);
            for (ei, e) in self.enemies.iter().enumerate() {
                if hit_e[ei] {
                    continue;
                }
                if e.0 == b.0 && e.1 >= ny && e.1 <= oy {
                    hit_b[bi] = true;
                    hit_e[ei] = true;
                    break;
                }
            }
        }
        let kills = hit_e.iter().filter(|x| **x).count() as u32;
        let mut i = 0;
        self.bullets.retain(|_| {
            let keep = !hit_b[i];
            i += 1;
            keep
        });
        let mut j = 0;
        self.enemies.retain(|_| {
            let keep = !hit_e[j];
            j += 1;
            keep
        });
        self.score += kills * 10;

        // Drop off-screen bullets.
        self.bullets.retain(|b| b.1 >= 0);

        // Enemies that reach the player's row cost a life.
        let row = self.player_row();
        let mut lost = 0;
        self.enemies.retain(|e| {
            if e.1 >= row {
                lost += 1;
                false
            } else {
                true
            }
        });
        if lost > 0 {
            if self.lives <= lost {
                self.lives = 0;
                self.game_over = true;
            } else {
                self.lives -= lost;
            }
        }
    }

    fn restart(&mut self) {
        *self = Shooter::new();
    }
}

pub fn run(terminal: &mut Tui) -> Result<()> {
    let mut game = Shooter::new();
    let mut last = Instant::now();

    loop {
        terminal.draw(|f| draw(f, &game))?;

        let timeout = FRAME.checked_sub(last.elapsed()).unwrap_or(Duration::ZERO);
        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Esc => return Ok(()),
                        KeyCode::Char('p') => game.paused = !game.paused,
                        KeyCode::Char('r') => game.restart(),
                        KeyCode::Left | KeyCode::Char('h') => game.move_by(-1),
                        KeyCode::Right | KeyCode::Char('l') => game.move_by(1),
                        KeyCode::Char(' ') | KeyCode::Up | KeyCode::Char('k') => game.fire(),
                        _ => {}
                    }
                }
            }
        }

        if last.elapsed() >= FRAME {
            game.update();
            last = Instant::now();
        }
    }
}

fn draw(f: &mut Frame, game: &Shooter) {
    let vrows = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length((H + 2) as u16),
        Constraint::Min(0),
    ])
    .split(f.area());
    let cols = Layout::horizontal([
        Constraint::Length((W + 2) as u16),
        Constraint::Min(18),
    ])
    .split(vrows[1]);

    draw_field(f, game, cols[0]);
    draw_side(f, game, cols[1]);
}

fn draw_field(f: &mut Frame, game: &Shooter, area: Rect) {
    // Build a character grid then style per cell.
    let row = game.player_row();
    let mut lines: Vec<Line> = Vec::with_capacity(H as usize);
    for y in 0..H {
        let mut spans: Vec<Span> = Vec::with_capacity(W as usize);
        for x in 0..W {
            let p = (x, y);
            if p == (game.px, row) {
                spans.push(Span::styled(
                    "▲",
                    Style::default()
                        .fg(Color::LightGreen)
                        .add_modifier(Modifier::BOLD),
                ));
            } else if game.bullets.contains(&p) {
                spans.push(Span::styled("|", Style::default().fg(Color::Yellow)));
            } else if game.enemies.contains(&p) {
                spans.push(Span::styled("▼", Style::default().fg(Color::Red)));
            } else {
                spans.push(Span::raw(" "));
            }
        }
        lines.push(Line::from(spans));
    }

    let title = if game.game_over {
        " GAME OVER "
    } else if game.paused {
        " PAUSED "
    } else {
        " Shooter "
    };
    let para = Paragraph::new(lines).block(panel(title));
    f.render_widget(para, area);
}

fn draw_side(f: &mut Frame, game: &Shooter, area: Rect) {
    let rows = Layout::vertical([Constraint::Length(6), Constraint::Min(8)]).split(area);

    let hearts = "♥".repeat(game.lives as usize);
    let stats = Paragraph::new(vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("Score  ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                game.score.to_string(),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("Lives  ", Style::default().fg(Color::DarkGray)),
            Span::styled(hearts, Style::default().fg(Color::Red)),
        ]),
    ])
    .block(panel(" Stats "));
    f.render_widget(stats, rows[0]);

    let controls = Paragraph::new(vec![
        Line::from("← →   move"),
        Line::from("Space fire"),
        Line::from(""),
        Line::from("p     pause"),
        Line::from("r     restart"),
        Line::from("Esc   menu"),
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
        let mut g = Shooter::new();
        let mut a = 0x2A2Au64;
        for _ in 0..5000 {
            a = a.wrapping_mul(6364136223846793005).wrapping_add(1);
            match (a >> 33) % 4 {
                0 => g.move_by(-1),
                1 => g.move_by(1),
                2 => g.fire(),
                _ => {}
            }
            g.update();
            if g.game_over {
                g.restart();
            }
        }
    }

    #[test]
    fn bullet_destroys_enemy() {
        let mut g = Shooter::new();
        g.enemies.clear();
        g.bullets.clear();
        g.enemies.push((5, 10));
        g.bullets.push((5, 11)); // just below, moving up into the enemy
        g.update();
        assert!(g.enemies.is_empty());
        assert_eq!(g.score, 10);
    }

    #[test]
    fn player_stays_in_bounds() {
        let mut g = Shooter::new();
        for _ in 0..100 {
            g.move_by(-1);
        }
        assert!(g.px >= 0);
        for _ in 0..200 {
            g.move_by(1);
        }
        assert!(g.px < W);
    }
}
