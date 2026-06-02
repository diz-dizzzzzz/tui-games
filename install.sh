#!/usr/bin/env bash
# Install tui-games. Prefers a prebuilt release binary (no Rust needed),
# falls back to building from source with cargo.
#
#   curl -fsSL https://raw.githubusercontent.com/diz-dizzzzzz/tui-games/main/install.sh | bash
#
set -euo pipefail

OWNER="${TUI_GAMES_OWNER:-diz-dizzzzzz}" # GitHub owner; override with env if forked
REPO="tui-games"
BIN="tui-games"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"

have() { command -v "$1" >/dev/null 2>&1; }
say() { echo "▸ $*"; }
err() { echo "error: $*" >&2; }

detect_target() {
  local os arch
  os="$(uname -s)"
  arch="$(uname -m)"
  case "$os" in
    Darwin) os="apple-darwin" ;;
    Linux) os="unknown-linux-gnu" ;;
    *) return 1 ;;
  esac
  case "$arch" in
    arm64 | aarch64) arch="aarch64" ;;
    x86_64 | amd64) arch="x86_64" ;;
    *) return 1 ;;
  esac
  echo "${arch}-${os}"
}

install_prebuilt() {
  local target url tmp
  target="$(detect_target)" || return 1
  url="https://github.com/$OWNER/$REPO/releases/latest/download/$BIN-$target.tar.gz"
  say "Downloading prebuilt binary ($target)..."
  tmp="$(mktemp -d)"
  if ! curl -fsSL "$url" -o "$tmp/pkg.tar.gz" 2>/dev/null; then
    rm -rf "$tmp"
    return 1
  fi
  tar -xzf "$tmp/pkg.tar.gz" -C "$tmp"
  mkdir -p "$INSTALL_DIR"
  install -m 0755 "$tmp/$BIN" "$INSTALL_DIR/$BIN"
  rm -rf "$tmp"
  say "Installed to $INSTALL_DIR/$BIN"
}

install_cargo() {
  have cargo || return 1
  say "Building from source with cargo..."
  cargo install --git "https://github.com/$OWNER/$REPO" "$BIN"
}

main() {
  if have "$BIN"; then
    say "$BIN is already installed: $(command -v "$BIN")"
    exit 0
  fi

  if install_prebuilt; then
    :
  elif install_cargo; then
    :
  else
    err "Could not install automatically."
    err "Install Rust (https://rustup.rs), then run:"
    err "  cargo install --git https://github.com/$OWNER/$REPO"
    exit 1
  fi

  case ":$PATH:" in
    *":$INSTALL_DIR:"*) ;;
    *) echo "Note: add $INSTALL_DIR to your PATH:  export PATH=\"$INSTALL_DIR:\$PATH\"" ;;
  esac
  echo
  say "Done! Run:  $BIN"
}

main "$@"
