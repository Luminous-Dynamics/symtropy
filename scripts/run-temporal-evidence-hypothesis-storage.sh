#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TMP="${TMPDIR:-/tmp}"
for CXX in g++ clang++; do
  command -v "$CXX" >/dev/null 2>&1 || { [[ "$CXX" == clang++ ]] && continue || exit 1; }
  suffix="${CXX//+/p}"
  bin="$TMP/hypothesis-storage-$suffix"
  csv="$TMP/hypothesis-storage-$suffix.csv"
  "$CXX" -O2 -std=c++20 -Wall -Wextra -Wpedantic -Werror \
    "$ROOT/benchmarks/rendering/probes/hypothesis-storage-budget.cpp" -o "$bin"
  "$bin" > "$csv"
done
cmp "$TMP/hypothesis-storage-gpp.csv" "$TMP/hypothesis-storage-clangpp.csv"
cmp "$TMP/hypothesis-storage-gpp.csv" \
  "$ROOT/benchmarks/rendering/results/hypothesis-storage-budget-v0.1.csv"
echo "hypothesis_storage_budget_gcc_clang_and_fixture_parity=PASS"
