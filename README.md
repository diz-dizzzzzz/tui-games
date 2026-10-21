# tui.games 🎮

A small collection of terminal games built with **Rust + Ratatui**. Run one
binary, pick a game from the launcher menu, play, and press `Esc` to return.

## Install

**Prebuilt binary (no Rust needed, macOS / Linux):**

```bash
curl -fsSL https://raw.githubusercontent.com/diz-dizzzzzz/tui-games/main/install.sh | bash
tui-games
```

**With Rust/Cargo (any platform):**

```bash
cargo install --git https://github.com/diz-dizzzzzz/tui-games
tui-games
```

**As a Claude Code skill** (just say "玩游戏" / "play tui games"):

```bash
mkdir -p ~/.claude/skills && cp -r skill/tui-games ~/.claude/skills/
```

**From source:**

```bash
cargo run            # launcher menu
cargo run --release  # smoother
cargo test           # run the game-logic tests
```

Menu: `↑/↓` select · `Enter` play · `q` quit.

## Games

### ⌨ Typing — English typing + translation
Type the English sentence (live WPM, accuracy, error highlighting). When you
finish, the Chinese translation is revealed and you can star vocabulary into a
persistent review list.
- `Tab` redo · `↑↓` select word · `Space` star · `Enter` next · `Esc` menu
- Sentences live in `data/sentences.json` (editable; falls back to an embedded copy).
- Starred words are saved to `tui-games/review.json` in your platform data dir.

### 🧱 Tetris
Classic falling blocks: 7-bag randomizer, rotation with wall kicks, ghost piece,
line clears, scoring and levels (gravity speeds up as you go).
- `← →` move · `↑`/`x` rotate · `↓` soft drop · `Space` hard drop
- `p` pause · `r` restart · `Esc` menu

### 🐍 Snake
Eat food to grow; avoid the walls and yourself. Speed ramps up with your score.
- `← ↑ ↓ →` (or `h j k l`) · `p` pause · `r` restart · `Esc` menu

### 🚀 Shooter
Space-Invaders-lite: move your ship, fire upward, destroy descending enemies.
Enemies reaching the bottom cost a life (you have 3). Difficulty ramps with score.
- `← →` move · `Space` fire · `p` pause · `r` restart · `Esc` menu

## Layout

```
src/
├── main.rs          # entry: panic-safe terminal setup + launcher
├── term.rs          # shared terminal lifecycle (raw mode, alt screen)
├── rng.rs           # tiny xorshift PRNG (no external rand crate)
├── menu.rs          # launcher menu
└── games/
    ├── mod.rs
    ├── typing/      # app.rs · ui.rs · content.rs · review.rs
    ├── tetris.rs
    ├── snake.rs
    └── shooter.rs
data/sentences.json  # typing content (English + 中文 + vocabulary)
```

Each game exposes `run(&mut Tui) -> Result<()>` and owns its own loop, tick rate,
input handling, and rendering. Game logic is covered by `cargo test` (fuzz loops
+ targeted unit tests) since a TUI can't be exercised headlessly.

## Terminal notes

Designed for a terminal of at least ~46×26. Block characters render at width 1
on default macOS Terminal/iTerm settings; if cells look misaligned, turn **off**
"treat ambiguous-width characters as double-width" in your terminal settings.
