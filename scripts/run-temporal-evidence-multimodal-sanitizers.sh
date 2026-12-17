#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CXX="${CXX:-g++}"
BIN="${TMPDIR:-/tmp}/temporal-mixture-san-${CXX//+/p}"
"$CXX" -O0 -g0 -std=c++20 -Wall -Wextra -Wpedantic -Werror \
  -fsanitize=address,undefined -fno-omit-frame-pointer \
  "$ROOT/benchmarks/rendering/probes/multimodal-correspondence-probe.cpp" -o "$BIN"
ASAN_OPTIONS=detect_leaks=1:halt_on_error=1 UBSAN_OPTIONS=halt_on_error=1 \
  "$BIN" >/dev/null
echo "multimodal_correspondence_asan_ubsan=PASS compiler=$CXX"
