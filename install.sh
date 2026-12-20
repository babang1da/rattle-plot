#!/bin/sh
# plot installer: puts one static binary on your PATH, and (optionally) the Claude Code skill and MCP entry.
#   curl -fsSL https://raw.githubusercontent.com/OWNER/plot/main/install.sh | sh
# Options (env): PLOT_REPO=OWNER/plot  PLOT_VERSION=latest  PLOT_BIN_DIR=$HOME/.local/bin  PLOT_NO_SKILL=1  PLOT_MCP=1
# Linux x86-64 only (Rattle targets x86-64 Linux; macOS/Windows: use Docker or WSL).
set -eu
REPO=${PLOT_REPO:-OWNER/plot}
VER=${PLOT_VERSION:-latest}
BIN_DIR=${PLOT_BIN_DIR:-$HOME/.local/bin}
[ "$(uname -s)" = Linux ] && [ "$(uname -m)" = x86_64 ] || { echo "plot: needs Linux x86-64 (use Docker or WSL elsewhere)" >&2; exit 1; }
case "$REPO" in OWNER/*) echo "plot: set PLOT_REPO=<owner>/<repo> (the repository publishing the release)" >&2; exit 1;; esac
if [ "$VER" = latest ]; then base="https://github.com/$REPO/releases/latest/download"; else base="https://github.com/$REPO/releases/download/$VER"; fi
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
echo "plot: downloading $base/plot-linux-x86_64"
curl -fsSL "$base/plot-linux-x86_64" -o "$tmp/plot"
curl -fsSL "$base/plot-linux-x86_64.sha256" -o "$tmp/plot.sha256"
want=$(cut -d' ' -f1 "$tmp/plot.sha256"); got=$(sha256sum "$tmp/plot" | cut -d' ' -f1)
[ "$want" = "$got" ] || { echo "plot: checksum mismatch, not installing" >&2; exit 1; }
mkdir -p "$BIN_DIR"; install -m 0755 "$tmp/plot" "$BIN_DIR/plot"
echo "plot: installed $BIN_DIR/plot ($("$BIN_DIR/plot" version))"
case ":$PATH:" in *":$BIN_DIR:"*) ;; *) echo "plot: add $BIN_DIR to your PATH";; esac
if [ -z "${PLOT_NO_SKILL:-}" ] && [ -d "$HOME/.claude" ]; then
  mkdir -p "$HOME/.claude/skills/plot"
  curl -fsSL "https://raw.githubusercontent.com/$REPO/main/SKILL.md" -o "$HOME/.claude/skills/plot/SKILL.md" && echo "plot: installed Claude Code skill (~/.claude/skills/plot)"
fi
if [ -n "${PLOT_MCP:-}" ] && command -v claude >/dev/null 2>&1; then
  claude mcp add plot -- "$BIN_DIR/plot" mcp && echo "plot: registered MCP server 'plot'"
fi
echo "plot: try   plot spec"
