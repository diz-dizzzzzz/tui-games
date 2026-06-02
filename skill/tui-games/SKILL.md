---
name: tui-games
version: 0.1.0
description: Install and play tui-games — a terminal games collection (Tetris, Snake, a space Shooter, and an English typing trainer with translation). Use when the user wants to play terminal games, install tui-games, or mentions 玩游戏 / 俄罗斯方块 / 贪吃蛇 / 打字练习 / tui games.
triggers:
  - tui games
  - tui-games
  - play terminal games
  - 玩游戏
  - 玩个游戏
  - 俄罗斯方块
  - 贪吃蛇
  - 打字练习
  - install tui-games
allowed-tools:
  - Bash
  - Read
---

# tui-games — quick install & play

A small terminal games collection built with Rust + Ratatui:
**Tetris · Snake · a space Shooter · an English typing trainer with translation.**
One binary opens a launcher menu; pick a game, play, press `Esc` to return.

Repo: https://github.com/diz-dizzzzzz/tui-games

## Steps

### 1. Is it already installed?
Run:

```bash
command -v tui-games
```

- Prints a path → installed. Skip to **3. Play**.
- Nothing → install it (**2**).

### 2. Install
Pick whichever fits the machine; try them in this order.

**A — prebuilt binary, no Rust needed (macOS / Linux):**

```bash
curl -fsSL https://raw.githubusercontent.com/diz-dizzzzzz/tui-games/main/install.sh | bash
```

Installs to `~/.local/bin`. If that dir isn't on PATH, the script prints the
`export PATH=...` line to add.

**B — with Rust/Cargo (any platform):**

```bash
cargo install --git https://github.com/diz-dizzzzzz/tui-games
```

**C — from a local clone of the repo:**

```bash
cargo install --path .
```

After installing, re-check with `command -v tui-games`.

### 3. Play
tui-games is a **full-screen interactive TUI** — it needs a real terminal (a
TTY). Do **NOT** run it from this assistant's non-interactive shell to "test"
it; it will take over the screen and hang. Just confirm the binary exists, then
tell the user to launch it themselves:

```
tui-games
```

(Inside a Claude Code prompt they can type `! tui-games` to run it in-session.)

**Menu:** `↑/↓` select · `Enter` play · `q` quit. In any game, `Esc` → menu.

**Controls**
- Tetris — `← →` move · `↑`/`x` rotate · `↓` soft drop · `Space` hard drop · `p` pause · `r` restart
- Snake — `← ↑ ↓ →` (or `h j k l`) · `p` pause · `r` restart
- Shooter — `← →` move · `Space` fire · `p` pause · `r` restart
- Typing — type the sentence; finish to reveal the 中文 translation; `↑↓`+`Space` star a word; `Enter` next

## Notes
- Needs a terminal at least ~46×26 characters.
- Block characters render at width 1 on default macOS Terminal/iTerm; if the
  grids look misaligned, turn **off** "treat ambiguous-width characters as
  double-width" in the terminal settings.
