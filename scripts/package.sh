#!/usr/bin/env bash
# Build a release binary and package it as a tar.gz for a GitHub release.
# The asset is named tui-games-<target>.tar.gz so the "latest/download" URL
# in install.sh stays stable across versions.
set -euo pipefail

cd "$(dirname "$0")/.."

TARGET="$(rustc -vV | sed -n 's/^host: //p')"
VERSION="$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)"
BIN="tui-games"

echo "▸ Building release for $TARGET (v$VERSION)..."
cargo build --release

mkdir -p dist
STAGE="$(mktemp -d)"
cp "target/release/$BIN" "$STAGE/"
cp README.md LICENSE "$STAGE/" 2>/dev/null || true

# Stable-named asset (used by install.sh) + a versioned copy for archives.
tar -czf "dist/$BIN-$TARGET.tar.gz" -C "$STAGE" .
cp "dist/$BIN-$TARGET.tar.gz" "dist/$BIN-$VERSION-$TARGET.tar.gz"
rm -rf "$STAGE"

echo "▸ Packaged:"
ls -lh dist/
echo
echo "Next: create a GitHub release and upload the stable-named asset, e.g."
echo "  gh release create v$VERSION dist/$BIN-$TARGET.tar.gz --title v$VERSION --notes 'tui-games v$VERSION'"
