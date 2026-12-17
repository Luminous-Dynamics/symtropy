#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TMP="${TMPDIR:-/tmp}"
for CXX in g++ clang++; do
  command -v "$CXX" >/dev/null 2>&1 || { [[ "$CXX" == clang++ ]] && continue || exit 1; }
  suffix="${CXX//+/p}"
  bin="$TMP/temporal-mixture-$suffix"
  csv="$TMP/temporal-mixture-$suffix.csv"
  "$CXX" -O2 -std=c++20 -Wall -Wextra -Wpedantic -Werror \
    "$ROOT/benchmarks/rendering/probes/multimodal-correspondence-probe.cpp" -o "$bin"
  "$bin" > "$csv"
done
cmp "$TMP/temporal-mixture-gpp.csv" "$TMP/temporal-mixture-clangpp.csv"
cmp "$TMP/temporal-mixture-gpp.csv" \
  "$ROOT/benchmarks/rendering/results/multimodal-correspondence-v0.1.csv"
echo "multimodal_correspondence_gcc_clang_and_fixture_parity=PASS"
