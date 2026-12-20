#!/usr/bin/env bash
# Build the plot binary with the pinned Rattle toolchain (O3). Output: bin/plot
# Usage: scripts/build.sh [TOOLCHAIN_DIR]     PLOT_UNPROVED=1 skips the proof check (about 6x faster to build)
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
tc=${1:-${RATTLE_HOME:-$HOME/.local/share/plot-toolchain/rattle}}
mkdir -p "$here/bin"
mode=--proved; [ -z "${PLOT_UNPROVED:-}" ] || mode=--unproved
env -i PATH=/usr/bin:/bin HOME=/tmp/plot-build-home RATTLE_HOME="$tc" \
  "$tc/bin/rattle-run" $mode --release --build-only --name plot -o "$here/bin/plot" "$here" 2>&1 | grep -v '^note: this build checks no proof' || true
ls -l "$here/bin/plot"
