#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TMP="${TMPDIR:-/tmp}"
for CXX in g++ clang++; do
  command -v "$CXX" >/dev/null 2>&1 || { [[ "$CXX" == clang++ ]] && continue || exit 1; }
  suffix="${CXX//+/p}"
  joint_bin="$TMP/symtropy-joint-error-$suffix"
  higher_bin="$TMP/symtropy-higher-order-$suffix"
  "$CXX" -O2 -std=c++20 -Wall -Wextra -Wpedantic -Werror \
    "$ROOT/benchmarks/rendering/probes/joint-error-probe.cpp" -o "$joint_bin"
  "$joint_bin" > "$TMP/joint-error-$suffix.csv"
  "$CXX" -O2 -std=c++20 -Wall -Wextra -Wpedantic -Werror \
    "$ROOT/benchmarks/rendering/probes/conformal-and-curvature-probe.cpp" -o "$higher_bin"
  "$higher_bin" > "$TMP/higher-order-$suffix.csv"
done
cmp "$TMP/joint-error-gpp.csv" "$TMP/joint-error-clangpp.csv"
cmp "$TMP/higher-order-gpp.csv" "$TMP/higher-order-clangpp.csv"
echo "joint_error_gcc_clang_parity=PASS"
echo "higher_order_gcc_clang_parity=PASS"
