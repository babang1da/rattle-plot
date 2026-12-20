#!/usr/bin/env bash
# Build the plot binary with the pinned Rattle toolchain (O3). Output: bin/plot
# Usage: scripts/build.sh [TOOLCHAIN_DIR]
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
tc=${1:-${RATTLE_HOME:-/home/orca/toolchain/rattle}}
mkdir -p "$here/bin"
env -i PATH=/usr/bin:/bin HOME=/tmp/plot-build-home RATTLE_HOME="$tc" \
  "$tc/bin/rattle-run" --release --build-only --name plot -o "$here/bin/plot" "$here" 2>&1 | grep -v '^note: this build checks no proof' || true
ls -l "$here/bin/plot"
