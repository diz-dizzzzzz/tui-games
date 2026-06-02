//! Tetris: gravity, 7-bag randomizer, rotation with simple wall kicks,
//! line clears, scoring and levels, ghost piece.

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

const W: usize = 10;
const H: usize = 20;

/// Block offsets within a 4x4 box, for each of the 7 pieces × 4 rotations.
const SHAPES: [[[(i32, i32); 4]; 4]; 7] = [
    // I
    [
        [(0, 1), (1, 1), (2, 1), (3, 1)],
        [(2, 0), (2, 1), (2, 2), (2, 3)],
        [(0, 2), (1, 2), (2, 2), (3, 2)],
        [(1, 0), (1, 1), (1, 2), (1, 3)],
    ],
    // O
    [
        [(1, 0), (2, 0), (1, 1), (2, 1)],
        [(1, 0), (2, 0), (1, 1), (2, 1)],
        [(1, 0), (2, 0), (1, 1), (2, 1)],
        [(1, 0), (2, 0), (1, 1), (2, 1)],
    ],
    // T
    [
        [(1, 0), (0, 1), (1, 1), (2, 1)],
        [(1, 0), (1, 1), (2, 1), (1, 2)],
        [(0, 1), (1, 1), (2, 1), (1, 2)],
        [(1, 0), (0, 1), (1, 1), (1, 2)],
    ],
    // S
    [
        [(1, 0), (2, 0), (0, 1), (1, 1)],
        [(1, 0), (1, 1), (2, 1), (2, 2)],
        [(1, 1), (2, 1), (0, 2), (1, 2)],
        [(0, 0), (0, 1), (1, 1), (1, 2)],
    ],
    // Z
    [
        [(0, 0), (1, 0), (1, 1), (2, 1)],
        [(2, 0), (1, 1), (2, 1), (1, 2)],
        [(0, 1), (1, 1), (1, 2), (2, 2)],
        [(1, 0), (0, 1), (1, 1), (0, 2)],
    ],
    // J
    [
        [(0, 0), (0, 1), (1, 1), (2, 1)],
        [(1, 0), (2, 0), (1, 1), (1, 2)],
        [(0, 1), (1, 1), (2, 1), (2, 2)],
        [(1, 0), (1, 1), (0, 2), (1, 2)],
    ],
    // L
    [
        [(2, 0), (0, 1), (1, 1), (2, 1)],
        [(1, 0), (1, 1), (1, 2), (2, 2)],
        [(0, 1), (1, 1), (2, 1), (0, 2)],
        [(0, 0), (1, 0), (1, 1), (1, 2)],
    ],
];

fn piece_color(kind: usize) -> Color {
    match kind {
        0 => Color::Rgb(0, 200, 220),   // I cyan
        1 => Color::Rgb(235, 200, 50),  // O yellow
        2 => Color::Rgb(190, 90, 220),  // T purple
        3 => Color::Rgb(80, 200, 100),  // S green
        4 => Color::Rgb(230, 80, 90),   // Z red
        5 => Color::Rgb(80, 120, 230),  // J blue
        _ => Color::Rgb(240, 150, 40),  // L orange
    }
}

/// A dim tint of the piece color, used to draw the landing footprint (ghost).
fn ghost_color(kind: usize) -> Color {
    match kind {
        0 => Color::Rgb(0, 70, 78),
        1 => Color::Rgb(86, 74, 22),
        2 => Color::Rgb(72, 36, 84),
        3 => Color::Rgb(32, 78, 42),
        4 => Color::Rgb(88, 34, 38),
        5 => Color::Rgb(34, 50, 90),
        _ => Color::Rgb(92, 60, 20),
    }
}


struct Tetris {
    board: [[Option<Color>; W]; H],
    kind: usize,
    rot: usize,
    px: i32,
    py: i32,
    next: usize,
    bag: Vec<usize>,
    rng: Rng,
    score: u32,
    lines: u32,
    level: u32,
    game_over: bool,
    paused: bool,
}

impl Tetris {
    fn new() -> Self {
        let mut t = Self {
            board: [[None; W]; H],
            kind: 0,
            rot: 0,
            px: 3,
            py: 0,
            next: 0,
            bag: Vec::new(),
            rng: Rng::seeded(),
            score: 0,
            lines: 0,
            level: 0,
            game_over: false,
            paused: false,
        };
        t.next = t.take_from_bag();
        t.spawn();
        t
    }

    /// 7-bag randomizer: every 7 pieces, each kind appears exactly once.
    fn take_from_bag(&mut self) -> usize {
        if self.bag.is_empty() {
            self.bag = (0..7).collect();
            // Fisher–Yates shuffle.
            for i in (1..self.bag.len()).rev() {
                let j = self.rng.below(i + 1);
                self.bag.swap(i, j);
            }
        }
        self.bag.pop().unwrap()
    }

    fn spawn(&mut self) {
        self.kind = self.next;
        self.next = self.take_from_bag();
        self.rot = 0;
        self.px = 3;
        self.py = 0;
        if self.collides(self.kind, self.rot, self.px, self.py) {
            self.game_over = true;
        }
    }

    fn cells(kind: usize, rot: usize, px: i32, py: i32) -> [(i32, i32); 4] {
        let mut out = SHAPES[kind][rot];
        for c in &mut out {
            c.0 += px;
            c.1 += py;
        }
        out
    }

    fn collides(&self, kind: usize, rot: usize, px: i32, py: i32) -> bool {
        for (x, y) in Self::cells(kind, rot, px, py) {
            if x < 0 || x >= W as i32 || y >= H as i32 {
                return true;
            }
            if y >= 0 && self.board[y as usize][x as usize].is_some() {
                return true;
            }
        }
        false
    }

    fn move_by(&mut self, dx: i32) {
        if !self.collides(self.kind, self.rot, self.px + dx, self.py) {
            self.px += dx;
        }
    }

    fn rotate(&mut self) {
        let nrot = (self.rot + 1) % 4;
        // Try in place, then small wall kicks left/right.
        for kick in [0, -1, 1, -2, 2] {
            if !self.collides(self.kind, nrot, self.px + kick, self.py) {
                self.rot = nrot;
                self.px += kick;
                return;
            }
        }
    }

    fn drop_y(&self) -> i32 {
        let mut y = self.py;
        while !self.collides(self.kind, self.rot, self.px, y + 1) {
            y += 1;
        }
        y
    }

    /// Gravity / soft drop one row. Returns false if it locked instead.
    fn step_down(&mut self) -> bool {
        if !self.collides(self.kind, self.rot, self.px, self.py + 1) {
            self.py += 1;
            true
        } else {
            self.lock();
            false
        }
    }

    fn hard_drop(&mut self) {
        let target = self.drop_y();
        self.score += 2 * (target - self.py).max(0) as u32;
        self.py = target;
        self.lock();
    }

    fn lock(&mut self) {
        let color = piece_color(self.kind);
        for (x, y) in Self::cells(self.kind, self.rot, self.px, self.py) {
            if y >= 0 && y < H as i32 && x >= 0 && x < W as i32 {
                self.board[y as usize][x as usize] = Some(color);
            }
        }
        self.clear_lines();
        self.spawn();
    }

    fn clear_lines(&mut self) {
        let mut cleared = 0;
        let mut new_rows: Vec<[Option<Color>; W]> = Vec::with_capacity(H);
        for row in self.board.iter() {
            if row.iter().all(|c| c.is_some()) {
                cleared += 1;
            } else {
                new_rows.push(*row);
            }
        }
        for _ in 0..cleared {
            new_rows.insert(0, [None; W]);
        }
        for (i, row) in new_rows.into_iter().enumerate() {
            self.board[i] = row;
        }

        if cleared > 0 {
            self.lines += cleared as u32;
            let base = match cleared {
                1 => 100,
                2 => 300,
                3 => 500,
                _ => 800,
            };
            self.score += base * (self.level + 1);
            self.level = self.lines / 10;
        }
    }

    fn gravity_interval(&self) -> Duration {
        // Speeds up with level; floor at 90ms.
        let ms = 800u64.saturating_sub(self.level as u64 * 65).max(90);
        Duration::from_millis(ms)
    }

    fn restart(&mut self) {
        *self = Tetris::new();
    }
}

pub fn run(terminal: &mut Tui) -> Result<()> {
    let mut game = Tetris::new();
    let mut last = Instant::now();

    loop {
        terminal.draw(|f| draw(f, &game))?;

        let interval = game.gravity_interval();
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
                        _ if game.game_over || game.paused => {}
                        KeyCode::Left | KeyCode::Char('h') => game.move_by(-1),
                        KeyCode::Right | KeyCode::Char('l') => game.move_by(1),
                        KeyCode::Up | KeyCode::Char('x') | KeyCode::Char('k') => game.rotate(),
                        KeyCode::Down | KeyCode::Char('j') => {
                            if game.step_down() {
                                game.score += 1;
                            }
                            last = Instant::now();
                        }
                        KeyCode::Char(' ') => {
                            game.hard_drop();
                            last = Instant::now();
                        }
                        _ => {}
                    }
                }
            }
        }

        if !game.game_over && !game.paused && last.elapsed() >= interval {
            game.step_down();
            last = Instant::now();
        }
    }
}

fn draw(f: &mut Frame, game: &Tetris) {
    // Constrain to the board's natural height and center it vertically, so the
    // play field doesn't float at the top of a terminal-tall box.
    let vrows = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length((H + 2) as u16),
        Constraint::Min(0),
    ])
    .split(f.area());
    let cols = Layout::horizontal([
        Constraint::Length((W * 2 + 2) as u16),
        Constraint::Min(20),
    ])
    .split(vrows[1]);

    draw_board(f, game, cols[0]);
    draw_side(f, game, cols[1]);
}

fn draw_board(f: &mut Frame, game: &Tetris, area: Rect) {
    let piece = Tetris::cells(game.kind, game.rot, game.px, game.py);
    let ghost_y = game.drop_y();
    let ghost = Tetris::cells(game.kind, game.rot, game.px, ghost_y);
    let pcolor = piece_color(game.kind);

    let mut lines: Vec<Line> = Vec::with_capacity(H);
    for y in 0..H as i32 {
        let mut spans: Vec<Span> = Vec::with_capacity(W);
        for x in 0..W as i32 {
            if piece.contains(&(x, y)) {
                spans.push(Span::styled("██", Style::default().fg(pcolor)));
            } else if let Some(c) = game.board[y as usize][x as usize] {
                spans.push(Span::styled("██", Style::default().fg(c)));
            } else if ghost.contains(&(x, y)) {
                spans.push(Span::styled("██", Style::default().fg(ghost_color(game.kind))));
            } else {
                spans.push(Span::styled(" .", Style::default().fg(Color::Rgb(46, 48, 60))));
            }
        }
        lines.push(Line::from(spans));
    }

    let title = if game.game_over {
        " GAME OVER "
    } else if game.paused {
        " PAUSED "
    } else {
        " Tetris "
    };
    let para = Paragraph::new(lines).block(panel(title));
    f.render_widget(para, area);
}

fn draw_side(f: &mut Frame, game: &Tetris, area: Rect) {
    let rows = Layout::vertical([
        Constraint::Length(8), // stats
        Constraint::Length(7), // next piece
        Constraint::Min(6),    // controls
    ])
    .split(area);

    let stats = Paragraph::new(vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("Score  ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                game.score.to_string(),
                Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("Lines  ", Style::default().fg(Color::DarkGray)),
            Span::styled(game.lines.to_string(), Style::default().fg(Color::Green)),
        ]),
        Line::from(vec![
            Span::styled("Level  ", Style::default().fg(Color::DarkGray)),
            Span::styled(game.level.to_string(), Style::default().fg(Color::Yellow)),
        ]),
    ])
    .block(panel(" Stats "));
    f.render_widget(stats, rows[0]);

    // Next piece preview in a 4x4 box.
    let ncolor = piece_color(game.next);
    let ncells = SHAPES[game.next][0];
    let mut nlines: Vec<Line> = Vec::new();
    for y in 0..4 {
        let mut spans: Vec<Span> = Vec::new();
        for x in 0..4 {
            if ncells.contains(&(x, y)) {
                spans.push(Span::styled("██", Style::default().fg(ncolor)));
            } else {
                spans.push(Span::raw("  "));
            }
        }
        nlines.push(Line::from(spans));
    }
    let next = Paragraph::new(nlines).block(panel(" Next "));
    f.render_widget(next, rows[1]);

    let controls = Paragraph::new(vec![
        Line::from("← →   move"),
        Line::from("↑ / x rotate"),
        Line::from("↓     soft drop"),
        Line::from("Space hard drop"),
        Line::from("p     pause"),
        Line::from("r     restart"),
        Line::from("Esc   menu"),
    ])
    .style(Style::default().fg(Color::DarkGray))
    .alignment(Alignment::Left)
    .block(panel(" Controls "));
    f.render_widget(controls, rows[2]);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Hammer every input + gravity path; must never panic or go out of bounds.
    #[test]
    fn fuzz_no_panic() {
        let mut g = Tetris::new();
        let mut a = 0x1234_5678u64;
        for _ in 0..5000 {
            a = a.wrapping_mul(6364136223846793005).wrapping_add(1);
            match (a >> 33) % 6 {
                0 => g.move_by(-1),
                1 => g.move_by(1),
                2 => g.rotate(),
                3 | 5 => {
                    g.step_down();
                }
                _ => g.hard_drop(),
            }
            if g.game_over {
                g.restart();
            }
        }
    }

    #[test]
    fn clears_a_full_row() {
        let mut g = Tetris::new();
        for x in 0..W {
            g.board[H - 1][x] = Some(Color::Cyan);
        }
        g.clear_lines();
        assert_eq!(g.lines, 1);
        assert!(g.board[H - 1].iter().all(|c| c.is_none()));
        assert!(g.score > 0);
    }

    #[test]
    fn detects_out_of_bounds() {
        let g = Tetris::new();
        assert!(g.collides(0, 0, -5, 0));
        assert!(g.collides(0, 0, 0, H as i32 + 5));
    }

    /// The ghost / hard-drop target must rest on the floor of an empty board.
    #[test]
    fn ghost_drops_to_floor() {
        let mut g = Tetris::new();
        for kind in 0..7 {
            g.kind = kind;
            g.rot = 0;
            g.px = 3;
            g.py = 0;
            let dy = g.drop_y();
            let max_row = Tetris::cells(kind, 0, g.px, dy)
                .iter()
                .map(|c| c.1)
                .max()
                .unwrap();
            assert_eq!(max_row, H as i32 - 1, "kind {kind} should rest on the floor");
        }
    }

    /// A piece straddling an empty column and a filled one rests on the fill
    /// (the case from the screenshot: the O looked "too high" but was correct).
    #[test]
    fn ghost_rests_on_an_overhang() {
        let mut g = Tetris::new();
        g.kind = 1; // O, occupies columns px+1 and px+2
        g.rot = 0;
        g.px = 1; // columns 2 and 3
        g.py = 0;
        g.board[17][3] = Some(Color::Cyan); // block under the right column only
        let dy = g.drop_y();
        let max_row = Tetris::cells(g.kind, g.rot, g.px, dy)
            .iter()
            .map(|c| c.1)
            .max()
            .unwrap();
        assert_eq!(max_row, 16, "O must rest one row above the block in its column");
    }
}
